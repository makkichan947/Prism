//! 动画系统模块
//!
//! 提供完整的动画系统，包括骨骼动画、混合树、状态机等

use crate::math::{Vec3, Vec4, Quat, Mat4};
use crate::rendering::{RenderError};
use std::collections::HashMap;
use std::time::Duration;

/// 动画系统
pub struct AnimationSystem {
    /// 动画控制器集合
    controllers: HashMap<String, AnimationController>,
    /// 骨骼集合
    skeletons: HashMap<String, Skeleton>,
    /// 动画集合
    animations: HashMap<String, Animation>,
    /// 混合树集合
    blend_trees: HashMap<String, BlendTree>,
    /// 动画状态机集合
    state_machines: HashMap<String, AnimationStateMachine>,
    /// 动画设置
    settings: AnimationSettings,
}

/// 动画控制器
pub struct AnimationController {
    /// 控制器ID
    pub id: String,
    /// 骨骼ID
    pub skeleton_id: String,
    /// 当前动画
    pub current_animation: Option<String>,
    /// 动画时间
    pub animation_time: f32,
    /// 播放速度
    pub playback_speed: f32,
    /// 是否循环
    pub loop_animation: bool,
    /// 骨骼变换
    pub bone_transforms: Vec<Mat4>,
    /// 最终变换
    pub final_transforms: Vec<Mat4>,
    /// 事件回调
    pub event_callbacks: HashMap<String, Box<dyn Fn(&AnimationEvent) + Send + Sync>>,
}

/// 骨骼
pub struct Skeleton {
    /// 骨骼ID
    pub id: String,
    /// 骨骼名称
    pub name: String,
    /// 骨骼层级
    pub hierarchy: Vec<Bone>,
    /// 根骨骼索引
    pub root_bone_index: usize,
    /// 绑定姿势
    pub bind_pose: Vec<Mat4>,
    /// 骨骼名称映射
    pub bone_name_map: HashMap<String, usize>,
}

/// 骨骼
#[derive(Debug, Clone)]
pub struct Bone {
    /// 骨骼名称
    pub name: String,
    /// 父骨骼索引
    pub parent_index: Option<usize>,
    /// 子骨骼索引
    pub children_indices: Vec<usize>,
    /// 绑定变换
    pub bind_transform: Mat4,
    /// 逆绑定变换
    pub inverse_bind_transform: Mat4,
}

/// 动画
pub struct Animation {
    /// 动画ID
    pub id: String,
    /// 动画名称
    pub name: String,
    /// 持续时间
    pub duration: f32,
    /// 帧率
    pub frame_rate: f32,
    /// 骨骼动画数据
    pub bone_animations: HashMap<String, BoneAnimation>,
    /// 事件轨道
    pub event_tracks: Vec<AnimationEventTrack>,
    /// 循环类型
    pub loop_type: AnimationLoopType,
}

/// 骨骼动画数据
#[derive(Debug, Clone)]
pub struct BoneAnimation {
    /// 位置关键帧
    pub position_keys: Vec<PositionKey>,
    /// 旋转关键帧
    pub rotation_keys: Vec<RotationKey>,
    /// 缩放关键帧
    pub scale_keys: Vec<ScaleKey>,
    /// 动画曲线
    pub curves: AnimationCurves,
}

/// 位置关键帧
#[derive(Debug, Clone)]
pub struct PositionKey {
    /// 时间点
    pub time: f32,
    /// 位置值
    pub value: Vec3,
    /// 插值类型
    pub interpolation: InterpolationType,
}

/// 旋转关键帧
#[derive(Debug, Clone)]
pub struct RotationKey {
    /// 时间点
    pub time: f32,
    /// 旋转值
    pub value: Quat,
    /// 插值类型
    pub interpolation: InterpolationType,
}

/// 缩放关键帧
#[derive(Debug, Clone)]
pub struct ScaleKey {
    /// 时间点
    pub time: f32,
    /// 缩放值
    pub value: Vec3,
    /// 插值类型
    pub interpolation: InterpolationType,
}

/// 动画曲线
#[derive(Debug, Clone)]
pub struct AnimationCurves {
    /// 位置曲线
    pub position_curve: Option<AnimationCurve>,
    /// 旋转曲线
    pub rotation_curve: Option<AnimationCurve>,
    /// 缩放曲线
    pub scale_curve: Option<AnimationCurve>,
}

/// 动画曲线
#[derive(Debug, Clone)]
pub struct AnimationCurve {
    /// 关键帧
    pub keyframes: Vec<CurveKeyframe>,
    /// 预计算的曲线数据
    pub precomputed_data: Vec<f32>,
    /// 曲线类型
    pub curve_type: CurveType,
}

/// 曲线关键帧
#[derive(Debug, Clone)]
pub struct CurveKeyframe {
    /// 时间点
    pub time: f32,
    /// 值
    pub value: f32,
    /// 切线
    pub tangent_in: f32,
    /// 切线
    pub tangent_out: f32,
    /// 插值类型
    pub interpolation: InterpolationType,
}

/// 曲线类型
#[derive(Debug, Clone)]
pub enum CurveType {
    /// 线性
    Linear,
    /// 贝塞尔
    Bezier,
    /// 埃尔米特
    Hermite,
    /// 样条
    Spline,
}

/// 插值类型
#[derive(Debug, Clone)]
pub enum InterpolationType {
    /// 线性插值
    Linear,
    /// 立方插值
    Cubic,
    /// 常量插值
    Constant,
    /// 自定义插值
    Custom,
}

/// 动画事件轨道
#[derive(Debug, Clone)]
pub struct AnimationEventTrack {
    /// 轨道名称
    pub name: String,
    /// 事件列表
    pub events: Vec<AnimationEvent>,
}

/// 动画事件
#[derive(Debug, Clone)]
pub struct AnimationEvent {
    /// 事件时间
    pub time: f32,
    /// 事件名称
    pub name: String,
    /// 事件参数
    pub parameters: HashMap<String, String>,
    /// 事件类型
    pub event_type: AnimationEventType,
}

/// 动画事件类型
#[derive(Debug, Clone)]
pub enum AnimationEventType {
    /// 脚步事件
    Footstep,
    /// 音效事件
    Sound,
    /// 粒子事件
    Particle,
    /// 特效事件
    Effect,
    /// 自定义事件
    Custom(String),
}

/// 动画循环类型
#[derive(Debug, Clone)]
pub enum AnimationLoopType {
    /// 不循环
    None,
    /// 循环播放
    Loop,
    /// 往返循环
    PingPong,
    /// 保持最后一帧
    Clamp,
}

/// 混合树
pub struct BlendTree {
    /// 混合树ID
    pub id: String,
    /// 混合树名称
    pub name: String,
    /// 混合类型
    pub blend_type: BlendType,
    /// 混合参数
    pub blend_parameter: String,
    /// 子动画
    pub children: Vec<BlendTreeChild>,
    /// 混合权重
    pub weights: Vec<f32>,
    /// 阈值
    pub thresholds: Vec<f32>,
}

/// 混合树子节点
#[derive(Debug, Clone)]
pub struct BlendTreeChild {
    /// 动画ID
    pub animation_id: String,
    /// 位置
    pub position: Vec2,
    /// 权重
    pub weight: f32,
    /// 阈值
    pub threshold: f32,
}

/// 混合类型
#[derive(Debug, Clone)]
pub enum BlendType {
    /// 1D混合
    Linear1D,
    /// 2D混合
    Linear2D,
    /// 径向混合
    Radial,
    /// 方向混合
    Directional,
    /// 自由形式混合
    Freeform,
}

/// 动画状态机
pub struct AnimationStateMachine {
    /// 状态机ID
    pub id: String,
    /// 当前状态
    pub current_state: String,
    /// 状态集合
    pub states: HashMap<String, AnimationState>,
    /// 过渡集合
    pub transitions: HashMap<String, Vec<AnimationTransition>>,
    /// 参数集合
    pub parameters: HashMap<String, AnimationParameter>,
    /// 状态机设置
    pub settings: StateMachineSettings,
}

/// 动画状态
#[derive(Debug, Clone)]
pub struct AnimationState {
    /// 状态名称
    pub name: String,
    /// 动画ID
    pub animation_id: String,
    /// 播放速度
    pub speed: f32,
    /// 循环类型
    pub loop_type: AnimationLoopType,
    /// 状态行为
    pub behaviors: Vec<StateBehavior>,
}

/// 动画过渡
#[derive(Debug, Clone)]
pub struct AnimationTransition {
    /// 过渡名称
    pub name: String,
    /// 目标状态
    pub target_state: String,
    /// 过渡条件
    pub conditions: Vec<TransitionCondition>,
    /// 过渡时间
    pub transition_time: f32,
    /// 过渡偏移
    pub transition_offset: f32,
    /// 退出时间
    pub exit_time: f32,
    /// 过渡曲线
    pub transition_curve: AnimationCurve,
}

/// 过渡条件
#[derive(Debug, Clone)]
pub struct TransitionCondition {
    /// 参数名称
    pub parameter_name: String,
    /// 条件类型
    pub condition_type: ConditionType,
    /// 阈值
    pub threshold: f32,
    /// 比较操作
    pub comparison: ComparisonOperator,
}

/// 条件类型
#[derive(Debug, Clone)]
pub enum ConditionType {
    /// 布尔值
    Bool,
    /// 整数
    Int,
    /// 浮点数
    Float,
    /// 触发器
    Trigger,
}

/// 比较操作符
#[derive(Debug, Clone)]
pub enum ComparisonOperator {
    /// 等于
    Equal,
    /// 不等于
    NotEqual,
    /// 大于
    Greater,
    /// 小于
    Less,
    /// 大于等于
    GreaterEqual,
    /// 小于等于
    LessEqual,
}

/// 动画参数
#[derive(Debug, Clone)]
pub struct AnimationParameter {
    /// 参数名称
    pub name: String,
    /// 参数类型
    pub parameter_type: ParameterType,
    /// 默认值
    pub default_value: ParameterValue,
    /// 当前值
    pub current_value: ParameterValue,
}

/// 参数类型
#[derive(Debug, Clone)]
pub enum ParameterType {
    /// 整数
    Int,
    /// 浮点数
    Float,
    /// 布尔值
    Bool,
    /// 触发器
    Trigger,
}

/// 参数值
#[derive(Debug, Clone)]
pub enum ParameterValue {
    /// 整数值
    Int(i32),
    /// 浮点数值
    Float(f32),
    /// 布尔值
    Bool(bool),
}

/// 状态行为
#[derive(Debug, Clone)]
pub struct StateBehavior {
    /// 行为类型
    pub behavior_type: BehaviorType,
    /// 行为参数
    pub parameters: HashMap<String, String>,
}

/// 行为类型
#[derive(Debug, Clone)]
pub enum BehaviorType {
    /// 脚步事件
    Footstep,
    /// 音效播放
    PlaySound,
    /// 粒子发射
    EmitParticles,
    /// 特效播放
    PlayEffect,
    /// 自定义行为
    Custom(String),
}

/// 状态机设置
#[derive(Debug, Clone)]
pub struct StateMachineSettings {
    /// 过渡时间
    pub transition_time: f32,
    /// 启用根运动
    pub enable_root_motion: bool,
    /// 启用IK
    pub enable_ik: bool,
    /// 启用事件
    pub enable_events: bool,
    /// 混合时间
    pub blend_time: f32,
}

/// 逆向动力学
pub struct InverseKinematics {
    /// IK链
    pub chains: HashMap<String, IKChain>,
    /// IK设置
    pub settings: IKSettings,
}

/// IK链
#[derive(Debug, Clone)]
pub struct IKChain {
    /// 链名称
    pub name: String,
    /// 骨骼列表
    pub bones: Vec<String>,
    /// 目标变换
    pub target_transform: Mat4,
    /// 极点向量
    pub pole_vector: Vec3,
    /// 权重
    pub weight: f32,
    /// 迭代次数
    pub iterations: u32,
    /// 容差
    pub tolerance: f32,
}

/// IK设置
#[derive(Debug, Clone)]
pub struct IKSettings {
    /// 启用IK
    pub enabled: bool,
    /// 最大迭代次数
    pub max_iterations: u32,
    /// 收敛容差
    pub convergence_tolerance: f32,
    /// 阻尼因子
    pub damping_factor: f32,
    /// 启用角度限制
    pub enable_angle_limits: bool,
}

/// 动画设置
#[derive(Debug, Clone)]
pub struct AnimationSettings {
    /// 全局动画速度
    pub global_speed: f32,
    /// 启用多线程
    pub multithreaded: bool,
    /// 启用GPU加速
    pub gpu_accelerated: bool,
    /// 预计算动画
    pub precompute_animations: bool,
    /// 动画缓存大小
    pub cache_size: usize,
    /// 启用事件系统
    pub enable_events: bool,
    /// 启用状态机调试
    pub enable_state_machine_debug: bool,
}

impl AnimationSystem {
    /// 创建新的动画系统
    pub fn new() -> Self {
        Self {
            controllers: HashMap::new(),
            skeletons: HashMap::new(),
            animations: HashMap::new(),
            blend_trees: HashMap::new(),
            state_machines: HashMap::new(),
            settings: AnimationSettings::default(),
        }
    }

    /// 加载骨骼
    pub fn load_skeleton(&mut self, skeleton_data: SkeletonData) -> String {
        let skeleton_id = uuid::Uuid::new_v4().to_string();

        let skeleton = Skeleton {
            id: skeleton_id.clone(),
            name: skeleton_data.name,
            hierarchy: skeleton_data.bones,
            root_bone_index: skeleton_data.root_bone_index,
            bind_pose: skeleton_data.bind_pose,
            bone_name_map: skeleton_data.bone_names.iter()
                .enumerate()
                .map(|(i, name)| (name.clone(), i))
                .collect(),
        };

        self.skeletons.insert(skeleton_id.clone(), skeleton);
        log::info!("加载骨骼: {}", skeleton_id);

        skeleton_id
    }

    /// 加载动画
    pub fn load_animation(&mut self, animation_data: AnimationData) -> String {
        let animation_id = uuid::Uuid::new_v4().to_string();

        let animation = Animation {
            id: animation_id.clone(),
            name: animation_data.name,
            duration: animation_data.duration,
            frame_rate: animation_data.frame_rate,
            bone_animations: animation_data.bone_animations,
            event_tracks: animation_data.event_tracks,
            loop_type: animation_data.loop_type,
        };

        self.animations.insert(animation_id.clone(), animation);
        log::info!("加载动画: {}", animation_id);

        animation_id
    }

    /// 创建动画控制器
    pub fn create_controller(&mut self, skeleton_id: String) -> Option<String> {
        if let Some(skeleton) = self.skeletons.get(&skeleton_id) {
            let controller_id = uuid::Uuid::new_v4().to_string();

            let controller = AnimationController {
                id: controller_id.clone(),
                skeleton_id: skeleton_id.clone(),
                current_animation: None,
                animation_time: 0.0,
                playback_speed: 1.0,
                loop_animation: true,
                bone_transforms: vec![Mat4::IDENTITY; skeleton.hierarchy.len()],
                final_transforms: vec![Mat4::IDENTITY; skeleton.hierarchy.len()],
                event_callbacks: HashMap::new(),
            };

            self.controllers.insert(controller_id.clone(), controller);
            log::info!("创建动画控制器: {}", controller_id);

            Some(controller_id)
        } else {
            log::warn!("骨骼不存在: {}", skeleton_id);
            None
        }
    }

    /// 播放动画
    pub fn play_animation(&mut self, controller_id: &str, animation_id: &str, transition_time: f32) -> Result<(), String> {
        if let Some(controller) = self.controllers.get_mut(controller_id) {
            if self.animations.contains_key(animation_id) {
                controller.current_animation = Some(animation_id.to_string());
                controller.animation_time = 0.0;
                log::info!("播放动画: {} -> {}", controller_id, animation_id);
                Ok(())
            } else {
                Err(format!("动画不存在: {}", animation_id))
            }
        } else {
            Err(format!("动画控制器不存在: {}", controller_id))
        }
    }

    /// 停止动画
    pub fn stop_animation(&mut self, controller_id: &str) -> Result<(), String> {
        if let Some(controller) = self.controllers.get_mut(controller_id) {
            controller.current_animation = None;
            log::info!("停止动画: {}", controller_id);
            Ok(())
        } else {
            Err(format!("动画控制器不存在: {}", controller_id))
        }
    }

    /// 设置动画时间
    pub fn set_animation_time(&mut self, controller_id: &str, time: f32) -> Result<(), String> {
        if let Some(controller) = self.controllers.get_mut(controller_id) {
            controller.animation_time = time;
            Ok(())
        } else {
            Err(format!("动画控制器不存在: {}", controller_id))
        }
    }

    /// 设置播放速度
    pub fn set_playback_speed(&mut self, controller_id: &str, speed: f32) -> Result<(), String> {
        if let Some(controller) = self.controllers.get_mut(controller_id) {
            controller.playback_speed = speed.max(0.0);
            Ok(())
        } else {
            Err(format!("动画控制器不存在: {}", controller_id))
        }
    }

    /// 添加事件回调
    pub fn add_event_callback<F>(&mut self, controller_id: &str, event_name: String, callback: F) -> Result<(), String>
    where
        F: Fn(&AnimationEvent) + Send + Sync + 'static,
    {
        if let Some(controller) = self.controllers.get_mut(controller_id) {
            controller.event_callbacks.insert(event_name, Box::new(callback));
            Ok(())
        } else {
            Err(format!("动画控制器不存在: {}", controller_id))
        }
    }

    /// 更新动画系统
    pub fn update(&mut self, delta_time: f32) {
        for controller in self.controllers.values_mut() {
            self.update_controller(controller, delta_time);
        }

        // 更新状态机
        for state_machine in self.state_machines.values_mut() {
            self.update_state_machine(state_machine, delta_time);
        }
    }

    /// 更新动画控制器
    fn update_controller(&mut self, controller: &mut AnimationController, delta_time: f32) {
        if let Some(animation_id) = &controller.current_animation {
            if let Some(animation) = self.animations.get(animation_id) {
                // 更新动画时间
                controller.animation_time += delta_time * controller.playback_speed;

                // 处理循环
                match animation.loop_type {
                    AnimationLoopType::Loop => {
                        controller.animation_time = controller.animation_time % animation.duration;
                    }
                    AnimationLoopType::PingPong => {
                        let period = animation.duration * 2.0;
                        let t = controller.animation_time % period;
                        if t > animation.duration {
                            controller.animation_time = period - t;
                        }
                    }
                    AnimationLoopType::Clamp => {
                        controller.animation_time = controller.animation_time.min(animation.duration);
                    }
                    AnimationLoopType::None => {
                        // 不循环，保持在最后一帧
                    }
                }

                // 计算骨骼变换
                self.calculate_bone_transforms(controller, animation);

                // 处理动画事件
                self.process_animation_events(controller, animation);
            }
        }
    }

    /// 计算骨骼变换
    fn calculate_bone_transforms(&self, controller: &mut AnimationController, animation: &Animation) {
        if let Some(skeleton) = self.skeletons.get(&controller.skeleton_id) {
            for (i, bone) in skeleton.hierarchy.iter().enumerate() {
                if let Some(bone_animation) = animation.bone_animations.get(&bone.name) {
                    // 计算位置
                    let position = self.interpolate_position(&bone_animation.position_keys, controller.animation_time);

                    // 计算旋转
                    let rotation = self.interpolate_rotation(&bone_animation.rotation_keys, controller.animation_time);

                    // 计算缩放
                    let scale = self.interpolate_scale(&bone_animation.scale_keys, controller.animation_time);

                    // 组合变换
                    controller.bone_transforms[i] = Mat4::from_translation(position) *
                                                   Mat4::from_quat(rotation) *
                                                   Mat4::from_scale(scale);
                }
            }

            // 计算最终变换（相对于绑定姿势）
            self.calculate_final_transforms(controller, skeleton);
        }
    }

    /// 计算最终变换
    fn calculate_final_transforms(&self, controller: &mut AnimationController, skeleton: &Skeleton) {
        for i in 0..skeleton.hierarchy.len() {
            let mut transform = controller.bone_transforms[i];

            // 应用层级变换
            if let Some(parent_index) = skeleton.hierarchy[i].parent_index {
                transform = controller.final_transforms[parent_index] * transform;
            }

            controller.final_transforms[i] = transform;
        }
    }

    /// 插值位置
    fn interpolate_position(&self, keys: &[PositionKey], time: f32) -> Vec3 {
        if keys.is_empty() {
            return Vec3::ZERO;
        }

        if keys.len() == 1 {
            return keys[0].value;
        }

        // 找到当前时间对应的关键帧
        let mut key_index = 0;
        for (i, key) in keys.iter().enumerate() {
            if key.time <= time {
                key_index = i;
            } else {
                break;
            }
        }

        if key_index == keys.len() - 1 {
            return keys[key_index].value;
        }

        let key0 = &keys[key_index];
        let key1 = &keys[key_index + 1];

        let t = (time - key0.time) / (key1.time - key0.time);

        match key0.interpolation {
            InterpolationType::Linear => {
                Vec3::lerp(key0.value, key1.value, t)
            }
            _ => key0.value, // 其他插值类型暂时使用线性
        }
    }

    /// 插值旋转
    fn interpolate_rotation(&self, keys: &[RotationKey], time: f32) -> Quat {
        if keys.is_empty() {
            return Quat::IDENTITY;
        }

        if keys.len() == 1 {
            return keys[0].value;
        }

        // 找到当前时间对应的关键帧
        let mut key_index = 0;
        for (i, key) in keys.iter().enumerate() {
            if key.time <= time {
                key_index = i;
            } else {
                break;
            }
        }

        if key_index == keys.len() - 1 {
            return keys[key_index].value;
        }

        let key0 = &keys[key_index];
        let key1 = &keys[key_index + 1];

        let t = (time - key0.time) / (key1.time - key0.time);

        match key0.interpolation {
            InterpolationType::Linear => {
                key0.value.slerp(key1.value, t)
            }
            _ => key0.value, // 其他插值类型暂时使用球面线性插值
        }
    }

    /// 插值缩放
    fn interpolate_scale(&self, keys: &[ScaleKey], time: f32) -> Vec3 {
        if keys.is_empty() {
            return Vec3::ONE;
        }

        if keys.len() == 1 {
            return keys[0].value;
        }

        // 找到当前时间对应的关键帧
        let mut key_index = 0;
        for (i, key) in keys.iter().enumerate() {
            if key.time <= time {
                key_index = i;
            } else {
                break;
            }
        }

        if key_index == keys.len() - 1 {
            return keys[key_index].value;
        }

        let key0 = &keys[key_index];
        let key1 = &keys[key_index + 1];

        let t = (time - key0.time) / (key1.time - key0.time);

        match key0.interpolation {
            InterpolationType::Linear => {
                Vec3::lerp(key0.value, key1.value, t)
            }
            _ => key0.value, // 其他插值类型暂时使用线性
        }
    }

    /// 处理动画事件
    fn process_animation_events(&self, controller: &mut AnimationController, animation: &Animation) {
        for event_track in &animation.event_tracks {
            for event in &event_track.events {
                if (controller.animation_time - event.time).abs() < 0.01 {
                    // 触发事件
                    if let Some(callback) = controller.event_callbacks.get(&event.name) {
                        callback(event);
                    }
                }
            }
        }
    }

    /// 更新状态机
    fn update_state_machine(&mut self, state_machine: &mut AnimationStateMachine, delta_time: f32) {
        // 检查过渡条件
        for (state_name, transitions) in &state_machine.transitions {
            if state_name == &state_machine.current_state {
                for transition in transitions {
                    if self.check_transition_conditions(state_machine, transition) {
                        self.execute_transition(state_machine, transition, delta_time);
                        break;
                    }
                }
            }
        }

        // 更新当前状态
        if let Some(current_state) = state_machine.states.get(&state_machine.current_state) {
            // 更新动画时间
            // TODO: 实现状态动画更新
        }
    }

    /// 检查过渡条件
    fn check_transition_conditions(&self, state_machine: &AnimationStateMachine, transition: &AnimationTransition) -> bool {
        for condition in &transition.conditions {
            if let Some(parameter) = state_machine.parameters.get(&condition.parameter_name) {
                let condition_met = match condition.comparison {
                    ComparisonOperator::Equal => {
                        match (&parameter.current_value, &condition.condition_type) {
                            (ParameterValue::Float(v), ConditionType::Float) => (v - condition.threshold).abs() < 0.01,
                            (ParameterValue::Int(v), ConditionType::Int) => *v == condition.threshold as i32,
                            (ParameterValue::Bool(v), ConditionType::Bool) => *v == (condition.threshold > 0.5),
                            _ => false,
                        }
                    }
                    ComparisonOperator::Greater => {
                        match &parameter.current_value {
                            ParameterValue::Float(v) => *v > condition.threshold,
                            ParameterValue::Int(v) => *v as f32 > condition.threshold,
                            _ => false,
                        }
                    }
                    _ => false, // 其他比较操作暂时不支持
                };

                if !condition_met {
                    return false;
                }
            }
        }

        true
    }

    /// 执行过渡
    fn execute_transition(&mut self, state_machine: &mut AnimationStateMachine, transition: &AnimationTransition, delta_time: f32) {
        // TODO: 实现状态过渡逻辑
        log::debug!("执行动画状态过渡: {} -> {}", state_machine.current_state, transition.target_state);
    }

    /// 获取动画控制器
    pub fn get_controller(&self, controller_id: &str) -> Option<&AnimationController> {
        self.controllers.get(controller_id)
    }

    /// 获取动画控制器（可变引用）
    pub fn get_controller_mut(&mut self, controller_id: &str) -> Option<&mut AnimationController> {
        self.controllers.get_mut(controller_id)
    }

    /// 获取骨骼变换
    pub fn get_bone_transform(&self, controller_id: &str, bone_name: &str) -> Option<Mat4> {
        if let Some(controller) = self.controllers.get(controller_id) {
            if let Some(skeleton) = self.skeletons.get(&controller.skeleton_id) {
                if let Some(bone_index) = skeleton.bone_name_map.get(bone_name) {
                    return Some(controller.final_transforms[*bone_index]);
                }
            }
        }

        None
    }

    /// 设置动画参数
    pub fn set_parameter(&mut self, state_machine_id: &str, parameter_name: String, value: ParameterValue) -> Result<(), String> {
        if let Some(state_machine) = self.state_machines.get_mut(state_machine_id) {
            if let Some(parameter) = state_machine.parameters.get_mut(&parameter_name) {
                parameter.current_value = value;
                Ok(())
            } else {
                Err(format!("参数不存在: {}", parameter_name))
            }
        } else {
            Err(format!("状态机不存在: {}", state_machine_id))
        }
    }

    /// 获取动画统计信息
    pub fn get_stats(&self) -> AnimationStats {
        AnimationStats {
            controller_count: self.controllers.len(),
            skeleton_count: self.skeletons.len(),
            animation_count: self.animations.len(),
            blend_tree_count: self.blend_trees.len(),
            state_machine_count: self.state_machines.len(),
            active_animations: self.controllers.values().filter(|c| c.current_animation.is_some()).count(),
        }
    }
}

impl Default for AnimationSettings {
    fn default() -> Self {
        Self {
            global_speed: 1.0,
            multithreaded: true,
            gpu_accelerated: false,
            precompute_animations: true,
            cache_size: 100,
            enable_events: true,
            enable_state_machine_debug: false,
        }
    }
}

/// 动画统计信息
#[derive(Debug, Clone)]
pub struct AnimationStats {
    /// 控制器数量
    pub controller_count: usize,
    /// 骨骼数量
    pub skeleton_count: usize,
    /// 动画数量
    pub animation_count: usize,
    /// 混合树数量
    pub blend_tree_count: usize,
    /// 状态机数量
    pub state_machine_count: usize,
    /// 活跃动画数量
    pub active_animations: usize,
}

/// 骨骼数据
#[derive(Debug, Clone)]
pub struct SkeletonData {
    /// 骨骼名称
    pub name: String,
    /// 骨骼列表
    pub bones: Vec<Bone>,
    /// 根骨骼索引
    pub root_bone_index: usize,
    /// 绑定姿势
    pub bind_pose: Vec<Mat4>,
    /// 骨骼名称列表
    pub bone_names: Vec<String>,
}

/// 动画数据
#[derive(Debug, Clone)]
pub struct AnimationData {
    /// 动画名称
    pub name: String,
    /// 持续时间
    pub duration: f32,
    /// 帧率
    pub frame_rate: f32,
    /// 骨骼动画数据
    pub bone_animations: HashMap<String, BoneAnimation>,
    /// 事件轨道
    pub event_tracks: Vec<AnimationEventTrack>,
    /// 循环类型
    pub loop_type: AnimationLoopType,
}

impl Default for AnimationSystem {
    fn default() -> Self {
        Self::new()
    }
}