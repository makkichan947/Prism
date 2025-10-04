//! PBR片段着色器
//!
//! 基于物理的渲染管线，支持金属度、粗糙度、自发光等特性

#version 450

layout(location = 0) in vec3 v_world_position;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec2 v_tex_coord;
layout(location = 3) in vec3 v_tangent;
layout(location = 4) in vec3 v_bitangent;
layout(location = 5) in vec3 v_view_dir;
layout(location = 6) in vec4 v_clip_position;

layout(set = 0, binding = 1) uniform Lighting {
    vec3 light_position;
    vec3 light_color;
    float light_intensity;
    vec3 ambient_color;
    float ambient_intensity;
    int light_count;
    vec3 light_positions[16];
    vec3 light_colors[16];
    float light_intensities[16];
};

layout(set = 2, binding = 0) uniform Material {
    vec4 base_color;
    float metallic;
    float roughness;
    float emissive_intensity;
    vec3 emissive_color;
    float normal_scale;
    float occlusion_strength;
    int has_base_color_texture;
    int has_metallic_roughness_texture;
    int has_normal_texture;
    int has_emissive_texture;
    int has_occlusion_texture;
};

layout(set = 3, binding = 0) uniform texture2D base_color_texture;
layout(set = 3, binding = 1) uniform texture2D metallic_roughness_texture;
layout(set = 3, binding = 2) uniform texture2D normal_texture;
layout(set = 3, binding = 3) uniform texture2D emissive_texture;
layout(set = 3, binding = 4) uniform texture2D occlusion_texture;

layout(set = 3, binding = 5) uniform sampler texture_sampler;

layout(location = 0) out vec4 f_color;

// 数学常量
const float PI = 3.14159265359;
const float EPSILON = 1e-6;

// PBR函数

// GGX/Trowbridge-Reitz法线分布函数
float distribution_ggx(vec3 N, vec3 H, float roughness) {
    float a = roughness * roughness;
    float a2 = a * a;
    float NdotH = max(dot(N, H), 0.0);
    float NdotH2 = NdotH * NdotH;

    float num = a2;
    float denom = (NdotH2 * (a2 - 1.0) + 1.0);
    denom = PI * denom * denom;

    return num / max(denom, EPSILON);
}

// Schlick-GGX几何阴影函数
float geometry_schlick_ggx(float NdotV, float roughness) {
    float r = (roughness + 1.0);
    float k = (r * r) / 8.0;

    float num = NdotV;
    float denom = NdotV * (1.0 - k) + k;

    return num / denom;
}

// Smith几何阴影函数
float geometry_smith(vec3 N, vec3 V, vec3 L, float roughness) {
    float NdotV = max(dot(N, V), 0.0);
    float NdotL = max(dot(N, L), 0.0);
    float ggx2 = geometry_schlick_ggx(NdotV, roughness);
    float ggx1 = geometry_schlick_ggx(NdotL, roughness);

    return ggx1 * ggx2;
}

// Fresnel-Schlick近似
vec3 fresnel_schlick(float cos_theta, vec3 F0) {
    return F0 + (1.0 - F0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

// 计算菲涅尔反射率
vec3 fresnel_schlick_roughness(float cos_theta, vec3 F0, float roughness) {
    return F0 + (max(vec3(1.0 - roughness), F0) - F0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

// 将sRGB颜色转换为线性空间
vec3 srgb_to_linear(vec3 srgb) {
    return mix(
        srgb / 12.92,
        pow((srgb + 0.055) / 1.055, vec3(2.4)),
        step(0.04045, srgb)
    );
}

// 将线性颜色转换为sRGB空间
vec3 linear_to_srgb(vec3 linear) {
    return mix(
        linear * 12.92,
        1.055 * pow(linear, vec3(1.0 / 2.4)) - 0.055,
        step(0.0031308, linear)
    );
}

void main() {
    // 采样纹理
    vec4 base_color_sample = has_base_color_texture != 0 ?
        texture(sampler2D(base_color_texture, texture_sampler), v_tex_coord) :
        base_color;

    // 转换为线性空间
    vec3 albedo = srgb_to_linear(base_color_sample.rgb);

    // 采样金属度和粗糙度纹理
    vec2 metallic_roughness = has_metallic_roughness_texture != 0 ?
        texture(sampler2D(metallic_roughness_texture, texture_sampler), v_tex_coord).bg :
        vec2(metallic, roughness);

    float metallic = metallic_roughness.x;
    float roughness = metallic_roughness.y;

    // 采样法线纹理
    vec3 normal = v_normal;
    if (has_normal_texture != 0) {
        vec3 tangent_normal = texture(sampler2D(normal_texture, texture_sampler), v_tex_coord).xyz * 2.0 - 1.0;
        tangent_normal.xy *= normal_scale;

        // 创建TBN矩阵
        vec3 T = normalize(v_tangent);
        vec3 B = normalize(v_bitangent);
        vec3 N = normalize(v_normal);
        mat3 TBN = mat3(T, B, N);

        normal = normalize(TBN * tangent_normal);
    }

    // 采样自发光纹理
    vec3 emissive = emissive_intensity * emissive_color;
    if (has_emissive_texture != 0) {
        emissive *= srgb_to_linear(texture(sampler2D(emissive_texture, texture_sampler), v_tex_coord).rgb);
    }

    // 采样遮挡纹理
    float occlusion = 1.0;
    if (has_occlusion_texture != 0) {
        occlusion = mix(1.0, texture(sampler2D(occlusion_texture, texture_sampler), v_tex_coord).r, occlusion_strength);
    }

    // 计算光照
    vec3 N = normalize(normal);
    vec3 V = normalize(v_view_dir);
    vec3 R = reflect(-V, N);

    // 基础反射率（F0）
    vec3 F0 = vec3(0.04);
    F0 = mix(F0, albedo, metallic);

    // 出射辐射度
    vec3 Lo = vec3(0.0);

    // 处理所有光源
    for (int i = 0; i < min(light_count + 1, 17); i++) {
        vec3 light_pos = i == 0 ? light_position : light_positions[i - 1];
        vec3 light_col = i == 0 ? light_color : light_colors[i - 1];
        float light_int = i == 0 ? light_intensity : light_intensities[i - 1];

        // 计算光照向量
        vec3 L = normalize(light_pos - v_world_position);
        vec3 H = normalize(V + L);

        float distance = length(light_pos - v_world_position);
        float attenuation = 1.0 / (distance * distance);
        vec3 radiance = light_col * light_int * attenuation;

        // Cook-Torrance BRDF
        float NDF = distribution_ggx(N, H, roughness);
        float G = geometry_smith(N, V, L, roughness);
        vec3 F = fresnel_schlick(max(dot(H, V), 0.0), F0);

        vec3 kS = F;
        vec3 kD = vec3(1.0) - kS;
        kD *= 1.0 - metallic;

        vec3 numerator = NDF * G * F;
        float denominator = 4.0 * max(dot(N, V), 0.0) * max(dot(N, L), 0.0) + EPSILON;
        vec3 specular = numerator / denominator;

        // 计算漫反射和镜面反射
        float NdotL = max(dot(N, L), 0.0);
        Lo += (kD * albedo / PI + specular) * radiance * NdotL;
    }

    // 添加环境光
    vec3 ambient = ambient_color * ambient_intensity * albedo * occlusion;

    // 合并光照结果
    vec3 color = ambient + Lo + emissive;

    // 应用雾效果（可选）
    float depth = length(v_view_dir);
    float fog_factor = 1.0 - exp(-depth * 0.01);
    vec3 fog_color = vec3(0.5, 0.6, 0.7);
    color = mix(color, fog_color, fog_factor);

    // 转换回sRGB空间
    color = linear_to_srgb(color);

    // 应用透明度
    float alpha = base_color_sample.a;

    f_color = vec4(color, alpha);
}