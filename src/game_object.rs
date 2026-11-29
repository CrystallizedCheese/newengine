use std::time::SystemTime;

use glam::{Quat, Vec3};

#[allow(unused)]
pub struct ObjectState {
    pub id: u32,
    pub name: String,
    pub texture: String,
    pub prev_position: Vec3,
    pub position: Vec3,
    pub velocity: Vec3,
    pub scale: Vec3,
    pub prev_rotation: Quat,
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
        self.state.prev_position = self.state.position;
        self.state.prev_rotation = self.state.rotation;
        // self.state.velocity -= Vec3::new(0.0, 1.0, 0.0);
        // self.state.position += self.state.velocity;
        
    }
}