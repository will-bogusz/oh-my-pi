use std::{
	os::fd::{AsFd, AsRawFd, OwnedFd},
	sync::Arc,
};

use parking_lot::Mutex;
use x11rb::{
	connection::{Connection, RequestConnection},
	protocol::{
		randr::ConnectionExt as _,
		render::{ConnectionExt as _, PictType},
		screensaver::ConnectionExt as _,
		shape::{self, ConnectionExt as _},
		xproto::{
			AtomEnum, ClipOrdering, ColormapAlloc, ConfigureWindowAux, ConnectionExt as _,
			CreateGCAux, CreateWindowAux, ImageFormat, ImageOrder, MapState, Rectangle, StackMode,
			WindowClass,
		},
	},
	rust_connection::RustConnection,
	wrapper::ConnectionExt as _,
};

use super::{
	Anchor, CoreResult, DesktopError, Exclusion, Frame, Rect,
	ui_thread::{UiThread, bgra},
};
use crate::desktop::{cursor, viewer};

/// A cursor may sit above a window's own annotation, but never jump over
/// a different intervening sibling. Check both identity and adjacency.
static ANNOTATIONS: Mutex<Vec<(cursor::ServerId, u32, u32)>> = Mutex::new(Vec::new());

/// Return the stack above `id` if only our own cursors precede it.
fn after_adjacent<'a>(
	c: &RustConnection,
	server: Option<&cursor::ServerId>,
	above: &'a [u32],
	id: u32,
) -> Option<&'a [u32]> {
	let gap = above.iter().position(|&w| w == id)?;
	above[..gap]
		.iter()
		.all(|&w| cursor::owns_window(c, server, w))
		.then_some(&above[gap + 1..])
}

/// Both overlays are root children; a WM can nest the client inside a frame.
fn root_child(
	c: &RustConnection,
	root: u32,
	mut window: u32,
	point: Option<(i16, i16)>,
) -> Option<u32> {
	for _ in 0..32 {
		let parent = c.query_tree(window).ok()?.reply().ok()?.parent;
		if parent == root {
			return Some(window);
		}
		// A root sibling cannot stack beneath another client in the same
		// frame. Hide if a nested sibling covers the hotspot.
		if let Some((x, y)) = point
			&& c
				.translate_coordinates(root, parent, x, y)
				.ok()?
				.reply()
				.ok()?
				.child
				!= window
		{
			return None;
		}
		window = parent;
	}
	None
}

pub(in crate::desktop) fn cursor_stack(
	c: &RustConnection,
	root: u32,
	client: u32,
	point: (i16, i16),
	current: Option<u32>,
) -> Option<ConfigureWindowAux> {
	let frame = root_child(c, root, client, Some(point))?;
	let over = |id| {
		ConfigureWindowAux::new()
			.sibling(id)
			.stack_mode(StackMode::ABOVE)
	};
	let windows = ANNOTATIONS.lock();
	if windows.is_empty() && current.is_none() {
		return Some(over(frame));
	}
	let server = cursor::ServerId::peer(c.stream())?;
	let annotation = windows
		.iter()
		.find(|&&(s, w, _)| s == server && w == client)
		.map(|&(_, _, id)| id);
	drop(windows);
	let tree = c.query_tree(root).ok()?.reply().ok()?;
	let idx = tree.children.iter().position(|&w| w == frame)?;
	let above = &tree.children[idx + 1..];
	let (anchor, above) = if let Some(id) = annotation
		&& let Some(rest) = after_adjacent(c, Some(&server), above, id)
		&& viewer::x11_client_owner(c, id).ok()?.1 == std::process::id()
	{
		(id, rest)
	} else {
		(frame, above)
	};
	// Two sessions over the same client must not trade places on every tick.
	if current.is_some_and(|id| after_adjacent(c, Some(&server), above, id).is_some()) {
		return Some(ConfigureWindowAux::new());
	}
	Some(over(anchor))
}

fn xerr(e: impl std::fmt::Display) -> DesktopError {
	DesktopError::window_unavailable(format!("X11 annotation: {e}"))
}
fn changed() -> DesktopError {
	DesktopError::window_unavailable("X11 annotation target, visibility or compositor changed")
}
fn local_x11() -> bool {
	std::env::var_os("WAYLAND_DISPLAY").is_none()
		&& !std::env::var("XDG_SESSION_TYPE").is_ok_and(|s| s.eq_ignore_ascii_case("wayland"))
}
fn local_address(server: &str) -> bool {
	server.starts_with(':') || server.starts_with("unix:") || server.starts_with("unix/:")
}

pub(super) fn available(backend: Option<&str>) -> bool {
	backend == Some("x11")
		&& local_x11()
		&& std::env::var("DISPLAY")
			.is_ok_and(|s| local_address(&s) && Session::connect(&s, None).is_ok())
}

#[derive(Default)]
struct Interrupt {
	stopped:       bool,
	fd:            Option<OwnedFd>,
	pending_lease: Option<std::fs::File>,
}
impl Interrupt {
	fn stop(&mut self) {
		self.stopped = true;
		self.pending_lease = None;
		if let Some(fd) = &self.fd {
			// SAFETY: This owned duplicate names only our presenter connection.
			unsafe {
				libc::shutdown(fd.as_raw_fd(), libc::SHUT_RDWR);
			}
		}
	}
}
struct Session {
	conn:         RustConnection,
	server:       Option<cursor::ServerId>,
	root:         u32,
	visual:       u32,
	manager:      u32,
	manager_atom: u32,
}
impl Session {
	fn connect(server: &str, interrupt: Option<&Mutex<Interrupt>>) -> CoreResult<Self> {
		if !local_x11() || !local_address(server) {
			return Err(DesktopError::unsupported(
				"native annotation placement needs a local X11 server, not Wayland",
			));
		}
		let (conn, index) = x11rb::connect(Some(server)).map_err(xerr)?;
		if let Some(interrupt) = interrupt {
			let mut interrupt = interrupt.lock();
			if interrupt.stopped {
				return Err(DesktopError::closed());
			}
			interrupt.fd = Some(conn.stream().as_fd().try_clone_to_owned().map_err(xerr)?);
		}
		let root = conn.setup().roots[index].root;
		let shape = conn
			.shape_query_version()
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?;
		if (shape.major_version, shape.minor_version) < (1, 1) {
			return Err(DesktopError::unsupported("X11 input-shape support is required"));
		}
		let manager_atom = conn
			.intern_atom(true, format!("_NET_WM_CM_S{index}").as_bytes())
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?
			.atom;
		if manager_atom == 0 {
			return Err(DesktopError::unsupported("no X11 compositing manager"));
		}
		let manager = conn
			.get_selection_owner(manager_atom)
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?
			.owner;
		if manager == 0 {
			return Err(DesktopError::unsupported("no active X11 compositing manager"));
		}
		let formats = conn
			.render_query_pict_formats()
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?;
		let visual = formats
			.screens
			.get(index)
			.into_iter()
			.flat_map(|s| &s.depths)
			.filter(|d| d.depth == 32)
			.flat_map(|d| &d.visuals)
			.find(|v| {
				formats.formats.iter().any(|f| {
					let d = f.direct;
					f.id == v.format
						&& f.type_ == PictType::DIRECT
						&& [d.red_mask, d.green_mask, d.blue_mask, d.alpha_mask] == [255; 4]
						&& [d.red_shift, d.green_shift, d.blue_shift, d.alpha_shift] == [16, 8, 0, 24]
				})
			})
			.ok_or_else(|| {
				DesktopError::unsupported("no composited ARGB visual on the target X screen")
			})?
			.visual;
		if !conn
			.setup()
			.pixmap_formats
			.iter()
			.any(|f| f.depth == 32 && f.bits_per_pixel == 32 && f.scanline_pad == 32)
		{
			return Err(DesktopError::unsupported("unsupported X11 raster format"));
		}
		conn
			.screensaver_query_info(root)
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?;
		conn
			.randr_get_monitors(root, true)
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?;
		let server = cursor::ServerId::peer(conn.stream());
		Ok(Self { conn, server, root, visual, manager_atom, manager })
	}

	fn property(&self, window: u32, name: &[u8], type_: AtomEnum) -> CoreResult<u32> {
		let atom = self
			.conn
			.intern_atom(true, name)
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?
			.atom;
		let r = self
			.conn
			.get_property(false, window, atom, type_, 0, 1)
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?;
		r.value32().and_then(|mut i| i.next()).ok_or_else(changed)
	}

	fn bounds(&self, id: u32) -> CoreResult<Rect> {
		let g = self
			.conn
			.get_geometry(id)
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?;
		let t = self
			.conn
			.translate_coordinates(id, self.root, 0, 0)
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?;
		Ok(Rect {
			x:      t.dst_x.into(),
			y:      t.dst_y.into(),
			width:  g.width.into(),
			height: g.height.into(),
		})
	}

	fn current(&self, a: Anchor, surface: Option<u32>) -> CoreResult<Option<u32>> {
		let c = &self.conn;
		if c
			.get_selection_owner(self.manager_atom)
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?
			.owner
			!= self.manager
			|| !matches!(
				c.screensaver_query_info(self.root)
					.map_err(xerr)?
					.reply()
					.map_err(xerr)?
					.state,
				0 | 3
			) {
			return Err(changed());
		}
		let monitors = c
			.randr_get_monitors(self.root, true)
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?;
		let active = monitors.monitors.iter().any(|m| {
			m.name == a.display
				&& (Rect {
					x:      m.x.into(),
					y:      m.y.into(),
					width:  m.width.into(),
					height: m.height.into(),
				}) == a.display_bounds
		});
		if !active || a.scale != 1.0 {
			return Err(changed());
		}
		if let Some(s) = surface
			&& (c
				.get_input_focus()
				.map_err(xerr)?
				.reply()
				.map_err(xerr)?
				.focus
				== s
				|| self.bounds(s)? != a.bounds
				|| c
					.get_window_attributes(s)
					.map_err(xerr)?
					.reply()
					.map_err(xerr)?
					.map_state
					!= MapState::VIEWABLE)
		{
			return Err(changed());
		}
		let Some((window, pid, full)) = a.window else {
			return Ok(None);
		};
		if self.property(window, b"_NET_WM_PID", AtomEnum::CARDINAL)? != pid
			|| self.property(self.root, b"_NET_ACTIVE_WINDOW", AtomEnum::WINDOW)? != window
			|| self.bounds(window)? != full
			|| c
				.get_window_attributes(window)
				.map_err(xerr)?
				.reply()
				.map_err(xerr)?
				.map_state
				!= MapState::VIEWABLE
		{
			return Err(changed());
		}
		let frame = root_child(c, self.root, window, None).ok_or_else(changed)?;
		let tree = c
			.query_tree(self.root)
			.map_err(xerr)?
			.reply()
			.map_err(xerr)?;
		let idx = tree
			.children
			.iter()
			.position(|&w| w == frame)
			.ok_or_else(changed)?;
		// A cursor configured concurrently with initial placement may have
		// inserted itself between the frame and our annotation.
		if let Some(s) = surface
			&& after_adjacent(c, self.server.as_ref(), &tree.children[idx + 1..], s).is_none()
		{
			return Err(changed());
		}
		for &w in &tree.children[idx + 1..] {
			if Some(w) == surface {
				continue;
			}
			let attr = c
				.get_window_attributes(w)
				.map_err(xerr)?
				.reply()
				.map_err(xerr)?;
			if attr.map_state != MapState::VIEWABLE || attr.class == WindowClass::INPUT_ONLY {
				continue;
			}
			let r = self.bounds(w)?;
			if intersects(r, a.bounds) && !cursor::owns_window(c, self.server.as_ref(), w) {
				return Err(changed());
			}
		}
		Ok(Some(frame))
	}
}
fn intersects(a: Rect, b: Rect) -> bool {
	let overlap = |u: i32, n: u32, v: i32, m: u32| {
		i64::from(u) < i64::from(v) + i64::from(m) && i64::from(v) < i64::from(u) + i64::from(n)
	};
	overlap(a.x, a.width, b.x, b.width) && overlap(a.y, a.height, b.y, b.height)
}
struct Shown {
	session: Session,
	id:      u32,
	anchor:  Anchor,
	/// The window's background pixmap, which damage is written into.
	pixmap:  u32,
	gc:      u32,
	width:   u16,
	height:  u16,
	_lease:  std::fs::File,
}
impl Shown {
	/// Write damage into the background pixmap and repaint just those areas.
	fn apply(&self, frame: Frame) -> CoreResult<()> {
		let c = &self.session.conn;
		let msb = c.setup().image_byte_order == ImageOrder::MSB_FIRST;
		let limit = c.maximum_request_bytes().min(2 * 1024 * 1024) - 32;
		for mut patch in frame.patches {
			let r = patch.rect;
			if u64::from(r.x) + u64::from(r.width) > u64::from(self.width)
				|| u64::from(r.y) + u64::from(r.height) > u64::from(self.height)
				|| patch.pixels.len() != r.width as usize * r.height as usize * 4
			{
				return Err(DesktopError::invalid_coordinate_frame(
					"annotation damage exceeds surface",
				));
			}
			bgra(&mut patch.pixels);
			if msb {
				for pixel in patch.pixels.as_chunks_mut::<4>().0 {
					pixel.reverse();
				}
			}
			put(c, self.pixmap, self.gc, (r.x, r.y, r.width), &patch.pixels, limit)?;
			c.clear_area(false, self.id, r.x as i16, r.y as i16, r.width as u16, r.height as u16)
				.map_err(xerr)?;
		}
		c.sync().map_err(xerr)?;
		Ok(())
	}
}
/// Upload rows of `pixels` (depth-32 Z-pixmap) at `x,y`, `width` wide, in
/// requests within the server's limit.
fn put(
	c: &RustConnection,
	pixmap: u32,
	gc: u32,
	(x, y, width): (u32, u32, u32),
	pixels: &[u8],
	limit: usize,
) -> CoreResult<()> {
	let stride = width as usize * 4;
	let rows = (limit / stride).min(pixels.len() / stride);
	if rows == 0 {
		return Err(DesktopError::unsupported("annotation row exceeds X11 request limit"));
	}
	for (i, chunk) in pixels.chunks(rows * stride).enumerate() {
		c.put_image(
			ImageFormat::Z_PIXMAP,
			pixmap,
			gc,
			width as u16,
			(chunk.len() / stride) as u16,
			x as i16,
			(y as usize + i * rows) as i16,
			0,
			32,
			chunk,
		)
		.map_err(xerr)?
		.check()
		.map_err(xerr)?;
	}
	Ok(())
}
impl Drop for Shown {
	fn drop(&mut self) {
		if let Some(server) = self.session.server {
			ANNOTATIONS
				.lock()
				.retain(|&(s, _, id)| s != server || id != self.id);
		}
		if let Ok(cookie) = self.session.conn.destroy_window(self.id) {
			let _ = cookie.check();
		}
	}
}

pub(super) const fn raster(a: &Anchor) -> (u32, u32) {
	(a.bounds.width, a.bounds.height)
}

pub(super) struct Native(UiThread);
impl Native {
	pub(super) fn open(
		a: Anchor,
		_: (u32, u32),
		server: Option<&str>,
		lease: &std::fs::File,
	) -> CoreResult<Self> {
		let interrupt = Arc::new(Mutex::new(Interrupt {
			pending_lease: Some(lease.try_clone().map_err(xerr)?),
			..Interrupt::default()
		}));
		let closing = interrupt.clone();
		let server = server
			.ok_or_else(|| DesktopError::unsupported("no original X11 display address"))?
			.to_owned();
		UiThread::start(
			move || {
				let session = Session::connect(&server, Some(&interrupt))?;
				let lease = interrupt
					.lock()
					.pending_lease
					.take()
					.ok_or_else(DesktopError::closed)?;
				let frame = session.current(a, None)?;
				let c = &session.conn;
				let width = u16::try_from(a.bounds.width).map_err(xerr)?;
				let height = u16::try_from(a.bounds.height).map_err(xerr)?;
				let left = i16::try_from(a.bounds.x).map_err(xerr)?;
				let top = i16::try_from(a.bounds.y).map_err(xerr)?;
				if height > i16::MAX as u16 {
					return Err(DesktopError::unsupported(
						"X11 surface exceeds native coordinate range",
					));
				}
				let cmap = c.generate_id().map_err(xerr)?;
				c.create_colormap(ColormapAlloc::NONE, cmap, session.root, session.visual)
					.map_err(xerr)?
					.check()
					.map_err(xerr)?;
				let pix = c.generate_id().map_err(xerr)?;
				c.create_pixmap(32, pix, session.root, width, height)
					.map_err(xerr)?
					.check()
					.map_err(xerr)?;
				let gc = c.generate_id().map_err(xerr)?;
				c.create_gc(gc, pix, &CreateGCAux::new())
					.map_err(xerr)?
					.check()
					.map_err(xerr)?;
				// A new pixmap's contents are undefined: start transparent.
				c.poly_fill_rectangle(pix, gc, &[Rectangle { x: 0, y: 0, width, height }])
					.map_err(xerr)?
					.check()
					.map_err(xerr)?;
				let id = c.generate_id().map_err(xerr)?;
				let attr = CreateWindowAux::new()
					.override_redirect(1)
					.background_pixmap(pix)
					.border_pixel(0)
					.colormap(cmap);
				c.create_window(
					32,
					id,
					session.root,
					left,
					top,
					width,
					height,
					0,
					WindowClass::INPUT_OUTPUT,
					session.visual,
					&attr,
				)
				.map_err(xerr)?
				.check()
				.map_err(xerr)?;
				c.shape_rectangles(
					shape::SO::SET,
					shape::SK::INPUT,
					ClipOrdering::UNSORTED,
					id,
					0,
					0,
					&[],
				)
				.map_err(xerr)?
				.check()
				.map_err(xerr)?;
				c.change_property32(
					x11rb::protocol::xproto::PropMode::REPLACE,
					id,
					AtomEnum::WM_HINTS,
					AtomEnum::WM_HINTS,
					&[1, 0, 0, 0, 0, 0, 0, 0, 0],
				)
				.map_err(xerr)?
				.check()
				.map_err(xerr)?;
				if frame != session.current(a, None)? {
					return Err(changed());
				}
				if let Some(frame) = frame {
					c.configure_window(
						id,
						&ConfigureWindowAux::new()
							.sibling(frame)
							.stack_mode(StackMode::ABOVE),
					)
					.map_err(xerr)?
					.check()
					.map_err(xerr)?;
				}
				c.map_window(id).map_err(xerr)?.check().map_err(xerr)?;
				let shown =
					Shown { session, id, anchor: a, pixmap: pix, gc, width, height, _lease: lease };
				if let (Some(server), Some((client, ..))) = (shown.session.server, a.window) {
					ANNOTATIONS.lock().push((server, client, id));
				}
				shown.session.current(a, Some(id))?;
				Ok(shown)
			},
			|s| s.session.current(s.anchor, Some(s.id)).is_ok(),
			|s, frame| s.apply(frame).is_ok(),
			Some(Box::new(move || closing.lock().stop())),
		)
		.map(Self)
	}

	pub(super) fn active(&self) -> bool {
		self.0.active()
	}

	pub(super) fn push(&self, frame: Frame) -> Result<(), Frame> {
		self.0.push(frame)
	}

	/// X11 offers no capture exclusion: display captures cannot overlap.
	#[allow(clippy::unused_self, reason = "the same surface interface as the other platforms")]
	pub(super) const fn exclusion(&self) -> Exclusion {
		Exclusion { by_system: false, window: None }
	}
}

#[cfg(test)]
mod tests {
	use x11rb::protocol::xproto::PropMode;

	use super::*;
	use crate::desktop::{cursor::mapped_cursor, error::ErrorCode};

	fn mapped(s: &Session) -> u32 {
		let c = &s.conn;
		let id = c.generate_id().unwrap();
		c.create_window(
			0,
			id,
			s.root,
			0,
			0,
			100,
			100,
			0,
			WindowClass::INPUT_OUTPUT,
			0,
			&CreateWindowAux::new(),
		)
		.unwrap()
		.check()
		.unwrap();
		c.map_window(id).unwrap().check().unwrap();
		id
	}

	fn target(server: &str) -> (Session, Anchor) {
		let s = Session::connect(server, None).unwrap();
		let c = &s.conn;
		let id = mapped(&s);
		let pid = std::process::id();
		let atom = |name| c.intern_atom(false, name).unwrap().reply().unwrap().atom;
		c.change_property32(PropMode::REPLACE, id, atom(b"_NET_WM_PID"), AtomEnum::CARDINAL, &[pid])
			.unwrap();
		c.change_property32(
			PropMode::REPLACE,
			s.root,
			atom(b"_NET_ACTIVE_WINDOW"),
			AtomEnum::WINDOW,
			&[id],
		)
		.unwrap();
		let display = c
			.randr_get_monitors(s.root, true)
			.unwrap()
			.reply()
			.unwrap()
			.monitors[0]
			.name;
		let bounds = s.bounds(id).unwrap();
		let display_bounds = s.bounds(s.root).unwrap();
		(s, Anchor { window: Some((id, pid, bounds)), display, display_bounds, scale: 1., bounds })
	}

	#[test]
	#[ignore = "set OMP_TEST_X11_DISPLAYS to two fresh, identically configured Xvfb + picom displays"]
	fn only_a_live_cursor_is_exempt_from_canvas_occlusion() {
		let servers = std::env::var("OMP_TEST_X11_DISPLAYS").unwrap();
		let (left, right) = servers.split_once(',').unwrap();
		let (a, anchor_a) = target(left);
		let (b, anchor_b) = target(right);
		let mut cursor = mapped_cursor(left, a.root, a.visual);
		let guard = cursor.register();
		// A cursor already over the target must not prevent opening.
		assert_eq!(a.current(anchor_a, None).unwrap(), Some(anchor_a.window.unwrap().0));

		let canvas = mapped(&b);
		let other = mapped_cursor(right, b.root, b.visual);
		assert_eq!(cursor.id(), other.id(), "the two servers must assign the same cursor XID");
		// The same PID and XID on the other server are not enough.
		assert_eq!(b.current(anchor_b, Some(canvas)).unwrap_err().code, ErrorCode::WindowUnavailable);
		let _registered = other.register();
		// Moving onto an existing canvas must not dismiss it.
		assert_eq!(b.current(anchor_b, Some(canvas)).unwrap(), Some(anchor_b.window.unwrap().0));

		// The cursor belongs above its canvas but below the next ordinary window.
		let cover = mapped(&a);
		// Keep it clear of the canvas so its visibility monitor stays active.
		a.conn
			.configure_window(cover, &ConfigureWindowAux::new().x(200))
			.unwrap()
			.check()
			.unwrap();
		let lease = std::fs::File::open("/dev/null").unwrap();
		let scene = Native::open(anchor_a, raster(&anchor_a), Some(left), &lease).unwrap();
		let client = anchor_a.window.unwrap().0;
		let below = ConfigureWindowAux::new()
			.sibling(cursor.id())
			.stack_mode(StackMode::BELOW);
		a.conn
			.configure_window(cover, &below)
			.unwrap()
			.check()
			.unwrap();
		let window = |pid| cursor::Scope::Window { id: client.into(), pid, origin: (0, 0) };
		let scope = window(std::process::id());
		cursor.place(scope);
		let tree = a.conn.query_tree(a.root).unwrap().reply().unwrap();
		let z = |id| tree.children.iter().position(|&w| w == id).unwrap();
		assert_eq!(z(cursor.id()), z(client) + 2);
		assert!(z(cursor.id()) < z(cover));
		let mut peer = mapped_cursor(left, a.root, a.visual);
		let _peer = peer.register();
		peer.place(scope);
		let order = || a.conn.query_tree(a.root).unwrap().reply().unwrap().children;
		let placed = order();
		cursor.place(scope);
		assert_eq!(order(), placed, "a refresh must not swap two cursors");
		cursor.place(window(std::process::id() + 1));
		let attrs = a
			.conn
			.get_window_attributes(cursor.id())
			.unwrap()
			.reply()
			.unwrap();
		assert_eq!(attrs.map_state, MapState::UNMAPPED);
		cursor.place(cursor::Scope::Display);
		assert_eq!(order().last(), Some(&cursor.id()));
		drop(scene);
		a.conn.destroy_window(cover).unwrap().check().unwrap();
		drop(guard);
		// Same PID and XID, but now an unregistered cover on the left only.
		assert_eq!(a.current(anchor_a, None).unwrap_err().code, ErrorCode::WindowUnavailable);
		assert_eq!(b.current(anchor_b, Some(canvas)).unwrap(), Some(anchor_b.window.unwrap().0));
		let _cover = mapped(&b);
		assert_eq!(b.current(anchor_b, Some(canvas)).unwrap_err().code, ErrorCode::WindowUnavailable);
	}
}
