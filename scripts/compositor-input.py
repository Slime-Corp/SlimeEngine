#!/usr/bin/env python3
"""Gives a person's input to a compositor of the series, through the tool of its family
(docs/adr/0195-a-series-of-headless-compositors.md,
docs/adr/0240-the-series-input-its-table-and-its-jobs.md), Yuna among them, in which
scripts/check.sh runs too (docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md):
wlroots' virtual pointers and keyboards for sway and Yuna's agent's seat, libei for KWin and
Mutter, XTest for X11 (`xdotool`).

    scripts/compositor-input.py serve sway|yuna|kwin|mutter|x11 <socket>
    scripts/compositor-input.py move-to <x> <y>   # the pointer, in the output's logical pixels
    scripts/compositor-input.py key <keys>        # keys pressed together, `ctrl+a`
    scripts/compositor-input.py click             # the primary button, pressed and let go
    scripts/compositor-input.py press             # the primary button pressed, held
    scripts/compositor-input.py release           # the primary button let go
    scripts/compositor-input.py give apart|in-a-row   # to sway or Yuna: a series of inputs
    scripts/compositor-input.py method sway|kwin|yuna <socket>   # an input method, which a test drives

`serve` holds a virtual keyboard and a virtual pointer for as long as it runs, and takes the other
commands on a Unix socket, whose path `SLIME_COMPOSITOR_INPUT` gives them. A device made for each
command and gone after it would come and go before the window bound it: the compositor tells its
clients that the seat has a keyboard, then none, and the keys between reach no window.
scripts/compositors.sh and scripts/check.sh serve; slime-mcp's `compositor` test and
uwui-desktop's `rest` test send. scripts/host-cost.py holds a `Wlroots` itself, and turns the
wheel through its `scroll`; `give`, for scripts/input-to-present.sh, holds one for its series.

`method` is an input method that a test drives, uwui-desktop's `input_method`, through the socket
that `SLIME_INPUT_METHOD` names (docs/adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md):
sway takes it as a client of input-method-v2; KWin starts it itself, `--inputmethod`, and speaks
input-method-v1; for Yuna, whose own method no client replaces, it starts a Yuna of its own,
`yuna mcp`, types through its tools, and writes the display of its seat, `display <path>`. It takes a
line for each command, its texts without a space, and answers `done`, `told ...` or the error:

    edit [delete=<before>,<after>] [commit=<text>] [composing=<text>] [marked=<from>-<to>]
    told      # what the compositor told it of the field: `told on secret=0 multiline=1 focus=3 anchor=3 text=abc`
    leave     # goes, as a method that ends; to sway alone
    come      # comes back

sway and Yuna take wlroots' protocols, spoken here on the Wayland socket itself; KWin and Mutter
give a socket of libei on the session bus, as the desktop's portal would, without its dialog:
KWin through `org.kde.KWin.EIS.RemoteDesktop.connectToEIS`, Mutter through a session of
`org.gnome.Mutter.RemoteDesktop`, which ends with this program. libei's C library, `libei.so.1`,
is called through ctypes: the signatures below are those of libei 1.6's `libei.h`.
"""

import array
import ctypes
import json
import os
import select
import socket
import struct
import subprocess
import sys
import time

# The keys that the series types, as Linux's input codes name them (linux/input-event-codes.h),
# which libei and wlroots' virtual keyboard take, and as X11's keysyms name them, which `xdotool`
# takes.
KEYS = {
    "ctrl": 29,
    "a": 30,
    "s": 31,
    "c": 46,
    "v": 47,
    "space": 57,
    "backspace": 14,
    "tab": 15,
    "enter": 28,
}
# The keysyms that `xdotool` takes for the keys whose names are not theirs.
X11_KEYSYMS = {"backspace": "BackSpace", "tab": "Tab", "enter": "Return"}
# The modifiers' bits in the keymap below, which wlroots' virtual keyboard must be told.
MODIFIERS = {"ctrl": 4}
# The primary button, as Linux's input codes name it, which libei and wlroots' virtual pointer take.
BTN_LEFT = 0x110

# The logical size of the series' output, which wlroots' absolute motion is given in.
OUTPUT = (1920, 1080)

# How long a compositor may take to answer, to give a seat or its devices.
SETUP_SECONDS = 10

# How long an input method that a test drives hears nothing of the field before it edits it.
SETTLED_SECONDS = 0.03


def keys_of(text):
    """The keys of `ctrl+a`, each known."""
    keys = text.lower().split("+")
    if unknown := [key for key in keys if key not in KEYS]:
        raise ValueError(f"no key {unknown}: {sorted(KEYS)}")
    return keys


class Wayland:
    """A client of the compositor's Wayland socket, spoken without a library: each message is the
    object's id, its size and opcode, then its arguments, each 32 bits
    (wayland.freedesktop.org/docs/html/ch04.html, "Wire Format")."""

    def __init__(self, wanted):
        """Connects, as `WAYLAND_SOCKET` or `WAYLAND_DISPLAY` say, and binds the globals of the
        interfaces `wanted`, kept in that order in `bound`."""
        if inherited := os.environ.pop("WAYLAND_SOCKET", None):
            self.socket = socket.socket(fileno=int(inherited))
        else:
            path = os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"])
            self.socket = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            self.socket.connect(path)
        self.next_id = 2
        self.received = b""
        registry = self.new_id()
        self.send(1, 1, struct.pack("<I", registry))  # wl_display.get_registry
        globals_ = {}

        def on_global(sender, opcode, body):
            if sender == registry and opcode == 0:
                globals_.update([self.global_of(body)])

        self.roundtrip(on_global)
        if missing := [name for name in wanted if name not in globals_]:
            sys.exit(f"compositor-input: the compositor gives no {missing}")
        self.bound = [self.bind(registry, globals_[name], name) for name in wanted]

    def new_id(self):
        self.next_id += 1
        return self.next_id - 1

    @staticmethod
    def string(text):
        data = text.encode() + b"\0"
        return struct.pack("<I", len(data)) + data + b"\0" * (-len(data) % 4)

    @staticmethod
    def global_of(body):
        """The name and interface of a `wl_registry.global` event."""
        name, length = struct.unpack_from("<II", body)
        return body[8 : 8 + length - 1].decode(), name

    def bind(self, registry, name, interface):
        """Binds the global `name` at version 1, and returns its new object."""
        bound = self.new_id()
        self.send(
            registry,
            0,
            struct.pack("<I", name) + self.string(interface) + struct.pack("<II", 1, bound),
        )
        return bound

    def send(self, sender, opcode, arguments, fds=()):
        message = struct.pack("<II", sender, (8 + len(arguments)) << 16 | opcode) + arguments
        ancillary = [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", fds))] if fds else []
        self.socket.sendmsg([message], ancillary)

    def roundtrip(self, on_event):
        """Sends `wl_display.sync`, and gives each event to `on_event` until its callback is done;
        a protocol error ends the program."""
        callback = self.new_id()
        self.send(1, 0, struct.pack("<I", callback))
        deadline = time.monotonic() + SETUP_SECONDS
        while True:
            while len(self.received) >= 8:
                sender, header = struct.unpack_from("<II", self.received)
                size, opcode = header >> 16, header & 0xFFFF
                if len(self.received) < size:
                    break
                body, self.received = self.received[8:size], self.received[size:]
                if sender == 1 and opcode == 0:
                    sys.exit(f"compositor-input: the compositor refused a request: {body!r}")
                if sender == callback and opcode == 0:
                    return
                on_event(sender, opcode, body)
            if not select.select([self.socket], [], [], max(0, deadline - time.monotonic()))[0]:
                sys.exit("compositor-input: the compositor did not answer")
            data = self.socket.recv(65536)
            if not data:
                sys.exit("compositor-input: the compositor closed the connection")
            self.received += data

    def dispatch(self):
        """Reads what the compositor sent meanwhile, so that its buffer never fills."""
        self.roundtrip(lambda *_: None)

    def fileno(self):
        return self.socket.fileno()


class Wlroots(Wayland):
    """A virtual keyboard and a virtual pointer of wlroots."""

    def __init__(self):
        super().__init__(
            ["wl_seat", "zwp_virtual_keyboard_manager_v1", "zwlr_virtual_pointer_manager_v1"]
        )
        seat, keyboards, pointers = self.bound
        self.keyboard, self.pointer = self.new_id(), self.new_id()
        # zwp_virtual_keyboard_manager_v1.create_virtual_keyboard, then its keymap; then
        # zwlr_virtual_pointer_manager_v1.create_virtual_pointer.
        self.send(keyboards, 0, struct.pack("<II", seat, self.keyboard))
        keymap = KEYMAP.encode() + b"\0"
        fd = os.memfd_create("slime-keymap")
        os.write(fd, keymap)
        self.send(self.keyboard, 0, struct.pack("<II", 1, len(keymap)), [fd])
        os.close(fd)
        self.send(pointers, 0, struct.pack("<II", seat, self.pointer))
        self.roundtrip(lambda *_: None)
        self.held = 0

    @staticmethod
    def now():
        return int(time.monotonic() * 1000) & 0xFFFFFFFF

    def move_to(self, x, y):
        # zwlr_virtual_pointer_v1.motion_absolute, then frame.
        self.send(self.pointer, 1, struct.pack("<IIIII", self.now(), round(x), round(y), *OUTPUT))
        self.send(self.pointer, 4, b"")
        self.roundtrip(lambda *_: None)

    def click(self):
        self.button(True)
        self.button(False)

    def button(self, pressed):
        # zwlr_virtual_pointer_v1.button, pressed or let go, in its frame.
        self.send(self.pointer, 2, struct.pack("<III", self.now(), BTN_LEFT, int(pressed)))
        self.send(self.pointer, 4, b"")
        self.roundtrip(lambda *_: None)

    def scroll(self, notches):
        # zwlr_virtual_pointer_v1.axis_source, a wheel; axis_discrete, the vertical axis turned
        # `notches`, 15 units each as libinput gives a wheel's, in 24.8 fixed point; then frame.
        self.send(self.pointer, 5, struct.pack("<I", 0))
        self.send(
            self.pointer, 7, struct.pack("<IIii", self.now(), 0, notches * 15 * 256, notches)
        )
        self.send(self.pointer, 4, b"")
        self.roundtrip(lambda *_: None)

    def key(self, keys):
        # zwp_virtual_keyboard_v1.key, and its modifiers, which the client holds the state of.
        for key in keys:
            self.held |= MODIFIERS.get(key, 0)
            self.send(self.keyboard, 2, struct.pack("<IIII", self.held, 0, 0, 0))
            self.send(self.keyboard, 1, struct.pack("<III", self.now(), KEYS[key], 1))
        for key in reversed(keys):
            self.send(self.keyboard, 1, struct.pack("<III", self.now(), KEYS[key], 0))
            self.held &= ~MODIFIERS.get(key, 0)
            self.send(self.keyboard, 2, struct.pack("<IIII", self.held, 0, 0, 0))
        self.roundtrip(lambda *_: None)


# A keymap of the US layout, which the compositor compiles from its own XKB files.
KEYMAP = """xkb_keymap {
    xkb_keycodes { include "evdev+aliases(qwerty)" };
    xkb_types { include "complete" };
    xkb_compat { include "complete" };
    xkb_symbols { include "pc+us+inet(evdev)" };
};"""


class Libei:
    """A sender of libei, on the socket that KWin or Mutter gives on the session bus."""

    # Capabilities of a device, `enum ei_device_capability`, and events, `enum ei_event_type`.
    CAP_POINTER_ABSOLUTE = 1 << 1
    CAP_KEYBOARD = 1 << 2
    CAP_BUTTON = 1 << 5
    EVENT_DISCONNECT = 2
    EVENT_SEAT_ADDED = 3
    EVENT_DEVICE_REMOVED = 6
    EVENT_DEVICE_PAUSED = 7
    EVENT_DEVICE_RESUMED = 8
    DEVICE_EVENTS = (EVENT_DEVICE_REMOVED, EVENT_DEVICE_PAUSED, EVENT_DEVICE_RESUMED)

    def __init__(self, compositor):
        from gi.repository import Gio, GLib

        self.lib = library()
        self.bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
        call = self.call
        if compositor == "kwin":
            # The portal's flags: keyboard 1, pointer 2.
            (handle, _cookie), fds = call(
                "org.kde.KWin",
                "/org/kde/KWin/EIS/RemoteDesktop",
                "org.kde.KWin.EIS.RemoteDesktop",
                "connectToEIS",
                GLib.Variant("(i)", (3,)),
            )
        else:
            service = "org.gnome.Mutter.RemoteDesktop"
            (session,), _ = call(
                service, "/org/gnome/Mutter/RemoteDesktop", service, "CreateSession", None
            )
            call(service, session, f"{service}.Session", "Start", None)
            # Its device types: keyboard 1, pointer 2.
            options = {"device-types": GLib.Variant("u", 3)}
            (handle,), fds = call(
                service,
                session,
                f"{service}.Session",
                "ConnectToEIS",
                GLib.Variant("(a{sv})", (options,)),
            )
        lib = self.lib
        self.ei = lib.ei_new_sender(None)
        lib.ei_configure_name(self.ei, b"slime-compositor-input")
        if (error := lib.ei_setup_backend_fd(self.ei, fds.get(handle))) != 0:
            sys.exit(f"compositor-input: libei refused the compositor's socket: error {-error}")
        self.devices = {}
        self.wanted = [self.CAP_POINTER_ABSOLUTE, self.CAP_BUTTON, self.CAP_KEYBOARD]
        self.sequence = 0
        deadline = time.monotonic() + SETUP_SECONDS
        while any(cap not in self.devices for cap in self.wanted):
            if not select.select([self], [], [], max(0, deadline - time.monotonic()))[0]:
                missing = sorted(set(self.wanted) - set(self.devices))
                sys.exit(f"compositor-input: the compositor gave no device for {missing}")
            self.dispatch()

    def call(self, destination, path, interface, method, parameters):
        """Calls a method on the session bus, and returns its result and the file descriptors that
        came with it."""
        from gi.repository import Gio

        result, fds = self.bus.call_with_unix_fd_list_sync(
            destination,
            path,
            interface,
            method,
            parameters,
            None,
            Gio.DBusCallFlags.NONE,
            -1,
            None,
            None,
        )
        return result.unpack(), fds

    def fileno(self):
        return self.lib.ei_get_fd(self.ei)

    def dispatch(self):
        """Reads libei's events: binds the seat's capabilities, and keeps for each capability a
        device that has it, resumed and emulating."""
        lib = self.lib
        lib.ei_dispatch(self.ei)
        while event := lib.ei_get_event(self.ei):
            kind = lib.ei_event_get_type(event)
            if kind == self.EVENT_DISCONNECT:
                sys.exit("compositor-input: the compositor ended libei's connection")
            if kind == self.EVENT_SEAT_ADDED:
                caps = [ctypes.c_int(cap) for cap in self.wanted]
                seat = ctypes.c_void_p(lib.ei_event_get_seat(event))
                lib.ei_seat_bind_capabilities(seat, *caps, ctypes.c_void_p(None))
            device = lib.ei_event_get_device(event) if kind in self.DEVICE_EVENTS else None
            if kind == self.EVENT_DEVICE_RESUMED:
                for cap in self.wanted:
                    if cap not in self.devices and lib.ei_device_has_capability(device, cap):
                        self.devices[cap] = lib.ei_device_ref(device)
                if device in self.devices.values():
                    # Its sequence goes up at each start (libei.h).
                    self.sequence += 1
                    lib.ei_device_start_emulating(device, self.sequence)
            if kind in (self.EVENT_DEVICE_REMOVED, self.EVENT_DEVICE_PAUSED):
                for cap, kept in list(self.devices.items()):
                    if kept == device:
                        lib.ei_device_unref(kept)
                        del self.devices[cap]
            lib.ei_event_unref(event)

    def device(self, cap):
        if cap not in self.devices:
            raise RuntimeError("the compositor took the device away")
        return self.devices[cap]

    def frame(self, device):
        self.lib.ei_device_frame(device, self.lib.ei_now(self.ei))
        self.dispatch()

    def move_to(self, x, y):
        device = self.device(self.CAP_POINTER_ABSOLUTE)
        self.lib.ei_device_pointer_motion_absolute(device, x, y)
        self.frame(device)

    def click(self):
        self.button(True)
        self.button(False)

    def button(self, pressed):
        device = self.device(self.CAP_BUTTON)
        self.lib.ei_device_button_button(device, BTN_LEFT, pressed)
        self.frame(device)

    def key(self, keys):
        device = self.device(self.CAP_KEYBOARD)
        for pressed, order in ((True, keys), (False, list(reversed(keys)))):
            for key in order:
                self.lib.ei_device_keyboard_key(device, KEYS[key], pressed)
                self.frame(device)


def library():
    """libei's C library, its functions given their signatures."""
    pointer = ctypes.c_void_p
    lib = ctypes.CDLL("libei.so.1")
    for name, result, arguments in [
        ("ei_new_sender", pointer, [pointer]),
        ("ei_configure_name", None, [pointer, ctypes.c_char_p]),
        ("ei_setup_backend_fd", ctypes.c_int, [pointer, ctypes.c_int]),
        ("ei_get_fd", ctypes.c_int, [pointer]),
        ("ei_dispatch", None, [pointer]),
        ("ei_get_event", pointer, [pointer]),
        ("ei_now", ctypes.c_uint64, [pointer]),
        ("ei_event_get_type", ctypes.c_int, [pointer]),
        ("ei_event_get_seat", pointer, [pointer]),
        ("ei_event_get_device", pointer, [pointer]),
        ("ei_event_unref", pointer, [pointer]),
        ("ei_device_ref", pointer, [pointer]),
        ("ei_device_unref", pointer, [pointer]),
        ("ei_device_has_capability", ctypes.c_bool, [pointer, ctypes.c_int]),
        ("ei_device_start_emulating", None, [pointer, ctypes.c_uint32]),
        ("ei_device_frame", None, [pointer, ctypes.c_uint64]),
        ("ei_device_pointer_motion_absolute", None, [pointer, ctypes.c_double, ctypes.c_double]),
        ("ei_device_keyboard_key", None, [pointer, ctypes.c_uint32, ctypes.c_bool]),
        ("ei_device_button_button", None, [pointer, ctypes.c_uint32, ctypes.c_bool]),
    ]:
        function = getattr(lib, name)
        function.restype = result
        function.argtypes = arguments
    # Variadic, its arguments typed at each call: the seat, its capabilities as C ints, then a null
    # pointer. An untyped Python int would go as a C int, a pointer cut to 32 bits.
    lib.ei_seat_bind_capabilities.restype = None
    return lib


class Xtest:
    """X11's input through XTest, which `xdotool` gives; its devices last as long as the server.
    Xvfb runs no window manager, and its keys go to no window until one is given the focus: the
    pointer's motion gives it to the window under it, as a manager whose focus follows the
    pointer would."""

    @staticmethod
    def run(*arguments):
        subprocess.run(["xdotool", *arguments], check=True)

    def move_to(self, x, y):
        self.run("mousemove", str(round(x)), str(round(y)))
        under = subprocess.run(
            ["xdotool", "getmouselocation", "--shell"], check=True, capture_output=True, text=True
        ).stdout
        window = dict(line.split("=", 1) for line in under.split())["WINDOW"]
        self.run("windowfocus", window)

    def click(self):
        self.run("click", "1")

    def button(self, pressed):
        self.run("mousedown" if pressed else "mouseup", "1")

    def key(self, keys):
        self.run("key", "+".join(X11_KEYSYMS.get(key, key) for key in keys))

    def dispatch(self):
        pass


def text_of(body, at=0):
    """The string at `at` of a message's arguments, and where the next argument starts."""
    (length,) = struct.unpack_from("<I", body, at)
    return body[at + 4 : at + 4 + max(length, 1) - 1].decode(), at + 4 + length + -length % 4


class Method(Wayland):
    """An input method that a test drives: what the compositor told it of the field, and the edits
    asked of it. It takes no key."""

    def __init__(self, wanted):
        self.on = False
        self.forget()
        super().__init__(wanted)

    def forget(self):
        self.text, self.focus, self.anchor, self.hint, self.purpose = "", 0, 0, 0, 0

    def told(self):
        self.dispatch()
        # The protocols' `password`, 8, and their hint `multiline`, 0x200.
        return (
            f"told {'on' if self.on else 'off'} secret={int(self.purpose == 8)}"
            f" multiline={int(bool(self.hint & 0x200))}"
            f" focus={self.focus} anchor={self.anchor} text={self.text}"
        )

    def surrounding(self, body):
        self.text, at = text_of(body)
        self.focus, self.anchor = struct.unpack_from("<II", body, at)

    def dispatch(self):
        self.roundtrip(self.event)

    def settle(self):
        """Waits until the field is told no more, as between two of a person's keys: sway drops an
        edit that crosses what the field tells, and a person would type it again."""
        self.dispatch()
        while select.select([self], [], [], SETTLED_SECONDS)[0]:
            self.dispatch()


class MethodV2(Method):
    """sway's, through input-method-v2: each edit is applied whole at its `commit`."""

    def __init__(self):
        self.method, self.serial = None, 0
        super().__init__(["wl_seat", "zwp_input_method_manager_v2"])
        self.come()

    def come(self):
        self.serial = 0
        self.method = self.new_id()
        # zwp_input_method_manager_v2.get_input_method.
        self.send(self.bound[1], 0, struct.pack("<II", self.bound[0], self.method))
        self.dispatch()

    def leave(self):
        self.send(self.method, 6, b"")
        self.on = False
        self.dispatch()

    def event(self, sender, opcode, body):
        if sender != self.method:
            return
        if opcode == 0:  # activate: what the field was before is told no more
            self.on = True
            self.forget()
        elif opcode == 1:
            self.on = False
        elif opcode == 2:
            self.surrounding(body)
        elif opcode == 4:
            self.hint, self.purpose = struct.unpack("<II", body)
        elif opcode == 5:
            self.serial += 1
        elif opcode == 6:
            sys.exit("compositor-input: the seat has another input method")

    def edit(self, delete, commit, composing, marked):
        self.settle()
        if delete != (0, 0):
            self.send(self.method, 2, struct.pack("<II", *delete))
        if commit:
            self.send(self.method, 0, self.string(commit))
        if composing:
            arguments = self.string(composing) + struct.pack("<ii", *marked)
            self.send(self.method, 1, arguments)
        self.send(self.method, 3, struct.pack("<I", self.serial))
        self.dispatch()


class MethodV1(Method):
    """KWin's, through input-method-v1, which starts it: a context for each field, whose edits KWin
    gives apart. A clause is styled as the selection, the cursor after what is composed."""

    def __init__(self):
        self.context, self.serial = None, 0
        super().__init__(["zwp_input_method_v1"])
        self.dispatch()

    def event(self, sender, opcode, body):
        if sender == self.bound[0]:
            (context,) = struct.unpack("<I", body)
            if opcode == 0:
                self.context, self.on, self.serial = context, True, 0
                self.forget()
            else:
                # zwp_input_method_context_v1.destroy; another may have been activated before.
                self.send(context, 0, b"")
                if context == self.context:
                    self.context, self.on = None, False
        elif sender == self.context and opcode == 0:
            self.surrounding(body)
        elif sender == self.context and opcode == 2:
            self.hint, self.purpose = struct.unpack("<II", body)
        elif sender == self.context and opcode == 4:
            (self.serial,) = struct.unpack("<I", body)

    def edit(self, delete, commit, composing, marked):
        self.settle()
        if self.context is None:
            raise ValueError("no field takes text")
        serial = struct.pack("<I", self.serial)
        if delete != (0, 0):
            self.send(self.context, 5, struct.pack("<iI", -delete[0], sum(delete)))
        if commit or delete != (0, 0):
            self.send(self.context, 1, serial + self.string(commit))
        if composing or not commit:
            first, last = marked
            if first != last:
                # preedit_styling, `selection`.
                self.send(self.context, 3, struct.pack("<III", first, last - first, 6))
                last = len(composing.encode())
            self.send(self.context, 4, struct.pack("<i", last))
            self.send(self.context, 2, serial + self.string(composing) + self.string(composing))
        self.dispatch()


class MethodYuna:
    """Yuna's own, through a server of its tools for agents, `yuna mcp`, which holds a display for
    the seat made here: no client of Yuna's is a method. It deletes nothing, marks no clause and
    tells only whether a field takes text."""

    def __init__(self):
        self.server = subprocess.Popen(
            ["yuna", "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
        )
        self.asked = 0
        client = {"name": "compositor-input", "version": "0"}
        self.ask(
            "initialize",
            {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": client},
        )
        self.write({"method": "notifications/initialized"})
        size = {"width": 1920, "height": 1080, "rate": 60, "scale": 1.5}
        seat = self.tool("seat", action="create", **size)
        self.seat = seat["seat"]
        print(f"display {seat['socket']}", flush=True)

    def write(self, message):
        self.server.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
        self.server.stdin.flush()

    def ask(self, method, parameters):
        self.asked += 1
        self.write({"id": self.asked, "method": method, "params": parameters})
        for line in self.server.stdout:
            answer = json.loads(line)
            if answer.get("id") == self.asked:
                if "error" in answer:
                    raise RuntimeError(answer["error"])
                return answer["result"]
        sys.exit("compositor-input: yuna mcp ended")

    def tool(self, name, **arguments):
        result = self.ask("tools/call", {"name": name, "arguments": arguments})
        text = result["content"][0]["text"]
        if result.get("isError"):
            raise RuntimeError(text)
        return json.loads(text)

    def told(self):
        on = self.tool("keyboard", action="get", seat=self.seat)["text_field"]
        return f"told {'on' if on else 'off'}"

    def edit(self, delete, commit, composing, _marked):
        if delete != (0, 0):
            raise ValueError("Yuna's method deletes nothing")
        if commit:
            self.tool("keyboard", action="type", seat=self.seat, text=commit)
        if composing or not commit:
            self.tool("keyboard", action="preedit", seat=self.seat, text=composing)


def edit_of(words):
    """The edit that the words of `edit` say, as `Method.edit` takes it: the caret after what is
    composed, unless they mark another part."""
    given = dict(word.split("=", 1) for word in words)
    if unknown := given.keys() - {"delete", "commit", "composing", "marked"}:
        raise ValueError(f"no part {sorted(unknown)} of an edit")
    before, after = (int(count) for count in given.get("delete", "0,0").split(","))
    composing = given.get("composing", "")
    end = len(composing.encode())
    first, last = (int(byte) for byte in given.get("marked", f"{end}-{end}").split("-"))
    return (before, after), given.get("commit", ""), composing, (first, last)


def position(words):
    """The position that `move-to` names, which must lie in the output."""
    x, y = (float(word) for word in words)
    if not (0 <= x < OUTPUT[0] and 0 <= y < OUTPUT[1]):
        raise ValueError(f"({x}, {y}) lies outside the output, {OUTPUT[0]} by {OUTPUT[1]}")
    return x, y


def give(series):
    """Gives a series of inputs to sway or Yuna, from devices held until it ends: `apart`, 200 of
    them each 100 ms after the last, the pointer, its button, the wheel and a key in turn;
    `in-a-row`, the pointer alone, moved 1000 times, about 180 a second, as a mouse moves."""
    devices = Wlroots()
    # Within a window alone on the output: Yuna gives it the left half.
    x, y = OUTPUT[0] / 4, OUTPUT[1] / 2
    if series == "apart":
        count, gap = 200, 0.1
    elif series == "in-a-row":
        count, gap = 1000, 1 / 180
    else:
        sys.exit("usage: scripts/compositor-input.py give apart|in-a-row")
    devices.move_to(x, y)
    due = time.monotonic()
    for step in range(1, count + 1):
        due += gap
        time.sleep(max(0, due - time.monotonic()))
        if series == "in-a-row":
            back = abs(step % 40 - 20)
            devices.move_to(x + 6 * back, y + 2 * back)
        elif step % 4 == 0:
            devices.click()
        elif step % 4 == 1:
            devices.scroll(1)
        elif step % 4 == 2:
            devices.key(["a"])
        else:
            devices.move_to(x + (40 if step % 8 < 4 else 0), y + 15)


def serve(compositor, path):
    """Holds the compositor's devices, and runs each command that a client sends."""
    devices = {
        "sway": Wlroots,
        "yuna": Wlroots,
        "kwin": lambda: Libei("kwin"),
        "mutter": lambda: Libei("mutter"),
        "x11": Xtest,
    }[compositor]()

    def run(words):
        if words[:1] == ["move-to"] and len(words) == 3:
            devices.move_to(*position(words[1:]))
        elif words[:1] == ["key"] and len(words) == 2:
            devices.key(keys_of(words[1]))
        elif words == ["click"]:
            devices.click()
        elif words in (["press"], ["release"]):
            devices.button(words == ["press"])
        else:
            raise ValueError(f"no command {' '.join(words)!r}")

    listen(devices, path, run)


def serve_method(compositor, path):
    """Is the compositor's input method, and runs each command that a client sends."""
    method = {"sway": MethodV2, "kwin": MethodV1, "yuna": MethodYuna}[compositor]()

    def run(words):
        if words == ["told"]:
            return method.told()
        if words[:1] == ["edit"]:
            method.edit(*edit_of(words[1:]))
        elif words in (["leave"], ["come"]) and hasattr(method, words[0]):
            getattr(method, words[0])()
        else:
            raise ValueError(f"no command {' '.join(words)!r}")
        return None

    listen(method, path, run)


def listen(devices, path, run):
    """Gives `run` the words of each command that a client sends to the socket `path`, a line
    each, and answers what it gives, else `done`, or its error; reads meanwhile what the compositor
    sends to `devices`."""
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen()
    # Ready: the script that started this waits for the socket.
    watched = [listener] + ([devices] if hasattr(devices, "fileno") else [])
    while True:
        ready = select.select(watched, [], [])[0]
        if devices in ready:
            devices.dispatch()
        if listener not in ready:
            continue
        client, _ = listener.accept()
        with client, client.makefile("rw") as stream:
            words = stream.readline().split()
            try:
                answer = run(words) or "done"
            except (ValueError, RuntimeError, subprocess.CalledProcessError) as error:
                answer = f"error: {error}"
            stream.write(answer + "\n")


def send(words):
    """Sends a command to the program that serves, and fails if it did not run it."""
    path = os.environ.get("SLIME_COMPOSITOR_INPUT")
    if not path:
        sys.exit(
            "compositor-input: SLIME_COMPOSITOR_INPUT names no socket: the compositor takes no input"
        )
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as client:
        client.connect(path)
        with client.makefile("rw") as stream:
            stream.write(" ".join(words) + "\n")
            stream.flush()
            answer = stream.readline().strip()
    if answer != "done":
        sys.exit(f"compositor-input: {answer or 'no answer'}")


def main():
    arguments = sys.argv[1:]
    if (
        arguments[:1] == ["serve"]
        and len(arguments) == 3
        and arguments[1] in ("sway", "yuna", "kwin", "mutter", "x11")
    ):
        serve(arguments[1], arguments[2])
    elif (
        arguments[:1] == ["method"]
        and len(arguments) == 3
        and arguments[1] in ("sway", "kwin", "yuna")
    ):
        serve_method(arguments[1], arguments[2])
    elif (
        (arguments[:1] == ["move-to"] and len(arguments) == 3)
        or (arguments[:1] == ["key"] and len(arguments) == 2)
        or arguments in (["click"], ["press"], ["release"])
    ):
        send(arguments)
    elif arguments[:1] == ["give"] and len(arguments) == 2:
        give(arguments[1])
    else:
        sys.exit(__doc__.split("\n\n")[1])


if __name__ == "__main__":
    main()
