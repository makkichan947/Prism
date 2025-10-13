//! 引擎核心模块
//!
//! 提供引擎的主循环和生命周期管理，参考Amethyst的Engine设计

use crate::core::{EngineState, FrameInfo, Resources, Time, FrameLimiter, Stopwatch, EventChannel};
use crate::core::application::{CoreApplication, StateEvent, StateEventReader};
use crate::core::state::{State, StateData, StateMachine, Trans};
use crate::core::game_data::{GameData, DataInit, DataDispose};
use crate::ecs::World;
use crate::window::Window;
use crate::input::InputManager;
use crate::physics::PhysicsEngine;
use crate::audio::AudioEngine;
use crate::rendering::Renderer;
use std::time::{Duration, Instant};
use log::{info, debug, trace, error};

/// 引擎构建器
pub struct EngineBuilder {
    /// 资源目录
    assets_dir: String,
    /// 窗口配置
    window_config: Option<crate::window::WindowConfig>,
    /// 渲染配置
    render_config: Option<crate::rendering::RenderConfig>,
    /// 音频配置
    audio_config: Option<crate::audio::AudioConfig>,
    /// 物理配置
    physics_config: Option<crate::physics::PhysicsConfig>,
}

impl EngineBuilder {
    /// 创建新的引擎构建器
    pub fn new(assets_dir: impl Into<String>) -> Self {
        Self {
            assets_dir: assets_dir.into(),
            window_config: None,
            render_config: None,
            audio_config: None,
            physics_config: None,
        }
    }

    /// 设置窗口配置
    pub fn with_window_config(mut self, config: crate::window::WindowConfig) -> Self {
        self.window_config = Some(config);
        self
    }

    /// 设置渲染配置
    pub fn with_render_config(mut self, config: crate::rendering::RenderConfig) -> Self {
        self.render_config = Some(config);
        self
    }

    /// 设置音频配置
    pub fn with_audio_config(mut self, config: crate::audio::AudioConfig) -> Self {
        self.audio_config = Some(config);
        self
    }

    /// 设置物理配置
    pub fn with_physics_config(mut self, config: crate::physics::PhysicsConfig) -> Self {
        self.physics_config = Some(config);
        self
    }

    /// 构建引擎
    pub fn build(self) -> Result<Engine, Box<dyn std::error::Error>> {
        let mut engine = Engine::new(self.assets_dir)?;

        // 应用配置
        if let Some(window_config) = self.window_config {
            engine.window_config = Some(window_config);
        }

        if let Some(render_config) = self.render_config {
            engine.render_config = Some(render_config);
        }

        if let Some(audio_config) = self.audio_config {
            engine.audio_config = Some(audio_config);
        }

        if let Some(physics_config) = self.physics_config {
            engine.physics_config = Some(physics_config);
        }

        Ok(engine)
    }
}

/// 引擎主结构体
pub struct Engine {
    /// 资源目录
    assets_dir: String,
    /// 引擎状态
    state: EngineState,
    /// 窗口配置
    window_config: Option<crate::window::WindowConfig>,
    /// 渲染配置
    render_config: Option<crate::rendering::RenderConfig>,
    /// 音频配置
    audio_config: Option<crate::audio::AudioConfig>,
    /// 物理配置
    physics_config: Option<crate::physics::PhysicsConfig>,
    /// 窗口实例
    window: Option<Window>,
    /// 输入管理器
    input_manager: InputManager,
    /// 物理引擎
    physics_engine: PhysicsEngine,
    /// 音频引擎
    audio_engine: Option<AudioEngine>,
    /// 渲染器
    renderer: Option<Renderer>,
    /// 帧计数
    frame_count: u64,
    /// 启动时间
    start_time: Instant,
    /// 上一帧时间
    last_frame_time: Instant,
}

impl Engine {
    /// 创建新的引擎实例
    pub fn new(assets_dir: String) -> Result<Self, Box<dyn std::error::Error>> {
        info!("创建Prism游戏引擎实例");

        Ok(Self {
            assets_dir,
            state: EngineState::Initializing,
            window_config: None,
            render_config: None,
            audio_config: None,
            physics_config: None,
            window: None,
            input_manager: InputManager::new(),
            physics_engine: PhysicsEngine::new(),
            audio_engine: None,
            renderer: None,
            frame_count: 0,
            start_time: Instant::now(),
            last_frame_time: Instant::now(),
        })
    }

    /// 创建引擎构建器
    pub fn builder(assets_dir: impl Into<String>) -> EngineBuilder {
        EngineBuilder::new(assets_dir)
    }

    /// 初始化引擎
    pub async fn initialize(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("初始化Prism游戏引擎");

        self.state = EngineState::Initializing;

        // 初始化窗口
        if let Some(window_config) = &self.window_config {
            self.window = Some(Window::new(window_config)?);
        }

        // 初始化渲染器
        if let Some(render_config) = &self.render_config {
            self.renderer = Some(Renderer::new(render_config).await?);
        }

        // 初始化音频引擎
        if let Some(audio_config) = &self.audio_config {
            self.audio_engine = Some(AudioEngine::new(audio_config).await?);
        }

        // 初始化物理引擎
        if let Some(physics_config) = &self.physics_config {
            self.physics_engine.configure(physics_config);
        }

        self.state = EngineState::Stopped;
        info!("引擎初始化完成");

        Ok(())
    }

    /// 运行引擎主循环
    pub fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("启动引擎主循环");

        if self.state == EngineState::Initializing {
            return Err("引擎尚未初始化完成".into());
        }

        self.state = EngineState::Running;
        self.start_time = Instant::now();
        self.last_frame_time = Instant::now();

        // 主循环
        while self.state == EngineState::Running {
            self.update_frame();
            self.limit_frame_rate();
        }

        info!("引擎主循环结束");
        Ok(())
    }

    /// 更新一帧
    fn update_frame(&mut self) {
        let now = Instant::now();
        let delta_time = now.duration_since(self.last_frame_time);
        self.last_frame_time = now;
        self.frame_count += 1;

        // 计算帧率
        let fps = if delta_time.as_secs_f32() > 0.0 {
            1.0 / delta_time.as_secs_f32()
        } else {
            0.0
        };

        let frame_info = FrameInfo::new(self.frame_count, delta_time, fps);

        // 更新输入
        self.input_manager.update(delta_time);

        // 更新物理
        self.physics_engine.update(delta_time.as_secs_f32());

        // 更新音频
        if let Some(audio_engine) = &mut self.audio_engine {
            audio_engine.update(delta_time.as_secs_f32());
        }

        // 更新渲染
        if let Some(renderer) = &mut self.renderer {
            // TODO: 更新渲染
        }

        // 处理窗口事件
        if let Some(window) = &mut self.window {
            // TODO: 处理窗口事件
        }

        trace!("帧更新完成: {} (FPS: {:.1})", self.frame_count, fps);
    }

    /// 限制帧率
    fn limit_frame_rate(&self) {
        // TODO: 实现帧率限制
    }

    /// 停止引擎
    pub fn stop(&mut self) {
        info!("停止引擎");
        self.state = EngineState::Stopped;
    }

    /// 暂停引擎
    pub fn pause(&mut self) {
        info!("暂停引擎");
        self.state = EngineState::Paused;
    }

    /// 恢复引擎
    pub fn resume(&mut self) {
        info!("恢复引擎");
        self.state = EngineState::Running;
    }

    /// 获取引擎状态
    pub fn state(&self) -> EngineState {
        self.state
    }

    /// 获取输入管理器
    pub fn input(&self) -> &InputManager {
        &self.input_manager
    }

    /// 获取输入管理器（可变引用）
    pub fn input_mut(&mut self) -> &mut InputManager {
        &mut self.input_manager
    }

    /// 获取物理引擎
    pub fn physics(&self) -> &PhysicsEngine {
        &self.physics_engine
    }

    /// 获取物理引擎（可变引用）
    pub fn physics_mut(&mut self) -> &mut PhysicsEngine {
        &mut self.physics_engine
    }

    /// 获取音频引擎
    pub fn audio(&self) -> Option<&AudioEngine> {
        self.audio_engine.as_ref()
    }

    /// 获取音频引擎（可变引用）
    pub fn audio_mut(&mut self) -> Option<&mut AudioEngine> {
        self.audio_engine.as_mut()
    }

    /// 获取渲染器
    pub fn renderer(&self) -> Option<&Renderer> {
        self.renderer.as_ref()
    }

    /// 获取渲染器（可变引用）
    pub fn renderer_mut(&mut self) -> Option<&mut Renderer> {
        self.renderer.as_mut()
    }

    /// 获取窗口
    pub fn window(&self) -> Option<&Window> {
        self.window.as_ref()
    }

    /// 获取窗口（可变引用）
    pub fn window_mut(&mut self) -> Option<&mut Window> {
        self.window.as_mut()
    }

    /// 获取帧率
    pub fn fps(&self) -> f32 {
        let elapsed = self.start_time.elapsed();
        if elapsed.as_secs_f32() > 0.0 {
            self.frame_count as f32 / elapsed.as_secs_f32()
        } else {
            0.0
        }
    }

    /// 获取运行时间
    pub fn running_time(&self) -> Duration {
        self.start_time.elapsed()
    }

    /// 获取资源目录
    pub fn assets_dir(&self) -> &str {
        &self.assets_dir
    }

    /// 设置窗口配置
    pub fn set_window_config(&mut self, config: crate::window::WindowConfig) {
        self.window_config = Some(config);
    }

    /// 设置渲染配置
    pub fn set_render_config(&mut self, config: crate::rendering::RenderConfig) {
        self.render_config = Some(config);
    }

    /// 设置音频配置
    pub fn set_audio_config(&mut self, config: crate::audio::AudioConfig) {
        self.audio_config = Some(config);
    }

    /// 设置物理配置
    pub fn set_physics_config(&mut self, config: crate::physics::PhysicsConfig) {
        self.physics_config = Some(config);
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new("assets".to_string()).unwrap()
    }
}
