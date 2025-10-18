use std::marker;

use ash::{vk, khr};

pub struct VkKhrSwapchainContext<'a> {
    instance: khr::swapchain::Instance,
    device: khr::swapchain::Device,
    _marker: marker::PhantomData<&'a (super::VkContext, super::VkDevice<'a>)>
}

pub struct VkKhrSwapchain<'a> {
    swapchain: vk::SwapchainKHR,
    context: &'a VkKhrSwapchainContext<'a>,
}

impl<'a> VkKhrSwapchainContext<'a> {
    pub fn new(vk_context: &'a super::VkContext, vk_device: &'a super::VkDevice) -> Self {
        Self {
            instance: khr::swapchain::Instance::new(vk_context.entry(), vk_context.instance()),
            device: khr::swapchain::Device::new(vk_context.instance(), vk_device.device()),
            _marker: marker::PhantomData,
        }
    }
    pub fn instance(&self) -> &khr::swapchain::Instance {
        &self.instance
    }
    pub fn device(&self) -> &khr::swapchain::Device {
        &self.device
    }
    pub fn create_swapchain(&'_ self, create_info: &vk::SwapchainCreateInfoKHR) -> Result<VkKhrSwapchain<'_>, vk::Result> {
        let swapchain = unsafe { self.device.create_swapchain(create_info, super::ALLOCATION_CALLBACKS) }?;
        Ok(VkKhrSwapchain {
            swapchain,
            context: self,
        })
    }
}

impl<'a> VkKhrSwapchain<'a> {
    pub fn get_images(&self) -> Result<Vec<vk::Image>, vk::Result> {
        unsafe { self.context.device.get_swapchain_images(self.swapchain) }
    }
    pub fn handle(&self) -> vk::SwapchainKHR {
        self.swapchain
    }
}

impl<'a> Drop for VkKhrSwapchain<'a> {
    fn drop(&mut self) {
        unsafe { self.context.device.destroy_swapchain(self.swapchain, super::ALLOCATION_CALLBACKS); }
    }
}
