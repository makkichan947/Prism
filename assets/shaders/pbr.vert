//! PBR顶点着色器
//!
//! 基于物理的渲染管线顶点着色器

#version 450

layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;
layout(location = 2) in vec2 tex_coord;
layout(location = 3) in vec3 tangent;
layout(location = 4) in vec3 bitangent;

layout(set = 0, binding = 0) uniform Camera {
    mat4 view_proj;
    vec3 camera_position;
    float near_plane;
    float far_plane;
};

layout(set = 1, binding = 0) uniform Transform {
    mat4 model;
    mat4 normal_matrix;
};

layout(location = 0) out vec3 v_world_position;
layout(location = 1) out vec3 v_normal;
layout(location = 2) out vec2 v_tex_coord;
layout(location = 3) out vec3 v_tangent;
layout(location = 4) out vec3 v_bitangent;
layout(location = 5) out vec3 v_view_dir;
layout(location = 6) out vec4 v_clip_position;

void main() {
    // 计算世界空间位置
    vec4 world_position = model * vec4(position, 1.0);
    v_world_position = world_position.xyz;

    // 变换法线、切线和副切线到世界空间
    v_normal = normalize((normal_matrix * vec4(normal, 0.0)).xyz);
    v_tangent = normalize((model * vec4(tangent, 0.0)).xyz);
    v_bitangent = normalize((model * vec4(bitangent, 0.0)).xyz);

    // 纹理坐标
    v_tex_coord = tex_coord;

    // 计算视线方向
    v_view_dir = camera_position - v_world_position;

    // 裁剪空间位置
    v_clip_position = view_proj * world_position;
    gl_Position = v_clip_position;
}