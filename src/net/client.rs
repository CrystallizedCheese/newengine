use std::{io::{self, ErrorKind, Read}, net::TcpStream};

use crossbeam_channel::{Receiver, Sender};
use glam::{Quat, Vec3};

use crate::{game_object::ObjectState, msgtypes::{GameToNetMsg, NetToGameMsg}, net::{packet::Packet, packet_types::PacketType}};

pub struct Client {
    pub name: String,
    pub addr: String,
    pub stream: TcpStream,
    pub sender: Option<Sender<NetToGameMsg>>,
    pub receiver: Option<Receiver<GameToNetMsg>>,
    // pub configured: Arc<bool>,
}
impl Client {
    pub fn run(name: String, addr: String, sender: Sender<NetToGameMsg>, receiver: Receiver<GameToNetMsg>) -> io::Result<()> {
        println!("Starting client!");
        let mut err_msg = "Failed to connect to address ".to_owned();
        err_msg.push_str(&addr);
        let stream = TcpStream::connect(&addr)?;
        Self {
            name: name.clone(),
            addr: addr.clone(),
            stream: stream,
            sender: Some(sender),
            receiver: Some(receiver),
        }.start_read_from_server();
        Ok(())
    }
    #[deprecated]
    pub fn _start_command_line(&mut self) -> io::Result<()> {
        let mut line = String::new();
        loop {
            line.clear();
            std::io::stdin().read_line(&mut line)?;
            let msg = line.trim_end().to_string();
            let mut p = Packet::new();
            p.write_u8(PacketType::Chat as u8);
            p.write_string(msg);
            p.send_to(&mut self.stream);
        }
    }
    fn start_read_from_server(&mut self) {
        let mut buf_len = [0u8; 4];
        let mut len;
        loop {
            // Get length of buffer being sent
            let result = self.stream.read_exact(&mut buf_len);
            match result {
                Err(e) => {
                    match e.kind() {
                        ErrorKind::UnexpectedEof => {
                            // println!("Server disconnected!");
                            println!("Server disconnected");
                            break;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
            len = u32::from_be_bytes(buf_len);
            if len == 0 {
                println!("Received empty packet");
                continue;
            }
            // Get the actual buffer being sent
            let mut buf = vec![0u8; len as usize];
            self.stream.read_exact(&mut buf).unwrap();
            self.read_packet(&mut Packet::from_u8(&buf));
        }
    }
    pub fn read_packet(&mut self, p: &mut Packet) {
        // println!("Received packet with size: {} kilobytes", p.as_bytes().len() / 1024);
        match p.read_u8() {
            val if val == PacketType::Init as u8 => {
                println!("Received init from server!");
                let mut p = Packet::new();
                p.write_u8(PacketType::Init as u8);
                p.write_string(self.name.clone());
                p.write_size(); 
                p.send_to(&mut self.stream);

                // let mut client_copy = self.clone();
                // std::thread::spawn(move || {
                //     _ = client_copy.start_command_line();
                // });
            }
            val if val == PacketType::Sync as u8 => {
                println!("Recreating objects from sync");
                let mut objects = Vec::<ObjectState>::new();
                for _ in 0..p.read_u32() {
                    let mut state =  ObjectState {
                        id: 0,
                        name: p.read_string(),
                        prev_position: Vec3::ZERO,
                        position: Vec3::new(p.read_f32(), p.read_f32(), p.read_f32()),
                        velocity: Vec3::ZERO,
                        scale: Vec3::new(p.read_f32(), p.read_f32(), p.read_f32()),
                        prev_rotation: Quat::IDENTITY,
                        rotation: Quat::from_xyzw(p.read_f32(), p.read_f32(), p.read_f32(), p.read_f32()),
                        texture: p.read_string(),
                        children: None,
                    };
                    state.prev_position = state.position;
                    state.prev_rotation = state.rotation;
                    objects.push(state);
                }
                println!("There are {} objects", objects.len());
                _ = self.sender.as_mut().unwrap().send(NetToGameMsg::Sync(objects));
            }
            val if val == PacketType::Chat as u8 => {
                println!("[{}]: {}", p.read_string(), p.read_string());
            }
            val if val == PacketType::Info as u8 => {

            }
            _ => {
                println!("Received packet with an invalid type, it's likely messy!");
            }
        }
    }
}
impl Clone for Client {
    fn clone(&self) -> Self {
        Self { 
            name: self.name.clone(), 
            addr: self.addr.clone(), 
            stream: self.stream.try_clone().unwrap(),
            sender: self.sender.clone(),
            receiver: self.receiver.clone(),
        }
    }
}