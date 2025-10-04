//! 核心引擎模块
//!
//! 提供引擎的核心功能，包括引擎生命周期管理、配置和应用程序框架。

pub mod engine;
pub mod application;
pub mod config;

// 重新导出核心类型
pub use engine::{Engine, EngineBuilder};
pub use application::{Application, ApplicationState};
pub use config::{EngineConfig, WindowConfig, RenderConfig};

use std::time::{Duration, Instant};

/// 引擎运行状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineState {
    /// 引擎初始化中
    Initializing,
    /// 引擎运行中
    Running,
    /// 引擎暂停
    Paused,
    /// 引擎停止
    Stopped,
}

/// 帧率信息
#[derive(Debug, Clone)]
pub struct FrameInfo {
    /// 帧号
    pub frame_number: u64,
    /// 帧时间
    pub frame_time: Duration,
    /// 帧率（FPS）
    pub fps: f32,
    /// 上一帧的时间
    pub last_frame_time: Instant,
}

impl FrameInfo {
    /// 创建新的帧信息
    pub fn new(frame_number: u64, frame_time: Duration, fps: f32) -> Self {
        Self {
            frame_number,
            frame_time,
            fps,
            last_frame_time: Instant::now(),
        }
    }
}

/// 引擎事件
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// 窗口大小改变
    WindowResized { width: u32, height: u32 },
    /// 窗口获得焦点
    WindowFocused,
    /// 窗口失去焦点
    WindowLostFocus,
    /// 引擎暂停
    Paused,
    /// 引擎恢复
    Resumed,
    /// 帧更新
    FrameUpdate(FrameInfo),
    /// 自定义事件
    Custom(String),
}

/// 引擎统计信息
#[derive(Debug, Clone)]
pub struct EngineStats {
    /// 总帧数
    pub total_frames: u64,
    /// 平均帧率
    pub average_fps: f32,
    /// 内存使用量（字节）
    pub memory_usage: u64,
    /// 渲染调用次数
    pub render_calls: u64,
    /// 物理模拟步数
    pub physics_steps: u64,
}

impl EngineStats {
    /// 创建新的统计信息
    pub fn new() -> Self {
        Self {
            total_frames: 0,
            average_fps: 0.0,
            memory_usage: 0,
            render_calls: 0,
            physics_steps: 0,
        }
    }

    /// 更新统计信息
    pub fn update(&mut self, frame_info: &FrameInfo) {
        self.total_frames = frame_info.frame_number;

        // 简单的移动平均计算
        const ALPHA: f32 = 0.1;
        self.average_fps = self.average_fps * (1.0 - ALPHA) + frame_info.fps * ALPHA;
    }
}

impl Default for EngineStats {
    fn default() -> Self {
        Self::new()
    }
}