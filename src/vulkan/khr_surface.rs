use ash::{vk, khr};
use sdl3::video::Window;

pub struct VkKHRSurfaceInstance<'a> {
   instance: khr::surface::Instance,
   _marker: std::marker::PhantomData<&'a super::VkInstance>,
}

pub struct VkKHRSurface<'a> {
    instance: &'a VkKHRSurfaceInstance<'a>,
    surface: vk::SurfaceKHR,
}

impl<'a> VkKHRSurfaceInstance<'a> {
    pub fn new(vk_instance: &'a super::VkInstance) -> Self {
        Self {
            instance: khr::surface::Instance::new(vk_instance.entry(), vk_instance.instance()),
            _marker: std::marker::PhantomData,
        }
    }
    pub fn create_surface(&'_ self, window: &Window) -> Result<VkKHRSurface<'_>, sdl3::Error> {
        Ok(VkKHRSurface {
            instance: self,
            surface: window.vulkan_create_surface(self.instance.instance())?,
        })
    }
    pub fn instance(&self) -> &khr::surface::Instance {
        &self.instance
    }
}

impl<'a> VkKHRSurface<'a> {
    pub fn handle(&self) -> vk::SurfaceKHR {
        self.surface
    }
}

impl<'a> Drop for VkKHRSurface<'a> {
    fn drop(&mut self) {
        unsafe { self.instance.instance.destroy_surface(self.surface, super::ALLOCATION_CALLBACKS); }
    }
}
