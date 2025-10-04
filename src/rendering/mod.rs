//! 渲染系统模块
//!
//! 提供3D图形渲染功能，基于wgpu库

pub mod renderer;
pub mod camera;
pub mod mesh;
pub mod material;
pub mod texture;
pub mod shader;
pub mod vertex;

// 重新导出主要类型
pub use renderer::{Renderer, RenderConfig};
pub use camera::Camera;
pub use mesh::Mesh;
pub use material::Material;
pub use texture::Texture;
pub use shader::Shader;
pub use vertex::Vertex;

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
}