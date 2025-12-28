// DEBUG CONSTANTS


pub const DO_DEBUG: bool =                  true;


// Vulkan only debug info
pub const V_VALIDATION_LAYERS: bool =       true && DO_DEBUG;

pub const V_PRINT_START_INFO: bool =        false && DO_DEBUG;
pub const V_PRINT_END: bool =               false && DO_DEBUG;
pub const V_PRINT_DESCRIPTOR_SETS: bool =   false && DO_DEBUG;
pub const V_PRINT_SWAPCHAIN_RESIZE: bool =  false && DO_DEBUG;
pub const V_PRINT_FPS: bool =               false && DO_DEBUG;
pub const V_PRINT_SURFACE_RECRATION: bool = false && DO_DEBUG;


// Gameplay debug info
pub const PRINT_FPS: bool =                 false && DO_DEBUG;
pub const PRINT_FRAME_COUNT: bool =         false && DO_DEBUG;
pub const PRINT_FIXED_FRAME_COUNT: bool =   false && DO_DEBUG;
pub const PRINT_TIME: bool =                false && DO_DEBUG;
pub const PRINT_OBJ_CREATION: bool =        false && DO_DEBUG;
pub const PRINT_OBJ_DESTRUCTION: bool =     false && DO_DEBUG;