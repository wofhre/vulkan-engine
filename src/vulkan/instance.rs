use std::ffi;

use ash::{vk, Entry, Instance};

pub struct VkInstance {
    instance: Instance,
    entry: Entry,
}

impl VkInstance {
    pub fn new(entry: Entry, application_name: &str, enabled_extensions: Vec<String>) -> Self {
        let application_name = ffi::CString::new(application_name).expect("Application name NulError.");

        let app_info = vk::ApplicationInfo {
            p_application_name: application_name.as_ptr(),
            api_version: vk::make_api_version(0, 1, 3, 0),
            ..Default::default()
        };

        let enabled_extensions: Vec<ffi::CString> = enabled_extensions.into_iter()
            .map(|str| ffi::CString::new(str).unwrap())
            .collect();

        let enabled_extensions_ptrs: Vec<*const ffi::c_char> = enabled_extensions.iter()
            .map(|c_str| c_str.as_ptr())
            .collect();

        let enabled_layers: Vec<*const ffi::c_char> = if super::ENABLE_VALIDATION_LAYERS {
            super::VALIDATION_LAYERS.into_iter()
            .map(|s| s.as_ptr())
            .collect()
        } else {
            Vec::new()
        };

        let create_info = vk::InstanceCreateInfo {
            p_application_info: &app_info,
            enabled_extension_count: enabled_extensions_ptrs.len() as _,
            pp_enabled_extension_names: enabled_extensions_ptrs.as_ptr(),
            enabled_layer_count: enabled_layers.len() as _,
            pp_enabled_layer_names: enabled_layers.as_ptr(),
            ..Default::default()
        };

        let instance = unsafe { entry.create_instance(&create_info, super::ALLOCATION_CALLBACKS) }.expect("Failed to create vulkan instance.");

        Self {
            entry,
            instance,
        }
    }
    pub fn entry(&self) -> &Entry {
        &self.entry
    }
    pub fn instance(&self) -> &Instance {
        &self.instance
    }
    pub fn instace_handle(&self) -> vk::Instance {
        self.instance.handle()
    }
}

impl Drop for VkInstance {
    fn drop(&mut self) {
        unsafe { self.instance.destroy_instance(super::ALLOCATION_CALLBACKS); }
    }
}
