use vulkan_engine::*;
use ash::vk;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ash::{Entry}; use sdl3::{event::Event, keyboard::Scancode};

    let sdl = sdl3::init().unwrap();
    let video = sdl.video().unwrap();

    video.vulkan_load_library_default()?;
    let vulkan_proc_address = video.vulkan_get_proc_address_function().expect("Failed to retrieve vulkan proc adddress.");
    
    let entry = unsafe { Entry::from_static_fn(ash::StaticFn {
        get_instance_proc_addr: std::mem::transmute(vulkan_proc_address),
    }) };

    let vk_instance = vulkan::VkInstance::new(entry, "Vulkan Init Test", vulkan::REQUIRED_INSTANCE_EXTENSIONS.clone());
    let vk_surface_instance = vulkan::VkKHRSurfaceInstance::new(&vk_instance);

    let window = video.window("Vulkan init test.", 800, 600)
        .position_centered()
        .vulkan()
        .build()
        .unwrap();

    let surface = vk_surface_instance.create_surface(&window).unwrap();

    let mut devices = unsafe { vk_instance.instance().enumerate_physical_devices() }?;
    devices.sort_by_key(|&device| {
        let instance = vk_instance.instance();
        let properties = unsafe { instance.get_physical_device_properties(device) };
        let features = unsafe { instance.get_physical_device_features(device) };

        let mut score = 0;

        if properties.device_type == vk::PhysicalDeviceType::DISCRETE_GPU {
            score += 1000;
        }

        score += properties.limits.max_image_dimension2_d;

        if features.geometry_shader == 0 {
            score = 0;
        }
        
        score
    });

    let (physical_device, graphics_index, presentation_index) = devices.into_iter().rev().filter_map(|device| {
        let properties = unsafe { vk_instance.instance().get_physical_device_properties(device) };
        let queue_families = unsafe { vk_instance.instance().get_physical_device_queue_family_properties(device) };

        if properties.api_version < vk::API_VERSION_1_3 {
            return None;
        }
        let graphics_index = if let Some(i) = queue_families.iter().enumerate().find_map(|(i, qfp)| {
            if qfp.queue_flags.contains(vk::QueueFlags::GRAPHICS) {
                Some(i)
            } else {
                None
            }
        }) { i } else { return None; };

        let presentation_index = if let Some(i) = queue_families.iter().enumerate().find_map(|(i, qfp)| {
            if qfp.queue_flags.contains(vk::QueueFlags::GRAPHICS) &&
                unsafe { vk_surface_instance.instance().get_physical_device_surface_support(device, i as _, surface.handle()) }.unwrap() {
                    Some(i)
            } else {
                None
            }
        }) { i } else { return None; };

        let extensions = unsafe { vk_instance.instance().enumerate_device_extension_properties(device) }.unwrap();
        let mut found = true;
        for required_extension in vulkan::REQUIRED_DEVICE_EXTENSIONS.iter() {
            if extensions.iter()
                .find(|&d_extension| d_extension.extension_name_as_c_str().unwrap() == required_extension).is_none() {
                found = false;
            }
        }
        if !found {
            return None;
        }

        Some((
            device,
            graphics_index,
            presentation_index,
        ))
    }).next().expect("No Valid Device.");
    
    let mut dynamic_features = vk::PhysicalDeviceExtendedDynamicStateFeaturesEXT { extended_dynamic_state: true as _, ..Default::default() };
    let mut vk13_features = vk::PhysicalDeviceVulkan13Features { dynamic_rendering: true as _, ..Default::default() };
    let mut device_features_2 = vk::PhysicalDeviceFeatures2::default();
    device_features_2 = device_features_2.push_next(&mut vk13_features).push_next(&mut dynamic_features);

    
    let queue_indicies = if graphics_index == presentation_index {
        vec![graphics_index as _]
    } else { 
        vec![graphics_index as _, presentation_index as _]
    };

    let (device, mut queues) = vulkan::VkDeviceBuilder::new(physical_device)
        .enabled_extensions(vulkan::REQUIRED_DEVICE_EXTENSIONS.as_ref())
        .next_info(&device_features_2)
        .build(&vk_instance, &queue_indicies)?;
    
    // change it so that the device builder also attaches queues
    let (graphics_queue, present_queue) = if graphics_index == presentation_index {
        let queue = queues.remove(0);
        (queue.clone(), queue) 
    } else {
        (queues.remove(0), queues.remove(0))
    };

    let surface_capabilities = unsafe { vk_surface_instance.instance().get_physical_device_surface_capabilities(physical_device, surface.handle()) }?;
    let surface_formats = unsafe { vk_surface_instance.instance().get_physical_device_surface_formats(physical_device, surface.handle()) }?;
    let present_modes = unsafe { vk_surface_instance.instance().get_physical_device_surface_present_modes(physical_device, surface.handle()) }?;

    let swap_chain_format = choose_swap_chain_format(&surface_formats);

    let mut event_pump = sdl.event_pump().unwrap();

    let mut time = 0f64;

    const DT: f64 = 1f64 / 60f64;

    'mainloop: loop {
        for e in event_pump.poll_iter() {
            if let Event::Quit { .. } | Event::KeyDown { scancode: Some(Scancode::Q), .. } = e {
                break 'mainloop;
            }
        }
        
        time += DT;
        //println!("Time: {time}");

        if time > 4f64 {
            break;
        }

        std::thread::sleep(std::time::Duration::from_secs_f64(DT));
    }

    Ok(())
}

fn choose_swap_chain_format(formats: &[vk::SurfaceFormatKHR]) -> vk::SurfaceFormatKHR {
    let selected_format = formats.iter().find(|format| {
        format.format == vk::Format::B8G8R8_SRGB && format.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
    }).unwrap_or(&formats[0]);
    *selected_format
}
