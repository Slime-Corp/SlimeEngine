//! Vulkan's instance: the loader, the layers that check the calls, and what they say.

use std::ffi::{CStr, c_void};
use std::sync::{Mutex, PoisonError};

use ash::{ext, vk};

use crate::error::GfxError;

/// The environment variable that turns on the layers which check each call of the graphics API, at `1`:
/// Khronos's for Vulkan, with their checks of synchronization. They are slow and not always installed.
pub(crate) const VALIDATION_ENV_VAR: &str = "SLIME_GPU_VALIDATION";

const LAYER: &CStr = c"VK_LAYER_KHRONOS_validation";

/// The checks of synchronization, off by default. The last one, without which some missing barriers go
/// unseen, takes each resource that a shader names as read by it.
const LAYER_SETTINGS: [&CStr; 2] = [c"validate_sync", c"syncval_shader_accesses_heuristic"];

/// What the layers found wrong: the call that is wrong returns as usual, and nothing may unwind through the
/// driver.
#[derive(Debug, Default)]
pub(super) struct Faults(Mutex<Vec<String>>);

impl Faults {
    fn add(&self, message: String) {
        let mut faults = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        faults.push(message);
    }

    /// All that was found.
    fn all(&self) -> Vec<String> {
        let faults = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        faults.clone()
    }
}

/// Vulkan's instance, with the functions that name things in captures.
pub(super) struct Instance {
    /// Holds the loader's library: dropped last.
    _entry: ash::Entry,
    pub(super) raw: ash::Instance,
    /// Whether names and groups of commands reach the driver and the tools that capture frames.
    pub(super) names: bool,
    checked: Option<Checked>,
}

/// The layers turned on, and where they write.
struct Checked {
    functions: ext::debug_utils::Instance,
    messenger: vk::DebugUtilsMessengerEXT,
    /// Where the driver keeps the address of: neither moved nor dropped before the instance.
    faults: Box<Faults>,
}

impl Instance {
    /// Opens the loader and an instance of Vulkan 1.3, with the layers that check the calls if
    /// `validation` asks for them.
    ///
    /// # Errors
    ///
    /// [`GfxError::NoAdapter`] without a loader of Vulkan 1.3, or without the layers asked for.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn open(validation: bool) -> Result<Self, GfxError> {
        let failed = |error: vk::Result| GfxError::NoAdapter(Box::new(error));
        // SAFETY: the system's Vulkan loader, whose start has no condition of its own.
        let entry =
            unsafe { ash::Entry::load() }.map_err(|error| GfxError::NoAdapter(Box::new(error)))?;
        // SAFETY: the loader is there; nothing else is asked.
        let version = unsafe { entry.try_enumerate_instance_version() }.map_err(failed)?;
        if version.unwrap_or(vk::API_VERSION_1_0) < vk::API_VERSION_1_3 {
            return Err(GfxError::NoAdapter(
                "the system's Vulkan loader is older than Vulkan 1.3".into(),
            ));
        }
        // SAFETY: as above; a null layer asks for the loader's own.
        let offered = unsafe { entry.enumerate_instance_extension_properties(None) };
        let names = offered
            .map_err(failed)?
            .iter()
            .any(|extension| extension.extension_name_as_c_str() == Ok(ext::debug_utils::NAME));
        if validation {
            // SAFETY: as above.
            let layers = unsafe { entry.enumerate_instance_layer_properties() }.map_err(failed)?;
            let installed = layers
                .iter()
                .any(|layer| layer.layer_name_as_c_str() == Ok(LAYER));
            if !(installed && names) {
                return Err(GfxError::NoAdapter(
                    format!(
                        "{VALIDATION_ENV_VAR}=1 asks for Vulkan's validation layers, which the loader \
                         does not find"
                    )
                    .into(),
                ));
            }
        }

        let application = vk::ApplicationInfo::default()
            .engine_name(c"SlimeEngine")
            .api_version(vk::API_VERSION_1_3);
        let mut extensions = Vec::new();
        if names {
            extensions.push(ext::debug_utils::NAME.as_ptr());
        }
        let mut layers = Vec::new();
        let on: vk::Bool32 = vk::TRUE;
        let settings = LAYER_SETTINGS.map(|name| {
            let mut setting = vk::LayerSettingEXT::default()
                .layer_name(LAYER)
                .setting_name(name)
                .ty(vk::LayerSettingTypeEXT::BOOL32);
            // ash's own setter counts the bytes, where Vulkan counts the values.
            setting.value_count = 1;
            setting.p_values = (&raw const on).cast();
            setting
        });
        let mut settings = vk::LayerSettingsCreateInfoEXT::default().settings(&settings);
        let faults = Box::<Faults>::default();
        // On from the instance's creation to its destruction, which the messenger does not see.
        let mut from_the_start = messenger(&faults);
        if validation {
            extensions.push(ext::layer_settings::NAME.as_ptr());
            layers.push(LAYER.as_ptr());
        }
        let mut info = vk::InstanceCreateInfo::default()
            .application_info(&application)
            .enabled_extension_names(&extensions)
            .enabled_layer_names(&layers);
        if validation {
            info = info.push_next(&mut settings).push_next(&mut from_the_start);
        }
        // SAFETY: the loader offers the extensions and the layer named; all that `info` points to lives
        // until the call returns, and the faults as long as the instance.
        let raw = unsafe { entry.create_instance(&info, None) }.map_err(failed)?;
        let mut instance = Self {
            names,
            checked: None,
            raw,
            _entry: entry,
        };
        if validation {
            let functions = ext::debug_utils::Instance::new(&instance._entry, &instance.raw);
            // SAFETY: the extension is on, and the faults live as long as the messenger.
            let messenger =
                unsafe { functions.create_debug_utils_messenger(&messenger(&faults), None) }
                    .map_err(failed)?;
            instance.checked = Some(Checked {
                functions,
                messenger,
                faults,
            });
        }
        Ok(instance)
    }

    /// Checks that the layers found nothing wrong: with them, a program stops at its first wrong call, as a
    /// test does. What they found stays, for each thread that asks: one that goes on after a panic, as the
    /// uploader's, does not keep it from the others.
    ///
    /// # Panics
    ///
    /// If they did: a fault of the engine's.
    #[track_caller]
    pub(super) fn expect_no_fault(&self) {
        // One panic is enough: a second, as a panic drops what it holds, would end the process.
        if let Some(checked) = &self.checked
            && !std::thread::panicking()
        {
            let faults = checked.faults.all();
            assert!(
                faults.is_empty(),
                "Vulkan's validation layers found {} faults:\n{}",
                faults.len(),
                faults.join("\n")
            );
        }
    }
}

#[cfg(all(test, not(windows)))]
impl Instance {
    /// Forgets the faults that a test made on purpose.
    pub(super) fn forget_faults(&self) {
        if let Some(Checked { faults, .. }) = &self.checked {
            let mut faults = faults.0.lock().unwrap_or_else(PoisonError::into_inner);
            faults.clear();
        }
    }
}

impl Drop for Instance {
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn drop(&mut self) {
        if let Some(Checked {
            functions,
            messenger,
            ..
        }) = &self.checked
        {
            // SAFETY: made by this instance, which still lives, and destroyed once, here.
            unsafe { functions.destroy_debug_utils_messenger(*messenger, None) };
        }
        // SAFETY: its device, which holds it, is destroyed, and so is all that it made.
        unsafe { self.raw.destroy_instance(None) };
        self.expect_no_fault();
    }
}

/// What to hear from the layers, told to `faults`, which must live as long as what is made of it.
fn messenger(faults: &Faults) -> vk::DebugUtilsMessengerCreateInfoEXT<'static> {
    vk::DebugUtilsMessengerCreateInfoEXT::default()
        .message_severity(
            vk::DebugUtilsMessageSeverityFlagsEXT::WARNING
                | vk::DebugUtilsMessageSeverityFlagsEXT::ERROR,
        )
        // Neither advice on speed nor what the loader says of the system's drivers.
        .message_type(vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION)
        .pfn_user_callback(Some(told))
        .user_data((&raw const *faults).cast_mut().cast())
}

/// Called by the layers for each fault, on the thread whose call is wrong.
///
/// # Safety
///
/// `user` points to living [`Faults`], and `data` to a message, as Vulkan promises.
#[expect(unsafe_code, reason = "called by Vulkan")]
unsafe extern "system" fn told(
    _severity: vk::DebugUtilsMessageSeverityFlagsEXT,
    _types: vk::DebugUtilsMessageTypeFlagsEXT,
    data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    user: *mut c_void,
) -> vk::Bool32 {
    // SAFETY: the layers give a message that lives until this returns, whose name and text end with a zero
    // or are null.
    let (name, text) = unsafe {
        (
            (*data).message_id_name_as_c_str(),
            (*data).message_as_c_str(),
        )
    };
    let [name, text] = [name, text].map(|part| part.unwrap_or_default().to_string_lossy());
    // SAFETY: `messenger` gave the address of faults that outlive the messenger, only ever shared.
    let faults = unsafe { &*user.cast::<Faults>() };
    faults.add(format!("{name}: {text}"));
    // The call goes on, as Vulkan asks.
    vk::FALSE
}
