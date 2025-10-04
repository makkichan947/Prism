//! 渲染器核心实现
//!
//! 基于wgpu的现代渲染系统

use super::{RenderConfig, RenderError, Camera, Mesh, Material, Texture, Shader, Vertex};
use crate::window::{Window, WindowSize};
use crate::math::{Mat4, Vec3, Vec4, Color};

use wgpu::{
    Device, Queue, Surface, SurfaceConfiguration, RenderPipeline,
    BindGroup, BindGroupLayout, Buffer, ShaderModule, RenderPass,
    CommandEncoder, TextureView, Sampler, TextureFormat,
    PresentMode, CompositeAlphaMode, VertexBufferLayout, ShaderStages,
    BufferUsages, TextureUsages, SamplerBindingType, TextureSampleType,
    ColorTargetState, ColorWrites, BlendState, BlendFactor, BlendOperation,
    FragmentState, VertexState, MultisampleState, PrimitiveState,
    FrontFace, PolygonMode, PrimitiveTopology,
};
use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;

/// 渲染器配置
#[derive(Debug, Clone)]
pub struct RendererConfig {
    /// 背景颜色
    pub clear_color: [f32; 4],
    /// 深度测试启用
    pub depth_test: bool,
    /// 背面剔除启用
    pub backface_culling: bool,
    /// 多重采样级别
    pub sample_count: u32,
    /// 垂直同步模式
    pub present_mode: PresentMode,
    /// 纹理格式
    pub texture_format: TextureFormat,
}

impl Default for RendererConfig {
    fn default() -> Self {
        Self {
            clear_color: [0.1, 0.1, 0.1, 1.0],
            depth_test: true,
            backface_culling: true,
            sample_count: 4,
            present_mode: PresentMode::Fifo,
            texture_format: TextureFormat::Bgra8UnormSrgb,
        }
    }
}

/// 渲染器统计信息
#[derive(Debug, Clone)]
pub struct RenderStats {
    /// 渲染的帧数
    pub frame_count: u64,
    /// 渲染的三角形数量
    pub triangle_count: u64,
    /// 渲染的顶点数量
    pub vertex_count: u64,
    /// 渲染的绘制调用次数
    pub draw_calls: u64,
    /// 渲染耗时（毫秒）
    pub render_time_ms: f32,
}

impl RenderStats {
    pub fn new() -> Self {
        Self {
            frame_count: 0,
            triangle_count: 0,
            vertex_count: 0,
            draw_calls: 0,
            render_time_ms: 0.0,
        }
    }
}

/// 渲染器核心结构
pub struct Renderer {
    /// WGPU设备
    device: Arc<Device>,
    /// WGPU队列
    queue: Arc<Queue>,
    /// 渲染表面
    surface: Surface,
    /// 表面配置
    config: SurfaceConfiguration,
    /// 深度纹理
    depth_texture: Option<(Texture, TextureView)>,
    /// 渲染管道
    render_pipeline: Option<RenderPipeline>,
    /// 绑定组布局
    bind_group_layouts: HashMap<String, BindGroupLayout>,
    /// 着色器模块缓存
    shader_modules: HashMap<String, ShaderModule>,
    /// 材质缓存
    materials: HashMap<String, Arc<Material>>,
    /// 网格缓存
    meshes: HashMap<String, Arc<Mesh>>,
    /// 纹理缓存
    textures: HashMap<String, Arc<Texture>>,
    /// 渲染统计
    stats: RenderStats,
    /// 渲染配置
    config_data: RendererConfig,
}

impl Renderer {
    /// 创建新的渲染器
    pub async fn new(window: Arc<Window>, config: RenderConfig) -> Result<Self, RenderError> {
        // 创建WGPU实例
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            dx12_shader_compiler: Default::default(),
        });

        // 获取表面
        let surface = unsafe { instance.create_surface(window.raw_window_handle().unwrap()) }
            .map_err(|e| RenderError::SurfaceCreationFailed(e.to_string()))?;

        // 请求适配器
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or_else(|| RenderError::DeviceCreationFailed("No suitable GPU adapter found".to_string()))?;

        // 请求设备
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    features: wgpu::Features::empty(),
                    limits: wgpu::Limits::default(),
                    label: None,
                },
                None,
            )
            .await
            .map_err(|e| RenderError::DeviceCreationFailed(e.to_string()))?;

        let device = Arc::new(device);
        let queue = Arc::new(queue);

        // 配置表面
        let size = window.inner_size_physical();
        let config = SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: TextureFormat::Bgra8UnormSrgb,
            width: size.0,
            height: size.1,
            present_mode: PresentMode::Fifo,
            alpha_mode: CompositeAlphaMode::Auto,
            view_formats: vec![TextureFormat::Bgra8UnormSrgb],
        };

        surface.configure(&device, &config);

        // 创建深度纹理
        let depth_texture = create_depth_texture(&device, size.0, size.1, config.format);

        Ok(Self {
            device,
            queue,
            surface,
            config,
            depth_texture,
            render_pipeline: None,
            bind_group_layouts: HashMap::new(),
            shader_modules: HashMap::new(),
            materials: HashMap::new(),
            meshes: HashMap::new(),
            textures: HashMap::new(),
            stats: RenderStats::new(),
            config_data: RendererConfig::default(),
        })
    }

    /// 初始化渲染器
    pub async fn initialize(&mut self) -> Result<(), RenderError> {
        // 创建默认着色器
        self.create_default_shaders().await?;

        // 创建默认渲染管道
        self.create_default_pipeline().await?;

        Ok(())
    }

    /// 渲染帧
    pub async fn render(&mut self) -> Result<(), RenderError> {
        let start_time = std::time::Instant::now();

        // 获取表面纹理
        let output = self.surface
            .get_current_texture()
            .map_err(|e| RenderError::SurfaceCreationFailed(e.to_string()))?;

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // 创建命令编码器
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        // 开始渲染通道
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: self.config_data.clear_color[0] as f64,
                            g: self.config_data.clear_color[1] as f64,
                            b: self.config_data.clear_color[2] as f64,
                            a: self.config_data.clear_color[3] as f64,
                        }),
                        store: true,
                    },
                })],
                depth_stencil_attachment: self.depth_texture.as_ref().map(|(_, view)| {
                    wgpu::RenderPassDepthStencilAttachment {
                        view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: true,
                        }),
                        stencil_ops: None,
                    }
                }),
            });

            // 渲染场景中的对象
            self.render_scene(&mut render_pass).await?;
        }

        // 提交命令
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        // 更新统计信息
        self.stats.frame_count += 1;
        self.stats.render_time_ms = start_time.elapsed().as_secs_f32() * 1000.0;

        Ok(())
    }

    /// 渲染场景
    async fn render_scene<'a>(&'a self, render_pass: &mut RenderPass<'a>) -> Result<(), RenderError> {
        if let Some(pipeline) = &self.render_pipeline {
            render_pass.set_pipeline(pipeline);

            // 渲染所有网格
            for mesh in self.meshes.values() {
                self.render_mesh(render_pass, mesh).await?;
            }

            self.stats.draw_calls += 1;
        }

        Ok(())
    }

    /// 渲染单个网格
    async fn render_mesh<'a>(&'a self, render_pass: &mut RenderPass<'a>, mesh: &Mesh) -> Result<(), RenderError> {
        // 设置顶点缓冲区
        if let Some(vertex_buffer) = &mesh.vertex_buffer {
            render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        }

        // 设置索引缓冲区
        if let Some(index_buffer) = &mesh.index_buffer {
            render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..mesh.index_count, 0, 0..1);
        } else {
            render_pass.draw(0..mesh.vertex_count, 0..1);
        }

        self.stats.vertex_count += mesh.vertex_count as u64;
        self.stats.triangle_count += mesh.index_count as u64 / 3;

        Ok(())
    }

    /// 创建默认着色器
    async fn create_default_shaders(&mut self) -> Result<(), RenderError> {
        // 读取着色器源码
        let vert_source = std::fs::read_to_string("assets/shaders/basic.vert")
            .map_err(|e| RenderError::ShaderCompilationFailed(format!("Failed to read vertex shader: {}", e)))?;

        let frag_source = std::fs::read_to_string("assets/shaders/basic.frag")
            .map_err(|e| RenderError::ShaderCompilationFailed(format!("Failed to read fragment shader: {}", e)))?;

        // 编译顶点着色器
        let vert_module = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Default Vertex Shader"),
            source: wgpu::ShaderSource::Glsl {
                shader: vert_source.into(),
                stage: naga::ShaderStage::Vertex,
                defines: Default::default(),
            },
        });

        // 编译片段着色器
        let frag_module = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Default Fragment Shader"),
            source: wgpu::ShaderSource::Glsl {
                shader: frag_source.into(),
                stage: naga::ShaderStage::Fragment,
                defines: Default::default(),
            },
        });

        self.shader_modules.insert("default_vertex".to_string(), vert_module);
        self.shader_modules.insert("default_fragment".to_string(), frag_module);

        Ok(())
    }

    /// 创建默认渲染管道
    async fn create_default_pipeline(&mut self) -> Result<(), RenderError> {
        if let (Some(vert_module), Some(frag_module)) = (
            self.shader_modules.get("default_vertex"),
            self.shader_modules.get("default_fragment"),
        ) {
            // 创建绑定组布局
            let bind_group_layout = self.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                entries: &[
                    // 相机uniform缓冲区
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: ShaderStages::VERTEX,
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
                        visibility: ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                ],
                label: Some("Camera and Lighting Bind Group Layout"),
            });

            // 创建管道布局
            let pipeline_layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Default Pipeline Layout"),
                bind_group_layouts: &[&bind_group_layout],
                push_constant_ranges: &[],
            });

            // 创建渲染管道
            let render_pipeline = self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Default Render Pipeline"),
                layout: Some(&pipeline_layout),
                vertex: VertexState {
                    module: vert_module,
                    entry_point: "main",
                    buffers: &[Vertex::desc()],
                },
                fragment: Some(FragmentState {
                    module: frag_module,
                    entry_point: "main",
                    targets: &[Some(ColorTargetState {
                        format: self.config.format,
                        blend: Some(BlendState {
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
                        }),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                primitive: PrimitiveState {
                    topology: PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: FrontFace::Ccw,
                    cull_mode: if self.config_data.backface_culling {
                        Some(wgpu::Face::Back)
                    } else {
                        None
                    },
                    polygon_mode: PolygonMode::Fill,
                    unclipped_depth: false,
                    conservative: false,
                },
                depth_stencil: if self.config_data.depth_test {
                    Some(wgpu::DepthStencilState {
                        format: wgpu::TextureFormat::Depth32Float,
                        depth_write_enabled: true,
                        depth_compare: wgpu::CompareFunction::Less,
                        stencil: wgpu::StencilState::default(),
                        bias: wgpu::DepthBiasState::default(),
                    })
                } else {
                    None
                },
                multisample: MultisampleState {
                    count: self.config_data.sample_count,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                multiview: None,
            });

            self.render_pipeline = Some(render_pipeline);
            self.bind_group_layouts.insert("default".to_string(), bind_group_layout);
        }

        Ok(())
    }

    /// 调整窗口大小
    pub fn resize(&mut self, size: WindowSize) {
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);

        // 重新创建深度纹理
        self.depth_texture = create_depth_texture(&self.device, size.width, size.height, self.config.format);
    }

    /// 获取渲染统计信息
    pub fn stats(&self) -> &RenderStats {
        &self.stats
    }

    /// 获取设备引用
    pub fn device(&self) -> &Arc<Device> {
        &self.device
    }

    /// 获取队列引用
    pub fn queue(&self) -> &Arc<Queue> {
        &self.queue
    }

    /// 关闭渲染器
    pub async fn shutdown(&mut self) -> Result<(), RenderError> {
        // 清理资源
        self.materials.clear();
        self.meshes.clear();
        self.textures.clear();
        self.shader_modules.clear();
        self.bind_group_layouts.clear();

        Ok(())
    }
}

/// 创建深度纹理
fn create_depth_texture(device: &Device, width: u32, height: u32, format: TextureFormat) -> Option<(Texture, TextureView)> {
    let size = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };

    let desc = wgpu::TextureDescriptor {
        label: Some("Depth Texture"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    };

    let texture = device.create_texture(&desc);
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

    Some((texture, view))
}

/// 混合组件
struct BlendComponent {
    src_factor: BlendFactor,
    dst_factor: BlendFactor,
    operation: BlendOperation,
}

impl Renderer {
    /// 添加网格到渲染器
    pub fn add_mesh(&mut self, name: String, mesh: Mesh) {
        self.meshes.insert(name, Arc::new(mesh));
    }

    /// 添加材质到渲染器
    pub fn add_material(&mut self, name: String, material: Material) {
        self.materials.insert(name, Arc::new(material));
    }

    /// 添加纹理到渲染器
    pub fn add_texture(&mut self, name: String, texture: Texture) {
        self.textures.insert(name, Arc::new(texture));
    }

    /// 获取网格
    pub fn get_mesh(&self, name: &str) -> Option<&Arc<Mesh>> {
        self.meshes.get(name)
    }

    /// 获取材质
    pub fn get_material(&self, name: &str) -> Option<&Arc<Material>> {
        self.materials.get(name)
    }

    /// 获取纹理
    pub fn get_texture(&self, name: &str) -> Option<&Arc<Texture>> {
        self.textures.get(name)
    }
}

impl Default for Renderer {
    fn default() -> Self {
        // 这是一个异步函数，不能用Default trait
        unimplemented!("Use Renderer::new() instead")
    }
}
