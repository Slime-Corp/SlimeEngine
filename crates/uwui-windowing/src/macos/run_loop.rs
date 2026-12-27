//! What the layer adds to the main thread's run loop, which AppKit runs: a source that a wake from
//! any thread signals, a source that performs what a turn of the host asked of AppKit, once that
//! turn is off the stack, a timer that closes the windows that it let go of, an observer that turns
//! the host as the loop is about to wait, and the deadline's timer.
//!
//! The closing's timer serves the default mode alone. The others serve the loop's common modes,
//! which AppKit's own loops within an event run in, a live resize and a menu, and the private one
//! in which it animates a window's zoom, which is not among them: every window would stop drawing
//! for a third of a second otherwise.

use std::ffi::c_void;
use std::rc::Rc;
use std::time::Duration;

use objc2::MainThreadMarker;
use objc2_core_foundation::{
    CFAbsoluteTimeGetCurrent, CFRetained, CFRunLoop, CFRunLoopActivity, CFRunLoopMode,
    CFRunLoopObserver, CFRunLoopObserverContext, CFRunLoopSource, CFRunLoopSourceContext,
    CFRunLoopTimer, CFRunLoopTimerContext, CFString, CFTimeInterval, kCFRunLoopCommonModes,
    kCFRunLoopDefaultMode,
};

use super::Run;
use crate::Error;

/// AppKit's private mode, in which it animates a window's zoom.
pub(super) const ZOOM_MODE: &str = "_NSMoveTimerRunLoopMode";

/// The timer's date and its interval while no deadline is armed, thirty years: a timer that fires
/// once would be useless after, and one that repeats keeps its date to be moved.
const NEVER: CFTimeInterval = 1e9;

/// The layer's own part of the main run loop.
pub(super) struct RunLoop {
    main: CFRetained<CFRunLoop>,
    /// Signalled by a wake or a termination.
    woken: CFRetained<CFRunLoopSource>,
    /// Signalled once a turn asked something of AppKit.
    asked: CFRetained<CFRunLoopSource>,
    /// Comes once a turn let go of a window, and again while something holds its close back: in the
    /// default mode alone, for AppKit's own loops on a window, in the others, still use it.
    closing: CFRetained<CFRunLoopTimer>,
    observer: CFRetained<CFRunLoopObserver>,
    timer: CFRetained<CFRunLoopTimer>,
}

/// What wakes the loop, from any thread.
pub(super) struct Wakes {
    main: CFRetained<CFRunLoop>,
    woken: CFRetained<CFRunLoopSource>,
}

// SAFETY: Core Foundation counts its objects' references from any thread, and lets any thread call
// the two functions that `wake` calls.
unsafe impl Send for Wakes {}
// SAFETY: as above.
unsafe impl Sync for Wakes {}

impl Wakes {
    /// Wakes the loop; nothing once the layer took its source out of it.
    pub(super) fn wake(&self) {
        self.woken.signal();
        self.main.wake_up();
    }
}

impl RunLoop {
    /// Adds the layer's part to the main run loop, which then calls `run`.
    ///
    /// # Safety
    ///
    /// `run` lives until [`Self::invalidate`] is called, on the value returned.
    pub(super) unsafe fn new(run: &Rc<Run>, _: MainThreadMarker) -> Result<Self, Error> {
        let refused = |what: &str| Error::new(what, "macOS refused it");
        let main = CFRunLoop::main().ok_or_else(|| refused("the main run loop"))?;
        let info = Rc::as_ptr(run).cast_mut().cast::<c_void>();
        let source = |perform| {
            let mut context = CFRunLoopSourceContext {
                version: 0,
                info,
                retain: None,
                release: None,
                copyDescription: None,
                equal: None,
                hash: None,
                schedule: None,
                cancel: None,
                perform: Some(perform),
            };
            // SAFETY: a live context, which the call copies; its pointer is the run, which lives
            // until the source is taken out of the loop, as the caller says.
            unsafe { CFRunLoopSource::new(None, 0, &raw mut context) }
                .ok_or_else(|| refused("a source of the run loop"))
        };
        let woken = source(on_woken)?;
        let asked = source(on_asked)?;
        let mut context = CFRunLoopObserverContext {
            version: 0,
            info,
            retain: None,
            release: None,
            copyDescription: None,
        };
        // Before Core Animation's own observer, at 2,000,000: what a turn draws in a transaction
        // is committed in the same pass.
        // SAFETY: as the sources'.
        let observer = unsafe {
            CFRunLoopObserver::new(
                None,
                CFRunLoopActivity::BeforeWaiting.0,
                true,
                0,
                Some(on_before_waiting),
                &raw mut context,
            )
        }
        .ok_or_else(|| refused("the run loop's observer"))?;
        let timer = |fired| {
            let mut context = CFRunLoopTimerContext {
                version: 0,
                info,
                retain: None,
                release: None,
                copyDescription: None,
            };
            let never = CFAbsoluteTimeGetCurrent() + NEVER;
            // SAFETY: as the sources'.
            unsafe { CFRunLoopTimer::new(None, never, NEVER, 0, 0, Some(fired), &raw mut context) }
                .ok_or_else(|| refused("a timer of the run loop"))
        };
        let closing = timer(on_closing)?;
        let timer = timer(on_deadline)?;
        let added = Self {
            main,
            woken,
            asked,
            closing,
            observer,
            timer,
        };
        let zoom = CFString::from_static_str(ZOOM_MODE);
        // SAFETY: a constant that Core Foundation defines.
        let common: Option<&CFRunLoopMode> = unsafe { kCFRunLoopCommonModes };
        for mode in [common, Some(&*zoom)] {
            added.main.add_source(Some(&added.woken), mode);
            added.main.add_source(Some(&added.asked), mode);
            added.main.add_observer(Some(&added.observer), mode);
            added.main.add_timer(Some(&added.timer), mode);
        }
        // SAFETY: as above.
        let default: Option<&CFRunLoopMode> = unsafe { kCFRunLoopDefaultMode };
        added.main.add_timer(Some(&added.closing), default);
        Ok(added)
    }

    /// What wakes the loop from any thread, which may outlive the layer.
    pub(super) fn wakes(&self) -> Wakes {
        Wakes {
            main: self.main.clone(),
            woken: self.woken.clone(),
        }
    }

    /// Has the loop go round once more before it waits.
    pub(super) fn again(&self) {
        self.main.wake_up();
    }

    /// Has the loop perform what a turn asked of AppKit.
    pub(super) fn perform(&self) {
        self.asked.signal();
        self.main.wake_up();
    }

    /// Has the loop close the windows that a turn let go of after `remains`, once in its default
    /// mode.
    pub(super) fn close(&self, remains: Duration) {
        fire(&self.closing, Some(remains));
    }

    /// Arms the deadline's timer after `remains`, none to disarm it.
    pub(super) fn arm(&self, remains: Option<Duration>) {
        fire(&self.timer, remains);
    }
}

impl RunLoop {
    /// Takes the layer's part out of the loop: nothing calls the run from then on.
    pub(super) fn invalidate(&self) {
        self.woken.invalidate();
        self.asked.invalidate();
        self.closing.invalidate();
        self.observer.invalidate();
        self.timer.invalidate();
    }
}

/// Has `timer` fire after `remains`, none for never.
fn fire(timer: &CFRunLoopTimer, remains: Option<Duration>) {
    let after = remains.map_or(NEVER, |remains| remains.as_secs_f64().min(NEVER));
    timer.set_next_fire_date(CFAbsoluteTimeGetCurrent() + after);
}

/// `act` on the run that `info` points to, held for the call, its panic held by the run.
///
/// # Safety
///
/// `info` is the pointer that [`RunLoop::new`] gave, on the main thread, before
/// [`RunLoop::invalidate`].
unsafe fn on_run(info: *mut c_void, act: impl FnOnce(&Rc<Run>)) {
    let run = info.cast::<Run>().cast_const();
    // SAFETY: as the caller says, `Rc::as_ptr`'s pointer of a run that lives; the count taken is
    // this call's own.
    let run = unsafe {
        Rc::increment_strong_count(run);
        Rc::from_raw(run)
    };
    run.guarded(|| act(&run));
}

unsafe extern "C-unwind" fn on_woken(info: *mut c_void) {
    // SAFETY: the pointer given to the source, which calls nothing once invalidated.
    unsafe { on_run(info, |run| run.tell()) };
}

unsafe extern "C-unwind" fn on_asked(info: *mut c_void) {
    // SAFETY: as above.
    unsafe { on_run(info, Run::perform) };
}

unsafe extern "C-unwind" fn on_closing(_: *mut CFRunLoopTimer, info: *mut c_void) {
    // SAFETY: as above.
    unsafe { on_run(info, |run| run.close_windows()) };
}

unsafe extern "C-unwind" fn on_before_waiting(
    _: *mut CFRunLoopObserver,
    _: CFRunLoopActivity,
    info: *mut c_void,
) {
    // SAFETY: as above.
    unsafe { on_run(info, Run::before_waiting) };
}

unsafe extern "C-unwind" fn on_deadline(_: *mut CFRunLoopTimer, info: *mut c_void) {
    // SAFETY: as above.
    unsafe { on_run(info, |run| run.deadline_came()) };
}
