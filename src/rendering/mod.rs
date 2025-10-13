//! 渲染系统模块
//!
//! 提供完整的渲染管线，包括PBR材质、光照、后期处理等

pub mod renderer;
pub mod camera;
pub mod mesh;
pub mod material;
pub mod texture;
pub mod shader;
pub mod vertex;
pub mod pipeline;
pub mod lighting;
pub mod post_process;

// 重新导出主要类型
pub use renderer::{Renderer, RenderConfig, RenderStats};
pub use camera::{Camera, CameraController, Projection};
pub use mesh::{Mesh, MeshData, VertexBuffer, IndexBuffer};
pub use material::{Material, MaterialInstance, PBRMaterial};
pub use texture::{Texture, TextureData, Sampler};
pub use shader::{Shader, ShaderProgram, ShaderStage};
pub use vertex::{Vertex, VertexLayout, Attribute};
pub use pipeline::{RenderPipeline, PipelineState, RenderPass};
pub use lighting::{Light, LightType, LightingSystem, ShadowMap};
pub use post_process::{PostProcessEffect, PostProcessPipeline, TonemapOperator};

use crate::math::{Vec2, Vec3, Vec4, Mat4, Quat};
use wgpu::{Device, Queue, Surface, SurfaceConfiguration};
use std::collections::HashMap;

/// 渲染错误类型
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("渲染器创建失败: {0}")]
    CreationFailed(String),

    #[error("设备创建失败: {0}")]
    DeviceCreationFailed(String),

    #[error("表面创建失败: {0}")]
    SurfaceCreationFailed(String),

    #[error("着色器编译失败: {0}")]
    ShaderCompilationFailed(String),

    #[error("缓冲区创建失败: {0}")]
    BufferCreationFailed(String),

    #[error("纹理创建失败: {0}")]
    TextureCreationFailed(String),

    #[error("材质创建失败: {0}")]
    MaterialCreationFailed(String),

    #[error("光照计算失败: {0}")]
    LightingError(String),

    #[error("后期处理失败: {0}")]
    PostProcessError(String),
}

/// 渲染配置
#[derive(Debug, Clone)]
pub struct RenderConfig {
    /// 分辨率
    pub resolution: (u32, u32),
    /// VSync启用
    pub vsync: bool,
    /// 多采样抗锯齿
    pub samples: u32,
    /// HDR启用
    pub hdr: bool,
    /// 阴影质量
    pub shadow_quality: ShadowQuality,
    /// 光照质量
    pub lighting_quality: LightingQuality,
    /// 后期处理质量
    pub post_process_quality: PostProcessQuality,
    /// 视锥剔除
    pub frustum_culling: bool,
    /// 遮挡剔除
    pub occlusion_culling: bool,
}

/// 阴影质量
#[derive(Debug, Clone)]
pub enum ShadowQuality {
    /// 关闭
    Off,
    /// 低质量
    Low,
    /// 中等质量
    Medium,
    /// 高质量
    High,
    /// 超高质量
    Ultra,
}

/// 光照质量
#[derive(Debug, Clone)]
pub enum LightingQuality {
    /// 简单光照
    Simple,
    /// 中等光照
    Medium,
    /// 复杂光照
    Complex,
    /// 全局光照
    Global,
}

/// 后期处理质量
#[derive(Debug, Clone)]
pub enum PostProcessQuality {
    /// 关闭
    Off,
    /// 基础后期处理
    Basic,
    /// 完整后期处理
    Full,
    /// 电影级后期处理
    Cinematic,
}

/// 渲染统计信息
#[derive(Debug, Clone)]
pub struct RenderStats {
    /// 渲染的三角形数量
    pub triangles: u32,
    /// 渲染的顶点数量
    pub vertices: u32,
    /// DrawCall数量
    pub draw_calls: u32,
    /// 渲染的网格数量
    pub mesh_count: u32,
    /// 渲染的材质数量
    pub material_count: u32,
    /// 光源数量
    pub light_count: u32,
    /// 阴影贴图数量
    pub shadow_map_count: u32,
    /// 渲染时间（毫秒）
    pub render_time_ms: f32,
    /// GPU内存使用（MB）
    pub gpu_memory_mb: f32,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            resolution: (1920, 1080),
            vsync: true,
            samples: 4,
            hdr: true,
            shadow_quality: ShadowQuality::Medium,
            lighting_quality: LightingQuality::Medium,
            post_process_quality: PostProcessQuality::Basic,
            frustum_culling: true,
            occlusion_culling: false,
        }
    }
}

impl Default for RenderStats {
    fn default() -> Self {
        Self {
            triangles: 0,
            vertices: 0,
            draw_calls: 0,
            mesh_count: 0,
            material_count: 0,
            light_count: 0,
            shadow_map_count: 0,
            render_time_ms: 0.0,
            gpu_memory_mb: 0.0,
        }
    }
}

/// 渲染上下文
pub struct RenderContext {
    /// WGPU设备
    pub device: Device,
    /// WGPU队列
    pub queue: Queue,
    /// 表面配置
    pub surface_config: SurfaceConfiguration,
    /// 渲染目标
    pub render_target: wgpu::TextureView,
    /// 深度纹理
    pub depth_texture: wgpu::TextureView,
    /// 全局绑定组
    pub global_bind_group: wgpu::BindGroup,
    /// 全局绑定组布局
    pub global_bind_group_layout: wgpu::BindGroupLayout,
}

/// 渲染命令
#[derive(Debug, Clone)]
pub enum RenderCommand {
    /// 清除渲染目标
    Clear {
        color: Vec4,
        depth: f32,
        stencil: u32,
    },
    /// 绘制网格
    DrawMesh {
        mesh_handle: String,
        material_handle: String,
        transform: Mat4,
        instances: u32,
    },
    /// 绘制粒子
    DrawParticles {
        particle_system: String,
        count: u32,
    },
    /// 应用后期处理
    ApplyPostProcess {
        effect: String,
        input: String,
        output: String,
    },
    /// 设置渲染目标
    SetRenderTarget {
        target: String,
        clear: bool,
    },
    /// 设置视口
    SetViewport {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
}

/// 渲染队列
pub struct RenderQueue {
    /// 渲染命令列表
    commands: Vec<RenderCommand>,
    /// 排序模式
    sort_mode: RenderSortMode,
    /// 渲染阶段
    render_stages: HashMap<RenderStage, Vec<RenderCommand>>,
}

/// 渲染阶段
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RenderStage {
    /// 阴影渲染
    Shadow,
    /// 深度预通
    DepthPrepass,
    /// 不透明几何体
    OpaqueGeometry,
    /// 天空盒
    Skybox,
    /// 透明几何体
    TransparentGeometry,
    /// 粒子系统
    Particles,
    /// UI渲染
    UI,
    /// 后期处理
    PostProcess,
}

/// 渲染排序模式
#[derive(Debug, Clone)]
pub enum RenderSortMode {
    /// 不排序
    None,
    /// 按材质排序
    ByMaterial,
    /// 按深度排序
    ByDepth,
    /// 按距离排序
    ByDistance,
    /// 自定义排序
    Custom,
}

/// 视锥体
#[derive(Debug, Clone)]
pub struct Frustum {
    /// 视锥体平面
    planes: [Vec4; 6],
    /// 视锥体顶点
    corners: [Vec3; 8],
}

/// 包围球
#[derive(Debug, Clone)]
pub struct BoundingSphere {
    /// 中心点
    pub center: Vec3,
    /// 半径
    pub radius: f32,
}

/// 包围盒
#[derive(Debug, Clone)]
pub struct BoundingBox {
    /// 最小点
    pub min: Vec3,
    /// 最大点
    pub max: Vec3,
}

/// 渲染对象
#[derive(Debug, Clone)]
pub struct RenderObject {
    /// 对象ID
    pub id: String,
    /// 网格ID
    pub mesh_id: String,
    /// 材质ID
    pub material_id: String,
    /// 变换矩阵
    pub transform: Mat4,
    /// 包围盒
    pub bounding_box: BoundingBox,
    /// 渲染层
    pub layer: u32,
    /// 是否投射阴影
    pub cast_shadows: bool,
    /// 是否接收阴影
    pub receive_shadows: bool,
    /// 自定义渲染数据
    pub custom_data: HashMap<String, Vec<u8>>,
}

/// 渲染批次
#[derive(Debug, Clone)]
pub struct RenderBatch {
    /// 批次ID
    pub id: String,
    /// 材质ID
    pub material_id: String,
    /// 渲染对象列表
    pub objects: Vec<String>,
    /// 实例数据
    pub instance_data: Vec<InstanceData>,
    /// 渲染状态
    pub render_state: RenderState,
}

/// 实例数据
#[derive(Debug, Clone)]
pub struct InstanceData {
    /// 变换矩阵
    pub transform: Mat4,
    /// 自定义数据
    pub custom_data: Vec<u8>,
}

/// 渲染状态
#[derive(Debug, Clone)]
pub struct RenderState {
    /// 深度测试
    pub depth_test: bool,
    /// 深度写入
    pub depth_write: bool,
    /// 模板测试
    pub stencil_test: bool,
    /// 混合模式
    pub blend_mode: BlendMode,
    /// 面剔除
    pub culling: CullingMode,
    /// 多边形模式
    pub polygon_mode: PolygonMode,
}

/// 混合模式
#[derive(Debug, Clone)]
pub enum BlendMode {
    /// 不混合
    None,
    /// Alpha混合
    Alpha,
    /// 加法混合
    Additive,
    /// 乘法混合
    Multiply,
    /// 自定义混合
    Custom {
        src_color: wgpu::BlendFactor,
        dst_color: wgpu::BlendFactor,
        src_alpha: wgpu::BlendFactor,
        dst_alpha: wgpu::BlendFactor,
    },
}

/// 面剔除模式
#[derive(Debug, Clone)]
pub enum CullingMode {
    /// 不剔除
    None,
    /// 剔除背面
    Back,
    /// 剔除正面
    Front,
    /// 剔除前后
    Both,
}

/// 多边形模式
#[derive(Debug, Clone)]
pub enum PolygonMode {
    /// 填充
    Fill,
    /// 线框
    Line,
    /// 点
    Point,
}

/// 渲染目标
#[derive(Debug, Clone)]
pub struct RenderTarget {
    /// 目标ID
    pub id: String,
    /// 颜色纹理
    pub color_texture: wgpu::Texture,
    /// 深度纹理
    pub depth_texture: Option<wgpu::Texture>,
    /// 模板纹理
    pub stencil_texture: Option<wgpu::Texture>,
    /// 分辨率
    pub resolution: (u32, u32),
    /// 格式
    pub format: wgpu::TextureFormat,
}

/// 帧缓冲区
#[derive(Debug, Clone)]
pub struct Framebuffer {
    /// 帧缓冲区ID
    pub id: String,
    /// 渲染目标列表
    pub render_targets: Vec<String>,
    /// 清除颜色
    pub clear_color: Vec4,
    /// 清除深度
    pub clear_depth: f32,
    /// 清除模板
    pub clear_stencil: u32,
}

/// 着色器反射信息
#[derive(Debug, Clone)]
pub struct ShaderReflection {
    /// 输入属性
    pub input_attributes: Vec<AttributeInfo>,
    /// 统一变量
    pub uniforms: Vec<UniformInfo>,
    /// 纹理采样器
    pub samplers: Vec<SamplerInfo>,
    /// 存储缓冲区
    pub storage_buffers: Vec<BufferInfo>,
    /// 推送常量
    pub push_constants: Vec<PushConstantInfo>,
}

/// 属性信息
#[derive(Debug, Clone)]
pub struct AttributeInfo {
    /// 属性名称
    pub name: String,
    /// 属性位置
    pub location: u32,
    /// 数据类型
    pub data_type: wgpu::VertexFormat,
    /// 偏移量
    pub offset: u32,
}

/// 统一变量信息
#[derive(Debug, Clone)]
pub struct UniformInfo {
    /// 变量名称
    pub name: String,
    /// 绑定点
    pub binding: u32,
    /// 数据类型
    pub data_type: UniformType,
    /// 数组大小
    pub array_size: Option<u32>,
}

/// 统一变量类型
#[derive(Debug, Clone)]
pub enum UniformType {
    /// 浮点数
    Float,
    /// 整数
    Int,
    /// 无符号整数
    Uint,
    /// 布尔值
    Bool,
    /// 向量2D
    Vec2,
    /// 向量3D
    Vec3,
    /// 向量4D
    Vec4,
    /// 矩阵2x2
    Mat2,
    /// 矩阵3x3
    Mat3,
    /// 矩阵4x4
    Mat4,
    /// 纹理
    Texture,
    /// 采样器
    Sampler,
}

/// 采样器信息
#[derive(Debug, Clone)]
pub struct SamplerInfo {
    /// 采样器名称
    pub name: String,
    /// 绑定点
    pub binding: u32,
    /// 采样器类型
    pub sampler_type: SamplerType,
}

/// 采样器类型
#[derive(Debug, Clone)]
pub enum SamplerType {
    /// 2D纹理采样器
    Sampler2D,
    /// 3D纹理采样器
    Sampler3D,
    /// 立方体纹理采样器
    SamplerCube,
    /// 2D数组纹理采样器
    Sampler2DArray,
}

/// 缓冲区信息
#[derive(Debug, Clone)]
pub struct BufferInfo {
    /// 缓冲区名称
    pub name: String,
    /// 绑定点
    pub binding: u32,
    /// 缓冲区类型
    pub buffer_type: BufferType,
    /// 大小
    pub size: u64,
}

/// 缓冲区类型
#[derive(Debug, Clone)]
pub enum BufferType {
    /// 统一缓冲区
    Uniform,
    /// 存储缓冲区
    Storage,
    /// 只读存储缓冲区
    ReadOnlyStorage,
}

/// 推送常量信息
#[derive(Debug, Clone)]
pub struct PushConstantInfo {
    /// 名称
    pub name: String,
    /// 阶段
    pub stage: wgpu::ShaderStages,
    /// 偏移量
    pub offset: u32,
    /// 大小
    pub size: u32,
}

/// 渲染调试信息
#[derive(Debug, Clone)]
pub struct RenderDebugInfo {
    /// 视锥体
    pub frustum: Option<Frustum>,
    /// 包围盒显示
    pub show_bounding_boxes: bool,
    /// 法线显示
    pub show_normals: bool,
    /// 光源显示
    pub show_lights: bool,
    /// 阴影贴图显示
    pub show_shadow_maps: bool,
    /// 线框模式
    pub wireframe_mode: bool,
    /// 冻结剔除
    pub freeze_culling: bool,
    /// 显示渲染统计
    pub show_stats: bool,
}

/// 渲染优化设置
#[derive(Debug, Clone)]
pub struct RenderOptimization {
    /// LOD启用
    pub lod_enabled: bool,
    /// LOD距离
    pub lod_distances: Vec<f32>,
    /// 实例化渲染
    pub instancing_enabled: bool,
    /// 视锥剔除
    pub frustum_culling_enabled: bool,
    /// 遮挡剔除
    pub occlusion_culling_enabled: bool,
    /// 纹理流式加载
    pub texture_streaming: bool,
    /// 网格LOD
    pub mesh_lod: bool,
    /// 地形LOD
    pub terrain_lod: bool,
}

/// 渲染性能监控
#[derive(Debug, Clone)]
pub struct RenderPerformance {
    /// 帧时间
    pub frame_time_ms: f32,
    /// GPU时间
    pub gpu_time_ms: f32,
    /// CPU时间
    pub cpu_time_ms: f32,
    /// 内存使用
    pub memory_usage_mb: f32,
    /// 带宽使用
    pub bandwidth_usage_mb: f32,
    /// 着色器切换次数
    pub shader_switches: u32,
    /// 纹理切换次数
    pub texture_switches: u32,
    /// 缓冲区更新次数
    pub buffer_updates: u32,
}

impl RenderQueue {
    /// 创建新的渲染队列
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
            sort_mode: RenderSortMode::ByMaterial,
            render_stages: HashMap::new(),
        }
    }

    /// 添加渲染命令
    pub fn add_command(&mut self, command: RenderCommand) {
        self.commands.push(command);
    }

    /// 按阶段组织命令
    pub fn organize_by_stages(&mut self) {
        for command in &self.commands {
            let stage = self.determine_render_stage(command);
            self.render_stages.entry(stage).or_insert_with(Vec::new).push(command.clone());
        }
    }

    /// 确定渲染阶段
    fn determine_render_stage(&self, command: &RenderCommand) -> RenderStage {
        match command {
            RenderCommand::DrawMesh { material_handle, .. } => {
                // 根据材质属性确定阶段
                RenderStage::OpaqueGeometry
            }
            RenderCommand::DrawParticles { .. } => {
                RenderStage::Particles
            }
            RenderCommand::ApplyPostProcess { .. } => {
                RenderStage::PostProcess
            }
            _ => RenderStage::OpaqueGeometry,
        }
    }

    /// 排序渲染命令
    pub fn sort_commands(&mut self) {
        match self.sort_mode {
            RenderSortMode::ByMaterial => {
                // 按材质排序
            }
            RenderSortMode::ByDepth => {
                // 按深度排序
            }
            RenderSortMode::ByDistance => {
                // 按距离排序
            }
            _ => {}
        }
    }
}

impl Frustum {
    /// 创建视锥体
    pub fn from_camera(camera: &Camera, position: Vec3, forward: Vec3, up: Vec3) -> Self {
        let view_matrix = Mat4::look_at_rh(position, position + forward, up);
        let projection_matrix = camera.projection_matrix();

        let view_projection = projection_matrix * view_matrix;

        // 计算视锥体平面和顶点
        let planes = Self::extract_frustum_planes(view_projection);
        let corners = Self::extract_frustum_corners(view_projection);

        Self {
            planes,
            corners,
        }
    }

    /// 提取视锥体平面
    fn extract_frustum_planes(view_projection: Mat4) -> [Vec4; 6] {
        let m = view_projection;

        [
            // 左平面
            Vec4::new(m[0][3] + m[0][0], m[1][3] + m[1][0], m[2][3] + m[2][0], m[3][3] + m[3][0]).normalize(),
            // 右平面
            Vec4::new(m[0][3] - m[0][0], m[1][3] - m[1][0], m[2][3] - m[2][0], m[3][3] - m[3][0]).normalize(),
            // 下平面
            Vec4::new(m[0][3] + m[0][1], m[1][3] + m[1][1], m[2][3] + m[2][1], m[3][3] + m[3][1]).normalize(),
            // 上平面
            Vec4::new(m[0][3] - m[0][1], m[1][3] - m[1][1], m[2][3] - m[2][1], m[3][3] - m[3][1]).normalize(),
            // 近平面
            Vec4::new(m[0][3] + m[0][2], m[1][3] + m[1][2], m[2][3] + m[2][2], m[3][3] + m[3][2]).normalize(),
            // 远平面
            Vec4::new(m[0][3] - m[0][2], m[1][3] - m[1][2], m[2][3] - m[2][2], m[3][3] - m[3][2]).normalize(),
        ]
    }

    /// 提取视锥体顶点
    fn extract_frustum_corners(view_projection: Mat4) -> [Vec3; 8] {
        let inv_view_projection = view_projection.invert().unwrap_or(Mat4::IDENTITY);

        let corners_ndc = [
            Vec4::new(-1.0, -1.0, -1.0, 1.0),
            Vec4::new(1.0, -1.0, -1.0, 1.0),
            Vec4::new(1.0, 1.0, -1.0, 1.0),
            Vec4::new(-1.0, 1.0, -1.0, 1.0),
            Vec4::new(-1.0, -1.0, 1.0, 1.0),
            Vec4::new(1.0, -1.0, 1.0, 1.0),
            Vec4::new(1.0, 1.0, 1.0, 1.0),
            Vec4::new(-1.0, 1.0, 1.0, 1.0),
        ];

        let mut corners = [Vec3::ZERO; 8];
        for (i, corner_ndc) in corners_ndc.iter().enumerate() {
            let corner_world = inv_view_projection * *corner_ndc;
            corners[i] = Vec3::new(
                corner_world.x / corner_world.w,
                corner_world.y / corner_world.w,
                corner_world.z / corner_world.w,
            );
        }

        corners
    }

    /// 检查球体是否在视锥体内
    pub fn contains_sphere(&self, sphere: &BoundingSphere) -> bool {
        for plane in &self.planes {
            let distance = plane.x * sphere.center.x +
                          plane.y * sphere.center.y +
                          plane.z * sphere.center.z +
                          plane.w;

            if distance < -sphere.radius {
                return false;
            }
        }
        true
    }

    /// 检查包围盒是否在视锥体内
    pub fn contains_box(&self, box_: &BoundingBox) -> bool {
        for plane in &self.planes {
            let positive_vertex = Vec3::new(
                if plane.x > 0.0 { box_.max.x } else { box_.min.x },
                if plane.y > 0.0 { box_.max.y } else { box_.min.y },
                if plane.z > 0.0 { box_.max.z } else { box_.min.z },
            );

            let distance = plane.x * positive_vertex.x +
                          plane.y * positive_vertex.y +
                          plane.z * positive_vertex.z +
                          plane.w;

            if distance < 0.0 {
                return false;
            }
        }
        true
    }
}

impl BoundingSphere {
    /// 创建包围球
    pub fn new(center: Vec3, radius: f32) -> Self {
        Self { center, radius }
    }

    /// 从包围盒创建包围球
    pub fn from_box(box_: &BoundingBox) -> Self {
        let center = (box_.min + box_.max) * 0.5;
        let radius = (box_.max - box_.min).length() * 0.5;
        Self::new(center, radius)
    }

    /// 合并两个包围球
    pub fn merge(&self, other: &BoundingSphere) -> Self {
        let distance = self.center.distance(other.center);
        let radius = (self.radius + other.radius + distance) * 0.5;

        let direction = (other.center - self.center).normalize();
        let center = self.center + direction * (radius - self.radius);

        Self::new(center, radius)
    }
}

impl BoundingBox {
    /// 创建包围盒
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    /// 从点列表创建包围盒
    pub fn from_points(points: &[Vec3]) -> Self {
        if points.is_empty() {
            return Self::new(Vec3::ZERO, Vec3::ZERO);
        }

        let mut min = points[0];
        let mut max = points[0];

        for point in points.iter().skip(1) {
            min = min.min(*point);
            max = max.max(*point);
        }

        Self::new(min, max)
    }

    /// 扩展包围盒
    pub fn expand(&mut self, point: Vec3) {
        self.min = self.min.min(point);
        self.max = self.max.max(point);
    }

    /// 合并两个包围盒
    pub fn merge(&self, other: &BoundingBox) -> Self {
        Self::new(self.min.min(other.min), self.max.max(other.max))
    }

    /// 获取中心点
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    /// 获取大小
    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }

    /// 获取体积
    pub fn volume(&self) -> f32 {
        let size = self.size();
        size.x * size.y * size.z
    }

    /// 检查点是否在包围盒内
    pub fn contains_point(&self, point: Vec3) -> bool {
        point.x >= self.min.x && point.x <= self.max.x &&
        point.y >= self.min.y && point.y <= self.max.y &&
        point.z >= self.min.z && point.z <= self.max.z
    }

    /// 检查包围盒是否相交
    pub fn intersects(&self, other: &BoundingBox) -> bool {
        !(self.max.x < other.min.x || other.max.x < self.min.x ||
          self.max.y < other.min.y || other.max.y < self.min.y ||
          self.max.z < other.min.z || other.max.z < self.min.z)
    }

    /// 获取8个顶点
    pub fn corners(&self) -> [Vec3; 8] {
        [
            Vec3::new(self.min.x, self.min.y, self.min.z),
            Vec3::new(self.max.x, self.min.y, self.min.z),
            Vec3::new(self.max.x, self.max.y, self.min.z),
            Vec3::new(self.min.x, self.max.y, self.min.z),
            Vec3::new(self.min.x, self.min.y, self.max.z),
            Vec3::new(self.max.x, self.min.y, self.max.z),
            Vec3::new(self.max.x, self.max.y, self.max.z),
            Vec3::new(self.min.x, self.max.y, self.max.z),
        ]
    }
}

impl Default for RenderQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for RenderDebugInfo {
    fn default() -> Self {
        Self {
            frustum: None,
            show_bounding_boxes: false,
            show_normals: false,
            show_lights: false,
            show_shadow_maps: false,
            wireframe_mode: false,
            freeze_culling: false,
            show_stats: true,
        }
    }
}

impl Default for RenderOptimization {
    fn default() -> Self {
        Self {
            lod_enabled: true,
            lod_distances: vec![10.0, 25.0, 50.0, 100.0],
            instancing_enabled: true,
            frustum_culling_enabled: true,
            occlusion_culling_enabled: false,
            texture_streaming: true,
            mesh_lod: true,
            terrain_lod: true,
        }
    }
}