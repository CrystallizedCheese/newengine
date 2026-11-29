use std::{fmt::Display, net::UdpSocket};

pub fn get_local_ip() -> Result<String, ServerError> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .map_err(|_| 
            ServerError::InvalidLocalIP)?;
    socket.connect("8.8.8.8:80")
        .map_err(|_| 
            ServerError::InvalidLocalIP)?;
    let local_addr = socket.local_addr()
        .map_err(|_| ServerError::InvalidLocalIP)?;
    Ok(local_addr.ip().to_string())
}
#[derive(Debug)]
pub enum ServerError {
    InvalidLocalIP,
    InvalidListenerBind,
    InvalidClientAcception,
}
impl Display for ServerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}