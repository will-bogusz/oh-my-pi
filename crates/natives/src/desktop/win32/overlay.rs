//! Keep the two click-through windows in the target's own z-order band.
use std::{mem::size_of, ptr::with_exposed_provenance_mut};

use parking_lot::Mutex;
use windows_sys::Win32::{
	Foundation::{HWND, RECT},
	Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
	UI::WindowsAndMessaging::*,
};

use super::window::{frame_bounds, process_id};
use crate::desktop::cursor;

// There is at most one presentation. Don't acquire the presentation gate
// from either window thread: closing the presentation joins its UI thread.
static ANNOTATION: Mutex<Option<(u32, u32, usize)>> = Mutex::new(None);

pub(in crate::desktop) fn annotation(target: Option<(u32, u32)>, hwnd: HWND) {
	*ANNOTATION.lock() = target.map(|(id, pid)| (id, pid, hwnd.expose_provenance()));
}

pub(in crate::desktop) fn anchor(id: u64, pid: u32) -> Option<(HWND, RECT)> {
	let target = with_exposed_provenance_mut(usize::try_from(id).ok()?);
	let mut cloak = 0u32;
	// SAFETY: The APIs validate the handle; cloak is a writable DWORD.
	unsafe {
		if process_id(target) != Some(pid)
			|| GetAncestor(target, GA_ROOT) != target
			|| IsWindowVisible(target) == 0
			|| IsIconic(target) != 0
			|| DwmGetWindowAttribute(
				target,
				DWMWA_CLOAKED as u32,
				(&raw mut cloak).cast(),
				size_of::<u32>() as u32,
			) < 0
			|| cloak != 0
		{
			return None;
		}
		let bounds = frame_bounds(target)?;
		if let Some((window, owner, panel)) = *ANNOTATION.lock()
			&& id as u32 == window
			&& owner == pid
		{
			let panel = with_exposed_provenance_mut(panel);
			return (GetWindow(target, GW_HWNDPREV) == panel
				&& IsWindowVisible(panel) != 0
				&& process_id(panel) == Some(std::process::id())
				&& topmost(panel) == topmost(target))
			.then_some((panel, bounds));
		}
		Some((target, bounds))
	}
}

fn topmost(hwnd: HWND) -> bool {
	// SAFETY: Win32 validates the handle.
	unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0 }
}

const FLAGS: SET_WINDOW_POS_FLAGS = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER;

// Cursors from this process can share a target without fighting for the
// nearest slot. Never skip another process's windows or let anything
// between a window and its annotation.
fn in_place(hwnd: HWND, mut above: HWND) -> bool {
	if above == hwnd {
		return true;
	}
	if !cursor::owns_window(hwnd) {
		return false;
	}
	// Bound the walk in case the order changes under us.
	for _ in 0..4096 {
		if !cursor::owns_window(above) {
			return false;
		}
		// SAFETY: Win32 validates the handle.
		above = unsafe { GetWindow(above, GW_HWNDPREV) };
		if above == hwnd {
			return true;
		}
	}
	false
}

/// Move only `hwnd`. Reordering an already visible window stays hidden
/// until Windows confirms both adjacency and the expected band.
pub(in crate::desktop) fn place(hwnd: HWND, anchor: Option<HWND>) -> bool {
	// SAFETY: hwnd is our overlay, called on its owning thread. The other
	// handles are only queried and Win32 validates them on each call.
	unsafe {
		let Some(target) = anchor else {
			return SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, FLAGS | SWP_SHOWWINDOW) != 0;
		};
		let band = topmost(target);
		let mut above = GetWindow(target, GW_HWNDPREV);
		let placed = || {
			in_place(hwnd, GetWindow(target, GW_HWNDPREV))
				&& topmost(hwnd) == band
				&& topmost(target) == band
		};
		if !in_place(hwnd, above) || topmost(hwnd) != band {
			if above == hwnd {
				above = GetWindow(hwnd, GW_HWNDPREV);
			}
			// Inserting behind a topmost predecessor can promote a normal
			// overlay. At the band boundary use the top of the normal band.
			let after = if !above.is_null() && topmost(above) == band {
				above
			} else if band {
				HWND_TOPMOST
			} else if topmost(hwnd) {
				HWND_NOTOPMOST
			} else {
				HWND_TOP
			};
			if SetWindowPos(hwnd, after, 0, 0, 0, 0, FLAGS | SWP_HIDEWINDOW) == 0 || !placed() {
				return false;
			}
		}
		if IsWindowVisible(hwnd) == 0
			&& SetWindowPos(hwnd, HWND_TOP, 0, 0, 0, 0, FLAGS | SWP_NOZORDER | SWP_SHOWWINDOW) == 0
		{
			return false;
		}
		placed()
	}
}
