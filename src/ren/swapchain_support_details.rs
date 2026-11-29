use ash::vk::{self, SurfaceCapabilitiesKHR};

pub struct SwapChainSupportDetails {
    pub capabilities: SurfaceCapabilitiesKHR,
    pub formats: Vec<vk::SurfaceFormatKHR>,
    pub present_modes: Vec<vk::PresentModeKHR>,
}
impl SwapChainSupportDetails {
    pub fn new() -> Self {
        Self {
            capabilities: SurfaceCapabilitiesKHR::default(),
            formats: Vec::new(),//SurfaceFormatKHR::default()
            present_modes: Vec::new(),
        }
    }
}
