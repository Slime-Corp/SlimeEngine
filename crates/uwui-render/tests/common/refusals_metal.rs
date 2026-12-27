//! Metal refusing: an object that stands in for a device, a command buffer or a target of Metal's,
//! in front of the real one, for the calls of a renderer that can fail. It writes down their names,
//! counts the objects that they made and that nothing let go, and refuses a call as a test asks,
//! with what Metal answers then: nil, and an error where the call has one. It can also say of a
//! device that its GPU has a memory of its own.
//!
//! What it knows is the thread's: each test has a thread, and its device, of its own.

#![expect(unsafe_code, reason = "it answers in Metal's place")]

use std::cell::{Cell, RefCell};
use std::ptr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use objc2::ffi::{OBJC_ASSOCIATION_RETAIN, objc_setAssociatedObject};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, ProtocolObject};
use objc2::{AnyThread, DefinedClass, Message, define_class, msg_send};
use objc2_foundation::{NSError, ns_string};
use objc2_metal::{
    MTLBuffer, MTLCommandBuffer, MTLDevice, MTLLibrary, MTLPixelFormat, MTLRenderCommandEncoder,
    MTLRenderPassDescriptor, MTLRenderPipelineDescriptor, MTLRenderPipelineState,
    MTLResourceOptions, MTLSamplerDescriptor, MTLSamplerState, MTLTexture, MTLTextureDescriptor,
};

/// The names of the calls that made the objects still there. They may go from a thread of Metal's.
type Living = Arc<Mutex<Vec<&'static str>>>;

thread_local! {
    static STATE: State = State {
        calls: RefCell::default(),
        refusal: Cell::new(None),
        living: Living::default(),
        own_memory: Cell::new(false),
        reached: Cell::new(None),
    };
}

struct State {
    /// The calls that could fail, since they were last [taken](take_calls).
    calls: RefCell<Vec<&'static str>>,
    /// How many calls are still let through, before all are refused.
    refusal: Cell<Option<usize>>,
    living: Living,
    /// Whether the device says that its GPU has a memory of its own.
    own_memory: Cell<bool>,
    /// Where the last buffer asked for lies.
    reached: Cell<Option<MTLResourceOptions>>,
}

/// What stands in for `own`.
pub fn stand_in(own: Retained<AnyObject>) -> Retained<AnyObject> {
    let this = StandIn::alloc().set_ivars(own);
    // SAFETY: the initializer of `NSObject`, which takes nothing.
    let this: Retained<StandIn> = unsafe { msg_send![super(this), init] };
    this.into_super().into_super()
}

/// The calls that could fail since the last time they were taken, in order.
pub fn take_calls() -> Vec<&'static str> {
    STATE.with(|state| state.calls.take())
}

/// Lets the next `through` calls that can fail do so by themselves, then refuses them all.
pub fn refuse_after(through: usize) {
    STATE.with(|state| state.refusal.set(Some(through)));
}

pub fn refuse_none() {
    STATE.with(|state| state.refusal.set(None));
}

/// The names of the calls that made objects not let go, of the calls that `of` picks. It waits for
/// these to go, a second at most: Metal lets go what a frame held from a thread of its own, soon
/// after the frame is finished.
pub fn left(of: impl Fn(&str) -> bool) -> Vec<&'static str> {
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        let mut left = STATE.with(|state| names(&state.living).clone());
        left.retain(|name| of(name));
        if left.is_empty() || Instant::now() > deadline {
            return left;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Whether the devices say, from now on, that their GPU has a memory of its own.
pub fn claim_own_memory(own: bool) {
    STATE.with(|state| state.own_memory.set(own));
}

/// Where the last buffer that a renderer asked for lies.
pub fn reached() -> Option<MTLResourceOptions> {
    STATE.with(|state| state.reached.get())
}

fn names(living: &Living) -> MutexGuard<'_, Vec<&'static str>> {
    living.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Writes down the call `name`; whether it is refused.
fn refused(name: &'static str) -> bool {
    STATE.with(|state| {
        state.calls.borrow_mut().push(name);
        match state.refusal.get() {
            Some(0) => true,
            Some(through) => {
                state.refusal.set(Some(through - 1));
                false
            }
            None => false,
        }
    })
}

/// The object that `make` makes for the call `name`, counted until it goes, or none if it is
/// refused.
fn given<T: Message>(
    name: &'static str,
    make: impl FnOnce() -> Option<Retained<T>>,
) -> Option<Retained<T>> {
    if refused(name) {
        None
    } else {
        make().map(|made| counted(name, made))
    }
}

/// As [`given`], for a call that gives the reason of its refusal in `error`.
///
/// # Safety
///
/// `error` is null, or what a caller gives for an error to be written in.
unsafe fn given_or_error<T: Message>(
    name: &'static str,
    error: *mut *mut NSError,
    make: impl FnOnce() -> Result<Retained<T>, Retained<NSError>>,
) -> Option<Retained<T>> {
    let made = if refused(name) {
        Err(NSError::new(3, ns_string!("refused")))
    } else {
        make()
    };
    match made {
        Ok(made) => Some(counted(name, made)),
        Err(reason) => {
            if !error.is_null() {
                // SAFETY: the caller's word; an error is given autoreleased, as the convention has
                // it.
                unsafe { *error = Retained::autorelease_ptr(reason) };
            }
            None
        }
    }
}

/// `made`, which the call `name` made, counted among the living until its last owner lets it go.
fn counted<T: Message>(name: &'static str, made: Retained<T>) -> Retained<T> {
    /// Its address alone says whose the association is.
    static KEY: u8 = 0;
    let living = STATE.with(|state| Arc::clone(&state.living));
    names(&living).push(name);
    let mark = Mark::alloc().set_ivars(Counted { name, living });
    // SAFETY: the initializer of `NSObject`, which takes nothing.
    let mark: Retained<Mark> = unsafe { msg_send![super(mark), init] };
    let object: *const T = &raw const *made;
    // SAFETY: both objects are live; the runtime retains the mark, and lets it go with `made`.
    unsafe {
        objc_setAssociatedObject(
            object.cast_mut().cast(),
            ptr::from_ref(&KEY).cast(),
            Retained::as_ptr(&mark).cast_mut().cast(),
            OBJC_ASSOCIATION_RETAIN,
        );
    }
    made
}

/// What a [`Mark`] holds.
struct Counted {
    name: &'static str,
    living: Living,
}

impl Drop for Counted {
    fn drop(&mut self) {
        let mut names = names(&self.living);
        let at = names.iter().position(|name| *name == self.name);
        names.swap_remove(at.expect("counted once"));
    }
}

define_class!(
    /// Goes with the object that it is associated with.
    // SAFETY: `NSObject` asks nothing of its subclasses, and this one does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[ivars = Counted]
    struct Mark;
);

define_class!(
    /// Stands in for the object that it holds: a device, a command buffer or a target. It answers
    /// only what a renderer asks of them.
    // SAFETY: `NSObject` asks nothing of its subclasses, and this one does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[ivars = Retained<AnyObject>]
    struct StandIn;

    /// A device's.
    impl StandIn {
        #[unsafe(method(hasUnifiedMemory))]
        fn has_unified_memory(&self) -> bool {
            !STATE.with(|state| state.own_memory.get()) && self.device().hasUnifiedMemory()
        }

        #[unsafe(method_id(newBufferWithLength:options:))]
        fn new_buffer(
            &self,
            length: usize,
            options: MTLResourceOptions,
        ) -> Option<Retained<ProtocolObject<dyn MTLBuffer>>> {
            STATE.with(|state| state.reached.set(Some(options)));
            given("newBufferWithLength:options:", || {
                self.device().newBufferWithLength_options(length, options)
            })
        }

        #[unsafe(method_id(newTextureWithDescriptor:))]
        fn new_texture(
            &self,
            descriptor: &MTLTextureDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>> {
            given("newTextureWithDescriptor:", || {
                self.device().newTextureWithDescriptor(descriptor)
            })
        }

        #[unsafe(method_id(newSamplerStateWithDescriptor:))]
        fn new_sampler(
            &self,
            descriptor: &MTLSamplerDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLSamplerState>>> {
            given("newSamplerStateWithDescriptor:", || {
                self.device().newSamplerStateWithDescriptor(descriptor)
            })
        }

        #[unsafe(method_id(newLibraryWithData:error:))]
        fn new_library(
            &self,
            data: &AnyObject,
            error: *mut *mut NSError,
        ) -> Option<Retained<ProtocolObject<dyn MTLLibrary>>> {
            let make = || {
                // SAFETY: the renderer's own call, with its own data.
                unsafe { msg_send![self.device(), newLibraryWithData: data, error: _] }
            };
            // SAFETY: the renderer gives a place for the error.
            unsafe { given_or_error("newLibraryWithData:error:", error, make) }
        }

        #[unsafe(method_id(newRenderPipelineStateWithDescriptor:error:))]
        fn new_pipeline(
            &self,
            descriptor: &MTLRenderPipelineDescriptor,
            error: *mut *mut NSError,
        ) -> Option<Retained<ProtocolObject<dyn MTLRenderPipelineState>>> {
            let make = || self.device().newRenderPipelineStateWithDescriptor_error(descriptor);
            // SAFETY: the renderer gives a place for the error.
            unsafe { given_or_error("newRenderPipelineStateWithDescriptor:error:", error, make) }
        }
    }

    /// A command buffer's.
    impl StandIn {
        #[unsafe(method_id(renderCommandEncoderWithDescriptor:))]
        fn encoder(
            &self,
            pass: &MTLRenderPassDescriptor,
        ) -> Option<Retained<ProtocolObject<dyn MTLRenderCommandEncoder>>> {
            // SAFETY: only a command buffer's stand-in is asked this.
            let commands = unsafe { self.own::<dyn MTLCommandBuffer>() };
            given("renderCommandEncoderWithDescriptor:", || {
                commands.renderCommandEncoderWithDescriptor(pass)
            })
        }
    }

    /// A target's.
    impl StandIn {
        #[unsafe(method(pixelFormat))]
        fn pixel_format(&self) -> MTLPixelFormat {
            self.target().pixelFormat()
        }

        #[unsafe(method(width))]
        fn width(&self) -> usize {
            self.target().width()
        }

        #[unsafe(method(height))]
        fn height(&self) -> usize {
            self.target().height()
        }

        #[unsafe(method(sampleCount))]
        fn sample_count(&self) -> usize {
            self.target().sampleCount()
        }

        #[unsafe(method_id(newTextureViewWithPixelFormat:))]
        fn new_view(
            &self,
            format: MTLPixelFormat,
        ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>> {
            given("newTextureViewWithPixelFormat:", || {
                self.target().newTextureViewWithPixelFormat(format)
            })
        }
    }
);

impl StandIn {
    /// The object that it holds.
    ///
    /// # Safety
    ///
    /// It answers the protocol `P`.
    unsafe fn own<P: ?Sized>(&self) -> &ProtocolObject<P> {
        // SAFETY: the caller's word; it lives as long as this one.
        unsafe { &*Retained::as_ptr(self.ivars()).cast() }
    }

    fn device(&self) -> &ProtocolObject<dyn MTLDevice> {
        // SAFETY: only a device's stand-in is asked what a device answers.
        unsafe { self.own() }
    }

    fn target(&self) -> &ProtocolObject<dyn MTLTexture> {
        // SAFETY: only a target's stand-in is asked what a target answers.
        unsafe { self.own() }
    }
}
