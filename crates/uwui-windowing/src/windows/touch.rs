//! Touch and the pen, from Win32's pointer messages, turned into the host's input
//! (`docs/adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md`):
//! what the layer reads of a pointer's state at each message, knowing neither the window nor the
//! clock.
//!
//! - *A finger* is a pointer of its own (`crate::fingers`), keyed by Windows' number of its
//!   pointer, which Windows may give again once the finger lifted. A finger whose capture another
//!   window took, or whose point Windows flags cancelled, leaves without lifting, so that it
//!   presses nothing; its enters and leaves tell nothing that its contact does not.
//! - *The pen* is the mouse, as on Wayland and X11, its pressure and tilt not read: each
//!   of its points moves the mouse, its contact presses the primary button and its lift releases
//!   it; its leave, its capture taken or its cancel let the mouse leave. Windows numbers the pen
//!   anew each time it comes near: a point of another number than the pen followed lets
//!   that one leave first.
//!
//! Only the point of each message is read: those that Windows coalesced into it are not, as the
//! mouse's are not.

use uwui_types::input::{ButtonState, MouseButton, Pointer};
use uwui_types::time::{EventTime, Instant};
use windows_sys::Win32::Foundation::WPARAM;
use windows_sys::Win32::UI::Input::Pointer::{
    POINTER_FLAG_CANCELED, POINTER_FLAG_INCONTACT, POINTER_FLAGS,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    POINTER_INPUT_TYPE, PT_PEN, PT_TOUCH, WM_NCPOINTERDOWN, WM_NCPOINTERUP, WM_NCPOINTERUPDATE,
    WM_POINTERDOWN, WM_POINTERLEAVE, WM_POINTERUP, WM_POINTERUPDATE,
};

use crate::Input;
use crate::fingers::Fingers;

/// What moves a pointer of Windows', of those that the layer reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Device {
    Finger,
    Pen,
}

/// The device of a pointer of Windows' type `kind`: none for the mouse or a touchpad, which the
/// layer leaves to Windows.
pub(super) fn device(kind: POINTER_INPUT_TYPE) -> Option<Device> {
    match kind {
        PT_TOUCH => Some(Device::Finger),
        PT_PEN => Some(Device::Pen),
        _ => None,
    }
}

/// The number of the pointer that a pointer message's `wparam` names, its low word.
pub(super) fn pointer_id(wparam: WPARAM) -> u32 {
    (wparam & 0xFFFF) as u32
}

/// Windows' hit test of the point of a non-client pointer message, whose first parameter is
/// `wparam`: its high word.
pub(super) fn hit_code(wparam: WPARAM) -> u32 {
    ((wparam >> 16) & 0xFFFF) as u32
}

/// The client area's pointer message that says what its non-client `message` does, for a point that
/// the host takes as its own, a button of its bar; none for another message.
pub(super) fn in_client(message: u32) -> Option<u32> {
    Some(match message {
        WM_NCPOINTERDOWN => WM_POINTERDOWN,
        WM_NCPOINTERUPDATE => WM_POINTERUPDATE,
        WM_NCPOINTERUP => WM_POINTERUP,
        _ => return None,
    })
}

/// Whether the point of the client area's message `message`, with `flags`, on a button of the
/// host's bar, starts what the host then follows: a contact that goes down there, or the pen that
/// hovers it. A contact that crosses it went down elsewhere, on the caption, and is Windows' to its
/// lift: Microsoft calls undefined what comes of a pointer's messages read in part.
pub(super) fn begins(message: u32, flags: POINTER_FLAGS) -> bool {
    message == WM_POINTERDOWN || message == WM_POINTERUPDATE && flags & POINTER_FLAG_INCONTACT == 0
}

/// When a point came, on the host's clock: at `counted`, its performance counter's time where
/// Windows gives one, never after its reception `received`; else at its reception.
pub(super) fn stamped(counted: Option<Instant>, received: Instant) -> EventTime {
    counted.map_or(EventTime::received(received), |at| {
        EventTime::anchored(at.min(received))
    })
}

/// A pointer's state at one of its messages, as `GetPointerInfo` tells it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Point {
    pub(super) device: Device,
    /// Windows' number of the pointer.
    pub(super) id: u32,
    pub(super) flags: POINTER_FLAGS,
    /// Where, in the window's physical pixels.
    pub(super) at: [f32; 2],
}

/// What a pointer's message gives the host.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Inputs {
    /// Told at its reception: a pointer cancelled, or left behind by another of its kind.
    pub(super) received: Vec<Input>,
    /// Told at the point's time.
    pub(super) timed: Vec<Input>,
}

/// The pen followed, by Windows' number, and whether it touches.
#[derive(Clone, Copy, Debug)]
struct Pen {
    id: u32,
    touching: bool,
}

/// The fingers and the pen on the window.
#[derive(Debug, Default)]
pub(super) struct Pointers {
    fingers: Fingers<u32>,
    pen: Option<Pen>,
}

impl Pointers {
    /// The point `point` that the message `message` gives: a pointer down, moved, up, entered or
    /// left.
    pub(super) fn point(&mut self, message: u32, point: &Point) -> Inputs {
        if point.flags & POINTER_FLAG_CANCELED != 0 {
            // Departing abnormally: what it began does not complete.
            return Inputs {
                received: self.lost(point.id).into_iter().collect(),
                timed: Vec::new(),
            };
        }
        match point.device {
            Device::Finger => self.finger(message, point),
            Device::Pen => self.pen(message, point),
        }
    }

    /// The pointer `id` taken by another window, or cancelled: a finger leaves without lifting, the
    /// pen lets the mouse leave; nothing for a pointer not followed.
    pub(super) fn lost(&mut self, id: u32) -> Option<Input> {
        if self.pen.is_some_and(|pen| pen.id == id) {
            self.pen = None;
            return Some(Input::PointerLeft {
                pointer: Pointer::MOUSE,
            });
        }
        self.fingers.cancel_one(id)
    }

    /// Whether the pen lies near the window, moving the mouse's pointer.
    pub(super) fn pen_near(&self) -> bool {
        self.pen.is_some()
    }

    /// Whether the pointer `id` touches, its contact told to the host, which then hears of it
    /// until it lifts, wherever it goes.
    pub(super) fn touching(&self, id: u32) -> bool {
        self.fingers.touches(id) || self.pen.is_some_and(|pen| pen.id == id && pen.touching)
    }

    fn finger(&mut self, message: u32, &Point { id, at, .. }: &Point) -> Inputs {
        match message {
            WM_POINTERDOWN => {
                let touched = self.fingers.down(id, at);
                Inputs {
                    received: touched.replaced.into_iter().collect(),
                    timed: touched.inputs.into(),
                }
            }
            WM_POINTERUPDATE => Inputs {
                received: Vec::new(),
                timed: self.fingers.moved(id, at).into_iter().collect(),
            },
            WM_POINTERUP => Inputs {
                received: Vec::new(),
                timed: self.fingers.up(id).map(Vec::from).unwrap_or_default(),
            },
            // Its enters and leaves: nothing that its contact does not tell.
            _ => Inputs::default(),
        }
    }

    fn pen(&mut self, message: u32, &Point { id, at: [x, y], .. }: &Point) -> Inputs {
        let mouse = Pointer::MOUSE;
        let mut inputs = Inputs::default();
        if message == WM_POINTERLEAVE {
            if self.pen.is_some_and(|pen| pen.id == id) {
                self.pen = None;
                inputs.timed.push(Input::PointerLeft { pointer: mouse });
            }
            return inputs;
        }
        if self.pen.is_some_and(|pen| pen.id != id) {
            self.pen = None;
            inputs.received.push(Input::PointerLeft { pointer: mouse });
        }
        let pen = self.pen.get_or_insert(Pen {
            id,
            touching: false,
        });
        inputs.timed.push(Input::PointerMoved {
            pointer: mouse,
            x,
            y,
        });
        let state = match message {
            WM_POINTERDOWN if !pen.touching => ButtonState::Pressed,
            WM_POINTERUP if pen.touching => ButtonState::Released,
            _ => return inputs,
        };
        pen.touching = state == ButtonState::Pressed;
        inputs.timed.push(Input::PointerButton {
            pointer: mouse,
            button: MouseButton::Left,
            state,
        });
        inputs
    }
}

#[cfg(test)]
mod tests {
    use uwui_types::input::PointerId;
    use windows_sys::Win32::UI::Input::Pointer::{
        POINTER_FLAG_DOWN, POINTER_FLAG_FIRSTBUTTON, POINTER_FLAG_INRANGE, POINTER_FLAG_UP,
        POINTER_FLAG_UPDATE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{PT_MOUSE, PT_TOUCHPAD, WM_POINTERENTER};

    use super::*;

    fn finger(id: u32) -> Pointer {
        Pointer::finger(PointerId(id))
    }

    /// A point of `device`'s pointer `id` at `at`, with `flags`.
    fn point(device: Device, id: u32, flags: POINTER_FLAGS, at: [f32; 2]) -> Point {
        Point {
            device,
            id,
            flags,
            at,
        }
    }

    const TOUCHING: POINTER_FLAGS =
        POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT | POINTER_FLAG_FIRSTBUTTON;

    fn moved(pointer: Pointer, x: f32, y: f32) -> Input {
        Input::PointerMoved { pointer, x, y }
    }

    fn button(pointer: Pointer, state: ButtonState) -> Input {
        Input::PointerButton {
            pointer,
            button: MouseButton::Left,
            state,
        }
    }

    fn timed(inputs: impl Into<Vec<Input>>) -> Inputs {
        Inputs {
            received: Vec::new(),
            timed: inputs.into(),
        }
    }

    fn received(inputs: impl Into<Vec<Input>>) -> Inputs {
        Inputs {
            received: inputs.into(),
            timed: Vec::new(),
        }
    }

    #[test]
    fn touch_and_the_pen_are_read_and_the_mouse_and_a_touchpad_left_to_windows() {
        assert_eq!(device(PT_TOUCH), Some(Device::Finger));
        assert_eq!(device(PT_PEN), Some(Device::Pen));
        assert_eq!(device(PT_MOUSE), None);
        assert_eq!(device(PT_TOUCHPAD), None);
        // The pointer's number is the low word; the high word holds the message's flags.
        assert_eq!(pointer_id(0x0006_0123), 0x0123);
    }

    #[test]
    fn a_point_outside_the_client_area_is_the_clients_its_contact_followed_until_it_lifts() {
        for (outside, inside) in [
            (WM_NCPOINTERDOWN, WM_POINTERDOWN),
            (WM_NCPOINTERUPDATE, WM_POINTERUPDATE),
            (WM_NCPOINTERUP, WM_POINTERUP),
        ] {
            assert_eq!(in_client(outside), Some(inside), "{outside:#x}");
            assert_eq!(in_client(inside), None, "{inside:#x}");
        }
        // The hit test lies in the high word, the pointer's number in the low one.
        assert_eq!(hit_code(0x0009_0123), 9);
        // On a button: a contact down there, the pen near; not one that comes from the caption.
        assert!(begins(WM_POINTERDOWN, TOUCHING | POINTER_FLAG_DOWN));
        assert!(begins(WM_POINTERUPDATE, POINTER_FLAG_INRANGE));
        assert!(!begins(WM_POINTERUPDATE, TOUCHING | POINTER_FLAG_UPDATE));
        assert!(!begins(
            WM_POINTERUP,
            POINTER_FLAG_INRANGE | POINTER_FLAG_UP
        ));
        let mut pointers = Pointers::default();
        assert!(!pointers.touching(7));
        for device in [Device::Finger, Device::Pen] {
            let at = |flags| point(device, 7, flags, [1.0, 2.0]);
            pointers.point(WM_POINTERDOWN, &at(TOUCHING | POINTER_FLAG_DOWN));
            assert!(pointers.touching(7) && !pointers.touching(8), "{device:?}");
            pointers.point(WM_POINTERUP, &at(POINTER_FLAG_INRANGE | POINTER_FLAG_UP));
            assert!(!pointers.touching(7), "{device:?}");
        }
        // The pen lifted hovers still, and touches nothing.
        assert!(pointers.pen_near());
    }

    #[test]
    fn a_point_is_told_at_its_count_never_after_its_reception_else_at_its_reception() {
        let at = |micros: u64| Instant::from_nanos(micros * 1_000);
        assert_eq!(
            stamped(Some(at(9_000)), at(10_000)),
            EventTime::anchored(at(9_000))
        );
        // A count that says later than its reception: told at its reception.
        assert_eq!(
            stamped(Some(at(10_500)), at(10_000)),
            EventTime::anchored(at(10_000))
        );
        assert_eq!(stamped(None, at(10_000)), EventTime::received(at(10_000)));
    }

    #[test]
    fn a_finger_touches_moves_and_lifts_its_enters_and_leaves_telling_nothing() {
        let mut pointers = Pointers::default();
        let finger_point = |flags, at| point(Device::Finger, 7, flags, at);
        // Windows tells a finger that touches down, then entered.
        assert_eq!(
            pointers.point(
                WM_POINTERDOWN,
                &finger_point(TOUCHING | POINTER_FLAG_DOWN, [10.0, 20.0])
            ),
            timed([
                moved(finger(1), 10.0, 20.0),
                button(finger(1), ButtonState::Pressed)
            ])
        );
        assert_eq!(
            pointers.point(WM_POINTERENTER, &finger_point(TOUCHING, [10.0, 20.0])),
            Inputs::default()
        );
        assert_eq!(
            pointers.point(
                WM_POINTERUPDATE,
                &finger_point(TOUCHING | POINTER_FLAG_UPDATE, [-3.0, 25.0])
            ),
            timed([moved(finger(1), -3.0, 25.0)])
        );
        assert_eq!(
            pointers.point(
                WM_POINTERUP,
                &finger_point(POINTER_FLAG_INRANGE | POINTER_FLAG_UP, [-3.0, 25.0])
            ),
            timed([
                button(finger(1), ButtonState::Released),
                Input::PointerLeft { pointer: finger(1) },
            ])
        );
        assert_eq!(
            pointers.point(WM_POINTERLEAVE, &finger_point(0, [-3.0, 25.0])),
            Inputs::default()
        );
        // Windows' number given again: another finger.
        assert_eq!(
            pointers
                .point(
                    WM_POINTERDOWN,
                    &finger_point(TOUCHING | POINTER_FLAG_DOWN, [0.0, 0.0])
                )
                .timed[1],
            button(finger(2), ButtonState::Pressed)
        );
    }

    #[test]
    fn a_finger_cancelled_or_taken_leaves_without_lifting_the_others_staying() {
        let mut pointers = Pointers::default();
        let down = |id| point(Device::Finger, id, TOUCHING | POINTER_FLAG_DOWN, [0.0, 0.0]);
        pointers.point(WM_POINTERDOWN, &down(4));
        pointers.point(WM_POINTERDOWN, &down(5));
        pointers.point(WM_POINTERDOWN, &down(6));
        // A point flagged cancelled, as Windows' up of a contact that it aborts.
        let cancelled = point(
            Device::Finger,
            4,
            POINTER_FLAG_CANCELED | POINTER_FLAG_UP,
            [0.0, 0.0],
        );
        assert_eq!(
            pointers.point(WM_POINTERUP, &cancelled),
            received([Input::PointerLeft { pointer: finger(1) }])
        );
        // Its leave after it, cancelled too: nothing more.
        assert_eq!(
            pointers.point(WM_POINTERLEAVE, &cancelled),
            Inputs::default()
        );
        // Another taken by another window.
        assert_eq!(
            pointers.lost(5),
            Some(Input::PointerLeft { pointer: finger(2) })
        );
        assert_eq!(pointers.lost(5), None);
        // The third still moves and lifts.
        assert_eq!(
            pointers
                .point(
                    WM_POINTERUP,
                    &point(Device::Finger, 6, POINTER_FLAG_UP, [0.0, 0.0])
                )
                .timed[0],
            button(finger(3), ButtonState::Released)
        );
    }

    #[test]
    fn a_finger_given_twice_lets_the_first_leave_at_its_reception() {
        let mut pointers = Pointers::default();
        let down = point(Device::Finger, 2, TOUCHING | POINTER_FLAG_DOWN, [0.0, 0.0]);
        pointers.point(WM_POINTERDOWN, &down);
        let again = pointers.point(WM_POINTERDOWN, &down);
        assert_eq!(again.received, [Input::PointerLeft { pointer: finger(1) }]);
        assert_eq!(again.timed[1], button(finger(2), ButtonState::Pressed));
    }

    #[test]
    fn the_pen_hovers_presses_and_lifts_as_the_mouse() {
        let mouse = Pointer::MOUSE;
        let mut pointers = Pointers::default();
        let pen = |flags, at| point(Device::Pen, 3, flags, at);
        assert!(!pointers.pen_near());
        assert_eq!(
            pointers.point(WM_POINTERENTER, &pen(POINTER_FLAG_INRANGE, [5.0, 6.0])),
            timed([moved(mouse, 5.0, 6.0)])
        );
        assert!(pointers.pen_near());
        assert_eq!(
            pointers.point(
                WM_POINTERUPDATE,
                &pen(POINTER_FLAG_INRANGE | POINTER_FLAG_UPDATE, [7.0, 8.0])
            ),
            timed([moved(mouse, 7.0, 8.0)])
        );
        assert_eq!(
            pointers.point(
                WM_POINTERDOWN,
                &pen(TOUCHING | POINTER_FLAG_DOWN, [7.0, 9.0])
            ),
            timed([moved(mouse, 7.0, 9.0), button(mouse, ButtonState::Pressed)])
        );
        // A down told twice presses once.
        assert_eq!(
            pointers.point(
                WM_POINTERDOWN,
                &pen(TOUCHING | POINTER_FLAG_DOWN, [7.0, 9.0])
            ),
            timed([moved(mouse, 7.0, 9.0)])
        );
        // Dragged past the window's left, under its capture.
        assert_eq!(
            pointers.point(
                WM_POINTERUPDATE,
                &pen(TOUCHING | POINTER_FLAG_UPDATE, [-4.0, 9.0])
            ),
            timed([moved(mouse, -4.0, 9.0)])
        );
        assert_eq!(
            pointers.point(
                WM_POINTERUP,
                &pen(POINTER_FLAG_INRANGE | POINTER_FLAG_UP, [-4.0, 9.0])
            ),
            timed([
                moved(mouse, -4.0, 9.0),
                button(mouse, ButtonState::Released)
            ])
        );
        // Lifted, it hovers still; then it leaves.
        assert!(pointers.pen_near());
        assert_eq!(
            pointers.point(WM_POINTERLEAVE, &pen(0, [-4.0, 9.0])),
            timed([Input::PointerLeft { pointer: mouse }])
        );
        assert!(!pointers.pen_near());
        // An up whose down was not seen releases nothing.
        assert_eq!(
            pointers.point(WM_POINTERUP, &pen(POINTER_FLAG_UP, [1.0, 1.0])),
            timed([moved(mouse, 1.0, 1.0)])
        );
    }

    #[test]
    fn the_pen_cancelled_or_taken_lets_the_mouse_leave_without_a_release() {
        let mouse = Pointer::MOUSE;
        let mut pointers = Pointers::default();
        let down = |id| point(Device::Pen, id, TOUCHING | POINTER_FLAG_DOWN, [1.0, 2.0]);
        pointers.point(WM_POINTERDOWN, &down(3));
        assert_eq!(
            pointers.point(
                WM_POINTERUPDATE,
                &point(
                    Device::Pen,
                    3,
                    TOUCHING | POINTER_FLAG_CANCELED | POINTER_FLAG_UPDATE,
                    [1.0, 2.0]
                )
            ),
            received([Input::PointerLeft { pointer: mouse }])
        );
        assert!(!pointers.pen_near());
        // Touching again, then taken by another window.
        pointers.point(WM_POINTERDOWN, &down(3));
        assert_eq!(
            pointers.lost(3),
            Some(Input::PointerLeft { pointer: mouse })
        );
        assert_eq!(pointers.lost(3), None);
        // Its up after, as Windows may still send: no release of a press already let go.
        assert_eq!(
            pointers
                .point(
                    WM_POINTERUP,
                    &point(Device::Pen, 3, POINTER_FLAG_UP, [1.0, 2.0])
                )
                .timed,
            [moved(mouse, 1.0, 2.0)]
        );
    }

    #[test]
    fn a_pen_numbered_anew_lets_the_one_before_leave_and_a_stale_leave_tells_nothing() {
        let mouse = Pointer::MOUSE;
        let mut pointers = Pointers::default();
        pointers.point(
            WM_POINTERENTER,
            &point(Device::Pen, 3, POINTER_FLAG_INRANGE, [0.0, 0.0]),
        );
        // Its leave never came: the pen comes near again under another number.
        assert_eq!(
            pointers.point(
                WM_POINTERENTER,
                &point(Device::Pen, 8, POINTER_FLAG_INRANGE, [2.0, 3.0])
            ),
            Inputs {
                received: vec![Input::PointerLeft { pointer: mouse }],
                timed: vec![moved(mouse, 2.0, 3.0)],
            }
        );
        // A leave or a loss of the number before, late: the pen followed stays.
        assert_eq!(
            pointers.point(WM_POINTERLEAVE, &point(Device::Pen, 3, 0, [0.0, 0.0])),
            Inputs::default()
        );
        assert_eq!(pointers.lost(3), None);
        assert!(pointers.pen_near());
    }

    #[test]
    fn a_finger_and_the_pen_at_once_are_each_their_own() {
        let mouse = Pointer::MOUSE;
        let mut pointers = Pointers::default();
        pointers.point(
            WM_POINTERDOWN,
            &point(Device::Finger, 1, TOUCHING | POINTER_FLAG_DOWN, [0.0, 0.0]),
        );
        pointers.point(
            WM_POINTERDOWN,
            &point(Device::Pen, 2, TOUCHING | POINTER_FLAG_DOWN, [0.0, 0.0]),
        );
        // The pen's loss leaves the finger down; the finger's leaves the pen near.
        assert_eq!(
            pointers.lost(2),
            Some(Input::PointerLeft { pointer: mouse })
        );
        pointers.point(
            WM_POINTERENTER,
            &point(Device::Pen, 2, POINTER_FLAG_INRANGE, [0.0, 0.0]),
        );
        assert_eq!(
            pointers.lost(1),
            Some(Input::PointerLeft { pointer: finger(1) })
        );
        assert!(pointers.pen_near());
    }
}
