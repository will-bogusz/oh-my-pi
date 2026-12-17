//! The Windows overlay: a layered, transparent tool window that
//! never activates, excluded from capture with `WDA_EXCLUDEFROMCAPTURE`.
//! Coordinates are per-monitor physical pixels, as the Win32 input backend
//! posts them.

use std::{
	mem::size_of,
	ptr::{null, null_mut},
};

use windows_sys::{
	Win32::{
		Foundation::{HWND, POINT, SIZE},
		Graphics::Gdi::*,
		UI::{
			HiDpi::{
				DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
				SetThreadDpiAwarenessContext,
			},
			WindowsAndMessaging::*,
		},
	},
	core::w,
};

use super::{CoreResult, Frame, Scope, Surface, sprite};
use crate::desktop::{DesktopError, win32::overlay};

pub(super) const fn available(_: Option<&str>) -> bool {
	true
}

/// Whether `hwnd` is a live agent cursor overlay of this process.
pub(in crate::desktop) fn owns_window(hwnd: HWND) -> bool {
	let windows = super::WINDOWS.lock();
	if !windows.contains(&(hwnd.expose_provenance() as u32)) {
		return false;
	}
	let mut pid = 0;
	// SAFETY: `pid` is writable. Win32 validates the handle while the
	// registry lock prevents the cursor thread from unregistering it.
	unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
	pid == std::process::id()
}

fn fail(what: &str) -> DesktopError {
	DesktopError::window_unavailable(format!(
		"agent cursor cannot {what}: {}",
		std::io::Error::last_os_error()
	))
}

pub(super) fn open() -> CoreResult<Box<dyn Surface>> {
	// SAFETY: DPI awareness is confined to the cursor's own thread, which
	// creates, pumps and destroys this window. No activation, focus or hook.
	unsafe {
		if SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_null() {
			return Err(fail("set its DPI awareness"));
		}
		let hwnd = CreateWindowExW(
			WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
			w!("STATIC"),
			w!("Pi agent cursor"),
			WS_POPUP | WS_DISABLED,
			0,
			0,
			1,
			1,
			null_mut(),
			null_mut(),
			null_mut(),
			null(),
		);
		if hwnd.is_null() {
			return Err(fail("create its window"));
		}
		let dc = CreateCompatibleDC(null_mut());
		if dc.is_null() {
			DestroyWindow(hwnd);
			return Err(fail("create its DC"));
		}
		let excluded = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) != 0;
		let mut animations = 1i32;
		let reduced =
			SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut animations).cast(), 0) != 0
				&& animations == 0;
		Ok(Box::new(Overlay {
			hwnd,
			dc,
			bitmap: null_mut(),
			old: null_mut(),
			bits: null_mut(),
			side: 0,
			pixels: Vec::new(),
			drawn: None,
			scope: Scope::Hidden,
			rest: None,
			uploaded: None,
			excluded,
			reduced,
		}))
	}
}

#[derive(Clone, Copy, PartialEq)]
struct Upload {
	position: (i32, i32),
	source:   (i32, i32),
	size:     (i32, i32),
	alpha:    u8,
}

struct Overlay {
	hwnd:     HWND,
	dc:       HDC,
	bitmap:   HBITMAP,
	old:      HGDIOBJ,
	bits:     *mut core::ffi::c_void,
	side:     u32,
	pixels:   Vec<u8>,
	/// The frame last rendered into the bitmap (ignoring position) and its
	/// scale, to skip identical redraws while only gliding.
	drawn:    Option<(Frame, f64)>,
	scope:    Scope,
	rest:     Option<((i32, i32), (i32, i32))>,
	uploaded: Option<Upload>,
	excluded: bool,
	reduced:  bool,
}

impl Overlay {
	/// Pixels per point on the monitor at `(x, y)`.
	fn scale_at(x: i32, y: i32) -> f64 {
		// SAFETY: Monitor handles are opaque and validated by the API; the
		// DPI outputs are stack integers.
		unsafe {
			let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
			let (mut dx, mut dy) = (96, 96);
			if monitor.is_null() || GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) < 0
			{
				1.0
			} else {
				f64::from(dx) / 96.0
			}
		}
	}

	/// A top-down 32bpp DIB of `side` pixels selected into the DC.
	fn resize(&mut self, side: u32) -> CoreResult<()> {
		if self.side == side && !self.bitmap.is_null() {
			return Ok(());
		}
		let info = BITMAPINFO {
			bmiHeader: BITMAPINFOHEADER {
				biSize: size_of::<BITMAPINFOHEADER>() as u32,
				biWidth: side as i32,
				biHeight: -(side as i32),
				biPlanes: 1,
				biBitCount: 32,
				biCompression: BI_RGB,
				..Default::default()
			},
			..Default::default()
		};
		// SAFETY: The DC is ours; the previous bitmap is deselected before it
		// is deleted, and the new one stays selected until replaced or dropped.
		unsafe {
			let mut bits = null_mut();
			let bitmap = CreateDIBSection(self.dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
			if bitmap.is_null() || bits.is_null() {
				return Err(fail("create its bitmap"));
			}
			let old = SelectObject(self.dc, bitmap);
			if self.bitmap.is_null() {
				self.old = old;
			} else {
				DeleteObject(self.bitmap);
			}
			self.bitmap = bitmap;
			self.bits = bits;
		}
		self.side = side;
		self.drawn = None;
		Ok(())
	}
}

impl Surface for Overlay {
	fn show(&mut self, frame: &Frame, scope: Scope, refresh: bool) -> CoreResult<()> {
		if self.scope != scope {
			self.hide()?;
			self.scope = scope;
		}
		let mut x = frame.x.round() as i32;
		let mut y = frame.y.round() as i32;
		let (anchor, bounds) = match scope {
			Scope::Display => (None, None),
			Scope::Hidden => return self.hide(),
			Scope::Window { id, pid, .. } => {
				let Some((anchor, bounds)) = overlay::anchor(id, pid) else {
					return self.hide();
				};
				// A gesture supplies live screen points. Only a stationary
				// redraw follows the window's movement.
				if let Some((point, local)) = self.rest
					&& refresh
					&& point == (x, y)
				{
					x = bounds.left.saturating_add(local.0);
					y = bounds.top.saturating_add(local.1);
				} else {
					self.rest =
						Some(((x, y), (x.saturating_sub(bounds.left), y.saturating_sub(bounds.top))));
				}
				if x < bounds.left || x >= bounds.right || y < bounds.top || y >= bounds.bottom {
					return self.hide();
				}
				(Some(anchor), Some(bounds))
			},
		};
		let scale = Self::scale_at(x, y);
		self.resize(sprite::side(scale))?;
		let unchanged = self.drawn.is_some_and(|(drawn, drawn_scale)| {
			drawn_scale == scale && drawn.press == frame.press && drawn.ripples == frame.ripples
		});
		if !unchanged {
			// Opacity goes to SourceConstantAlpha, not into the pixels.
			sprite::render(&Frame { opacity: 1.0, ..*frame }, scale, &mut self.pixels);
			// SAFETY: The DIB holds exactly side² BGRA pixels, as rendered.
			unsafe {
				std::ptr::copy_nonoverlapping(
					self.pixels.as_ptr(),
					self.bits.cast::<u8>(),
					self.pixels.len(),
				);
			}
			self.drawn = Some((*frame, scale));
		}
		let offset = (sprite::HOTSPOT * scale).round() as i32;
		let blend = BLENDFUNCTION {
			BlendOp:             AC_SRC_OVER as u8,
			BlendFlags:          0,
			SourceConstantAlpha: (frame.opacity.clamp(0.0, 1.0) * 255.0).round() as u8,
			AlphaFormat:         AC_SRC_ALPHA as u8,
		};
		let (left, top) = (x - offset, y - offset);
		let side = self.side as i32;
		// Clip the source rectangle rather than changing the sprite bitmap.
		let mut upload = Upload {
			position: (left, top),
			source:   (0, 0),
			size:     (side, side),
			alpha:    blend.SourceConstantAlpha,
		};
		if let Some(r) = bounds {
			let (l, t) = (left.max(r.left), top.max(r.top));
			upload.position = (l, t);
			upload.source = (l - left, t - top);
			upload.size = ((left + side).min(r.right) - l, (top + side).min(r.bottom) - t);
		}
		// SAFETY: Window and DC are ours, on this thread; the bitmap is selected.
		unsafe {
			if (!unchanged || self.uploaded != Some(upload))
				&& UpdateLayeredWindow(
					self.hwnd,
					null_mut(),
					&POINT { x: upload.position.0, y: upload.position.1 },
					&SIZE { cx: upload.size.0, cy: upload.size.1 },
					self.dc,
					&POINT { x: upload.source.0, y: upload.source.1 },
					0,
					&blend,
					ULW_ALPHA,
				) == 0
			{
				return Err(fail("draw"));
			}
			self.uploaded = Some(upload);
		}
		if !overlay::place(self.hwnd, anchor) {
			return self.hide();
		}
		Ok(())
	}

	fn hide(&mut self) -> CoreResult<()> {
		// SAFETY: Our window, on its own thread.
		unsafe {
			ShowWindow(self.hwnd, SW_HIDE);
		}
		self.rest = None;
		Ok(())
	}

	fn reduced_motion(&self) -> bool {
		self.reduced
	}

	fn capture_excluded(&self) -> bool {
		self.excluded
	}

	fn window(&self) -> Option<u32> {
		// Only the low 32 bits of an HWND are significant, even on Win64.
		Some(self.hwnd.expose_provenance() as u32)
	}

	fn pump(&mut self) {
		// SAFETY: Drains only this thread's queue; the window never takes
		// input, so only paint and system messages arrive.
		unsafe {
			let mut msg = MSG::default();
			while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
				TranslateMessage(&msg);
				DispatchMessageW(&msg);
			}
		}
	}
}

impl Drop for Overlay {
	fn drop(&mut self) {
		// SAFETY: Destroyed on the thread that created them; the original
		// selection is restored before the bitmap is deleted.
		unsafe {
			if !self.bitmap.is_null() {
				SelectObject(self.dc, self.old);
				DeleteObject(self.bitmap);
			}
			DeleteDC(self.dc);
			DestroyWindow(self.hwnd);
		}
	}
}

#[cfg(test)]
mod tests {
	use std::sync::{Arc, mpsc};

	use super::{
		super::{AgentCursor, Command, Registered, capture_exclusions},
		*,
	};

	fn handle(surface: &dyn Surface) -> HWND {
		std::ptr::with_exposed_provenance_mut(surface.window().unwrap() as usize)
	}

	#[test]
	#[ignore = "needs an interactive Windows desktop for DWM window bounds and visibility"]
	fn switching_from_display_to_window_drops_the_cursor_below_topmost_windows() {
		let mut target = open().unwrap();
		let mut cursor = open().unwrap();
		// A layered window only becomes visible after its first upload.
		let frame = Frame {
			x:       100.0,
			y:       100.0,
			opacity: 0.0,
			press:   0.0,
			ripples: Default::default(),
		};
		target.show(&frame, Scope::Display, false).unwrap();
		cursor.show(&frame, Scope::Display, false).unwrap();
		let (window, hwnd) = (handle(&*target), handle(&*cursor));
		let scope = Scope::Window {
			id:     window.expose_provenance() as u64,
			pid:    std::process::id(),
			origin: (0, 0),
		};
		// SAFETY: Both layered windows belong to this thread.
		unsafe {
			assert_ne!(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST, 0);
			let flags = SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOMOVE;
			assert_ne!(SetWindowPos(window, HWND_NOTOPMOST, 0, 0, 0, 0, flags), 0);
			cursor.show(&frame, scope, false).unwrap();
			assert_eq!(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST, 0);
			assert_eq!(GetWindow(window, GW_HWNDPREV), hwnd);
			assert_ne!(IsWindowVisible(hwnd), 0);
		}
	}

	#[test]
	fn two_session_cursors_keep_their_order_on_refresh() {
		let target = open().unwrap();
		let a = open().unwrap();
		let b = open().unwrap();
		let _first = Registered::new(&*a);
		let _second = Registered::new(&*b);
		let anchor = handle(&*target);
		let (x, y) = (handle(&*a), handle(&*b));
		assert!(overlay::place(x, Some(anchor)));
		assert!(overlay::place(y, Some(anchor)));
		// SAFETY: All three windows belong to this test thread.
		unsafe {
			let near = GetWindow(anchor, GW_HWNDPREV);
			let far = if near == x { y } else { x };
			assert_eq!(GetWindow(near, GW_HWNDPREV), far);
			assert!(overlay::place(far, Some(anchor)));
			assert_eq!(GetWindow(anchor, GW_HWNDPREV), near);
		}
	}

	#[test]
	fn only_the_registered_cursor_is_exempt_from_cover_checks() {
		let (opened, id) = mpsc::sync_channel(1);
		let mut cursor = AgentCursor::with_opener(
			true,
			Arc::new(move || {
				let surface = open()?;
				opened.send(surface.window().unwrap()).unwrap();
				Ok(surface)
			}),
		);
		// Wait for registration without showing anything on the desktop.
		let (reply, ready) = mpsc::sync_channel(1);
		cursor.send(true, Command::Conceal(reply));
		ready.recv().unwrap();
		let id = id.recv().unwrap();
		let hwnd = |id: u32| std::ptr::with_exposed_provenance_mut(id as usize);
		assert!(owns_window(hwnd(id)));
		// Same title, styles and process, but not a session cursor.
		let other = open().unwrap();
		assert!(!owns_window(hwnd(other.window().unwrap())));
		drop(cursor);
		assert!(!capture_exclusions().contains(&id));
	}
}
