use std::{collections::{HashMap, HashSet, VecDeque}, ffi::{CStr, CString, c_void}, fs, sync::{Arc, Mutex, RwLock}, thread::JoinHandle, time::Instant};

use ash::{Entry, vk::{self, BlendFactor, DescriptorImageInfo, ExtensionProperties, Extent3D, Handle, ImageType, PhysicalDevice, PipelineLayout, Result, ShaderModule, SurfaceFormatKHR, SurfaceKHR}};
use crossbeam_channel::{Receiver, Sender};
use glam::{Quat, Vec3};
use glfw::{PWindow};
use indexmap::IndexMap;
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::{debug, game_object::GameObject, msgtypes::{GameToRenMsg, RenToGameMsg}, ren::{push_constant::PushConstants, queue_family::QueueFamilyIndices, swapchain_support_details::SwapChainSupportDetails, texture::Texture, uniform_buffer_object::UniformBufferObject, vertex::Vertex}};

pub const _BASE_WIDTH: u32 = 800;
pub const _BASE_HEIGHT: u32 = 600;

// pub const MAX_FRAMES_IN_FLIGHT: u8 = 2;
pub const MAX_TEXTURE_COUNT: u32 = 2048;
// #[allow(dead_code)]
pub const MAX_OBJECT_COUNT: u32 = 4096;
// #[warn(dead_code)]
// Absolute max object count can be 16_384, but 2048 or 4096 is acceptable

#[derive(Default)]
pub struct VulkanData {
    reciever: Option<Receiver<GameToRenMsg>>,
    sender: Option<Sender<RenToGameMsg>>,
    should_close: bool,
    read_game_objects: Option<Arc<RwLock<HashMap<u32, GameObject>>>>,
    alpha_draw: Arc<Mutex<f32>>,

    entry: Option<Entry>,
    instance: Option<ash::Instance>,
    physical_device: PhysicalDevice,
    pub device: Option<ash::Device>,
    surface: vk::SurfaceKHR,
    surface_loader: Option<ash::khr::surface::Instance>,
    queue_family_indices: QueueFamilyIndices,
    present_queue: vk::Queue,
    graphics_queue: ash::vk::Queue,

    swapchain_device: Option<ash::khr::swapchain::Device>,
    swapchain: vk::SwapchainKHR,
    swapchain_images: Vec<vk::Image>,
    swapchain_image_views: Vec<vk::ImageView>,
    swapchain_image_format: vk::Format,
    swapchain_extent: vk::Extent2D,
    swapchain_framebuffers: Vec<vk::Framebuffer>,
    max_image_count: u32,

    pipelines: Vec<vk::Pipeline>,
    render_pass: vk::RenderPass,
    descriptor_set_layout: vk::DescriptorSetLayout,
    pipeline_layout: vk::PipelineLayout,

    command_pool: vk::CommandPool,
    command_buffers: Vec<vk::CommandBuffer>,

    device_extensions: Vec<ExtensionProperties>,

    image_available_semaphores: Vec<vk::Semaphore>,
    render_finished_semaphores: Vec<vk::Semaphore>,
    in_flight_fences: Vec<vk::Fence>,
    current_frame: usize,

    vertices: Vec<Vertex>,
    indices: Vec<u16>,

    vertex_buffer: vk::Buffer,
    vertex_buffer_memory: vk::DeviceMemory,

    index_buffer: vk::Buffer,
    index_buffer_memory: vk::DeviceMemory,

    uniform_buffers: Vec<vk::Buffer>,
    uniform_buffers_memory: Vec<vk::DeviceMemory>,
    uniform_buffers_mapped: Vec<*mut c_void>,

    descriptor_pool: vk::DescriptorPool,
    descriptor_sets: Vec<vk::DescriptorSet>,
    damaged_descriptor_sets: bool,

    texture_sampler: vk::Sampler,
    textures: IndexMap<String, Texture>,
    freed_tex_indices: VecDeque<u32>,
    
    window: Option<Arc<RwLock<PWindow>>>,

}
impl VulkanData {
    pub fn with_entry(&mut self, entry: Entry) -> &mut Self {
        self.entry = Some(entry);
        self
    }
    pub fn with_instance(&mut self, instance: ash::Instance) -> &mut Self {
        self.instance = Some(instance);
        self
    }
    pub fn with_surface(&mut self, surface: SurfaceKHR) -> &mut Self {
        self.surface = surface;
        self
    }
    pub fn with_surface_loader(&mut self, surface_loader: ash::khr::surface::Instance) -> &mut Self {
        self.surface_loader = Some(surface_loader);
        self
    }
    pub fn with_reciever(&mut self, rec: Receiver<GameToRenMsg>) -> &mut Self {
        self.reciever = Some(rec);
        self
    }
    pub fn init_vulkan(rec: Receiver<GameToRenMsg>, sen: Sender<RenToGameMsg>, a_draw: Arc<Mutex<f32>>, window: Arc<RwLock<PWindow>>, gos: Arc<RwLock<HashMap<u32, GameObject>>>) -> JoinHandle<()>{
        // self.vertices = vec![
        //     Vertex { 
        //         position: Vec2::new(-0.5, -0.5), 
        //         color: Vec3::new(1.0, 1.0, 1.0), 
        //         tex_coord: Vec2::new(0.0, 0.0) 
        //     },
        //     Vertex { 
        //         position: Vec2::new(0.5, -0.5), 
        //         color: Vec3::new(1.0, 1.0, 1.0), 
        //         tex_coord: Vec2::new(0.0, 0.0) 
        //     },
        //     Vertex { 
        //         position: Vec2::new(0.0, 0.5), 
        //         color: Vec3::new(1.0, 1.0, 1.0), 
        //         tex_coord: Vec2::new(0.0, 0.0) 
        //     }
        // ];
        // self.indices = [0, 1, 2].to_vec();
        // let ext_names: Vec<CString> =
        //     ext_names.iter().map(|&p| unsafe { 
        //         std::ffi::CStr::from_ptr(p).to_owned()
        //     })
        //     .collect();
        let ext_names = {
            let guard = window.read().unwrap();
            let display_handle = guard.display_handle().unwrap();

            ash_window::enumerate_required_extensions(
                display_handle.as_raw()).unwrap()
        };
        let (entry, has_validation_layers) = Self::check_validation_layers();
        if has_validation_layers && debug::V_VALIDATION_LAYERS { 
            println!("Validation layers were detected and requested"); 
        } else if has_validation_layers {
            println!("Validation layers were detected but not requested");
        } else if debug::V_VALIDATION_LAYERS {
            println!("Validation layers were not detected");
        }
        let instance = Self::create_instance(
            &entry, 
            ext_names, 
            has_validation_layers && debug::V_VALIDATION_LAYERS);
        let (surface, loader) = 
            Self::create_surface(
                &entry, 
                &instance, 
                window.clone()
            );


        let handle = std::thread::Builder::new()
            .name("Rendering".to_string())
            .spawn(move || {
            let mut binding = VulkanData::default();
            let vulkan_data = binding
                .with_entry(entry)
                .with_instance(instance)
                .with_surface_loader(loader)
                .with_surface(surface)
                .with_reciever(rec);
            vulkan_data.window = Some(window);
            vulkan_data.read_game_objects = Some(gos.clone());
            vulkan_data.sender = Some(sen);
            vulkan_data.should_close = false;
            vulkan_data.alpha_draw = a_draw;
            
            
            vulkan_data.vertices = Vertex::standard_vertices();
            vulkan_data.indices = [0, 1, 2, 2, 3, 0].to_vec();

            vulkan_data.pick_physical_device();
            vulkan_data.init_device_ext();
            vulkan_data.create_logical_device();
            vulkan_data.create_swap_chain((800, 600));
            vulkan_data.create_image_views();
            vulkan_data.create_render_pass();
            vulkan_data.create_descriptor_set_layout();
            vulkan_data.create_graphics_pipeline();
            vulkan_data.create_framebuffers();
            vulkan_data.create_command_pool();
            vulkan_data.create_texture_sampler();
            vulkan_data.create_vertex_buffer();
            vulkan_data.create_index_buffer();
            vulkan_data.create_uniform_buffers();
            vulkan_data.create_descriptor_pool();
            vulkan_data.create_descriptor_sets();
            vulkan_data.create_command_buffers();
            vulkan_data.create_sync_objects();

            
            
            // let ind = vulkan_data.get_or_load_texture("textures/pomni2.png");
            // println!("{}", ind);
            vulkan_data.render_loop();
        }).expect("Failed to create render thread!");
        handle
    }
    fn render_loop(&mut self) {
        let mut now = Instant::now();
        // let mut count = 0u32;
        loop {
            // count += 1;
            // if count > 120 {
            //     count = 0;
            //     self.recreate_surface((800, 600));
            // }
            self.read_game_messages();
            if self.should_close { break }
            self.draw_frame();

            if debug::V_PRINT_FPS {
                println!("Elapsed time: {}", now.elapsed().as_secs_f32());
                now = Instant::now();
            }
        }
    }
    pub fn try_get_texture(&mut self, path: String) -> u32 {
        if let Some(tex) = self.textures.get(&path.clone()) {
            return tex.index;
        }
        0
    }
    /// Don't call this function inside a command buffer execution
    pub fn get_or_load_texture(&mut self, path: String) -> u32 {
        if let Some(tex) = self.textures.get(&path.clone()) {
            println!("Getting texture num {} from {}", tex.index, path);
            return tex.index;
        }
        self.damaged_descriptor_sets = true;

        let img = image::open(path.clone()).expect("Failed to load texture image!");
        let img = img.fliph();
        let img = img.to_rgba8();
        
        let (tex_width, tex_height) = img.dimensions();
        let image_as_bytes: &Vec<u8> = img.as_raw();
        let image_size = image_as_bytes.len();
        let (staging_buffer, staging_buffer_memory) = self.create_buffer(
            image_size as u64, 
            vk::BufferUsageFlags::TRANSFER_SRC, 
            vk::MemoryPropertyFlags::HOST_VISIBLE |
            vk::MemoryPropertyFlags::HOST_COHERENT);
        // MAP DATA HERE
        let device = self.device.as_ref().unwrap();
        let data = unsafe {
            device.map_memory(
                staging_buffer_memory, 
                0, 
                image_size as u64, 
                vk::MemoryMapFlags::empty()).unwrap()
        };
            // MEMORY COPY HERE
            unsafe { std::ptr::copy_nonoverlapping(
                image_as_bytes.as_ptr() as *const c_void,
                data, 
                image_size as usize)
            };
        // UNMAP DATA HERE
        unsafe {
            device.unmap_memory(staging_buffer_memory);
        };
        let (image, image_memory) = self.create_image(
            tex_width, 
            tex_height, 
            vk::Format::R8G8B8A8_SRGB, 
            vk::ImageTiling::OPTIMAL, 
            vk::ImageUsageFlags::TRANSFER_DST | 
            vk::ImageUsageFlags::SAMPLED, 
            vk::MemoryPropertyFlags::DEVICE_LOCAL);
        
        self.transition_image_layout(
            image, 
            vk::Format::R8G8B8A8_SRGB, 
            vk::ImageLayout::UNDEFINED, 
            vk::ImageLayout::TRANSFER_DST_OPTIMAL);
        self.copy_buffer_to_image(
            staging_buffer, 
            image, 
            tex_width, 
            tex_height);
        self.transition_image_layout(
            image, 
            vk::Format::R8G8B8A8_SRGB, 
            vk::ImageLayout::TRANSFER_DST_OPTIMAL, 
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
        unsafe {
            let device = self.device.as_ref().unwrap();
            device.destroy_buffer(staging_buffer, None);
            device.free_memory(staging_buffer_memory, None);
        }

        if debug::V_PRINT_START_INFO { println!("Created texture image from path: {}", path.clone()); }
        // CREATE IMAGE VIEW HERE
        let image_view = self.create_image_view(image, vk::Format::R8G8B8A8_SRGB);
        // let index = self.next_texture_index;//self.textures.values().len() as u32;
        // self.next_texture_index += 1;
        // self.freed_tex_indices.pop_front()
        //         .unwrap_or(self.textures.len() as u32);
        let index = self.freed_tex_indices.pop_front()
            .unwrap_or(self.textures.len() as u32);
        let tex = Texture {
            image: image,
            image_memory: image_memory,
            image_view: image_view,
            index: index,
        };

        self.textures.insert(path.to_string(), tex);

        return index;
    }
    fn free_texture_by_string(&mut self, path: String) {
        println!("Freed texture: '{}'", path);
        if let Some(mut tex) = self.textures.shift_remove(&path) { //remove(&path) {
            self.free_texture(&mut tex);
        }
    }
    fn free_texture(&mut self, tex: &mut Texture) {
        self.damaged_descriptor_sets = true;
        self.freed_tex_indices.push_back(tex.index);
        unsafe {
            self.device.as_mut().unwrap().device_wait_idle().unwrap();
        }
        unsafe {
            self.device.as_mut().unwrap().destroy_image_view(tex.image_view, None);
            self.device.as_mut().unwrap().destroy_image(tex.image, None);
            self.device.as_mut().unwrap().free_memory(tex.image_memory, None);
        }
    }
    /// THIS IS INCREDIBLY EXPENSIVE, REFRAIN FROM CALLING THIS EXCEPT IF YOU NEED TO SYNC OR CLOSE THE APP
    fn free_all_textures(&mut self) {
        self.damaged_descriptor_sets = true;
        unsafe {
            self.device.as_mut().unwrap().device_wait_idle().unwrap();
        }
        for (_, tex) in self.textures.iter_mut() {
            // self.freed_tex_indices.push_back(tex.index);
            
            unsafe {
                self.device.as_mut().unwrap().destroy_image_view(tex.image_view, None);
                self.device.as_mut().unwrap().destroy_image(tex.image, None);
                self.device.as_mut().unwrap().free_memory(tex.image_memory, None);
            }
        }
        self.freed_tex_indices.clear();
        self.textures.clear();
    }
    fn read_game_messages(&mut self) {
        if self.reciever.is_some() {
            if let Ok(msg) = self.reciever.as_mut().unwrap().try_recv() {
                match msg {
                    GameToRenMsg::SwapchainResize((width, height)) => {
                        if debug::V_PRINT_SWAPCHAIN_RESIZE { println!("Swapchain is being resized to {}, {}", width, height); }
                        self.recreate_swap_chain((width, height));
                    }
                    GameToRenMsg::StartClose => {
                        self.clean();
                        match self.sender.as_mut().unwrap().send(RenToGameMsg::FinishedClean) {
                            Err(e) => {
                                eprintln!("SendError: {}", e);
                            }
                            _ => {}
                        }
                        self.should_close = true;
                    }
                    GameToRenMsg::PreloadTexture(tex) => {
                        _ = self.get_or_load_texture(tex);
                    }
                    GameToRenMsg::FreeTexture(tex) => {
                        self.free_texture_by_string(tex);
                    }
                }
            }
        }
    }
    fn init_device_ext(&mut self) {
        self.device_extensions = vec![
            ExtensionProperties::default().extension_name(
                CString::as_c_str(&CString::new("VK_KHR_swapchain").unwrap())).unwrap(),
            ExtensionProperties::default().extension_name(
                CString::as_c_str(&CString::new("VK_EXT_descriptor_indexing").unwrap())).unwrap(),
        ];
    }
    fn check_validation_layers() -> (Entry, bool) {
        let entry = unsafe { Entry::load() }.unwrap();
        let layer_props = unsafe {
            entry.enumerate_instance_layer_properties().expect("Failed to find validation layers")
        };
        for layer in &layer_props {
            let name = unsafe {
                std::ffi::CStr::from_ptr(layer.layer_name.as_ptr())
            };
            if name.to_str().unwrap() == "VK_LAYER_KHRONOS_validation" {
                return (entry, true);
            }
        }
        (entry, false)
    }
    fn create_instance(entry: &Entry, ext_names: &[*const i8], use_validation_layers: bool) -> ash::Instance {
        let app_name = CString::new("NewEngine").unwrap();
        let app_info = vk::ApplicationInfo::default()
            .application_name(&app_name)
            .api_version(vk::API_VERSION_1_2);
        let validation_layer_name = CString::new("VK_LAYER_KHRONOS_validation").unwrap();
        let mut layer_names = Vec::<*const i8>::new();
        if use_validation_layers {
            layer_names.push(validation_layer_name.as_ptr());
        }
        // let layer_names = vec![val_layer_name.as_ptr()];
        let create_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_extension_names(&ext_names)
            .enabled_layer_names(&layer_names);
        let instance = unsafe {
            entry.create_instance(&create_info, None) }.unwrap();
        
        if debug::V_PRINT_START_INFO { println!("Created instance!"); }
        instance
    }  
    fn pick_physical_device(&mut self) {
        self.physical_device = ash::vk::PhysicalDevice::null();
        let devices = unsafe {
            self.instance.as_mut().unwrap().enumerate_physical_devices()
        }.unwrap();
        if devices.len() == 0 {
            panic!("No physical devices were found!");
        }
        let mut high_score = 0;
        for device in devices {
            self.physical_device = device;
            let score = self.get_device_score(device);
            if score > high_score && self.check_device_extension_support(device){
                self.physical_device = device;
                high_score = score;
            }
        }
        if self.physical_device.is_null() {
            panic!("Failed to pick a physical device!");
        }
        let properties = unsafe {
            self.instance.as_ref().unwrap().get_physical_device_properties(self.physical_device)
        };
        let dev_name  = properties.device_name_as_c_str().unwrap().to_str().unwrap();
        if debug::V_PRINT_START_INFO { println!("Picked {dev_name} as physical device!"); }
    }
    fn create_logical_device(&mut self) {
        self.queue_family_indices = self.find_queue_families(self.physical_device);
        assert!(self.queue_family_indices.is_complete(), "Logical device creation failed to find queue family indices");

        // --- Queue setup ---
        let queue_priority = [1.0f32];
        let mut unique_queue_families = HashSet::new();
        unique_queue_families.insert(self.queue_family_indices.graphics_family.unwrap());// indices.graphics_family.unwrap());
        unique_queue_families.insert(self.queue_family_indices.present_family.unwrap());// indices.present_family.unwrap());

        let queue_create_infos: Vec<_> = unique_queue_families
            .into_iter()
            .map(|queue_family| {
                vk::DeviceQueueCreateInfo::default()
                    .queue_family_index(queue_family)
                    .queue_priorities(&queue_priority)
            })
            .collect();

        // --- Query base features ---
        let device_features =
            unsafe { self.instance.as_mut().unwrap().get_physical_device_features(
                self.physical_device) };

        // --- Query descriptor indexing features ---
        let mut features12 = vk::PhysicalDeviceVulkan12Features::default()
            .runtime_descriptor_array(true)
            .descriptor_binding_partially_bound(true)
            .descriptor_binding_variable_descriptor_count(true)
            .shader_sampled_image_array_non_uniform_indexing(true);

        let mut features2 = vk::PhysicalDeviceFeatures2::default()
            //.push_next(&mut descriptor_indexing_features)
            .push_next(&mut features12);

        unsafe {
            self.instance.as_mut().unwrap().get_physical_device_features2(
                self.physical_device, 
                &mut features2);
        }

        // --- Extensions ---
        let new_device_ext: Vec<*const i8> = self
            .device_extensions
            .iter()
            .map(|ext| ext.extension_name.as_ptr())
            .collect();

        // --- Device create info ---
        let create_info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queue_create_infos)
            .enabled_features(&device_features)
            .enabled_extension_names(&new_device_ext)
            //.push_next(&mut descriptor_indexing_features)
            .push_next(&mut features12);

        // --- Create device ---
        self.device = Some(
            unsafe { self.instance.as_mut().unwrap().create_device(
                self.physical_device, &create_info, None) }
                .expect("Failed to create logical device!"),
        );

        // --- Retrieve queues ---
        let device = self.device.as_ref().unwrap();
        self.graphics_queue =
            unsafe { 
                device.get_device_queue(self.queue_family_indices.graphics_family.unwrap(), 0)
            };
        self.present_queue =
            unsafe { 
                device.get_device_queue(self.queue_family_indices.present_family.unwrap(), 0) 
            };

        if debug::V_PRINT_START_INFO { println!("Created logical device!"); }
    }
    fn create_surface(
        entry: &Entry,
        instance: &ash::Instance,
        window: Arc<RwLock<PWindow>>
    ) -> (SurfaceKHR, ash::khr::surface::Instance){
        let guard = window.read().unwrap();

        let display_handle = guard.display_handle().unwrap();
        let window_handle = guard.window_handle().unwrap();
        let surface = unsafe { ash_window::create_surface(
            &entry, 
            &instance, 
            display_handle.as_raw(), 
            window_handle.as_raw(), 
            None
        ).unwrap()};
        let surface_loader = ash::khr::surface::Instance::new(
                    &entry, 
                    &instance);
        if debug::V_PRINT_START_INFO { println!("Created surface!"); }
        (surface, surface_loader)
    }
    fn get_device_score(&mut self, device: ash::vk::PhysicalDevice) -> u32 {
        let mut score: u32 = 0;
        let properties = unsafe {
            self.instance.as_mut().unwrap().get_physical_device_properties(device)
        };
        let features = unsafe {
            self.instance.as_mut().unwrap().get_physical_device_features(device)
        };
        let indices = self.find_queue_families(device);
        assert!(indices.is_complete(), "Failed to find queue family indices for a specific physical device");
        
        if features.geometry_shader == 1 {
            score += 600;
        }
        if features.sampler_anisotropy == 1 {
            score += 200;
        }
        match properties.device_type {
            ash::vk::PhysicalDeviceType::DISCRETE_GPU => {
                score += 400
            }
            ash::vk::PhysicalDeviceType::INTEGRATED_GPU => {
                score += 300
            }
            ash::vk::PhysicalDeviceType::CPU => {
                score += 200
            }
            ash::vk::PhysicalDeviceType::OTHER => {
                score += 100
            }
            _ => {}
        }
        if indices.is_complete() {
            score += 200;
            if indices.self_equal() {
                score += 200;
            }
        } else {
            score = 0;
        }
        let mut swapchain_adequate = false;
        if self.check_device_extension_support(device) {
            let swapchain_support = self.query_swapchain_support(device);
            swapchain_adequate = 
            !swapchain_support.formats.is_empty() &&
            !swapchain_support.present_modes.is_empty();
        } else {
            score = 0;
        }
        if !swapchain_adequate {
            score = 0;
        }
        if debug::V_PRINT_START_INFO {
            let device_name = properties.device_name_as_c_str().unwrap().to_str().unwrap();
            println!("Score for {} was {}", String::from(device_name), score);
        }
        score
    }
    fn check_device_extension_support(&mut self, device: vk::PhysicalDevice) -> bool {
        let available_extensions = unsafe {ash::Instance
            ::enumerate_device_extension_properties(&self.instance.as_mut().unwrap(), device)}.unwrap();
        let device_extentions: [String; 1] = [
            String::from("VK_KHR_swapchain")
        ];
        let mut required_extensions: HashSet<String> = HashSet::from(device_extentions);
        for ext in available_extensions.iter() {
            let ext_name = unsafe { CStr::from_ptr(ext.extension_name.as_ptr()) }
                .to_string_lossy()
                .into_owned();
            required_extensions.remove(&ext_name);
        }
        required_extensions.is_empty()
    }
    fn find_queue_families(&mut self, device: ash::vk::PhysicalDevice) -> QueueFamilyIndices {
        let mut indices = QueueFamilyIndices::new();
        let queue_families = unsafe {
            self.instance.as_mut().unwrap().get_physical_device_queue_family_properties(device)
        };

        let mut i: u32 = 0;
        for queue_family in queue_families {
            if queue_family.queue_flags.contains(ash::vk::QueueFlags::GRAPHICS)
                && indices.graphics_family.is_none() 
            {
                indices.graphics_family = Some(i);
            }
            let present_support = unsafe {self.surface_loader.as_mut().unwrap()
                    .get_physical_device_surface_support(
                    device, 
                    i, 
                    self.surface)}.unwrap();
            if present_support  && indices.present_family.is_none() {
                indices.present_family = Some(i);
            }
            if indices.is_complete() {
                break;
            }

            i += 1;
        }

        indices
    }
    fn query_swapchain_support(&mut self, device: vk::PhysicalDevice) -> SwapChainSupportDetails {
        let mut details = SwapChainSupportDetails::new();
        details.capabilities = unsafe {self.surface_loader.as_mut().unwrap()
            .get_physical_device_surface_capabilities(
                device, 
                self.surface)}.expect("How in the world did you get this error?");
        details.formats = unsafe {self.surface_loader.as_mut().unwrap()
            .get_physical_device_surface_formats(
                device, 
                self.surface)}.unwrap();
        details.present_modes = unsafe {self.surface_loader.as_mut().unwrap()
            .get_physical_device_surface_present_modes(
                device, 
                self.surface)}.unwrap();
        details
    }
    fn choose_swap_surface_format(&mut self, available_formats: Vec<vk::SurfaceFormatKHR>) -> SurfaceFormatKHR {
        for format in available_formats.clone() {
            if format.format == vk::Format::R8G8B8A8_SRGB && 
                format.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR 
            {
                return format;
            }
        }
        match available_formats.get(0) {
            Some(format) => {
                return *format;
            }
            None => {
                return SurfaceFormatKHR::default()
                    .format(vk::Format::R8G8B8A8_SRGB)
                    .color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR);
            }
        }
    }
    fn choose_swap_present_mode(&mut self, available_present_modes: Vec<vk::PresentModeKHR>) -> vk::PresentModeKHR {
        for present_mode in available_present_modes {
            if present_mode == vk::PresentModeKHR::FIFO {
                return vk::PresentModeKHR::FIFO;
            }
        }
        return vk::PresentModeKHR::FIFO;
    }
    // #[deprecated]
    // fn choose_swap_extent(&mut self, window: &Window, capabilities: vk::SurfaceCapabilitiesKHR) -> vk::Extent2D {
    //     if capabilities.current_extent.width != u32::MAX {
    //         return capabilities.current_extent;
    //     } else {
    //         let mut width: u32 = window.outer_size().width;
    //         let mut height: u32 = window.outer_size().height;
    //         width = width.clamp(capabilities.min_image_extent.width, capabilities.max_image_extent.width);
    //         height = height.clamp(capabilities.min_image_extent.height, capabilities.max_image_extent.height);
    //         return vk::Extent2D::default().height(height).width(width);
    //     }
    // }
    fn create_swap_chain(&mut self, new_size: (u32, u32)) {
        let swapchain_support = 
            self.query_swapchain_support(self.physical_device);
        let surface_format = self.choose_swap_surface_format(swapchain_support.formats);
        let present_mode = self.choose_swap_present_mode(swapchain_support.present_modes);
        
        
        let extent: vk::Extent2D = vk::Extent2D::default()
            .width(new_size.0)
            .height(new_size.1);

        self.swapchain_extent = extent.clone();
        self.swapchain_image_format = surface_format.format;
        // let mut image_count: u32 = swapchain_support.capabilities.unwrap().min_image_count;
        // if swapchain_support.capabilities.unwrap().max_image_count > 0 && swapchain_support.capabilities.unwrap().max_image_count > image_count {
        //     image_count = swapchain_support.capabilities.unwrap().max_image_count;
        // }
        self.max_image_count = u32::min(
            swapchain_support.capabilities.min_image_count,
            swapchain_support.capabilities.max_image_count
        );
        let qfi = [self.queue_family_indices.graphics_family.unwrap(), self.queue_family_indices.present_family.unwrap()];
        
        let create_info: vk::SwapchainCreateInfoKHR; 
        if !self.queue_family_indices.self_equal() {
            create_info = vk::SwapchainCreateInfoKHR::default()
                .surface(self.surface)
                .image_extent(self.swapchain_extent)
                .image_format(self.swapchain_image_format)
                .image_color_space(surface_format.color_space)
                .image_array_layers(1)
                .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
                .pre_transform(swapchain_support.capabilities.current_transform)
                .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
                .present_mode(present_mode)
                .clipped(true)
                .old_swapchain(vk::SwapchainKHR::null())

                .min_image_count(self.max_image_count)
                .image_sharing_mode(vk::SharingMode::CONCURRENT)
                .queue_family_indices(&qfi);
        } else {
            create_info = vk::SwapchainCreateInfoKHR::default()
                .surface(self.surface)
                .image_extent(self.swapchain_extent)
                .image_format(self.swapchain_image_format)
                .image_color_space(surface_format.color_space)
                .image_array_layers(1)
                .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
                .pre_transform(swapchain_support.capabilities.current_transform)
                .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
                .present_mode(present_mode)
                .clipped(true)
                .old_swapchain(vk::SwapchainKHR::null())

                .min_image_count(self.max_image_count)
                .image_sharing_mode(vk::SharingMode::EXCLUSIVE);
        }

        self.swapchain_device = Some(
            ash::khr::swapchain::Device::new(&self.instance.as_ref().unwrap(), &self.device.as_ref().unwrap())
        );
        unsafe {
            match self.swapchain_device.as_mut().unwrap().create_swapchain(
                &create_info, 
                None
            ) {
                Ok(swapchain) => {
                    self.swapchain = swapchain;
                }
                Err(e) => {
                    match e {
                        Result::ERROR_SURFACE_LOST_KHR => {
                            println!("Surface has been lost");
                            self.recreate_surface(new_size);
                            return;
                        }
                        _ => {
                            println!("Unhandled error during swapchain creation, attempting to recreate surface and swapchain!");
                        }
                    }
                }
            }
        }
        // self.swapchain = unsafe {
        //     ash::khr::swapchain::Device::create_swapchain(&self.swapchain_device.as_ref().unwrap(), 
        //     &create_info,
        //     None).expect("Failed to create swapchain!")};
        if debug::V_PRINT_START_INFO { println!("Created swapchain!"); }

        self.swapchain_images = unsafe {
            self.swapchain_device.as_mut().unwrap().get_swapchain_images(self.swapchain).unwrap()
        };


    }
    fn recreate_surface(&mut self, new_size: (u32, u32)) {
        unsafe {
            self.device.as_mut().unwrap().device_wait_idle().unwrap();

            self.destroy_swapchain();

            self.surface_loader.as_mut().unwrap().destroy_surface(
                self.surface, None);
            self.surface = vk::SurfaceKHR::null();
            self.surface_loader = None;
        }
        
        
        let (surface, loader) = Self::create_surface(
            self.entry.as_ref().unwrap(), 
            self.instance.as_ref().unwrap(),
            self.window.as_ref().unwrap().clone()
        );
        self.surface = surface;
        self.surface_loader = Some(loader);
        self.pick_physical_device();
        self.queue_family_indices = self.find_queue_families(self.physical_device);

        self.create_swap_chain(new_size);
        self.create_image_views();
        self.create_framebuffers();
        if debug::V_PRINT_SURFACE_RECRATION { println!("Finished recreating surface"); }
    }
    fn create_image_views(&mut self) {
        self.swapchain_image_views.clear();
        for i in 0..self.swapchain_images.len() {
            let image_view = self.create_image_view(
                self.swapchain_images[i], 
                self.swapchain_image_format);
            self.swapchain_image_views.push(image_view);
        }
        if debug::V_PRINT_START_INFO { println!("Created image views!"); }
    }
    fn create_render_pass(&mut self) {
        let mut color_attachment = vk::AttachmentDescription::default();
        color_attachment.format = self.swapchain_image_format;
        color_attachment.samples = vk::SampleCountFlags::TYPE_1;
        color_attachment.load_op = vk::AttachmentLoadOp::CLEAR;
        color_attachment.store_op = vk::AttachmentStoreOp::STORE;
        color_attachment.stencil_load_op = vk::AttachmentLoadOp::DONT_CARE;
        color_attachment.stencil_store_op = vk::AttachmentStoreOp::DONT_CARE;
        color_attachment.initial_layout = vk::ImageLayout::UNDEFINED;
        color_attachment.final_layout = vk::ImageLayout::PRESENT_SRC_KHR;

        let mut color_attachment_ref = vk::AttachmentReference::default();
        color_attachment_ref.attachment = 0;
        color_attachment_ref.layout = vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL;

        let mut subpass = vk::SubpassDescription::default();
        subpass.color_attachment_count = 1;
        subpass.p_color_attachments = &color_attachment_ref;

        let mut dependency = vk::SubpassDependency::default();
        dependency.src_subpass = vk::SUBPASS_EXTERNAL;
        dependency.dst_subpass = 0;
        dependency.src_stage_mask = vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT;
        dependency.src_access_mask = vk::AccessFlags::empty();
        dependency.dst_stage_mask = vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT;
        dependency.dst_access_mask = vk::AccessFlags::COLOR_ATTACHMENT_WRITE;

        let mut render_pass_info = vk::RenderPassCreateInfo::default();
        render_pass_info.s_type = vk::StructureType::RENDER_PASS_CREATE_INFO;
        render_pass_info.attachment_count = 1;
        render_pass_info.p_attachments = &color_attachment;
        render_pass_info.subpass_count = 1;
        render_pass_info.p_subpasses = &subpass;
        render_pass_info.dependency_count = 1;
        render_pass_info.p_dependencies = &dependency;

        self.render_pass = unsafe { 
            self.device.as_mut().unwrap().create_render_pass(&render_pass_info, None).unwrap()
        };
        if debug::V_PRINT_START_INFO { println!("Created render pass!"); }
    }
    fn create_graphics_pipeline(&mut self) {
        let vert_shader_code = fs::read("shaders/vert.spv").unwrap();
        let frag_shader_code = fs::read("shaders/frag.spv").unwrap();

        let vert_shader_module = self.create_shader_module(vert_shader_code);
        let frag_shader_module = self.create_shader_module(frag_shader_code);

        let vert_entry_point = CString::new("main").unwrap();
        let frag_entry_point = CString::new("main").unwrap();

        let vert_shader_stage_info = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert_shader_module)
            .name(&vert_entry_point);

        let frag_shader_stage_info = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag_shader_module)
            .name(&frag_entry_point);

        let shader_stages = [vert_shader_stage_info, frag_shader_stage_info];

        let dynamic_states = [
            vk::DynamicState::VIEWPORT,
            vk::DynamicState::SCISSOR 
        ].to_vec();

        let dynamic_state = vk::PipelineDynamicStateCreateInfo::default()
            .dynamic_states(&dynamic_states);
        //let vertex_attributes = Vertex::get_attribute_descriptions();
        // let instance_attributes = InstanceData::get_attribute_descriptions();
        let attribute_descriptions = 
            Vertex::get_attribute_descriptions();
        let binding_descriptions = [
            Vertex::get_binding_description()
        ];
        // for item in vertex_attributes {
        //     attribute_descriptions.push(item);
        // }
        // for item in instance_attributes {
        //     attribute_descriptions.push(item);
        // }
        // let binding_descriptions = [
        //     Vertex::get_binding_description(),
        //     //InstanceData::get_binding_description()
        // ];
        let vertex_input_info = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_attribute_descriptions(&attribute_descriptions)
            .vertex_binding_descriptions(&binding_descriptions);

        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
            .primitive_restart_enable(false);

        let viewport_state = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let rasterizer = vk::PipelineRasterizationStateCreateInfo::default()
            .depth_clamp_enable(false)
            .rasterizer_discard_enable(false)
            .polygon_mode(vk::PolygonMode::FILL)
            .line_width(1.0f32)
            .cull_mode(vk::CullModeFlags::BACK)
            .front_face(vk::FrontFace::CLOCKWISE)
            .depth_bias_enable(false);
        let multisampling = vk::PipelineMultisampleStateCreateInfo::default()
            .sample_shading_enable(true)
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);

        let color_blend_attachment = vk::PipelineColorBlendAttachmentState::default()
            .color_write_mask(vk::ColorComponentFlags::RGBA)
            .blend_enable(true)
            .src_color_blend_factor(BlendFactor::SRC_ALPHA)
            .dst_color_blend_factor(BlendFactor::ONE_MINUS_SRC_ALPHA)
            .dst_alpha_blend_factor(BlendFactor::SRC_ALPHA)
            .src_alpha_blend_factor(BlendFactor::ONE_MINUS_SRC_ALPHA);
        let cba_arr = [color_blend_attachment];
        let color_blending = vk::PipelineColorBlendStateCreateInfo::default()
            .logic_op_enable(false)
            //.logic_op(vk::LogicOp::COPY)
            .attachments(&cba_arr)
            .blend_constants([0.0, 0.0, 0.0, 0.0]);
        let push_constant_range = vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX)
            .offset(0)
            .size(size_of::<PushConstants>() as u32);
        let ranges = [push_constant_range];

        let layouts = [self.descriptor_set_layout];
        let pipeline_layout_info = vk::PipelineLayoutCreateInfo::default()
            .set_layouts(&layouts)
            .push_constant_ranges(&ranges);
        
        self.pipeline_layout = unsafe {
            self.device.as_mut().unwrap()
            .create_pipeline_layout(&pipeline_layout_info, None).unwrap()
        };

        let pipeline_info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&shader_stages)
            .vertex_input_state(&vertex_input_info)
            .input_assembly_state(&input_assembly)
            .viewport_state(&viewport_state)
            .rasterization_state(&rasterizer)
            .multisample_state(&multisampling)
            .color_blend_state(&color_blending)
            .dynamic_state(&dynamic_state)
            .layout(self.pipeline_layout)
            .render_pass(self.render_pass);

        self.pipelines = unsafe { 
            self.device.as_mut().unwrap().create_graphics_pipelines(
                vk::PipelineCache::null(), 
                &[pipeline_info; 1], 
                None).expect("Failed to create graphics pipeline!")
        };

        if debug::V_PRINT_START_INFO { println!("Created graphics pipeline!"); }
        unsafe {
            self.device.as_mut().unwrap().destroy_shader_module(vert_shader_module, None);
            self.device.as_mut().unwrap().destroy_shader_module(frag_shader_module, None);
        }
    }
    fn create_shader_module(&mut self, code: Vec<u8>) -> ShaderModule {
        let mut create_info = vk::ShaderModuleCreateInfo::default();
        create_info.s_type = vk::StructureType::SHADER_MODULE_CREATE_INFO;
        create_info.p_code = code.as_ptr() as *const u32;
        create_info.code_size = code.len();
        let shader_module = unsafe { 
            self.device.as_mut().unwrap().create_shader_module(&create_info, None).unwrap()
        };
        shader_module
    }
    fn create_framebuffers(&mut self) {
        self.swapchain_framebuffers.clear();
        for i in 0..self.swapchain_image_views.len() {
            let attachments = [self.swapchain_image_views[i]];

            let framebuffer_info = vk::FramebufferCreateInfo::default()
                .attachments(&attachments)
                .render_pass(self.render_pass)
                .width(self.swapchain_extent.width)
                .height(self.swapchain_extent.height)
                .layers(1);

            let framebuffer = unsafe { 
                self.device.as_mut().unwrap()
                    .create_framebuffer(&framebuffer_info, None).unwrap()
            };
            self.swapchain_framebuffers.push(framebuffer);
        }
        if debug::V_PRINT_START_INFO { println!("Created framebuffers!"); }
    }
    fn create_command_pool(&mut self) {
        let mut pool_info: vk::CommandPoolCreateInfo<'_> = vk::CommandPoolCreateInfo::default();
        pool_info.s_type = vk::StructureType::COMMAND_POOL_CREATE_INFO;
        pool_info.flags = vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER;
        pool_info.queue_family_index = self.queue_family_indices.graphics_family.unwrap();

        self.command_pool = unsafe {
            self.device.as_mut().unwrap().create_command_pool(&pool_info, None).unwrap()
        };
        if debug::V_PRINT_START_INFO { println!("Created command pool!"); }
    }
    fn create_command_buffers(&mut self) {
        self.command_buffers.clear();

        let alloc_info = vk::CommandBufferAllocateInfo::default()
            .command_pool(self.command_pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(self.max_image_count);

        self.command_buffers = unsafe {
            self.device.as_mut().unwrap().allocate_command_buffers(&alloc_info).unwrap()
        };
        if debug::V_PRINT_START_INFO { println!("Created command buffers!"); }
    }
    fn record_command_buffer(&mut self, command_buffer: vk::CommandBuffer, image_index: usize) {
        let begin_info = vk::CommandBufferBeginInfo::default();

        unsafe {
            self.device.as_mut().unwrap().begin_command_buffer(command_buffer, &begin_info).expect("Didn't do cmd buffer")
        };
        let clear_values = [vk::ClearValue {
            color: vk::ClearColorValue { float32: [0.0, 0.0, 0.0, 1.0] },
        }];
        let render_pass_info = vk::RenderPassBeginInfo::default()
            .render_pass(self.render_pass)
            .framebuffer(self.swapchain_framebuffers[image_index])
            .render_area(vk::Rect2D::default()
                .extent(self.swapchain_extent)
                .offset(vk::Offset2D::default()))
            .clear_values(&clear_values);
        unsafe {self.device.as_mut().unwrap().cmd_begin_render_pass(
            command_buffer,
            &render_pass_info,
            vk::SubpassContents::INLINE
        )};
        unsafe {self.device.as_mut().unwrap().cmd_bind_pipeline(
            command_buffer, 
            vk::PipelineBindPoint::GRAPHICS,
            self.pipelines[0]
        )};
        let viewport = vk::Viewport::default()
            .x(0.0)
            .y(0.0)
            .width(self.swapchain_extent.width as f32)
            .height(self.swapchain_extent.height as f32)
            .min_depth(0.0)
            .max_depth(1.0);

        let viewports = [viewport];
        unsafe {self.device.as_mut().unwrap().cmd_set_viewport(
            command_buffer, 
            0,
            &viewports
        )};

        let scissor = vk::Rect2D::default()
            .offset(vk::Offset2D::default()
                .x(0)
                .y(0))
            .extent(self.swapchain_extent);
        let scissors = [scissor];
        unsafe {self.device.as_mut().unwrap().cmd_set_scissor(
            command_buffer, 
            0,
            &scissors
        )};
        let vertex_buffers = [self.vertex_buffer];
        let offsets = [0];
        unsafe { 
            self.device.as_mut().unwrap().cmd_bind_vertex_buffers(
                command_buffer, 
                0, 
                &vertex_buffers, 
                &offsets);
        };
        unsafe { 
            self.device.as_mut().unwrap().cmd_bind_index_buffer(
                command_buffer, 
                self.index_buffer, 
                0, 
                vk::IndexType::UINT16);
        };

        let sets = [self.descriptor_sets[self.current_frame]];
        unsafe {
            self.device.as_mut().unwrap().cmd_bind_descriptor_sets(
                command_buffer, 
                vk::PipelineBindPoint::GRAPHICS, 
                self.pipeline_layout, 
                0, 
                &sets, 
                &[]);
        };
        // START OF DRAW LOOP
        let objects: Vec<_> = {
            let guard = self.read_game_objects.as_ref().unwrap().read().unwrap();
            guard.values().map(|obj| {
                (
                    obj.state.texture.clone(),
                    obj.state.prev_position,
                    obj.state.position,
                    obj.state.prev_rotation,
                    obj.state.rotation,
                )
            }).collect()
        };
        let a_draw = {
            self.alpha_draw.lock().unwrap().clone()
        };
        for (tex, p_pos, position, p_ros, rotation) in objects {
            let index = self.try_get_texture(tex);
            // println!("{} at {}", index, position);
            
            Self::draw_image(
                self.device.as_mut().unwrap(), 
                &self.pipeline_layout, 
                command_buffer, 
                self.indices.len() as u32, 
                index, 
                p_pos.lerp(position, a_draw),
                p_ros.lerp(rotation, a_draw),
            );
        }
        // END OF DRAW LOOP
        unsafe {
            self.device.as_mut().unwrap()
                .cmd_end_render_pass(command_buffer);
            self.device.as_mut().unwrap()
                .end_command_buffer(command_buffer).expect("Failed to record command buffer!")
        }
    }
    fn create_sync_objects(&mut self) {
        self.image_available_semaphores.clear();
        self.render_finished_semaphores.clear();
        self.in_flight_fences.clear();

        let semaphore_info = vk::SemaphoreCreateInfo::default();
        
        let fence_info = vk::FenceCreateInfo::default()
            .flags(vk::FenceCreateFlags::SIGNALED);
        for _ in 0..self.max_image_count {
            self.image_available_semaphores.push(unsafe {
                self.device.as_mut().unwrap().create_semaphore(
                    &semaphore_info, 
                    None).unwrap()
            });
            self.render_finished_semaphores.push(unsafe {
                self.device.as_mut().unwrap().create_semaphore(
                    &semaphore_info, 
                    None).unwrap()
            });
            self.in_flight_fences.push(unsafe {
                self.device.as_mut().unwrap().create_fence(
                    &fence_info, 
                    None).unwrap()
            });
        }
        if debug::V_PRINT_START_INFO { println!("Created sync objects!"); }
    }
    pub fn draw_frame(&mut self) {
        let fences = [self.in_flight_fences[self.current_frame]];
        unsafe {
            self.device.as_mut().unwrap()
            .wait_for_fences(&fences, true, u64::MAX).unwrap()
        };
        unsafe {
            self.device.as_mut().unwrap()
            .reset_fences(&fences).unwrap()
        };

        let (image_index, swapchain_suboptimal) = unsafe {self.swapchain_device.as_mut().unwrap()
            .acquire_next_image(
                self.swapchain,
                u64::MAX,
                self.image_available_semaphores[self.current_frame],
                vk::Fence::null()
        )}.unwrap();

        if swapchain_suboptimal {
            eprintln!("SUBOPTIMAL SWAPCHAIN, this shouldn't ever happen");
            // self.recreate_swap_chain(self.window.as_ref().unwrap().outer_size());
        }
        unsafe {
            self.device.as_mut().unwrap()
                .reset_command_buffer(self.command_buffers[self.current_frame],
                    vk::CommandBufferResetFlags::empty()).unwrap()
        };
        self.update_descriptor_sets();
        self.update_uniform_buffer(self.current_frame as u32);
        self.record_command_buffer(self.command_buffers[self.current_frame], image_index as usize);

        let wait_semaphores = [self.image_available_semaphores[self.current_frame]];
        let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
        let cmd_buffers= [self.command_buffers[self.current_frame]];
        let signal_semaphores = [self.render_finished_semaphores[self.current_frame]];

        let submit_info = vk::SubmitInfo::default()
            .wait_semaphores(&wait_semaphores)
            .wait_dst_stage_mask(&wait_stages)
            .command_buffers(&cmd_buffers)
            .signal_semaphores(&signal_semaphores);

        let submits = [submit_info];

        unsafe { self.device.as_mut().unwrap().queue_submit(
            self.graphics_queue, 
            &submits, 
            fences[0]).unwrap();
        };
        let swapchains = [self.swapchain];
        let image_indices = [image_index];
        let present_info = vk::PresentInfoKHR::default()
            .wait_semaphores(&signal_semaphores)
            .swapchains(&swapchains)
            .image_indices(&image_indices);

        let result = unsafe {
            self.swapchain_device.as_mut().unwrap()
                .queue_present(self.present_queue, &present_info)
        };
        match result {
            Ok(suboptimal) => {
                if suboptimal {
                    self.recreate_swap_chain(
                        (self.swapchain_extent.width, self.swapchain_extent.height)
                    );
                }
            }
            Err(_) => {
                self.recreate_swap_chain(
                    (self.swapchain_extent.width, self.swapchain_extent.height)
                );
            }
        }

        self.current_frame = (self.current_frame + 1) % self.max_image_count as usize;
    }
    pub fn recreate_swap_chain(&mut self, new_size: (u32, u32)) {
        //println!("STARTING RECREATE");
        unsafe {
            self.device.as_mut().unwrap().device_wait_idle().unwrap()
        }

        self.cleanup_swapchain();

        self.create_swap_chain(new_size);
        self.create_image_views();
        self.create_framebuffers();

        //println!("Recreated swapchain!");

    }
    fn cleanup_swapchain(&mut self) {
        self.destroy_swapchain();

        self.swapchain_framebuffers.clear();
        self.swapchain_image_views.clear();
        self.swapchain_images.clear();
    }
    fn destroy_swapchain(&mut self) {
        unsafe {    
            for &framebuffer in &self.swapchain_framebuffers {
                if !framebuffer.is_null() {
                    self.device.as_mut().unwrap().destroy_framebuffer(framebuffer, None);
                }
            }
            for &image_view in &self.swapchain_image_views {
                if !image_view.is_null() {
                    self.device.as_mut().unwrap().destroy_image_view(image_view, None);
                }
            }
            if self.swapchain_device.is_some() && !self.swapchain_device.as_ref().unwrap().device().is_null() {
                self.swapchain_device.as_mut().unwrap().destroy_swapchain(self.swapchain, None);
            }
        }
    }
    fn create_index_buffer(&mut self) {
        let buffer_size = (size_of_val(&self.indices[0]) as u64) * self.indices.len() as u64;

        let (staging_buffer, staging_buffer_memory) = self.create_buffer(
            buffer_size, 
            vk::BufferUsageFlags::TRANSFER_SRC, 
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT);
        // MAP DATA HERE
        let data = unsafe {
            self.device.as_mut().unwrap().map_memory(
                staging_buffer_memory, 
                0, 
                buffer_size, 
                vk::MemoryMapFlags::empty()
            ).unwrap()
        };
            // MEMORY COPY HERE
            unsafe { std::ptr::copy_nonoverlapping(
                self.indices.as_ptr() as *const c_void,
                data, 
                buffer_size as usize)
            };
        // UNMAP DATA HERE
        unsafe {
            self.device.as_mut().unwrap().unmap_memory(staging_buffer_memory);
        };

        (self.index_buffer, self.index_buffer_memory) = self.create_buffer(
            buffer_size, 
            vk::BufferUsageFlags::TRANSFER_DST | 
            vk::BufferUsageFlags::INDEX_BUFFER, 
            vk::MemoryPropertyFlags::DEVICE_LOCAL);

        self.copy_buffer(staging_buffer, self.index_buffer, buffer_size);
        
        unsafe {
            self.device.as_mut().unwrap().destroy_buffer(staging_buffer, None);
            self.device.as_mut().unwrap().free_memory(staging_buffer_memory, None);
        };
    }
    pub fn clean(&mut self) {
        unsafe {
            self.device.as_mut().unwrap().device_wait_idle().unwrap();
            
            self.cleanup_swapchain();

            self.device.as_mut().unwrap().destroy_sampler(self.texture_sampler, None);

            self.free_all_textures();

            for i in 0..self.max_image_count {
                self.device.as_mut().unwrap().destroy_buffer(
                    self.uniform_buffers[i as usize], None);
                self.device.as_mut().unwrap().free_memory(
                    self.uniform_buffers_memory[i as usize], None);
            }

            self.device.as_mut().unwrap().destroy_descriptor_pool(self.descriptor_pool, None);

            self.device.as_mut().unwrap().destroy_descriptor_set_layout(
                self.descriptor_set_layout, None);

            self.device.as_mut().unwrap().destroy_buffer(self.vertex_buffer, None);
            self.device.as_mut().unwrap().free_memory(self.vertex_buffer_memory, None);

            self.device.as_mut().unwrap().destroy_buffer(self.index_buffer, None);
            self.device.as_mut().unwrap().free_memory(self.index_buffer_memory, None);

            for i in 0..self.max_image_count as usize {
                self.device.as_mut().unwrap().destroy_semaphore(
                    self.image_available_semaphores[i], None);
                self.device.as_mut().unwrap().destroy_semaphore(
                    self.render_finished_semaphores[i], None);
                self.device.as_mut().unwrap().destroy_fence(
                    self.in_flight_fences[i], None);
            }
            self.image_available_semaphores.clear();
            self.render_finished_semaphores.clear();
            self.in_flight_fences.clear();

            self.device.as_mut().unwrap().destroy_command_pool(self.command_pool, None);

            for &pipeline in &self.pipelines {
                self.device.as_mut().unwrap().destroy_pipeline(pipeline, None);
            }
            self.device.as_mut().unwrap().destroy_pipeline_layout(self.pipeline_layout, None);

            self.device.as_mut().unwrap().destroy_render_pass(self.render_pass, None);

            self.device.as_mut().unwrap().destroy_device(None);
            
            self.surface_loader.as_mut().unwrap().destroy_surface(
                self.surface, None);

            self.instance.as_mut().unwrap().destroy_instance(None);
        }
        if debug::V_PRINT_END { println!("Cleaned up all objects!"); }
    }
    fn create_vertex_buffer(&mut self) {
        let buffer_size = (size_of_val(&self.vertices[0]) as u64) * self.vertices.len() as u64;

        let (staging_buffer, staging_buffer_memory) = self.create_buffer(
            buffer_size, 
            vk::BufferUsageFlags::TRANSFER_SRC, 
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT);
        // MAP DATA HERE
        let data = unsafe {
            self.device.as_mut().unwrap().map_memory(
                staging_buffer_memory, 
                0, 
                buffer_size, 
                vk::MemoryMapFlags::empty()
            ).unwrap()
        };
            // MEMORY COPY HERE
            unsafe { std::ptr::copy_nonoverlapping(
                self.vertices.as_ptr() as *const c_void,
                data, 
                buffer_size as usize)
            };
        // UNMAP DATA HERE
        unsafe {
            self.device.as_mut().unwrap().unmap_memory(staging_buffer_memory);
        };

        (self.vertex_buffer, self.vertex_buffer_memory) = self.create_buffer(
            buffer_size, 
            vk::BufferUsageFlags::TRANSFER_DST | 
            vk::BufferUsageFlags::VERTEX_BUFFER, 
            vk::MemoryPropertyFlags::DEVICE_LOCAL);

        self.copy_buffer(staging_buffer, self.vertex_buffer, buffer_size);
        
        unsafe {
            self.device.as_mut().unwrap().destroy_buffer(staging_buffer, None);
            self.device.as_mut().unwrap().free_memory(staging_buffer_memory, None);
        };
        

    }
    pub fn create_buffer(&mut self, 
            size: vk::DeviceSize, 
            usage: vk::BufferUsageFlags, 
            properties: vk::MemoryPropertyFlags) -> (vk::Buffer, vk::DeviceMemory) {

        let buffer_info = vk::BufferCreateInfo::default()
            .size(size)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        
        let buffer = unsafe {
            self.device.as_mut().unwrap().create_buffer(&buffer_info, None).unwrap()
        };
        let mem_requirements = unsafe { 
            self.device.as_mut().unwrap().get_buffer_memory_requirements(buffer) 
        };
        let alloc_info = vk::MemoryAllocateInfo::default()
            .allocation_size(mem_requirements.size)
            .memory_type_index(self.find_memory_type(
                mem_requirements.memory_type_bits, 
                properties));

        let buffer_memory = unsafe {
            self.device.as_mut().unwrap().allocate_memory(&alloc_info, None).unwrap()
        };
        unsafe { self.device.as_mut().unwrap().bind_buffer_memory(
            buffer, 
            buffer_memory, 
            0).unwrap()
        };
        return (buffer, buffer_memory);
    }
    pub fn copy_buffer(&mut self, src_buffer: vk::Buffer, dst_buffer: vk::Buffer, size: vk::DeviceSize) {
        let command_buffer = self.begin_single_time_commands();
        let copy_region = [vk::BufferCopy::default()
            .src_offset(0)
            .dst_offset(0)
            .size(size)];
        unsafe {
            self.device.as_mut().unwrap().cmd_copy_buffer(
                command_buffer, 
                src_buffer, 
                dst_buffer, 
                &copy_region);
        };
        self.end_single_time_commands(command_buffer);

    }
    fn find_memory_type(&mut self, type_filter: u32, properties: vk::MemoryPropertyFlags) -> u32 {
        let mem_properties =  unsafe {
            self.instance.as_mut().unwrap().get_physical_device_memory_properties(
                self.physical_device)
        };
        for i in 0..mem_properties.memory_type_count {
            let mem_type = mem_properties.memory_types[i as usize];
            if  type_filter & (1 << i) != 0  &&
                mem_type.property_flags.contains(properties) {
                    return i;
            }
        }

        panic!("Failed to find a suitable memory type!");
    }
    fn create_descriptor_set_layout(&mut self) {
        let ubo_layout_binding = vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::VERTEX);
        let texture_layout_binding = vk::DescriptorSetLayoutBinding::default()
            .binding(1)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .descriptor_count(MAX_TEXTURE_COUNT)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT);
        let arr = [
            vk::DescriptorBindingFlags::PARTIALLY_BOUND,
            vk::DescriptorBindingFlags::VARIABLE_DESCRIPTOR_COUNT
        ];
        let mut binding_flags = vk::DescriptorSetLayoutBindingFlagsCreateInfo::default()
            .binding_flags(&arr);
        // ADD FLAGS FOR VARIABLE DESCRIPTOR COUNT AND PARTIALLY BOUND
        let bindings = [ubo_layout_binding, texture_layout_binding];
        let layout_info= vk::DescriptorSetLayoutCreateInfo::default()
            .bindings(&bindings)
            .push_next(&mut binding_flags);
        self.descriptor_set_layout = unsafe {
            self.device.as_mut().unwrap().create_descriptor_set_layout(
                &layout_info, 
                None).unwrap()
        };
            
    }
    fn create_uniform_buffers(&mut self) {
        let buffer_size = size_of::<UniformBufferObject>();

        self.uniform_buffers.clear();
        self.uniform_buffers_memory.clear();
        self.uniform_buffers_mapped.clear();
        self.uniform_buffers_mapped.clear();
        self.uniform_buffers_mapped.resize(
            self.max_image_count as usize, 
            std::ptr::null_mut());

        for i in 0..self.max_image_count {
            let (temp_buffer, temp_buffer_memory) = self.create_buffer(
                buffer_size as u64, 
                vk::BufferUsageFlags::UNIFORM_BUFFER,
                vk::MemoryPropertyFlags::HOST_VISIBLE |
                vk::MemoryPropertyFlags::HOST_COHERENT);
            self.uniform_buffers.push(temp_buffer);
            self.uniform_buffers_memory.push(temp_buffer_memory);

            self.uniform_buffers_mapped[i as usize] = unsafe { self.device.as_mut().unwrap().map_memory(
                self.uniform_buffers_memory[i as usize], 
                0, 
                buffer_size as u64, 
                vk::MemoryMapFlags::empty()).unwrap()
            };
        }
        if debug::V_PRINT_START_INFO { println!("Created uniform buffer!"); }
    }
    fn create_descriptor_pool(&mut self) {
        let ubo_pool_size = vk::DescriptorPoolSize::default()
            .descriptor_count(self.max_image_count)
            .ty(vk::DescriptorType::UNIFORM_BUFFER);
        let texture_pool_size = vk::DescriptorPoolSize::default()
            .descriptor_count(MAX_TEXTURE_COUNT * self.max_image_count)
            .ty(vk::DescriptorType::COMBINED_IMAGE_SAMPLER);
        let pool_sizes = [ubo_pool_size, texture_pool_size];
        let pool_info = vk::DescriptorPoolCreateInfo::default()
            .pool_sizes(&pool_sizes)
            .max_sets(self.max_image_count)
            .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET |
                vk::DescriptorPoolCreateFlags::UPDATE_AFTER_BIND);
        self.descriptor_pool = unsafe {
            self.device.as_mut().unwrap().create_descriptor_pool(
                &pool_info, 
                None).unwrap()
        };

    }
    fn create_descriptor_sets(&mut self) {
        let set_layouts = 
            vec![self.descriptor_set_layout; self.max_image_count as usize];

        let var_descriptor_count = vec![MAX_TEXTURE_COUNT as u32; self.max_image_count as usize];
        let mut variable_count_info = vk::DescriptorSetVariableDescriptorCountAllocateInfo::default()
            .descriptor_counts(&var_descriptor_count);

        let alloc_info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(self.descriptor_pool)
            .set_layouts(&set_layouts)
            .push_next(&mut variable_count_info);
        self.descriptor_sets = unsafe {
            self.device.as_mut().unwrap().allocate_descriptor_sets(&alloc_info).unwrap()
        };
        if debug::V_PRINT_DESCRIPTOR_SETS { println!("Allocated descriptor sets!"); }
        self.update_descriptor_sets();
    }
    pub fn update_descriptor_sets(&mut self) {
        if !self.damaged_descriptor_sets {
            return;
        }
        self.damaged_descriptor_sets = false;
        for i in 0..self.max_image_count {
            let buffer_info = vk::DescriptorBufferInfo::default()
                .buffer(self.uniform_buffers[i as usize])
                .offset(0)
                .range(size_of::<UniformBufferObject>() as u64);

            let mut image_infos: Vec<DescriptorImageInfo> = Vec::new();
            for texture in self.textures.values() {
                let image_info = vk::DescriptorImageInfo::default()
                    .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                    .image_view(texture.image_view)
                    .sampler(self.texture_sampler);
                image_infos.push(image_info);
            }
            let buffer_infos = [buffer_info];
            let dst_set = self.descriptor_sets[i as usize];
            let buffer_write= vk::WriteDescriptorSet::default()
                .dst_set(dst_set)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
                .descriptor_count(1)
                .buffer_info(&buffer_infos);
            let mut descriptor_writes = vec![buffer_write];
            if !image_infos.is_empty() {
                let texture_write = vk::WriteDescriptorSet::default()
                    .dst_set(dst_set)
                    .dst_binding(1)
                    .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                    .descriptor_count(image_infos.len() as u32)
                    .image_info(&image_infos);
                descriptor_writes.push(texture_write);
            }
            let d_copies: [vk::CopyDescriptorSet<'_>; 0] = [];

            unsafe {
                self.device.as_mut().unwrap().update_descriptor_sets(
                    &descriptor_writes,
                    &d_copies)
            };
        }
        if debug::V_PRINT_DESCRIPTOR_SETS { println!("Updated descriptor sets!"); }
    }
    fn update_uniform_buffer(&mut self, current_image: u32) {
        unsafe {
            let view = glam::Mat4::from_scale_rotation_translation(
                Vec3::new(1.0, 1.0, 1.0), 
                Quat::IDENTITY, 
                Vec3::new(0.0, 0.0,-500.0));
            // let size = self.window.as_ref().unwrap().inner_size();
            // let proj = glam::Mat4::orthographic_lh(
            //     0.0, 
            //     self.swapchain_extent.width as f32, 
            //     0.0, 
            //     self.swapchain_extent.height as f32, 
            //     0.0, 
            //     1.0);
            let proj = glam::Mat4::perspective_infinite_rh(
                90.0, 
                1.0, 
                0.0);
            let ubo = UniformBufferObject { 
                view,
                proj};

            std::ptr::copy_nonoverlapping(
                &ubo as *const UniformBufferObject as *const c_void,
                self.uniform_buffers_mapped[current_image as usize],
                std::mem::size_of::<UniformBufferObject>(),
            );
        }
    }
    pub fn create_image(&mut self,
            width: u32,
            height: u32,
            format: vk::Format, 
            tiling: vk::ImageTiling,
            usage: vk::ImageUsageFlags,
            properties: vk::MemoryPropertyFlags) -> (vk::Image, vk::DeviceMemory) {
        let image_info = vk::ImageCreateInfo::default()
            .image_type(ImageType::TYPE_2D)
            .extent(Extent3D::default()
                .width(width)
                .height(height)
                .depth(1))
            .mip_levels(1)
            .array_layers(1)
            .format(format)
            .tiling(tiling)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .samples(vk::SampleCountFlags::TYPE_1);
        let vk_image = unsafe {
            self.device.as_mut().unwrap().create_image(
                &image_info, 
                None).unwrap()
        };
        let mem_requirements = unsafe {
            self.device.as_mut().unwrap().get_image_memory_requirements(vk_image)
        };
        let alloc_info = vk::MemoryAllocateInfo::default()
            .allocation_size(mem_requirements.size)
            .memory_type_index(self.find_memory_type(
                mem_requirements.memory_type_bits, 
                properties));
        let vk_image_memory = unsafe {
            self.device.as_mut().unwrap().allocate_memory(
                &alloc_info, None).unwrap()
        };
        unsafe {
            self.device.as_mut().unwrap().bind_image_memory(
                vk_image, 
                vk_image_memory, 
                0).unwrap()
        };
        (vk_image, vk_image_memory)
    }
    fn begin_single_time_commands(&mut self) -> vk::CommandBuffer {
        let alloc_info = vk::CommandBufferAllocateInfo::default()
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_pool(self.command_pool)
            .command_buffer_count(1);
        let command_buffer = unsafe {
            self.device.as_mut().unwrap().allocate_command_buffers(&alloc_info).unwrap()
        }[0];
        let begin_info = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

        unsafe {
            self.device.as_mut().unwrap().begin_command_buffer(command_buffer, &begin_info).unwrap()
        };
        command_buffer
    }
    fn end_single_time_commands(&mut self, command_buffer: vk::CommandBuffer) {
        unsafe {
            self.device.as_mut().unwrap().end_command_buffer(command_buffer).unwrap()
        };
        let command_buffers = [command_buffer];
        let submit_info = vk::SubmitInfo::default()
            .command_buffers(&command_buffers);
        let submits = [submit_info];
        unsafe {
            self.device.as_mut().unwrap().queue_submit(
                self.graphics_queue, 
                &submits, 
                vk::Fence::null()).unwrap();
            self.device.as_mut().unwrap().queue_wait_idle(
                self.graphics_queue).unwrap();
            self.device.as_mut().unwrap().free_command_buffers(
                self.command_pool,
                &command_buffers);
        }
    }
    pub fn transition_image_layout(&mut self, 
        image: vk::Image, 
        _format: vk::Format, 
        old_layout: vk::ImageLayout,
        new_layout: vk::ImageLayout) {
        
        let command_buffer = self.begin_single_time_commands();

        let mut barrier = vk::ImageMemoryBarrier::default()
            .old_layout(old_layout)
            .new_layout(new_layout)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(image)
            .subresource_range(vk::ImageSubresourceRange::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .base_mip_level(0)
                .level_count(1)
                .base_array_layer(0)
                .layer_count(1))
            .src_access_mask(vk::AccessFlags::empty())
            .dst_access_mask(vk::AccessFlags::empty());

        let source_stage: vk::PipelineStageFlags;
        let destnation_stage: vk::PipelineStageFlags;
        if old_layout == vk::ImageLayout::UNDEFINED && 
                new_layout == vk::ImageLayout::TRANSFER_DST_OPTIMAL {
            barrier.src_access_mask = vk::AccessFlags::empty();
            barrier.dst_access_mask = vk::AccessFlags::TRANSFER_WRITE;

            source_stage = vk::PipelineStageFlags::TOP_OF_PIPE;
            destnation_stage = vk::PipelineStageFlags::TRANSFER;
        } else if old_layout == vk::ImageLayout::TRANSFER_DST_OPTIMAL &&
                new_layout == vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL {
            barrier.src_access_mask = vk::AccessFlags::TRANSFER_WRITE;
            barrier.dst_access_mask = vk::AccessFlags::SHADER_READ;

            source_stage = vk::PipelineStageFlags::TRANSFER;
            destnation_stage = vk::PipelineStageFlags::FRAGMENT_SHADER;
        } else {
            panic!("Unsupported layout transition!");
        }

        let barriers = [barrier];
        let empty_mem_bar: [vk::MemoryBarrier<'_>; 0] = [];
        let empty_buf_mem_bar: [vk::BufferMemoryBarrier<'_>; 0] = [];
        unsafe {
            self.device.as_mut().unwrap().cmd_pipeline_barrier(
                command_buffer, 
                source_stage, 
                destnation_stage, 
                vk::DependencyFlags::empty(), 
                &empty_mem_bar, 
                &empty_buf_mem_bar, 
                &barriers);
        };

        self.end_single_time_commands(command_buffer);
    }
    pub fn copy_buffer_to_image(&mut self, buffer: vk::Buffer, image: vk::Image, width: u32, height: u32) {
        let command_buffer = self.begin_single_time_commands();

        let region = vk::BufferImageCopy::default()
            .buffer_offset(0)
            .buffer_row_length(0)
            .buffer_image_height(0)
            .image_subresource(vk::ImageSubresourceLayers::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .mip_level(0)
                .base_array_layer(0)
                .layer_count(1))
            .image_offset(vk::Offset3D::default()
                .x(0).y(0).z(0))
            .image_extent(vk::Extent3D::default()
                .width(width)
                .height(height)
                .depth(1));
        let regions = [region];
        unsafe {
            self.device.as_mut().unwrap().cmd_copy_buffer_to_image(
                command_buffer, 
                buffer,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &regions);
        };

        self.end_single_time_commands(command_buffer);
    }
    pub fn create_image_view(&mut self, image: vk::Image, format: vk::Format) -> vk::ImageView {
        let view_info = vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(format)
            .subresource_range(vk::ImageSubresourceRange::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .base_mip_level(0)
                .level_count(1)
                .base_array_layer(0)
                .layer_count(1));
        unsafe {
            self.device.as_mut().unwrap().create_image_view(&view_info, None).unwrap()
        }
    }
    fn create_texture_sampler(&mut self) {
        let properties = unsafe {
            self.instance.as_mut().unwrap().get_physical_device_properties(self.physical_device)
        };
        let sampler_info = vk::SamplerCreateInfo::default()
            .mag_filter(vk::Filter::LINEAR)
            .min_filter(vk::Filter::LINEAR)
            .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_BORDER)
            .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_BORDER)
            .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_BORDER)
            .anisotropy_enable(true)
            .max_anisotropy(properties.limits.max_sampler_anisotropy)
            .border_color(vk::BorderColor::INT_OPAQUE_BLACK)
            .unnormalized_coordinates(false)
            .compare_enable(false)
            .compare_op(vk::CompareOp::ALWAYS)
            .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
            .mip_lod_bias(0.0f32)
            .max_lod(0.0f32);

        self.texture_sampler = unsafe {
            self.device.as_mut().unwrap().create_sampler(&sampler_info, None).unwrap()
        };
    }
    // pub fn _draw_texture(
    //         &mut self, 
    //         command_buffer: vk::CommandBuffer, 
    //         tex_index: u32, 
    //         position: glam::Vec3) -> (PushConstants, *const u8) {
    //     let mut constant = PushConstants::new(
    //         tex_index, 
    //         position,
    //         Vec2::new(500.0, 500.0),
    //         Quat::IDENTITY
    //     );
    //     let ptr = std::ptr::addr_of!(constant) as *const u8;
    //     constant.bind(
    //         self.device.as_mut().unwrap(), 
    //         command_buffer, 
    //         &self.pipeline_layout, 
    //         ptr);
    //     unsafe {self.device.as_mut().unwrap().cmd_draw_indexed(
    //         command_buffer,
    //         self.indices.len() as u32, 
    //         1, 
    //         0, 0, 0
    //     )};
    //     return (constant, ptr);
    // }
    pub fn draw_image(
            device: &ash::Device,
            pipeline_layout: &PipelineLayout,
            command_buffer: vk::CommandBuffer, 
            indices_length: u32,
            tex_index: u32, 
            position: glam::Vec3,
            rotation: glam::Quat
        ) -> (PushConstants, *const u8) {
        let mut constant = PushConstants::new(
            tex_index, 
            position,
            Vec3::new(500.0, 500.0, 1.0),
            rotation
        );
        let ptr = std::ptr::addr_of!(constant) as *const u8;
        constant.bind(
            device, 
            command_buffer, 
            pipeline_layout, 
            ptr);
        unsafe {device.cmd_draw_indexed(
            command_buffer,
            indices_length, 
            1, 
            0, 0, 0
        )};
        return (constant, ptr);
    }
}