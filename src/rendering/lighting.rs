//! 光照系统模块
//!
//! 提供完整的PBR光照系统，包括直接光照、全局光照、阴影等

use crate::math::{Vec3, Vec4, Mat4, Quat};
use crate::rendering::{RenderContext, RenderError};
use wgpu::{Device, Queue, BindGroup, BindGroupLayout, Buffer};
use std::collections::HashMap;

/// 光照系统
pub struct LightingSystem {
    /// 光源集合
    lights: HashMap<String, Light>,
    /// 光照探针
    light_probes: HashMap<String, LightProbe>,
    /// 反射探针
    reflection_probes: HashMap<String, ReflectionProbe>,
    /// 阴影系统
    shadow_system: ShadowSystem,
    /// 全局光照系统
    global_illumination: GlobalIllumination,
    /// 光照设置
    settings: LightingSettings,
}

/// 光源
#[derive(Debug, Clone)]
pub struct Light {
    /// 光源ID
    pub id: String,
    /// 光源名称
    pub name: String,
    /// 光源类型
    pub light_type: LightType,
    /// 位置
    pub position: Vec3,
    /// 旋转
    pub rotation: Quat,
    /// 颜色
    pub color: Vec3,
    /// 强度
    pub intensity: f32,
    /// 范围
    pub range: f32,
    /// 角度（聚光灯）
    pub angle: f32,
    /// 阴影设置
    pub shadow_settings: ShadowSettings,
    /// 是否启用
    pub enabled: bool,
}

/// 光源类型
#[derive(Debug, Clone)]
pub enum LightType {
    /// 方向光
    Directional,
    /// 点光源
    Point,
    /// 聚光灯
    Spot,
    /// 区域光
    Area,
    /// 天光
    Sky,
    /// 环境光
    Ambient,
}

/// 阴影设置
#[derive(Debug, Clone)]
pub struct ShadowSettings {
    /// 是否投射阴影
    pub cast_shadows: bool,
    /// 阴影强度
    pub shadow_intensity: f32,
    /// 阴影偏差
    pub shadow_bias: f32,
    /// 阴影法线偏差
    pub shadow_normal_bias: f32,
    /// 阴影分辨率
    pub shadow_resolution: u32,
    /// 阴影距离
    pub shadow_distance: f32,
    /// 阴影淡化距离
    pub shadow_fade_distance: f32,
}

/// 光照探针
#[derive(Debug, Clone)]
pub struct LightProbe {
    /// 探针ID
    pub id: String,
    /// 位置
    pub position: Vec3,
    /// 半径
    pub radius: f32,
    /// 光照数据
    pub light_data: LightProbeData,
    /// 烘焙设置
    pub bake_settings: LightProbeBakeSettings,
}

/// 光照探针数据
#[derive(Debug, Clone)]
pub struct LightProbeData {
    /// 球谐系数
    pub spherical_harmonics: [Vec3; 9],
    /// 环境反射
    pub ambient_reflection: Vec3,
    /// 天光颜色
    pub sky_color: Vec3,
    /// 地面颜色
    pub ground_color: Vec3,
}

/// 光照探针烘焙设置
#[derive(Debug, Clone)]
pub struct LightProbeBakeSettings {
    /// 采样分辨率
    pub sample_resolution: u32,
    /// 采样数量
    pub sample_count: u32,
    /// 烘焙质量
    pub bake_quality: BakeQuality,
    /// 启用间接光照
    pub enable_indirect_lighting: bool,
    /// 启用环境遮挡
    pub enable_ambient_occlusion: bool,
}

/// 反射探针
#[derive(Debug, Clone)]
pub struct ReflectionProbe {
    /// 探针ID
    pub id: String,
    /// 位置
    pub position: Vec3,
    /// 包围盒
    pub bounds: crate::rendering::BoundingBox,
    /// 反射纹理
    pub reflection_texture: Option<wgpu::TextureView>,
    /// 反射强度
    pub intensity: f32,
    /// 刷新模式
    pub refresh_mode: ReflectionRefreshMode,
}

/// 反射刷新模式
#[derive(Debug, Clone)]
pub enum ReflectionRefreshMode {
    /// 实时刷新
    RealTime,
    /// 每帧刷新
    EveryFrame,
    /// 间隔刷新
    Interval { seconds: f32 },
    /// 手动刷新
    Manual,
}

/// 阴影系统
pub struct ShadowSystem {
    /// 阴影贴图集合
    shadow_maps: HashMap<String, ShadowMap>,
    /// 级联阴影贴图
    cascade_shadow_maps: HashMap<String, CascadeShadowMap>,
    /// 阴影设置
    shadow_settings: GlobalShadowSettings,
}

/// 阴影贴图
#[derive(Debug, Clone)]
pub struct ShadowMap {
    /// 光源ID
    pub light_id: String,
    /// 阴影纹理
    pub shadow_texture: wgpu::TextureView,
    /// 阴影相机
    pub shadow_camera: ShadowCamera,
    /// 阴影矩阵
    pub shadow_matrix: Mat4,
    /// 阴影分辨率
    pub resolution: u32,
    /// 阴影类型
    pub shadow_type: ShadowType,
}

/// 阴影相机
#[derive(Debug, Clone)]
pub struct ShadowCamera {
    /// 位置
    pub position: Vec3,
    /// 目标
    pub target: Vec3,
    /// 上方向
    pub up: Vec3,
    /// 投影矩阵
    pub projection_matrix: Mat4,
    /// 视图矩阵
    pub view_matrix: Mat4,
}

/// 级联阴影贴图
#[derive(Debug, Clone)]
pub struct CascadeShadowMap {
    /// 级联数量
    pub cascade_count: u32,
    /// 级联距离
    pub cascade_distances: Vec<f32>,
    /// 级联视图矩阵
    pub cascade_view_matrices: Vec<Mat4>,
    /// 级联投影矩阵
    pub cascade_projection_matrices: Vec<Mat4>,
    /// 级联纹理
    pub cascade_textures: Vec<wgpu::TextureView>,
}

/// 阴影类型
#[derive(Debug, Clone)]
pub enum ShadowType {
    /// 硬阴影
    Hard,
    /// 软阴影
    Soft,
    /// 级联阴影
    Cascaded,
    /// 方差阴影贴图
    VSM,
    /// 矩-moment阴影贴图
    MSM,
}

/// 全局阴影设置
#[derive(Debug, Clone)]
pub struct GlobalShadowSettings {
    /// 阴影距离
    pub shadow_distance: f32,
    /// 阴影淡化
    pub shadow_fade: f32,
    /// 阴影分辨率
    pub shadow_resolution: u32,
    /// 级联数量
    pub cascade_count: u32,
    /// 级联分割
    pub cascade_splits: Vec<f32>,
    /// 阴影过滤
    pub shadow_filter: ShadowFilter,
}

/// 阴影过滤
#[derive(Debug, Clone)]
pub enum ShadowFilter {
    /// 无过滤
    None,
    /// PCF过滤
    PCF { samples: u32 },
    /// VSM过滤
    VSM,
    /// 接触硬化阴影
    ContactHardening,
}

/// 全局光照系统
pub struct GlobalIllumination {
    /// 光照贴图
    lightmaps: HashMap<String, Lightmap>,
    /// 环境光遮挡
    ambient_occlusion: AmbientOcclusion,
    /// 反射系统
    reflection_system: ReflectionSystem,
    /// 烘焙设置
    bake_settings: GIBakeSettings,
}

/// 光照贴图
#[derive(Debug, Clone)]
pub struct Lightmap {
    /// 贴图ID
    pub id: String,
    /// 光照纹理
    pub light_texture: wgpu::TextureView,
    /// 方向纹理
    pub direction_texture: Option<wgpu::TextureView>,
    /// 分辨率
    pub resolution: (u32, u32),
    /// UV坐标
    pub uv_coordinates: Vec<Vec2>,
    /// 光照数据
    pub light_data: Vec<Vec3>,
}

/// 环境光遮挡
#[derive(Debug, Clone)]
pub struct AmbientOcclusion {
    /// AO纹理
    pub ao_texture: wgpu::TextureView,
    /// AO强度
    pub intensity: f32,
    /// AO半径
    pub radius: f32,
    /// AO样本数
    pub sample_count: u32,
    /// AO类型
    pub ao_type: AOType,
}

/// AO类型
#[derive(Debug, Clone)]
pub enum AOType {
    /// 屏幕空间环境光遮挡
    SSAO,
    /// 烘焙的环境光遮挡
    BakedAO,
    /// 实时GI
    RealTimeGI,
}

/// 反射系统
#[derive(Debug, Clone)]
pub struct ReflectionSystem {
    /// 环境贴图
    pub environment_map: Option<wgpu::TextureView>,
    /// 反射探针
    pub reflection_probes: HashMap<String, ReflectionProbe>,
    /// 反射设置
    pub reflection_settings: ReflectionSettings,
}

/// 反射设置
#[derive(Debug, Clone)]
pub struct ReflectionSettings {
    /// 反射分辨率
    pub resolution: u32,
    /// 反射更新频率
    pub update_frequency: f32,
    /// 启用实时反射
    pub enable_real_time: bool,
    /// 反射强度
    pub intensity: f32,
    /// 反射模糊
    pub blur: f32,
}

/// GI烘焙设置
#[derive(Debug, Clone)]
pub struct GIBakeSettings {
    /// 烘焙质量
    pub bake_quality: BakeQuality,
    /// 采样数量
    pub sample_count: u32,
    /// 反弹次数
    pub bounce_count: u32,
    /// 启用直接光照
    pub enable_direct_lighting: bool,
    /// 启用间接光照
    pub enable_indirect_lighting: bool,
    /// 启用环境光遮挡
    pub enable_ambient_occlusion: bool,
}

/// 烘焙质量
#[derive(Debug, Clone)]
pub enum BakeQuality {
    /// 低质量
    Low,
    /// 中等质量
    Medium,
    /// 高质量
    High,
    /// 超高质量
    Ultra,
}

/// 光照设置
#[derive(Debug, Clone)]
pub struct LightingSettings {
    /// 环境光颜色
    pub ambient_color: Vec3,
    /// 环境光强度
    pub ambient_intensity: f32,
    /// 天光颜色
    pub sky_color: Vec3,
    /// 地面颜色
    pub ground_color: Vec3,
    /// 雾颜色
    pub fog_color: Vec3,
    /// 雾密度
    pub fog_density: f32,
    /// 雾开始距离
    pub fog_start: f32,
    /// 雾结束距离
    pub fog_end: f32,
    /// 启用雾效
    pub enable_fog: bool,
    /// 启用色调映射
    pub enable_tonemap: bool,
    /// 曝光值
    pub exposure: f32,
    /// 伽马值
    pub gamma: f32,
}

impl LightingSystem {
    /// 创建新的光照系统
    pub fn new(device: &Device) -> Result<Self, RenderError> {
        Ok(Self {
            lights: HashMap::new(),
            light_probes: HashMap::new(),
            reflection_probes: HashMap::new(),
            shadow_system: ShadowSystem::new(device)?,
            global_illumination: GlobalIllumination::new(device)?,
            settings: LightingSettings::default(),
        })
    }

    /// 添加光源
    pub fn add_light(&mut self, light: Light) {
        self.lights.insert(light.id.clone(), light);
        log::info!("添加光源: {}", light.id);
    }

    /// 移除光源
    pub fn remove_light(&mut self, light_id: &str) {
        self.lights.remove(light_id);
        log::info!("移除光源: {}", light_id);
    }

    /// 获取光源
    pub fn get_light(&self, light_id: &str) -> Option<&Light> {
        self.lights.get(light_id)
    }

    /// 获取光源（可变引用）
    pub fn get_light_mut(&mut self, light_id: &str) -> Option<&mut Light> {
        self.lights.get_mut(light_id)
    }

    /// 添加光照探针
    pub fn add_light_probe(&mut self, probe: LightProbe) {
        self.light_probes.insert(probe.id.clone(), probe);
        log::info!("添加光照探针: {}", probe.id);
    }

    /// 添加反射探针
    pub fn add_reflection_probe(&mut self, probe: ReflectionProbe) {
        self.reflection_probes.insert(probe.id.clone(), probe);
        log::info!("添加反射探针: {}", probe.id);
    }

    /// 更新光照系统
    pub fn update(&mut self, delta_time: f32) {
        // 更新阴影
        self.shadow_system.update(delta_time);

        // 更新全局光照
        self.global_illumination.update(delta_time);

        // 更新反射探针
        self.update_reflection_probes(delta_time);
    }

    /// 渲染阴影
    pub fn render_shadows(&self, context: &mut RenderContext, render_queue: &crate::rendering::RenderQueue) -> Result<(), RenderError> {
        self.shadow_system.render_shadows(context, render_queue)
    }

    /// 渲染光照
    pub fn render_lighting(&self, context: &mut RenderContext, render_queue: &crate::rendering::RenderQueue) -> Result<(), RenderError> {
        // 渲染直接光照
        self.render_direct_lighting(context, render_queue)?;

        // 渲染间接光照
        self.render_indirect_lighting(context, render_queue)?;

        Ok(())
    }

    /// 渲染直接光照
    fn render_direct_lighting(&self, context: &mut RenderContext, render_queue: &crate::rendering::RenderQueue) -> Result<(), RenderError> {
        for light in self.lights.values() {
            if !light.enabled {
                continue;
            }

            match light.light_type {
                LightType::Directional => {
                    self.render_directional_light(context, light)?;
                }
                LightType::Point => {
                    self.render_point_light(context, light)?;
                }
                LightType::Spot => {
                    self.render_spot_light(context, light)?;
                }
                _ => {}
            }
        }

        Ok(())
    }

    /// 渲染间接光照
    fn render_indirect_lighting(&self, context: &mut RenderContext, render_queue: &crate::rendering::RenderQueue) -> Result<(), RenderError> {
        // 渲染光照探针
        for probe in self.light_probes.values() {
            self.render_light_probe(context, probe)?;
        }

        // 渲染环境光遮挡
        self.global_illumination.render_ambient_occlusion(context)?;

        Ok(())
    }

    /// 渲染方向光
    fn render_directional_light(&self, context: &mut RenderContext, light: &Light) -> Result<(), RenderError> {
        // 计算光照矩阵
        let light_direction = light.rotation * Vec3::NEG_Z;
        let light_view = Mat4::look_at_rh(light.position, light.position + light_direction, Vec3::Y);
        let light_projection = Mat4::orthographic_rh_gl(-50.0, 50.0, -50.0, 50.0, 0.1, 100.0);

        // 渲染阴影贴图
        if light.shadow_settings.cast_shadows {
            self.shadow_system.render_directional_shadow(context, light, &light_view, &light_projection)?;
        }

        // 应用光照到着色器
        self.apply_light_to_shader(context, light)?;

        Ok(())
    }

    /// 渲染点光源
    fn render_point_light(&self, context: &mut RenderContext, light: &Light) -> Result<(), RenderError> {
        // 点光源使用立方体阴影贴图
        if light.shadow_settings.cast_shadows {
            self.shadow_system.render_point_shadow(context, light)?;
        }

        self.apply_light_to_shader(context, light)?;
        Ok(())
    }

    /// 渲染聚光灯
    fn render_spot_light(&self, context: &mut RenderContext, light: &Light) -> Result<(), RenderError> {
        // 聚光灯使用透视阴影贴图
        if light.shadow_settings.cast_shadows {
            self.shadow_system.render_spot_shadow(context, light)?;
        }

        self.apply_light_to_shader(context, light)?;
        Ok(())
    }

    /// 渲染光照探针
    fn render_light_probe(&self, context: &mut RenderContext, probe: &LightProbe) -> Result<(), RenderError> {
        // 应用光照探针数据到着色器
        // TODO: 实现光照探针渲染

        Ok(())
    }

    /// 应用光照到着色器
    fn apply_light_to_shader(&self, context: &mut RenderContext, light: &Light) -> Result<(), RenderError> {
        // 更新光照统一缓冲区
        let light_data = self.create_light_uniform_data(light);

        // 更新GPU缓冲区
        context.queue.write_buffer(
            &self.get_light_buffer(),
            0,
            bytemuck::cast_slice(&light_data),
        );

        Ok(())
    }

    /// 创建光照统一数据
    fn create_light_uniform_data(&self, light: &Light) -> Vec<u8> {
        // 根据光源类型创建不同的数据结构
        match light.light_type {
            LightType::Directional => {
                let data = DirectionalLightData {
                    position: light.position.extend(0.0),
                    color: light.color.extend(light.intensity),
                    direction: (light.rotation * Vec3::NEG_Z).extend(0.0),
                    shadow_matrix: Mat4::IDENTITY.to_cols_array(),
                    shadow_settings: light.shadow_settings.to_uniform_data(),
                };
                bytemuck::cast_slice(&[data]).to_vec()
            }
            LightType::Point => {
                let data = PointLightData {
                    position: light.position.extend(0.0),
                    color: light.color.extend(light.intensity),
                    range: light.range,
                    shadow_matrices: [Mat4::IDENTITY; 6].map(|m| m.to_cols_array()),
                };
                bytemuck::cast_slice(&[data]).to_vec()
            }
            LightType::Spot => {
                let data = SpotLightData {
                    position: light.position.extend(0.0),
                    color: light.color.extend(light.intensity),
                    direction: (light.rotation * Vec3::NEG_Z).extend(0.0),
                    range: light.range,
                    angle: light.angle,
                    shadow_matrix: Mat4::IDENTITY.to_cols_array(),
                };
                bytemuck::cast_slice(&[data]).to_vec()
            }
            _ => Vec::new(),
        }
    }

    /// 更新反射探针
    fn update_reflection_probes(&mut self, delta_time: f32) {
        for probe in self.reflection_probes.values_mut() {
            match probe.refresh_mode {
                ReflectionRefreshMode::RealTime => {
                    // 实时更新
                    self.update_reflection_probe(probe);
                }
                ReflectionRefreshMode::EveryFrame => {
                    // 每帧更新
                    self.update_reflection_probe(probe);
                }
                ReflectionRefreshMode::Interval { seconds } => {
                    // 间隔更新
                    probe.update_timer += delta_time;
                    if probe.update_timer >= seconds {
                        self.update_reflection_probe(probe);
                        probe.update_timer = 0.0;
                    }
                }
                ReflectionRefreshMode::Manual => {
                    // 手动更新，不自动更新
                }
            }
        }
    }

    /// 更新单个反射探针
    fn update_reflection_probe(&self, probe: &mut ReflectionProbe) {
        // TODO: 渲染反射探针的立方体贴图
        log::debug!("更新反射探针: {}", probe.id);
    }

    /// 获取光照缓冲区
    fn get_light_buffer(&self) -> &wgpu::Buffer {
        // TODO: 返回光照统一缓冲区
        unimplemented!()
    }

    /// 烘焙光照
    pub fn bake_lighting(&mut self, scene: &crate::scene::Scene) -> Result<(), RenderError> {
        log::info!("开始烘焙光照");

        // 烘焙直接光照
        self.bake_direct_lighting(scene)?;

        // 烘焙间接光照
        self.bake_indirect_lighting(scene)?;

        // 烘焙环境光遮挡
        self.bake_ambient_occlusion(scene)?;

        log::info!("光照烘焙完成");
        Ok(())
    }

    /// 烘焙直接光照
    fn bake_direct_lighting(&mut self, scene: &crate::scene::Scene) -> Result<(), RenderError> {
        // TODO: 实现直接光照烘焙
        Ok(())
    }

    /// 烘焙间接光照
    fn bake_indirect_lighting(&mut self, scene: &crate::scene::Scene) -> Result<(), RenderError> {
        // TODO: 实现间接光照烘焙
        Ok(())
    }

    /// 烘焙环境光遮挡
    fn bake_ambient_occlusion(&mut self, scene: &crate::scene::Scene) -> Result<(), RenderError> {
        // TODO: 实现环境光遮挡烘焙
        Ok(())
    }

    /// 获取光照统计信息
    pub fn get_stats(&self) -> LightingStats {
        LightingStats {
            light_count: self.lights.len(),
            light_probe_count: self.light_probes.len(),
            reflection_probe_count: self.reflection_probes.len(),
            shadow_map_count: self.shadow_system.shadow_maps.len(),
            cascade_shadow_map_count: self.shadow_system.cascade_shadow_maps.len(),
            lightmap_count: self.global_illumination.lightmaps.len(),
        }
    }
}

impl ShadowSystem {
    /// 创建新的阴影系统
    pub fn new(device: &Device) -> Result<Self, RenderError> {
        Ok(Self {
            shadow_maps: HashMap::new(),
            cascade_shadow_maps: HashMap::new(),
            shadow_settings: GlobalShadowSettings::default(),
        })
    }

    /// 渲染方向光阴影
    pub fn render_directional_shadow(&self, context: &mut RenderContext, light: &Light, view_matrix: &Mat4, projection_matrix: &Mat4) -> Result<(), RenderError> {
        // TODO: 实现方向光阴影渲染
        Ok(())
    }

    /// 渲染点光源阴影
    pub fn render_point_shadow(&self, context: &mut RenderContext, light: &Light) -> Result<(), RenderError> {
        // TODO: 实现点光源阴影渲染
        Ok(())
    }

    /// 渲染聚光灯阴影
    pub fn render_spot_shadow(&self, context: &mut RenderContext, light: &Light) -> Result<(), RenderError> {
        // TODO: 实现聚光灯阴影渲染
        Ok(())
    }

    /// 更新阴影
    pub fn update(&mut self, delta_time: f32) {
        // 更新阴影贴图
        for shadow_map in self.shadow_maps.values_mut() {
            // TODO: 更新阴影贴图
        }
    }
}

impl GlobalIllumination {
    /// 创建新的全局光照系统
    pub fn new(device: &Device) -> Result<Self, RenderError> {
        Ok(Self {
            lightmaps: HashMap::new(),
            ambient_occlusion: AmbientOcclusion::new(device)?,
            reflection_system: ReflectionSystem::new(device)?,
            bake_settings: GIBakeSettings::default(),
        })
    }

    /// 更新全局光照
    pub fn update(&mut self, delta_time: f32) {
        // 更新反射系统
        self.reflection_system.update(delta_time);
    }

    /// 渲染环境光遮挡
    pub fn render_ambient_occlusion(&self, context: &mut RenderContext) -> Result<(), RenderError> {
        // TODO: 实现环境光遮挡渲染
        Ok(())
    }
}

impl Default for LightingSettings {
    fn default() -> Self {
        Self {
            ambient_color: Vec3::new(0.1, 0.1, 0.1),
            ambient_intensity: 0.3,
            sky_color: Vec3::new(0.5, 0.7, 1.0),
            ground_color: Vec3::new(0.3, 0.2, 0.1),
            fog_color: Vec3::new(0.5, 0.6, 0.7),
            fog_density: 0.01,
            fog_start: 10.0,
            fog_end: 100.0,
            enable_fog: false,
            enable_tonemap: true,
            exposure: 1.0,
            gamma: 2.2,
        }
    }
}

impl Default for GlobalShadowSettings {
    fn default() -> Self {
        Self {
            shadow_distance: 100.0,
            shadow_fade: 0.8,
            shadow_resolution: 2048,
            cascade_count: 4,
            cascade_splits: vec![0.1, 0.25, 0.5, 1.0],
            shadow_filter: ShadowFilter::PCF { samples: 9 },
        }
    }
}

impl Default for GIBakeSettings {
    fn default() -> Self {
        Self {
            bake_quality: BakeQuality::Medium,
            sample_count: 256,
            bounce_count: 2,
            enable_direct_lighting: true,
            enable_indirect_lighting: true,
            enable_ambient_occlusion: true,
        }
    }
}

/// 光照统计信息
#[derive(Debug, Clone)]
pub struct LightingStats {
    /// 光源数量
    pub light_count: usize,
    /// 光照探针数量
    pub light_probe_count: usize,
    /// 反射探针数量
    pub reflection_probe_count: usize,
    /// 阴影贴图数量
    pub shadow_map_count: usize,
    /// 级联阴影贴图数量
    pub cascade_shadow_map_count: usize,
    /// 光照贴图数量
    pub lightmap_count: usize,
}

// 统一缓冲区数据结构
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct DirectionalLightData {
    pub position: [f32; 4],
    pub color: [f32; 4],
    pub direction: [f32; 4],
    pub shadow_matrix: [[f32; 4]; 4],
    pub shadow_settings: ShadowSettingsData,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct PointLightData {
    pub position: [f32; 4],
    pub color: [f32; 4],
    pub range: f32,
    pub shadow_matrices: [[f32; 4]; 6],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SpotLightData {
    pub position: [f32; 4],
    pub color: [f32; 4],
    pub direction: [f32; 4],
    pub range: f32,
    pub angle: f32,
    pub shadow_matrix: [[f32; 4]; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ShadowSettingsData {
    pub bias: f32,
    pub normal_bias: f32,
    pub intensity: f32,
    pub _padding: f32,
}

impl ShadowSettings {
    /// 转换为统一缓冲区数据
    pub fn to_uniform_data(&self) -> ShadowSettingsData {
        ShadowSettingsData {
            bias: self.shadow_bias,
            normal_bias: self.shadow_normal_bias,
            intensity: self.shadow_intensity,
            _padding: 0.0,
        }
    }
}

impl Light {
    /// 创建方向光
    pub fn directional(name: String, position: Vec3, rotation: Quat, color: Vec3, intensity: f32) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            light_type: LightType::Directional,
            position,
            rotation,
            color,
            intensity,
            range: 1000.0,
            angle: 45.0,
            shadow_settings: ShadowSettings::default(),
            enabled: true,
        }
    }

    /// 创建点光源
    pub fn point(name: String, position: Vec3, color: Vec3, intensity: f32, range: f32) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            light_type: LightType::Point,
            position,
            rotation: Quat::IDENTITY,
            color,
            intensity,
            range,
            angle: 45.0,
            shadow_settings: ShadowSettings::default(),
            enabled: true,
        }
    }

    /// 创建聚光灯
    pub fn spot(name: String, position: Vec3, rotation: Quat, color: Vec3, intensity: f32, range: f32, angle: f32) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            light_type: LightType::Spot,
            position,
            rotation,
            color,
            intensity,
            range,
            angle,
            shadow_settings: ShadowSettings::default(),
            enabled: true,
        }
    }

    /// 获取光源方向
    pub fn direction(&self) -> Vec3 {
        self.rotation * Vec3::NEG_Z
    }

    /// 获取光源前向向量
    pub fn forward(&self) -> Vec3 {
        self.rotation * Vec3::NEG_Z
    }

    /// 获取光源右向量
    pub fn right(&self) -> Vec3 {
        self.rotation * Vec3::X
    }

    /// 获取光源上向量
    pub fn up(&self) -> Vec3 {
        self.rotation * Vec3::Y
    }

    /// 计算光源衰减
    pub fn calculate_attenuation(&self, distance: f32) -> f32 {
        match self.light_type {
            LightType::Directional => 1.0, // 方向光不衰减
            LightType::Point => {
                let attenuation = 1.0 / (1.0 + distance * distance * 0.01);
                attenuation.min(1.0)
            }
            LightType::Spot => {
                let attenuation = 1.0 / (1.0 + distance * distance * 0.01);
                attenuation.min(1.0)
            }
            _ => 1.0,
        }
    }
}

impl Default for ShadowSettings {
    fn default() -> Self {
        Self {
            cast_shadows: true,
            shadow_intensity: 1.0,
            shadow_bias: 0.001,
            shadow_normal_bias: 0.01,
            shadow_resolution: 2048,
            shadow_distance: 100.0,
            shadow_fade_distance: 80.0,
        }
    }
}

impl LightProbe {
    /// 创建新的光照探针
    pub fn new(position: Vec3, radius: f32) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            position,
            radius,
            light_data: LightProbeData::default(),
            bake_settings: LightProbeBakeSettings::default(),
        }
    }

    /// 烘焙光照探针
    pub fn bake(&mut self, lighting_system: &LightingSystem) {
        // TODO: 实现光照探针烘焙
        log::info!("烘焙光照探针: {}", self.id);
    }
}

impl Default for LightProbeData {
    fn default() -> Self {
        Self {
            spherical_harmonics: [Vec3::ZERO; 9],
            ambient_reflection: Vec3::new(0.1, 0.1, 0.1),
            sky_color: Vec3::new(0.5, 0.7, 1.0),
            ground_color: Vec3::new(0.3, 0.2, 0.1),
        }
    }
}

impl Default for LightProbeBakeSettings {
    fn default() -> Self {
        Self {
            sample_resolution: 64,
            sample_count: 256,
            bake_quality: BakeQuality::Medium,
            enable_indirect_lighting: true,
            enable_ambient_occlusion: true,
        }
    }
}

impl ReflectionProbe {
    /// 创建新的反射探针
    pub fn new(position: Vec3, bounds: crate::rendering::BoundingBox) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            position,
            bounds,
            reflection_texture: None,
            intensity: 1.0,
            refresh_mode: ReflectionRefreshMode::Interval { seconds: 1.0 },
        }
    }

    /// 更新计时器
    pub fn update_timer(&mut self, delta_time: f32) {
        // 更新计时器（在LightingSystem中调用）
    }
}

impl AmbientOcclusion {
    /// 创建新的环境光遮挡
    pub fn new(device: &Device) -> Result<Self, RenderError> {
        // TODO: 创建AO纹理和相关资源
        Ok(Self {
            ao_texture: todo!("创建AO纹理"),
            intensity: 1.0,
            radius: 0.5,
            sample_count: 16,
            ao_type: AOType::SSAO,
        })
    }
}

impl ReflectionSystem {
    /// 创建新的反射系统
    pub fn new(device: &Device) -> Result<Self, RenderError> {
        // TODO: 创建环境贴图和相关资源
        Ok(Self {
            environment_map: None,
            reflection_probes: HashMap::new(),
            reflection_settings: ReflectionSettings::default(),
        })
    }

    /// 更新反射系统
    pub fn update(&mut self, delta_time: f32) {
        // 更新反射探针
        for probe in self.reflection_probes.values_mut() {
            // TODO: 更新反射探针
        }
    }
}

impl Default for ReflectionSettings {
    fn default() -> Self {
        Self {
            resolution: 512,
            update_frequency: 1.0,
            enable_real_time: false,
            intensity: 1.0,
            blur: 0.5,
        }
    }
}