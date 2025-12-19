use glam::{Quat, Vec2};

#[allow(unused)]
pub struct ObjectState {
    pub id: u32,
    pub name: String,
    pub texture: String,
    pub position: Vec2,
    pub scale: Vec2,
    pub rotation: Quat,
    pub children: Option<Vec<ObjectState>>,
}
pub struct GameObject {
    pub state: ObjectState,
}
pub trait GameObjectBehavior {
    fn fixed_update(&mut self) {}
}
impl GameObjectBehavior for GameObject {
    fn fixed_update(&mut self) {
        
        
    }
}