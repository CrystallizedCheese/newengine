use  glam::{self};

#[allow(dead_code)]
pub struct UniformBufferObject {
    //pub model: glam::Mat4,
    pub view: glam::Mat4,
    pub proj: glam::Mat4,
}
impl Default for UniformBufferObject {
    fn default() -> Self {
        Self {
            //model: glam::Mat4::IDENTITY,
            view: glam::Mat4::IDENTITY,
            proj: glam::Mat4::IDENTITY,
        }
    }
}