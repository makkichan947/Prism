//! 基础片段着色器
//!
//! 提供基本的Phong光照和纹理采样

#version 450

layout(location = 0) in vec3 v_normal;
layout(location = 1) in vec2 v_tex_coord;
layout(location = 2) in vec4 v_color;
layout(location = 3) in vec3 v_world_position;

layout(set = 0, binding = 1) uniform Lighting {
    vec3 light_position;
    vec3 light_color;
    vec3 ambient_color;
    float light_intensity;
};

layout(set = 2, binding = 0) uniform texture2D diffuse_texture;
layout(set = 2, binding = 1) uniform sampler texture_sampler;

layout(location = 0) out vec4 f_color;

void main() {
    // 纹理采样
    vec4 tex_color = texture(sampler2D(diffuse_texture, texture_sampler), v_tex_coord);

    // 基础颜色（纹理颜色 * 顶点颜色）
    vec4 base_color = tex_color * v_color;

    // 环境光
    vec3 ambient = ambient_color * base_color.rgb;

    // 漫反射光照
    vec3 normal = normalize(v_normal);
    vec3 light_dir = normalize(light_position - v_world_position);
    float diff = max(dot(normal, light_dir), 0.0);
    vec3 diffuse = diff * light_color * base_color.rgb;

    // 最终颜色
    vec3 final_color = ambient + diffuse;
    f_color = vec4(final_color, base_color.a);
}