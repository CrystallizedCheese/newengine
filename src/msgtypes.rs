use std::{collections::HashMap, sync::{Arc, RwLock}};

use crate::game_object::{GameObject, ObjectState};


pub enum GameToRenMsg {
    SwapchainResize((u32, u32)),
    PreloadTexture(String),
    FreeTexture(String),
    StartClose,
}
pub enum RenToGameMsg {
    FinishedClean,
}
pub enum GameToNetMsg {
    Sync(Arc<RwLock<HashMap<u32, GameObject>>>),
}
pub enum NetToGameMsg {
    Ping,
    Sync(Vec<ObjectState>),
}