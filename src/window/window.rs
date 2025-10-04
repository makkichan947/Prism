//! 窗口实现
//!
//! 提供跨平台的窗口创建和管理功能。

use super::{WindowConfig, WindowSize, WindowPosition, EventLoop, Event, WindowEvent, CursorState, FrameStats};
use crate::math::Vec2;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use anyhow::Result;

/// 窗口实现（基于winit）
pub struct Window {
    /// 内部winit窗口
    #[cfg(feature = "winit")]
    window: Arc<winit::window::Window>,
    /// 事件循环代理
    #[cfg(feature = "winit")]
    event_loop_proxy: Arc<Mutex<Option<winit::event_loop::EventLoopProxy<Event>>>>,
    /// 窗口配置
    config: WindowConfig,
    /// 窗口大小
    size: WindowSize,
    /// 窗口位置
    position: WindowPosition,
    /// 鼠标光标状态
    cursor_state: CursorState,
    /// 帧率统计
    frame_stats: FrameStats,
    /// 窗口是否应该关闭
    should_close: bool,
    /// 上次更新时间
    last_update: Instant,
}

/// 窗口构建器
pub struct WindowBuilder {
    config: WindowConfig,
}

impl WindowBuilder {
    /// 创建新的窗口构建器
    pub fn new() -> Self {
        Self {
            config: WindowConfig::default(),
        }
    }

    /// 设置窗口配置
    pub fn with_config(mut self, config: WindowConfig) -> Self {
        self.config = config;
        self
    }

    /// 构建窗口
    pub async fn build(self) -> Result<Window> {
        #[cfg(feature = "winit")]
        {
            use winit::{
                event_loop::{EventLoop, EventLoopBuilder},
                window::{Window as WinitWindow, WindowBuilder as WinitWindowBuilder},
                dpi::LogicalSize,
            };

            let event_loop = EventLoopBuilder::<Event>::with_user_event().build();
            let proxy = event_loop.create_proxy();
            let proxy_mutex = Arc::new(Mutex::new(Some(proxy)));

            let mut window_builder = WinitWindowBuilder::new();

            // 应用配置
            window_builder = window_builder
                .with_title(&self.config.title)
                .with_inner_size(LogicalSize::new(self.config.size.width, self.config.size.height))
                .with_resizable(self.config.resizable)
                .with_decorations(self.config.decorated)
                .with_transparent(self.config.transparent);

            // 设置窗口位置（如果不是居中）
            if self.config.position != WindowPosition::centered() {
                window_builder = window_builder.with_position(winit::dpi::PhysicalPosition::new(
                    self.config.position.x,
                    self.config.position.y,
                ));
            }

            // 设置全屏模式
            match self.config.fullscreen {
                super::FullscreenMode::Fullscreen => {
                    let monitor = event_loop.primary_monitor().unwrap_or_else(|| event_loop.available_monitors().next().unwrap());
                    window_builder = window_builder.with_fullscreen(Some(winit::window::Fullscreen::Borderless(monitor)));
                }
                super::FullscreenMode::BorderlessFullscreen => {
                    let monitor = event_loop.primary_monitor().unwrap_or_else(|| event_loop.available_monitors().next().unwrap());
                    window_builder = window_builder.with_fullscreen(Some(winit::window::Fullscreen::Borderless(monitor)));
                }
                _ => {}
            }

            let winit_window = window_builder.build(&event_loop)?;

            Ok(Window {
                window: Arc::new(winit_window),
                event_loop_proxy: proxy_mutex,
                config: self.config,
                size: WindowSize::new(self.config.size.width, self.config.size.height),
                position: self.config.position,
                cursor_state: CursorState::Normal,
                frame_stats: FrameStats::new(),
                should_close: false,
                last_update: Instant::now(),
            })
        }

        #[cfg(not(feature = "winit"))]
        {
            // 非winit平台的占位符实现
            Err(anyhow::anyhow!("Window support not available without winit feature"))
        }
    }
}

impl Default for WindowBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl Window {
    /// 创建新的窗口
    pub async fn new(config: WindowConfig) -> Result<Self> {
        WindowBuilder::new().with_config(config).build().await
    }

    /// 创建窗口构建器
    pub fn builder() -> WindowBuilder {
        WindowBuilder::new()
    }

    /// 获取窗口配置
    pub fn config(&self) -> &WindowConfig {
        &self.config
    }

    /// 获取窗口大小
    pub fn size(&self) -> WindowSize {
        self.size
    }

    /// 获取窗口位置
    pub fn position(&self) -> WindowPosition {
        self.position
    }

    /// 获取鼠标光标状态
    pub fn cursor_state(&self) -> CursorState {
        self.cursor_state
    }

    /// 设置鼠标光标状态
    pub fn set_cursor_state(&mut self, state: CursorState) {
        self.cursor_state = state;

        #[cfg(feature = "winit")]
        {
            use winit::window::CursorGrabMode;

            match state {
                CursorState::Normal => {
                    self.window.set_cursor_visible(true);
                    self.window.set_cursor_grab(CursorGrabMode::None).ok();
                }
                CursorState::Hidden => {
                    self.window.set_cursor_visible(false);
                    self.window.set_cursor_grab(CursorGrabMode::None).ok();
                }
                CursorState::Locked => {
                    self.window.set_cursor_visible(false);
                    self.window.set_cursor_grab(CursorGrabMode::Locked).ok();
                }
                CursorState::Disabled => {
                    self.window.set_cursor_visible(false);
                    self.window.set_cursor_grab(CursorGrabMode::Confined).ok();
                }
            }
        }
    }

    /// 获取帧率统计
    pub fn frame_stats(&self) -> &FrameStats {
        &self.frame_stats
    }

    /// 检查窗口是否应该关闭
    pub fn should_close(&self) -> bool {
        self.should_close
    }

    /// 更新窗口状态
    pub fn update(&mut self) -> bool {
        let now = Instant::now();
        let delta_time = now - self.last_update;

        // 更新帧率统计
        self.frame_stats.update(delta_time);

        // 处理窗口事件
        #[cfg(feature = "winit")]
        {
            // 这里应该集成winit事件循环
            // 由于这是一个独立的窗口实现，我们简化处理
        }

        self.last_update = now;
        !self.should_close
    }

    /// 获取窗口宽高比
    pub fn aspect_ratio(&self) -> f32 {
        self.size.aspect_ratio()
    }

    /// 获取窗口中心点
    pub fn center(&self) -> Vec2 {
        Vec2::new(
            self.size.width as f32 * 0.5,
            self.size.height as f32 * 0.5,
        )
    }

    /// 请求关闭窗口
    pub fn request_close(&mut self) {
        self.should_close = true;
    }

    /// 聚焦窗口
    pub fn focus(&self) {
        #[cfg(feature = "winit")]
        {
            self.window.focus_window();
        }
    }

    /// 获取原生窗口句柄（平台特定）
    pub fn raw_window_handle(&self) -> Option<raw_window_handle::RawWindowHandle> {
        #[cfg(feature = "winit")]
        {
            use raw_window_handle::{HasRawWindowHandle, RawWindowHandle};
            Some(self.window.raw_window_handle())
        }

        #[cfg(not(feature = "winit"))]
        {
            None
        }
    }

    /// 获取原生显示句柄（平台特定）
    pub fn raw_display_handle(&self) -> Option<raw_window_handle::RawDisplayHandle> {
        #[cfg(feature = "winit")]
        {
            use raw_window_handle::{HasRawDisplayHandle, RawDisplayHandle};
            Some(self.window.raw_display_handle())
        }

        #[cfg(not(feature = "winit"))]
        {
            None
        }
    }

    /// 设置窗口标题
    pub fn set_title(&mut self, title: &str) {
        self.config.title = title.to_string();

        #[cfg(feature = "winit")]
        {
            self.window.set_title(title);
        }
    }

    /// 设置窗口大小
    pub fn set_size(&mut self, size: WindowSize) {
        self.size = size;

        #[cfg(feature = "winit")]
        {
            use winit::dpi::LogicalSize;
            self.window.set_inner_size(LogicalSize::new(size.width, size.height));
        }
    }

    /// 设置窗口位置
    pub fn set_position(&mut self, position: WindowPosition) {
        self.position = position;

        #[cfg(feature = "winit")]
        {
            if position != WindowPosition::centered() {
                self.window.set_outer_position(winit::dpi::PhysicalPosition::new(position.x, position.y));
            }
        }
    }

    /// 最大化窗口
    pub fn maximize(&self) {
        #[cfg(feature = "winit")]
        {
            self.window.set_maximized(true);
        }
    }

    /// 最小化窗口
    pub fn minimize(&self) {
        #[cfg(feature = "winit")]
        {
            self.window.set_minimized(true);
        }
    }

    /// 恢复窗口
    pub fn restore(&self) {
        #[cfg(feature = "winit")]
        {
            self.window.set_maximized(false);
            self.window.set_minimized(false);
        }
    }

    /// 显示窗口
    pub fn show(&self) {
        #[cfg(feature = "winit")]
        {
            self.window.set_visible(true);
        }
    }

    /// 隐藏窗口
    pub fn hide(&self) {
        #[cfg(feature = "winit")]
        {
            self.window.set_visible(false);
        }
    }

    /// 获取DPI缩放因子
    pub fn scale_factor(&self) -> f64 {
        #[cfg(feature = "winit")]
        {
            self.window.scale_factor()
        }

        #[cfg(not(feature = "winit"))]
        {
            1.0
        }
    }

    /// 获取物理窗口大小
    pub fn inner_size_physical(&self) -> (u32, u32) {
        #[cfg(feature = "winit")]
        {
            let size = self.window.inner_size();
            (size.width, size.height)
        }

        #[cfg(not(feature = "winit"))]
        {
            (self.size.width, self.size.height)
        }
    }

    /// 获取逻辑窗口大小
    pub fn inner_size_logical(&self) -> (f32, f32) {
        let scale_factor = self.scale_factor();
        let (width, height) = self.inner_size_physical();
        (width as f32 / scale_factor as f32, height as f32 / scale_factor as f32)
    }
}

impl Default for Window {
    fn default() -> Self {
        // 这是一个异步函数，不能用Default trait
        // 用户应该使用Window::new()或Window::builder()
        unimplemented!("Use Window::new() or Window::builder() instead")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_size_calculations() {
        let window = WindowBuilder::new()
            .with_config(WindowConfig::new("Test", 1920, 1080))
            .build()
            .await
            .unwrap();

        assert_eq!(window.size().width, 1920);
        assert_eq!(window.size().height, 1080);
        assert_eq!(window.aspect_ratio(), 1920.0 / 1080.0);
        assert_eq!(window.center(), Vec2::new(960.0, 540.0));
    }

    #[test]
    fn test_cursor_state() {
        let mut window = WindowBuilder::new()
            .with_config(WindowConfig::new("Test", 800, 600))
            .build()
            .await
            .unwrap();

        window.set_cursor_state(CursorState::Hidden);
        assert_eq!(window.cursor_state(), CursorState::Hidden);

        window.set_cursor_state(CursorState::Locked);
        assert_eq!(window.cursor_state(), CursorState::Locked);
    }

    #[test]
    fn test_window_operations() {
        let mut window = WindowBuilder::new()
            .with_config(WindowConfig::new("Test", 800, 600))
            .build()
            .await
            .unwrap();

        window.set_title("New Title");
        assert_eq!(window.config().title, "New Title");

        let new_size = WindowSize::new(1024, 768);
        window.set_size(new_size);
        assert_eq!(window.size(), new_size);
    }
}