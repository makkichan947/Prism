//! 渲染管线选择系统
//!
//! 支持多种渲染管线，提供灵活的渲染策略选择

use super::{RenderConfig, RenderError, Camera, Mesh, Material, Texture, Shader};
use crate::math::{Mat4, Vec3, Vec4, Color};

use wgpu::{
    Device, Queue, Surface, RenderPipeline, BindGroup, BindGroupLayout,
    RenderPass, CommandEncoder, TextureView, Sampler, ShaderModule,
    ColorTargetState, ColorWrites, BlendState, BlendFactor, BlendOperation,
    FragmentState, VertexState, MultisampleState, PrimitiveState,
    FrontFace, PolygonMode, PrimitiveTopology, DepthStencilState,
    CompareFunction, StencilState, DepthBiasState,
};
use std::collections::HashMap;
use std::sync::Arc;
use anyhow::Result;

/// 渲染管线类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RenderPipelineType {
    /// 前向渲染管线
    Forward,
    /// 延迟渲染管线
    Deferred,
    /// 光栅化管线
    Rasterization,
    /// 射线追踪管线（准备）
    RayTracing,
    /// 计算管线
    Compute,
    /// 自定义管线
    Custom(String),
}

/// 渲染策略配置
#[derive(Debug, Clone)]
pub struct RenderStrategy {
    /// 管线类型
    pub pipeline_type: RenderPipelineType,
    /// 多重采样级别
    pub sample_count: u32,
    /// 深度测试启用
    pub depth_test: bool,
    /// 模板测试启用
    pub stencil_test: bool,
    /// 背面剔除
    pub backface_culling: bool,
    /// 混合模式
    pub blend_mode: BlendMode,
    /// 着色器变体
    pub shader_variants: HashMap<String, String>,
    /// 渲染特征标志
    pub features: RenderFeatures,
}

impl Default for RenderStrategy {
    fn default() -> Self {
        Self {
            pipeline_type: RenderPipelineType::Forward,
            sample_count: 4,
            depth_test: true,
            stencil_test: false,
            backface_culling: true,
            blend_mode: BlendMode::Opaque,
            shader_variants: HashMap::new(),
            features: RenderFeatures::default(),
        }
    }
}

/// 混合模式
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlendMode {
    /// 不透明
    Opaque,
    /// Alpha混合
    Alpha,
    /// 加法混合
    Additive,
    /// 乘法混合
    Multiply,
    /// 预乘Alpha
    PreMultipliedAlpha,
    /// 自定义混合
    Custom {
        src_color: BlendFactor,
        dst_color: BlendFactor,
        src_alpha: BlendFactor,
        dst_alpha: BlendFactor,
    },
}

/// 渲染特征标志
#[derive(Debug, Clone)]
pub struct RenderFeatures {
    /// HDR渲染
    pub hdr: bool,
    /// 伽马校正
    pub gamma_correction: bool,
    /// 色调映射
    pub tone_mapping: bool,
    /// 抗锯齿
    pub anti_aliasing: bool,
    /// 阴影映射
    pub shadow_mapping: bool,
    /// 环境光遮蔽
    pub ambient_occlusion: bool,
    /// 屏幕空间反射
    pub screen_space_reflections: bool,
    /// 运动模糊
    pub motion_blur: bool,
    /// 景深效果
    pub depth_of_field: bool,
    /// 泛光效果
    pub bloom: bool,
}

impl Default for RenderFeatures {
    fn default() -> Self {
        Self {
            hdr: true,
            gamma_correction: true,
            tone_mapping: true,
            anti_aliasing: true,
            shadow_mapping: false,
            ambient_occlusion: false,
            screen_space_reflections: false,
            motion_blur: false,
            depth_of_field: false,
            bloom: true,
        }
    }
}

/// 渲染管线管理器
pub struct RenderPipelineManager {
    /// WGPU设备
    device: Arc<Device>,
    /// WGPU队列
    queue: Arc<Queue>,
    /// 渲染管线集合
    pipelines: HashMap<RenderPipelineType, RenderPipeline>,
    /// 绑定组布局集合
    bind_group_layouts: HashMap<String, BindGroupLayout>,
    /// 着色器模块集合
    shader_modules: HashMap<String, ShaderModule>,
    /// 当前活跃管线
    active_pipeline: Option<RenderPipelineType>,
    /// 渲染策略集合
    strategies: HashMap<String, RenderStrategy>,
    /// 全局渲染配置
    global_config: RenderConfig,
}

impl RenderPipelineManager {
    /// 创建新的管线管理器
    pub fn new(device: Arc<Device>, queue: Arc<Queue>, config: RenderConfig) -> Self {
        Self {
            device,
            queue,
            pipelines: HashMap::new(),
            bind_group_layouts: HashMap::new(),
            shader_modules: HashMap::new(),
            active_pipeline: None,
            strategies: HashMap::new(),
            global_config: config,
        }
    }

    /// 初始化管线管理器
    pub async fn initialize(&mut self) -> Result<(), RenderError> {
        // 创建基础绑定组布局
        self.create_base_bind_group_layouts().await?;

        // 创建默认管线
        self.create_forward_pipeline().await?;
        self.create_deferred_pipeline().await?;

        // 设置默认管线
        self.set_active_pipeline(RenderPipelineType::Forward)?;

        Ok(())
    }

    /// 创建基础绑定组布局
    async fn create_base_bind_group_layouts(&mut self) -> Result<(), RenderError> {
        // 相机和光照绑定组布局
        let camera_light_layout = self.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                // 相机uniform缓冲区
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                // 光照uniform缓冲区
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
            label: Some("Camera and Lighting Layout"),
        });

        // 材质绑定组布局
        let material_layout = self.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                // 材质uniform缓冲区
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
            label: Some("Material Layout"),
        });

        // 纹理绑定组布局
        let texture_layout = self.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                // 基础颜色纹理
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
                // 采样器
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
            label: Some("Texture Layout"),
        });

        self.bind_group_layouts.insert("camera_light".to_string(), camera_light_layout);
        self.bind_group_layouts.insert("material".to_string(), material_layout);
        self.bind_group_layouts.insert("texture".to_string(), texture_layout);

        Ok(())
    }

    /// 创建前向渲染管线
    async fn create_forward_pipeline(&mut self) -> Result<(), RenderError> {
        // 加载前向渲染着色器
        let vert_shader = self.load_shader("forward.vert", include_str!("../../assets/shaders/forward.vert")).await?;
        let frag_shader = self.load_shader("forward.frag", include_str!("../../assets/shaders/forward.frag")).await?;

        // 创建管线布局
        let pipeline_layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Forward Pipeline Layout"),
            bind_group_layouts: &[
                &self.bind_group_layouts["camera_light"],
                &self.bind_group_layouts["material"],
                &self.bind_group_layouts["texture"],
            ],
            push_constant_ranges: &[],
        });

        // 创建渲染管线
        let pipeline = self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Forward Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &vert_shader,
                entry_point: "main",
                buffers: &[crate::rendering::Vertex::desc()],
            },
            fragment: Some(FragmentState {
                module: &frag_shader,
                entry_point: "main",
                targets: &[Some(ColorTargetState {
                    format: wgpu::TextureFormat::Rgba16Float, // HDR格式
                    blend: Some(BlendState {
                        color: BlendComponent::REPLACE,
                        alpha: BlendComponent::REPLACE,
                    }),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: CompareFunction::Less,
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState {
                count: 4,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });

        self.pipelines.insert(RenderPipelineType::Forward, pipeline);
        Ok(())
    }

    /// 创建延迟渲染管线
    async fn create_deferred_pipeline(&mut self) -> Result<(), RenderError> {
        // 延迟渲染需要多个子管线：G缓冲区、照明、合成
        // 这里简化实现，只创建G缓冲区管线

        let gbuffer_vert = self.load_shader("gbuffer.vert", include_str!("../../assets/shaders/gbuffer.vert")).await?;
        let gbuffer_frag = self.load_shader("gbuffer.frag", include_str!("../../assets/shaders/gbuffer.frag")).await?;

        // G缓冲区管线布局
        let gbuffer_layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("G-Buffer Pipeline Layout"),
            bind_group_layouts: &[
                &self.bind_group_layouts["camera_light"],
                &self.bind_group_layouts["material"],
                &self.bind_group_layouts["texture"],
            ],
            push_constant_ranges: &[],
        });

        // 创建G缓冲区渲染管线
        let gbuffer_pipeline = self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("G-Buffer Render Pipeline"),
            layout: Some(&gbuffer_layout),
            vertex: VertexState {
                module: &gbuffer_vert,
                entry_point: "main",
                buffers: &[crate::rendering::Vertex::desc()],
            },
            fragment: Some(FragmentState {
                module: &gbuffer_frag,
                entry_point: "main",
                targets: &[
                    // 颜色附件
                    Some(ColorTargetState {
                        format: wgpu::TextureFormat::Rgba16Float,
                        blend: Some(BlendState::REPLACE),
                        write_mask: ColorWrites::ALL,
                    }),
                    // 法线附件
                    Some(ColorTargetState {
                        format: wgpu::TextureFormat::Rgba16Float,
                        blend: Some(BlendState::REPLACE),
                        write_mask: ColorWrites::ALL,
                    }),
                    // 材质附件（金属度、粗糙度等）
                    Some(ColorTargetState {
                        format: wgpu::TextureFormat::Rgba16Float,
                        blend: Some(BlendState::REPLACE),
                        write_mask: ColorWrites::ALL,
                    }),
                ],
            }),
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: CompareFunction::Less,
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState {
                count: 4,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });

        self.pipelines.insert(RenderPipelineType::Deferred, gbuffer_pipeline);
        Ok(())
    }

    /// 加载着色器模块
    async fn load_shader(&self, name: &str, source: &str) -> Result<ShaderModule, RenderError> {
        self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(name),
            source: wgpu::ShaderSource::Glsl {
                shader: source.to_string().into(),
                stage: if name.contains("vert") {
                    naga::ShaderStage::Vertex
                } else {
                    naga::ShaderStage::Fragment
                },
                defines: Default::default(),
            },
        });

        // 这里应该实际编译着色器
        // 暂时返回一个空的着色器模块作为占位符
        self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(name),
            source: wgpu::ShaderSource::Wgsl("".into()),
        })
    }

    /// 设置活跃管线
    pub fn set_active_pipeline(&mut self, pipeline_type: RenderPipelineType) -> Result<(), RenderError> {
        if self.pipelines.contains_key(&pipeline_type) {
            self.active_pipeline = Some(pipeline_type);
            Ok(())
        } else {
            Err(RenderError::RenderError(format!("Pipeline {:?} not found", pipeline_type)))
        }
    }

    /// 获取当前活跃管线
    pub fn active_pipeline(&self) -> Option<&RenderPipelineType> {
        self.active_pipeline.as_ref()
    }

    /// 添加渲染策略
    pub fn add_strategy(&mut self, name: String, strategy: RenderStrategy) {
        self.strategies.insert(name, strategy);
    }

    /// 获取渲染策略
    pub fn get_strategy(&self, name: &str) -> Option<&RenderStrategy> {
        self.strategies.get(name)
    }

    /// 应用渲染策略
    pub fn apply_strategy(&mut self, name: &str) -> Result<(), RenderError> {
        if let Some(strategy) = self.strategies.get(name) {
            self.set_active_pipeline(strategy.pipeline_type.clone())?;
            Ok(())
        } else {
            Err(RenderError::RenderError(format!("Strategy '{}' not found", name)))
        }
    }

    /// 创建自定义管线
    pub async fn create_custom_pipeline(
        &mut self,
        name: String,
        vertex_shader: &str,
        fragment_shader: &str,
        strategy: RenderStrategy,
    ) -> Result<(), RenderError> {
        let vert_module = self.load_shader(&format!("{}_vert", name), vertex_shader).await?;
        let frag_module = self.load_shader(&format!("{}_frag", name), fragment_shader).await?;

        // 创建管线布局
        let layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(&format!("{} Pipeline Layout", name)),
            bind_group_layouts: &[
                &self.bind_group_layouts["camera_light"],
                &self.bind_group_layouts["material"],
                &self.bind_group_layouts["texture"],
            ],
            push_constant_ranges: &[],
        });

        // 创建渲染管线
        let pipeline = self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(&format!("{} Render Pipeline", name)),
            layout: Some(&layout),
            vertex: VertexState {
                module: &vert_module,
                entry_point: "main",
                buffers: &[crate::rendering::Vertex::desc()],
            },
            fragment: Some(FragmentState {
                module: &frag_module,
                entry_point: "main",
                targets: &[Some(ColorTargetState {
                    format: wgpu::TextureFormat::Rgba16Float,
                    blend: Some(self.create_blend_state(&strategy.blend_mode)),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: FrontFace::Ccw,
                cull_mode: if strategy.backface_culling {
                    Some(wgpu::Face::Back)
                } else {
                    None
                },
                polygon_mode: PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: if strategy.depth_test {
                Some(DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: true,
                    depth_compare: CompareFunction::Less,
                    stencil: StencilState::default(),
                    bias: DepthBiasState::default(),
                })
            } else {
                None
            },
            multisample: MultisampleState {
                count: strategy.sample_count,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });

        self.pipelines.insert(RenderPipelineType::Custom(name.clone()), pipeline);

        // 保存策略
        self.strategies.insert(name, strategy);

        Ok(())
    }

    /// 创建混合状态
    fn create_blend_state(&self, blend_mode: &BlendMode) -> BlendState {
        match blend_mode {
            BlendMode::Opaque => BlendState::REPLACE,
            BlendMode::Alpha => BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::SrcAlpha,
                    dst_factor: BlendFactor::OneMinusSrcAlpha,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::One,
                    dst_factor: BlendFactor::OneMinusSrcAlpha,
                    operation: BlendOperation::Add,
                },
            },
            BlendMode::Additive => BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::SrcAlpha,
                    dst_factor: BlendFactor::One,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::One,
                    dst_factor: BlendFactor::One,
                    operation: BlendOperation::Add,
                },
            },
            BlendMode::Multiply => BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::DstColor,
                    dst_factor: BlendFactor::Zero,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::One,
                    dst_factor: BlendFactor::OneMinusSrcAlpha,
                    operation: BlendOperation::Add,
                },
            },
            BlendMode::PreMultipliedAlpha => BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::One,
                    dst_factor: BlendFactor::OneMinusSrcAlpha,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::One,
                    dst_factor: BlendFactor::OneMinusSrcAlpha,
                    operation: BlendOperation::Add,
                },
            },
            BlendMode::Custom { src_color, dst_color, src_alpha, dst_alpha } => BlendState {
                color: BlendComponent {
                    src_factor: *src_color,
                    dst_factor: *dst_color,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: *src_alpha,
                    dst_factor: *dst_alpha,
                    operation: BlendOperation::Add,
                },
            },
        }
    }

    /// 获取管线统计信息
    pub fn stats(&self) -> PipelineStats {
        PipelineStats {
            total_pipelines: self.pipelines.len(),
            active_pipeline: self.active_pipeline.clone(),
            total_strategies: self.strategies.len(),
            bind_group_layouts: self.bind_group_layouts.len(),
            shader_modules: self.shader_modules.len(),
        }
    }

    /// 清理管线管理器
    pub async fn shutdown(&mut self) -> Result<(), RenderError> {
        self.pipelines.clear();
        self.bind_group_layouts.clear();
        self.shader_modules.clear();
        self.strategies.clear();
        self.active_pipeline = None;

        Ok(())
    }
}

/// 管线统计信息
#[derive(Debug, Clone)]
pub struct PipelineStats {
    pub total_pipelines: usize,
    pub active_pipeline: Option<RenderPipelineType>,
    pub total_strategies: usize,
    pub bind_group_layouts: usize,
    pub shader_modules: usize,
}

/// 混合组件
struct BlendComponent {
    src_factor: BlendFactor,
    dst_factor: BlendFactor,
    operation: BlendOperation,
}

impl RenderPipelineManager {
    /// 获取管线
    pub fn get_pipeline(&self, pipeline_type: &RenderPipelineType) -> Option<&RenderPipeline> {
        self.pipelines.get(pipeline_type)
    }

    /// 获取绑定组布局
    pub fn get_bind_group_layout(&self, name: &str) -> Option<&BindGroupLayout> {
        self.bind_group_layouts.get(name)
    }

    /// 获取着色器模块
    pub fn get_shader_module(&self, name: &str) -> Option<&ShaderModule> {
        self.shader_modules.get(name)
    }

    /// 列出所有可用管线
    pub fn list_pipelines(&self) -> Vec<&RenderPipelineType> {
        self.pipelines.keys().collect()
    }

    /// 列出所有可用策略
    pub fn list_strategies(&self) -> Vec<&String> {
        self.strategies.keys().collect()
    }
}

impl Default for RenderPipelineManager {
    fn default() -> Self {
        // 这是一个异步函数，不能用Default trait
        unimplemented!("Use RenderPipelineManager::new() instead")
    }
}