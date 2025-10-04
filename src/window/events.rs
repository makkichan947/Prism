//! 窗口事件系统
//!
//! 处理窗口事件、键盘输入、鼠标输入等用户交互事件。

use super::{WindowSize, WindowPosition, ModifierKeys, CursorState};
use crate::math::{Vec2, Vec3};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// 事件类型枚举
#[derive(Debug, Clone)]
pub enum Event {
    /// 窗口事件
    WindowEvent(WindowEvent),
    /// 键盘事件
    KeyboardEvent(KeyboardEvent),
    /// 鼠标事件
    MouseEvent(MouseEvent),
    /// 游戏手柄事件
    GamepadEvent(GamepadEvent),
    /// 触摸事件
    TouchEvent(TouchEvent),
    /// 自定义事件
    CustomEvent(CustomEvent),
}

/// 窗口事件
#[derive(Debug, Clone)]
pub enum WindowEvent {
    /// 窗口创建
    Created,
    /// 窗口关闭
    CloseRequested,
    /// 窗口销毁
    Destroyed,
    /// 窗口大小改变
    Resized(WindowSize),
    /// 窗口移动
    Moved(WindowPosition),
    /// 窗口最小化
    Minimized,
    /// 窗口最大化
    Maximized,
    /// 窗口恢复
    Restored,
    /// 窗口获得焦点
    Focused,
    /// 窗口失去焦点
    LostFocus,
    /// 窗口刷新
    Refresh,
    /// DPI缩放因子改变
    DpiScaleChanged(f64),
}

/// 键盘事件
#[derive(Debug, Clone)]
pub enum KeyboardEvent {
    /// 按键按下
    KeyPressed {
        /// 键码
        key_code: KeyCode,
        /// 修饰键状态
        modifiers: ModifierKeys,
        /// 是否重复
        repeat: bool,
    },
    /// 按键释放
    KeyReleased {
        /// 键码
        key_code: KeyCode,
        /// 修饰键状态
        modifiers: ModifierKeys,
    },
    /// 字符输入
    CharacterInput {
        /// 输入字符
        character: char,
        /// 修饰键状态
        modifiers: ModifierKeys,
    },
}

/// 鼠标事件
#[derive(Debug, Clone)]
pub enum MouseEvent {
    /// 鼠标移动
    MouseMoved {
        /// 鼠标位置
        position: Vec2,
        /// 鼠标增量
        delta: Vec2,
    },
    /// 鼠标按键按下
    MouseButtonPressed {
        /// 鼠标按键
        button: MouseButton,
        /// 鼠标位置
        position: Vec2,
        /// 修饰键状态
        modifiers: ModifierKeys,
    },
    /// 鼠标按键释放
    MouseButtonReleased {
        /// 鼠标按键
        button: MouseButton,
        /// 鼠标位置
        position: Vec2,
        /// 修饰键状态
        modifiers: ModifierKeys,
    },
    /// 鼠标滚轮滚动
    MouseWheel {
        /// 滚动增量
        delta: Vec2,
        /// 鼠标位置
        position: Vec2,
        /// 修饰键状态
        modifiers: ModifierKeys,
    },
    /// 鼠标进入窗口
    MouseEntered,
    /// 鼠标离开窗口
    MouseLeft,
}

/// 游戏手柄事件
#[derive(Debug, Clone)]
pub enum GamepadEvent {
    /// 手柄连接
    Connected {
        /// 手柄ID
        id: u32,
        /// 手柄名称
        name: String,
    },
    /// 手柄断开连接
    Disconnected {
        /// 手柄ID
        id: u32,
    },
    /// 手柄按键按下
    ButtonPressed {
        /// 手柄ID
        id: u32,
        /// 按键
        button: GamepadButton,
        /// 按键值（模拟输入）
        value: f32,
    },
    /// 手柄按键释放
    ButtonReleased {
        /// 手柄ID
        id: u32,
        /// 按键
        button: GamepadButton,
        /// 按键值（模拟输入）
        value: f32,
    },
    /// 手柄轴移动
    AxisMoved {
        /// 手柄ID
        id: u32,
        /// 轴
        axis: GamepadAxis,
        /// 轴值
        value: f32,
    },
}

/// 触摸事件
#[derive(Debug, Clone)]
pub enum TouchEvent {
    /// 触摸开始
    TouchStarted {
        /// 触摸ID
        id: u64,
        /// 触摸位置
        position: Vec2,
        /// 触摸压力（0.0-1.0）
        pressure: f32,
    },
    /// 触摸移动
    TouchMoved {
        /// 触摸ID
        id: u64,
        /// 触摸位置
        position: Vec2,
        /// 触摸增量
        delta: Vec2,
        /// 触摸压力（0.0-1.0）
        pressure: f32,
    },
    /// 触摸结束
    TouchEnded {
        /// 触摸ID
        id: u64,
        /// 触摸位置
        position: Vec2,
    },
}

/// 自定义事件
#[derive(Debug, Clone)]
pub enum CustomEvent {
    /// 用户自定义事件
    UserEvent {
        /// 事件类型
        event_type: String,
        /// 事件数据
        data: serde_json::Value,
    },
}

/// 键码枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    /// 键盘按键
    Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9, Key0,
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Escape, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15,
    Tab, CapsLock, Shift, Ctrl, Alt, Space, Enter, Backspace, Delete,
    ArrowUp, ArrowDown, ArrowLeft, ArrowRight,
    Home, End, PageUp, PageDown, Insert,
    NumLock, NumPad0, NumPad1, NumPad2, NumPad3, NumPad4,
    NumPad5, NumPad6, NumPad7, NumPad8, NumPad9,
    NumPadAdd, NumPadSubtract, NumPadMultiply, NumPadDivide, NumPadEnter, NumPadDecimal,

    /// 特殊键
    Grave, Minus, Equal, LeftBracket, RightBracket, Backslash, Semicolon, Apostrophe, Comma, Period, Slash,

    /// 未知键
    Unknown,
}

impl KeyCode {
    /// 从字符获取键码
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            '1' => Some(KeyCode::Key1), '2' => Some(KeyCode::Key2), '3' => Some(KeyCode::Key3),
            '4' => Some(KeyCode::Key4), '5' => Some(KeyCode::Key5), '6' => Some(KeyCode::Key6),
            '7' => Some(KeyCode::Key7), '8' => Some(KeyCode::Key8), '9' => Some(KeyCode::Key9),
            '0' => Some(KeyCode::Key0), 'a' | 'A' => Some(KeyCode::A), 'b' | 'B' => Some(KeyCode::B),
            'c' | 'C' => Some(KeyCode::C), 'd' | 'D' => Some(KeyCode::D), 'e' | 'E' => Some(KeyCode::E),
            'f' | 'F' => Some(KeyCode::F), 'g' | 'G' => Some(KeyCode::G), 'h' | 'H' => Some(KeyCode::H),
            'i' | 'I' => Some(KeyCode::I), 'j' | 'J' => Some(KeyCode::J), 'k' | 'K' => Some(KeyCode::K),
            'l' | 'L' => Some(KeyCode::L), 'm' | 'M' => Some(KeyCode::M), 'n' | 'N' => Some(KeyCode::N),
            'o' | 'O' => Some(KeyCode::O), 'p' | 'P' => Some(KeyCode::P), 'q' | 'Q' => Some(KeyCode::Q),
            'r' | 'R' => Some(KeyCode::R), 's' | 'S' => Some(KeyCode::S), 't' | 'T' => Some(KeyCode::T),
            'u' | 'U' => Some(KeyCode::U), 'v' | 'V' => Some(KeyCode::V), 'w' | 'W' => Some(KeyCode::W),
            'x' | 'X' => Some(KeyCode::X), 'y' | 'Y' => Some(KeyCode::Y), 'z' | 'Z' => Some(KeyCode::Z),
            ' ' => Some(KeyCode::Space), '\t' => Some(KeyCode::Tab), '\n' => Some(KeyCode::Enter),
            _ => None,
        }
    }

    /// 检查是否为修饰键
    pub fn is_modifier(self) -> bool {
        matches!(self, KeyCode::Shift | KeyCode::Ctrl | KeyCode::Alt | KeyCode::CapsLock)
    }

    /// 检查是否为功能键
    pub fn is_function_key(self) -> bool {
        matches!(self, KeyCode::F1 | KeyCode::F2 | KeyCode::F3 | KeyCode::F4 | KeyCode::F5 |
                KeyCode::F6 | KeyCode::F7 | KeyCode::F8 | KeyCode::F9 | KeyCode::F10 |
                KeyCode::F11 | KeyCode::F12 | KeyCode::F13 | KeyCode::F14 | KeyCode::F15)
    }

    /// 检查是否为方向键
    pub fn is_arrow_key(self) -> bool {
        matches!(self, KeyCode::ArrowUp | KeyCode::ArrowDown | KeyCode::ArrowLeft | KeyCode::ArrowRight)
    }
}

/// 鼠标按键枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left, Middle, Right, Button4, Button5, Button6, Button7, Button8,
}

impl MouseButton {
    /// 获取鼠标按键总数
    pub fn count() -> usize {
        8
    }
}

/// 游戏手柄按键枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamepadButton {
    South, East, North, West, // 十字键
    LeftTrigger, RightTrigger, LeftTrigger2, RightTrigger2, // 扳机
    Select, Start, Mode, // 功能键
    LeftThumb, RightThumb, // 摇杆按键
    DPadUp, DPadDown, DPadLeft, DPadRight, // 方向键
    Unknown,
}

/// 游戏手柄轴枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamepadAxis {
    LeftStickX, LeftStickY, RightStickX, RightStickY, // 摇杆
    LeftTrigger, RightTrigger, // 扳机轴
    Unknown,
}

/// 事件循环
pub struct EventLoop {
    /// 事件队列
    events: VecDeque<(Instant, Event)>,
    /// 键盘状态追踪
    keyboard_state: std::collections::HashMap<KeyCode, bool>,
    /// 鼠标状态追踪
    mouse_state: std::collections::HashMap<MouseButton, bool>,
    /// 鼠标位置
    mouse_position: Vec2,
    /// 修饰键状态
    modifier_keys: ModifierKeys,
}

impl EventLoop {
    /// 创建新的事件循环
    pub fn new() -> Self {
        Self {
            events: VecDeque::new(),
            keyboard_state: std::collections::HashMap::new(),
            mouse_state: std::collections::HashMap::new(),
            mouse_position: Vec2::zero(),
            modifier_keys: ModifierKeys::none(),
        }
    }

    /// 推送事件到队列
    pub fn push_event(&mut self, event: Event) {
        self.events.push_back((Instant::now(), event));
    }

    /// 获取下一个事件（如果有的话）
    pub fn next_event(&mut self) -> Option<(Instant, Event)> {
        self.events.pop_front()
    }

    /// 获取所有待处理的事件
    pub fn drain_events(&mut self) -> Vec<(Instant, Event)> {
        self.events.drain(..).collect()
    }

    /// 获取键盘状态
    pub fn keyboard_state(&self) -> &std::collections::HashMap<KeyCode, bool> {
        &self.keyboard_state
    }

    /// 检查键盘按键是否被按下
    pub fn is_key_pressed(&self, key_code: KeyCode) -> bool {
        self.keyboard_state.get(&key_code).copied().unwrap_or(false)
    }

    /// 获取鼠标状态
    pub fn mouse_state(&self) -> &std::collections::HashMap<MouseButton, bool> {
        &self.mouse_state
    }

    /// 检查鼠标按键是否被按下
    pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        self.mouse_state.get(&button).copied().unwrap_or(false)
    }

    /// 获取鼠标位置
    pub fn mouse_position(&self) -> Vec2 {
        self.mouse_position
    }

    /// 获取修饰键状态
    pub fn modifier_keys(&self) -> ModifierKeys {
        self.modifier_keys
    }

    /// 更新键盘状态
    pub fn update_keyboard_state(&mut self, key_code: KeyCode, pressed: bool) {
        *self.keyboard_state.entry(key_code).or_insert(false) = pressed;

        // 更新修饰键状态
        match key_code {
            KeyCode::Shift => self.modifier_keys.shift = pressed,
            KeyCode::Ctrl => self.modifier_keys.ctrl = pressed,
            KeyCode::Alt => self.modifier_keys.alt = pressed,
            _ => {}
        }
    }

    /// 更新鼠标状态
    pub fn update_mouse_state(&mut self, button: MouseButton, pressed: bool) {
        *self.mouse_state.entry(button).or_insert(false) = pressed;
    }

    /// 更新鼠标位置
    pub fn update_mouse_position(&mut self, position: Vec2) {
        self.mouse_position = position;
    }

    /// 清空事件队列
    pub fn clear_events(&mut self) {
        self.events.clear();
    }

    /// 获取事件数量
    pub fn event_count(&self) -> usize {
        self.events.len()
    }
}

impl Default for EventLoop {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_code_from_char() {
        assert_eq!(KeyCode::from_char('a'), Some(KeyCode::A));
        assert_eq!(KeyCode::from_char('A'), Some(KeyCode::A));
        assert_eq!(KeyCode::from_char('1'), Some(KeyCode::Key1));
        assert_eq!(KeyCode::from_char(' '), Some(KeyCode::Space));
        assert_eq!(KeyCode::from_char('@'), None);
    }

    #[test]
    fn test_key_code_properties() {
        assert!(KeyCode::Shift.is_modifier());
        assert!(!KeyCode::A.is_modifier());
        assert!(KeyCode::F1.is_function_key());
        assert!(!KeyCode::A.is_function_key());
        assert!(KeyCode::ArrowUp.is_arrow_key());
        assert!(!KeyCode::A.is_arrow_key());
    }

    #[test]
    fn test_event_loop() {
        let mut event_loop = EventLoop::new();

        // 测试键盘状态
        event_loop.update_keyboard_state(KeyCode::A, true);
        assert!(event_loop.is_key_pressed(KeyCode::A));

        event_loop.update_keyboard_state(KeyCode::A, false);
        assert!(!event_loop.is_key_pressed(KeyCode::A));

        // 测试鼠标状态
        event_loop.update_mouse_state(MouseButton::Left, true);
        assert!(event_loop.is_mouse_button_pressed(MouseButton::Left));

        // 测试鼠标位置
        event_loop.update_mouse_position(Vec2::new(100.0, 200.0));
        assert_eq!(event_loop.mouse_position(), Vec2::new(100.0, 200.0));
    }

    #[test]
    fn test_modifier_keys() {
        let mut event_loop = EventLoop::new();

        // 测试修饰键状态更新
        event_loop.update_keyboard_state(KeyCode::Shift, true);
        event_loop.update_keyboard_state(KeyCode::Ctrl, true);

        let modifiers = event_loop.modifier_keys();
        assert!(modifiers.shift);
        assert!(modifiers.ctrl);
        assert!(modifiers.any());
    }
}