use std::{collections::HashMap, sync::{Arc, RwLock}};

use crate::game_object::{GameObject, ObjectState};


pub enum GameToRenMsg {
    SwapchainResize((u32, u32)),
    PreloadTexture(String),
    FreeTexture(String),
    /// This is incredibly expensive, avoid using this at any cost, 
    /// except when syncing threads or closing
    ResetAllTextures,
    StartClose,
}
pub enum RenToGameMsg {
    FinishedClean,
}
pub enum GameToNetMsg {
    Ping,
    Sync(Arc<RwLock<HashMap<u32, GameObject>>>),
}
pub enum NetToGameMsg {
    Ping,
    Sync(Vec<ObjectState>),
}