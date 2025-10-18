use std::ffi;

pub fn sdl3_vulkan_instance_extensions() -> Result<Vec<String>, sdl3::Error> {
    let mut count = 0;

    let extensions_raw = unsafe { sdl3_sys::vulkan::SDL_Vulkan_GetInstanceExtensions(&mut count) };
    if extensions_raw.is_null() {
        return Err(sdl3::get_error());
    }

    let extensions_slice = unsafe { std::slice::from_raw_parts(extensions_raw, count as _) };
    
    let extensions: Vec<String> = extensions_slice.into_iter().filter_map(|raw_name| {
        let raw_name = unsafe { ffi::CStr::from_ptr(*raw_name) };
        raw_name.to_str().ok().map(|str| str.to_string())
    }).collect();

    Ok(extensions)
}
