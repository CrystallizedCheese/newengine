use std::{collections::HashMap, ops::DerefMut, sync::{Arc, Mutex, RwLock}, thread::JoinHandle, time::{Duration, Instant}};

use crossbeam_channel::{Receiver, Sender, unbounded};
use glam::{Quat, Vec3};
use glfw::{Action, Context, Key, PWindow, fail_on_errors};

use crate::{debug, game_object::{GameObject, GameObjectBehavior, ObjectState}, msgtypes::{GameToNetMsg, GameToRenMsg, NetToGameMsg, RenToGameMsg}, net, ren::vulkan_data::{MAX_OBJECT_COUNT, VulkanData}, uuid_generator::UUIDGenerator};

pub struct GameManager {
    pub game_objects: Arc<RwLock<HashMap<u32, GameObject>>>,
    pub uuid_generator: UUIDGenerator,
    pub is_server: bool,

    pub net_thread: Option<JoinHandle<()>>,
    pub send_to_net: Sender<GameToNetMsg>,
    pub receive_from_net: Receiver<NetToGameMsg>,

    pub ren_thread: Option<JoinHandle<()>>,
    pub send_to_render: Option<Sender<GameToRenMsg>>,
    pub recieve_from_render: Option<Receiver<RenToGameMsg>>,

    pub window: Option<Arc<RwLock<PWindow>>>,

    pub time: Instant,
    pub accumulated_time: Instant,
    pub alpha_draw: Arc<Mutex<f32>>,
    pub count: u128,
    pub fixed_count: u128,
}
impl GameManager {
    pub fn start_as_client(name: String, addr: String) {
        let (handle, rec, send) = 
            Self::start_net(false, addr, name);
        let (game_send_to_render, render_receive_from_game):
            (Sender<GameToRenMsg>, Receiver<GameToRenMsg>) = unbounded();
        let (render_send_to_game, game_recieve_from_render):
            (Sender<RenToGameMsg>, Receiver<RenToGameMsg>) = unbounded();
        let mut glfw = glfw::init(fail_on_errors!()).unwrap();
        let (window, events) = 
            glfw.create_window(
                800, 
                600, 
                "NewEngine", 
                glfw::WindowMode::Windowed
            ).expect("Failed to create glfw window!");
        let mut gm = GameManager {
            game_objects: Arc::new(RwLock::new(HashMap::new())),
            uuid_generator: UUIDGenerator::new(),
            is_server: false,
            net_thread: Some(handle),
            send_to_net: send,
            receive_from_net: rec,
            ren_thread: None,
            send_to_render: Some(game_send_to_render),
            recieve_from_render: Some(game_recieve_from_render),
            window: Some(Arc::new(RwLock::new(window))),
            time: Instant::now(),
            accumulated_time: Instant::now(),
            alpha_draw: Arc::new(Mutex::new(0f32)),
            count: 0,
            fixed_count: 0,
        };
        {
            let mut window_guard = 
                gm.window.as_mut().unwrap().write().unwrap();
            
            window_guard.set_close_polling(true);
            window_guard.set_key_polling(true);
            window_guard.set_framebuffer_size_polling(true);
            window_guard.make_current();
        }
        gm.ren_thread = Some(
            VulkanData::init_vulkan(
                render_receive_from_game, 
                render_send_to_game, 
                gm.alpha_draw.clone(),
                gm.window.as_ref().unwrap().clone(), 
                gm.game_objects.clone()
            )
        );
        gm.init_game_loop(move |gm: &mut GameManager| {
            // Client only stuff goes here!
            glfw.poll_events();
            for (_, event) in glfw::flush_messages(&events) {
                gm.handle_window_event(event);
            }
            {
                !gm.window.as_ref().unwrap().read().unwrap().should_close()
            }
        });
    }
    pub fn start_as_server(name: String) {
        let (handle, rec, send) = 
            Self::start_net(true, "".to_string(), name);
        let mut gm = GameManager {
            game_objects: Arc::new(RwLock::new(HashMap::new())),
            uuid_generator: UUIDGenerator::new(),
            is_server: true,
            net_thread: Some(handle),
            send_to_net: send,
            receive_from_net: rec,
            ren_thread: None,
            send_to_render: None,
            recieve_from_render: None,
            window: None,
            time: Instant::now(),
            accumulated_time: Instant::now(),
            count: 0,
            alpha_draw: Arc::new(Mutex::new(0f32)),
            fixed_count: 0,
        };
        // Game loop start
        // for i in 0..10_000 {
        //     // gm.create_game_object(
        //     //     "textures/pomni2.png", 
        //     //     Vec3::new(i as f32 + 100.0, 100.0, 0.0)
        //     // );
        // }
        gm.create_game_object(
            "textures/pomni2.png", 
            Vec3::new(100.0, 100.0, 0.0)
        );
        gm.create_game_object(
            "textures/pomni2.png", 
            Vec3::new(400.0, 400.0, 1.0)
        );
        
        gm.init_game_loop(|_| {
            // Server only stuff goes here!
            true
        });
    }
    pub fn init_game_loop<T>(&mut self, mut predicate: T)
    where 
        T: FnMut(&mut Self) -> bool
    {
        let mut now = Instant::now();
        // let mut count = 0u32;
        while predicate(self) {
            if debug::PRINT_FRAME_COUNT {
                println!("FPS Count: {}", self.count);
            }
            self.count += 1;
            //println!("Accumulated Time: {}", self.accumulated_time.elapsed().as_secs_f32());
            {
                let mut lock = self.alpha_draw.lock().unwrap();
                let acc_time = self.accumulated_time.elapsed().as_secs_f32() * 24f32;
                if acc_time <= 1.0f32 {
                    *lock = acc_time;
                } else {
                    *lock = acc_time - 1.0f32;
                }
            }
            //self.alpha_draw = self. accumulated_time.elapsed().as_secs_f64() * 24f64;
            // println!("Alpha draw: {}", self.accumulated_time.elapsed().as_secs_f64() / (1f64 / 24f64));
            if debug::PRINT_TIME { println!("Total time: {}", self.time.elapsed().as_secs_f64()); }
            while self.accumulated_time.elapsed() >= Duration::from_secs_f64(1f64 / 24f64) {
                if debug::PRINT_FIXED_FRAME_COUNT { 
                    println!("Fixed FPS Count: {}", self.fixed_count); 
                }
                self.fixed_count += 1;
                self.accumulated_time = Instant::now();


                // obj.state.rotation = Quat::from_rotation_z(self.time.elapsed().as_secs_f32() as f32 * 0.5f32);
            
                
                self.step();
            }
            if debug::PRINT_FPS {
                println!("FPS: {}", 1f32 / now.elapsed().as_secs_f32());
                now = Instant::now();
            }
            std::thread::sleep(std::time::Duration::from_secs_f64(1f64 / 2400f64));
        }
    }
    fn handle_window_event(&mut self, event: glfw::WindowEvent) {
        match event {
            glfw::WindowEvent::FramebufferSize(width, height) => {
                if debug::V_PRINT_SWAPCHAIN_RESIZE { println!("Framebuffer was resized to {}, {}", width, height); }
                _ = self.send_to_render.as_mut().unwrap().send(GameToRenMsg::SwapchainResize((width as u32, height as u32)));
            }
            glfw::WindowEvent::Close => {
                println!("Closing?");
                _ = self.send_to_render.as_mut().unwrap().send(GameToRenMsg::StartClose);
            }
            glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                _ = self.send_to_render.as_mut().unwrap().send(GameToRenMsg::StartClose);
            }
            _ => {}
        }
    }
    pub fn start_net(
        is_server: bool,
        addr: String, 
        name: String
    ) -> (JoinHandle<()>, Receiver<NetToGameMsg>, Sender<GameToNetMsg>){
        let (net_send_to_game, game_receive_from_net): 
            (Sender<NetToGameMsg>, Receiver<NetToGameMsg>) = unbounded();
        let (game_send_to_net, net_receive_from_game): 
            (Sender<GameToNetMsg>, Receiver<GameToNetMsg>) = unbounded();
        let net_thread: JoinHandle<()>;
        if is_server {
            net_thread = std::thread::Builder::new()
                .name("Server Network".to_string())
                .spawn(move || {
                    net::server::Server::run(
                        name,
                        net_send_to_game,
                        net_receive_from_game
                    ).unwrap();
                }).expect("Failed to spawn net thread");
        } else {
            net_thread = std::thread::Builder::new()
                .name("Client Network".to_string())
                .spawn(move || {
                    net::client::Client::run(
                        name, 
                        addr,
                        net_send_to_game,
                        net_receive_from_game
                    ).unwrap();
                }).expect("Failed to spawn net thread");
        }
        (net_thread, game_receive_from_net, game_send_to_net)
    }
    fn read_from_network_thread(&mut self, msg: NetToGameMsg) {
        match msg {
            NetToGameMsg::Ping => {
                println!("Ping!");
            }
            NetToGameMsg::Sync(states) => {
                println!("Starting sync!");
                if !self.is_server {
                    let ids: Vec<u32> = {
                        let guard = self.game_objects.read().unwrap();
                        guard.keys().cloned().collect()
                    };
                    for id in ids {
                        self.destroy_game_object(id);
                    }
                    self.game_objects.write().unwrap().clear();
                    for state in states {
                        self.create_game_object_from_state(state);
                    }
                    // _ = self.send_to_render.as_mut().unwrap().send(GameToRenMsg::ResetAllTextures);
                } else {
                    _ = self.send_to_net.send(GameToNetMsg::Sync(self.game_objects.clone()));
                }
            }
        }
    }
    fn read_from_render_thread(&mut self, msg: RenToGameMsg) {
        match msg {
            RenToGameMsg::FinishedClean => {
                self.window.as_mut().unwrap().write().unwrap().set_should_close(true);
            }
        }
    }
    pub fn step(&mut self) {
        while let Ok(msg) = self.receive_from_net.try_recv() {
            self.read_from_network_thread(msg);
        }
        if self.recieve_from_render.is_some() {
            while let Ok(msg) = self.recieve_from_render.as_mut().unwrap().try_recv() {
                self.read_from_render_thread(msg);
            }
        }
        if self.net_thread.is_none() || self.net_thread.as_ref().unwrap().is_finished() {
            println!("Net thread is gone!");
        }



        for (_id, obj) in &mut self.game_objects.write().unwrap().iter_mut() {
            obj.fixed_update();
            obj.state.rotation = Quat::from_rotation_z(self.count as f32 / 10000f32);
            obj.state.rotation = Quat::from_rotation_x(self.count as f32 / 10000f32);
            // println!("Obj rot: {}", obj.state.rotation.clone());
        }
    }
    pub fn create_game_object(
        &mut self, 
        texture_path: &str, 
        position: glam::Vec3
    ) -> Option<u32> {
        let state = ObjectState {
            id: 0,
            name: "Placeholder".into(),
            prev_position: position,
            position: position,
            velocity: Vec3::ZERO,
            scale: Vec3::ONE,
            prev_rotation: Quat::IDENTITY,
            rotation: Quat::IDENTITY,
            texture: texture_path.to_string(),
            children: None,
        };
        self.create_game_object_from_state(state)
    }
    /// This function generates the UUID, don't pre-generate before calling this function
    pub fn create_game_object_from_state(
        &mut self, 
        state: ObjectState
    ) -> Option<u32> {
        if self.game_objects.read().unwrap().len() >= MAX_OBJECT_COUNT as usize {
            eprintln!("Error: Attempted to create object over max object count: {}, no object was created.", MAX_OBJECT_COUNT);
            return None;
        }
        let uuid = self.uuid_generator.generate();
        let mut obj = GameObject { 
            state: state
        };
        obj.state.id = uuid;
        if let Some(send_to_render) = self.send_to_render.as_mut() {
            println!("Created an object, preloading texture {}", obj.state.texture.clone());
            _ = send_to_render.send(GameToRenMsg::PreloadTexture(obj.state.texture.clone()));
        }
        if debug::PRINT_OBJ_CREATION { println!("Creating an object with UUID: {}", obj.state.id); }
        self.game_objects.write().unwrap().insert(uuid, obj);

        Some(uuid)
    }
    pub fn destroy_game_object(
        &mut self,
        object_uuid: u32,
    ) {
        match self.game_objects.write().unwrap().remove(&object_uuid) {
            Some(obj) => {
                if debug::PRINT_OBJ_DESTRUCTION {
                    println!("Removed object with id: {}", object_uuid);
                }
                if let Some(send_to_render) = self.send_to_render.as_mut() {
                    _ = send_to_render.send(GameToRenMsg::FreeTexture(obj.state.texture.clone()));
                }
                drop(obj);
            }
            None => {
                if debug::PRINT_OBJ_DESTRUCTION { 
                    eprintln!("Couldn't remove a nonexistent object! Expected ID: {}", object_uuid);
                }
            }
        }
        self.uuid_generator.free(object_uuid);
    }
}