//! 后期处理模块
//!
//! 提供完整的后期处理效果，包括色调映射、泛光、景深等

use crate::math::{Vec2, Vec3, Vec4, Mat4};
use crate::rendering::{RenderContext, RenderError};
use wgpu::{Device, Queue, TextureView, BindGroup, BindGroupLayout};
use std::collections::HashMap;

/// 后期处理系统
pub struct PostProcessSystem {
    /// 后期处理效果集合
    effects: HashMap<String, Box<dyn PostProcessEffect>>,
    /// 后期处理管线
    pipeline: PostProcessPipeline,
    /// 帧缓冲区集合
    framebuffers: HashMap<String, PostProcessFramebuffer>,
    /// 后期处理设置
    settings: PostProcessSettings,
}

/// 后期处理效果trait
pub trait PostProcessEffect: Send + Sync {
    /// 获取效果名称
    fn name(&self) -> &str;

    /// 初始化效果
    fn initialize(&mut self, device: &Device, pipeline: &PostProcessPipeline) -> Result<(), RenderError>;

    /// 应用效果
    fn apply(&self, context: &RenderContext, input: &TextureView, output: &TextureView) -> Result<(), RenderError>;

    /// 获取效果设置
    fn settings(&self) -> &PostProcessEffectSettings;

    /// 获取效果设置（可变引用）
    fn settings_mut(&mut self) -> &mut PostProcessEffectSettings;

    /// 重置效果
    fn reset(&mut self);
}

/// 后期处理效果设置
#[derive(Debug, Clone)]
pub struct PostProcessEffectSettings {
    /// 效果强度
    pub intensity: f32,
    /// 启用状态
    pub enabled: bool,
    /// 质量设置
    pub quality: EffectQuality,
    /// 自定义参数
    pub parameters: HashMap<String, f32>,
}

/// 效果质量
#[derive(Debug, Clone)]
pub enum EffectQuality {
    /// 低质量
    Low,
    /// 中等质量
    Medium,
    /// 高质量
    High,
    /// 超高质量
    Ultra,
}

/// 后期处理管线
pub struct PostProcessPipeline {
    /// 渲染管线
    render_pipeline: wgpu::RenderPipeline,
    /// 绑定组布局
    bind_group_layout: wgpu::BindGroupLayout,
    /// 采样器
    sampler: wgpu::Sampler,
    /// 管线设置
    pipeline_settings: PipelineSettings,
}

/// 管线设置
#[derive(Debug, Clone)]
pub struct PipelineSettings {
    /// 输入纹理格式
    pub input_format: wgpu::TextureFormat,
    /// 输出纹理格式
    pub output_format: wgpu::TextureFormat,
    /// 渲染目标大小
    pub render_target_size: (u32, u32),
    /// 启用深度测试
    pub depth_test: bool,
    /// 启用模板测试
    pub stencil_test: bool,
}

/// 后期处理帧缓冲区
pub struct PostProcessFramebuffer {
    /// 帧缓冲区ID
    pub id: String,
    /// 颜色纹理
    pub color_texture: wgpu::TextureView,
    /// 深度纹理
    pub depth_texture: Option<wgpu::TextureView>,
    /// 分辨率
    pub resolution: (u32, u32),
    /// 格式
    pub format: wgpu::TextureFormat,
}

/// 后期处理设置
#[derive(Debug, Clone)]
pub struct PostProcessSettings {
    /// 启用后期处理
    pub enabled: bool,
    /// 渲染分辨率
    pub render_resolution: (u32, u32),
    /// 输出分辨率
    pub output_resolution: (u32, u32),
    /// 启用HDR
    pub hdr_enabled: bool,
    /// 启用抗锯齿
    pub antialiasing_enabled: bool,
    /// 抗锯齿质量
    pub antialiasing_quality: AntialiasingQuality,
    /// 启用动态分辨率
    pub dynamic_resolution: bool,
    /// 最小分辨率缩放
    pub min_resolution_scale: f32,
    /// 最大分辨率缩放
    pub max_resolution_scale: f32,
}

/// 抗锯齿质量
#[derive(Debug, Clone)]
pub enum AntialiasingQuality {
    /// 关闭
    Off,
    /// FXAA
    FXAA,
    /// MSAA 2x
    MSAA2x,
    /// MSAA 4x
    MSAA4x,
    /// MSAA 8x
    MSAA8x,
    /// TAA
    TAA,
    /// SMAA
    SMAA,
}

/// 色调映射操作符
#[derive(Debug, Clone)]
pub enum TonemapOperator {
    /// 线性色调映射
    Linear,
    /// Reinhard色调映射
    Reinhard,
    /// 扩展Reinhard色调映射
    ReinhardExtended,
    /// ACES色调映射
    ACES,
    /// Hable (Filmic)色调映射
    Hable,
    /// 自定义色调映射
    Custom { function: String },
}

/// 泛光效果
pub struct BloomEffect {
    /// 效果设置
    settings: PostProcessEffectSettings,
    /// 阈值
    threshold: f32,
    /// 强度
    intensity: f32,
    /// 扩散
    diffusion: f32,
    /// 高光提取管线
    highlight_pipeline: Option<wgpu::RenderPipeline>,
    /// 模糊管线
    blur_pipeline: Option<wgpu::RenderPipeline>,
    /// 合成管线
    composite_pipeline: Option<wgpu::RenderPipeline>,
}

/// 景深效果
pub struct DepthOfFieldEffect {
    /// 效果设置
    settings: PostProcessEffectSettings,
    /// 焦点距离
    focus_distance: f32,
    /// 焦点范围
    focus_range: f32,
    /// 模糊强度
    blur_strength: f32,
    /// 光圈大小
    aperture: f32,
    /// 景深管线
    dof_pipeline: Option<wgpu::RenderPipeline>,
}

/// 运动模糊效果
pub struct MotionBlurEffect {
    /// 效果设置
    settings: PostProcessEffectSettings,
    /// 模糊强度
    blur_strength: f32,
    /// 最大样本数
    max_samples: u32,
    /// 运动模糊管线
    motion_blur_pipeline: Option<wgpu::RenderPipeline>,
}

/// 颜色分级效果
pub struct ColorGradingEffect {
    /// 效果设置
    settings: PostProcessEffectSettings,
    /// 对比度
    contrast: f32,
    /// 饱和度
    saturation: f32,
    /// 亮度
    brightness: f32,
    /// 色温
    temperature: f32,
    /// 色调
    tint: f32,
    /// 暗角强度
    vignette_intensity: f32,
    /// 胶片颗粒
    film_grain: f32,
    /// 颜色分级管线
    color_grading_pipeline: Option<wgpu::RenderPipeline>,
}

/// 屏幕空间反射效果
pub struct ScreenSpaceReflectionEffect {
    /// 效果设置
    settings: PostProcessEffectSettings,
    /// 反射强度
    reflection_intensity: f32,
    /// 最大步进数
    max_steps: u32,
    /// 步进大小
    step_size: f32,
    /// 衰减距离
    fade_distance: f32,
    /// SSR管线
    ssr_pipeline: Option<wgpu::RenderPipeline>,
}

/// 环境光遮挡效果
pub struct AmbientOcclusionEffect {
    /// 效果设置
    settings: PostProcessEffectSettings,
    /// AO强度
    intensity: f32,
    /// AO半径
    radius: f32,
    /// 样本数量
    sample_count: u32,
    /// 偏置
    bias: f32,
    /// AO管线
    ao_pipeline: Option<wgpu::RenderPipeline>,
}

/// 抗锯齿效果
pub struct AntialiasingEffect {
    /// 效果设置
    settings: PostProcessEffectSettings,
    /// 抗锯齿类型
    aa_type: AntialiasingType,
    /// 质量设置
    quality: AntialiasingQuality,
    /// 抗锯齿管线
    aa_pipeline: Option<wgpu::RenderPipeline>,
}

/// 抗锯齿类型
#[derive(Debug, Clone)]
pub enum AntialiasingType {
    /// FXAA
    FXAA,
    /// TAA
    TAA,
    /// SMAA
    SMAA,
    /// MSAA
    MSAA,
}

/// 后期处理纹理
pub struct PostProcessTexture {
    /// 纹理ID
    pub id: String,
    /// 纹理视图
    pub texture_view: wgpu::TextureView,
    /// 分辨率
    pub resolution: (u32, u32),
    /// 格式
    pub format: wgpu::TextureFormat,
    /// 是否HDR
    pub is_hdr: bool,
}

/// 后期处理渲染目标
pub struct PostProcessRenderTarget {
    /// 目标ID
    pub id: String,
    /// 颜色纹理
    pub color_texture: PostProcessTexture,
    /// 深度纹理
    pub depth_texture: Option<PostProcessTexture>,
    /// 模板纹理
    pub stencil_texture: Option<PostProcessTexture>,
}

impl PostProcessSystem {
    /// 创建新的后期处理系统
    pub fn new(device: &Device) -> Result<Self, RenderError> {
        Ok(Self {
            effects: HashMap::new(),
            pipeline: PostProcessPipeline::new(device)?,
            framebuffers: HashMap::new(),
            settings: PostProcessSettings::default(),
        })
    }

    /// 添加后期处理效果
    pub fn add_effect(&mut self, effect: Box<dyn PostProcessEffect>) {
        let name = effect.name().to_string();
        self.effects.insert(name.clone(), effect);
        log::info!("添加后期处理效果: {}", name);
    }

    /// 移除后期处理效果
    pub fn remove_effect(&mut self, name: &str) {
        self.effects.remove(name);
        log::info!("移除后期处理效果: {}", name);
    }

    /// 获取效果
    pub fn get_effect(&self, name: &str) -> Option<&dyn PostProcessEffect> {
        self.effects.get(name).map(|e| e.as_ref())
    }

    /// 获取效果（可变引用）
    pub fn get_effect_mut(&mut self, name: &str) -> Option<&mut dyn PostProcessEffect> {
        self.effects.get_mut(name).map(|e| e.as_mut())
    }

    /// 创建帧缓冲区
    pub fn create_framebuffer(&mut self, id: String, resolution: (u32, u32), format: wgpu::TextureFormat) -> Result<String, RenderError> {
        let framebuffer = PostProcessFramebuffer {
            id: id.clone(),
            color_texture: todo!("创建颜色纹理"),
            depth_texture: None,
            resolution,
            format,
        };

        self.framebuffers.insert(id.clone(), framebuffer);
        log::info!("创建后期处理帧缓冲区: {}", id);

        Ok(id)
    }

    /// 应用后期处理
    pub fn apply_post_process(&self, context: &RenderContext, input: &TextureView, output: &TextureView) -> Result<(), RenderError> {
        if !self.settings.enabled {
            return Ok(());
        }

        // 应用所有启用的效果
        for effect in self.effects.values() {
            if effect.settings().enabled {
                effect.apply(context, input, output)?;
            }
        }

        Ok(())
    }

    /// 更新后期处理系统
    pub fn update(&mut self, delta_time: f32) {
        // 更新效果参数
        for effect in self.effects.values_mut() {
            // TODO: 更新效果特定参数
        }
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> PostProcessStats {
        PostProcessStats {
            effect_count: self.effects.len(),
            enabled_effects: self.effects.values().filter(|e| e.settings().enabled).count(),
            framebuffer_count: self.framebuffers.len(),
            render_resolution: self.settings.render_resolution,
            output_resolution: self.settings.output_resolution,
            hdr_enabled: self.settings.hdr_enabled,
        }
    }
}

impl PostProcessPipeline {
    /// 创建新的后期处理管线
    pub fn new(device: &Device) -> Result<Self, RenderError> {
        // 创建绑定组布局
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("PostProcess Bind Group Layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        // 创建采样器
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("PostProcess Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        // 创建渲染管线
        let render_pipeline = todo!("创建后期处理渲染管线");

        Ok(Self {
            render_pipeline,
            bind_group_layout,
            sampler,
            pipeline_settings: PipelineSettings::default(),
        })
    }
}

impl PostProcessEffect for BloomEffect {
    fn name(&self) -> &str {
        "Bloom"
    }

    fn initialize(&mut self, device: &Device, pipeline: &PostProcessPipeline) -> Result<(), RenderError> {
        // TODO: 初始化泛光效果的渲染管线
        Ok(())
    }

    fn apply(&self, context: &RenderContext, input: &TextureView, output: &TextureView) -> Result<(), RenderError> {
        // 应用泛光效果
        // 1. 提取高光
        // 2. 模糊高光
        // 3. 合成到输出

        Ok(())
    }

    fn settings(&self) -> &PostProcessEffectSettings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut PostProcessEffectSettings {
        &mut self.settings
    }

    fn reset(&mut self) {
        self.threshold = 1.0;
        self.intensity = 1.0;
        self.diffusion = 1.0;
    }
}

impl BloomEffect {
    /// 创建新的泛光效果
    pub fn new() -> Self {
        Self {
            settings: PostProcessEffectSettings {
                intensity: 1.0,
                enabled: true,
                quality: EffectQuality::Medium,
                parameters: HashMap::new(),
            },
            threshold: 1.0,
            intensity: 1.0,
            diffusion: 1.0,
            highlight_pipeline: None,
            blur_pipeline: None,
            composite_pipeline: None,
        }
    }

    /// 设置泛光参数
    pub fn set_bloom_params(&mut self, threshold: f32, intensity: f32, diffusion: f32) {
        self.threshold = threshold;
        self.intensity = intensity;
        self.diffusion = diffusion;
    }
}

impl PostProcessEffect for DepthOfFieldEffect {
    fn name(&self) -> &str {
        "DepthOfField"
    }

    fn initialize(&mut self, device: &Device, pipeline: &PostProcessPipeline) -> Result<(), RenderError> {
        // TODO: 初始化景深效果的渲染管线
        Ok(())
    }

    fn apply(&self, context: &RenderContext, input: &TextureView, output: &TextureView) -> Result<(), RenderError> {
        // 应用景深效果
        // 1. 计算散焦图
        // 2. 应用模糊
        // 3. 合成景深

        Ok(())
    }

    fn settings(&self) -> &PostProcessEffectSettings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut PostProcessEffectSettings {
        &mut self.settings
    }

    fn reset(&mut self) {
        self.focus_distance = 10.0;
        self.focus_range = 5.0;
        self.blur_strength = 1.0;
        self.aperture = 2.8;
    }
}

impl DepthOfFieldEffect {
    /// 创建新的景深效果
    pub fn new() -> Self {
        Self {
            settings: PostProcessEffectSettings {
                intensity: 1.0,
                enabled: true,
                quality: EffectQuality::Medium,
                parameters: HashMap::new(),
            },
            focus_distance: 10.0,
            focus_range: 5.0,
            blur_strength: 1.0,
            aperture: 2.8,
            dof_pipeline: None,
        }
    }

    /// 设置景深参数
    pub fn set_dof_params(&mut self, focus_distance: f32, focus_range: f32, blur_strength: f32, aperture: f32) {
        self.focus_distance = focus_distance;
        self.focus_range = focus_range;
        self.blur_strength = blur_strength;
        self.aperture = aperture;
    }
}

impl PostProcessEffect for MotionBlurEffect {
    fn name(&self) -> &str {
        "MotionBlur"
    }

    fn initialize(&mut self, device: &Device, pipeline: &PostProcessPipeline) -> Result<(), RenderError> {
        // TODO: 初始化运动模糊效果的渲染管线
        Ok(())
    }

    fn apply(&self, context: &RenderContext, input: &TextureView, output: &TextureView) -> Result<(), RenderError> {
        // 应用运动模糊效果
        // 1. 计算速度缓冲区
        // 2. 应用运动模糊

        Ok(())
    }

    fn settings(&self) -> &PostProcessEffectSettings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut PostProcessEffectSettings {
        &mut self.settings
    }

    fn reset(&mut self) {
        self.blur_strength = 1.0;
        self.max_samples = 16;
    }
}

impl MotionBlurEffect {
    /// 创建新的运动模糊效果
    pub fn new() -> Self {
        Self {
            settings: PostProcessEffectSettings {
                intensity: 1.0,
                enabled: true,
                quality: EffectQuality::Medium,
                parameters: HashMap::new(),
            },
            blur_strength: 1.0,
            max_samples: 16,
            motion_blur_pipeline: None,
        }
    }

    /// 设置运动模糊参数
    pub fn set_motion_blur_params(&mut self, blur_strength: f32, max_samples: u32) {
        self.blur_strength = blur_strength;
        self.max_samples = max_samples;
    }
}

impl PostProcessEffect for ColorGradingEffect {
    fn name(&self) -> &str {
        "ColorGrading"
    }

    fn initialize(&mut self, device: &Device, pipeline: &PostProcessPipeline) -> Result<(), RenderError> {
        // TODO: 初始化颜色分级效果的渲染管线
        Ok(())
    }

    fn apply(&self, context: &RenderContext, input: &TextureView, output: &TextureView) -> Result<(), RenderError> {
        // 应用颜色分级效果
        // 1. 应用LUT
        // 2. 调整对比度、饱和度、亮度
        // 3. 应用色温和色调

        Ok(())
    }

    fn settings(&self) -> &PostProcessEffectSettings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut PostProcessEffectSettings {
        &mut self.settings
    }

    fn reset(&mut self) {
        self.contrast = 1.0;
        self.saturation = 1.0;
        self.brightness = 0.0;
        self.temperature = 0.0;
        self.tint = 0.0;
        self.vignette_intensity = 0.0;
        self.film_grain = 0.0;
    }
}

impl ColorGradingEffect {
    /// 创建新的颜色分级效果
    pub fn new() -> Self {
        Self {
            settings: PostProcessEffectSettings {
                intensity: 1.0,
                enabled: true,
                quality: EffectQuality::Medium,
                parameters: HashMap::new(),
            },
            contrast: 1.0,
            saturation: 1.0,
            brightness: 0.0,
            temperature: 0.0,
            tint: 0.0,
            vignette_intensity: 0.0,
            film_grain: 0.0,
            color_grading_pipeline: None,
        }
    }

    /// 设置颜色分级参数
    pub fn set_color_grading_params(&mut self, contrast: f32, saturation: f32, brightness: f32,
                                   temperature: f32, tint: f32, vignette: f32, film_grain: f32) {
        self.contrast = contrast;
        self.saturation = saturation;
        self.brightness = brightness;
        self.temperature = temperature;
        self.tint = tint;
        self.vignette_intensity = vignette;
        self.film_grain = film_grain;
    }
}

impl PostProcessEffect for ScreenSpaceReflectionEffect {
    fn name(&self) -> &str {
        "ScreenSpaceReflection"
    }

    fn initialize(&mut self, device: &Device, pipeline: &PostProcessPipeline) -> Result<(), RenderError> {
        // TODO: 初始化屏幕空间反射效果的渲染管线
        Ok(())
    }

    fn apply(&self, context: &RenderContext, input: &TextureView, output: &TextureView) -> Result<(), RenderError> {
        // 应用屏幕空间反射效果
        // 1. 计算反射向量
        // 2. 射线步进
        // 3. 合成反射

        Ok(())
    }

    fn settings(&self) -> &PostProcessEffectSettings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut PostProcessEffectSettings {
        &mut self.settings
    }

    fn reset(&mut self) {
        self.reflection_intensity = 1.0;
        self.max_steps = 64;
        self.step_size = 0.1;
        self.fade_distance = 100.0;
    }
}

impl ScreenSpaceReflectionEffect {
    /// 创建新的屏幕空间反射效果
    pub fn new() -> Self {
        Self {
            settings: PostProcessEffectSettings {
                intensity: 1.0,
                enabled: true,
                quality: EffectQuality::Medium,
                parameters: HashMap::new(),
            },
            reflection_intensity: 1.0,
            max_steps: 64,
            step_size: 0.1,
            fade_distance: 100.0,
            ssr_pipeline: None,
        }
    }

    /// 设置SSR参数
    pub fn set_ssr_params(&mut self, intensity: f32, max_steps: u32, step_size: f32, fade_distance: f32) {
        self.reflection_intensity = intensity;
        self.max_steps = max_steps;
        self.step_size = step_size;
        self.fade_distance = fade_distance;
    }
}

impl PostProcessEffect for AmbientOcclusionEffect {
    fn name(&self) -> &str {
        "AmbientOcclusion"
    }

    fn initialize(&mut self, device: &Device, pipeline: &PostProcessPipeline) -> Result<(), RenderError> {
        // TODO: 初始化环境光遮挡效果的渲染管线
        Ok(())
    }

    fn apply(&self, context: &RenderContext, input: &TextureView, output: &TextureView) -> Result<(), RenderError> {
        // 应用环境光遮挡效果
        // 1. 计算AO
        // 2. 模糊AO
        // 3. 应用到输出

        Ok(())
    }

    fn settings(&self) -> &PostProcessEffectSettings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut PostProcessEffectSettings {
        &mut self.settings
    }

    fn reset(&mut self) {
        self.intensity = 1.0;
        self.radius = 0.5;
        self.sample_count = 16;
        self.bias = 0.01;
    }
}

impl AmbientOcclusionEffect {
    /// 创建新的环境光遮挡效果
    pub fn new() -> Self {
        Self {
            settings: PostProcessEffectSettings {
                intensity: 1.0,
                enabled: true,
                quality: EffectQuality::Medium,
                parameters: HashMap::new(),
            },
            intensity: 1.0,
            radius: 0.5,
            sample_count: 16,
            bias: 0.01,
            ao_pipeline: None,
        }
    }

    /// 设置AO参数
    pub fn set_ao_params(&mut self, intensity: f32, radius: f32, sample_count: u32, bias: f32) {
        self.intensity = intensity;
        self.radius = radius;
        self.sample_count = sample_count;
        self.bias = bias;
    }
}

impl PostProcessEffect for AntialiasingEffect {
    fn name(&self) -> &str {
        "Antialiasing"
    }

    fn initialize(&mut self, device: &Device, pipeline: &PostProcessPipeline) -> Result<(), RenderError> {
        // TODO: 初始化抗锯齿效果的渲染管线
        Ok(())
    }

    fn apply(&self, context: &RenderContext, input: &TextureView, output: &TextureView) -> Result<(), RenderError> {
        // 应用抗锯齿效果
        match self.aa_type {
            AntialiasingType::FXAA => {
                // 应用FXAA
            }
            AntialiasingType::TAA => {
                // 应用TAA
            }
            AntialiasingType::SMAA => {
                // 应用SMAA
            }
            AntialiasingType::MSAA => {
                // MSAA在渲染管线中处理
            }
        }

        Ok(())
    }

    fn settings(&self) -> &PostProcessEffectSettings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut PostProcessEffectSettings {
        &mut self.settings
    }

    fn reset(&mut self) {
        // 重置为默认设置
    }
}

impl AntialiasingEffect {
    /// 创建新的抗锯齿效果
    pub fn new(aa_type: AntialiasingType, quality: AntialiasingQuality) -> Self {
        Self {
            settings: PostProcessEffectSettings {
                intensity: 1.0,
                enabled: true,
                quality: match quality {
                    AntialiasingQuality::Off => EffectQuality::Low,
                    AntialiasingQuality::FXAA => EffectQuality::Medium,
                    AntialiasingQuality::MSAA2x | AntialiasingQuality::MSAA4x => EffectQuality::High,
                    AntialiasingQuality::MSAA8x | AntialiasingQuality::TAA | AntialiasingQuality::SMAA => EffectQuality::Ultra,
                },
                parameters: HashMap::new(),
            },
            aa_type,
            quality,
            aa_pipeline: None,
        }
    }
}

impl Default for PostProcessSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            render_resolution: (1920, 1080),
            output_resolution: (1920, 1080),
            hdr_enabled: true,
            antialiasing_enabled: true,
            antialiasing_quality: AntialiasingQuality::FXAA,
            dynamic_resolution: false,
            min_resolution_scale: 0.5,
            max_resolution_scale: 1.0,
        }
    }
}

impl Default for PipelineSettings {
    fn default() -> Self {
        Self {
            input_format: wgpu::TextureFormat::Rgba16Float,
            output_format: wgpu::TextureFormat::Rgba8UnormSrgb,
            render_target_size: (1920, 1080),
            depth_test: false,
            stencil_test: false,
        }
    }
}

impl Default for PostProcessEffectSettings {
    fn default() -> Self {
        Self {
            intensity: 1.0,
            enabled: true,
            quality: EffectQuality::Medium,
            parameters: HashMap::new(),
        }
    }
}

/// 后期处理统计信息
#[derive(Debug, Clone)]
pub struct PostProcessStats {
    /// 效果数量
    pub effect_count: usize,
    /// 启用的效果数量
    pub enabled_effects: usize,
    /// 帧缓冲区数量
    pub framebuffer_count: usize,
    /// 渲染分辨率
    pub render_resolution: (u32, u32),
    /// 输出分辨率
    pub output_resolution: (u32, u32),
    /// HDR启用状态
    pub hdr_enabled: bool,
}