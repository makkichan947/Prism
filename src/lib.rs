//! # Prism游戏引擎
//!
//! 一个现代的、跨平台的游戏引擎，使用Rust语言构建。
//!
//! ## 核心功能
//! - 3D图形渲染（基于wgpu）
//! - 物理模拟（基于rapier）
//! - 音频处理（基于rodio）
//! - 输入管理
//! - 实体组件系统（基于bevy ECS）
//! - 场景管理
//! - 资源加载系统
//! - 跨平台支持（Windows、macOS、Linux）

#![deny(missing_docs)]
#![warn(clippy::all, clippy::pedantic)]

pub mod core;
pub mod rendering;
pub mod physics;
pub mod audio;
pub mod input;
pub mod ecs;
pub mod scene;
pub mod resources;
pub mod math;
pub mod window;
pub mod utils;

// 重新导出常用类型
pub use core::{Engine, EngineBuilder, Application};
pub use rendering::{Renderer, Camera, Mesh, Material, Texture, Shader};
pub use physics::{PhysicsWorld, RigidBody, Collider};
pub use audio::{AudioEngine, Sound, Music};
pub use input::{InputManager, KeyCode, MouseButton};
pub use ecs::{World, Entity, Component};
pub use scene::{Scene, SceneManager};
pub use resources::{ResourceManager, Asset, Handle};
pub use math::{Vec2, Vec3, Vec4, Mat4, Quat};
pub use window::{Window, WindowBuilder};

use std::error::Error;
use std::fmt;

/// 引擎运行时错误
#[derive(Debug)]
pub enum PrismError {
    /// 初始化错误
    InitializationError(String),
    /// 渲染错误
    RenderError(String),
    /// 物理模拟错误
    PhysicsError(String),
    /// 音频错误
    AudioError(String),
    /// 资源加载错误
    ResourceError(String),
    /// 系统错误
    SystemError(String),
}

impl fmt::Display for PrismError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrismError::InitializationError(msg) => write!(f, "初始化错误: {}", msg),
            PrismError::RenderError(msg) => write!(f, "渲染错误: {}", msg),
            PrismError::PhysicsError(msg) => write!(f, "物理错误: {}", msg),
            PrismError::AudioError(msg) => write!(f, "音频错误: {}", msg),
            PrismError::ResourceError(msg) => write!(f, "资源错误: {}", msg),
            PrismError::SystemError(msg) => write!(f, "系统错误: {}", msg),
        }
    }
}

impl Error for PrismError {}

/// 引擎版本信息
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ENGINE_NAME: &str = "Prism Game Engine";

/// 初始化日志系统
pub fn init_logger() {
    use log::LevelFilter;
    env_logger::Builder::from_default_env()
        .filter_level(LevelFilter::Info)
        .init();
}

/// 获取引擎信息
pub fn get_engine_info() -> String {
    format!("{} v{} - 现代Rust游戏引擎", ENGINE_NAME, VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_info() {
        let info = get_engine_info();
        assert!(info.contains(ENGINE_NAME));
        assert!(info.contains(VERSION));
    }

    #[test]
    fn test_logger_init() {
        // 测试日志初始化不会崩溃
        init_logger();
    }
}