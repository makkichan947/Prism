//! 窗口配置模块
//!
//! 定义窗口系统的配置选项和参数。

use super::{WindowSize, WindowPosition};
use std::collections::HashMap;

/// 全屏模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FullscreenMode {
    /// 窗口模式
    Windowed,
    /// 全屏模式
    Fullscreen,
    /// 无边框全屏窗口
    BorderlessFullscreen,
}

impl Default for FullscreenMode {
    fn default() -> Self {
        FullscreenMode::Windowed
    }
}

/// 垂直同步模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VSyncMode {
    /// 立即模式（无垂直同步）
    Immediate,
    /// 垂直同步
    VSync,
    /// 自适应垂直同步
    Adaptive,
    /// 撕裂同步
    TearSync,
}

impl Default for VSyncMode {
    fn default() -> Self {
        VSyncMode::VSync
    }
}

/// 多重采样抗锯齿级别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultisamplingLevel {
    /// 无多重采样
    None,
    /// 2x多重采样
    X2,
    /// 4x多重采样
    X4,
    /// 8x多重采样
    X8,
    /// 16x多重采样
    X16,
}

impl Default for MultisamplingLevel {
    fn default() -> Self {
        MultisamplingLevel::X4
    }
}

/// 窗口配置
#[derive(Debug, Clone)]
pub struct WindowConfig {
    /// 窗口标题
    pub title: String,
    /// 窗口大小
    pub size: WindowSize,
    /// 窗口位置
    pub position: WindowPosition,
    /// 最小窗口大小
    pub min_size: Option<WindowSize>,
    /// 最大窗口大小
    pub max_size: Option<WindowSize>,
    /// 全屏模式
    pub fullscreen: FullscreenMode,
    /// 是否可调整大小
    pub resizable: bool,
    /// 是否有装饰（标题栏、边框等）
    pub decorated: bool,
    /// 是否总是显示在最顶层
    pub always_on_top: bool,
    /// 是否透明
    pub transparent: bool,
    /// 垂直同步模式
    pub vsync: VSyncMode,
    /// 多重采样抗锯齿级别
    pub multisampling: MultisamplingLevel,
    /// 自定义图标路径
    pub icon_path: Option<String>,
    /// 自定义属性
    pub attributes: HashMap<String, String>,
}

impl WindowConfig {
    /// 创建新的窗口配置
    pub fn new(title: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            title: title.into(),
            size: WindowSize::new(width, height),
            position: WindowPosition::centered(),
            min_size: None,
            max_size: None,
            fullscreen: FullscreenMode::Windowed,
            resizable: true,
            decorated: true,
            always_on_top: false,
            transparent: false,
            vsync: VSyncMode::VSync,
            multisampling: MultisamplingLevel::X4,
            icon_path: None,
            attributes: HashMap::new(),
        }
    }

    /// 设置窗口标题
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// 设置窗口大小
    pub fn with_size(mut self, width: u32, height: u32) -> Self {
        self.size = WindowSize::new(width, height);
        self
    }

    /// 设置窗口位置
    pub fn with_position(mut self, x: i32, y: i32) -> Self {
        self.position = WindowPosition::new(x, y);
        self
    }

    /// 设置居中位置
    pub fn centered(mut self) -> Self {
        self.position = WindowPosition::centered();
        self
    }

    /// 设置最小窗口大小
    pub fn with_min_size(mut self, width: u32, height: u32) -> Self {
        self.min_size = Some(WindowSize::new(width, height));
        self
    }

    /// 设置最大窗口大小
    pub fn with_max_size(mut self, width: u32, height: u32) -> Self {
        self.max_size = Some(WindowSize::new(width, height));
        self
    }

    /// 设置全屏模式
    pub fn with_fullscreen(mut self, mode: FullscreenMode) -> Self {
        self.fullscreen = mode;
        self
    }

    /// 设置窗口为可调整大小
    pub fn resizable(mut self) -> Self {
        self.resizable = true;
        self
    }

    /// 设置窗口为不可调整大小
    pub fn not_resizable(mut self) -> Self {
        self.resizable = false;
        self
    }

    /// 设置窗口为有装饰
    pub fn decorated(mut self) -> Self {
        self.decorated = true;
        self
    }

    /// 设置窗口为无装饰
    pub fn borderless(mut self) -> Self {
        self.decorated = false;
        self
    }

    /// 设置窗口总是显示在最顶层
    pub fn always_on_top(mut self) -> Self {
        self.always_on_top = true;
        self
    }

    /// 设置窗口为透明
    pub fn transparent(mut self) -> Self {
        self.transparent = true;
        self
    }

    /// 设置垂直同步模式
    pub fn with_vsync(mut self, mode: VSyncMode) -> Self {
        self.vsync = mode;
        self
    }

    /// 设置多重采样级别
    pub fn with_multisampling(mut self, level: MultisamplingLevel) -> Self {
        self.multisampling = level;
        self
    }

    /// 设置图标路径
    pub fn with_icon(mut self, path: impl Into<String>) -> Self {
        self.icon_path = Some(path.into());
        self
    }

    /// 设置自定义属性
    pub fn with_attribute(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.attributes.insert(key.into(), value.into());
        self
    }

    /// 创建游戏窗口配置（1280x720，居中）
    pub fn game_window(title: impl Into<String>) -> Self {
        Self::new(title, 1280, 720)
            .centered()
            .resizable()
            .decorated()
        // .with_vsync(VSyncMode::VSync)
        // .with_multisampling(MultisamplingLevel::X4)
    }

    /// 创建全屏游戏窗口配置
    pub fn fullscreen_game(title: impl Into<String>) -> Self {
        Self::new(title, 1920, 1080)
            .with_fullscreen(FullscreenMode::Fullscreen)
            .not_resizable()
            .decorated()
        // .with_vsync(VSyncMode::VSync)
        // .with_multisampling(MultisamplingLevel::X4)
    }

    /// 创建无边框全屏窗口配置
    pub fn borderless_fullscreen(title: impl Into<String>) -> Self {
        Self::new(title, 1920, 1080)
            .with_fullscreen(FullscreenMode::BorderlessFullscreen)
            .not_resizable()
            .borderless()
        // .with_vsync(VSyncMode::VSync)
        // .with_multisampling(MultisamplingLevel::X4)
    }

    /// 创建工具窗口配置（小窗口）
    pub fn tool_window(title: impl Into<String>) -> Self {
        Self::new(title, 800, 600)
            .centered()
            .resizable()
            .decorated()
        // .with_vsync(VSyncMode::Immediate)
    }

    /// 创建调试窗口配置
    pub fn debug_window(title: impl Into<String>) -> Self {
        Self::new(title, 1024, 768)
            .with_position(50, 50)
            .resizable()
            .decorated()
            .always_on_top()
        // .with_vsync(VSyncMode::Immediate)
    }
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self::game_window("Prism Game Engine")
    }
}

/// 渲染配置
#[derive(Debug, Clone)]
pub struct RenderConfig {
    /// 背景颜色（RGBA）
    pub clear_color: [f32; 4],
    /// 深度测试启用
    pub depth_test: bool,
    /// 背面剔除启用
    pub backface_culling: bool,
    /// 混合模式启用
    pub blending: bool,
    /// 线框模式
    pub wireframe: bool,
    /// 调试渲染模式
    pub debug_mode: bool,
}

impl RenderConfig {
    /// 创建新的渲染配置
    pub fn new() -> Self {
        Self {
            clear_color: [0.1, 0.1, 0.1, 1.0], // 深灰色背景
            depth_test: true,
            backface_culling: true,
            blending: true,
            wireframe: false,
            debug_mode: false,
        }
    }

    /// 设置背景颜色
    pub fn with_clear_color(mut self, r: f32, g: f32, b: f32, a: f32) -> Self {
        self.clear_color = [r, g, b, a];
        self
    }

    /// 启用深度测试
    pub fn with_depth_test(mut self) -> Self {
        self.depth_test = true;
        self
    }

    /// 禁用深度测试
    pub fn without_depth_test(mut self) -> Self {
        self.depth_test = false;
        self
    }

    /// 启用背面剔除
    pub fn with_backface_culling(mut self) -> Self {
        self.backface_culling = true;
        self
    }

    /// 禁用背面剔除
    pub fn without_backface_culling(mut self) -> Self {
        self.backface_culling = false;
        self
    }

    /// 启用混合
    pub fn with_blending(mut self) -> Self {
        self.blending = true;
        self
    }

    /// 禁用混合
    pub fn without_blending(mut self) -> Self {
        self.blending = false;
        self
    }

    /// 启用线框模式
    pub fn wireframe_mode(mut self) -> Self {
        self.wireframe = true;
        self
    }

    /// 启用调试模式
    pub fn debug_mode(mut self) -> Self {
        self.debug_mode = true;
        self
    }
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_config_creation() {
        let config = WindowConfig::new("Test Window", 800, 600);
        assert_eq!(config.title, "Test Window");
        assert_eq!(config.size.width, 800);
        assert_eq!(config.size.height, 600);
        assert!(config.resizable);
        assert!(config.decorated);
    }

    #[test]
    fn test_window_config_presets() {
        let game_config = WindowConfig::game_window("My Game");
        assert_eq!(game_config.size.width, 1280);
        assert_eq!(game_config.size.height, 720);
        assert!(game_config.resizable);

        let fullscreen_config = WindowConfig::fullscreen_game("My Game");
        assert_eq!(fullscreen_config.fullscreen, FullscreenMode::Fullscreen);
        assert!(!fullscreen_config.resizable);

        let tool_config = WindowConfig::tool_window("My Tool");
        assert_eq!(tool_config.size.width, 800);
        assert_eq!(tool_config.size.height, 600);
    }

    #[test]
    fn test_render_config() {
        let config = RenderConfig::new();
        assert_eq!(config.clear_color, [0.1, 0.1, 0.1, 1.0]);
        assert!(config.depth_test);
        assert!(config.backface_culling);
        assert!(config.blending);
        assert!(!config.wireframe);
    }

    #[test]
    fn test_render_config_modifications() {
        let config = RenderConfig::new()
            .with_clear_color(1.0, 0.0, 0.0, 1.0)
            .wireframe_mode()
            .debug_mode();

        assert_eq!(config.clear_color, [1.0, 0.0, 0.0, 1.0]);
        assert!(config.wireframe);
        assert!(config.debug_mode);
    }
}