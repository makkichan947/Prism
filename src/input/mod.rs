
//! 输入管理模块
//!
//! 提供完整的输入处理功能，包括键盘、鼠标、手柄、触摸等

use crate::math::{Vec2, Vec3};
use std::collections::{HashMap, HashSet};
use winit::event::{ElementState, KeyboardInput, MouseButton, VirtualKeyCode, MouseScrollDelta, TouchPhase};
use std::time::{Duration, Instant};

/// 输入管理器
pub struct InputManager {
    /// 键盘状态
    keyboard_state: KeyboardState,
    /// 鼠标状态
    mouse_state: MouseState,
    /// 手柄状态
    gamepad_state: GamepadState,
    /// 触摸状态
    touch_state: TouchState,
    /// 输入映射
    input_mapping: InputMapping,
    /// 输入缓冲区
    input_buffer: InputBuffer,
    /// 输入设置
    settings: InputSettings,
}

/// 键盘状态
#[derive(Debug, Clone)]
pub struct KeyboardState {
    /// 按键状态映射
    key_states: HashMap<VirtualKeyCode, KeyState>,
    /// 按键按下事件
    key_down_events: Vec<KeyEvent>,
    /// 按键释放事件
    key_up_events: Vec<KeyEvent>,
    /// 文本输入
    text_input: String,
    /// 按键重复
    key_repeat: KeyRepeatSettings,
}

/// 按键状态
#[derive(Debug, Clone)]
pub struct KeyState {
    /// 是否按下
    pub pressed: bool,
    /// 按下时间
    pub press_time: Instant,
    /// 重复计数
    pub repeat_count: u32,
}

/// 按键事件
#[derive(Debug, Clone)]
pub struct KeyEvent {
    /// 按键代码
    pub key_code: VirtualKeyCode,
    /// 事件时间
    pub timestamp: Instant,
    /// 是否重复
    pub repeat: bool,
}

/// 按键重复设置
#[derive(Debug, Clone)]
pub struct KeyRepeatSettings {
    /// 初始延迟（毫秒）
    pub initial_delay: u64,
    /// 重复间隔（毫秒）
    pub repeat_interval: u64,
    /// 启用重复
    pub enabled: bool,
}

/// 鼠标状态
#[derive(Debug, Clone)]
pub struct MouseState {
    /// 鼠标位置
    pub position: Vec2,
    /// 鼠标增量
    pub delta: Vec2,
    /// 鼠标按钮状态
    pub button_states: HashMap<MouseButton, ButtonState>,
    /// 滚轮增量
    pub wheel_delta: Vec2,
    /// 鼠标事件
    pub events: Vec<MouseEvent>,
    /// 鼠标灵敏度
    pub sensitivity: f32,
    /// 是否锁定鼠标
    pub cursor_locked: bool,
    /// 是否隐藏鼠标
    pub cursor_hidden: bool,
}

/// 按钮状态
#[derive(Debug, Clone)]
pub struct ButtonState {
    /// 是否按下
    pub pressed: bool,
    /// 按下时间
    pub press_time: Instant,
    /// 点击计数
    pub click_count: u32,
}

/// 鼠标事件
#[derive(Debug, Clone)]
pub struct MouseEvent {
    /// 事件类型
    pub event_type: MouseEventType,
    /// 鼠标位置
    pub position: Vec2,
    /// 按钮
    pub button: Option<MouseButton>,
    /// 时间戳
    pub timestamp: Instant,
}

/// 鼠标事件类型
#[derive(Debug, Clone)]
pub enum MouseEventType {
    /// 按钮按下
    ButtonDown,
    /// 按钮释放
    ButtonUp,
    /// 鼠标移动
    Move,
    /// 滚轮滚动
    Wheel,
    /// 进入窗口
    Enter,
    /// 离开窗口
    Leave,
}

/// 手柄状态
#[derive(Debug, Clone)]
pub struct GamepadState {
    /// 连接的手柄
    connected_gamepads: HashMap<u32, GamepadDevice>,
    /// 手柄事件
    gamepad_events: Vec<GamepadEvent>,
}

/// 手柄设备
#[derive(Debug, Clone)]
pub struct GamepadDevice {
    /// 手柄ID
    pub id: u32,
    /// 手柄名称
    pub name: String,
    /// 连接状态
    pub connected: bool,
    /// 摇杆状态
    pub left_stick: Vec2,
    /// 右摇杆状态
    pub right_stick: Vec2,
    /// 扳机状态
    pub triggers: Vec2,
    /// 按钮状态
    pub button_states: HashMap<GamepadButton, ButtonState>,
    /// 手柄振动
    pub rumble: GamepadRumble,
}

/// 手柄按钮
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    /// 左扳机
    LeftTrigger,
    /// 右扳机
    RightTrigger,
    /// 选择按钮
    Select,
    /// 开始按钮
    Start,
    /// 左摇杆按下
    LeftStick,
    /// 右摇杆按下
    RightStick,
    /// 上方向键
    DPadUp,
    /// 下方向键
    DPadDown,
    /// 左方向键
    DPadLeft,
    /// 右方向键
    DPadRight,
}

/// 手柄振动
#[derive(Debug, Clone)]
pub struct GamepadRumble {
    /// 左马达强度
    pub left_motor: f32,
    /// 右马达强度
    pub right_motor: f32,
    /// 振动持续时间
    pub duration: Duration,
}

/// 手柄事件
#[derive(Debug, Clone)]
pub struct GamepadEvent {
    /// 手柄ID
    pub gamepad_id: u32,
    /// 事件类型
    pub event_type: GamepadEventType,
    /// 事件时间
    pub timestamp: Instant,
}

/// 手柄事件类型
#[derive(Debug, Clone)]
pub enum GamepadEventType {
    /// 手柄连接
    Connected,
    /// 手柄断开
    Disconnected,
    /// 按钮按下
    ButtonDown(GamepadButton),
    /// 按钮释放
    ButtonUp(GamepadButton),
    /// 摇杆移动
    AxisChanged { axis: GamepadAxis, value: f32 },
}

/// 手柄轴
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

/// 触摸状态
#[derive(Debug, Clone)]
pub struct TouchState {
    /// 触摸点集合
    touches: HashMap<u64, TouchPoint>,
    /// 触摸事件
    touch_events: Vec<TouchEvent>,
}

/// 触摸点
#[derive(Debug, Clone)]
pub struct TouchPoint {
    /// 触摸ID
    pub id: u64,
    /// 位置
    pub position: Vec2,
    /// 压力
    pub pressure: f32,
    /// 阶段
    pub phase: TouchPhase,
    /// 开始时间
    pub start_time: Instant,
}

/// 触摸事件
#[derive(Debug, Clone)]
pub struct TouchEvent {
    /// 触摸ID
    pub touch_id: u64,
    /// 事件类型
    pub event_type: TouchEventType,
    /// 位置
    pub position: Vec2,
    /// 时间戳
    pub timestamp: Instant,
}

/// 触摸事件类型
#[derive(Debug, Clone)]
pub enum TouchEventType {
    /// 开始触摸
    Started,
    /// 触摸移动
    Moved,
    /// 结束触摸
    Ended,
    /// 取消触摸
    Cancelled,
}

/// 输入映射
#[derive(Debug, Clone)]
pub struct InputMapping {
    /// 动作映射
    action_mappings: HashMap<String, InputAction>,
    /// 轴映射
    axis_mappings: HashMap<String, InputAxis>,
}

/// 输入动作
#[derive(Debug, Clone)]
pub struct InputAction {
    /// 动作名称
    pub name: String,
    /// 按键列表
    pub keys: Vec<VirtualKeyCode>,
    /// 鼠标按钮列表
    pub mouse_buttons: Vec<MouseButton>,
    /// 手柄按钮列表
    pub gamepad_buttons: Vec<GamepadButton>,
    /// 修饰键
    pub modifiers: InputModifiers,
}

/// 输入轴
#[derive(Debug, Clone)]
pub struct InputAxis {
    /// 轴名称
    pub name: String,
    /// 按键映射（正向/负向）
    pub key_mapping: HashMap<VirtualKeyCode, f32>,
    /// 鼠标映射
    pub mouse_mapping: HashMap<MouseAxis, f32>,
    /// 手柄映射
    pub gamepad_mapping: HashMap<GamepadAxis, f32>,
    /// 灵敏度
    pub sensitivity: f32,
    /// 死区
    pub dead_zone: f32,
    /// 指数
    pub exponent: f32,
}

/// 鼠标轴
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseAxis {
    /// X轴
    X,
    /// Y轴
    Y,
    /// 滚轮X
    WheelX,
    /// 滚轮Y
    WheelY,
}

/// 输入修饰键
#[derive(Debug, Clone)]
pub struct InputModifiers {
    /// Ctrl键
    pub ctrl: bool,
    /// Shift键
    pub shift: bool,
    /// Alt键
    pub alt: bool,
    /// 命令键（Mac）
    pub command: bool,
}

/// 输入缓冲区
#[derive(Debug, Clone)]
pub struct InputBuffer {
    /// 按键事件缓冲区
    key_events: Vec<KeyEvent>,
    /// 鼠标事件缓冲区
    mouse_events: Vec<MouseEvent>,
    /// 手柄事件缓冲区
    gamepad_events: Vec<GamepadEvent>,
    /// 触摸事件缓冲区
    touch_events: Vec<TouchEvent>,
    /// 最大缓冲区大小
    max_size: usize,
}

/// 输入设置
#[derive(Debug, Clone)]
pub struct InputSettings {
    /// 鼠标灵敏度
    pub mouse_sensitivity: f32,
    /// 手柄灵敏度
    pub gamepad_sensitivity: f32,
    /// 启用鼠标加速
    pub mouse_acceleration: bool,
    /// 启用手柄死区
    pub gamepad_deadzone: bool,
    /// 启用按键重复
    pub key_repeat: bool,
    /// 启用多点触控
    pub multi_touch: bool,
    /// 输入捕获模式
    pub capture_mode: InputCaptureMode,
}

/// 输入捕获模式
#[derive(Debug, Clone)]
pub enum InputCaptureMode {
    /// 正常模式
    Normal,
    /// 捕获模式（锁定鼠标）
    Capture,
    /// 锁定模式（隐藏鼠标）
    Lock,
    /// 游戏模式（独占输入）
    GameMode,
}

impl InputManager {
    /// 创建新的输入管理器
    pub fn new() -> Self {
        Self {
            keyboard_state: KeyboardState::new(),
            mouse_state: MouseState::new(),
            gamepad_state: GamepadState::new(),
            touch_state: TouchState::new(),
            input_mapping: InputMapping::new(),
            input_buffer: InputBuffer::new(),
            settings: InputSettings::default(),
        }
    }

    /// 处理键盘输入事件
    pub fn handle_keyboard_input(&mut self, input: KeyboardInput) {
        if let Some(key_code) = input.virtual_keycode {
            match input.state {
                ElementState::Pressed => {
                    self.keyboard_state.press_key(key_code);
                    self.input_buffer.add_key_event(KeyEvent {
                        key_code,
                        timestamp: Instant::now(),
                        repeat: false,
                    });
                }
                ElementState::Released => {
                    self.keyboard_state.release_key(key_code);
                    self.input_buffer.add_key_event(KeyEvent {
                        key_code,
                        timestamp: Instant::now(),
                        repeat: false,
                    });
                }
            }
        }
    }

    /// 处理鼠标移动事件
    pub fn handle_mouse_motion(&mut self, delta: (f64, f64)) {
        let delta_vec = Vec2::new(delta.0 as f32, delta.1 as f32);

        if self.settings.mouse_acceleration {
            // 应用鼠标加速
            let length = delta_vec.length();
            let accelerated_length = length * (1.0 + length * 0.1);
            self.mouse_state.delta = delta_vec.normalize() * accelerated_length;
        } else {
            self.mouse_state.delta = delta_vec;
        }

        self.mouse_state.position += self.mouse_state.delta * self.settings.mouse_sensitivity;

        self.input_buffer.add_mouse_event(MouseEvent {
            event_type: MouseEventType::Move,
            position: self.mouse_state.position,
            button: None,
            timestamp: Instant::now(),
        });
    }

    /// 处理鼠标按钮事件
    pub fn handle_mouse_button(&mut self, button: MouseButton, state: ElementState) {
        match state {
            ElementState::Pressed => {
                self.mouse_state.press_button(button);
            }
            ElementState::Released => {
                self.mouse_state.release_button(button);
            }
        }

        self.input_buffer.add_mouse_event(MouseEvent {
            event_type: if state == ElementState::Pressed {
                MouseEventType::ButtonDown
            } else {
                MouseEventType::ButtonUp
            },
            position: self.mouse_state.position,
            button: Some(button),
            timestamp: Instant::now(),
        });
    }

    /// 处理鼠标滚轮事件
    pub fn handle_mouse_wheel(&mut self, delta: MouseScrollDelta) {
        let wheel_delta = match delta {
            MouseScrollDelta::LineDelta(_, y) => Vec2::new(0.0, y),
            MouseScrollDelta::PixelDelta(pos) => Vec2::new(pos.x as f32, pos.y as f32),
        };

        self.mouse_state.wheel_delta = wheel_delta;

        self.input_buffer.add_mouse_event(MouseEvent {
            event_type: MouseEventType::Wheel,
            position: self.mouse_state.position,
            button: None,
            timestamp: Instant::now(),
        });
    }

    /// 更新输入状态
    pub fn update(&mut self, delta_time: Duration) {
        // 更新键盘重复
        self.keyboard_state.update_key_repeat(delta_time);

        // 更新手柄状态
        self.gamepad_state.update();

        // 更新触摸状态
        self.touch_state.update();

        // 清空事件缓冲区
        self.input_buffer.clear_old_events();
    }

    /// 检查按键是否按下
    pub fn is_key_pressed(&self, key_code: VirtualKeyCode) -> bool {
        self.keyboard_state.is_key_pressed(key_code)
    }

    /// 检查按键是否刚按下
    pub fn is_key_just_pressed(&self, key_code: VirtualKeyCode) -> bool {
        self.keyboard_state.is_key_just_pressed(key_code)
    }

    /// 检查按键是否刚释放
    pub fn is_key_just_released(&self, key_code: VirtualKeyCode) -> bool {
        self.keyboard_state.is_key_just_released(key_code)
    }

    /// 检查鼠标按钮是否按下
    pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        self.mouse_state.is_button_pressed(button)
    }

    /// 检查鼠标按钮是否刚按下
    pub fn is_mouse_button_just_pressed(&self, button: MouseButton) -> bool {
        self.mouse_state.is_button_just_pressed(button)
    }

    /// 获取鼠标位置
    pub fn mouse_position(&self) -> Option<Vec2> {
        Some(self.mouse_state.position)
    }

    /// 获取鼠标增量
    pub fn mouse_delta(&self) -> Vec2 {
        self.mouse_state.delta
    }

    /// 获取滚轮增量
    pub fn wheel_delta(&self) -> Vec2 {
        self.mouse_state.wheel_delta
    }

    /// 获取动作值
    pub fn get_action_value(&self, action_name: &str) -> f32 {
        if let Some(action) = self.input_mapping.action_mappings.get(action_name) {
            // 检查按键
            for &key in &action.keys {
                if self.is_key_pressed(key) {
                    return 1.0;
                }
            }

            // 检查鼠标按钮
            for &button in &action.mouse_buttons {
                if self.is_mouse_button_pressed(button) {
                    return 1.0;
                }
            }

            // 检查手柄按钮
            for &button in &action.gamepad_buttons {
                if self.is_gamepad_button_pressed(0, button) {
                    return 1.0;
                }
            }
        }

        0.0
    }

    /// 获取轴值
    pub fn get_axis_value(&self, axis_name: &str) -> f32 {
        if let Some(axis) = self.input_mapping.axis_mappings.get(axis_name) {
            let mut value = 0.0;

            // 检查按键映射
            for (key, scale) in &axis.key_mapping {
                if self.is_key_pressed(*key) {
                    value += *scale;
                }
            }

            // 检查鼠标映射
            for (mouse_axis, scale) in &axis.mouse_mapping {
                let axis_value = match mouse_axis {
                    MouseAxis::X => self.mouse_delta().x,
                    MouseAxis::Y => self.mouse_delta().y,
                    MouseAxis::WheelX => self.wheel_delta().x,
                    MouseAxis::WheelY => self.wheel_delta().y,
                };
                value += axis_value * scale;
            }

            // 检查手柄映射
            for (gamepad_axis, scale) in &axis.gamepad_mapping {
                let axis_value = self.get_gamepad_axis_value(0, *gamepad_axis);
                value += axis_value * scale;
            }

            // 应用死区和指数
            if value.abs() < axis.dead_zone {
                0.0
            } else {
                value.signum() * (value.abs().powf(axis.exponent))
            }
        } else {
            0.0
        }
    }

    /// 检查手柄按钮是否按下
    pub fn is_gamepad_button_pressed(&self, gamepad_id: u32, button: GamepadButton) -> bool {
        if let Some(gamepad) = self.gamepad_state.connected_gamepads.get(&gamepad_id) {
            if let Some(button_state) = gamepad.button_states.get(&button) {
                return button_state.pressed;
            }
        }
        false
    }

    /// 获取手柄轴值
    pub fn get_gamepad_axis_value(&self, gamepad_id: u32, axis: GamepadAxis) -> f32 {
        if let Some(gamepad) = self.gamepad_state.connected_gamepads.get(&gamepad_id) {
            match axis {
                GamepadAxis::LeftStickX => gamepad.left_stick.x,
                GamepadAxis::LeftStickY => gamepad.left_stick.y,
                GamepadAxis::RightStickX => gamepad.right_stick.x,
                GamepadAxis::RightStickY => gamepad.right_stick.y,
                GamepadAxis::LeftTrigger => gamepad.triggers.x,
                GamepadAxis::RightTrigger => gamepad.triggers.y,
            }
        } else {
            0.0
        }
    }

    /// 设置鼠标位置
    pub fn set_mouse_position(&mut self, position: Vec2) {
        self.mouse_state.position = position;
    }

    /// 锁定鼠标
    pub fn lock_mouse(&mut self, lock: bool) {
        self.mouse_state.cursor_locked = lock;
    }

    /// 隐藏鼠标
    pub fn hide_mouse(&mut self, hide: bool) {
        self.mouse_state.cursor_hidden = hide;
    }

    /// 添加输入映射
    pub fn add_action_mapping(&mut self, action_name: String, action: InputAction) {
        self.input_mapping.action_mappings.insert(action_name, action);
    }

    /// 添加轴映射
    pub fn add_axis_mapping(&mut self, axis_name: String, axis: InputAxis) {
        self.input_mapping.axis_mappings.insert(axis_name, axis);
    }

    /// 获取输入统计信息
    pub fn get_stats(&self) -> InputStats {
        InputStats {
            active_keys: self.keyboard_state.key_states.values().filter(|s| s.pressed).count(),
            active_mouse_buttons: self.mouse_state.button_states.values().filter(|s| s.pressed).count(),
            connected_gamepads: self.gamepad_state.connected_gamepads.len(),
            active_touches: self.touch_state.touches.len(),
            buffered_events: self.input_buffer.key_events.len() +
                           self.input_buffer.mouse_events.len() +
                           self.input_buffer.gamepad_events.len() +
                           self.input_buffer.touch_events.len(),
        }
    }
}

impl KeyboardState {
    /// 创建新的键盘状态
    pub fn new() -> Self {
        Self {
            key_states: HashMap::new(),
            key_down_events: Vec::new(),
            key_up_events: Vec::new(),
            text_input: String::new(),
            key_repeat: KeyRepeatSettings::default(),
        }
    }

    /// 按下按键
    pub fn press_key(&mut self, key_code: VirtualKeyCode) {
        let now = Instant::now();
        let key_state = self.key_states.entry(key_code).or_insert_with(|| KeyState {
            pressed: false,
            press_time: now,
            repeat_count: 0,
        });

        if !key_state.pressed {
            key_state.pressed = true;
            key_state.press_time = now;
            self.key_down_events.push(KeyEvent {
                key_code,
                timestamp: now,
                repeat: false,
            });
        }
    }

    /// 释放按键
    pub fn release_key(&mut self, key_code: VirtualKeyCode) {
        if let Some(key_state) = self.key_states.get_mut(&key_code) {
            key_state.pressed = false;
            self.key_up_events.push(KeyEvent {
                key_code,
                timestamp: Instant::now(),
                repeat: false,
            });
        }
    }

    /// 检查按键是否按下
    pub fn is_key_pressed(&self, key_code: VirtualKeyCode) -> bool {
        self.key_states.get(&key_code).map_or(false, |s| s.pressed)
    }

    /// 检查按键是否刚按下
    pub fn is_key_just_pressed(&self, key_code: VirtualKeyCode) -> bool {
        self.key_down_events.iter().any(|e| e.key_code == key_code && !e.repeat)
    }

    /// 检查按键是否刚释放
    pub fn is_key_just_released(&self, key_code: VirtualKeyCode) -> bool {
        self.key_up_events.iter().any(|e| e.key_code == key_code)
    }

    /// 更新按键重复
    fn update_key_repeat(&mut self, delta_time: Duration) {
        if !self.key_repeat.enabled {
            return;
        }

        let elapsed_ms = delta_time.as_millis() as u64;

        for (key_code, key_state) in &mut self.key_states {
            if key_state.pressed {
                let time_since_press = key_state.press_time.elapsed().as_millis() as u64;

                if time_since_press > self.key_repeat.initial_delay {
                    let repeat_interval = self.key_repeat.repeat_interval;
                    let time_since_last_repeat = time_since_press - self.key_repeat.initial_delay;

                    if time_since_last_repeat % repeat_interval < elapsed_ms {
                        self.key_down_events.push(KeyEvent {
                            key_code: *key_code,
                            timestamp: Instant::now(),
                            repeat: true,
                        });
                        key_state.repeat_count += 1;
                    }
                }
            }
        }
    }
}

impl MouseState {
    /// 创建新的鼠标状态
    pub fn new() -> Self {
        Self {
            position: Vec2::ZERO,
            delta: Vec2::ZERO,
            button_states: HashMap::new(),
            wheel_delta: Vec2::ZERO,
            events: Vec::new(),
            sensitivity: 1.0,
            cursor_locked: false,
            cursor_hidden: false,
        }
    }

    /// 按下鼠标按钮
    pub fn press_button(&mut self, button: MouseButton) {
        let now = Instant::now();
        let button_state = self.button_states.entry(button).or_insert_with(|| ButtonState {
            pressed: false,
            press_time: now,
            click_count: 0,
        });

        if !button_state.pressed {
            button_state.pressed = true;
            button_state.press_time = now;
            button_state.click_count += 1;
        }
    }

    /// 释放鼠标按钮
    pub fn release_button(&mut self, button: MouseButton) {
        if let Some(button_state) = self.button_states.get_mut(&button) {
            button_state.pressed = false;
        }
    }

    /// 检查鼠标按钮是否按下
    pub fn is_button_pressed(&self, button: MouseButton) -> bool {
        self.button_states.get(&button).map_or(false, |s| s.pressed)
    }

    /// 检查鼠标按钮是否刚按下
    pub fn is_button_just_pressed(&self, button: MouseButton) -> bool {
        self.events.iter().any(|e| {
            matches!(e.event_type, MouseEventType::ButtonDown) &&
            e.button == Some(button)
        })
    }
}

impl GamepadState {
    /// 创建新的手柄状态
    pub fn new() -> Self {
        Self {
            connected_gamepads: HashMap::new(),
            gamepad_events: Vec::new(),
        }
    }

    /// 更新手柄状态
    pub fn update(&mut self) {
        // TODO: 更新手柄连接状态和输入
    }
}

impl TouchState {
    /// 创建新的触摸状态
    pub fn new() -> Self {
        Self {
            touches: HashMap::new(),
            touch_events: Vec::new(),
        }
    }

    /// 更新触摸状态
    pub fn update(&mut self) {
        // TODO: 更新触摸点状态
    }
}

impl InputMapping {
    /// 创建新的输入映射
    pub fn new() -> Self {
        Self {
            action_mappings: HashMap::new(),
            axis_mappings: HashMap::new(),
        }
    }
}

impl InputBuffer {
    /// 创建新的输入缓冲区
    pub fn new() -> Self {
        Self {
            key_events: Vec::new(),
            mouse_events: Vec::new(),
            gamepad_events: Vec::new(),
            touch_events: Vec::new(),
            max_size: 1000,
        }
    }

    /// 添加按键事件
    pub fn add_key_event(&mut self, event: KeyEvent) {
        self.key_events.push(event);
        self.trim_to_max_size();
    }

    /// 添加鼠标事件
    pub fn add_mouse_event(&mut self, event: MouseEvent) {
        self.mouse_events.push(event);
        self.trim_to_max_size();
    }

    /// 添加手柄事件
    pub fn add_gamepad_event(&mut self, event: GamepadEvent) {
        self.gamepad_events.push(event);
        self.trim_to_max_size();
    }

    /// 添加触摸事件
    pub fn add_touch_event(&mut self, event: TouchEvent) {
        self.touch_events.push(event);
        self.trim_to_max_size();
    }

    /// 修剪到最大大小
    fn trim_to_max_size(&mut self) {
        while self.key_events.len() > self.max_size {
            self.key_events.remove(0);
        }
        while self.mouse_events.len() > self.max_size {
            self.mouse_events.remove(0);
        }
        while self.gamepad_events.len() > self.max_size {
            self.gamepad_events.remove(0);
        }
        while self.touch_events.len() > self.max_size {
            self.touch_events.remove(0);
        }
    }

    /// 清空旧事件
    pub fn clear_old_events(&mut self) {
        let cutoff = Instant::now() - Duration::from_secs(1);
        self.key_events.retain(|e| e.timestamp > cutoff);
        self.mouse_events.retain(|e| e.timestamp > cutoff);
        self.gamepad_events.retain(|e| e.timestamp > cutoff);
        self.touch_events.retain(|e| e.timestamp > cutoff);
    }
}

impl Default for KeyRepeatSettings {
    fn default() -> Self {
        Self {
            initial_delay: 500, // 500ms
            repeat_interval: 50, // 50ms
            enabled: true,
        }
    }
}

impl Default for InputSettings {
    fn default() -> Self {
        Self {
            mouse_sensitivity: 1.0,
            gamepad_sensitivity: 1.0,
            mouse_acceleration: false,
            gamepad_deadzone: true,
            key_repeat: true,
            multi_touch: true,
            capture_mode: InputCaptureMode::Normal,
        }
    }
}

/// 输入统计信息
#[derive(Debug, Clone)]
pub struct InputStats {
    /// 活跃按键数量
    pub active_keys: usize,
    /// 活跃鼠标按钮数量
    pub active_mouse_buttons: usize,
    /// 连接的手柄数量
    pub connected_gamepads: usize,
    /// 活跃触摸点数量
    pub active_touches: usize,
    /// 缓冲区事件数量
    pub buffered_events: usize,
}

impl Default for InputManager {
    fn default() -> Self {
        Self::new()
    }
}
