//! 实体模块
//!
//! 提供ECS实体的实现和管理功能

use crate::ecs::{Component, ComponentId};
use std::collections::HashMap;

/// 实体
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Entity {
    /// 实体ID
    pub id: String,
    /// 实体名称
    pub name: String,
    /// 实体标签
    pub tags: Vec<String>,
    /// 是否激活
    pub active: bool,
}

/// 实体构建器
pub struct EntityBuilder {
    /// 实体名称
    name: String,
    /// 组件集合
    components: Vec<Box<dyn std::any::Any>>,
    /// 标签集合
    tags: Vec<String>,
    /// 是否激活
    active: bool,
}

/// 实体查询器
pub struct EntityQuery {
    /// 包含的组件类型
    with_components: Vec<ComponentId>,
    /// 排除的组件类型
    without_components: Vec<ComponentId>,
    /// 标签过滤
    with_tags: Vec<String>,
    /// 排除标签
    without_tags: Vec<String>,
    /// 激活状态过滤
    active_only: bool,
}

/// 实体迭代器
pub struct EntityIterator<'a> {
    /// 实体引用
    entities: Vec<&'a Entity>,
    /// 当前索引
    current_index: usize,
}

/// 实体观察者
pub struct EntityObserver {
    /// 观察的实体ID集合
    observed_entities: HashMap<String, EntityObserverCallback>,
    /// 观察回调函数类型
    callback_type: ObserverCallbackType,
}

/// 观察回调函数类型
pub type EntityObserverCallback = Box<dyn Fn(&Entity, ObserverEvent) + Send + Sync>;

/// 观察事件类型
#[derive(Debug, Clone)]
pub enum ObserverEvent {
    /// 实体创建
    Created,
    /// 实体销毁
    Destroyed,
    /// 组件添加
    ComponentAdded { component_type: ComponentId },
    /// 组件移除
    ComponentRemoved { component_type: ComponentId },
    /// 实体激活
    Activated,
    /// 实体停用
    Deactivated,
    /// 标签添加
    TagAdded { tag: String },
    /// 标签移除
    TagRemoved { tag: String },
}

/// 观察回调类型
#[derive(Debug, Clone)]
pub enum ObserverCallbackType {
    /// 所有事件
    All,
    /// 特定事件
    Specific(Vec<ObserverEvent>),
    /// 组件相关事件
    ComponentRelated,
    /// 标签相关事件
    TagRelated,
}

impl Entity {
    /// 创建新实体
    pub fn new(id: String) -> Self {
        Self {
            id,
            name: format!("Entity_{}", &id[..8]),
            tags: Vec::new(),
            active: true,
        }
    }

    /// 创建带名称的实体
    pub fn with_name(id: String, name: String) -> Self {
        Self {
            id,
            name,
            tags: Vec::new(),
            active: true,
        }
    }

    /// 添加标签
    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
        }
    }

    /// 移除标签
    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| t != tag);
    }

    /// 检查是否有标签
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.contains(&tag.to_string())
    }

    /// 设置激活状态
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    /// 检查是否激活
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// 获取实体ID的前缀（用于调试）
    pub fn id_prefix(&self) -> &str {
        &self.id[..8.min(self.id.len())]
    }

    /// 生成实体描述字符串
    pub fn description(&self) -> String {
        format!("Entity(id: {}, name: {}, tags: {:?}, active: {})",
                self.id_prefix(), self.name, self.tags, self.active)
    }
}

impl EntityBuilder {
    /// 创建新的实体构建器
    pub fn new(name: String) -> Self {
        Self {
            name,
            components: Vec::new(),
            tags: Vec::new(),
            active: true,
        }
    }

    /// 添加组件
    pub fn with_component<T: Component>(mut self, component: T) -> Self {
        self.components.push(Box::new(component));
        self
    }

    /// 添加标签
    pub fn with_tag(mut self, tag: String) -> Self {
        self.tags.push(tag);
        self
    }

    /// 设置激活状态
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// 构建实体
    pub fn build(self) -> Entity {
        let entity_id = uuid::Uuid::new_v4().to_string();
        Entity {
            id: entity_id,
            name: self.name,
            tags: self.tags,
            active: self.active,
        }
    }
}

impl EntityQuery {
    /// 创建新的实体查询器
    pub fn new() -> Self {
        Self {
            with_components: Vec::new(),
            without_components: Vec::new(),
            with_tags: Vec::new(),
            without_tags: Vec::new(),
            active_only: true,
        }
    }

    /// 要求具有指定组件
    pub fn with_component<T: Component>(mut self) -> Self {
        self.with_components.push(ComponentId::new::<T>());
        self
    }

    /// 排除具有指定组件的实体
    pub fn without_component<T: Component>(mut self) -> Self {
        self.without_components.push(ComponentId::new::<T>());
        self
    }

    /// 要求具有指定标签
    pub fn with_tag(mut self, tag: String) -> Self {
        self.with_tags.push(tag);
        self
    }

    /// 排除具有指定标签的实体
    pub fn without_tag(mut self, tag: String) -> Self {
        self.without_tags.push(tag);
        self
    }

    /// 只查询激活的实体
    pub fn active_only(mut self) -> Self {
        self.active_only = true;
        self
    }

    /// 查询所有实体（包括非激活的）
    pub fn all(mut self) -> Self {
        self.active_only = false;
        self
    }

    /// 执行查询
    pub fn execute(&self, world: &crate::ecs::World) -> Vec<&Entity> {
        let mut results = Vec::new();

        for (entity_id, entity_data) in &world.entities {
            // 检查激活状态
            if self.active_only && !entity_data.active {
                continue;
            }

            // 检查必须具有的组件
            let mut has_all_required = true;
            for component_id in &self.with_components {
                if !entity_data.components.contains(component_id) {
                    has_all_required = false;
                    break;
                }
            }

            if !has_all_required {
                continue;
            }

            // 检查不能具有的组件
            let mut has_excluded = false;
            for component_id in &self.without_components {
                if entity_data.components.contains(component_id) {
                    has_excluded = true;
                    break;
                }
            }

            if has_excluded {
                continue;
            }

            // 检查必须具有的标签
            let mut has_all_required_tags = true;
            for tag in &self.with_tags {
                if !entity_data.tags.contains(tag) {
                    has_all_required_tags = false;
                    break;
                }
            }

            if !has_all_required_tags {
                continue;
            }

            // 检查不能具有的标签
            let mut has_excluded_tags = false;
            for tag in &self.without_tags {
                if entity_data.tags.contains(tag) {
                    has_excluded_tags = true;
                    break;
                }
            }

            if has_excluded_tags {
                continue;
            }

            // 创建实体引用（简化实现）
            // results.push(Entity::new(entity_id.clone()));
        }

        results
    }
}

impl<'a> Iterator for EntityIterator<'a> {
    type Item = &'a Entity;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_index < self.entities.len() {
            let entity = self.entities[self.current_index];
            self.current_index += 1;
            Some(entity)
        } else {
            None
        }
    }
}

impl EntityObserver {
    /// 创建新的实体观察者
    pub fn new(callback_type: ObserverCallbackType) -> Self {
        Self {
            observed_entities: HashMap::new(),
            callback_type,
        }
    }

    /// 观察实体
    pub fn observe_entity<F>(&mut self, entity_id: String, callback: F)
    where
        F: Fn(&Entity, ObserverEvent) + Send + Sync + 'static,
    {
        self.observed_entities.insert(entity_id, Box::new(callback));
    }

    /// 取消观察实体
    pub fn unobserve_entity(&mut self, entity_id: &str) {
        self.observed_entities.remove(entity_id);
    }

    /// 通知观察事件
    pub fn notify(&self, entity: &Entity, event: ObserverEvent) {
        if let Some(callback) = self.observed_entities.get(&entity.id) {
            callback(entity, event);
        }
    }

    /// 检查是否应该触发回调
    fn should_trigger_callback(&self, event: &ObserverEvent) -> bool {
        match &self.callback_type {
            ObserverCallbackType::All => true,
            ObserverCallbackType::Specific(events) => events.contains(event),
            ObserverCallbackType::ComponentRelated => {
                matches!(event, ObserverEvent::ComponentAdded { .. } | ObserverEvent::ComponentRemoved { .. })
            }
            ObserverCallbackType::TagRelated => {
                matches!(event, ObserverEvent::TagAdded { .. } | ObserverEvent::TagRemoved { .. })
            }
        }
    }
}

impl Default for Entity {
    fn default() -> Self {
        Self::new(uuid::Uuid::new_v4().to_string())
    }
}

impl Default for EntityBuilder {
    fn default() -> Self {
        Self::new("Entity".to_string())
    }
}

impl Default for EntityQuery {
    fn default() -> Self {
        Self::new()
    }
}

/// 常用的组件定义示例

/// 变换组件
#[derive(Debug, Clone, PartialEq)]
pub struct Transform {
    /// 位置
    pub position: crate::math::Vec3,
    /// 旋转
    pub rotation: crate::math::Quat,
    /// 缩放
    pub scale: crate::math::Vec3,
}

impl Component for Transform {}

impl Transform {
    /// 创建新的变换组件
    pub fn new(position: crate::math::Vec3, rotation: crate::math::Quat, scale: crate::math::Vec3) -> Self {
        Self {
            position,
            rotation,
            scale,
        }
    }

    /// 创建单位变换
    pub fn identity() -> Self {
        Self {
            position: crate::math::Vec3::ZERO,
            rotation: crate::math::Quat::IDENTITY,
            scale: crate::math::Vec3::ONE,
        }
    }

    /// 获取世界变换矩阵
    pub fn world_matrix(&self) -> crate::math::Mat4 {
        crate::math::Mat4::from_translation(self.position) *
        crate::math::Mat4::from_quat(self.rotation) *
        crate::math::Mat4::from_scale(self.scale)
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::identity()
    }
}

/// 网格组件
#[derive(Debug, Clone)]
pub struct Mesh {
    /// 网格数据
    pub mesh_data: String, // 简化为字符串，实际应该是网格数据结构
    /// 材质ID
    pub material_id: String,
    /// 是否投射阴影
    pub cast_shadows: bool,
    /// 是否接收阴影
    pub receive_shadows: bool,
}

impl Component for Mesh {}

impl Mesh {
    /// 创建新的网格组件
    pub fn new(mesh_data: String, material_id: String) -> Self {
        Self {
            mesh_data,
            material_id,
            cast_shadows: true,
            receive_shadows: true,
        }
    }
}

/// 相机组件
#[derive(Debug, Clone)]
pub struct Camera {
    /// 视野角度（弧度）
    pub fov: f32,
    /// 近裁剪面
    pub near_plane: f32,
    /// 远裁剪面
    pub far_plane: f32,
    /// 视口矩形（归一化坐标）
    pub viewport: (f32, f32, f32, f32),
    /// 是否为主相机
    pub is_main: bool,
    /// 清除颜色
    pub clear_color: crate::math::Vec4,
}

impl Component for Camera {}

impl Camera {
    /// 创建透视相机
    pub fn perspective(fov: f32, near: f32, far: f32) -> Self {
        Self {
            fov,
            near_plane: near,
            far_plane: far,
            viewport: (0.0, 0.0, 1.0, 1.0),
            is_main: false,
            clear_color: crate::math::Vec4::new(0.2, 0.3, 0.3, 1.0),
        }
    }

    /// 创建正交相机
    pub fn orthographic(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self {
        Self {
            fov: 0.0, // 正交相机没有FOV
            near_plane: near,
            far_plane: far,
            viewport: (0.0, 0.0, 1.0, 1.0),
            is_main: false,
            clear_color: crate::math::Vec4::new(0.2, 0.3, 0.3, 1.0),
        }
    }

    /// 获取投影矩阵
    pub fn projection_matrix(&self, aspect_ratio: f32) -> crate::math::Mat4 {
        if self.fov > 0.0 {
            // 透视投影
            crate::math::Mat4::perspective_rh_gl(self.fov, aspect_ratio, self.near_plane, self.far_plane)
        } else {
            // 正交投影（简化实现）
            crate::math::Mat4::orthographic_rh_gl(
                -aspect_ratio, aspect_ratio,
                -1.0, 1.0,
                self.near_plane, self.far_plane
            )
        }
    }
}

/// 光源组件
#[derive(Debug, Clone)]
pub struct Light {
    /// 光源类型
    pub light_type: LightType,
    /// 颜色
    pub color: crate::math::Vec3,
    /// 强度
    pub intensity: f32,
    /// 范围（点光源和聚光灯）
    pub range: f32,
    /// 角度（聚光灯）
    pub angle: f32,
    /// 是否投射阴影
    pub cast_shadows: bool,
}

impl Component for Light {}

/// 光源类型
#[derive(Debug, Clone)]
pub enum LightType {
    /// 方向光
    Directional,
    /// 点光源
    Point,
    /// 聚光灯
    Spot,
    /// 区域光
    Area,
}

impl Light {
    /// 创建方向光
    pub fn directional(color: crate::math::Vec3, intensity: f32) -> Self {
        Self {
            light_type: LightType::Directional,
            color,
            intensity,
            range: 1000.0,
            angle: 45.0,
            cast_shadows: true,
        }
    }

    /// 创建点光源
    pub fn point(color: crate::math::Vec3, intensity: f32, range: f32) -> Self {
        Self {
            light_type: LightType::Point,
            color,
            intensity,
            range,
            angle: 45.0,
            cast_shadows: true,
        }
    }

    /// 创建聚光灯
    pub fn spot(color: crate::math::Vec3, intensity: f32, range: f32, angle: f32) -> Self {
        Self {
            light_type: LightType::Spot,
            color,
            intensity,
            range,
            angle,
            cast_shadows: true,
        }
    }
}

/// 碰撞体组件
#[derive(Debug, Clone)]
pub struct Collider {
    /// 碰撞形状
    pub shape: CollisionShape,
    /// 是否为触发器
    pub is_trigger: bool,
    /// 摩擦系数
    pub friction: f32,
    /// 弹性系数
    pub restitution: f32,
    /// 碰撞层
    pub layer: u32,
    /// 碰撞掩码
    pub mask: u32,
}

impl Component for Collider {}

/// 碰撞形状
#[derive(Debug, Clone)]
pub enum CollisionShape {
    /// 球体
    Sphere { radius: f32 },
    /// 立方体
    Box { half_extents: crate::math::Vec3 },
    /// 胶囊体
    Capsule { radius: f32, height: f32 },
    /// 网格
    Mesh { mesh_data: String },
}

impl Collider {
    /// 创建球体碰撞器
    pub fn sphere(radius: f32) -> Self {
        Self {
            shape: CollisionShape::Sphere { radius },
            is_trigger: false,
            friction: 0.5,
            restitution: 0.3,
            layer: 0,
            mask: 0xFFFF,
        }
    }

    /// 创建立方体碰撞器
    pub fn box_shape(half_extents: crate::math::Vec3) -> Self {
        Self {
            shape: CollisionShape::Box { half_extents },
            is_trigger: false,
            friction: 0.5,
            restitution: 0.3,
            layer: 0,
            mask: 0xFFFF,
        }
    }
}

/// 刚体组件
#[derive(Debug, Clone)]
pub struct RigidBody {
    /// 刚体类型
    pub body_type: RigidBodyType,
    /// 质量
    pub mass: f32,
    /// 线阻尼
    pub linear_damping: f32,
    /// 角阻尼
    pub angular_damping: f32,
    /// 重力缩放
    pub gravity_scale: f32,
    /// 是否启用重力
    pub use_gravity: bool,
    /// 是否启用碰撞响应
    pub collision_response: bool,
}

impl Component for RigidBody {}

/// 刚体类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RigidBodyType {
    /// 动态刚体
    Dynamic,
    /// 静态刚体
    Static,
    /// 运动学刚体
    Kinematic,
}

impl RigidBody {
    /// 创建动态刚体
    pub fn dynamic(mass: f32) -> Self {
        Self {
            body_type: RigidBodyType::Dynamic,
            mass,
            linear_damping: 0.0,
            angular_damping: 0.0,
            gravity_scale: 1.0,
            use_gravity: true,
            collision_response: true,
        }
    }

    /// 创建静态刚体
    pub fn static_body() -> Self {
        Self {
            body_type: RigidBodyType::Static,
            mass: 0.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            gravity_scale: 0.0,
            use_gravity: false,
            collision_response: true,
        }
    }

    /// 创建运动学刚体
    pub fn kinematic() -> Self {
        Self {
            body_type: RigidBodyType::Kinematic,
            mass: 1.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            gravity_scale: 0.0,
            use_gravity: false,
            collision_response: true,
        }
    }
}

/// 动画组件
#[derive(Debug, Clone)]
pub struct Animation {
    /// 动画名称
    pub animation_name: String,
    /// 是否播放
    pub playing: bool,
    /// 是否循环
    pub loop_animation: bool,
    /// 播放速度
    pub speed: f32,
    /// 当前时间
    pub current_time: f32,
    /// 动画长度
    pub duration: f32,
    /// 动画数据
    pub animation_data: String, // 简化为字符串，实际应该是动画数据结构
}

impl Component for Animation {}

impl Animation {
    /// 创建新的动画组件
    pub fn new(animation_name: String, duration: f32) -> Self {
        Self {
            animation_name,
            playing: false,
            loop_animation: true,
            speed: 1.0,
            current_time: 0.0,
            duration,
            animation_data: String::new(),
        }
    }

    /// 播放动画
    pub fn play(&mut self) {
        self.playing = true;
    }

    /// 暂停动画
    pub fn pause(&mut self) {
        self.playing = false;
    }

    /// 停止动画
    pub fn stop(&mut self) {
        self.playing = false;
        self.current_time = 0.0;
    }

    /// 更新动画
    pub fn update(&mut self, delta_time: f32) {
        if self.playing {
            self.current_time += delta_time * self.speed;

            if self.current_time >= self.duration {
                if self.loop_animation {
                    self.current_time = self.current_time % self.duration;
                } else {
                    self.current_time = self.duration;
                    self.playing = false;
                }
            }
        }
    }

    /// 获取标准化时间（0-1）
    pub fn normalized_time(&self) -> f32 {
        if self.duration > 0.0 {
            (self.current_time % self.duration) / self.duration
        } else {
            0.0
        }
    }
}

/// 脚本组件
#[derive(Debug, Clone)]
pub struct Script {
    /// 脚本名称
    pub script_name: String,
    /// 脚本数据
    pub script_data: String,
    /// 是否启用
    pub enabled: bool,
    /// 脚本变量
    pub variables: HashMap<String, String>,
}

impl Component for Script {}

impl Script {
    /// 创建新的脚本组件
    pub fn new(script_name: String) -> Self {
        Self {
            script_name,
            script_data: String::new(),
            enabled: true,
            variables: HashMap::new(),
        }
    }

    /// 设置脚本数据
    pub fn set_script_data(&mut self, data: String) {
        self.script_data = data;
    }

    /// 设置变量
    pub fn set_variable(&mut self, name: String, value: String) {
        self.variables.insert(name, value);
    }

    /// 获取变量
    pub fn get_variable(&self, name: &str) -> Option<&String> {
        self.variables.get(name)
    }
}
