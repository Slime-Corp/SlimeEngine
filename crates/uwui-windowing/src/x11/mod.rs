//! uwui's platform layer on X11, on `x11rb` over libxcb loaded at run time
//! (`docs/adr/0270-uwuis-desktop-host-on-a-windowing-layer-of-its-own-cut-by-platform-m6d7-cut-in-six.md`,
//! `docs/adr/0311-m6d7b-cut-in-three-x11s-window-frames-and-pointer-first-on-x11rb.md`).
//!
//! It opens two connections to the server that `DISPLAY` names: its own, which makes the window
//! and reads every event; and Vulkan's driver's, which the window's raw handle gives, and which
//! the driver presents on from threads of its own. The layer never reads the driver's: it waits
//! on its own socket alone, which no other thread drains, so that no event of its own sits read
//! and unseen while the loop waits.
//!
//! - *The window*: its title (`_NET_WM_NAME` and `WM_NAME`), its class, the app id twice, its
//!   minimum size (`WM_NORMAL_HINTS`), filling the screen and maximized through `_NET_WM_STATE`,
//!   minimized through `WM_CHANGE_STATE`, its closing (`WM_DELETE_WINDOW`) told to the host
//!   rather than done, the window manager's pings answered, its process and machine named, its
//!   focus given by the window manager (`WM_HINTS`). Its size is the window manager's; without a
//!   window manager, as under Xvfb, it opens at the size asked and its requests do nothing.
//! - *Its scale*: the X resources' `Xft.dpi` over 96, the root window's `RESOURCE_MANAGER`, read
//!   again each time the window takes the keyboard's focus: following the property itself would
//!   wake the loop at each change of any property of the root window, as a status bar that writes
//!   the time each second. X11 counts in physical pixels: the window opens at its logical size
//!   times the scale, and keeps its pixels when the scale changes, its logical size following.
//! - *Activation*: `_NET_ACTIVE_WINDOW`, named by the person's last press, and
//!   `_NET_WM_STATE_DEMANDS_ATTENTION`; the start's `DESKTOP_STARTUP_ID` told ended, as the
//!   startup notification's specification asks.
//! - *Its frames' signal*: Present's notices, or the layer's own timer where the server gives no
//!   Present; when each image showed, where the driver presents through Present; the display's
//!   period from RandR (`frames`). A window unmapped, or covered whole where no compositor keeps
//!   it, holds its signal until it shows again; an exposed one asks to be drawn again.
//! - *The pointer*: XInput2's moves, buttons and wheel (`pointer`), each with the server's time
//!   anchored on the host's clock (`crate::anchor`); entering and leaving with their reception's.
//!   Its shapes, from the person's cursor theme (`cursor`).
//! - *Touch*: XInput 2.2's touches, each finger a pointer of its own (`crate::fingers`), with the
//!   server's times; where the server gives XInput 2.1 alone, none.
//! - *The keyboard*: its keymap, keys, modifiers and focus (`keyboard`), the keys with the server's
//!   times, the rest with their reception's.
//! - *The clipboard* (`clipboard`): the selection `CLIPBOARD`, its text given and read event by
//!   event within the loop's own wait.

mod clipboard;
mod cursor;
mod frames;
mod keyboard;
mod pointer;
mod touch;

use std::ffi::c_void;
use std::num::NonZeroU32;
use std::os::fd::AsFd;
use std::ptr::NonNull;
use std::sync::Arc;
use std::task::Waker;
use std::time::Duration;

use accesskit::{Rect, TreeUpdate};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle, XcbDisplayHandle, XcbWindowHandle};
use uwui_types::input::{ButtonState, CursorShape, Pointer};
use uwui_types::time::{EventTime, Instant};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::properties::{WmHints, WmSizeHints};
use x11rb::protocol::Event;
use x11rb::protocol::present::{self, ConnectionExt as _};
use x11rb::protocol::randr::{self, ConnectionExt as _};
use x11rb::protocol::xinput::{self, ConnectionExt as _};
use x11rb::protocol::xkb;
use x11rb::protocol::xproto::{
    self, AtomEnum, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, PropMode,
    Visibility, WindowClass,
};
use x11rb::resource_manager::Database;
use x11rb::wrapper::ConnectionExt as _;
use x11rb::xcb_ffi::XCBConnection;

use crate::anchor::Anchor;
use crate::clock::{self, Clock, Suspends};
use crate::fingers::Fingers;
use crate::readers::Reader;
use crate::wait::Waits;
use crate::wake::{self, Asks};
use crate::{
    Activation, ClipboardRead, Configured, Drawn, Edge, Error, Happened, Input, Opening,
    WindowHappened, WindowId, running,
};

use clipboard::Clipboard;
use cursor::Cursors;
use frames::Frames;
use keyboard::Keys;
use pointer::Pointers;

/// How far before its reception a time of Present may lie and still be read: a time further, or
/// after it, is not on this machine's clock, as from a server elsewhere, and the reception counts.
const PRESENT_TIME_RANGE: Duration = Duration::from_secs(1);

x11rb::atom_manager! {
    /// The atoms that the window's properties and messages name, and the clipboard's.
    Atoms: AtomsCookie {
        WM_PROTOCOLS,
        WM_DELETE_WINDOW,
        UTF8_STRING,
        _NET_WM_NAME,
        _NET_WM_PID,
        _NET_WM_PING,
        _NET_WM_STATE,
        _NET_WM_STATE_FULLSCREEN,
        _NET_WM_STATE_MAXIMIZED_VERT,
        _NET_WM_STATE_MAXIMIZED_HORZ,
        _NET_WM_STATE_DEMANDS_ATTENTION,
        _NET_ACTIVE_WINDOW,
        _NET_STARTUP_ID,
        _NET_STARTUP_INFO_BEGIN,
        _NET_STARTUP_INFO,
        _NET_SUPPORTING_WM_CHECK,
        WM_CHANGE_STATE,
        CLIPBOARD,
        CLIPBOARD_MANAGER,
        TARGETS,
        TIMESTAMP,
        MULTIPLE,
        SAVE_TARGETS,
        INCR,
        NULL,
        TEXT,
        TEXT_PLAIN: b"text/plain",
        TEXT_PLAIN_UTF8: b"text/plain;charset=utf-8",
        _UWUI_CLIPBOARD,
    }
}

/// `_NET_WM_STATE`'s actions, from the extended window manager hints.
const STATE_REMOVE: u32 = 0;
const STATE_ADD: u32 = 1;
/// `WM_CHANGE_STATE`'s state of a window minimized, from the inter-client conventions.
const ICONIC_STATE: u32 = 3;
/// A request's source in the extended window manager hints: an application.
const FROM_APPLICATION: u32 = 1;
/// XInput2's device id for every master device.
const ALL_MASTER_DEVICES: u16 = 1;
/// The server's focus that follows the pointer, as `GetInputFocus` names it.
const POINTER_ROOT: xproto::Window = 1;

/// The events of the clipboard read in one pass before the host has its turn, a megabyte of its
/// own text at most: a program that pastes its own long copy has always another waiting.
const CLIPBOARD_AT_A_TIME: usize = 2;

/// The X resources' dots per inch at a scale of 1, as Xft and the toolkits that read it count.
const DPI_AT_SCALE_ONE: f64 = 96.0;

/// The scales that `Xft.dpi` may give, beyond which it is held: a resource mistyped still leaves an
/// interface that the person can read and use.
const SCALES: (f64, f64) = (0.5, 8.0);

/// What reading the server's events found.
#[derive(Clone, Copy, Debug, Default)]
struct Read {
    /// Whether any came.
    any: bool,
    /// Whether any told the host something.
    told: bool,
}

/// What came to one window since the last turn, gathered from the events as they are read.
#[derive(Debug, Default)]
struct Gathered {
    configured: Option<Configured>,
    drawn: Option<Drawn>,
    close: bool,
    exposed: bool,
}

impl Gathered {
    /// How much is gathered: what changes as anything comes for the host.
    fn count(&self) -> usize {
        usize::from(self.configured.is_some())
            + usize::from(self.drawn.is_some())
            + usize::from(self.close)
            + usize::from(self.exposed)
    }
}

/// A window of the layer.
struct Window {
    id: WindowId,
    reader: Reader,
    /// Whether the screen readers that read the window must be told where it lies.
    place_stale: bool,
    window: xproto::Window,
    cursors: Cursors,
    frames: Frames,
    gathered: Gathered,
    /// The fingers on the window, by their device and XInput2's number of the touch.
    fingers: Fingers<(u16, u32)>,
    /// The display's period must be read again: the window moved, or the displays changed.
    period_stale: bool,
    /// The window's size in pixels, and whether it fills the screen.
    size: [u32; 2],
    fullscreen: bool,
    /// The smallest size that the person may give the window, in logical pixels.
    min_size: Option<[u32; 2]>,
    /// Whether the window is mapped, and whether it is covered whole.
    mapped: bool,
    covered: bool,
    /// The number of the next image presented.
    next_image: u64,
}

impl Window {
    /// The window's size or state changed, at `scale`: the next image shows it.
    fn configured(&mut self, scale: f64) {
        self.gathered.configured = Some(Configured::drawn_by_platform(
            self.size.map(|side| logical_of(side, scale)),
            self.fullscreen,
        ));
    }

    /// How the window draws now, at `scale`: its pixels.
    fn drawn(&self, scale: f64) -> Drawn {
        Drawn {
            pixels: self.size,
            scale,
        }
    }

    fn shown_changed(&mut self) {
        self.frames.set_shown(self.mapped && !self.covered);
    }
}

/// What the server gives the layer: XInput's version, Present and RandR.
#[derive(Clone, Copy, Debug)]
struct Extensions {
    /// Whether XInput 2.2 gives touch.
    touch: bool,
    present: bool,
    /// Whether RandR 1.3 tells the displays' modes and their changes.
    randr: bool,
}

/// The layer on X11: its connections, its windows and its loop's state.
pub(crate) struct Platform {
    connection: XCBConnection,
    /// Vulkan's driver's connection, which the windows' raw handles name.
    driver: XCBConnection,
    screen: i32,
    root: xproto::Window,
    root_visual: xproto::Visualid,
    atoms: Atoms,
    waits: Waits,
    asks: Arc<Asks>,
    suspends: Suspends,
    anchor: Anchor,
    pointers: Pointers,
    keys: Keys,
    extensions: Extensions,
    windows: Vec<Window>,
    /// The person's input, in order, with its times and its windows.
    inputs: Vec<(EventTime, WindowId, Input)>,
    /// The physical pixels per logical one, from `Xft.dpi`.
    scale: f64,
    /// The X resources' text last read, which the scale and the cursors' theme follow.
    resources: Vec<u8>,
    /// The server's time of the person's last press, which activation names.
    last_press: u32,
    /// The server's time of the person's last key, button or finger, down or up, which a copy
    /// names; none before the first.
    last_input: Option<u32>,
    clipboard: Clipboard,
    /// The clock that Present's times are on: Linux's monotonic one.
    present_clock: Option<Clock>,
    /// The windows opened since the core last asked, with how each draws.
    sized: Vec<(WindowId, Drawn)>,
    /// The name of the next window opened.
    next: WindowId,
}

impl Drop for Platform {
    fn drop(&mut self) {
        // The connections close as they drop, after the windows, which the server would destroy
        // with its connection anyway.
        for window in &self.windows {
            let _ = self.connection.destroy_window(window.window);
        }
        let _ = self.connection.flush();
    }
}

impl Platform {
    /// Connects to the server, opens the first window of `opening` and sets the termination's
    /// handler.
    pub(crate) fn open(opening: Opening) -> Result<Self, Error> {
        let waits = Waits::new().map_err(|cause| Error::new("the loop's waits", cause))?;
        let asks = Asks::new(waits.notifier());
        let (connection, screen) = XCBConnection::connect(None)
            .map_err(|cause| Error::new("no X server answers", cause))?;
        let (driver, _) = XCBConnection::connect(None)
            .map_err(|cause| Error::new("no X server answers the driver's connection", cause))?;
        let Some(setup_screen) = connection.setup().roots.get(screen) else {
            return Err(Error("the X server has no such screen".to_owned()));
        };
        let root = setup_screen.root;
        let root_visual = setup_screen.root_visual;
        let atoms = Atoms::new(&connection)
            .map_err(|cause| Error::new("the X server's atoms", cause))?
            .reply()
            .map_err(|cause| Error::new("the X server's atoms", cause))?;
        let resources = read_resources(&connection);
        let scale = scale_of(&Database::new_from_data(&resources));
        let keys = Keys::new(&connection);
        let mut pointers = Pointers::default();
        let extensions = extensions(&connection, &mut pointers)?;
        let mut platform = Self {
            connection,
            driver,
            screen: i32::try_from(screen).unwrap_or(0),
            root,
            root_visual,
            atoms,
            waits,
            asks,
            suspends: Suspends::new(),
            anchor: Anchor::default(),
            pointers,
            keys,
            extensions,
            windows: Vec::new(),
            inputs: Vec::new(),
            scale,
            resources,
            last_press: 0,
            last_input: None,
            clipboard: Clipboard::default(),
            present_clock: Clock::from_raw(1),
            sized: Vec::new(),
            next: WindowId::FIRST,
        };
        let startup = std::env::var("DESKTOP_STARTUP_ID").unwrap_or_default();
        platform.make_window(&opening, &startup)?;
        wake::on_termination(&platform.asks);
        Ok(platform)
    }

    /// Makes, describes and maps a window of `opening`, the start's id `startup` told ended
    /// through it where the environment names one: its name. It opens at the size asked, which
    /// the next turn tells, as a Wayland compositor's first configure.
    fn make_window(&mut self, opening: &Opening, startup: &str) -> Result<WindowId, Error> {
        let scale = self.scale;
        let size = opening
            .size
            .map(|side| pixels_of(side, scale).clamp(1, u32::from(u16::MAX)));
        let connection = &self.connection;
        let window = connection
            .generate_id()
            .map_err(|cause| Error::new("the window's id", cause))?;
        connection
            .create_window(
                x11rb::COPY_DEPTH_FROM_PARENT,
                window,
                self.root,
                0,
                0,
                side16(size[0]),
                side16(size[1]),
                0,
                WindowClass::INPUT_OUTPUT,
                self.root_visual,
                &CreateWindowAux::new()
                    // No background: the server paints nothing over the image before the next.
                    .background_pixmap(x11rb::NONE)
                    .bit_gravity(xproto::Gravity::NORTH_WEST)
                    .event_mask(
                        EventMask::STRUCTURE_NOTIFY
                            | EventMask::PROPERTY_CHANGE
                            | EventMask::VISIBILITY_CHANGE
                            | EventMask::EXPOSURE
                            // The keyboard's focus, which the server tells this way where
                            // XInput2 tells nothing, as for a move to an ancestor.
                            | EventMask::FOCUS_CHANGE,
                    ),
            )
            .map_err(|cause| Error::new("the window", cause))?;
        let id = self.next;
        self.next = id.next();
        let screen = usize::try_from(self.screen).unwrap_or(0);
        let mut cursors = Cursors::new(
            connection,
            screen,
            window,
            &Database::new_from_data(&self.resources),
        );
        // The arrow of the person's theme, in place of the root window's cursor.
        cursors.show(connection, CursorShape::Default);
        self.windows.push(Window {
            id,
            reader: Reader::new(self.asks.waker()),
            place_stale: false,
            window,
            cursors,
            frames: Frames::new(self.extensions.present),
            gathered: Gathered::default(),
            fingers: Fingers::default(),
            period_stale: true,
            size,
            fullscreen: false,
            min_size: opening.min_size,
            mapped: false,
            covered: false,
            next_image: 0,
        });
        let made = self
            .describe(window, opening, startup)
            .and_then(|()| self.select_input(window))
            .and_then(|()| {
                self.connection
                    .map_window(window)
                    .map(drop)
                    .map_err(|cause| Error::new("the window", cause))
            });
        if let Err(error) = made {
            running::Platform::destroy(self, id);
            return Err(error);
        }
        self.started(window, startup);
        self.connection
            .flush()
            .map_err(|cause| Error::new("the connection to the X server", cause))?;
        let made = self.window_mut(id).expect("made above");
        made.frames.set_shown(false);
        // The first turn tells the window's first size, as a Wayland compositor's first configure.
        made.configured(scale);
        let drawn = made.drawn(scale);
        self.sized.push((id, drawn));
        Ok(id)
    }

    fn window(&self, window: WindowId) -> Option<&Window> {
        self.windows.iter().find(|each| each.id == window)
    }

    fn window_mut(&mut self, window: WindowId) -> Option<&mut Window> {
        self.windows.iter_mut().find(|each| each.id == window)
    }

    /// The layer's window that the server names `window`.
    fn named(&self, window: xproto::Window) -> Option<WindowId> {
        self.windows
            .iter()
            .find(|each| each.window == window)
            .map(|each| each.id)
    }

    /// Gives `window` its properties: its title, class, process, protocols, minimum size, and
    /// whether it opens filling the screen; the start's id `startup`, where it names one.
    fn describe(
        &self,
        window: xproto::Window,
        opening: &Opening,
        startup: &str,
    ) -> Result<(), Error> {
        let failed = |cause| Error::new("the window's properties", cause);
        self.set_title_properties(window, &opening.title)
            .map_err(failed)?;
        // The instance's name, then the class's, each ended by a zero.
        let class = format!("{0}\0{0}\0", opening.app_id);
        let atoms = self.atoms;
        let connection = &self.connection;
        connection
            .change_property8(
                PropMode::REPLACE,
                window,
                AtomEnum::WM_CLASS,
                AtomEnum::STRING,
                class.as_bytes(),
            )
            .map_err(failed)?;
        connection
            .change_property32(
                PropMode::REPLACE,
                window,
                atoms.WM_PROTOCOLS,
                AtomEnum::ATOM,
                &[atoms.WM_DELETE_WINDOW, atoms._NET_WM_PING],
            )
            .map_err(failed)?;
        // The process, which a window manager may end when the window stops answering its pings,
        // with the machine that it runs on, without which its number means nothing.
        let machine = rustix::system::uname();
        connection
            .change_property8(
                PropMode::REPLACE,
                window,
                AtomEnum::WM_CLIENT_MACHINE,
                AtomEnum::STRING,
                machine.nodename().to_bytes(),
            )
            .map_err(failed)?;
        connection
            .change_property32(
                PropMode::REPLACE,
                window,
                atoms._NET_WM_PID,
                AtomEnum::CARDINAL,
                &[std::process::id()],
            )
            .map_err(failed)?;
        self.set_size_hints(window, opening.min_size)
            .map_err(failed)?;
        // The window manager gives the window the focus, which it takes as given, as ICCCM's
        // passive model asks.
        let mut hints = WmHints::new();
        hints.input = Some(true);
        hints.set(connection, window).map_err(failed)?;
        // Before the map, which a window manager reads it at, for its focus.
        if !startup.is_empty() {
            connection
                .change_property8(
                    PropMode::REPLACE,
                    window,
                    atoms._NET_STARTUP_ID,
                    atoms.UTF8_STRING,
                    startup.as_bytes(),
                )
                .map_err(failed)?;
        }
        if opening.fullscreen {
            // Before the window maps, the state is the property itself.
            connection
                .change_property32(
                    PropMode::REPLACE,
                    window,
                    atoms._NET_WM_STATE,
                    AtomEnum::ATOM,
                    &[atoms._NET_WM_STATE_FULLSCREEN],
                )
                .map_err(failed)?;
        }
        Ok(())
    }

    /// Selects the extensions' events of `window`: XInput2's pointer, keys and touch, Present's
    /// notices, RandR's changes.
    fn select_input(&self, window: xproto::Window) -> Result<(), Error> {
        let connection = &self.connection;
        let mut mask = xinput::XIEventMask::MOTION
            | xinput::XIEventMask::BUTTON_PRESS
            | xinput::XIEventMask::BUTTON_RELEASE
            | xinput::XIEventMask::ENTER
            | xinput::XIEventMask::LEAVE
            | xinput::XIEventMask::DEVICE_CHANGED
            | xinput::XIEventMask::KEY_PRESS
            | xinput::XIEventMask::KEY_RELEASE;
        if self.extensions.touch {
            mask |= xinput::XIEventMask::TOUCH_BEGIN
                | xinput::XIEventMask::TOUCH_UPDATE
                | xinput::XIEventMask::TOUCH_END;
        }
        connection
            .xinput_xi_select_events(
                window,
                &[xinput::EventMask {
                    deviceid: ALL_MASTER_DEVICES,
                    mask: vec![mask],
                }],
            )
            .map_err(|cause| Error::new("the pointer's and keyboard's events", cause))?;
        if self.extensions.present {
            let id = connection
                .generate_id()
                .map_err(|cause| Error::new("Present's events", cause))?;
            connection
                .present_select_input(id, window, present::EventMask::COMPLETE_NOTIFY)
                .map_err(|cause| Error::new("Present's events", cause))?;
        }
        if self.extensions.randr {
            connection
                .randr_select_input(
                    window,
                    randr::NotifyMask::SCREEN_CHANGE | randr::NotifyMask::CRTC_CHANGE,
                )
                .map_err(|cause| Error::new("RandR's events", cause))?;
        }
        Ok(())
    }

    /// Tells the launcher that started the program, through the startup notification's message,
    /// that its window opened, if the environment names the start, `id`. The variable stays set,
    /// as on Wayland.
    fn started(&mut self, window: xproto::Window, id: &str) {
        if id.is_empty() {
            return;
        }
        let message = startup_removal(id);
        for (index, chunk) in message.chunks(20).enumerate() {
            let mut data = [0_u8; 20];
            data[..chunk.len()].copy_from_slice(chunk);
            let kind = if index == 0 {
                self.atoms._NET_STARTUP_INFO_BEGIN
            } else {
                self.atoms._NET_STARTUP_INFO
            };
            let event = ClientMessageEvent::new(8, window, kind, data);
            let _ = self
                .connection
                .send_event(false, self.root, EventMask::PROPERTY_CHANGE, event);
        }
    }

    fn set_title_properties(
        &self,
        window: xproto::Window,
        title: &str,
    ) -> Result<(), x11rb::errors::ConnectionError> {
        for name in [self.atoms._NET_WM_NAME, AtomEnum::WM_NAME.into()] {
            self.connection.change_property8(
                PropMode::REPLACE,
                window,
                name,
                self.atoms.UTF8_STRING,
                title.as_bytes(),
            )?;
        }
        Ok(())
    }

    /// Tells the window manager the smallest size of `window`, `min_size` in logical pixels, in
    /// pixels at its scale.
    fn set_size_hints(
        &self,
        window: xproto::Window,
        min_size: Option<[u32; 2]>,
    ) -> Result<(), x11rb::errors::ConnectionError> {
        let mut hints = WmSizeHints::new();
        hints.min_size = min_size.map(|logical| {
            let [width, height] = logical.map(|side| pixels_of(side, self.scale));
            (side32(width), side32(height))
        });
        hints.set_normal_hints(&self.connection, window)?;
        Ok(())
    }

    /// Sends the root window a message of the extended window manager hints about `window`.
    fn tell_window_manager(&self, window: xproto::Window, kind: u32, data: [u32; 5]) {
        let event = ClientMessageEvent::new(32, window, kind, data);
        let _ = self.connection.send_event(
            false,
            self.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            event,
        );
    }

    /// How much the events read gathered.
    fn gathered(&self) -> usize {
        self.inputs.len()
            + self
                .windows
                .iter()
                .map(|window| window.gathered.count())
                .sum::<usize>()
    }

    /// Reads every event that the server sent, without waiting: whether any tells the host
    /// something, an input, a change of a window, or the frames' signal. Another client's
    /// property of the root window, a modifier held in another window, a window manager's ping, or
    /// a piece of the clipboard's text tell it nothing, unless a read of the clipboard ends. Past
    /// [`CLIPBOARD_AT_A_TIME`], leaves the rest for the next pass, and the host turns.
    fn read_events(&mut self) -> Result<Read, Error> {
        let mut read = Read::default();
        let mut moved = 0;
        while let Some(event) = self
            .connection
            .poll_for_event()
            .map_err(|cause| Error::new("the connection to the X server", cause))?
        {
            read.any = true;
            let now = clock::now();
            if self
                .clipboard
                .event(&self.connection, &self.atoms, &event, now)
            {
                moved += 1;
                if moved == CLIPBOARD_AT_A_TIME {
                    read.told = true;
                    break;
                }
                continue;
            }
            let frames = touches_frames(&event);
            let before = self.gathered();
            self.event(event, now);
            read.told |= frames || self.gathered() != before;
        }
        read.told |= self.clipboard.ends_wait(moved);
        Ok(read)
    }

    /// Sends every request, and reads every event, until none is left: whether any told the host
    /// something. Events come to libxcb's queue, unseen on the socket, while it waits for a reply
    /// or for a full socket to empty, and an event read may ask of the server: the socket tells
    /// all that comes only once a pass reads nothing.
    fn settle(&mut self) -> Result<bool, Error> {
        loop {
            self.connection
                .flush()
                .map_err(|cause| Error::new("the connection to the X server", cause))?;
            let read = self.read_events()?;
            self.tell_places();
            if read.told || !read.any {
                return Ok(read.told);
            }
        }
    }

    /// Tells the screen readers where each window that they read lies on the screen, where it may
    /// have moved: the server is asked nothing of a window that none reads.
    fn tell_places(&mut self) {
        let (connection, root) = (&self.connection, self.root);
        for window in &mut self.windows {
            if !window.reader.reads() || !std::mem::take(&mut window.place_stale) {
                continue;
            }
            match place(connection, root, window.window) {
                Ok(at) => {
                    let [x, y] = at.map(f64::from);
                    let [width, height] = window.size.map(f64::from);
                    window.reader.place(Rect::new(x, y, x + width, y + height));
                }
                Err(error) => {
                    tracing::warn!(%error, "where the window lies could not be read");
                }
            }
        }
    }

    /// Waits until the server sent something that tells the host something, the loop is woken,
    /// `deadline` passes, or a read of the clipboard ends. The clipboard's text moves within the
    /// wait, without ending it.
    fn wait_for(&mut self, deadline: Option<Instant>) -> Result<(), Error> {
        // Events that tell the host nothing, as another client's property of the root window,
        // leave the loop waiting, without a turn of the host: only a wake, the deadline, the
        // kernel's notice of a resume or a clock set, or an event that tells it something end the
        // wait.
        loop {
            if self.settle()? {
                return Ok(());
            }
            // At each step: the clipboard's own moves with its text.
            let deadline = deadline.into_iter().chain(self.clipboard.deadline()).min();
            let readable = self
                .waits
                .wait(self.connection.as_fd(), deadline, false, std::iter::empty())
                .map_err(|cause| Error::new("the loop's wait", cause))?;
            if !readable || self.waits.interrupted() {
                return Ok(());
            }
        }
    }

    /// What `event`, received at `received`, tells: an event of a window that the layer no longer
    /// holds, as one closed while the event came, tells nothing.
    fn event(&mut self, event: Event, received: Instant) {
        match event {
            Event::XinputMotion(motion) => {
                let Some(window) = self.named(motion.event) else {
                    return;
                };
                let emulated = emulated(motion.flags);
                let time = self.time(motion.time, received);
                let moved = pointer::Event::Moved {
                    device: motion.deviceid,
                    x: pointer::pixels(motion.event_x),
                    y: pointer::pixels(motion.event_y),
                    mask: &motion.valuator_mask,
                    values: &motion.axisvalues,
                };
                for input in self.pointers.input(moved, emulated) {
                    self.inputs.push((time, window, input));
                }
            }
            Event::XinputButtonPress(press) => {
                self.last_press = press.time;
                self.last_input = Some(press.time);
                self.button(&press, ButtonState::Pressed, received);
            }
            Event::XinputButtonRelease(release) => {
                self.last_input = Some(release.time);
                self.button(&release, ButtonState::Released, received);
            }
            Event::XinputEnter(enter) => {
                let Some(window) = self.named(enter.event) else {
                    return;
                };
                let entered = pointer::Event::Entered {
                    x: pointer::pixels(enter.event_x),
                    y: pointer::pixels(enter.event_y),
                };
                for input in self.pointers.input(entered, false) {
                    self.inputs
                        .push((EventTime::received(received), window, input));
                }
                // Another client's grab of the pointer moves neither the pointer's place for
                // the keys nor their focus.
                if !grab_crossing(enter.mode) {
                    self.focus(
                        window,
                        keyboard::Focus::Entered { focus: enter.focus },
                        received,
                    );
                }
            }
            Event::XinputLeave(leave) => {
                let Some(window) = self.named(leave.event) else {
                    return;
                };
                for input in self.pointers.input(pointer::Event::Left, false) {
                    self.inputs
                        .push((EventTime::received(received), window, input));
                }
                if !grab_crossing(leave.mode) {
                    self.focus(window, keyboard::Focus::Left, received);
                }
            }
            Event::XinputDeviceChanged(changed) => {
                self.pointers.classes(changed.deviceid, &changed.classes);
            }
            Event::XinputKeyPress(press) => {
                self.last_press = press.time;
                self.last_input = Some(press.time);
                let repeat = press.flags.contains(xinput::KeyEventFlags::KEY_REPEAT);
                self.key(&press, ButtonState::Pressed, repeat, received);
            }
            Event::XinputKeyRelease(release) => {
                self.last_input = Some(release.time);
                self.key(&release, ButtonState::Released, false, received);
            }
            Event::FocusIn(focus) => {
                if self.named(focus.event).is_some()
                    && matches!(
                        focus.mode,
                        xproto::NotifyMode::NORMAL | xproto::NotifyMode::UNGRAB
                    )
                {
                    self.server_focus(received);
                }
            }
            Event::FocusOut(focus) => {
                let Some(window) = self.named(focus.event) else {
                    return;
                };
                match focus.mode {
                    xproto::NotifyMode::NORMAL => self.server_focus(received),
                    xproto::NotifyMode::GRAB => {
                        self.focus(window, keyboard::Focus::Grabbed, received);
                    }
                    _ => {}
                }
            }
            Event::XkbStateNotify(state) if self.keys.follows(state.device_id) => {
                let (modifiers, layouts) = keyboard::state_of(&state);
                let input = self.keys.state(modifiers, layouts);
                self.push_to_focused(received, input);
            }
            Event::XkbNewKeyboardNotify(new)
                if self.keys.follows(new.device_id)
                    && new.changed.contains(xkb::NKNDetail::KEYCODES) =>
            {
                let input = self.keys.keymap_changed(&self.connection);
                self.push_to_focused(received, input);
            }
            Event::XkbMapNotify(map) if self.keys.follows(map.device_id) => {
                let input = self.keys.keymap_changed(&self.connection);
                self.push_to_focused(received, input);
            }
            Event::XinputTouchBegin(event) => {
                self.last_press = event.time;
                self.last_input = Some(event.time);
                self.touch(touch::Phase::Began, &event, received);
            }
            Event::XinputTouchUpdate(event) => self.touch(touch::Phase::Moved, &event, received),
            Event::XinputTouchEnd(event) => {
                self.last_input = Some(event.time);
                self.touch(touch::Phase::Ended, &event, received);
            }
            Event::PresentCompleteNotify(complete) => {
                let placed = self
                    .present_clock
                    .map(|clock| clock.on_host(complete.ust.saturating_mul(1000)));
                let Some(window) = self
                    .named(complete.window)
                    .and_then(|id| self.window_mut(id))
                else {
                    return;
                };
                let at = present_time(placed, received);
                window.frames.completed(
                    complete.kind == present::CompleteKind::NOTIFY_MSC,
                    complete.mode == present::CompleteMode::SKIP,
                    at,
                );
            }
            Event::ConfigureNotify(configure) => {
                let scale = self.scale;
                let Some(window) = self
                    .named(configure.window)
                    .and_then(|id| self.window_mut(id))
                else {
                    return;
                };
                let size = [u32::from(configure.width), u32::from(configure.height)]
                    .map(|side| side.max(1));
                if size != window.size {
                    window.size = size;
                    window.configured(scale);
                    window.gathered.drawn = Some(window.drawn(scale));
                }
                window.period_stale = true;
                window.place_stale = true;
            }
            Event::PropertyNotify(property) if property.atom == self.atoms._NET_WM_STATE => {
                let Some(id) = self.named(property.window) else {
                    return;
                };
                // The layer writes the state itself before the window maps: only a window manager
                // makes it the window's.
                let fullscreen =
                    self.window_manager_runs() && self.read_fullscreen(property.window);
                let scale = self.scale;
                let Some(window) = self.window_mut(id) else {
                    return;
                };
                if fullscreen != window.fullscreen {
                    window.fullscreen = fullscreen;
                    window.configured(scale);
                }
            }
            Event::MapNotify(map) => {
                if let Some(window) = self.named(map.window).and_then(|id| self.window_mut(id)) {
                    window.mapped = true;
                    window.shown_changed();
                    window.period_stale = true;
                }
            }
            Event::UnmapNotify(unmap) => {
                if let Some(window) = self.named(unmap.window).and_then(|id| self.window_mut(id)) {
                    window.mapped = false;
                    window.shown_changed();
                }
            }
            Event::VisibilityNotify(visibility) => {
                if let Some(window) = self
                    .named(visibility.window)
                    .and_then(|id| self.window_mut(id))
                {
                    window.covered = visibility.state == Visibility::FULLY_OBSCURED;
                    window.shown_changed();
                }
            }
            Event::Expose(expose) => {
                if let Some(window) = self.named(expose.window).and_then(|id| self.window_mut(id)) {
                    window.gathered.exposed = true;
                }
            }
            Event::ClientMessage(message) if message.type_ == self.atoms.WM_PROTOCOLS => {
                let Some(id) = self.named(message.window) else {
                    return;
                };
                let data = message.data.as_data32();
                if data[0] == self.atoms.WM_DELETE_WINDOW {
                    if let Some(window) = self.window_mut(id) {
                        window.gathered.close = true;
                    }
                } else if data[0] == self.atoms._NET_WM_PING {
                    // Answered by sending it back to the root window.
                    let mut answer = message;
                    answer.window = self.root;
                    let _ = self.connection.send_event(
                        false,
                        self.root,
                        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                        answer,
                    );
                }
            }
            Event::RandrScreenChangeNotify(_) | Event::RandrNotify(_) => {
                for window in &mut self.windows {
                    window.period_stale = true;
                }
            }
            Event::Error(error) => {
                tracing::warn!(?error, "the X server refused a request of the windows'");
            }
            _ => {}
        }
    }

    fn button(&mut self, event: &xinput::ButtonPressEvent, state: ButtonState, received: Instant) {
        let Some(window) = self.named(event.event) else {
            return;
        };
        let time = self.time(event.time, received);
        let button = pointer::Event::Button {
            button: event.detail,
            state,
        };
        for input in self.pointers.input(button, emulated(event.flags)) {
            self.inputs.push((time, window, input));
        }
    }

    /// The time of an event that the server stamped `millis`, received at `received`.
    fn time(&mut self, millis: u32, received: Instant) -> EventTime {
        EventTime::anchored(self.anchor.time(millis, received))
    }

    /// What a touch's `event` at `phase`, received at `received`, gives.
    fn touch(&mut self, phase: touch::Phase, event: &xinput::TouchBeginEvent, received: Instant) {
        let Some(id) = self.named(event.event) else {
            return;
        };
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let touched = touch::touch(
            &mut window.fingers,
            phase,
            event.sourceid,
            event.detail,
            [event.event_x, event.event_y],
        );
        self.push_received(received, id, touched.received);
        if !touched.timed.is_empty() {
            let time = self.time(event.time, received);
            for input in touched.timed {
                self.inputs.push((time, id, input));
            }
        }
    }

    /// The key of `event` going down or up, received at `received`: the focus given to its window,
    /// if it was not, since the server sends a key only to the window that holds the keyboard,
    /// another client's grab included as ended; the key translated in its own event's state.
    fn key(
        &mut self,
        event: &xinput::KeyPressEvent,
        state: ButtonState,
        repeat: bool,
        received: Instant,
    ) {
        let Some(window) = self.named(event.event) else {
            return;
        };
        if !self.keys.focused(window) {
            self.focus(window, keyboard::Focus::Key, received);
        }
        let own = keyboard::key_state(&event.mods, &event.group);
        let time = self.time(event.time, received);
        for input in self.keys.key_in(event.detail, state, repeat, own) {
            // The key at its time; the modifiers told around it at their reception's.
            let at = if matches!(input, Input::Key(_)) {
                time
            } else {
                EventTime::received(received)
            };
            self.inputs.push((at, window, input));
        }
    }

    /// What `event` of `window`, received at `received`, makes of the keyboard's focus, for it and
    /// for the other windows whose focus it moved, the losses told first; XKB's state followed as a
    /// window takes it or the last loses it, the X resources read again as one takes it, and the
    /// modifiers told released to one that loses it.
    fn focus(&mut self, window: WindowId, event: keyboard::Focus, received: Instant) {
        let told = self.keys.focus(window, event);
        let mut changes = self.keys.take_others();
        if let Some(Input::Focus(given)) = told {
            changes.push((window, given));
        }
        // The losses before the gains: false sorts first.
        changes.sort_by_key(|&(_, given)| given);
        for (each, given) in changes {
            self.push_received(received, each, Some(Input::Focus(given)));
            if given {
                let held = self.keys.follow_state(&self.connection);
                self.push_received(received, each, held);
                self.read_resources_again();
            } else {
                let released = self.keys.released();
                self.push_received(received, each, released);
                if self.keys.focused_window().is_none() {
                    let _ = self.keys.follow_state(&self.connection);
                }
            }
        }
    }

    /// Reads where the server's focus now is, at a focus event of a window's, received at
    /// `received`, and places it for each window: one round trip, and one more for each ancestor
    /// walked through.
    fn server_focus(&mut self, received: Instant) {
        let focus = self
            .connection
            .get_input_focus()
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .map(|reply| reply.focus);
        let windows: Vec<(WindowId, xproto::Window)> = self
            .windows
            .iter()
            .map(|window| (window.id, window.window))
            .collect();
        for (id, window) in windows {
            let place = focus_place(focus, window, |focus| self.is_ancestor(window, focus));
            self.focus(id, place, received);
        }
    }

    /// Whether `ancestor` is an ancestor of `window`: its parent, the window manager's frame, up to
    /// the root.
    fn is_ancestor(&self, window: xproto::Window, ancestor: xproto::Window) -> bool {
        let mut at = window;
        // A window's ancestors are few; the bound keeps a broken tree from looping.
        for _ in 0..64 {
            let Some(tree) = self
                .connection
                .query_tree(at)
                .ok()
                .and_then(|cookie| cookie.reply().ok())
            else {
                return false;
            };
            if tree.parent == ancestor {
                return true;
            }
            if tree.parent == x11rb::NONE || tree.parent == tree.root {
                return false;
            }
            at = tree.parent;
        }
        false
    }

    /// Gives `input`, if any, to `window` at its reception's time.
    fn push_received(&mut self, received: Instant, window: WindowId, input: Option<Input>) {
        if let Some(input) = input {
            self.inputs
                .push((EventTime::received(received), window, input));
        }
    }

    /// Gives `input`, if any, to the window that holds the keyboard's focus, at its reception's
    /// time.
    fn push_to_focused(&mut self, received: Instant, input: Option<Input>) {
        if let Some(window) = self.keys.focused_window() {
            self.push_received(received, window, input);
        }
    }

    /// Reads the X resources again; where they changed, the scale that their `Xft.dpi` gives, and
    /// the cursors' theme and size, follow them. Each window keeps its pixels; its logical size
    /// follows its scale.
    fn read_resources_again(&mut self) {
        let resources = read_resources(&self.connection);
        if resources == self.resources {
            return;
        }
        self.resources = resources;
        let database = Database::new_from_data(&self.resources);
        let screen = usize::try_from(self.screen).unwrap_or(0);
        for window in &mut self.windows {
            window
                .cursors
                .resources_changed(&self.connection, screen, &database);
        }
        let scale = scale_of(&database);
        if scale != self.scale {
            self.scale = scale;
            for at in 0..self.windows.len() {
                let (window, min_size) = (self.windows[at].window, self.windows[at].min_size);
                let _ = self.set_size_hints(window, min_size);
                let window = &mut self.windows[at];
                window.configured(scale);
                window.gathered.drawn = Some(window.drawn(scale));
            }
        }
    }

    /// Whether a window manager of the extended hints runs: the window that the root's
    /// `_NET_SUPPORTING_WM_CHECK` names names itself the same way, as the hints ask.
    fn window_manager_runs(&self) -> bool {
        let checked = |window: xproto::Window| {
            self.connection
                .get_property(
                    false,
                    window,
                    self.atoms._NET_SUPPORTING_WM_CHECK,
                    AtomEnum::WINDOW,
                    0,
                    1,
                )
                .ok()
                .and_then(|cookie| cookie.reply().ok())
                .and_then(|reply| reply.value32()?.next())
        };
        checked(self.root).is_some_and(|manager| checked(manager) == Some(manager))
    }

    /// Whether `window`'s `_NET_WM_STATE` says that it fills the screen.
    fn read_fullscreen(&self, window: xproto::Window) -> bool {
        let reply = self
            .connection
            .get_property(
                false,
                window,
                self.atoms._NET_WM_STATE,
                AtomEnum::ATOM,
                0,
                64,
            )
            .ok()
            .and_then(|cookie| cookie.reply().ok());
        reply
            .and_then(|reply| {
                reply
                    .value32()
                    .map(|mut atoms| atoms.any(|atom| atom == self.atoms._NET_WM_STATE_FULLSCREEN))
            })
            .unwrap_or(false)
    }

    /// Reads the display's period of the window at `at` again, from the CRTC that shows most of
    /// it.
    fn read_period(&mut self, at: usize) {
        self.windows[at].period_stale = false;
        if !self.extensions.randr {
            return;
        }
        let window = &self.windows[at];
        let period = self
            .window_period(window.window, window.size)
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "the display's period could not be read");
                None
            });
        self.windows[at].frames.set_period(period);
    }

    fn window_period(
        &self,
        window: xproto::Window,
        size: [u32; 2],
    ) -> Result<Option<Duration>, x11rb::errors::ReplyError> {
        let connection = &self.connection;
        let [x, y] = place(connection, self.root, window)?;
        let placed = (x, y, size[0], size[1]);
        let resources = connection
            .randr_get_screen_resources_current(self.root)?
            .reply()?;
        let mut crtcs = Vec::with_capacity(resources.crtcs.len());
        for crtc in &resources.crtcs {
            let info = connection
                .randr_get_crtc_info(*crtc, resources.config_timestamp)?
                .reply()?;
            if info.mode == 0 {
                continue;
            }
            let period = resources
                .modes
                .iter()
                .find(|mode| mode.id == info.mode)
                .and_then(|mode| {
                    frames::period(
                        mode.dot_clock,
                        mode.htotal,
                        mode.vtotal,
                        mode.mode_flags.contains(randr::ModeFlag::DOUBLE_SCAN),
                        mode.mode_flags.contains(randr::ModeFlag::INTERLACE),
                    )
                });
            crtcs.push((
                (
                    i32::from(info.x),
                    i32::from(info.y),
                    u32::from(info.width),
                    u32::from(info.height),
                ),
                period,
            ));
        }
        Ok(frames::window_period(placed, &crtcs))
    }
}

/// What the server that `connection` reaches gives: XInput 2.1 at least, which the windows'
/// pointer needs, 2.2 for touch; Present; RandR 1.3. Each master pointer's scroll valuators read
/// into `pointers`.
fn extensions(connection: &XCBConnection, pointers: &mut Pointers) -> Result<Extensions, Error> {
    // XInput 2.1 gives the scroll valuators, 2.2 touch; the server answers the highest that both
    // know.
    let version = if connection
        .extension_information(xinput::X11_EXTENSION_NAME)
        .map_err(|cause| Error::new("the X server's extensions", cause))?
        .is_some()
    {
        connection
            .xinput_xi_query_version(2, 2)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .map(|version| (version.major_version, version.minor_version))
    } else {
        None
    };
    if version.is_none_or(|version| version < (2, 1)) {
        return Err(Error(
            "the X server gives no XInput 2.1, which the window's pointer needs".to_owned(),
        ));
    }
    let touch = version.is_some_and(|version| version >= (2, 2));
    if !touch {
        tracing::info!("the X server gives no XInput 2.2: the windows take no touch");
    }
    // Each master pointer's scroll valuators, which change as it switches devices.
    match connection
        .xinput_xi_query_device(ALL_MASTER_DEVICES)
        .map_err(|cause| Error::new("the pointer's devices", cause))?
        .reply()
    {
        Ok(devices) => {
            for device in devices.infos {
                pointers.classes(device.deviceid, &device.classes);
            }
        }
        Err(error) => {
            tracing::warn!(%error, "the pointers' devices: the wheel's valuators are not read")
        }
    }
    let present = has_extension(connection, present::X11_EXTENSION_NAME)
        && connection
            .present_query_version(1, 0)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .is_some();
    if !present {
        tracing::info!(
            "the X server gives no Present: the windows' frames follow a timer at the display's \
             rate"
        );
    }
    // RandR 1.3 gives the current resources without probing the outputs.
    let randr = has_extension(connection, randr::X11_EXTENSION_NAME)
        && connection
            .randr_query_version(1, 3)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .is_some_and(|version| (version.major_version, version.minor_version) >= (1, 3));
    if !randr {
        tracing::info!("the X server gives no RandR 1.3: the display's period is not read");
    }
    Ok(Extensions {
        touch,
        present,
        randr,
    })
}

impl running::Platform for Platform {
    fn happened(&mut self) -> Result<Happened, Error> {
        // Before what other threads ask is read: one that asks after it was read wakes the loop
        // again, where a wake taken later than what it brings would lose it.
        let (woken, terminated) = (self.asks.take_woken(), self.asks.take_terminated());
        // Before the events read from here on are timed: their anchor is made again after a
        // suspend. Those that ended the wait were timed as it read them, which the anchor of before
        // the suspend serves for events that came before it, the likely ones.
        let resumed = self.suspends.resumed();
        if resumed.is_some() {
            self.anchor.reset();
        }
        self.read_events()?;
        let now = clock::now();
        self.clipboard.advance(&self.connection, now);
        for &(_, window, ref input) in &self.inputs {
            if let (&Input::Focus(focused), Some(window)) = (
                input,
                self.windows.iter_mut().find(|each| each.id == window),
            ) {
                window.reader.focus(focused);
            }
        }
        let mut windows = Vec::new();
        for at in 0..self.windows.len() {
            if self.windows[at].period_stale {
                self.read_period(at);
            }
            let window = &mut self.windows[at];
            let reader = window.reader.take();
            // Before the host gives the tree, which is read with it.
            window.place_stale |= reader.as_ref().is_some_and(|asked| asked.reads.is_some());
            let (signal, presentations) = window.frames.take(now);
            let gathered = std::mem::take(&mut window.gathered);
            if gathered.count() > 0
                || signal.is_some()
                || !presentations.is_empty()
                || reader.is_some()
            {
                windows.push((
                    window.id,
                    WindowHappened {
                        configured: gathered.configured,
                        drawn: gathered.drawn,
                        close_asked: gathered.close,
                        signal,
                        presentations,
                        exposed: gathered.exposed,
                        reader,
                    },
                ));
            }
        }
        self.tell_places();
        Ok(Happened {
            inputs: std::mem::take(&mut self.inputs),
            windows,
            terminated,
            woken,
            resumed,
            reopened: false,
            more: false,
            clipboard: self.clipboard.take_answers(),
        })
    }

    fn wait(
        &mut self,
        deadline: Option<Instant>,
        _: &mut dyn running::Turn,
    ) -> Result<running::Waited, Error> {
        let signals = self
            .windows
            .iter()
            .filter_map(|window| window.frames.deadline())
            .min();
        let deadline = match (deadline, signals) {
            (Some(deadline), Some(signal)) => Some(deadline.min(signal)),
            (deadline, signal) => deadline.or(signal),
        };
        self.wait_for(deadline)?;
        Ok(running::Waited::Ready)
    }

    fn write_clipboard(&mut self, text: String) {
        self.clipboard
            .copy(&self.connection, &self.atoms, text, self.last_input);
    }

    fn read_clipboard(&mut self) -> Option<ClipboardRead> {
        self.clipboard.read(&self.connection, &self.atoms)
    }

    fn end(&mut self) {
        // The person sees the program gone at once.
        for window in std::mem::take(&mut self.windows) {
            let _ = self.connection.destroy_window(window.window);
        }
        let ending = clock::now();
        self.clipboard.hand_over(&self.connection, &self.atoms);
        while let Some(until) = self.clipboard.end_waits(ending, clock::now()) {
            let waited = self
                .wait_for(Some(until))
                .and_then(|()| running::Platform::happened(self).map(drop));
            if let Err(error) = waited {
                tracing::debug!(%error, "the program ends without handing its copy over");
                return;
            }
        }
    }

    fn sized(&mut self) -> Vec<(WindowId, Drawn)> {
        std::mem::take(&mut self.sized)
    }

    fn open(&mut self, opening: Opening) -> Result<WindowId, Error> {
        self.make_window(&opening, "")
    }

    fn has(&self, window: WindowId) -> bool {
        self.window(window).is_some()
    }

    fn destroy(&mut self, window: WindowId) {
        let Some(at) = self.windows.iter().position(|each| each.id == window) else {
            return;
        };
        let mut gone = self.windows.remove(at);
        gone.cursors.free(&self.connection);
        let _ = self.connection.destroy_window(gone.window);
        let _ = self.connection.flush();
        self.keys.forget(window);
        // XKB's notices stop with the last focus.
        if self.keys.focused_window().is_none() {
            let _ = self.keys.follow_state(&self.connection);
        }
        self.inputs.retain(|(_, each, _)| *each != window);
        self.sized.retain(|(each, _)| *each != window);
    }

    fn raw_handles(&self, window: WindowId) -> Option<(RawDisplayHandle, RawWindowHandle)> {
        let window = self.window(window)?;
        let connection = NonNull::new(self.driver.get_raw_xcb_connection().cast::<c_void>());
        let window = NonZeroU32::new(window.window)?;
        Some((
            RawDisplayHandle::Xcb(XcbDisplayHandle::new(connection, self.screen)),
            RawWindowHandle::Xcb(XcbWindowHandle::new(window)),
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

    fn set_title(&mut self, window: WindowId, title: &str) {
        if let Some(window) = self.window(window) {
            let _ = self.set_title_properties(window.window, title);
        }
    }

    /// The hints apply at once: no image needs to follow.
    fn set_min_size(&mut self, window: WindowId, size: Option<[u32; 2]>) -> bool {
        let Some(made) = self.window_mut(window) else {
            return false;
        };
        made.min_size = size;
        let window = made.window;
        let _ = self.set_size_hints(window, size);
        false
    }

    fn set_fullscreen(&mut self, window: WindowId, fullscreen: bool) {
        let Some(window) = self.window(window) else {
            return;
        };
        let action = if fullscreen { STATE_ADD } else { STATE_REMOVE };
        self.tell_window_manager(
            window.window,
            self.atoms._NET_WM_STATE,
            [
                action,
                self.atoms._NET_WM_STATE_FULLSCREEN,
                0,
                FROM_APPLICATION,
                0,
            ],
        );
    }

    fn activate(&mut self, window: WindowId, activation: Activation) {
        let Some(window) = self.window(window).map(|window| window.window) else {
            return;
        };
        match activation {
            Activation::Front => self.tell_window_manager(
                window,
                self.atoms._NET_ACTIVE_WINDOW,
                [FROM_APPLICATION, self.last_press, 0, 0, 0],
            ),
            Activation::Attention => self.tell_window_manager(
                window,
                self.atoms._NET_WM_STATE,
                [
                    STATE_ADD,
                    self.atoms._NET_WM_STATE_DEMANDS_ATTENTION,
                    0,
                    FROM_APPLICATION,
                    0,
                ],
            ),
        }
    }

    fn set_cursor(&mut self, window: WindowId, shape: CursorShape) {
        let connection = &self.connection;
        if let Some(window) = self.windows.iter_mut().find(|each| each.id == window) {
            window.cursors.show(connection, shape);
        }
    }

    // The window manager draws the bar, and acts on its own: the host draws none on X11.
    fn start_move(&mut self, _: WindowId, _: Pointer) {}
    fn start_resize(&mut self, _: WindowId, _: Pointer, _: Edge) {}
    fn show_menu(&mut self, _: WindowId, _: Pointer, _: [f32; 2]) {}

    fn set_maximized(&mut self, window: WindowId, maximized: bool) {
        let Some(window) = self.window(window) else {
            return;
        };
        let action = if maximized { STATE_ADD } else { STATE_REMOVE };
        self.tell_window_manager(
            window.window,
            self.atoms._NET_WM_STATE,
            [
                action,
                self.atoms._NET_WM_STATE_MAXIMIZED_VERT,
                self.atoms._NET_WM_STATE_MAXIMIZED_HORZ,
                FROM_APPLICATION,
                0,
            ],
        );
    }

    fn minimize(&mut self, window: WindowId) {
        let Some(window) = self.window(window) else {
            return;
        };
        self.tell_window_manager(
            window.window,
            self.atoms.WM_CHANGE_STATE,
            [ICONIC_STATE, 0, 0, 0, 0],
        );
    }

    fn ask_signal(&mut self, window: WindowId) -> u64 {
        let Some(window) = self.windows.iter_mut().find(|each| each.id == window) else {
            return 0;
        };
        let image = window.next_image;
        window.next_image += 1;
        if window.frames.asked(image, clock::now()) {
            // The next refresh of the window's CRTC: divisor 1 and remainder 0 name the one after
            // the current.
            let _ = self.connection.present_notify_msc(
                window.window,
                u32::try_from(image % u64::from(u32::MAX)).unwrap_or(0),
                0,
                1,
                0,
            );
        }
        image
    }
}

/// Where `window`'s top left lies on the screen, whose root window is `root`, in its pixels.
fn place(
    connection: &XCBConnection,
    root: xproto::Window,
    window: xproto::Window,
) -> Result<[i32; 2], x11rb::errors::ReplyError> {
    let at = connection
        .translate_coordinates(window, root, 0, 0)?
        .reply()?;
    Ok([at.dst_x, at.dst_y].map(i32::from))
}

/// A time of Present received at `received`, `placed` on the host's clock from Linux's monotonic
/// one: the reception's where it lies after it, or more than [`PRESENT_TIME_RANGE`] before, off
/// this machine's clock, as a server elsewhere gives.
fn present_time(placed: Option<Instant>, received: Instant) -> Instant {
    match placed {
        Some(at) if at <= received && received - at <= PRESENT_TIME_RANGE => at,
        _ => received,
    }
}

/// Whether `event` bears on the frames' signal, which the host reads at its next turn: a present
/// told, the window shown or hidden, moved, or the displays changed.
fn touches_frames(event: &Event) -> bool {
    matches!(
        event,
        Event::PresentCompleteNotify(_)
            | Event::MapNotify(_)
            | Event::UnmapNotify(_)
            | Event::VisibilityNotify(_)
            | Event::ConfigureNotify(_)
            | Event::RandrScreenChangeNotify(_)
            | Event::RandrNotify(_)
    )
}

/// Where the server's focus `focus` lies for the window, as `GetInputFocus` names it: on the
/// window itself, or above it, following the pointer (`PointerRoot`) or on one of its ancestors,
/// which `is_ancestor` tells; `None` and a focus not read lie elsewhere.
fn focus_place(
    focus: Option<xproto::Window>,
    window: xproto::Window,
    is_ancestor: impl FnOnce(xproto::Window) -> bool,
) -> keyboard::Focus {
    let (window, above) = match focus {
        Some(focus) if focus == window => (true, false),
        Some(POINTER_ROOT) => (false, true),
        Some(focus) if focus != x11rb::NONE => (false, is_ancestor(focus)),
        _ => (false, false),
    };
    keyboard::Focus::Server { window, above }
}

/// Whether a crossing of the window's border comes from another client's grab of the pointer, or
/// its end, rather than from the pointer's move.
fn grab_crossing(mode: xinput::NotifyMode) -> bool {
    matches!(
        mode,
        xinput::NotifyMode::GRAB
            | xinput::NotifyMode::UNGRAB
            | xinput::NotifyMode::PASSIVE_GRAB
            | xinput::NotifyMode::PASSIVE_UNGRAB
    )
}

/// Whether the server gives the extension `name`.
fn has_extension(connection: &XCBConnection, name: &'static str) -> bool {
    connection
        .extension_information(name)
        .ok()
        .flatten()
        .is_some()
}

/// Whether XInput2 marks an event as the server's copy for older clients.
fn emulated(flags: xinput::PointerEventFlags) -> bool {
    flags.contains(xinput::PointerEventFlags::POINTER_EMULATED)
}

/// The startup notification's message that ends the start `id`, ended by a zero: its value
/// quoted, its quotes and backslashes escaped, as the specification asks.
fn startup_removal(id: &str) -> Vec<u8> {
    let mut quoted = String::with_capacity(id.len() + 2);
    quoted.push('"');
    for character in id.chars() {
        if character == '"' || character == '\\' {
            quoted.push('\\');
        }
        quoted.push(character);
    }
    quoted.push('"');
    let mut message = format!("remove: ID={quoted}").into_bytes();
    message.push(0);
    message
}

/// The X resources' text that the root window's `RESOURCE_MANAGER` holds, as `xrdb` loads them
/// at a session's start; empty where it holds none. The person's files are not read in its place:
/// the session's tools load them into the property.
fn read_resources(connection: &XCBConnection) -> Vec<u8> {
    let root = connection.setup().roots[0].root;
    let read = connection
        .get_property(
            false,
            root,
            AtomEnum::RESOURCE_MANAGER,
            AtomEnum::STRING,
            0,
            // The property's whole length, in 4-byte units, as large as X11 lets it be.
            u32::MAX / 4,
        )
        .map_err(x11rb::errors::ReplyError::from)
        .and_then(|cookie| cookie.reply());
    match read {
        Ok(reply) => reply.value,
        Err(error) => {
            tracing::warn!(%error, "the X resources are not read: the scale is 1");
            Vec::new()
        }
    }
}

/// The scale that `resources`' `Xft.dpi` gives, over 96 dots per inch, held within [`SCALES`]; 1
/// where it gives none, or no positive number.
fn scale_of(resources: &Database) -> f64 {
    let dpi = resources
        .get_string("Xft.dpi", "Xft.Dpi")
        .and_then(|dpi| dpi.trim().parse::<f64>().ok())
        .filter(|dpi| dpi.is_finite() && *dpi > 0.0);
    dpi.map_or(1.0, |dpi| {
        (dpi / DPI_AT_SCALE_ONE).clamp(SCALES.0, SCALES.1)
    })
}

/// The pixels of a side of `logical` pixels at `scale`, one at least.
fn pixels_of(logical: u32, scale: f64) -> u32 {
    float_side(f64::from(logical) * scale)
}

/// The logical pixels of a side of `pixels` at `scale`, one at least.
fn logical_of(pixels: u32, scale: f64) -> u32 {
    float_side(f64::from(pixels) / scale)
}

/// A side measured as `side`, rounded, within one and `u32::MAX`.
fn float_side(side: f64) -> u32 {
    // A float's cast saturates, and a NaN gives 0, which the floor of one takes.
    (side.round() as u32).max(1)
}

/// A side for a window's geometry, which X11 counts in `u16`.
fn side16(pixels: u32) -> u16 {
    u16::try_from(pixels).unwrap_or(u16::MAX)
}

/// A side for the size hints, which count in `i32`.
fn side32(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_startup_message_quotes_its_id() {
        assert_eq!(
            startup_removal("app-1_TIME42"),
            b"remove: ID=\"app-1_TIME42\"\0".to_vec()
        );
        assert_eq!(
            startup_removal("a \"b\" \\c"),
            b"remove: ID=\"a \\\"b\\\" \\\\c\"\0".to_vec()
        );
    }

    #[test]
    fn a_present_time_counts_only_on_this_machines_clock() {
        let received = Instant::from_nanos(10_000_000_000);
        let before = Instant::from_nanos(9_990_000_000);
        assert_eq!(present_time(Some(before), received), before);
        // After its reception, or more than a second before: not this machine's clock.
        let after = Instant::from_nanos(10_000_000_001);
        assert_eq!(present_time(Some(after), received), received);
        let long_before = Instant::from_nanos(8_999_999_999);
        assert_eq!(present_time(Some(long_before), received), received);
        let a_second_before = Instant::from_nanos(9_000_000_000);
        assert_eq!(
            present_time(Some(a_second_before), received),
            a_second_before
        );
        assert_eq!(present_time(None, received), received);
    }

    #[test]
    fn the_servers_focus_lies_on_the_window_above_it_or_elsewhere() {
        let place = |focus, ancestor: bool| focus_place(focus, 42, |_| ancestor);
        let at = |window, above| keyboard::Focus::Server { window, above };
        assert_eq!(place(Some(42), false), at(true, false));
        assert_eq!(place(Some(POINTER_ROOT), false), at(false, true));
        // The root window, or a window manager's frame: above when an ancestor.
        assert_eq!(place(Some(7), true), at(false, true));
        assert_eq!(place(Some(7), false), at(false, false));
        // None, or the focus not read.
        assert_eq!(place(Some(x11rb::NONE), true), at(false, false));
        assert_eq!(place(None, true), at(false, false));
    }

    #[test]
    fn xft_dpi_gives_the_scale_over_96() {
        let scale = |resources: &[u8]| scale_of(&Database::new_from_data(resources));
        assert_eq!(scale(b"Xft.dpi:\t144\n"), 1.5);
        assert_eq!(scale(b"Xft.dpi: 192.0\n"), 2.0);
        assert_eq!(scale(b"Xft.antialias: 1\n"), 1.0);
        assert_eq!(scale(b""), 1.0);
        // Not a positive number: 1. Out of reach: held.
        assert_eq!(scale(b"Xft.dpi: high\n"), 1.0);
        assert_eq!(scale(b"Xft.dpi: -96\n"), 1.0);
        assert_eq!(scale(b"Xft.dpi: 0\n"), 1.0);
        assert_eq!(scale(b"Xft.dpi: 9600\n"), SCALES.1);
        assert_eq!(scale(b"Xft.dpi: 1\n"), SCALES.0);
    }

    #[test]
    fn logical_and_physical_sides_follow_the_scale() {
        assert_eq!(pixels_of(641, 1.5), 962);
        assert_eq!(logical_of(962, 1.5), 641);
        assert_eq!(pixels_of(0, 2.0), 1);
        assert_eq!(logical_of(1, 8.0), 1);
        assert_eq!(pixels_of(u32::MAX, 8.0), u32::MAX);
    }

    #[test]
    fn sides_fit_x11s_counts() {
        assert_eq!(side16(70_000), u16::MAX);
        assert_eq!(side16(640), 640);
        assert_eq!(side32(u32::MAX), i32::MAX);
    }
}
