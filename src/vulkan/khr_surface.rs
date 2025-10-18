use ash::{vk, khr};
use sdl3::video::Window;

pub struct VkKhrSurfaceContext<'a> {
   instance: khr::surface::Instance,
   _marker: std::marker::PhantomData<&'a super::VkContext>,
}

pub struct VkKhrSurface<'a> {
    context: &'a VkKhrSurfaceContext<'a>,
    surface: vk::SurfaceKHR,
}

impl<'a> VkKhrSurfaceContext<'a> {
    pub fn new(vk_context: &'a super::VkContext) -> Self {
        Self {
            instance: khr::surface::Instance::new(vk_context.entry(), vk_context.instance()),
            _marker: std::marker::PhantomData,
        }
    }
    pub fn create_surface(&'_ self, window: &Window) -> Result<VkKhrSurface<'_>, sdl3::Error> {
        Ok(VkKhrSurface {
            context: self,
            surface: window.vulkan_create_surface(self.instance.instance())?,
        })
    }
    pub fn instance(&self) -> &khr::surface::Instance {
        &self.instance
    }
}

impl<'a> VkKhrSurface<'a> {
    pub fn handle(&self) -> vk::SurfaceKHR {
        self.surface
    }
}

impl<'a> Drop for VkKhrSurface<'a> {
    fn drop(&mut self) {
        unsafe { self.context.instance.destroy_surface(self.surface, super::ALLOCATION_CALLBACKS); }
    }
}
