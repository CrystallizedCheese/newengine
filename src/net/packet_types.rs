
#[repr(u8)]
pub enum PacketType {
    Init = 0,
    Sync = 1,
    Chat = 2,
    Info = 3,
}