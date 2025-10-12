//! 引擎核心实现
//!
//! 提供游戏引擎的主循环、生命周期管理和核心功能。

use super::{EngineState, EngineEvent, FrameInfo, EngineStats};
use crate::window::{Window, WindowBuilder};
use crate::rendering::{Renderer, RenderConfig};
use crate::physics::{PhysicsWorld, PhysicsConfig};
use crate::audio::{AudioEngine, AudioConfig};
use crate::input::{InputManager, InputConfig};
use crate::scene::{SceneManager, SceneConfig};
use crate::resources::{ResourceManager, ResourceConfig};

use std::time::{Duration, Instant};
use std::sync::Arc;
use parking_lot::RwLock;
use anyhow::Result;

/// 引擎配置
#[derive(Debug, Clone)]
pub struct EngineConfig {
    /// 目标帧率
    pub target_fps: u32,
    /// 垂直同步
    pub vsync: bool,
    /// 多线程渲染
    pub multithreaded_rendering: bool,
    /// 调试模式
    pub debug_mode: bool,
    /// 最大帧时间（防止螺旋式下降）
    pub max_frame_time: Duration,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            target_fps: 60,
            vsync: true,
            multithreaded_rendering: true,
            debug_mode: false,
            max_frame_time: Duration::from_millis(100),
        }
    }
}

/// 引擎构建器
pub struct EngineBuilder {
    config: EngineConfig,
    window_config: Option<crate::window::WindowConfig>,
    render_config: Option<RenderConfig>,
    physics_config: Option<PhysicsConfig>,
    audio_config: Option<AudioConfig>,
    input_config: Option<InputConfig>,
    scene_config: Option<SceneConfig>,
    resource_config: Option<ResourceConfig>,
}

impl EngineBuilder {
    /// 创建新的引擎构建器
    pub fn new() -> Self {
        Self {
            config: EngineConfig::default(),
            window_config: None,
            render_config: None,
            physics_config: None,
            audio_config: None,
            input_config: None,
            scene_config: None,
            resource_config: None,
        }
    }

    /// 设置引擎配置
    pub fn with_config(mut self, config: EngineConfig) -> Self {
        self.config = config;
        self
    }

    /// 设置窗口配置
    pub fn with_window_config(mut self, config: crate::window::WindowConfig) -> Self {
        self.window_config = Some(config);
        self
    }

    /// 设置渲染配置
    pub fn with_render_config(mut self, config: RenderConfig) -> Self {
        self.render_config = Some(config);
        self
    }

    /// 设置物理配置
    pub fn with_physics_config(mut self, config: PhysicsConfig) -> Self {
        self.physics_config = Some(config);
        self
    }

    /// 设置音频配置
    pub fn with_audio_config(mut self, config: AudioConfig) -> Self {
        self.audio_config = Some(config);
        self
    }

    /// 设置输入配置
    pub fn with_input_config(mut self, config: InputConfig) -> Self {
        self.input_config = Some(config);
        self
    }

    /// 设置场景配置
    pub fn with_scene_config(mut self, config: SceneConfig) -> Self {
        self.scene_config = Some(config);
        self
    }

    /// 设置资源配置
    pub fn with_resource_config(mut self, config: ResourceConfig) -> Self {
        self.resource_config = Some(config);
        self
    }

    /// 构建引擎实例
    pub async fn build(self) -> Result<Engine> {
        let window = Arc::new(Window::new(self.window_config.unwrap_or_default()).await?);
        let renderer = Arc::new(Renderer::new(window.clone(), self.render_config.unwrap_or_default()).await?);
        let physics = Arc::new(PhysicsWorld::new(self.physics_config.unwrap_or_default()).await?);
        let audio = Arc::new(AudioEngine::new(self.audio_config.unwrap_or_default()).await?);
        let input = Arc::new(InputManager::new(self.input_config.unwrap_or_default()).await?);
        let scene_manager = Arc::new(SceneManager::new(self.scene_config.unwrap_or_default()).await?);
        let resource_manager = Arc::new(ResourceManager::new(self.resource_config.unwrap_or_default()).await?);

        Ok(Engine {
            config: self.config,
            state: Arc::new(RwLock::new(EngineState::Initializing)),
            window,
            renderer,
            physics,
            audio,
            input,
            scene_manager,
            resource_manager,
            stats: Arc::new(RwLock::new(EngineStats::new())),
            frame_number: 0,
            last_frame_time: Instant::now(),
            frame_time: Duration::from_secs_f64(1.0 / 60.0),
        })
    }
}

impl Default for EngineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// 游戏引擎核心结构
pub struct Engine {
    /// 引擎配置
    pub config: EngineConfig,
    /// 引擎状态
    state: Arc<RwLock<EngineState>>,
    /// 主窗口
    window: Arc<Window>,
    /// 渲染器
    renderer: Arc<Renderer>,
    /// 物理世界
    physics: Arc<PhysicsWorld>,
    /// 音频引擎
    audio: Arc<AudioEngine>,
    /// 输入管理器
    input: Arc<InputManager>,
    /// 场景管理器
    scene_manager: Arc<SceneManager>,
    /// 资源管理器
    resource_manager: Arc<ResourceManager>,
    /// 引擎统计信息
    stats: Arc<RwLock<EngineStats>>,
    /// 当前帧号
    frame_number: u64,
    /// 上一帧时间
    last_frame_time: Instant,
    /// 帧时间
    frame_time: Duration,
}

impl Engine {
    /// 创建引擎构建器
    pub fn builder() -> EngineBuilder {
        EngineBuilder::new()
    }

    /// 获取引擎状态
    pub fn state(&self) -> EngineState {
        *self.state.read()
    }

    /// 设置引擎状态
    pub fn set_state(&self, state: EngineState) {
        *self.state.write() = state;
    }

    /// 获取窗口引用
    pub fn window(&self) -> &Arc<Window> {
        &self.window
    }

    /// 获取渲染器引用
    pub fn renderer(&self) -> &Arc<Renderer> {
        &self.renderer
    }

    /// 获取物理世界引用
    pub fn physics(&self) -> &Arc<PhysicsWorld> {
        &self.physics
    }

    /// 获取音频引擎引用
    pub fn audio(&self) -> &Arc<AudioEngine> {
        &self.audio
    }

    /// 获取输入管理器引用
    pub fn input(&self) -> &Arc<InputManager> {
        &self.input
    }

    /// 获取场景管理器引用
    pub fn scene_manager(&self) -> &Arc<SceneManager> {
        &self.scene_manager
    }

    /// 获取资源管理器引用
    pub fn resource_manager(&self) -> &Arc<ResourceManager> {
        &self.resource_manager
    }

    /// 获取引擎统计信息
    pub fn stats(&self) -> EngineStats {
        self.stats.read().clone()
    }

    /// 初始化引擎
    pub async fn initialize(&mut self) -> Result<()> {
        log::info!("初始化Prism游戏引擎...");

        self.set_state(EngineState::Initializing);

        // 初始化所有子系统
        self.renderer.initialize().await?;
        self.physics.initialize().await?;
        self.audio.initialize().await?;
        self.input.initialize().await?;
        self.scene_manager.initialize().await?;
        self.resource_manager.initialize().await?;

        self.set_state(EngineState::Running);

        log::info!("引擎初始化完成");
        Ok(())
    }

    /// 运行引擎主循环
    pub async fn run(mut self) -> Result<()> {
        self.initialize().await?;

        log::info!("启动引擎主循环");

        let target_frame_time = Duration::from_secs_f64(1.0 / self.config.target_fps as f64);
        let mut frame_timer = Instant::now();
        let mut fps_timer = Instant::now();
        let mut frame_count = 0u32;

        while self.state() == EngineState::Running {
            let frame_start = Instant::now();

            // 处理输入
            self.input.update();

            // 检查窗口事件
            if !self.window.update() {
                break; // 窗口关闭，退出循环
            }

            // 更新物理模拟
            self.physics.update(target_frame_time);

            // 更新场景
            self.scene_manager.update(target_frame_time);

            // 渲染帧
            self.renderer.render().await?;

            // 更新统计信息
            self.frame_number += 1;
            let frame_time = frame_start.elapsed();
            self.frame_time = frame_time;

            // 计算FPS
            frame_count += 1;
            if fps_timer.elapsed() >= Duration::from_secs(1) {
                let fps = frame_count as f32 / fps_timer.elapsed().as_secs_f32();
                let frame_info = FrameInfo::new(self.frame_number, frame_time, fps);

                self.stats.write().update(&frame_info);

                if self.config.debug_mode {
                    log::debug!("FPS: {:.2}, 帧时间: {:?}", fps, frame_time);
                }

                frame_count = 0;
                fps_timer = Instant::now();
            }

            // 帧率限制
            let elapsed = frame_timer.elapsed();
            if elapsed < target_frame_time {
                tokio::time::sleep(target_frame_time - elapsed).await;
            }
            frame_timer = Instant::now();
        }

        self.shutdown().await?;
        Ok(())
    }

    /// 暂停引擎
    pub fn pause(&self) {
        if self.state() == EngineState::Running {
            self.set_state(EngineState::Paused);
            log::info!("引擎已暂停");
        }
    }

    /// 恢复引擎
    pub fn resume(&self) {
        if self.state() == EngineState::Paused {
            self.set_state(EngineState::Running);
            log::info!("引擎已恢复");
        }
    }

    /// 停止引擎
    pub fn stop(&self) {
        self.set_state(EngineState::Stopped);
        log::info!("引擎已停止");
    }

    /// 关闭引擎
    async fn shutdown(&mut self) -> Result<()> {
        log::info!("正在关闭引擎...");

        self.set_state(EngineState::Stopped);

        // 关闭所有子系统
        self.renderer.shutdown().await?;
        self.physics.shutdown().await?;
        self.audio.shutdown().await?;
        self.input.shutdown().await?;
        self.scene_manager.shutdown().await?;
        self.resource_manager.shutdown().await?;

        log::info!("引擎关闭完成");
        Ok(())
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::builder().build().expect("Failed to create default engine")
    }
}
