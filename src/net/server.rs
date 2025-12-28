use std::{io::{self, ErrorKind, Read, Write}, net::{SocketAddr, TcpListener, TcpStream}, sync::{Arc, Mutex}, thread};

use crossbeam_channel::{Sender, Receiver};

use crate::{msgtypes::{GameToNetMsg, NetToGameMsg}, net::{client::Client, packet::Packet, packet_types::PacketType, server_helper::{ServerError, get_local_ip}}};

pub struct Server {
    pub name: String,
    pub clients: Vec<Client>,
    pub counter: u32,
    pub sender: Sender<NetToGameMsg>,
    pub receiver: Receiver<GameToNetMsg>,
}
impl Server {
    pub fn run(name: String, sender: Sender<NetToGameMsg>, receiver: Receiver<GameToNetMsg>) -> Result<String, ServerError> {
        println!("Starting server!");
        let listener = 
            TcpListener::bind(get_local_ip()? + ":5000")
                .map_err(|_| ServerError::InvalidListenerBind)?;
        let server = Arc::new(Mutex::new(Self {
            name: name.clone(),
            clients: Vec::new(),
            counter: 0,
            sender: sender,
            receiver: receiver,
        }));
        Self::start_command_line(server.clone());
        Self::start_net_loop(server.clone());
        loop {
            thread::sleep(std::time::Duration::from_secs(5));
            let (stream, addr) = listener.accept()
                .map_err(|_| ServerError::InvalidClientAcception)?;
            let new_client = Client {
                name: "".to_string(),
                addr: addr.to_string(),
                stream,
                sender: None,
                receiver: None,
            };
            {
                let mut locked_server = server.lock().unwrap();
                locked_server.counter += 1;
                locked_server.clients.push(new_client.clone());
                let mut p = Packet::new();
                p.write_u8(PacketType::Init as u8);
                p.write_size();
                locked_server.send_packet_by_addr(&mut p, addr.to_string());
            }
            println!("Client connected from address: {}", addr);
            Self::bind_client(server.clone(), new_client.stream, addr);
        }
    }
    pub fn bind_client(server: Arc<Mutex<Self>>, mut stream: TcpStream, addr: SocketAddr) {
        std::thread::spawn(move || {
            let mut buf_len = [0u8; 4];
            let mut len: u32;
            loop {
                let result = stream.read_exact(&mut buf_len);
                match result {
                    Err(e) => {
                        match e.kind() {
                            ErrorKind::UnexpectedEof => {
                                println!("Client disconnected from address: {}", addr);
                                server.lock().unwrap()
                                    .remove_addr(addr);
                                break;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
                len = u32::from_be_bytes(buf_len);
                let mut buf = vec![0u8; len as usize];
                stream.read_exact(&mut buf).unwrap();
                // let n = stream.read(&mut buffer)
                //     .expect("Failed to read stream!");
                // if n == 0 { 
                //     println!("Client disconnected from address: {}", addr);
                //     server.lock().unwrap()
                //         .remove_addr(addr);
                //     break;
                // }
                server.lock().unwrap().read_packet(
                    addr.to_string(), 
                    &mut Packet::from_u8(&buf)
                );
            }
        });
    }
    fn start_net_loop(server: Arc<Mutex<Self>>) {
        std::thread::spawn(move || {
            loop {

                server.lock().unwrap().read_from_game_thread();
                std::thread::sleep(std::time::Duration::from_secs_f64(1f64 / 24f64));
            }
        });
    }
    fn start_command_line(server: Arc<Mutex<Self>>) {
        std::thread::spawn(move || {
            let mut line = "".to_string();
            loop {
                line.clear();
                std::io::stdin().read_line(&mut line).unwrap();
                let msg = line.trim_end();
                let mut p = Packet::new();
                p.write_u8(PacketType::Chat as u8);
                p.write_string(server.lock().unwrap().name.to_string());
                p.write_string(msg.to_string());
                p.write_size();
                {
                    let mut locked_server = server.lock().unwrap();
                    locked_server.multicast_packet(&mut p);
                    println!("[{}]: {}", locked_server.name, msg);
                }
            }
        });
    }
    pub fn read_from_game_thread(&mut self) {
        while let Ok(msg) = self.receiver.try_recv() {
            match msg {
                GameToNetMsg::Sync(objects) => {
                    let objects = objects.read().unwrap();
                    let mut p = Packet::new();
                    p.write_u8(PacketType::Sync as u8);
                    p.write_u32(objects.len() as u32);

                    for (_, obj) in objects.iter() {
                        // Write name
                        p.write_string(obj.state.name.clone());

                        // Write position
                        p.write_f32(obj.state.position.x);
                        p.write_f32(obj.state.position.y);
                        p.write_f32(obj.state.position.z);

                        // Write scale
                        p.write_f32(obj.state.scale.x);
                        p.write_f32(obj.state.scale.y);
                        p.write_f32(obj.state.scale.z);

                        // Write rotation
                        p.write_f32(obj.state.rotation.x);
                        p.write_f32(obj.state.rotation.y);
                        p.write_f32(obj.state.rotation.z);
                        p.write_f32(obj.state.rotation.w);

                        // Write texture path
                        p.write_string(obj.state.texture.clone());
                    }
                    p.write_size();
                    self.multicast_packet(&mut p);
                }
            }
        }
    }
    pub fn send_packet_by_addr(&mut self, p: &mut Packet, addr: String) {
        for client in self.clients.iter_mut() {
            if client.addr == addr {
                match client.stream.write_all(&p.as_bytes()) {
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("Single client packet error: {}", e);
                    }
                }
                return;
            }
        }
        eprintln!("No client was found with addr: {}", addr);
    }
    pub fn client_by_addr(&mut self, addr: String) -> Option<&mut Client> {
        for client in &mut self.clients {
            if client.addr == addr {
                return Some(client);
            }
        }
        None
    }
    pub fn client_by_name(&mut self, name: String) -> Option<&mut Client> {
        for client in &mut self.clients {
            if client.name == name {
                return Some(client);
            }
        }
        None
    }
    pub fn multicast_packet(&mut self, p: &mut Packet) {
        for client in self.clients.iter_mut() {
            match client.stream.write_all(&p.as_bytes()) {
                Ok(_) => {}
                Err(e) => {
                    eprintln!("Multicast packet error: {}", e);
                }
            }
        }
    }
    #[allow(unused)]
    pub fn list_clients(&mut self) -> io::Result<()>{
        let mut num = 0;
        for cli in self.clients.iter() {
            num += 1;
            println!("Client num {} : {}", num, cli.stream.peer_addr()?.to_string());
        }
        Ok(())
    }
    pub fn remove_addr(&mut self, addr: std::net::SocketAddr) {
        if let Some(pos) = self.clients.iter().position(|c| {
            c.stream.peer_addr()
                .map(|a| a == addr)
                    .unwrap_or(false)
        }) {
            self.clients.remove(pos);
        }
    }
    pub fn read_packet(&mut self, sender_address: String, p: &mut Packet) {
        match self.sender.send(NetToGameMsg::Ping) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("{}", e);
            }
        }
        match p.read_u8() {
            val if val == PacketType::Init as u8 => {
                match self.client_by_addr(sender_address.clone()) {
                    Some(client) => {
                        client.name = p.read_string();
                        _ = self.sender.send(NetToGameMsg::Sync(Vec::new()));
                    }
                    None => {
                        eprintln!("Init failed for client with addr: {}", sender_address);
                    }
                }
            }
            val if val == PacketType::Sync as u8 => {
                // TODO - Don't ignore the result from a sync request
                // _ = self.sender.send(NetToGameMsg::Sync);
            }
            val if val == PacketType::Chat as u8 => {
                let msg = p.read_string();
                let sender_name = match self.client_by_addr(sender_address.clone()) {
                    Some(c) => c.name.clone(),
                    None => {
                        eprintln!("[CLIENT]: {}", msg);
                        return;
                    }
                };
                if msg.len() > 0 && &msg[0..1] == "/" {
                    self.parse_command(sender_address, msg.clone());
                    return;
                }
                let mut p = Packet::new();
                p.write_u8(PacketType::Chat as u8);
                p.write_string(sender_name.clone());
                p.write_string(msg.clone());
                p.write_size();
                self.multicast_packet(&mut p);
                println!("[{}]: {}", sender_name, msg.clone());
            }
            val if val == PacketType::Info as u8 => {

            }
            _ => {
                println!("Received messy packet!");
            }
        }
    }
    fn parse_command(&mut self, client_addr: String, cmd: String) {
        let sender_name = match self.client_by_addr(client_addr) {
            Some(c) => c.name.clone(),
            None => return,
        };
        if cmd.len() > 5 && &cmd[1..5] == "msg " {
            let mut parts = cmd.trim_end().splitn(3, ' ');
            
            let _cmd = parts.next();
            let username = parts.next().unwrap_or("");
            let message = parts.next().unwrap_or("");

            let mut p = Packet::new();
            p.write_u8(PacketType::Chat as u8);
            p.write_string(sender_name.clone());
            p.write_string(message.to_string());
            match self.client_by_name(username.to_string()) {
                Some(client_to_send_to) => {
                    p.send_to(&mut client_to_send_to.stream);
                }
                None => {
                    println!("{} is not a valid name", username);
                }
            }
            println!("{} whispered \"{}\" to {}", sender_name, message, username);
        }
    }
}