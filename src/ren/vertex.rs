use std::mem::offset_of;

use ash::vk;
use glam;

#[derive(Clone)]
pub struct Vertex {
    pub position: glam::Vec3,
    pub color: glam::Vec3,
    pub tex_coord: glam::Vec2
} impl Default for Vertex {
    fn default() -> Self {
        Self {
            position: glam::vec3(0.0, 0.0, 0.0),
            color: glam::vec3(0.0, 0.0, 0.0),
            tex_coord: glam::vec2(0.0, 0.0),
        }
    }
}
impl Vertex {
    #[allow(unused)]
    pub fn standard_vertices() -> Vec<Vertex> {
        [
            Self {
                position: glam::vec3(-0.5, -0.5, 0.0),
                color: glam::vec3(1.0, 0.0, 0.0),
                tex_coord: glam::vec2(1.0, 0.0),
            },
            Self {
                position: glam::vec3(0.5, -0.5, 0.0),
                color: glam::vec3(0.0, 1.0, 0.0),
                tex_coord: glam::vec2(0.0, 0.0),
            },
            Self {
                position: glam::vec3(0.5, 0.5, 0.0),
                color: glam::vec3(0.0, 0.0, 1.0),
                tex_coord: glam::vec2(0.0, 1.0),
            },
            Self {
                position: glam::vec3(-0.5, 0.5, 0.0),
                color: glam::vec3(1.0, 1.0, 1.0),
                tex_coord: glam::vec2(1.0, 1.0),
            }
        ].to_vec()
    }
    #[allow(unused)]
    pub fn offset_vertices() -> Vec<Vertex> {
        [
            Self {
                position: glam::vec3(0.0, -1.0, 0.0),
                color: glam::vec3(1.0, 0.0, 0.0),
                tex_coord: glam::vec2(1.0, 0.0),
            },
            Self {
                position: glam::vec3(1.0, -1.0, 0.0),
                color: glam::vec3(0.0, 1.0, 0.0),
                tex_coord: glam::vec2(0.0, 0.0),
            },
            Self {
                position: glam::vec3(1.0, 0.0, 0.0),
                color: glam::vec3(0.0, 0.0, 1.0),
                tex_coord: glam::vec2(0.0, 1.0),
            },
            Self {
                position: glam::vec3(0.0, 0.0, 0.0),
                color: glam::vec3(1.0, 1.0, 1.0),
                tex_coord: glam::vec2(1.0, 1.0),
            }
        ].to_vec()
    }
    pub fn get_size_of() -> u32 {
        size_of::<Vertex>() as u32
    }
    pub fn get_binding_description() -> vk::VertexInputBindingDescription {
        vk::VertexInputBindingDescription::default()
            .binding(0)
            .stride(Vertex::get_size_of())
            .input_rate(vk::VertexInputRate::VERTEX)
    }
    pub fn get_attribute_descriptions() -> [vk::VertexInputAttributeDescription; 3] {
        [
            vk::VertexInputAttributeDescription::default()
                .binding(0)
                .location(0)
                .format(vk::Format::R32G32B32_SFLOAT)
                .offset(offset_of!(Vertex, position) as u32),
            vk::VertexInputAttributeDescription::default()
                .binding(0)
                .location(1)
                .format(vk::Format::R32G32B32_SFLOAT)
                .offset(offset_of!(Vertex, color) as u32),
            vk::VertexInputAttributeDescription::default()
                .binding(0)
                .location(2)
                .format(vk::Format::R32G32_SFLOAT)
                .offset(offset_of!(Vertex, tex_coord) as u32)
        ]
    }
}