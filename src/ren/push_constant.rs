use ash::vk;
use glam::{Quat, Vec3};

#[allow(unused)]
#[repr(C)]
pub struct PushConstants {
    pub model: glam::Mat4,
    pub texture_index: u32,
}
impl PushConstants {
    pub fn new(tex_index: u32, pos: glam::Vec2, scale: glam::Vec2, rotation: Quat) -> PushConstants {
        Self {
            model: 
                glam::Mat4::from_scale_rotation_translation(
                    Vec3::new(scale.x, scale.y, 1.0), 
                    rotation, 
                    Vec3::new(pos.x, pos.y, 0.0)
                ),
                // glam::Mat4::from_translation(Vec3::new(pos.x, pos.y, 0.0)) *
                // glam::Mat4::from_scale(Vec3::new(500.0, 500.0, 1.0)),
            texture_index: tex_index,
        }
    }
    pub fn bind(&mut self, 
            device: &ash::Device, 
            command_buffer: vk::CommandBuffer, 
            pipeline_layout: &vk::PipelineLayout,
            ptr: *const u8) {
        unsafe {
            device.cmd_push_constants(
                command_buffer, 
                *pipeline_layout, 
                vk::ShaderStageFlags::VERTEX, 
                0, 
                std::slice::from_raw_parts(
                    ptr, size_of::<PushConstants>()));
        }
    }
}