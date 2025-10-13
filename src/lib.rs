//! # Prism游戏引擎
//!
//! 一个现代的、跨平台的游戏引擎，使用Rust语言构建，参考Amethyst架构设计。

#![deny(missing_docs)]
#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::new_without_default, clippy::module_name_repetitions)]

// 核心模块
pub mod core;
pub mod ecs;
pub mod physics;
pub mod audio;
pub mod input;
pub mod math;
pub mod window;
pub mod rendering;
pub mod scene;
pub mod resources;
pub mod utils;

// 条件编译模块（可选功能）
#[cfg(feature = "networking")]
pub mod network;
#[cfg(feature = "ui")]
pub mod ui;
#[cfg(feature = "animation")]
pub mod animation;

// 重新导出主要类型
pub use core::{Engine, EngineBuilder, Application, ApplicationBuilder};
pub use ecs::{World, Entity, Component, System, Query};
pub use physics::{PhysicsWorld, PhysicsEngine, RigidBody, Collider, Joint};
pub use audio::{AudioEngine, AudioSource, AudioListener};
pub use input::{InputManager, InputEvent, KeyCode, MouseButton};
pub use math::{Vec2, Vec3, Vec4, Mat4, Quat};
pub use window::{Window, WindowBuilder};
pub use rendering::{Renderer, Camera, Mesh, Material, Texture, Shader};
pub use scene::{Scene, SceneManager};
pub use resources::{ResourceManager, Asset, Handle};

// 公共prelude
pub mod prelude {
    pub use crate::{
        core::{Engine, EngineBuilder, Application, ApplicationBuilder},
        ecs::{World, Entity, Component, System, Query},
        math::{Vec2, Vec3, Vec4, Mat4, Quat},
        physics::{PhysicsWorld, RigidBody, Collider},
        audio::{AudioEngine, AudioSource},
        input::{InputManager, KeyCode, MouseButton},
        rendering::{Renderer, Camera, Mesh, Material},
        scene::{Scene, SceneManager},
        resources::{ResourceManager, Asset, Handle},
    };
}

// 版本信息
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ENGINE_NAME: &str = "Prism Game Engine";

/// 引擎运行时错误
#[derive(Debug, thiserror::Error)]
pub enum PrismError {
    #[error("引擎初始化失败: {0}")]
    InitializationError(String),

    #[error("渲染错误: {0}")]
    RenderError(String),

    #[error("物理模拟错误: {0}")]
    PhysicsError(String),

    #[error("音频错误: {0}")]
    AudioError(String),

    #[error("输入错误: {0}")]
    InputError(String),

    #[error("资源加载错误: {0}")]
    ResourceError(String),

    #[error("ECS错误: {0}")]
    ECSError(String),

    #[error("系统错误: {0}")]
    SystemError(String),
}

impl Error for PrismError {}

/// 引擎结果类型
pub type Result<T> = std::result::Result<T, PrismError>;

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

/// 启动引擎（简化接口）
pub fn start_logger(default_level: log::LevelFilter) {
    env_logger::Builder::from_default_env()
        .filter_level(default_level)
        .init();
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