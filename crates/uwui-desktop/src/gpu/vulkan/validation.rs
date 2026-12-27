//! Vulkan's validation layer, heard in a debug build where it is installed: it checks every call,
//! those that must wait for one another included, and what it says goes to the program's log.

use std::ffi::{CStr, c_void};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use ash::vk;

pub(super) const LAYER: &CStr = c"VK_LAYER_KHRONOS_validation";

/// How many messages the layer said.
pub(super) type Heard = Arc<AtomicU32>;

/// Whether the layer is asked for and installed, and whether it takes settings from the program.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Installed {
    pub(super) layer: bool,
    pub(super) settings: bool,
}

impl Installed {
    /// What `library` finds; nothing is looked for in a release build.
    pub(super) fn found(library: &ash::Entry) -> Self {
        if !cfg!(debug_assertions) {
            return Self::default();
        }
        // SAFETY: the library is loaded, and the call only reads what is installed.
        let layers = unsafe { library.enumerate_instance_layer_properties() }.unwrap_or_default();
        if !layers
            .iter()
            .any(|each| each.layer_name_as_c_str() == Ok(LAYER))
        {
            return Self::default();
        }
        // SAFETY: as above.
        let extensions = unsafe { library.enumerate_instance_extension_properties(Some(LAYER)) }
            .unwrap_or_default();
        Self {
            layer: true,
            settings: extensions
                .iter()
                .any(|each| each.extension_name_as_c_str() == Ok(vk::EXT_LAYER_SETTINGS_NAME)),
        }
    }
}

/// What has the layer say its warnings and its errors to the log, counted in `heard`, which the
/// caller keeps as long as what is made with it.
pub(super) fn listening(heard: &Heard) -> vk::DebugUtilsMessengerCreateInfoEXT<'static> {
    vk::DebugUtilsMessengerCreateInfoEXT::default()
        .message_severity(
            vk::DebugUtilsMessageSeverityFlagsEXT::WARNING
                | vk::DebugUtilsMessageSeverityFlagsEXT::ERROR,
        )
        .message_type(
            vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION
                | vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE,
        )
        .pfn_user_callback(Some(hear))
        .user_data(Arc::as_ptr(heard).cast_mut().cast())
}

/// Tells the log what the layer says, and counts it.
///
/// # Safety
///
/// `said` is live, and `heard` points to a live [`AtomicU32`].
unsafe extern "system" fn hear(
    severity: vk::DebugUtilsMessageSeverityFlagsEXT,
    _: vk::DebugUtilsMessageTypeFlagsEXT,
    said: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    heard: *mut c_void,
) -> vk::Bool32 {
    // SAFETY: the caller's word, which Vulkan keeps: `said` lives for the call, its texts end with a
    // nul, and `heard` is what `listening` was given, which outlives the instance.
    let (name, text, heard) = unsafe {
        (
            (*said).message_id_name_as_c_str(),
            (*said).message_as_c_str(),
            &*heard.cast::<AtomicU32>(),
        )
    };
    let [name, text] = [name, text].map(|text| text.unwrap_or(c"").to_string_lossy());
    heard.fetch_add(1, Ordering::Relaxed);
    if severity.contains(vk::DebugUtilsMessageSeverityFlagsEXT::ERROR) {
        tracing::error!("Vulkan's validation layer says: {name}: {text}");
    } else {
        tracing::warn!("Vulkan's validation layer says: {name}: {text}");
    }
    #[cfg(test)]
    eprintln!("Vulkan's validation layer says: {name}: {text}");
    vk::FALSE
}
