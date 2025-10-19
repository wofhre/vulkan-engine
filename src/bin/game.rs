use std::{fmt::Debug, u64};

use vulkan_engine::*;
use ash::vk::{self, CompositeAlphaFlagsKHR};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ash::{Entry}; use sdl3::{event::Event, keyboard::Scancode};

    let sdl = sdl3::init().unwrap();
    let video = sdl.video().unwrap();

    video.vulkan_load_library_default()?;
    let vulkan_proc_address = video.vulkan_get_proc_address_function().expect("Failed to retrieve vulkan proc adddress.");
    
    let entry = unsafe { Entry::from_static_fn(ash::StaticFn {
        get_instance_proc_addr: std::mem::transmute(vulkan_proc_address),
    }) };

    let vk_context = vulkan::VkContext::new(entry, "Vulkan Init Test", vulkan::REQUIRED_INSTANCE_EXTENSIONS.clone());
    let vk_surface_context = vulkan::VkKhrSurfaceContext::new(&vk_context);

    let window = video.window("Vulkan init test.", 800, 600)
        .position_centered()
        .vulkan()
        .build()
        .unwrap();

    let surface = vk_surface_context.create_surface(&window).unwrap();

    let mut devices = unsafe { vk_context.instance().enumerate_physical_devices() }?;
    devices.sort_by_key(|&device| {
        let instance = vk_context.instance();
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
        let properties = unsafe { vk_context.instance().get_physical_device_properties(device) };
        let queue_families = unsafe { vk_context.instance().get_physical_device_queue_family_properties(device) };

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
                unsafe { vk_surface_context.instance().get_physical_device_surface_support(device, i as _, surface.handle()) }.unwrap() {
                    Some(i)
            } else {
                None
            }
        }) { i } else { return None; };

        let extensions = unsafe { vk_context.instance().enumerate_device_extension_properties(device) }.unwrap();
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
    let mut vk13_features = vk::PhysicalDeviceVulkan13Features { synchronization2: true as _, dynamic_rendering: true as _, ..Default::default() };
    let mut vk11_features = vk::PhysicalDeviceVulkan11Features { shader_draw_parameters: true as _, ..Default::default() };
    let mut device_features_2 = vk::PhysicalDeviceFeatures2::default();
    device_features_2 = device_features_2.push_next(&mut vk11_features).push_next(&mut vk13_features).push_next(&mut dynamic_features);

    
    let queue_indicies = if graphics_index == presentation_index {
        vec![graphics_index as _]
    } else { 
        vec![graphics_index as _, presentation_index as _]
    };

    let (device, mut queues) = vulkan::VkDeviceBuilder::new(physical_device)
        .enabled_extensions(vulkan::REQUIRED_DEVICE_EXTENSIONS.as_ref())
        .next_info(&device_features_2)
        .build(&vk_context, &queue_indicies)?;
    
    // change it so that the device builder also attaches queues
    let (graphics_queue, present_queue) = if graphics_index == presentation_index {
        let queue = queues.remove(0);
        (queue.clone(), queue) 
    } else {
        (queues.remove(0), queues.remove(0))
    };

    let surface_capabilities = unsafe { vk_surface_context.instance().get_physical_device_surface_capabilities(physical_device, surface.handle()) }?;
    let surface_formats = unsafe { vk_surface_context.instance().get_physical_device_surface_formats(physical_device, surface.handle()) }?;
    let present_modes = unsafe { vk_surface_context.instance().get_physical_device_surface_present_modes(physical_device, surface.handle()) }?;

    let swap_chain_format = choose_swap_chain_format(&surface_formats);
    let present_mode = present_modes.into_iter().find(|m| *m == vk::PresentModeKHR::FIFO).expect("present mode");

    let framebuffer_size = window.size_in_pixels();
    let swapchain_extent = choose_swap_extent(&surface_capabilities, framebuffer_size);
    dbg!(swapchain_extent);

    let image_count = surface_capabilities.min_image_count + 1;
    let image_count = if surface_capabilities.max_image_count != 0 {
        image_count.clamp(0, surface_capabilities.max_image_count)
    } else {
        image_count
    };

    let swapchain_create_info = vk::SwapchainCreateInfoKHR {
        surface: surface.handle(),
        min_image_count: image_count,
        image_format: swap_chain_format.format,
        image_color_space: swap_chain_format.color_space,
        image_extent: swapchain_extent,
        image_array_layers: 1,
        image_usage: vk::ImageUsageFlags::COLOR_ATTACHMENT,
        image_sharing_mode: vk::SharingMode::EXCLUSIVE,
        pre_transform: surface_capabilities.current_transform,
        composite_alpha: CompositeAlphaFlagsKHR::OPAQUE,
        present_mode,
        clipped: true as _,
        ..Default::default()
    };

    let swapchain_context = vulkan::VkKhrSwapchainContext::new(&vk_context, &device);
    let swapchain = swapchain_context.create_swapchain(&swapchain_create_info)?;

    let swapchain_images = swapchain.get_images()?;

    let mut image_view_create_info = vk::ImageViewCreateInfo {
        view_type: vk::ImageViewType::TYPE_2D,
        format: swap_chain_format.format,
        subresource_range: vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        },
        ..Default::default()
    };

    let image_views: Vec<vk::ImageView> = swapchain_images.iter().map(|image| {
        image_view_create_info.image = image.clone();
        unsafe { device.device().create_image_view(&image_view_create_info, vulkan::ALLOCATION_CALLBACKS) }.expect("failed to create image view.")
    }).collect();

    let shader_source = std::fs::read("assets/shaders/slang.spv")?;

    let shader_module_create_info = vk::ShaderModuleCreateInfo {
        code_size: shader_source.len(),
        p_code: shader_source.as_ptr() as _,
        ..Default::default()
    };

    let shader_module = unsafe { device.device().create_shader_module(&shader_module_create_info, vulkan::ALLOCATION_CALLBACKS) }?;
    
    let vertex_stage_info= vk::PipelineShaderStageCreateInfo {
        stage: vk::ShaderStageFlags::VERTEX,
        module: shader_module,
        p_name: c"vertMain".as_ptr() as _,
        ..Default::default()
    };

    let fragment_stage_info = vk::PipelineShaderStageCreateInfo {
        stage: vk::ShaderStageFlags::FRAGMENT,
        module: shader_module,
        p_name: c"fragMain".as_ptr() as _,
        ..Default::default()
    };

    let shader_stages = vec![
        vertex_stage_info,
        fragment_stage_info,
    ];

    let dynamic_states = vec![
        vk::DynamicState::VIEWPORT,
        vk::DynamicState::SCISSOR,
    ];

    let vertex_input_info = vk::PipelineVertexInputStateCreateInfo::default();

    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo {
        topology: vk::PrimitiveTopology::TRIANGLE_LIST,
        ..Default::default()
    };

    let viewport = vk::Viewport {
        x: 0f32,
        y: 0f32,
        width: swapchain_extent.width as f32,
        height: swapchain_extent.height as f32,
        min_depth: 0f32,
        max_depth: 1f32,
    };

    let scissor_rect = vk::Rect2D {
        offset: vk::Offset2D { x: 0, y: 0 },
        extent: swapchain_extent,
    };

    let dynamic_state = vk::PipelineDynamicStateCreateInfo {
        dynamic_state_count: dynamic_states.len() as _,
        p_dynamic_states: dynamic_states.as_ptr() as _,
        ..Default::default()
    };

    let viewport_state = vk::PipelineViewportStateCreateInfo {
        viewport_count: 1,
        scissor_count: 1,
        ..Default::default()
    };

    let rasterization_state = vk::PipelineRasterizationStateCreateInfo {
        depth_clamp_enable: false as _,
        rasterizer_discard_enable: false as _,
        polygon_mode: vk::PolygonMode::FILL,
        cull_mode: vk::CullModeFlags::BACK,
        front_face: vk::FrontFace::CLOCKWISE,
        depth_bias_enable: false as _,
        depth_bias_slope_factor: 1f32,
        line_width: 1f32,
        ..Default::default()
    };

    let multisampling_state = vk::PipelineMultisampleStateCreateInfo {
        rasterization_samples: vk::SampleCountFlags::TYPE_1,
        sample_shading_enable: false as _,
        ..Default::default()
    };

    let color_blend_attachment_state = vk::PipelineColorBlendAttachmentState {
        color_write_mask: vk::ColorComponentFlags::R | vk::ColorComponentFlags::G | vk::ColorComponentFlags::B | vk::ColorComponentFlags::A,
        blend_enable: false as _,
        ..Default::default()
    };

    let color_blend_state = vk::PipelineColorBlendStateCreateInfo {
        logic_op_enable: false as _,
        logic_op: vk::LogicOp::COPY,
        attachment_count: 1,
        p_attachments: &color_blend_attachment_state,
        ..Default::default()
    };

    let pipeline_layout_create_info = vk::PipelineLayoutCreateInfo {
        set_layout_count: 0,
        push_constant_range_count: 0,
        ..Default::default()
    };

    let pipeline_layout = unsafe{ device.device().create_pipeline_layout(&pipeline_layout_create_info, vulkan::ALLOCATION_CALLBACKS) }?;
    
    let pipeline_rendering_create_info = vk::PipelineRenderingCreateInfo {
        color_attachment_count: 1,
        p_color_attachment_formats: &swap_chain_format.format,
        ..Default::default()
    };

    let graphics_pipeline_create_info = vk::GraphicsPipelineCreateInfo {
        p_next: &pipeline_rendering_create_info as *const _ as *const _,
        stage_count: shader_stages.len() as _,
        p_stages: shader_stages.as_ptr(),
        p_vertex_input_state: &vertex_input_info,
        p_input_assembly_state: &input_assembly,
        p_viewport_state: &viewport_state,
        p_rasterization_state: &rasterization_state,
        p_multisample_state: &multisampling_state,
        p_color_blend_state: &color_blend_state,
        p_dynamic_state: &dynamic_state,
        layout: pipeline_layout,
        render_pass: vk::RenderPass::null(),
        ..Default::default()
    };

    dbg!(graphics_pipeline_create_info);

    let pipeline = unsafe { device.device().create_graphics_pipelines(
        vk::PipelineCache::null(),
        &[graphics_pipeline_create_info],
        vulkan::ALLOCATION_CALLBACKS,
    ) }.unwrap().remove(0);

    let command_pool_create_info = vk::CommandPoolCreateInfo {
        flags: vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER,
        queue_family_index: graphics_index as _,
        ..Default::default()
    };

    let command_pool = unsafe{ device.device().create_command_pool(&command_pool_create_info, vulkan::ALLOCATION_CALLBACKS) }?;

    let command_buffer_allocate_info = vk::CommandBufferAllocateInfo {
        command_pool: command_pool,
        level: vk::CommandBufferLevel::PRIMARY,
        command_buffer_count: 1,
        ..Default::default()
    };

    let command_buffer = unsafe { device.device().allocate_command_buffers(&command_buffer_allocate_info) }?.remove(0);


    let (present_semaphore, render_finished_semaphore) = unsafe {
        let create_info = vk::SemaphoreCreateInfo::default();
        let present_semaphore = device.device().create_semaphore(&create_info, vulkan::ALLOCATION_CALLBACKS)?;
        let render_finished_semaphore = device.device().create_semaphore(&create_info, vulkan::ALLOCATION_CALLBACKS)?;
        (present_semaphore, render_finished_semaphore)
    };
    
    let draw_fence_create_info = vk::FenceCreateInfo {
        flags: vk::FenceCreateFlags::SIGNALED,
        ..Default::default()
    };
    let draw_fence = unsafe { device.device().create_fence(&draw_fence_create_info, vulkan::ALLOCATION_CALLBACKS) }?;
    
    let mut event_pump = sdl.event_pump().unwrap();

    let mut time = 0f64;

    const DT: f64 = 1f64 / 60f64;

    'mainloop: loop {
        for e in event_pump.poll_iter() {
            if let Event::Quit { .. } | Event::KeyDown { scancode: Some(Scancode::Q), .. } = e {
                break 'mainloop;
            }
        }

        unsafe {
            device.device().queue_wait_idle(graphics_queue.handle())?;

            device.device().wait_for_fences(&[draw_fence], true as _, u64::MAX)?;
            
            let (image_index, _) = swapchain_context.device().acquire_next_image(
                swapchain.handle(),
                u64::MAX,
                present_semaphore,
                vk::Fence::null()
            )?;

            record_command_buffer(
                image_index as _,
                command_buffer,
                device.device(),
                &swapchain_images,
                &image_views,
                swapchain_extent,
                viewport,
                scissor_rect,
                pipeline,
            )?;

            device.device().reset_fences(&[draw_fence])?;
            let wait_destination_stage_mask = vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT;
            let submit_info = vk::SubmitInfo {
                wait_semaphore_count: 1,
                p_wait_semaphores: &present_semaphore,
                signal_semaphore_count: 1,
                p_signal_semaphores: &render_finished_semaphore,
                p_wait_dst_stage_mask: &wait_destination_stage_mask,
                command_buffer_count: 1,
                p_command_buffers: &command_buffer,
                ..Default::default()
            };

            device.device().queue_submit(graphics_queue.handle(), &[submit_info], draw_fence)?;

            while device.device().wait_for_fences(&[draw_fence], true as _, u64::MAX).is_err() {
                std::hint::spin_loop();
            };

            let present_info = vk::PresentInfoKHR {
                wait_semaphore_count: 1,
                p_wait_semaphores: &render_finished_semaphore,
                swapchain_count: 1,
                p_swapchains: &swapchain.handle(),
                p_image_indices: &image_index,
                ..Default::default()
            };

            swapchain_context.device().queue_present(present_queue.handle(), &present_info)?;
        }

        time += DT;
        //println!("Time: {time}");

        if time > 100f64 {
            break;
        }

        std::thread::sleep(std::time::Duration::from_secs_f64(DT));
    }

    unsafe {
        device.device().device_wait_idle()?;
    }

    unsafe {
        device.device().destroy_fence(draw_fence, vulkan::ALLOCATION_CALLBACKS);
        device.device().destroy_semaphore(render_finished_semaphore, vulkan::ALLOCATION_CALLBACKS);
        device.device().destroy_semaphore(present_semaphore, vulkan::ALLOCATION_CALLBACKS);
    }

    unsafe { device.device().free_command_buffers(command_pool, &[command_buffer]); }
    
    unsafe { device.device().destroy_command_pool(command_pool, vulkan::ALLOCATION_CALLBACKS); }

    unsafe { device.device().destroy_pipeline(pipeline, vulkan::ALLOCATION_CALLBACKS); }

    unsafe { device.device().destroy_pipeline_layout(pipeline_layout, vulkan::ALLOCATION_CALLBACKS); }

    unsafe { device.device().destroy_shader_module(shader_module, vulkan::ALLOCATION_CALLBACKS); }

    for image_view in image_views {
        unsafe { device.device().destroy_image_view(image_view, vulkan::ALLOCATION_CALLBACKS); }
    }

    Ok(())
}

fn record_command_buffer(
    image_index: usize,
    command_buffer: vk::CommandBuffer,
    device: &ash::Device,
    swapchain_images: &[vk::Image],
    image_views: &[vk::ImageView],
    swapchain_extent: vk::Extent2D,
    viewport: vk::Viewport,
    scissor_rect: vk::Rect2D,
    pipeline: vk::Pipeline,
) -> Result<(), vk::Result> {
    let command_buffer_begin_info = vk::CommandBufferBeginInfo {
        ..Default::default()
    };

    unsafe { device.begin_command_buffer(command_buffer, &command_buffer_begin_info) }?;

    transition_image_layout(
        device, 
        command_buffer, 
        swapchain_images[image_index],
        vk::ImageLayout::UNDEFINED,
        vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        vk::AccessFlags2::empty(),
        vk::AccessFlags2::COLOR_ATTACHMENT_WRITE,
        vk::PipelineStageFlags2::TOP_OF_PIPE,
        vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT
    );

    let clear_color = vk::ClearValue { color: vk::ClearColorValue { float32: [0f32, 0f32, 0f32, 1f32] } };
    let rendering_attachment_info = vk::RenderingAttachmentInfo {
        image_view: image_views[image_index],
        image_layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        load_op: vk::AttachmentLoadOp::CLEAR,
        store_op: vk::AttachmentStoreOp::STORE,
        clear_value: clear_color,
        ..Default::default()
    };

    let render_info = vk::RenderingInfo {
        render_area: vk::Rect2D {
            offset: vk::Offset2D { x: 0, y: 0 },
            extent: swapchain_extent,
        },
        layer_count: 1,
        color_attachment_count: 1,
        p_color_attachments: &rendering_attachment_info,
        ..Default::default()
    };

    unsafe { 
        device.cmd_begin_rendering(command_buffer, &render_info);
        device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::GRAPHICS, pipeline);
        device.cmd_set_viewport(command_buffer, 0, &[viewport]);
        device.cmd_set_scissor(command_buffer, 0, &[scissor_rect]);
        device.cmd_draw(command_buffer, 3, 1, 0, 0);
        device.cmd_end_rendering(command_buffer);

        transition_image_layout(
            device,
            command_buffer,
            swapchain_images[image_index],
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::ImageLayout::PRESENT_SRC_KHR,
            vk::AccessFlags2::COLOR_ATTACHMENT_WRITE,
            vk::AccessFlags2::empty(),
            vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
            vk::PipelineStageFlags2::BOTTOM_OF_PIPE
        );
        device.end_command_buffer(command_buffer)?;
    }
    Ok(())
}

fn choose_swap_chain_format(formats: &[vk::SurfaceFormatKHR]) -> vk::SurfaceFormatKHR {
    for format in formats {
        println!("----------");
        dbg!(format.format);
        dbg!(format.color_space);
    }
    
    let selected_format = formats.iter().find(|format| {
        format.format == vk::Format::B8G8R8A8_SRGB && format.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
    }).unwrap_or(&formats[0]);

    *selected_format
}

fn choose_swap_extent(capabilities: &vk::SurfaceCapabilitiesKHR, framebuffer_size: (u32, u32)) -> vk::Extent2D {
    if capabilities.current_extent.width != u32::MAX {
        capabilities.current_extent
    } else {
        vk::Extent2D {
            width: u32::clamp(framebuffer_size.0, capabilities.min_image_extent.width, capabilities.max_image_extent.width),
            height: u32::clamp(framebuffer_size.1, capabilities.min_image_extent.height, capabilities.max_image_extent.height),
        }
    }
}

fn transition_image_layout(
    device: &ash::Device,
    buffer: vk::CommandBuffer,
    image: vk::Image,
    old_layout: vk::ImageLayout,
    new_layout: vk::ImageLayout,
    src_access_mask: vk::AccessFlags2,
    dst_access_mask: vk::AccessFlags2,
    src_stage_mask: vk::PipelineStageFlags2,
    dst_stage_mask: vk::PipelineStageFlags2,
) {
    let barrier = vk::ImageMemoryBarrier2 {
        old_layout,
        new_layout,
        src_stage_mask,
        dst_stage_mask,
        src_access_mask,
        dst_access_mask,
        src_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
        dst_queue_family_index: vk::QUEUE_FAMILY_IGNORED,
        image,
        subresource_range: vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        },
        ..Default::default()
    };
    let dependency_info = vk::DependencyInfo {
        dependency_flags: vk::DependencyFlags::empty(),
        image_memory_barrier_count: 1,
        p_image_memory_barriers: &barrier,
        ..Default::default()
    };
    unsafe { device.cmd_pipeline_barrier2(buffer, &dependency_info); }
}
