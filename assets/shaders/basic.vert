//! 基础顶点着色器
//!
//! 提供基本的3D变换和顶点处理

#version 450

layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;
layout(location = 2) in vec2 tex_coord;
layout(location = 3) in vec4 color;

layout(set = 0, binding = 0) uniform Camera {
    mat4 view_proj;
    vec3 camera_position;
};

layout(set = 1, binding = 0) uniform Transform {
    mat4 model;
};

layout(location = 0) out vec3 v_normal;
layout(location = 1) out vec2 v_tex_coord;
layout(location = 2) out vec4 v_color;
layout(location = 3) out vec3 v_world_position;

void main() {
    vec4 world_position = model * vec4(position, 1.0);
    gl_Position = view_proj * world_position;

    v_normal = normalize((model * vec4(normal, 0.0)).xyz);
    v_tex_coord = tex_coord;
    v_color = color;
    v_world_position = world_position.xyz;
}