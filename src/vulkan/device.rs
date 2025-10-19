use std::marker;
use std::ffi;

use ash::{vk, khr, Device};

use super::{VkContext, VkKhrSurfaceContext};

pub struct VkDevice<'a> {
    device: Device,
    _marker: marker::PhantomData<&'a ()>,
}

pub struct VkDeviceBuilder<'a> {
    device: vk::PhysicalDevice,
    enabled_extensions: Vec<ffi::CString>,
    p_next: Option<usize>,
    _marker_p_next: marker::PhantomData<&'a ()>,
}

#[derive(Clone)]
pub struct VkQueue<'a> {
    queue: vk::Queue,
    _marker: marker::PhantomData<&'a ()>,
}

impl<'a> VkDevice<'a> {
    pub fn device(&self) -> &Device {
        &self.device
    }
}

impl<'a> VkDeviceBuilder<'a> {
    /// Construct a new empty VkDeviceBuilder.
    pub fn new(device: vk::PhysicalDevice) -> Self {
        Self {
            device,
            enabled_extensions: Vec::new(),
            p_next: None,
            _marker_p_next: marker::PhantomData,
        }
    }
    /// Push the extension names to enable when the device is built.
    pub fn enabled_extensions<T: AsRef<ffi::CStr>>(mut self, extensions: &[T]) -> Self {
        let extensions_c_string: Vec<ffi::CString> = extensions.iter().map(|s| s.as_ref().to_owned()).collect();
        self.enabled_extensions.extend_from_slice(&extensions_c_string);
        self
    }
    /// Push device info to be added to the struct chain.
    pub fn next_info<T: vk::ExtendsDeviceCreateInfo>(mut self, next: &'a T) -> Self {
        self.p_next = Some(next as *const _ as usize);
        self
    }
    /// Build a device, using a physical_device and queue family indicies to generate the [`VkQueue`]s.
    pub fn build<'i>(self, vk_context: &'i VkContext, queue_family_indicies: &[u32]) -> Result<(VkDevice<'i>, Vec<VkQueue<'i>>), vk::Result> {
        let queue_priorities = 0.0;
        let queue_create_info: Vec<vk::DeviceQueueCreateInfo> = queue_family_indicies.iter().map(|&i| {
            vk::DeviceQueueCreateInfo {
                queue_family_index: i,
                queue_count: 1,
                p_queue_priorities: &queue_priorities,
                ..Default::default()
            }
        }).collect();

        let enabled_extensions_ptrs: Vec<*const ffi::c_char> = self.enabled_extensions.iter().map(|cstring| cstring.as_ptr()).collect();

        let device_create_info = vk::DeviceCreateInfo {
            p_next: self.p_next.map(|p| p as *const ffi::c_void).unwrap_or(std::ptr::null()),
            queue_create_info_count: queue_create_info.len() as _,
            p_queue_create_infos: queue_create_info.as_ptr(),
            enabled_extension_count: self.enabled_extensions.len() as _,
            pp_enabled_extension_names: enabled_extensions_ptrs.as_ptr(),
            ..Default::default()
        };

        let device = unsafe { vk_context.instance().create_device(self.device, &device_create_info, super::ALLOCATION_CALLBACKS) }?;
        let mut queues = Vec::new();
        for index in queue_family_indicies {
            let queue = unsafe { device.get_device_queue(*index, 0) };
            queues.push(VkQueue {
                queue,
                _marker: marker::PhantomData,
            });
        }
        Ok((
            VkDevice {
                device,
                _marker: marker::PhantomData,
            },
            queues,
        ))
    }
}

impl<'a> Drop for VkDevice<'a> {
    fn drop(&mut self) {
        unsafe { self.device.destroy_device(super::ALLOCATION_CALLBACKS); }
    }
}

impl<'a> VkQueue<'a> {
    pub fn handle(&self) -> vk::Queue {
        self.queue
    }
}

/* maybe use a device builder, because lots of different behaviour makes this confusing
 * you could have it allow you to build up queues on it as well
 */

/*
impl<'a> VkDeviceBuilder<'a> {
    pub fn new(vk_instance: &'a VkInstance) -> Self {
        Self {
            vk_instance,
            available_devices: sort_physical_devices(vk_instance.instance()),
        }
    }
    pub fn filter<F: Fn(vk::PhysicalDevice) -> bool>(mut self, f: F) -> Self {
        self.available_devices = self.available_devices
            .into_iter()
            .filter(|&d| f(d))
            .collect();
        self
    }
    pub fn build(self) -> 
}

impl<'a> VkDevice<'a> {
    pub fn new(vk_instance: &'a VkInstance, khr_surface_instance: &'a VkKHRSurfaceInstance) -> Result<Self, VkDeviceError> {
        let devices = sort_physical_devices(vk_instance.instance());

        let physical_device = devices.into_iter().find(|device| {
            true
        }).ok_or(VkDeviceError::NoSuitableDevices)?;

        let queue_families = unsafe { vk_instance.instance().get_physical_device_queue_family_properties(physical_device) };
        let graphics_index = queue_families.into_iter().position(|properties| properties.queue_flags.contains(vk::QueueFlags::GRAPHICS)).unwrap();

        let priorities = 0f32;

        let queue_info = vk::DeviceQueueCreateInfo {
            queue_family_index: graphics_index as _,
            queue_count: 1,
            p_queue_priorities: &priorities,
            ..Default::default()
        };

        let mut dynamic_features = vk::PhysicalDeviceExtendedDynamicStateFeaturesEXT { extended_dynamic_state: true as _, ..Default::default() };
        let mut vk13_features = vk::PhysicalDeviceVulkan13Features { dynamic_rendering: true as _, ..Default::default() };
        let mut device_features_2 = vk::PhysicalDeviceFeatures2::default();

        let enabled_extensions: Vec<*const ffi::c_char> = super::REQUIRED_DEVICE_EXTENSIONS.into_iter()
            .map(|str| str.as_ptr())
            .collect();

        let device_info = vk::DeviceCreateInfo {
            queue_create_info_count: 1,
            p_queue_create_infos: &queue_info,
            enabled_extension_count: super::REQUIRED_DEVICE_EXTENSIONS.len() as _,
            pp_enabled_extension_names: enabled_extensions.as_ptr(),
            ..Default::default()
        }
            .push_next(&mut dynamic_features)
            .push_next(&mut vk13_features)
            .push_next(&mut device_features_2);

        let device = unsafe { vk_instance.instance().create_device(physical_device, &device_info, super::ALLOCATION_CALLBACKS) }?;
        let graphics_queue = unsafe { device.get_device_queue(graphics_index as _, 0) };

        Ok(Self {
            device,
            graphics_queue,
            _marker: std::marker::PhantomData,
        })
    }
}

impl<'a> Drop for VkDevice<'a> {
    fn drop(&mut self) {
        unsafe { self.device.destroy_device(super::ALLOCATION_CALLBACKS); }
    }
}

impl From<vk::Result> for VkDeviceError {
    fn from(value: vk::Result) -> Self {
        VkDeviceError::VkResult(value)
    }
}

fn sort_physical_devices(instance: &ash::Instance) -> Vec<vk::PhysicalDevice> {
    let devices = unsafe{ instance.enumerate_physical_devices() }.expect("Failed to enumerate physical devices.");

    let mut candidates = std::collections::BTreeMap::new();
    
    for device in devices {
        let properties = unsafe { instance.get_physical_device_properties(device) };
        let features = unsafe { instance.get_physical_device_features(device) };

        let mut score = 0;

        if properties.device_type == vk::PhysicalDeviceType::DISCRETE_GPU {
            score += 1000;
        }

        score += properties.limits.max_image_dimension2_d;

        if features.geometry_shader == 0 {
            continue;
        }

        candidates.insert(score, device);
    }

    for (score, _) in &candidates {
        println!("Device with score {}", *score);
    }

    candidates.into_iter().rev().map(|(_, device)| device).collect()
}*/
