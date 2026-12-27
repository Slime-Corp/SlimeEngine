"""Reads and uses an example's window as a screen reader does, through AT-SPI, the service that Orca
reads on Linux (docs/adr/0146-screen-readers.md). scripts/screen-reader-check.sh runs it, on a
session bus of its own where the AT-SPI service runs. It fails with a message at the first thing
that does not hold.

`interface`, while the engine's `interface` example runs: it finds the example's tree, reads its
bar, its buttons and its fields, a field's text, caret and words and the field of numbers' value,
gives the field of text another text, which the example reads as committed, moves the caret, and
presses the button that opens the dialog.

`application <program> <log>`: it starts uwui's desktop host's example of that program itself, with
`--commands`, its log written in `<log>`, and reads and uses it as docs/adr/0397-*.md says: the
tree asked before the first frame, its buttons pressed, its fields given a value, the secret one
never spelled, each box where the platform places it, a title changed while nothing is drawn, a
modal dialog, a notification announced, a second window closed while it is read and what it leaves
on the bus, an ask on an element gone, the device and the surface lost, a client killed as it reads,
a reader that goes, comes back and comes and goes while the window draws, and the program at rest
with and without one.

`alone <program> <log>`: the same example starts, adds a row and ends where no AT-SPI answers.
"""

import glob
import os
import queue
import re
import subprocess
import sys
import threading
import time
from xml.etree import ElementTree

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, Gio, GLib  # noqa: E402


def fail(message):
    print(f"screen reader check: {message}", file=sys.stderr)
    # What AT-SPI's registry holds, to tell a registry that never answered from an application
    # that never came.
    try:
        desktop = Atspi.get_desktop(0)
        names = [
            desktop.get_child_at_index(index).get_name()
            for index in range(desktop.get_child_count())
        ]
        print(f"screen reader check: the desktop holds {names}", file=sys.stderr)
    except GLib.Error as error:
        print(f"screen reader check: the desktop cannot be read: {error}", file=sys.stderr)
    sys.exit(1)


def until(what, find, seconds=30.0, apart=0.1):
    """Asks `find` again, `apart` seconds apart, until it gives something, as the example's
    frames apply what was asked."""
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        try:
            found = find()
        except GLib.Error:
            # An element that a frame replaced while it was read.
            found = None
        if found:
            return found
        time.sleep(apart)
    fail(f"{what}: not within {seconds:.0f} seconds")


def application(name):
    """The application of AT-SPI's desktop named `name`."""
    desktop = Atspi.get_desktop(0)
    for index in range(desktop.get_child_count()):
        child = desktop.get_child_at_index(index)
        if child is not None and child.get_name() == name:
            return child
    return None


def walk(node):
    """`node` and every node below it."""
    nodes = [node]
    for index in range(node.get_child_count()):
        child = node.get_child_at_index(index)
        if child is not None:
            nodes.extend(walk(child))
    return nodes


def find(app, role, name=None):
    """The first node below `app` of the role `role`, named `name` when given."""
    for node in walk(app):
        if node.get_role_name() == role and (name is None or node.get_name() == name):
            return node
    return None


def text_of(node):
    return Atspi.Text.get_text(node, 0, Atspi.Text.get_character_count(node))


def entry_holding(app, text):
    """The field of text of `app`, when it holds `text`."""
    node = find(app, "entry", "name")
    return node if node is not None and text_of(node) == text else None


def interface():
    app = until("the example's tree", lambda: application("interface"), seconds=90.0)
    frame = until("the window", lambda: find(app, "frame"))
    if frame.get_name() != "SlimeEngine interface example":
        fail(f"the window is named {frame.get_name()!r}")
    bar = until("the bar", lambda: find(app, "tool bar", "bar"))
    buttons = [node for node in walk(bar) if node.get_role_name() == "button"]
    if len(buttons) < 2:
        fail(f"the bar holds {len(buttons)} buttons")
    if Atspi.Action.get_n_actions(buttons[0]) < 1:
        fail("a button takes no action")

    # The field of text: its text, its caret at its end, and its words with the spaces after them.
    entry = until("the field of text", lambda: find(app, "entry", "name"))
    if text_of(entry) != "a name":
        fail(f"the field holds {text_of(entry)!r}")
    if Atspi.Text.get_caret_offset(entry) != 6:
        fail(f"the caret is at {Atspi.Text.get_caret_offset(entry)}")
    word = Atspi.Text.get_string_at_offset(entry, 1, Atspi.TextGranularity.WORD).content
    if word != "a ":
        fail(f"the word at 1 is {word!r}")
    number = until("the field of numbers", lambda: find(app, "spin button", "scale"))
    if Atspi.Value.get_current_value(number) != 1.0:
        fail(f"the field of numbers holds {Atspi.Value.get_current_value(number)}")

    # A text given, as a screen reader lets a person type it: the example reads it as committed.
    if not Atspi.EditableText.set_text_contents(entry, "Orca reads"):
        fail("the field took no text")
    until("the text committed", lambda: find(app, "label", "name Orca reads"))
    entry = until("the field's new text", lambda: entry_holding(app, "Orca reads"))
    if not Atspi.Text.set_caret_offset(entry, 2):
        fail("the field took no caret")
    until("the caret moved", lambda: Atspi.Text.get_caret_offset(entry) == 2)

    # The first button pressed: it opens the dialog.
    opener = until("the bar's first button", lambda: find(app, "button", buttons[0].get_name()))
    if not Atspi.Action.do_action(opener, 0):
        fail("the button took no click")
    until("the dialog open", lambda: find(app, "dialog"))


class Example:
    """uwui's desktop host's example, given commands on its input, its lines read as they come."""

    def __init__(self, program, log):
        self.log = log
        environment = dict(os.environ, WAYLAND_DEBUG="client")
        self.process = subprocess.Popen(
            [program, "--commands"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=open(log, "w"),
            env=environment,
            text=True,
            bufsize=1,
        )
        self.lines = queue.Queue()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.process.stdout:
            self.lines.put(line.rstrip("\n"))

    def told(self, wanted):
        """Its lines up to the one that starts with `wanted`, which it gives."""
        deadline = time.monotonic() + 20.0
        while True:
            try:
                line = self.lines.get(timeout=max(deadline - time.monotonic(), 0.01))
            except queue.Empty:
                state = self.process.poll()
                fail(f"the example did not write {wanted!r}; its status: {state}")
            if line.startswith(wanted):
                return line

    def command(self, command, told):
        self.process.stdin.write(command + "\n")
        return self.told(told)

    def written(self):
        with open(self.log) as log:
            return log.read()

    def switches(self):
        """How many times each of its threads left its core."""
        counts = {}
        for path in glob.glob(f"/proc/{self.process.pid}/task/*/status"):
            with open(path) as status:
                counts[path] = [int(count) for count in re.findall(r"ctxt_switches:\s*(\d+)", status.read())]
        return counts

    def rests(self, what):
        """None of its threads wakes for two seconds, once it settled."""
        deadline = time.monotonic() + 30.0
        before = self.switches()
        while time.monotonic() < deadline:
            time.sleep(2.0)
            after = self.switches()
            if after == before:
                return
            before = after
        fail(f"the example does not rest {what}")

    def ends(self):
        """It ends cleanly, as a termination signal asks."""
        self.process.terminate()
        self.told("stopped")
        self.told("dropped")
        status = self.process.wait(timeout=20)
        if status != 0:
            fail(f"the example ended with status {status}")
        if "AccessKit panicked" in self.written():
            fail("AccessKit panicked in the example")


def last(pattern, text):
    """The numbers of the last match of `pattern` in `text`, if any."""
    found = re.findall(pattern, text)
    return [float(number) for number in found[-1]] if found else None


def middle(node, coordinates):
    box = Atspi.Component.get_extents(node, coordinates)
    return [box.x + box.width / 2.0, box.y + box.height / 2.0]


def expect_place(what, given, wanted):
    if any(abs(a - b) > 1.5 for a, b in zip(given, wanted)):
        fail(f"{what}: AT-SPI gives {given}, it lies at {wanted}")


def places(example, app):
    """The box of *Add* lies where the platform places it: on Wayland, in logical pixels from the
    corner of the window's geometry, whatever the margins of its frame and its scale; on X11, on the
    screen, the window moved there."""
    where = example.command("where main/window/bar/add", "at ").split()
    [x, y] = [float(where[1]), float(where[2])]
    if os.environ.get("WAYLAND_DISPLAY"):
        log = example.written()
        scale = scale_of(log)
        [left, top] = last(r"set_window_geometry\((-?\d+), (-?\d+),", log) or [0.0, 0.0]
        wanted = [x / scale - left, y / scale - top]
        add = until("*Add*", lambda: find(app, "button", "Add"))
        expect_place("*Add* in its window", middle(add, Atspi.CoordType.WINDOW), wanted)
        print(f"boxes: right at scale {scale:g}, margins of {left:g} and {top:g}")
        return
    pid = str(example.process.pid)
    run = lambda *arguments: subprocess.run(
        ["xdotool", *arguments], check=True, capture_output=True, text=True
    ).stdout
    window = run("search", "--sync", "--pid", pid).split()[0]
    for at in ([0, 0], [240, 130]):
        run("windowmove", "--sync", window, *map(str, at)) if at != [0, 0] else None
        geometry = run("getwindowgeometry", "--shell", window)
        origin = [float(re.search(rf"^{side}=(-?\d+)", geometry, re.M)[1]) for side in "XY"]
        wanted = [origin[0] + x, origin[1] + y]

        def placed():
            add = find(app, "button", "Add")
            given = middle(add, Atspi.CoordType.SCREEN)
            return all(abs(a - b) <= 1.5 for a, b in zip(given, wanted))

        until(f"*Add* on the screen at {wanted}", placed, seconds=10.0)
    print("boxes: right on the screen, the window moved")


def scale_of(log):
    """The scale that the window draws at, which the compositor prefers."""
    preferred = re.findall(r"preferred_scale\((\d+)\)", log)
    return int(preferred[-1]) / 120.0 if preferred else 1.0


class Bus:
    """The session's switch of AT-SPI, and its bus, read below libatspi."""

    def __init__(self):
        self.session = Gio.bus_get_sync(Gio.BusType.SESSION)
        [address] = self.call(self.session, "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress")
        flags = (
            Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT
            | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION
        )
        self.a11y = Gio.DBusConnection.new_for_address_sync(address, flags, None, None)

    def call(self, bus, name, path, interface, method, arguments=None):
        return bus.call_sync(
            name, path, interface, method, arguments, None, Gio.DBusCallFlags.NONE, 10_000, None
        ).unpack()

    def turn(self, on):
        """AT-SPI on, as a screen reader that starts turns it, or off, as the last that goes does."""
        arguments = GLib.Variant("(ssv)", ("org.a11y.Status", "IsEnabled", GLib.Variant("b", on)))
        self.call(
            self.session,
            "org.a11y.Bus",
            "/org/a11y/bus",
            "org.freedesktop.DBus.Properties",
            "Set",
            arguments,
        )

    def client(self, name):
        """The address of the application `name` on the bus, None while it is not there."""
        registry, root = "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root"
        interface = "org.a11y.atspi.Accessible"
        [children] = self.call(self.a11y, registry, root, interface, "GetChildren")
        for client, path in children:
            [given] = self.call(
                self.a11y,
                client,
                path,
                "org.freedesktop.DBus.Properties",
                "Get",
                GLib.Variant("(ss)", (interface, "Name")),
            )
            if given == name:
                return client
        return None

    def objects(self, name):
        """How many objects each window of the application `name` holds on the bus."""
        client = self.client(name)
        if client is None:
            return {}
        [xml] = self.call(
            self.a11y,
            client,
            "/org/a11y/atspi/accessible",
            "org.freedesktop.DBus.Introspectable",
            "Introspect",
        )
        return {
            window.get("name"): len(window.findall("node"))
            for window in ElementTree.fromstring(xml).findall("node")
            if window.get("name").isdigit()
        }


def press(app, name):
    button = until(f"the button {name!r}", lambda: find(app, "button", name))
    if not Atspi.Action.do_action(button, 0):
        fail(f"{name!r} took no press")


def windows(app):
    return [node.get_name() for node in walk(app) if node.get_role_name() == "frame"]


def use(program, log):
    """Reads and uses uwui's desktop host's example."""
    bus = Bus()
    # A screen reader runs already: the window's tree is asked as it opens, before its first frame.
    example = Example(program, log)
    example.told("started")
    came = lambda: application("application")
    app = until("the example's tree", came, seconds=60.0)
    until("the window", lambda: windows(app) == ["uwui application"])

    press(app, "Add")
    example.told("added Added 1")
    places(example, app)

    # The element that takes the keys, where the compositor gave the window the keyboard.
    if re.search(r"wl_keyboard[#@]\d+\.enter\(", example.written()):
        example.command("focus main/window/bar/about", "focusing")
        about = until("*About*", lambda: find(app, "button", "About"))
        focused = lambda: about.get_state_set().contains(Atspi.StateType.FOCUSED)
        until("the focus on *About*", focused)
        print("focus: told")
    else:
        print("focus: not checked, no compositor gave the window the keyboard")

    # A field given a value, which the example reads as committed; a secret, never spelled.
    entry = until("the field", lambda: find(app, "entry", "name"))
    if not Atspi.EditableText.set_text_contents(entry, "by a reader"):
        fail("the field took no text")
    until("the field's new text", lambda: entry_holding(app, "by a reader"))
    press(app, "Add")
    example.told("added by a reader")
    example.command("fields", "showing the fields")
    until("the secret field", lambda: find(app, "password text", "secret"))
    example.command("set main/window/fields/secret hunter2", "setting")
    example.command("holds main/window/fields/secret", "holds hunter2")
    # What was asked after it is told with it, or later.
    example.command("write told", "writing")
    until("a text written after it", lambda: entry_holding(app, "told"))
    for node in walk(app):
        said = [node.get_name(), node.get_description()]
        if node.get_text_iface() is not None:
            said.append(text_of(node))
        if any("hunter2" in each for each in said):
            fail(f"a {node.get_role_name()} spells the secret")

    # At rest while it is read; then a notification that comes after a rest longer than it shows is
    # said as it comes, without its button.
    example.rests("while it is read")
    time.sleep(4.0)
    said = []
    listener = Atspi.EventListener.new(lambda event: said.append(event.any_data))
    listener.register("object:announcement")
    example.command("notify Saved", "notifying")

    def announced():
        while GLib.MainContext.default().iteration(False):
            pass
        return said

    until("the notification said", announced)
    if [str(each) for each in said] != ["Saved"]:
        fail(f"the notification is said {said}")
    listener.deregister("object:announcement")

    # Its title, which asks no frame where the compositor draws it: a zero character in it, which
    # D-Bus refuses, would take the whole program off the bus.
    example.command("title Another\0title", "naming the window")
    until("the window's new title", lambda: windows(app) == ["Another title"])

    # A dialog, modal; its button gone once pressed: an ask that names it does nothing.
    press(app, "About")
    dialog = until("the dialog", lambda: find(app, "dialog", "about"))
    if not dialog.get_state_set().contains(Atspi.StateType.MODAL):
        fail("the dialog is not told modal")
    close = until("its button", lambda: find(dialog, "button", "Close"))
    Atspi.Action.do_action(close, 0)
    until("the dialog closed", lambda: find(app, "dialog", "about") is None)
    try:
        Atspi.Action.do_action(close, 0)
    except GLib.Error:
        pass

    # A second window, closed as it is read: it leaves nothing on the bus but its own object.
    example.command("window", "opened window 1")
    until("the second window", lambda: len(windows(app)) == 2)
    other = until(
        "its button",
        lambda: next(
            find(node, "button", "Close")
            for node in walk(app)
            if node.get_role_name() == "frame" and node.get_name() == "uwui application 1"
        ),
    )
    held = bus.objects("application")
    if len(held) != 2 or min(held.values()) < 3:
        fail(f"the windows hold {held} objects on the bus")
    Atspi.Action.do_action(other, 0)
    example.told("window 1 closed")
    until("the second window gone", lambda: windows(app) == ["Another title"])
    left = bus.objects("application")
    first, second = sorted(held)
    if left.get(second, 0) > 1:
        fail(f"the window closed leaves {left[second]} objects on the bus")

    # A device and a surface lost: the window is still read, and used.
    for loss, told in (("lose device", "losing the device"), ("lose surface", "losing the surface")):
        example.command(loss, told)
        press(app, "Add")
        example.told("added told")
        rows = len(walk(app))
        example.command(f"title After {loss}", "naming the window")
        until(f"the title after {loss}", lambda: windows(app) == [f"After {loss}"])
        if rows < 10:
            fail(f"the window holds {rows} elements after {loss}")

    # A client killed as it reads.
    reader = subprocess.Popen([sys.executable, __file__, "walk", "application"], stdout=subprocess.PIPE)
    reader.stdout.readline()
    press(app, "Add")
    reader.kill()
    reader.wait()
    example.told("added told")

    # The reader goes: the program leaves the bus, and rests. It comes back, many times while the
    # window draws at each frame: each time the whole tree, and never a part of it.
    bus.turn(False)
    until("the example gone from AT-SPI", lambda: came() is None)
    example.rests("without a reader")
    example.command("spin", "spinning")
    # Each time it goes, the window is being told what changed. AccessKit must see it gone before it
    # comes back: of two changes at once, it reads only the last.
    for turn in range(60):
        bus.turn(True)
        until("the example on the bus", lambda: bus.client("application"), apart=0.002)
        time.sleep(0.001 * (turn % 17))
        bus.turn(False)
        until("the example off the bus", lambda: bus.client("application") is None, apart=0.002)
    bus.turn(True)
    app = until("the example's tree again", came)
    until("its window again", lambda: windows(app) == ["After lose surface"])
    press(app, "Add")
    example.told("added told")

    # A window that no one sees, minimized: what the reader does there is told still, a dialog laid
    # out in more frames than one, then it rests, an endless motion in it or not.
    # sway minimizes nothing, nor does X11 without a window manager.
    if os.environ.get("SLIME_SERIES", "yuna") not in ("sway", "x11"):
        example.command("minimize", "minimizing")
        example.rests("minimized, while it is read")
        press(app, "About")
        press(until("the dialog", lambda: find(app, "dialog", "about")), "Close")
        until("the dialog closed", lambda: find(app, "dialog", "about") is None)
        example.command("fields", "showing the fields")
        press(app, "Add")
        example.told("added told")
        # A notification goes at its time, which no ask brings.
        example.command("notify Gone soon", "notifying")
        shows = lambda: any("Gone soon" in node.get_name() for node in walk(app))
        until("the notification", shows)
        until("the notification gone", lambda: not shows(), seconds=15.0)
        example.rests("minimized, once it was used")
        print("hidden: read, used and at rest")
    example.ends()


def alone(program, log):
    """The example starts, answers and ends where the session's bus has no AT-SPI."""
    example = Example(program, log)
    example.told("started")
    example.command("window", "opened window 1")
    example.command("close 1", "closing window 1")
    example.rests("without AT-SPI")
    example.ends()


def reads_for_ever(name):
    """Reads the application `name` again and again, until it is killed."""
    app = until("the example's tree", lambda: application(name))
    print("reading", flush=True)
    while True:
        for node in walk(app):
            try:
                Atspi.Component.get_extents(node, Atspi.CoordType.WINDOW)
            except GLib.Error:
                pass


match sys.argv[1:]:
    case ["interface"]:
        interface()
    case ["application", program, log]:
        use(program, log)
    case ["alone", program, log]:
        alone(program, log)
    case ["walk", name]:
        reads_for_ever(name)
    case _:
        sys.exit(__doc__)
print(f"screen reader check: {sys.argv[1]} ... ok")
