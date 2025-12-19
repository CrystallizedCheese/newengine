#version 460
#extension GL_EXT_nonuniform_qualifier : require

layout(set = 0, binding = 1) uniform sampler2D textures[];

layout(location = 0) in vec3 fragColor;
layout(location = 1) in vec2 fragTexCoord;
layout(location = 2) in flat uint texture_index;

layout(location = 0) out vec4 outColor;


void main() {
    outColor = texture(textures[nonuniformEXT(texture_index)], fragTexCoord);
}
