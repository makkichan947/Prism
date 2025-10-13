//! 状态机模块
//!
//! 提供游戏状态管理和转换，参考Amethyst的状态系统

use crate::core::{Resources, World};
use crate::core::game_data::DataDispose;
use std::fmt::Debug;

/// 状态trait
pub trait State<T, E = StateEvent> {
    /// 在状态开始时调用
    fn on_start(&mut self, _data: StateData<T>) {}

    /// 在状态结束时调用
    fn on_stop(&mut self, _data: StateData<T>) {}

    /// 在状态暂停时调用
    fn on_pause(&mut self, _data: StateData<T>) {}

    /// 在状态恢复时调用
    fn on_resume(&mut self, _data: StateData<T>) {}

    /// 处理事件
    fn handle_event(&mut self, _data: StateData<T>, _event: E) -> Trans<T, E> {
        Trans::None
    }

    /// 固定更新（用于物理等固定时间步长的系统）
    fn fixed_update(&mut self, _data: StateData<T>) -> Trans<T, E> {
        Trans::None
    }

    /// 常规更新
    fn update(&mut self, _data: StateData<T>) -> Trans<T, E> {
        Trans::None
    }

    /// 获取状态名称（用于调试）
    fn name(&self) -> &str {
        std::any::type_name::<Self>()
    }
}

/// 状态数据
pub struct StateData<'a, T> {
    /// ECS世界
    pub world: &'a mut World,
    /// 资源管理器
    pub resources: &'a mut Resources,
    /// 游戏数据
    pub data: &'a mut T,
}

impl<'a, T> StateData<'a, T> {
    /// 创建新的状态数据
    pub fn new(world: &'a mut World, resources: &'a mut Resources, data: &'a mut T) -> Self {
        Self {
            world,
            resources,
            data,
        }
    }
}

/// 状态转换
#[derive(Debug)]
pub enum Trans<T, E = StateEvent> {
    /// 无转换
    None,
    /// 切换到新状态
    Switch(Box<dyn State<T, E>>),
    /// 压入新状态
    Push(Box<dyn State<T, E>>),
    /// 弹出当前状态
    Pop,
    /// 退出游戏
    Quit,
    /// 失败
    Failure(Box<dyn std::error::Error>),
}

impl<T, E> Trans<T, E> {
    /// 检查是否是退出转换
    pub fn is_quit(&self) -> bool {
        matches!(self, Trans::Quit)
    }

    /// 检查是否是失败转换
    pub fn is_failure(&self) -> bool {
        matches!(self, Trans::Failure(_))
    }

    /// 获取失败错误
    pub fn failure_error(&self) -> Option<&Box<dyn std::error::Error>> {
        match self {
            Trans::Failure(error) => Some(error),
            _ => None,
        }
    }
}

/// 状态机
pub struct StateMachine<'a, T, E = StateEvent> {
    /// 状态栈
    states: Vec<Box<dyn State<T, E>>>,
    /// 是否运行中
    running: bool,
    /// 状态机生命周期
    phantom: std::marker::PhantomData<&'a ()>,
}

impl<'a, T, E> StateMachine<'a, T, E>
where
    E: Clone + Send + Sync + 'static,
{
    /// 创建新的状态机
    pub fn new(initial_state: impl State<T, E> + 'a) -> Self {
        Self {
            states: vec![Box::new(initial_state)],
            running: false,
            phantom: std::marker::PhantomData,
        }
    }

    /// 启动状态机
    pub fn start(&mut self, mut data: StateData<T>) -> Result<(), String> {
        if self.states.is_empty() {
            return Err("状态机中没有状态".to_string());
        }

        self.running = true;
        self.states.last_mut().unwrap().on_start(data);

        Ok(())
    }

    /// 停止状态机
    pub fn stop(&mut self, mut data: StateData<T>) {
        if let Some(state) = self.states.last_mut() {
            state.on_stop(data);
        }
        self.running = false;
    }

    /// 处理事件
    pub fn handle_event(&mut self, mut data: StateData<T>, event: E) -> Result<(), String> {
        if let Some(state) = self.states.last_mut() {
            let trans = state.handle_event(data, event);
            self.handle_trans(trans, data)?;
        }
        Ok(())
    }

    /// 固定更新
    pub fn fixed_update(&mut self, mut data: StateData<T>) -> Result<(), String> {
        if let Some(state) = self.states.last_mut() {
            let trans = state.fixed_update(data);
            self.handle_trans(trans, data)?;
        }
        Ok(())
    }

    /// 常规更新
    pub fn update(&mut self, mut data: StateData<T>) -> Result<(), String> {
        if let Some(state) = self.states.last_mut() {
            let trans = state.update(data);
            self.handle_trans(trans, data)?;
        }
        Ok(())
    }

    /// 处理状态转换
    fn handle_trans(&mut self, trans: Trans<T, E>, mut data: StateData<T>) -> Result<(), String> {
        match trans {
            Trans::None => {
                // 无转换
            }
            Trans::Switch(new_state) => {
                // 停止当前状态
                if let Some(current_state) = self.states.last_mut() {
                    current_state.on_stop(data);
                }

                // 启动新状态
                self.states.pop();
                self.states.push(new_state);
                if let Some(state) = self.states.last_mut() {
                    state.on_start(data);
                }
            }
            Trans::Push(new_state) => {
                // 暂停当前状态
                if let Some(current_state) = self.states.last_mut() {
                    current_state.on_pause(data);
                }

                // 压入新状态
                self.states.push(new_state);
                if let Some(state) = self.states.last_mut() {
                    state.on_start(data);
                }
            }
            Trans::Pop => {
                // 停止当前状态
                if let Some(current_state) = self.states.last_mut() {
                    current_state.on_stop(data);
                }

                // 弹出状态
                self.states.pop();

                // 恢复上一个状态
                if let Some(state) = self.states.last_mut() {
                    state.on_resume(data);
                }
            }
            Trans::Quit => {
                self.running = false;
            }
            Trans::Failure(error) => {
                log::error!("状态执行失败: {}", error);
                self.running = false;
                return Err(format!("状态执行失败: {}", error));
            }
        }

        Ok(())
    }

    /// 检查是否运行中
    pub fn is_running(&self) -> bool {
        self.running && !self.states.is_empty()
    }

    /// 获取当前状态
    pub fn current_state(&self) -> Option<&dyn State<T, E>> {
        self.states.last().map(|s| s.as_ref())
    }

    /// 获取状态栈大小
    pub fn state_count(&self) -> usize {
        self.states.len()
    }

    /// 清空状态栈
    pub fn clear(&mut self) {
        self.states.clear();
        self.running = false;
    }
}

/// 空状态
pub struct EmptyState;

impl<T, E> State<T, E> for EmptyState {
    fn name(&self) -> &str {
        "EmptyState"
    }
}

/// 简单状态trait
pub trait SimpleState {
    /// 在状态开始时调用
    fn on_start(&mut self, _data: StateData<GameData>) {}

    /// 处理事件
    fn handle_event(&mut self, _data: StateData<GameData>, _event: StateEvent) -> SimpleTrans {
        Trans::None
    }

    /// 固定更新
    fn fixed_update(&mut self, _data: StateData<GameData>) -> SimpleTrans {
        Trans::None
    }

    /// 常规更新
    fn update(&mut self, _data: StateData<GameData>) -> SimpleTrans {
        Trans::None
    }
}

/// 简单状态转换
pub type SimpleTrans = Trans<GameData, StateEvent>;

/// 状态事件
#[derive(Debug, Clone)]
pub enum StateEvent {
    /// 窗口事件
    Window(WindowEvent),
    /// 输入事件
    Input(InputEvent),
    /// UI事件
    Ui(UiEvent),
    /// 自定义事件
    Custom(Box<dyn std::any::Any + Send + Sync>),
}

/// 窗口事件
#[derive(Debug, Clone)]
pub enum WindowEvent {
    /// 窗口大小改变
    Resized { width: u32, height: u32 },
    /// 窗口获得焦点
    Focused,
    /// 窗口失去焦点
    LostFocus,
    /// 窗口关闭请求
    CloseRequested,
    /// 窗口移动
    Moved { x: i32, y: i32 },
}

/// 输入事件
#[derive(Debug, Clone)]
pub enum InputEvent {
    /// 键盘输入
    Keyboard { key_code: winit::event::VirtualKeyCode, state: winit::event::ElementState },
    /// 鼠标移动
    MouseMotion { delta: (f64, f64) },
    /// 鼠标按钮
    MouseButton { button: winit::event::MouseButton, state: winit::event::ElementState },
    /// 鼠标滚轮
    MouseWheel { delta: winit::event::MouseScrollDelta },
    /// 游戏手柄输入
    Gamepad { gamepad_id: u32, input: GamepadInput },
}

/// 游戏手柄输入
#[derive(Debug, Clone)]
pub enum GamepadInput {
    /// 按钮输入
    Button { button: GamepadButton, state: winit::event::ElementState },
    /// 轴输入
    Axis { axis: GamepadAxis, value: f32 },
}

/// 游戏手柄按钮
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamepadButton {
    /// A按钮
    A,
    /// B按钮
    B,
    /// X按钮
    X,
    /// Y按钮
    Y,
    /// 左肩键
    LeftShoulder,
    /// 右肩键
    RightShoulder,
    /// 选择按钮
    Select,
    /// 开始按钮
    Start,
    /// 左摇杆按下
    LeftStick,
    /// 右摇杆按下
    RightStick,
}

/// 游戏手柄轴
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamepadAxis {
    /// 左摇杆X轴
    LeftStickX,
    /// 左摇杆Y轴
    LeftStickY,
    /// 右摇杆X轴
    RightStickX,
    /// 右摇杆Y轴
    RightStickY,
    /// 左扳机
    LeftTrigger,
    /// 右扳机
    RightTrigger,
}

/// UI事件
#[derive(Debug, Clone)]
pub enum UiEvent {
    /// 按钮点击
    ButtonClicked { button_id: String },
    /// 文本输入
    TextInput { text: String },
    /// 选择改变
    SelectionChanged { selection: String },
    /// 窗口关闭
    WindowClosed { window_id: String },
}

/// 状态事件读取器
pub struct StateEventReader {
    /// 事件读取器ID
    event_reader_id: Option<usize>,
}

impl StateEventReader {
    /// 创建新的状态事件读取器
    pub fn new() -> Self {
        Self {
            event_reader_id: None,
        }
    }
}

impl EventReader for StateEventReader {
    type Event = StateEvent;

    fn read<'a>(self, resources: &'a Resources, events: &mut Vec<Self::Event>) {
        // 读取事件通道中的事件
        if let Some(event_channel) = resources.get::<EventChannel<StateEvent>>() {
            // TODO: 实现事件读取
        }
    }

    fn setup(&mut self, resources: &mut Resources) {
        // 设置事件读取器
        if let Some(event_channel) = resources.get_mut::<EventChannel<StateEvent>>() {
            // TODO: 注册读取器
        }
    }
}

impl Default for StateEventReader {
    fn default() -> Self {
        Self::new()
    }
}

// 导入需要的类型
use crate::core::{EventChannel, EventReader};
use crate::core::game_data::GameData;