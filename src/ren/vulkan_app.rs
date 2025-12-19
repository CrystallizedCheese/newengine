// use std::{collections::HashMap, sync::{Arc, RwLock}, thread::JoinHandle, time::Instant};

// use crossbeam_channel::{Receiver, Sender, unbounded};
// use freetype::{Face, Library};
// use winit::{application::ApplicationHandler, dpi::LogicalSize, event_loop::{ActiveEventLoop, EventLoop}, platform::x11::WindowAttributesExtX11, window::{self, Window}};

// use crate::{debug, game_manager::GameManager, game_object::{GameObject, GameObjectBehavior}, net::{self}, ren::vulkan_data::VulkanData, uuid_generator::UUIDGenerator};

// pub const _BASE_WIDTH: u32 = 800;
// pub const _BASE_HEIGHT: u32 = 600;

// pub const MAX_FRAMES_IN_FLIGHT: u8 = 2;
// pub const MAX_TEXTURE_COUNT: u32 = 2048;
// pub const MAX_OBJECT_COUNT: u32 = 2048;
// // Absolute max object count can be 16_384, but 2048 is acceptable

// const _ENABLE_VALIDATION_LAYERS: bool = true;
// pub enum GameToRenMsg {
//     SwapchainResize((u32, u32)),
//     Clean,
// }
// pub enum NetToGameMsg {
//     Ping,
//     Random,
// }

// #[deprecated]
// #[derive(Default)]
// pub struct VulkanApp {
//     pub name: String,
//     // pub vulkan_data: VulkanData,
//     pub is_server: bool,
//     pub net_thread: Option<JoinHandle<()>>,
//     pub window:  Option<Window>,
//     pub gm: Option<GameManager>,

//     // NETWORK VARIABLES
//     render_sender: Option<Sender<GameToRenMsg>>,
//     temp_reciever: Option<Receiver<GameToRenMsg>>,
    

//     // GAME VARIABLES
//     total_time: Option<std::time::Instant>,
//     now: Option<std::time::Instant>,
//     count: u128,
//     uuid_generator: UUIDGenerator,

//     //TEMPORARY VARIABLES

// }
// impl VulkanApp {
//     pub fn with_sender(&mut self, sen: Sender<GameToRenMsg>) -> &mut Self {
//         self.render_sender = Some(sen);
//         self
//     }
//     pub fn with_reciever(&mut self, rec: Receiver<GameToRenMsg>) -> &mut Self {
//         self.temp_reciever = Some(rec);
//         self
//     }
//     fn fixed_update_loop(&mut self) {
//         if self.gm.is_some() {
//             self.gm.as_mut().unwrap().step();
//         }
//         // for (id, obj) in &mut self.game_objects {
//         //     obj.fixed_update();
//         // }



//         // // DEBUG INFO HAPPENS AFTER EACH ACTUAL GAME FRAME
//         // if !debug::PRINT_FRAME_COUNT { return }
//         // if self.is_server {
//         //     println!("Server game loop: {}", self.count);
//         // } else {
//         //     println!("Client game loop: {}", self.count);
//         // }
//         // self.count += 1;
//     }
//     fn init_window(&mut self, event_loop: &ActiveEventLoop) {
//         let window_attributes = Window::default_attributes()
//             .with_title("NewEngine")
//             .with_resizable(true)
//             .with_base_size(LogicalSize::new(800, 600));
//         self.window = Some(event_loop.create_window(window_attributes)
//             .expect("Failed to create window!"));
//         if debug::PRINT_START_INFO { println!("Created window!"); }
//     }
//     #[deprecated]
//     fn _init_fonts(&mut self, _event_loop: &ActiveEventLoop) {
//         let lib = Library::init()
//             .expect("Failed to get freetype library!");
//         let face = lib.new_face("font_path", 0)
//             .expect("Failed to find font!");
//         _ = face.set_pixel_sizes(0, 48);
//     }
//     #[deprecated]
//     fn _render_glyph(face: &Face, character: char) -> Vec<u8> {
//         face.load_char(character as usize, freetype::face::LoadFlag::RENDER).unwrap();
//         let glyph = face.glyph();
//         let bitmap = glyph.bitmap();

//         let width = bitmap.width() as usize;
//         let height = bitmap.rows() as usize;
//         let buffer = bitmap.buffer();

//         // Convert the FreeType buffer to a Vec<u8> (grayscale)
//         let mut pixels = vec![0u8; width * height];
//         pixels.copy_from_slice(buffer);

//         pixels
//     }
//     fn init_game(&mut self, _event_loop: &ActiveEventLoop) {
//         self.uuid_generator = UUIDGenerator::new();
//     }
// }
// impl ApplicationHandler for VulkanApp {
//     fn resumed(&mut self, event_loop: &ActiveEventLoop) {
//         self.total_time = Some(Instant::now());
//         self.now = Some(Instant::now());
//         self.init_window(event_loop);
//         VulkanData::init_vulkan(
//             self.temp_reciever.as_ref().unwrap().clone(), 
//             event_loop, 
//             &self.window.as_ref().unwrap(),
//             self.gm.as_mut().unwrap().game_objects.clone()
//         );
//         self.temp_reciever = None;
        
//         self.init_game(event_loop);
//         let frame_duration = Instant::now() + std::time::Duration::from_secs_f64(1f64 / 24f64);
//         event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(frame_duration));
//         if debug::PRINT_START_INFO { println!("Finished setting up vulkan objects!"); }
//     }
//     fn device_event(
//             &mut self,
//             _event_loop: &ActiveEventLoop,
//             _device_id: winit::event::DeviceId,
//             _event: winit::event::DeviceEvent,
//         ) {
//         // println!("device event");
//     }
//     // MAIN LOOP GOES HERE
//     fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: winit::event::StartCause) {
//         match cause {
//             winit::event::StartCause::Init => {
//                 return;
//             }
//             winit::event::StartCause::ResumeTimeReached { start, requested_resume } => {
//                 let next_frame = Instant::now() + std::time::Duration::from_secs_f64(1f64 / 24f64);
//                 _event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(next_frame));
                
//                 self.fixed_update_loop();
//             }
//             winit::event::StartCause::Poll => {
//                 eprintln!("Error: Poll shouldn't happen!");
//             }
//             _ => {}
//         }
//     }
//     fn window_event(
//         &mut self,
//         event_loop: &ActiveEventLoop,
//         _window_id: window::WindowId,
//         event: winit::event::WindowEvent,
//     ) {
//         match event {
//             winit::event::WindowEvent::Resized(new_size) => {
//                 if debug::PRINT_SWAPCHAIN_RESIZE { println!("WINDOW WAS RESIZED, RECREATING SWAPCHAIN"); }
//                 if self.render_sender.is_some() {
//                     _ = self.render_sender.as_mut().unwrap()
//                         .send(GameToRenMsg::SwapchainResize((new_size.width, new_size.height)));
//                 }
//                 // self.vulkan_data.recreate_swap_chain(new_size);
//             }
//             winit::event::WindowEvent::KeyboardInput { 
//                 device_id: _device_id, 
//                 event, 
//                 is_synthetic: _is_synthetic
//             } => {
//                 if event.logical_key.as_ref() == winit::keyboard::NamedKey::Escape {
//                     if self.is_server {
//                         event_loop.exit();
//                         return;
//                     }
//                     _ = self.render_sender.as_mut().unwrap()
//                         .send(GameToRenMsg::Clean);
//                     event_loop.exit();
//                 }
//             }
//             winit::event::WindowEvent::CloseRequested => {
//                 if self.is_server {
//                     event_loop.exit();
//                     return;
//                 }
//                 _ = self.render_sender.as_mut().unwrap()
//                     .send(GameToRenMsg::Clean);
//                 event_loop.exit();
//             }
//             _ => {
//             }
//         }
//     }
//     // Cleanup code
//     fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
//         // self.vulkan_data.clean();
//     }
// }