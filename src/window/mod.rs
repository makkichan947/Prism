//! 窗口管理模块
//!
//! 提供跨平台的窗口创建、事件处理和显示管理功能。

pub mod window;
pub mod events;
pub mod config;

// 重新导出主要类型
pub use window::{Window, WindowBuilder};
pub use events::{Event, WindowEvent, KeyboardEvent, MouseEvent, EventLoop};
pub use config::{WindowConfig, FullscreenMode};

use std::time::{Duration, Instant};
use anyhow::Result;

/// 窗口大小
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSize {
    /// 宽度（像素）
    pub width: u32,
    /// 高度（像素）
    pub height: u32,
}

impl WindowSize {
    /// 创建新的窗口大小
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// 720p分辨率
    pub const fn hd_720p() -> Self {
        Self::new(1280, 720)
    }

    /// 1080p分辨率
    pub const fn hd_1080p() -> Self {
        Self::new(1920, 1080)
    }

    /// 4K分辨率
    pub const fn hd_4k() -> Self {
        Self::new(3840, 2160)
    }

    /// 宽高比
    pub fn aspect_ratio(self) -> f32 {
        self.width as f32 / self.height as f32
    }

    /// 是否为纵向窗口
    pub fn is_portrait(self) -> bool {
        self.height > self.width
    }

    /// 是否为横向窗口
    pub fn is_landscape(self) -> bool {
        self.width >= self.height
    }
}

impl Default for WindowSize {
    fn default() -> Self {
        Self::hd_720p()
    }
}

impl From<(u32, u32)> for WindowSize {
    fn from((width, height): (u32, u32)) -> Self {
        Self::new(width, height)
    }
}

impl From<WindowSize> for (u32, u32) {
    fn from(size: WindowSize) -> Self {
        (size.width, size.height)
    }
}

/// 窗口位置
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowPosition {
    /// X坐标
    pub x: i32,
    /// Y坐标
    pub y: i32,
}

impl WindowPosition {
    /// 创建新的窗口位置
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// 居中位置
    pub const fn centered() -> Self {
        Self::new(0, 0) // 特殊值，表示居中
    }
}

impl Default for WindowPosition {
    fn default() -> Self {
        Self::centered()
    }
}

/// 鼠标光标状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorState {
    /// 可见且正常
    Normal,
    /// 隐藏
    Hidden,
    /// 锁定在窗口中心
    Locked,
    /// 禁用
    Disabled,
}

/// 键盘修饰键状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModifierKeys {
    /// Shift键
    pub shift: bool,
    /// Ctrl键（Windows/Linux）或Cmd键（macOS）
    pub ctrl: bool,
    /// Alt键
    pub alt: bool,
    /// Logo键（Windows键或Super键）
    pub logo: bool,
}

impl ModifierKeys {
    /// 无修饰键
    pub const fn none() -> Self {
        Self {
            shift: false,
            ctrl: false,
            alt: false,
            logo: false,
        }
    }

    /// 检查是否有任何修饰键被按下
    pub fn any(self) -> bool {
        self.shift || self.ctrl || self.alt || self.logo
    }
}

impl Default for ModifierKeys {
    fn default() -> Self {
        Self::none()
    }
}

/// 帧率统计信息
#[derive(Debug, Clone)]
pub struct FrameStats {
    /// 当前帧率
    pub fps: f32,
    /// 帧时间（毫秒）
    pub frame_time_ms: f32,
    /// 总帧数
    pub total_frames: u64,
    /// 统计更新时间
    pub last_update: Instant,
}

impl FrameStats {
    /// 创建新的帧率统计
    pub fn new() -> Self {
        Self {
            fps: 0.0,
            frame_time_ms: 0.0,
            total_frames: 0,
            last_update: Instant::now(),
        }
    }

    /// 更新帧率统计
    pub fn update(&mut self, frame_time: Duration) {
        self.total_frames += 1;
        self.frame_time_ms = frame_time.as_secs_f32() * 1000.0;

        let elapsed = self.last_update.elapsed();
        if elapsed >= Duration::from_secs(1) {
            self.fps = self.total_frames as f32 / elapsed.as_secs_f32();
            self.total_frames = 0;
            self.last_update = Instant::now();
        }
    }
}

impl Default for FrameStats {
    fn default() -> Self {
        Self::new()
    }
}

/// 窗口管理器 trait
pub trait WindowManager {
    /// 创建窗口
    fn create_window(&mut self, config: WindowConfig) -> Result<WindowId>;

    /// 获取窗口
    fn get_window(&self, id: WindowId) -> Option<&Window>;

    /// 获取可变窗口引用
    fn get_window_mut(&mut self, id: WindowId) -> Option<&mut Window>;

    /// 销毁窗口
    fn destroy_window(&mut self, id: WindowId) -> Result<()>;

    /// 获取所有窗口ID
    fn window_ids(&self) -> Vec<WindowId>;

    /// 获取主窗口
    fn primary_window(&self) -> Option<&Window>;

    /// 获取主窗口ID
    fn primary_window_id(&self) -> Option<WindowId>;
}

/// 窗口ID类型
pub type WindowId = u32;

/// 窗口错误类型
#[derive(Debug, thiserror::Error)]
pub enum WindowError {
    #[error("窗口创建失败: {0}")]
    CreationFailed(String),

    #[error("窗口未找到: {0}")]
    WindowNotFound(WindowId),

    #[error("无效的窗口配置: {0}")]
    InvalidConfig(String),

    #[error("平台特定错误: {0}")]
    PlatformError(String),

    #[error("事件循环错误: {0}")]
    EventLoopError(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_size() {
        let size = WindowSize::new(1920, 1080);
        assert_eq!(size.width, 1920);
        assert_eq!(size.height, 1080);
        assert!(size.is_landscape());
        assert!(!size.is_portrait());
        assert_eq!(size.aspect_ratio(), 1920.0 / 1080.0);
    }

    #[test]
    fn test_window_position() {
        let pos = WindowPosition::new(100, 200);
        assert_eq!(pos.x, 100);
        assert_eq!(pos.y, 200);

        let centered = WindowPosition::centered();
        assert_eq!(centered.x, 0);
        assert_eq!(centered.y, 0);
    }

    #[test]
    fn test_modifier_keys() {
        let mut mods = ModifierKeys::none();
        assert!(!mods.any());

        mods.shift = true;
        assert!(mods.any());
        assert!(mods.shift);
        assert!(!mods.ctrl);
    }

    #[test]
    fn test_frame_stats() {
        let mut stats = FrameStats::new();
        stats.update(Duration::from_secs_f64(1.0 / 60.0));
        assert_eq!(stats.frame_time_ms, 1000.0 / 60.0);
    }
}