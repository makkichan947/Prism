//! 核心引擎模块
//!
//! 提供引擎的核心功能，参考Amethyst的Application/State架构

pub mod engine;
pub mod application;
pub mod config;
pub mod state;
pub mod game_data;
pub mod dispatcher;

// 重新导出核心类型
pub use engine::{Engine, EngineBuilder};
pub use application::{Application, ApplicationBuilder, CoreApplication};
pub use config::{EngineConfig, WindowConfig, RenderConfig};
pub use state::{State, StateData, StateMachine, Trans, EmptyState, SimpleState};
pub use game_data::{GameData, DataInit, DataDispose};
pub use dispatcher::{Dispatcher, DispatcherBuilder, System, SystemResult};

use std::time::{Duration, Instant};
use std::any::{Any, TypeId};
use std::collections::HashMap;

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
    Custom(Box<dyn Any>),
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
    /// 活跃实体数量
    pub active_entities: u32,
    /// 组件数量
    pub component_count: u32,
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
            active_entities: 0,
            component_count: 0,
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

/// 资源trait
pub trait Resource: Send + Sync + 'static {}

/// 资源管理器
pub struct Resources {
    /// 资源存储
    resources: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl Resources {
    /// 创建新的资源管理器
    pub fn new() -> Self {
        Self {
            resources: HashMap::new(),
        }
    }

    /// 插入资源
    pub fn insert<R: Resource>(&mut self, resource: R) {
        let type_id = TypeId::of::<R>();
        self.resources.insert(type_id, Box::new(resource));
    }

    /// 获取资源
    pub fn get<R: Resource>(&self) -> Option<&R> {
        let type_id = TypeId::of::<R>();
        self.resources.get(&type_id)?.downcast_ref::<R>()
    }

    /// 获取资源（可变引用）
    pub fn get_mut<R: Resource>(&mut self) -> Option<&mut R> {
        let type_id = TypeId::of::<R>();
        self.resources.get_mut(&type_id)?.downcast_mut::<R>()
    }

    /// 检查是否有资源
    pub fn contains<R: Resource>(&self) -> bool {
        let type_id = TypeId::of::<R>();
        self.resources.contains_key(&type_id)
    }

    /// 移除资源
    pub fn remove<R: Resource>(&mut self) -> Option<R> {
        let type_id = TypeId::of::<R>();
        self.resources.remove(&type_id)?
            .downcast::<R>().ok().map(|r| *r)
    }
}

impl Default for Resources {
    fn default() -> Self {
        Self::new()
    }
}

/// 时间管理
pub struct Time {
    /// 固定更新间隔
    fixed_time: Duration,
    /// 上一帧时间
    last_frame_time: Instant,
    /// 帧计数
    frame_number: u64,
    /// 累计时间
    accumulated_time: Duration,
    /// 固定更新累计时间
    fixed_accumulated_time: Duration,
}

impl Time {
    /// 创建新的时间管理器
    pub fn new() -> Self {
        Self {
            fixed_time: Duration::from_secs_f32(1.0 / 60.0),
            last_frame_time: Instant::now(),
            frame_number: 0,
            accumulated_time: Duration::default(),
            fixed_accumulated_time: Duration::default(),
        }
    }

    /// 更新时间
    pub fn update(&mut self) {
        let now = Instant::now();
        let delta_time = now.duration_since(self.last_frame_time);
        self.last_frame_time = now;
        self.accumulated_time += delta_time;
        self.fixed_accumulated_time += delta_time;
        self.frame_number += 1;
    }

    /// 获取增量时间
    pub fn delta_time(&self) -> Duration {
        self.accumulated_time
    }

    /// 获取帧率
    pub fn fps(&self) -> f32 {
        if self.accumulated_time.as_secs_f32() > 0.0 {
            1.0 / self.accumulated_time.as_secs_f32()
        } else {
            0.0
        }
    }

    /// 设置固定时间步长
    pub fn set_fixed_time(&mut self, fixed_time: Duration) {
        self.fixed_time = fixed_time;
    }

    /// 检查是否需要固定更新
    pub fn step_fixed_update(&mut self) -> bool {
        if self.fixed_accumulated_time >= self.fixed_time {
            self.fixed_accumulated_time -= self.fixed_time;
            true
        } else {
            false
        }
    }

    /// 获取帧号
    pub fn frame_number(&self) -> u64 {
        self.frame_number
    }
}

impl Default for Time {
    fn default() -> Self {
        Self::new()
    }
}

/// 帧率限制器
pub struct FrameLimiter {
    /// 目标帧率
    target_fps: u32,
    /// 帧率限制策略
    strategy: FrameRateLimitStrategy,
    /// 上一帧时间
    last_frame_time: Instant,
}

impl FrameLimiter {
    /// 创建新的帧率限制器
    pub fn new(strategy: FrameRateLimitStrategy, target_fps: u32) -> Self {
        Self {
            target_fps,
            strategy,
            last_frame_time: Instant::now(),
        }
    }

    /// 等待下一帧
    pub fn wait(&mut self) {
        let target_frame_time = Duration::from_secs_f32(1.0 / self.target_fps as f32);
        let elapsed = self.last_frame_time.elapsed();

        match self.strategy {
            FrameRateLimitStrategy::Sleep => {
                if elapsed < target_frame_time {
                    std::thread::sleep(target_frame_time - elapsed);
                }
            }
            FrameRateLimitStrategy::Yield => {
                if elapsed < target_frame_time {
                    std::thread::yield_now();
                }
            }
            FrameRateLimitStrategy::Spin => {
                // 忙等待，不推荐用于生产环境
                while self.last_frame_time.elapsed() < target_frame_time {}
            }
        }

        self.last_frame_time = Instant::now();
    }
}

impl Default for FrameLimiter {
    fn default() -> Self {
        Self::new(FrameRateLimitStrategy::Sleep, 60)
    }
}

/// 帧率限制策略
#[derive(Debug, Clone)]
pub enum FrameRateLimitStrategy {
    /// 休眠等待
    Sleep,
    /// 让出CPU时间片
    Yield,
    /// 忙等待
    Spin,
}

/// 停止计时器
pub struct Stopwatch {
    /// 开始时间
    start_time: Option<Instant>,
    /// 累计时间
    accumulated_time: Duration,
    /// 是否运行中
    running: bool,
}

impl Stopwatch {
    /// 创建新的停止计时器
    pub fn new() -> Self {
        Self {
            start_time: None,
            accumulated_time: Duration::default(),
            running: false,
        }
    }

    /// 开始计时
    pub fn start(&mut self) {
        self.start_time = Some(Instant::now());
        self.running = true;
    }

    /// 停止计时
    pub fn stop(&mut self) {
        if let Some(start_time) = self.start_time {
            self.accumulated_time += start_time.elapsed();
            self.start_time = None;
            self.running = false;
        }
    }

    /// 重置计时器
    pub fn reset(&mut self) {
        self.start_time = None;
        self.accumulated_time = Duration::default();
        self.running = false;
    }

    /// 重启计时器
    pub fn restart(&mut self) {
        self.reset();
        self.start();
    }

    /// 获取运行时间
    pub fn elapsed(&self) -> Duration {
        if let Some(start_time) = self.start_time {
            self.accumulated_time + start_time.elapsed()
        } else {
            self.accumulated_time
        }
    }

    /// 检查是否运行中
    pub fn is_running(&self) -> bool {
        self.running
    }
}

impl Default for Stopwatch {
    fn default() -> Self {
        Self::new()
    }
}

/// 事件通道
pub struct EventChannel<T> {
    /// 事件队列
    events: Vec<T>,
    /// 读取器ID计数器
    reader_id_counter: usize,
    /// 读取器集合
    readers: HashMap<usize, usize>, // reader_id -> last_read_index
}

impl<T> EventChannel<T> {
    /// 创建新的事件通道
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            reader_id_counter: 0,
            readers: HashMap::new(),
        }
    }

    /// 创建带容量的事件通道
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            events: Vec::with_capacity(capacity),
            reader_id_counter: 0,
            readers: HashMap::new(),
        }
    }

    /// 发送事件
    pub fn send(&mut self, event: T) {
        self.events.push(event);
    }

    /// 注册读取器
    pub fn register_reader(&mut self) -> usize {
        let reader_id = self.reader_id_counter;
        self.reader_id_counter += 1;
        self.readers.insert(reader_id, 0);
        reader_id
    }

    /// 读取事件
    pub fn read(&mut self, reader_id: &mut usize) -> impl Iterator<Item = &T> {
        let start_index = self.readers.get(reader_id).copied().unwrap_or(0);
        let end_index = self.events.len();

        if start_index < end_index {
            *self.readers.get_mut(reader_id).unwrap() = end_index;
            self.events[start_index..end_index].iter()
        } else {
            self.events[end_index..end_index].iter()
        }
    }

    /// 清空事件
    pub fn clear(&mut self) {
        self.events.clear();
        for last_index in self.readers.values_mut() {
            *last_index = 0;
        }
    }

    /// 获取事件数量
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// 检查是否为空
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

impl<T> Default for EventChannel<T> {
    fn default() -> Self {
        Self::new()
    }
}