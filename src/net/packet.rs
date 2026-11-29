use std::{io::Write, net::TcpStream};

pub const MAX_MESSAGE_SIZE: usize = 2048;
pub struct Packet {
    bytes: Vec<u8>,
    cursor: usize,
}
#[allow(unused)]
impl Packet {
    pub fn new() -> Self {
        Packet {
            bytes: Vec::new(),
            cursor: 0,
        }
    }
    pub fn from_u8(arr: &[u8]) -> Self {
        Packet { 
            bytes: arr.to_vec(),
            cursor: 0,
        }
    }
    pub fn write_size(&mut self) {
        let length = self.bytes.len() as u32;
        let len_bytes = length.to_be_bytes();

        // Prepend the 4 bytes in correct order
        self.bytes.splice(0..0, len_bytes);

        self.cursor += 4;
    }
    pub fn write_u8(&mut self, byte: u8) {
        self.bytes.insert(self.cursor, byte);
        self.cursor += 1;
    }
    pub fn write_i8(&mut self, byte: i8) {
        byte.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
            });
    }
    pub fn write_u16(&mut self, uint: u16) {
        uint.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
            });
    }
    pub fn write_i16(&mut self, uint: i16) {
        uint.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
            });
    }
    pub fn write_u32(&mut self, uint: u32) {
        uint.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
        });
    }
    pub fn write_i32(&mut self, uint: i32) {
        uint.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
        });
    }
    pub fn write_f32(&mut self, float: f32) {
        float.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
            });
    }
    pub fn write_u64(&mut self, uint: u64) {
        uint.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
        });
    }
    pub fn write_i64(&mut self, uint: i64) {
        uint.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
        });
    }
    pub fn write_f64(&mut self, float: f64) {
        float.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
            });
    }
    pub fn write_u128(&mut self, uint: u128) {
        uint.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
        });
    }
    pub fn write_i128(&mut self, uint: i128) {
        uint.to_be_bytes()
            .iter()
            .for_each(|&byte| {
                self.write_u8(byte);
        });
    }
    pub fn write_string(&mut self, string: String) {
        self.write_u32(string.len() as u32);
        for &letter in string.as_bytes() {
            self.write_u8(letter);
        }
    }
    pub fn read_u8(&mut self) -> u8 {
        let val = self.bytes[self.cursor];
        self.cursor += 1;
        val
    }
    pub fn read_i8(&mut self) -> i8 {
        let bytes: [u8; 1] = 
            self.bytes[self.cursor..(self.cursor + 1)].try_into().expect("Failed to read i8");
        self.cursor += 1;
        i8::from_be_bytes(bytes)
    }
    pub fn read_u16(&mut self) -> u16 {
        let bytes: [u8; 2] = 
            self.bytes[self.cursor..(self.cursor + 2)].try_into().expect("Failed to read u16");
        self.cursor += 2;
        u16::from_be_bytes(bytes)
    }
    pub fn read_i16(&mut self) -> i16 {
        let bytes: [u8; 2] = 
            self.bytes[self.cursor..(self.cursor + 2)].try_into().expect("Failed to read i16");
        self.cursor += 2;
        i16::from_be_bytes(bytes)
    }
    pub fn read_u32(&mut self) -> u32 {
        let bytes: [u8; 4] = 
            self.bytes[self.cursor..(self.cursor + 4)].try_into().expect("Failed to read u32");
        self.cursor += 4;
        u32::from_be_bytes(bytes)
    }
    pub fn read_i32(&mut self) -> i32 {
        let bytes: [u8; 4] = 
            self.bytes[self.cursor..(self.cursor + 4)].try_into().expect("Failed to read i32");
        self.cursor += 4;
        i32::from_be_bytes(bytes)
    }
    pub fn read_f32(&mut self) -> f32 {
        let bytes: [u8; 4] = 
            self.bytes[self.cursor..(self.cursor + 4)].try_into().expect("Failed to read i32");
        self.cursor += 4;
        f32::from_be_bytes(bytes)
    }
    pub fn read_u64(&mut self) -> u64 {
        let bytes: [u8; 8] = 
            self.bytes[self.cursor..(self.cursor + 8)].try_into().expect("Failed to read u64");
        self.cursor += 8;
        u64::from_be_bytes(bytes)
    }
    pub fn read_i64(&mut self) -> i64 {
        let bytes: [u8; 8] = 
            self.bytes[self.cursor..(self.cursor + 8)].try_into().expect("Failed to read i64");
        self.cursor += 8;
        i64::from_be_bytes(bytes)
    }
    pub fn read_f64(&mut self) -> f64 {
        let bytes: [u8; 8] = 
            self.bytes[self.cursor..(self.cursor + 8)].try_into().expect("Failed to read i64");
        self.cursor += 8;
        f64::from_be_bytes(bytes)
    }
    pub fn read_u128(&mut self) -> u128 {
        let bytes: [u8; 16] = 
            self.bytes[self.cursor..(self.cursor + 16)].try_into().expect("Failed to read u128");
        self.cursor += 16;
        u128::from_be_bytes(bytes)
    }
    pub fn read_i128(&mut self) -> i128 {
        let bytes: [u8; 16] = 
            self.bytes[self.cursor..(self.cursor + 16)].try_into().expect("Failed to read i128");
        self.cursor += 16;
        i128::from_be_bytes(bytes)
    }
    pub fn read_string(&mut self) -> String {
        let string_length = self.read_u32();
        let string = 
            self.bytes[self.cursor..(self.cursor + string_length as usize)]
            .iter()
            .map(|&b| b as char)
            .collect();
        // We want to clamp the message if it's a string, because it could be any size
        // 5 is there because that's equal to the packet type + string length, which means
        // the max string length is MAX_MESSAGE_SIZE - (1 + 4)
        // let string_length = self.read_u32().min((MAX_MESSAGE_SIZE - 5) as u32);
        // let string = 
        //     self.bytes[self.cursor..(self.cursor + string_length as usize)]
        //     .iter()
        //     .map(|&b| b as char)
        //     .collect();
        self.cursor += string_length as usize;
        string
    }
    pub fn send_to(&mut self, stream: &mut TcpStream) {
        // println!("Old packet size: {}", self.as_bytes().len());
        if self.as_bytes().len() >= MAX_MESSAGE_SIZE {
            // This is the only acceptable place to drain the message, as a packet cannot go over
            // the max message size
            self.bytes.drain(MAX_MESSAGE_SIZE..);
            // println!("New packet size: {}", self.as_bytes().len());
        }
        stream.write(self.as_bytes()).unwrap();
    }
    pub fn reset(&mut self) {
        self.cursor = 0;
    }
    pub fn as_bytes(&mut self) -> &[u8] {
        &self.bytes
    }
}