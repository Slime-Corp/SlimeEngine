//! uwui's platform layer on Wayland, on `wayland-client` itself
//! (`docs/adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md`).
//!
//! It connects to the compositor that `WAYLAND_DISPLAY` names, through libwayland's own display,
//! loaded at run time, which Vulkan's driver shares: the driver commits the surface as the host
//! presents each image. The host orders its own requests around those commits: the frame callback
//! is asked just before each present ([`crate::Layer::ask_signal`]), so that it rides on the
//! commit that shows the image.
//!
//! - *The window*: an xdg-shell toplevel, its title, its app id, its minimum size, filling the
//!   screen or not, its closing told to the host rather than done.
//! - *Its bar*: asked of the compositor through xdg-decoration, which Weston and Mutter do not
//!   give: there the host draws it, its height added to the window's sizes; a move, a resize and
//!   the window's menu asked on the serial of the pointer's press, a maximize and a minimize.
//! - *Its frames' signal*: the compositor's frame callback; and when each image showed, through
//!   `wp_presentation`, its time placed on the host's clock, with the display's period.
//! - *The pointer*: its moves, buttons and wheel, each with the compositor's time anchored on the
//!   host's clock (`crate::anchor`); entering and leaving with their reception's. Its shape, through
//!   `wp_cursor_shape_v1`, where the compositor gives it: elsewhere its own cursor shows.
//! - *Touch*: each finger of `wl_touch` a pointer of its own, named anew at each touch.
//! - *The keyboard*: its keys through libxkbcommon (`crate::xkb`), their times anchored as the
//!   pointer's; their repeat, the layer's own (`repeat`); the focus and the modifiers.
//! - *The input method* (`text`): `text-input-v3`, on while a field takes text in the window that
//!   has it.
//! - *The clipboard* (`clipboard`): the core protocol's data device; its text read and written
//!   through pipes within the loop's own wait (`crate::transfer`).
//! - *The scale*: `wp_fractional_scale_v1` with `wp_viewporter`, the image
//!   `round(logical × scale)` pixels and the viewport the surface's logical size; else the
//!   surface's preferred integer scale; else the largest integer scale of the outputs that it lies
//!   on; else 1.
//! - *The frame's shape*, where the host draws the frame ([`crate::Layer::set_shape`]): the
//!   surface holds the window and its margins, its size rounded once at the scale; the window's
//!   geometry, the input region, the window and its edges' reach, and the opaque region, the
//!   window less its rounded corners
//!   (`docs/adr/0328-the-frames-shape-decided-by-uwui-four-rounded-corners-a-solid-frame-m6d7e2b-cut-in-two.md`).
//!   They, the buffer's scale and the viewport go just before the present, with the frame
//!   callback, so that the commit of the image drawn for them carries them.
//! - *Activation*: the start's `XDG_ACTIVATION_TOKEN`, and the host's requests, through
//!   `xdg_activation_v1`.

mod clipboard;
mod protocol;
mod repeat;
mod text;

use std::ptr::NonNull;
use std::sync::Arc;
use std::task::Waker;

use accesskit::{Affine, TreeUpdate, Vec2};
use raw_window_handle::{
    RawDisplayHandle, RawWindowHandle, WaylandDisplayHandle, WaylandWindowHandle,
};
use uwui_types::input::{CursorShape, Pointer};
use uwui_types::time::Instant;
use wayland_client::globals::{GlobalList, registry_queue_init};
use wayland_client::protocol::{wl_compositor, wl_seat, wl_surface};
use wayland_client::{Connection, EventQueue, Proxy, QueueHandle};
use wayland_protocols::wp::fractional_scale::v1::client::{
    wp_fractional_scale_manager_v1, wp_fractional_scale_v1,
};
use wayland_protocols::wp::presentation_time::client::wp_presentation;
use wayland_protocols::wp::viewporter::client::{wp_viewport, wp_viewporter};
use wayland_protocols::xdg::activation::v1::client::xdg_activation_v1;
use wayland_protocols::xdg::decoration::zv1::client::{
    zxdg_decoration_manager_v1, zxdg_toplevel_decoration_v1,
};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

use crate::clock::{self, Suspends};
use crate::readers::Reader;
use crate::wake::{self, Asks};
use crate::{
    Activation, Allows, ClipboardRead, Configured, Drawn, Edge, Error, Happened, Input, Opening,
    Shape, TextCause, TextField, TextStart, WindowHappened, WindowId, running,
};

use crate::wait::Waits;
use protocol::Told;

/// The globals that every window's objects are made from, bound once.
struct Globals {
    compositor: wl_compositor::WlCompositor,
    base: xdg_wm_base::XdgWmBase,
    decorations: Option<zxdg_decoration_manager_v1::ZxdgDecorationManagerV1>,
    /// The fractional scale's manager and the viewporter, where the compositor gives both.
    fractional: Option<(
        wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
        wp_viewporter::WpViewporter,
    )>,
    activation: Option<xdg_activation_v1::XdgActivationV1>,
    /// Where the compositor tells when each image showed.
    presentation: Option<wp_presentation::WpPresentation>,
}

impl Drop for Globals {
    fn drop(&mut self) {
        if let Some((manager, viewporter)) = self.fractional.take() {
            manager.destroy();
            viewporter.destroy();
        }
        if let Some(decorations) = self.decorations.take() {
            decorations.destroy();
        }
        if let Some(activation) = self.activation.take() {
            activation.destroy();
        }
        if let Some(presentation) = self.presentation.take() {
            presentation.destroy();
        }
        self.base.destroy();
    }
}

/// A window's objects of the protocol.
struct Objects {
    surface: wl_surface::WlSurface,
    xdg_surface: xdg_surface::XdgSurface,
    toplevel: xdg_toplevel::XdgToplevel,
    decoration: Option<zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1>,
    /// The surface's fractional scale and its viewport, where the compositor gives both.
    fractional: Option<(
        wp_fractional_scale_v1::WpFractionalScaleV1,
        wp_viewport::WpViewport,
    )>,
}

/// The scale that the window draws at, as the compositor last preferred it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Scale {
    /// `wp_fractional_scale_v1`'s, in 120ths, which the viewport carries.
    fractional: Option<u32>,
    /// The surface's preferred integer scale, which its buffer scale carries.
    integer: Option<i32>,
}

/// How a scale and a logical size are drawn: the image's size, the physical pixels per logical one,
/// and the buffer scale and the viewport's destination asked of the surface.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scaled {
    pixels: [u32; 2],
    scale: f64,
    buffer_scale: i32,
    destination: Option<[u32; 2]>,
}

impl Scaled {
    /// What the host is told of it.
    fn drawn(self) -> Drawn {
        Drawn {
            pixels: self.pixels,
            scale: self.scale,
        }
    }
}

impl Scale {
    /// How the window of `logical` pixels draws at this scale; the fractional one only where the
    /// surface has a viewport.
    fn drawn(self, logical: [u32; 2], viewport: bool) -> Scaled {
        let logical = logical.map(|side| side.max(1));
        match (self.fractional.filter(|_| viewport), self.integer) {
            (Some(fraction), _) if fraction > 0 => {
                let scale = f64::from(fraction) / 120.0;
                Scaled {
                    // Rounded half away from zero, as the protocol asks of a toplevel.
                    pixels: logical.map(|side| pixels(f64::from(side) * scale)),
                    scale,
                    buffer_scale: 1,
                    destination: Some(logical),
                }
            }
            (_, Some(integer)) if integer > 1 => Scaled {
                pixels: logical.map(|side| side.saturating_mul(integer.unsigned_abs())),
                scale: f64::from(integer),
                buffer_scale: integer,
                destination: None,
            },
            _ => Scaled {
                pixels: logical,
                scale: 1.0,
                buffer_scale: 1,
                destination: None,
            },
        }
    }
}

/// The window's geometry and regions on its surface, in the surface's logical pixels, each
/// rectangle `[x, y, width, height]`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Regions {
    /// The window within the surface: xdg-shell's window geometry.
    geometry: [i32; 4],
    /// Where the pointer reaches the window: the window and its edges' reach.
    input: [i32; 4],
    /// Where the image is opaque: the window less the squares of its rounded corners.
    opaque: Vec<[i32; 4]>,
}

impl Regions {
    /// The regions of a window of `logical` pixels, the host's bar included, of `shape`.
    fn of([width, height]: [u32; 2], shape: Shape) -> Self {
        let Shape {
            margins,
            reach,
            radii,
        } = shape;
        let (width, height) = (side(width), side(height));
        let (left, top) = (side(margins.left), side(margins.top));
        let reach_of = |reach: u32, margin: u32| side(reach.min(margin));
        let (reach_left, reach_top) = (
            reach_of(reach.left, margins.left),
            reach_of(reach.top, margins.top),
        );
        let input = [
            left - reach_left,
            top - reach_top,
            width
                .saturating_add(reach_left)
                .saturating_add(reach_of(reach.right, margins.right)),
            height
                .saturating_add(reach_top)
                .saturating_add(reach_of(reach.bottom, margins.bottom)),
        ];
        // A corner's square no larger than half the window, so that the rectangles stay whole.
        let [top_left, top_right, bottom_right, bottom_left] =
            radii.map(|radius| side(radius).min(width / 2).min(height / 2));
        let top_band = top_left.max(top_right);
        let bottom_band = bottom_left.max(bottom_right);
        let opaque = [
            [left + top_left, top, width - top_left - top_right, top_band],
            [left, top + top_band, width, height - top_band - bottom_band],
            [
                left + bottom_left,
                top + height - bottom_band,
                width - bottom_left - bottom_right,
                bottom_band,
            ],
        ]
        .into_iter()
        .filter(|&[_, _, width, height]| width > 0 && height > 0)
        .collect();
        Self {
            geometry: [left, top, width, height],
            input,
            opaque,
        }
    }
}

/// `logical` with `shape`'s margins around it: the surface's size, in logical pixels.
fn with_margins([width, height]: [u32; 2], shape: Option<Shape>) -> [u32; 2] {
    let margins = shape.map(|shape| shape.margins).unwrap_or_default();
    [
        width
            .saturating_add(margins.left)
            .saturating_add(margins.right),
        height
            .saturating_add(margins.top)
            .saturating_add(margins.bottom),
    ]
}

/// `size` with the host's bar of `bar` logical pixels above it.
fn with_bar([width, height]: [u32; 2], bar: u32) -> [u32; 2] {
    [width, height.saturating_add(bar)]
}

/// xdg-shell's edge of `edge`.
fn resize_edge(edge: Edge) -> xdg_toplevel::ResizeEdge {
    use xdg_toplevel::ResizeEdge;
    match edge {
        Edge::Top => ResizeEdge::Top,
        Edge::Bottom => ResizeEdge::Bottom,
        Edge::Left => ResizeEdge::Left,
        Edge::Right => ResizeEdge::Right,
        Edge::TopLeft => ResizeEdge::TopLeft,
        Edge::TopRight => ResizeEdge::TopRight,
        Edge::BottomLeft => ResizeEdge::BottomLeft,
        Edge::BottomRight => ResizeEdge::BottomRight,
    }
}

/// A side in whole pixels, rounded half away from zero, one at least.
fn pixels(side: f64) -> u32 {
    let side = side.round();
    if side >= f64::from(u32::MAX) {
        u32::MAX
    } else {
        (side as u32).max(1)
    }
}

impl Drop for Objects {
    fn drop(&mut self) {
        // The decoration goes before its toplevel, as xdg-decoration asks; the scale's objects
        // before their surface.
        if let Some(decoration) = self.decoration.take() {
            decoration.destroy();
        }
        if let Some((fractional, viewport)) = self.fractional.take() {
            fractional.destroy();
            viewport.destroy();
        }
        self.toplevel.destroy();
        self.xdg_surface.destroy();
        self.surface.destroy();
    }
}

/// What a window's surface was last asked.
struct Sent {
    /// Its buffer's scale.
    buffer_scale: i32,
    /// Its viewport's destination, none unset.
    destination: Option<[u32; 2]>,
    /// The window's size and shape that its geometry and regions were made of, none before.
    shaped: Option<([u32; 2], Shape)>,
}

/// A window of the layer.
struct Window {
    id: WindowId,
    reader: Reader,
    objects: Objects,
    /// The window's surface, which `objects` keeps live.
    surface: NonNull<std::ffi::c_void>,
    app_id: String,
    /// Whether the compositor configured it once: the host is told it sized then.
    sized: bool,
    /// The window's size in logical pixels, as the compositor last chose it.
    logical: [u32; 2],
    /// Its size the last time that it neither filled its display nor was maximized or tiled, which
    /// it takes again when the compositor leaves it its size, as it restores it.
    floating: [u32; 2],
    /// The size that the window opened at and the smallest that the host allows, the content's,
    /// in logical pixels, to which the host's bar is added where it draws one.
    content: ([u32; 2], Option<[u32; 2]>),
    /// The height of the host's bar, in logical pixels, where it draws one ([`Opening::bar`]).
    bar: u32,
    /// Whether the host draws the window's bar, as the layer last applied it to its sizes.
    host_bar: bool,
    /// The scale that the compositor prefers, and how the window draws now.
    scale: Scale,
    scaled: Scaled,
    /// The shape of the frame that the host draws, once it gives one ([`crate::Layer::set_shape`]).
    shape: Option<Shape>,
    /// What the surface was last asked, which a commit applied or the next applies.
    sent: Sent,
    /// The number of the next image presented.
    next_image: u64,
}

/// The layer on Wayland: its connection, its windows and its loop's state.
pub(crate) struct Platform {
    /// Dropped first: their objects go before the globals that made them.
    windows: Vec<Window>,
    globals: Globals,
    told: Told,
    queue: EventQueue<Told>,
    handle: QueueHandle<Told>,
    connection: Connection,
    waits: Waits,
    asks: Arc<Asks>,
    suspends: Suspends,
    /// libwayland's display, which `connection` keeps live.
    display: NonNull<std::ffi::c_void>,
    /// The windows sized since the core last asked, with how each draws.
    sized: Vec<(WindowId, Drawn)>,
    /// The name of the next window opened.
    next: WindowId,
}

impl Platform {
    /// Connects to the compositor, opens the first window of `opening`, waits for its first
    /// configure, and sets the termination's handler.
    pub(crate) fn open(opening: Opening) -> Result<Self, Error> {
        let waits = Waits::new().map_err(|cause| Error::new("the loop's waits", cause))?;
        let asks = Asks::new(waits.notifier());
        let connection = Connection::connect_to_env()
            .map_err(|cause| Error::new("no Wayland compositor answers", cause))?;
        let (globals, queue) = registry_queue_init::<Told>(&connection)
            .map_err(|cause| Error::new("the compositor's globals", cause))?;
        let handle = queue.handle();
        let mut told = Told::new();
        let bound = Self::globals(&globals, &handle)?;
        told.cursor.manager = globals.bind(&handle, 1..=1, ()).ok();
        if told.cursor.manager.is_none() {
            tracing::info!(
                "the compositor gives no wp_cursor_shape_v1: its own cursor shows over the windows"
            );
        }
        told.clipboard.manager = globals.bind(&handle, 1..=3, ()).ok();
        if told.clipboard.manager.is_none() {
            tracing::warn!("the compositor gives no wl_data_device_manager: no copy, no paste");
        }
        told.text.manager = globals.bind(&handle, 1..=2, ()).ok();
        if told.text.manager.is_none() {
            tracing::info!("the compositor gives no zwp_text_input_v3: no input method writes");
        }
        protocol::bind_globals(
            &mut told,
            globals.registry(),
            &globals.contents().clone_list(),
            &handle,
        );
        let Some(display) = NonNull::new(connection.backend().display_ptr().cast()) else {
            return Err(Error("the compositor's display has no object".to_owned()));
        };
        let mut platform = Self {
            windows: Vec::new(),
            globals: bound,
            told,
            queue,
            handle,
            connection,
            waits,
            asks,
            suspends: Suspends::new(),
            display,
            sized: Vec::new(),
            next: WindowId::FIRST,
        };
        let first = platform.make_window(opening)?;
        activate_at_start(&platform.globals, &platform.windows[0].objects);
        // The first configure comes after the first commit, without an image; it is acknowledged
        // at the first turn, whose image shows it. Nothing else waits on the first window.
        while platform
            .told
            .window_mut(first)
            .is_some_and(|told| told.configure.is_none())
        {
            platform
                .queue
                .blocking_dispatch(&mut platform.told)
                .map_err(|cause| Error::new("the compositor's first configure", cause))?;
        }
        wake::on_termination(&platform.asks);
        Ok(platform)
    }

    /// Binds the globals that the windows are made from.
    fn globals(globals: &GlobalList, handle: &QueueHandle<Told>) -> Result<Globals, Error> {
        let compositor = globals
            .bind(handle, 1..=6, ())
            .map_err(|cause| Error::new("the compositor gives no wl_compositor", cause))?;
        let base = globals
            .bind(handle, 1..=7, ())
            .map_err(|cause| Error::new("the compositor gives no xdg_wm_base", cause))?;
        let decorations = globals.bind(handle, 1..=1, ()).ok();
        if decorations.is_none() {
            tracing::info!(
                "the compositor gives no xdg-decoration: the host draws the windows' bar"
            );
        }
        let viewporter: Option<wp_viewporter::WpViewporter> = globals.bind(handle, 1..=1, ()).ok();
        let fractional: Option<wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1> =
            globals.bind(handle, 1..=1, ()).ok();
        let fractional = match (fractional, viewporter) {
            (Some(fractional), Some(viewporter)) => Some((fractional, viewporter)),
            (fractional, viewporter) => {
                if let Some(fractional) = fractional {
                    fractional.destroy();
                }
                if let Some(viewporter) = viewporter {
                    viewporter.destroy();
                }
                None
            }
        };
        let presentation = globals.bind(handle, 1..=2, ()).ok();
        if presentation.is_none() {
            tracing::info!(
                "the compositor gives no wp_presentation: the windows' frames start on its \
                 signal, their time on its grid"
            );
        }
        Ok(Globals {
            compositor,
            base,
            decorations,
            fractional,
            activation: globals.bind(handle, 1..=1, ()).ok(),
            presentation,
        })
    }

    /// Makes a window of `opening`, asks for its bar, and commits its surface, which the
    /// compositor configures: its name.
    fn make_window(&mut self, opening: Opening) -> Result<WindowId, Error> {
        let id = self.next;
        self.next = id.next();
        let (globals, handle) = (&self.globals, &self.handle);
        let surface = globals.compositor.create_surface(handle, id);
        let fractional = globals.fractional.as_ref().map(|(manager, viewporter)| {
            (
                manager.get_fractional_scale(&surface, handle, id),
                viewporter.get_viewport(&surface, handle, ()),
            )
        });
        let xdg_surface = globals.base.get_xdg_surface(&surface, handle, id);
        let toplevel = xdg_surface.get_toplevel(handle, id);
        toplevel.set_title(without_nul(&opening.title));
        let app_id = without_nul(&opening.app_id);
        toplevel.set_app_id(app_id.clone());
        // Without xdg-decoration, the host draws the bar; with it, the compositor says before
        // the first configure, and the sizes follow then.
        let host_bar = globals.decorations.is_none() && opening.bar > 0;
        let bar = if host_bar { opening.bar } else { 0 };
        let [width, height] = with_bar(opening.min_size.unwrap_or([0, 0]), bar);
        toplevel.set_min_size(side(width), side(height));
        if opening.fullscreen {
            toplevel.set_fullscreen(None);
        }
        let decoration = globals.decorations.as_ref().map(|manager| {
            let decoration = manager.get_toplevel_decoration(&toplevel, handle, id);
            decoration.set_mode(zxdg_toplevel_decoration_v1::Mode::ServerSide);
            decoration
        });
        let Some(pointer) = NonNull::new(surface.id().as_ptr().cast()) else {
            return Err(Error("the window's surface has no object".to_owned()));
        };
        let objects = Objects {
            surface,
            xdg_surface,
            toplevel,
            decoration,
            fractional,
        };
        objects.surface.commit();
        let scale = Scale::default();
        self.told.opened(id);
        let logical = with_bar(opening.size, bar);
        self.windows.push(Window {
            id,
            reader: Reader::new(self.asks.waker()),
            scaled: scale.drawn(logical, objects.fractional.is_some()),
            shape: None,
            sent: Sent {
                buffer_scale: 1,
                destination: None,
                shaped: None,
            },
            objects,
            surface: pointer,
            app_id,
            sized: false,
            logical,
            floating: logical,
            content: (opening.size, opening.min_size),
            bar: opening.bar,
            host_bar,
            scale,
            next_image: 0,
        });
        Ok(id)
    }

    fn window(&self, window: WindowId) -> Option<&Window> {
        self.windows.iter().find(|each| each.id == window)
    }

    /// `window`'s toplevel, the seat and the serial of `pointer`'s press on it, which a move, a
    /// resize or the window's menu names; none without a press there, which the compositor would
    /// refuse.
    fn press_on(
        &self,
        window: WindowId,
        pointer: Pointer,
    ) -> Option<(xdg_toplevel::XdgToplevel, wl_seat::WlSeat, u32)> {
        let serial = self.told.press_of(window, pointer)?;
        let seat = self.told.seat.as_ref()?.proxy.clone();
        let toplevel = self.window(window)?.objects.toplevel.clone();
        Some((toplevel, seat, serial))
    }

    /// The compositor takes `pointer`'s press on `window`: the request goes at once, before the
    /// press is let go, which would make the compositor refuse it, and a finger leaves the window.
    fn press_taken(&mut self, window: WindowId, pointer: Pointer) {
        self.flush();
        self.told.press_taken(window, pointer, clock::now());
    }

    /// Sends what waits to the compositor now; a full socket sends it at the next wait.
    fn flush(&self) {
        if let Err(error) = self.connection.flush() {
            tracing::debug!(%error, "a request waits for the next turn");
        }
    }

    /// The physical pixels per logical one that `window` draws at.
    fn scale_of(&self, window: WindowId) -> f64 {
        self.window(window)
            .map_or(1.0, |window| window.scaled.scale)
    }

    fn window_mut(&mut self, window: WindowId) -> Option<&mut Window> {
        self.windows.iter_mut().find(|each| each.id == window)
    }

    /// What came to `window`: its configure acknowledged, how it draws at its new size or scale,
    /// which the next present's commit carries; the window told sized at its first configure.
    fn window_happened(&mut self, at: usize) -> WindowHappened {
        let window = &mut self.windows[at];
        let Some(told) = self.told.window_mut(window.id) else {
            return WindowHappened::default();
        };
        // Where the compositor gives no xdg-decoration, or leaves the window its own bar.
        let host_bar = window.bar > 0
            && told
                .decorated
                .map_or(window.objects.decoration.is_none(), |server| !server);
        if host_bar != window.host_bar {
            window.host_bar = host_bar;
            let bar = if host_bar { window.bar } else { 0 };
            let [width, height] = with_bar(window.content.1.unwrap_or([0, 0]), bar);
            window
                .objects
                .toplevel
                .set_min_size(side(width), side(height));
            if !window.sized {
                window.logical = with_bar(window.content.0, bar);
                window.floating = window.logical;
            }
        }
        let allows = told.allows.unwrap_or(Allows::ALL);
        let configured = told.configure.take().map(|configure| {
            window.objects.xdg_surface.ack_configure(configure.serial);
            let toplevel = configure.toplevel;
            let floating = !toplevel.fullscreen
                && !toplevel.maximized
                && toplevel.tiled == crate::Tiled::default();
            match toplevel.size {
                Some(size) => {
                    window.logical = size;
                    if floating {
                        window.floating = size;
                    }
                }
                // Left to the window, as it leaves a maximized or full screen state: the size
                // that it had before.
                None if floating => window.logical = window.floating,
                None => {}
            }
            Configured {
                size: window.logical,
                fullscreen: toplevel.fullscreen,
                maximized: toplevel.maximized,
                tiled: toplevel.tiled,
                active: toplevel.active,
                host_bar,
                allows,
                // The compositor draws nothing around the host's bar.
                platform_frame: false,
            }
        });
        let fractional = told.fractional_scale;
        let id = window.id;
        let mut happened = WindowHappened {
            configured,
            drawn: None,
            close_asked: std::mem::take(&mut told.close),
            signal: told.signal.take(),
            presentations: std::mem::take(&mut told.presentations),
            // The compositor keeps the window's image, but takes the box of an input that starts
            // after it with the next one.
            exposed: self.told.text.unplaced.take_if(|at| *at == id).is_some(),
            reader: window.reader.take(),
        };
        window.scale = Scale {
            fractional,
            integer: self.told.integer_scale(id),
        };
        let window = &mut self.windows[at];
        let rescaled = window.rescale();
        if let Some(told) = self.told.window_mut(id) {
            told.scale = window.scaled.scale;
        }
        if !window.sized {
            if happened.configured.is_some() {
                window.sized = true;
                self.sized.push((id, window.scaled.drawn()));
            }
        } else if rescaled {
            happened.drawn = Some(window.scaled.drawn());
        }
        happened
    }

    /// Waits until the compositor sent something, which it reads, the loop is woken, `deadline`
    /// passes, a key held repeats, or a read of the clipboard ends. The clipboard's text moves
    /// through its pipes within the wait, which a pipe ready alone does not end.
    fn wait_for(&mut self, deadline: Option<Instant>) -> Result<(), Error> {
        let deadline = deadline
            .into_iter()
            .chain(self.told.keys.repeat.deadline())
            .min();
        self.told.text.flush(&self.connection, &self.handle);
        loop {
            // Events already read, by Vulkan's driver among others, are dispatched first.
            let Some(guard) = self.queue.prepare_read() else {
                return Ok(());
            };
            // A full socket: the wait ends too once it can be written to, and the next turn sends
            // what waits.
            let full = match self.connection.flush() {
                Ok(()) => false,
                Err(wayland_client::backend::WaylandError::Io(error))
                    if error.kind() == std::io::ErrorKind::WouldBlock =>
                {
                    true
                }
                Err(cause) => return Err(Error::new("the connection to the compositor", cause)),
            };
            let transfers = &mut self.told.clipboard.transfers;
            let readable = self
                .waits
                .wait(
                    guard.connection_fd(),
                    deadline.into_iter().chain(transfers.deadline()).min(),
                    full,
                    transfers.pipes(),
                )
                .map_err(|cause| Error::new("the loop's wait", cause))?;
            if readable {
                match guard.read() {
                    Ok(_) => {}
                    Err(wayland_client::backend::WaylandError::Io(error))
                        if error.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(cause) => {
                        return Err(Error::new("the connection to the compositor", cause));
                    }
                }
                return Ok(());
            }
            // Let go of before the pipes move: another thread's read waits for it.
            drop(guard);
            if self.waits.interrupted() || full || !transfers.under_way() {
                return Ok(());
            }
            transfers.advance(clock::now());
            if transfers.answered() {
                return Ok(());
            }
        }
    }
}

impl Window {
    /// How the window draws at its size, its margins around it, and the scale that the compositor
    /// prefers: whether it changed.
    fn rescale(&mut self) -> bool {
        let viewport = self.objects.fractional.is_some();
        let scaled = self
            .scale
            .drawn(with_margins(self.logical, self.shape), viewport);
        if scaled == self.scaled {
            return false;
        }
        self.scaled = scaled;
        true
    }

    /// Asks the surface, for the commit that follows, what changed since it was last asked: the
    /// buffer's scale, the viewport's destination, and the window's geometry and regions, which
    /// `compositor` makes.
    fn send(&mut self, compositor: &wl_compositor::WlCompositor, handle: &QueueHandle<Told>) {
        let sent = &mut self.sent;
        if self.scaled.buffer_scale != sent.buffer_scale {
            sent.buffer_scale = self.scaled.buffer_scale;
            self.objects.surface.set_buffer_scale(sent.buffer_scale);
        }
        if let Some((_, viewport)) = &self.objects.fractional
            && self.scaled.destination != sent.destination
        {
            sent.destination = self.scaled.destination;
            match sent.destination {
                Some([width, height]) => viewport.set_destination(side(width), side(height)),
                // Unset: the surface's size is its image's, divided by its buffer scale.
                None => viewport.set_destination(-1, -1),
            }
        }
        let Some(shape) = self.shape else {
            return;
        };
        if sent.shaped == Some((self.logical, shape)) {
            return;
        }
        let wanted = Regions::of(self.logical, shape);
        let [x, y, width, height] = wanted.geometry;
        self.objects
            .xdg_surface
            .set_window_geometry(x, y, width, height);
        let region = |rectangles: &[[i32; 4]]| {
            let region = compositor.create_region(handle, ());
            for &[x, y, width, height] in rectangles {
                region.add(x, y, width, height);
            }
            region
        };
        let input = region(&[wanted.input]);
        self.objects.surface.set_input_region(Some(&input));
        input.destroy();
        let opaque = region(&wanted.opaque);
        self.objects.surface.set_opaque_region(Some(&opaque));
        opaque.destroy();
        sent.shaped = Some((self.logical, shape));
    }
}

impl running::Platform for Platform {
    /// Reads what the compositor sent and what other threads asked since the last turn: each
    /// window's configure acknowledged, and how it draws at its size and scale, which the surface
    /// is asked just before the next present ([`Window::send`]).
    fn happened(&mut self) -> Result<Happened, Error> {
        // Before what other threads ask is read: one that asks after it was read wakes the loop
        // again, where a wake taken later than what it brings would lose it.
        let (woken, terminated) = (self.asks.take_woken(), self.asks.take_terminated());
        // Before the events are timed: their anchor is made again after a suspend.
        let resumed = self.suspends.resumed();
        if resumed.is_some() {
            self.told.resumed();
        }
        self.queue
            .dispatch_pending(&mut self.told)
            .map_err(|cause| Error::new("the connection to the compositor", cause))?;
        let now = clock::now();
        self.told.repeat(now);
        self.told.clipboard.transfers.advance(now);
        for (window, token) in std::mem::take(&mut self.told.tokens) {
            if let (Some(activation), Some(window)) =
                (&self.globals.activation, self.window(window))
            {
                activation.activate(token, &window.objects.surface);
            }
        }
        for &(_, window, ref input) in &self.told.inputs {
            if let (&Input::Focus(focused), Some(window)) = (
                input,
                self.windows.iter_mut().find(|each| each.id == window),
            ) {
                window.reader.focus(focused);
            }
        }
        let mut windows = Vec::new();
        for at in 0..self.windows.len() {
            let happened = self.window_happened(at);
            let WindowHappened {
                configured,
                drawn,
                close_asked,
                signal,
                presentations,
                exposed,
                reader,
            } = &happened;
            if configured.is_some()
                || drawn.is_some()
                || *close_asked
                || signal.is_some()
                || !presentations.is_empty()
                || *exposed
                || reader.is_some()
            {
                windows.push((self.windows[at].id, happened));
            }
        }
        Ok(Happened {
            inputs: std::mem::take(&mut self.told.inputs),
            windows,
            terminated,
            woken,
            resumed,
            reopened: false,
            more: false,
            clipboard: self.told.clipboard.transfers.take_answers(),
        })
    }

    /// Waits for the compositor, a wake, `deadline` or the next repeat of a key held, then reads
    /// what the compositor sent ([`Platform::wait_for`]).
    fn wait(
        &mut self,
        deadline: Option<Instant>,
        _: &mut dyn running::Turn,
    ) -> Result<running::Waited, Error> {
        self.wait_for(deadline)?;
        Ok(running::Waited::Ready)
    }

    fn write_clipboard(&mut self, text: String) {
        let serial = self.told.serial;
        let focused = self.told.keys.focused();
        self.told
            .clipboard
            .copy(text, serial, focused, &self.handle);
        // At once: how long the program's end waits is counted from the copy.
        self.flush();
    }

    fn read_clipboard(&mut self) -> Option<ClipboardRead> {
        self.told.clipboard.read(&self.connection, &self.handle)
    }

    fn start_text(&mut self, window: WindowId, field: TextField) -> Option<TextStart> {
        let scale = self.scale_of(window);
        let to = (&self.connection, &self.handle);
        self.told.text.start(to, window, field, scale)
    }

    fn update_text(&mut self, window: WindowId, field: TextField, cause: TextCause) {
        let scale = self.scale_of(window);
        self.told.text.update(window, field, scale, cause);
    }

    fn stop_text(&mut self, window: WindowId) {
        let to = (&self.connection, &self.handle);
        self.told.text.stop(to, window);
    }

    fn end(&mut self) {
        // The person sees the program gone at once.
        for window in std::mem::take(&mut self.windows) {
            self.stop_text(window.id);
            self.told.closed(window.id);
        }
        let ending = clock::now();
        while let Some(until) = self.told.clipboard.end_waits(ending, clock::now()) {
            let waited = self
                .wait_for(Some(until))
                .and_then(|()| self.happened().map(drop));
            if let Err(error) = waited {
                tracing::debug!(%error, "the program ends without handing its copy over");
                return;
            }
        }
    }

    fn sized(&mut self) -> Vec<(WindowId, Drawn)> {
        std::mem::take(&mut self.sized)
    }

    /// Makes the window and commits its surface: its first configure comes at a later turn, which
    /// tells it sized.
    fn open(&mut self, opening: Opening) -> Result<WindowId, Error> {
        self.make_window(opening)
    }

    fn has(&self, window: WindowId) -> bool {
        self.window(window).is_some()
    }

    fn destroy(&mut self, window: WindowId) {
        self.stop_text(window);
        self.told.closed(window);
        self.sized.retain(|(each, _)| *each != window);
        // Its objects go as it drops.
        self.windows.retain(|each| each.id != window);
    }

    /// The display's and the window's surface's pointers, which the platform keeps live until the
    /// window is destroyed.
    fn raw_handles(&self, window: WindowId) -> Option<(RawDisplayHandle, RawWindowHandle)> {
        let window = self.window(window)?;
        Some((
            RawDisplayHandle::Wayland(WaylandDisplayHandle::new(self.display)),
            RawWindowHandle::Wayland(WaylandWindowHandle::new(window.surface)),
        ))
    }

    fn now(&self) -> Instant {
        clock::now()
    }

    fn waker(&self) -> Waker {
        self.asks.waker()
    }

    fn update_reader(&mut self, window: WindowId, update: TreeUpdate) {
        if let Some(window) = self.window_mut(window) {
            window.reader.update(update);
        }
    }

    fn reader_space(&self, window: WindowId) -> Affine {
        self.window(window).map_or(Affine::IDENTITY, |window| {
            let margins = window.shape.unwrap_or_default().margins;
            let corner = Vec2::new(f64::from(margins.left), f64::from(margins.top));
            Affine::translate(-corner) * Affine::scale(1.0 / window.scaled.scale)
        })
    }

    fn set_title(&mut self, window: WindowId, title: &str) {
        if let Some(window) = self.window(window) {
            window.objects.toplevel.set_title(without_nul(title));
        }
    }

    /// The minimum size is the surface's state, which the next commit applies: an image must
    /// follow.
    fn set_min_size(&mut self, window: WindowId, size: Option<[u32; 2]>) -> bool {
        let Some(window) = self.window_mut(window) else {
            return false;
        };
        window.content.1 = size;
        let bar = if window.host_bar { window.bar } else { 0 };
        let [width, height] = with_bar(size.unwrap_or([0, 0]), bar);
        window
            .objects
            .toplevel
            .set_min_size(side(width), side(height));
        true
    }

    fn set_fullscreen(&mut self, window: WindowId, fullscreen: bool) {
        let Some(window) = self.window(window) else {
            return;
        };
        if fullscreen {
            window.objects.toplevel.set_fullscreen(None);
        } else {
            window.objects.toplevel.unset_fullscreen();
        }
    }

    fn set_cursor(&mut self, window: WindowId, shape: CursorShape) {
        self.told.cursor.set(window, shape);
    }

    fn start_move(&mut self, window: WindowId, pointer: Pointer) {
        let Some((toplevel, seat, serial)) = self.press_on(window, pointer) else {
            return;
        };
        toplevel._move(&seat, serial);
        self.press_taken(window, pointer);
    }

    fn start_resize(&mut self, window: WindowId, pointer: Pointer, edge: Edge) {
        let Some((toplevel, seat, serial)) = self.press_on(window, pointer) else {
            return;
        };
        toplevel.resize(&seat, serial, resize_edge(edge));
        self.press_taken(window, pointer);
    }

    fn show_menu(&mut self, window: WindowId, pointer: Pointer, [x, y]: [f32; 2]) {
        let Some((toplevel, seat, serial)) = self.press_on(window, pointer) else {
            return;
        };
        // In the surface's logical pixels.
        let scale = self.scale_of(window);
        let logical = |at: f32| (f64::from(at) / scale).round() as i32;
        toplevel.show_window_menu(&seat, serial, logical(x), logical(y));
        self.flush();
    }

    fn set_maximized(&mut self, window: WindowId, maximized: bool) {
        let Some(window) = self.window(window) else {
            return;
        };
        if maximized {
            window.objects.toplevel.set_maximized();
        } else {
            window.objects.toplevel.unset_maximized();
        }
    }

    fn minimize(&mut self, window: WindowId) {
        if let Some(window) = self.window(window) {
            window.objects.toplevel.set_minimized();
        }
    }

    /// The window's shape, its scale and its size go with the frame callback, on the commit of
    /// the image presented next.
    fn ask_signal(&mut self, window: WindowId) -> u64 {
        let handle = self.handle.clone();
        let presentation = self.globals.presentation.clone();
        let compositor = self.globals.compositor.clone();
        // The input method's box goes with the image that shows it there.
        self.told.text.flush(&self.connection, &self.handle);
        let Some(window) = self.window_mut(window) else {
            return 0;
        };
        window.send(&compositor, &handle);
        let image = window.next_image;
        window.next_image += 1;
        window.objects.surface.frame(&handle, window.id);
        if let Some(presentation) = presentation {
            presentation.feedback(&window.objects.surface, &handle, (window.id, image));
        }
        image
    }

    fn set_shape(&mut self, window: WindowId, shape: Shape) -> Option<Drawn> {
        let window = self.window_mut(window)?;
        if window.shape != Some(shape) {
            window.shape = Some(shape);
            window.rescale();
        }
        Some(window.scaled.drawn())
    }

    /// Asks the compositor for a token that activates the window, which comes back to the loop
    /// (`Told::tokens`): bringing it to the front names the person's last press, asking for
    /// attention names none.
    fn activate(&mut self, window: WindowId, activation: Activation) {
        let Some(manager) = &self.globals.activation else {
            // Told once: the next requests do nothing as well.
            static TOLD: std::sync::Once = std::sync::Once::new();
            TOLD.call_once(|| {
                tracing::info!(
                    "the compositor gives no xdg_activation_v1: the windows' requests do nothing"
                );
            });
            return;
        };
        let Some(window) = self.window(window) else {
            return;
        };
        let token = manager.get_activation_token(&self.handle, window.id);
        if activation == Activation::Front
            && let (Some(serial), Some(seat)) = (self.told.serial, &self.told.seat)
        {
            token.set_serial(serial, &seat.proxy);
        }
        token.set_app_id(window.app_id.clone());
        token.set_surface(&window.objects.surface);
        token.commit();
    }
}

/// Activates the window with the token that started the program, if the environment holds one:
/// the launcher that started it lets it take the focus so. The variable stays set: a token is
/// spent once, so a program that the application starts in turn and that reads it is refused.
fn activate_at_start(globals: &Globals, objects: &Objects) {
    let token = std::env::var("XDG_ACTIVATION_TOKEN").unwrap_or_default();
    if token.is_empty() {
        return;
    }
    match &globals.activation {
        Some(activation) => activation.activate(token, &objects.surface),
        None => tracing::info!(
            "the compositor gives no xdg_activation_v1: the start's token goes unused"
        ),
    }
}

/// `text` as a request carries it: its library panics at a NUL, where the protocol's texts end. A
/// space takes its place, as many bytes.
fn without_nul(text: &str) -> String {
    text.replace('\0', " ")
}

/// A side of a size for the protocol, which counts in `i32`: zero for none.
fn side(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_draws_at_the_fractional_scale_through_its_viewport() {
        let scale = Scale {
            fractional: Some(180),
            integer: Some(2),
        };
        // 1.5: 721 × 1.5 is 1081.5, rounded away from zero.
        assert_eq!(
            scale.drawn([721, 480], true),
            Scaled {
                pixels: [1082, 720],
                scale: 1.5,
                buffer_scale: 1,
                destination: Some([721, 480]),
            }
        );
        // Without a viewport, the integer scale, through the buffer's.
        assert_eq!(
            scale.drawn([721, 480], false),
            Scaled {
                pixels: [1442, 960],
                scale: 2.0,
                buffer_scale: 2,
                destination: None,
            }
        );
    }

    #[test]
    fn a_frames_margins_join_the_image_rounded_once() {
        let scale = Scale {
            fractional: Some(180),
            integer: None,
        };
        let shape = Shape {
            margins: crate::Margins {
                top: 25,
                bottom: 25,
                left: 25,
                right: 25,
            },
            ..Shape::default()
        };
        let surface = with_margins([721, 480], Some(shape));
        assert_eq!(surface, [771, 530]);
        // 771 × 1.5 is 1156.5, 1157 pixels; the window and its margins rounded apart would make
        // 1082 + 2 × 38, 1158.
        let scaled = scale.drawn(surface, true);
        assert_eq!(scaled.pixels, [1157, 795]);
        assert_eq!(scaled.destination, Some([771, 530]));
        assert_eq!(with_margins([721, 480], None), [721, 480]);
    }

    #[test]
    fn the_window_lies_in_its_margins_reached_by_its_edges_opaque_but_at_its_corners() {
        let margins = crate::Margins {
            top: 22,
            bottom: 26,
            left: 24,
            right: 24,
        };
        let reach = crate::Margins {
            top: 12,
            bottom: 12,
            left: 12,
            right: 12,
        };
        let shape = Shape {
            margins,
            reach,
            radii: [12; 4],
        };
        assert_eq!(
            Regions::of([720, 516], shape),
            Regions {
                geometry: [24, 22, 720, 516],
                input: [12, 10, 744, 540],
                opaque: vec![[36, 22, 696, 12], [24, 34, 720, 492], [36, 526, 696, 12]],
            }
        );
        // A tiled left side: no margin, no reach, its corners square.
        let tiled = Shape {
            margins: crate::Margins { left: 0, ..margins },
            reach: crate::Margins { left: 0, ..reach },
            radii: [0, 12, 12, 0],
        };
        assert_eq!(
            Regions::of([720, 516], tiled),
            Regions {
                geometry: [0, 22, 720, 516],
                input: [0, 10, 732, 540],
                opaque: vec![[0, 22, 708, 12], [0, 34, 720, 492], [0, 526, 708, 12]],
            }
        );
        // Maximized, or a solid frame: the window fills its surface, opaque, the pointer reaching
        // it all.
        assert_eq!(
            Regions::of([1920, 1080], Shape::default()),
            Regions {
                geometry: [0, 0, 1920, 1080],
                input: [0, 0, 1920, 1080],
                opaque: vec![[0, 0, 1920, 1080]],
            }
        );
        // A reach past its margin, and radii past half the window, held within them.
        let tiny = Shape {
            margins: crate::Margins {
                top: 4,
                bottom: 4,
                left: 4,
                right: 4,
            },
            reach,
            radii: [40; 4],
        };
        assert_eq!(
            Regions::of([20, 10], tiny),
            Regions {
                geometry: [4, 4, 20, 10],
                input: [0, 0, 28, 18],
                opaque: vec![[9, 4, 10, 5], [9, 9, 10, 5]],
            }
        );
    }

    #[test]
    fn without_a_scale_or_with_a_wrong_one_the_window_draws_at_one() {
        let one = Scaled {
            pixels: [720, 480],
            scale: 1.0,
            buffer_scale: 1,
            destination: None,
        };
        assert_eq!(Scale::default().drawn([720, 480], true), one);
        let wrong = Scale {
            fractional: Some(0),
            integer: Some(-3),
        };
        assert_eq!(wrong.drawn([720, 480], true), one);
        // A side of zero counts as one.
        assert_eq!(Scale::default().drawn([0, 0], false).pixels, [1, 1]);
        assert_eq!(pixels(f64::MAX), u32::MAX);
        assert_eq!(pixels(0.2), 1);
    }
}
