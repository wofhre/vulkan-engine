use std::ffi::CStr;
use std::cell::LazyCell;

use ash::{vk, khr};

pub const ALLOCATION_CALLBACKS: Option<&vk::AllocationCallbacks<'_>> = None;

pub const VALIDATION_LAYERS: [&CStr; 1] = [
    c"VK_LAYER_KHRONOS_validation",
];

#[cfg(debug_assertions)]
pub const ENABLE_VALIDATION_LAYERS: bool = true;
#[cfg(not(debug_assertions))]
pub const ENABLE_VALIDATION_LAYERS: bool = false;

pub const REQUIRED_DEVICE_EXTENSIONS: [&CStr; 4] = [
    khr::swapchain::NAME,
    khr::spirv_1_4::NAME,
    khr::synchronization2::NAME,
    khr::create_renderpass2::NAME,
];

pub const REQUIRED_INSTANCE_EXTENSIONS: LazyCell<Vec<String>> = LazyCell::new(|| {
    let mut sdl_extensions = utils::sdl3_vulkan_instance_extensions().expect("Failed to retrieve sdl vulkan extensions.");

    let mut other = vec![
    ];

    sdl_extensions.append(&mut other);
    sdl_extensions
});

pub mod context;
pub use context::VkContext;

pub mod device;
pub use device::VkDevice;
pub use device::VkQueue;
pub use device::VkDeviceBuilder;

pub mod utils;

pub mod khr_surface;
pub use khr_surface::VkKhrSurfaceContext;
pub use khr_surface::VkKhrSurface;

pub mod khr_swapchain;
pub use khr_swapchain::VkKhrSwapchainContext;
