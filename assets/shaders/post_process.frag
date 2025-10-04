//! 后期处理片段着色器
//!
//! 提供HDR色调映射、伽马校正、景深、运动模糊等后期效果

#version 450

layout(location = 0) in vec2 v_tex_coord;

layout(set = 0, binding = 0) uniform PostProcessParams {
    float exposure;
    float gamma;
    float bloom_threshold;
    float bloom_intensity;
    float vignette_intensity;
    float chromatic_aberration;
    int enable_tone_mapping;
    int enable_bloom;
    int enable_vignette;
    int enable_chromatic_aberration;
};

layout(set = 1, binding = 0) uniform texture2D scene_texture;
layout(set = 1, binding = 1) uniform texture2D bloom_texture;
layout(set = 1, binding = 2) uniform texture2D depth_texture;

layout(set = 1, binding = 3) uniform sampler texture_sampler;

layout(location = 0) out vec4 f_color;

// 数学常量
const float PI = 3.14159265359;

// ACES色调映射
vec3 aces_tone_mapping(vec3 color, float exposure) {
    // 应用曝光
    color *= exposure;

    // ACES拟合曲线
    float a = 2.51;
    float b = 0.03;
    float c = 2.43;
    float d = 0.59;
    float e = 0.14;

    vec3 mapped = clamp((color * (a * color + b)) / (color * (c * color + d) + e), 0.0, 1.0);

    return mapped;
}

// Reinhard色调映射
vec3 reinhard_tone_mapping(vec3 color, float exposure) {
    color *= exposure;
    return color / (1.0 + color);
}

// 伽马校正
vec3 gamma_correction(vec3 color, float gamma) {
    return pow(color, vec3(1.0 / gamma));
}

// 曝光调节
vec3 adjust_exposure(vec3 color, float exposure) {
    return color * pow(2.0, exposure);
}

// 对比度调节
vec3 adjust_contrast(vec3 color, float contrast) {
    return (color - 0.5) * contrast + 0.5;
}

// 饱和度调节
vec3 adjust_saturation(vec3 color, float saturation) {
    float luminance = dot(color, vec3(0.299, 0.587, 0.114));
    return mix(vec3(luminance), color, saturation);
}

// 暗角效果
vec3 apply_vignette(vec3 color, vec2 uv, float intensity) {
    vec2 center = vec2(0.5, 0.5);
    float dist = distance(uv, center);
    float vignette = 1.0 - dist * intensity;
    vignette = clamp(vignette, 0.0, 1.0);
    return color * vignette;
}

// 色差效果
vec3 apply_chromatic_aberration(vec3 color, vec2 uv, float intensity) {
    vec2 center = vec2(0.5, 0.5);
    vec2 dist = (uv - center) * intensity;

    float r = texture(sampler2D(scene_texture, texture_sampler), uv - dist * 0.5).r;
    float g = texture(sampler2D(scene_texture, texture_sampler), uv).g;
    float b = texture(sampler2D(scene_texture, texture_sampler), uv + dist * 0.5).b;

    return vec3(r, g, b);
}

// 胶片颗粒效果
vec3 apply_film_grain(vec3 color, vec2 uv, float intensity) {
    float random = fract(sin(dot(uv, vec2(12.9898, 78.233))) * 43758.5453);
    vec3 grain = vec3(random) * intensity;
    return color + grain - intensity * 0.5;
}

// 景深模糊（简化版本）
vec3 apply_dof(vec3 color, vec2 uv, float focus_distance, float aperture) {
    // 这里应该实现更复杂的景深效果
    // 暂时返回原色
    return color;
}

void main() {
    vec2 uv = v_tex_coord;

    // 基础颜色采样
    vec3 color = texture(sampler2D(scene_texture, texture_sampler), uv).rgb;

    // 色差效果
    if (enable_chromatic_aberration != 0) {
        color = apply_chromatic_aberration(color, uv, chromatic_aberration);
    }

    // 色调映射
    if (enable_tone_mapping != 0) {
        color = aces_tone_mapping(color, exposure);
    }

    // 伽马校正
    color = gamma_correction(color, gamma);

    // 暗角效果
    if (enable_vignette != 0) {
        color = apply_vignette(color, uv, vignette_intensity);
    }

    // 添加泛光效果
    if (enable_bloom != 0) {
        vec3 bloom_color = texture(sampler2D(bloom_texture, texture_sampler), uv).rgb;
        color += bloom_color * bloom_intensity;
    }

    // 胶片颗粒效果（可选）
    // color = apply_film_grain(color, uv, 0.02);

    // 最终输出
    f_color = vec4(color, 1.0);
}