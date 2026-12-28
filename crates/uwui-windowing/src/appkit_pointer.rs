//! AppKit's mouse, turned into the host's input: what of its events is told, and in which order,
//! knowing AppKit by its numbers alone, so that every platform tests it; macOS' layer (`macos`)
//! alone gives its events
//! (`docs/adr/0342-m6d7d2-cut-in-two-uwuis-layer-on-appkit-a-size-drawn-within-its-change-macos-15-at-least.md`).
//!
//! While a button is held, AppKit gives the drag to the view where it was pressed, past the
//! window's edge too: a pointer that leaves then is told gone once the last button is let go of
//! outside, as Wayland's and X11's implicit grabs tell it. The primary button with Control is the
//! secondary one, macOS' custom, until it is let go of, whatever Control became meanwhile.
//!
//! [`Drag`] says when the windows that the host let go of may close, which the person may be dragging.

use std::time::Duration;

use uwui_types::input::{ButtonState, MouseButton, Pointer, ScrollDelta};
use uwui_types::time::Instant;

use crate::Input;

/// The mouse over a window.
#[derive(Debug, Default)]
pub(crate) struct Mouse {
    /// Whether the host was told that the pointer lies in the window, and not that it left.
    told_inside: bool,
    /// Whether the pointer lies outside, as AppKit last told.
    outside: bool,
    /// The buttons held, each by AppKit's number, with the one that the host was told.
    held: Vec<(isize, MouseButton)>,
}

impl Mouse {
    /// The pointer lies at `at`, in the window's physical pixels, by a move or its entry; `free`
    /// where AppKit's event says that no button is held, whatever this window believed: a move
    /// alone says it.
    pub(crate) fn moved(&mut self, at: [f32; 2], free: bool) -> Vec<Input> {
        // A release that AppKit never gave, as where the system took the drag for itself: nothing
        // is clicked by it, the pointer leaving first.
        let mut told = if free && !self.held.is_empty() {
            self.lost()
        } else {
            Vec::new()
        };
        self.told_inside = true;
        told.push(Input::PointerMoved {
            pointer: Pointer::MOUSE,
            x: at[0],
            y: at[1],
        });
        told
    }

    /// The pointer came in.
    pub(crate) fn entered(&mut self) {
        self.outside = false;
    }

    /// The pointer went out: told at once, or once the last button held is let go of.
    pub(crate) fn exited(&mut self) -> Option<Input> {
        self.outside = true;
        self.leave()
    }

    /// The button of AppKit's `number` went down, with Control or without.
    pub(crate) fn pressed(&mut self, number: isize, control: bool) -> Option<Input> {
        if self.held.iter().any(|&(held, _)| held == number) {
            return None;
        }
        let button = match number {
            0 if control => MouseButton::Right,
            0 => MouseButton::Left,
            1 => MouseButton::Right,
            2 => MouseButton::Middle,
            3 => MouseButton::Back,
            4 => MouseButton::Forward,
            _ => MouseButton::Other(u16::try_from(number).ok()?),
        };
        // One button of the host's is held once, by whichever of the mouse's came first.
        let twice = self.held.iter().any(|&(_, held)| held == button);
        self.held.push((number, button));
        (!twice).then(|| told(button, ButtonState::Pressed))
    }

    /// The button of AppKit's `number` went up: its release, and the pointer's leaving where it
    /// was the last held, outside. Nothing for a button whose press the window never had.
    pub(crate) fn released(&mut self, number: isize) -> Vec<Input> {
        let Some(at) = self.held.iter().position(|&(held, _)| held == number) else {
            return Vec::new();
        };
        let (_, button) = self.held.remove(at);
        let still = self.held.iter().any(|&(_, held)| held == button);
        (!still)
            .then(|| told(button, ButtonState::Released))
            .into_iter()
            .chain(self.leave())
            .collect()
    }

    /// Tells the pointer gone, if it was told inside, lies outside, and holds no button.
    fn leave(&mut self) -> Option<Input> {
        let leaves = self.outside && self.held.is_empty() && self.told_inside;
        leaves.then(|| {
            self.told_inside = false;
            Input::PointerLeft {
                pointer: Pointer::MOUSE,
            }
        })
    }

    /// The buttons held are let go of without a click: the pointer leaves, then releases them.
    fn lost(&mut self) -> Vec<Input> {
        let mut buttons: Vec<MouseButton> = Vec::new();
        for (_, button) in self.held.drain(..) {
            if !buttons.contains(&button) {
                buttons.push(button);
            }
        }
        std::iter::once(Input::PointerLeft {
            pointer: Pointer::MOUSE,
        })
        .chain(
            buttons
                .into_iter()
                .map(|button| told(button, ButtonState::Released)),
        )
        .collect()
    }
}

fn told(button: MouseButton, state: ButtonState) -> Input {
    Input::PointerButton {
        pointer: Pointer::MOUSE,
        button,
        state,
    }
}

/// How long the windows that the host let go of wait before the next look at what holds them back: the
/// primary button, whose release macOS may not tell, or their way to full screen.
pub(crate) const LOOK_AGAIN: Duration = Duration::from_millis(50);

/// How long macOS is given to end its drag of a window, once a look finds the button let go of. It tells
/// no end of it, and the look may come first: it asks the mouse itself, ahead of the events.
const DRAG_ENDS: Duration = Duration::from_millis(200);

/// The drag of a window by its title, as looks at the primary button tell it. macOS moves the window by
/// itself, and one closed meanwhile leaves the application without any event of the mouse. Nothing tells
/// which window is dragged, nor whether one is: any press counts, but for one that ends before the first
/// look.
#[derive(Debug, Default)]
pub(crate) enum Drag {
    /// No look found the button held.
    #[default]
    None,
    Held,
    /// The first look that found the button let go of, after those that found it held.
    LetGo(Instant),
}

impl Drag {
    /// A look at `now` that finds the button `held`: how long to wait for the next, or none where the
    /// windows may close.
    pub(crate) fn look(&mut self, held: bool, now: Instant) -> Option<Duration> {
        if held {
            *self = Self::Held;
            return Some(LOOK_AGAIN);
        }
        let since = match *self {
            Self::None => return None,
            Self::Held => now,
            Self::LetGo(since) => since,
        };
        let left = DRAG_ENDS.saturating_sub(now.saturating_duration_since(since));
        *self = if left.is_zero() {
            Self::None
        } else {
            Self::LetGo(since)
        };
        (!left.is_zero()).then_some(left)
    }
}

/// A scroll by `x` and `y`, AppKit's scrolling deltas, above zero to the left and up as the host
/// counts: in logical pixels where the device is `precise`, a trackpad or a smooth wheel, at
/// `scale` physical pixels each, else in lines. None for a scroll of nothing, which AppKit gives as
/// a gesture begins or ends.
pub(crate) fn scrolled(x: f64, y: f64, precise: bool, scale: f64) -> Option<Input> {
    if x == 0.0 && y == 0.0 {
        return None;
    }
    Some(Input::Wheel(if precise {
        ScrollDelta::Pixels {
            x: x * scale,
            y: y * scale,
        }
    } else {
        ScrollDelta::Lines {
            x: x as f32,
            y: y as f32,
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Input = Input::PointerLeft {
        pointer: Pointer::MOUSE,
    };

    fn moved(x: f32, y: f32) -> Input {
        Input::PointerMoved {
            pointer: Pointer::MOUSE,
            x,
            y,
        }
    }

    fn pressed(button: MouseButton) -> Option<Input> {
        Some(told(button, ButtonState::Pressed))
    }

    fn released(button: MouseButton) -> Input {
        told(button, ButtonState::Released)
    }

    #[test]
    fn the_buttons_are_named_and_control_makes_the_primary_the_secondary() {
        for (number, control, button) in [
            (0, false, MouseButton::Left),
            (0, true, MouseButton::Right),
            (1, false, MouseButton::Right),
            (1, true, MouseButton::Right),
            (2, false, MouseButton::Middle),
            (3, false, MouseButton::Back),
            (4, false, MouseButton::Forward),
            (7, false, MouseButton::Other(7)),
        ] {
            let mut mouse = Mouse::default();
            assert_eq!(mouse.pressed(number, control), pressed(button));
            // Let go of as it was pressed, Control up or down.
            assert_eq!(mouse.released(number), [released(button)]);
        }
        assert_eq!(Mouse::default().pressed(-1, false), None);
    }

    #[test]
    fn a_drag_past_the_edge_leaves_once_its_button_is_let_go_of() {
        let mut mouse = Mouse::default();
        mouse.entered();
        assert_eq!(mouse.moved([5.0, 6.0], true), [moved(5.0, 6.0)]);
        assert_eq!(mouse.pressed(0, false), pressed(MouseButton::Left));
        assert_eq!(mouse.exited(), None);
        assert_eq!(mouse.moved([-9.0, 6.0], false), [moved(-9.0, 6.0)]);
        assert_eq!(mouse.released(0), [released(MouseButton::Left), LEFT]);
        // Come back in before the release: it stays.
        mouse.entered();
        mouse.moved([1.0, 1.0], true);
        mouse.pressed(0, false);
        assert_eq!(mouse.exited(), None);
        mouse.entered();
        assert_eq!(mouse.released(0), [released(MouseButton::Left)]);
        assert_eq!(mouse.exited(), Some(LEFT));
        // Once.
        assert_eq!(mouse.exited(), None);
    }

    #[test]
    fn a_release_that_never_came_clicks_nothing() {
        let mut mouse = Mouse::default();
        mouse.moved([1.0, 1.0], true);
        mouse.pressed(0, false);
        mouse.pressed(2, false);
        assert_eq!(
            mouse.moved([2.0, 2.0], true),
            [
                LEFT,
                released(MouseButton::Left),
                released(MouseButton::Middle),
                moved(2.0, 2.0)
            ]
        );
        // Come at last, it tells nothing.
        assert_eq!(mouse.released(0), []);
    }

    #[test]
    fn two_buttons_that_the_host_takes_for_one_are_held_once() {
        let mut mouse = Mouse::default();
        assert_eq!(mouse.pressed(0, true), pressed(MouseButton::Right));
        assert_eq!(mouse.pressed(1, false), None);
        assert_eq!(mouse.released(0), []);
        assert_eq!(mouse.released(1), [released(MouseButton::Right)]);
        // A press told twice.
        mouse.pressed(0, false);
        assert_eq!(mouse.pressed(0, false), None);
    }

    #[test]
    fn a_window_closes_once_macos_has_ended_its_drag_not_as_the_button_goes_up() {
        let at = |millis: u64| Instant::from_nanos(millis * 1_000_000);
        let mut drag = Drag::default();
        assert_eq!(drag.look(false, at(0)), None, "no drag");
        for millis in [0, 50, 1_000] {
            assert_eq!(drag.look(true, at(millis)), Some(LOOK_AGAIN));
        }
        // Counted from the first look that finds the button up, however many a turn of the host adds.
        assert_eq!(drag.look(false, at(1_050)), Some(DRAG_ENDS));
        let left = DRAG_ENDS - Duration::from_millis(30);
        assert_eq!(drag.look(false, at(1_080)), Some(left));
        // Pressed again: all over.
        assert_eq!(drag.look(true, at(1_100)), Some(LOOK_AGAIN));
        assert_eq!(drag.look(false, at(1_150)), Some(DRAG_ENDS));
        assert_eq!(drag.look(false, at(1_150) + DRAG_ENDS), None);
        assert_eq!(drag.look(false, at(1_400)), None, "another window, later");
    }

    #[test]
    fn a_wheel_scrolls_lines_and_a_trackpad_pixels_at_the_scale() {
        assert_eq!(
            scrolled(0.0, 3.0, false, 2.0),
            Some(Input::Wheel(ScrollDelta::Lines { x: 0.0, y: 3.0 }))
        );
        assert_eq!(
            scrolled(-1.5, 4.0, true, 2.0),
            Some(Input::Wheel(ScrollDelta::Pixels { x: -3.0, y: 8.0 }))
        );
        assert_eq!(scrolled(0.0, 0.0, true, 2.0), None);
    }
}
