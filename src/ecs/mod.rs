//! 实体组件系统模块
//!
//! 提供高性能的ECS架构，支持组件驱动的游戏逻辑

pub mod world;
pub mod entity;
pub mod component;
pub mod system;
pub mod query;
pub mod storage;

// 重新导出主要类型
pub use world::{World, WorldBuilder};
pub use entity::{Entity, EntityBuilder};
pub use component::{Component, ComponentId, ComponentStorage};
pub use system::{System, SystemGroup, SystemPriority, SystemResult};
pub use query::{Query, QueryBuilder, QueryResult, QueryFilter};
pub use storage::{Storage, SparseSet, Archetype};

use std::collections::HashMap;
use std::any::{TypeId, Any};
use std::sync::Arc;

/// ECS世界管理器
pub struct ECSManager {
    /// 世界集合
    worlds: HashMap<String, World>,
    /// 当前活跃世界
    active_world: Option<String>,
    /// 全局组件注册表
    component_registry: ComponentRegistry,
    /// 系统调度器
    system_scheduler: SystemScheduler,
}

/// 组件注册表
pub struct ComponentRegistry {
    /// 类型ID到组件ID的映射
    type_to_id: HashMap<TypeId, ComponentId>,
    /// 组件ID到类型的映射
    id_to_type: HashMap<ComponentId, TypeId>,
    /// 组件元数据
    metadata: HashMap<ComponentId, ComponentMetadata>,
    /// 下一个可用的组件ID
    next_id: ComponentId,
}

/// 组件元数据
#[derive(Debug, Clone)]
pub struct ComponentMetadata {
    /// 组件名称
    pub name: String,
    /// 组件大小（字节）
    pub size: usize,
    /// 内存布局
    pub layout: ComponentLayout,
    /// 默认值
    pub default_value: Option<Box<dyn Any>>,
}

/// 组件布局
#[derive(Debug, Clone)]
pub enum ComponentLayout {
    /// 普通布局
    Normal,
    /// SOA布局（结构化数组）
    SOA,
    /// AOS布局（数组结构化）
    AOS,
}

/// 系统调度器
pub struct SystemScheduler {
    /// 系统组集合
    system_groups: HashMap<String, SystemGroup>,
    /// 系统执行顺序
    execution_order: Vec<String>,
    /// 系统依赖关系
    dependencies: HashMap<String, Vec<String>>,
}

/// 资源管理器
pub struct ResourceManager {
    /// 资源集合
    resources: HashMap<TypeId, Box<dyn Any>>,
}

/// 资源trait
pub trait Resource: 'static {}

/// 命令缓冲区
pub struct CommandBuffer {
    /// 待执行的命令
    commands: Vec<ECSCommand>,
}

/// ECS命令
#[derive(Debug)]
pub enum ECSCommand {
    /// 创建实体
    CreateEntity {
        components: Vec<Box<dyn Any>>,
    },
    /// 销毁实体
    DestroyEntity {
        entity: Entity,
    },
    /// 添加组件
    AddComponent {
        entity: Entity,
        component: Box<dyn Any>,
    },
    /// 移除组件
    RemoveComponent {
        entity: Entity,
        component_type: TypeId,
    },
    /// 修改组件
    ModifyComponent {
        entity: Entity,
        component: Box<dyn Any>,
    },
}

impl ECSManager {
    /// 创建新的ECS管理器
    pub fn new() -> Self {
        Self {
            worlds: HashMap::new(),
            active_world: None,
            component_registry: ComponentRegistry::new(),
            system_scheduler: SystemScheduler::new(),
        }
    }

    /// 创建世界
    pub fn create_world(&mut self, name: String) -> String {
        let world_id = uuid::Uuid::new_v4().to_string();
        let world = World::new(name.clone());

        self.worlds.insert(world_id.clone(), world);

        if self.active_world.is_none() {
            self.active_world = Some(world_id.clone());
        }

        log::info!("创建ECS世界: {}", world_id);
        world_id
    }

    /// 获取世界
    pub fn get_world(&self, world_id: &str) -> Option<&World> {
        self.worlds.get(world_id)
    }

    /// 获取世界（可变引用）
    pub fn get_world_mut(&mut self, world_id: &str) -> Option<&mut World> {
        self.worlds.get_mut(world_id)
    }

    /// 获取活跃世界
    pub fn get_active_world(&self) -> Option<&World> {
        if let Some(ref world_id) = self.active_world {
            self.worlds.get(world_id)
        } else {
            None
        }
    }

    /// 获取活跃世界（可变引用）
    pub fn get_active_world_mut(&mut self) -> Option<&mut World> {
        if let Some(ref world_id) = self.active_world {
            self.worlds.get_mut(world_id)
        } else {
            None
        }
    }

    /// 注册组件类型
    pub fn register_component<T: Component>(&mut self) -> ComponentId {
        let type_id = TypeId::of::<T>();
        let component_id = self.component_registry.next_id;

        self.component_registry.type_to_id.insert(type_id, component_id);
        self.component_registry.id_to_type.insert(component_id, type_id);

        let metadata = ComponentMetadata {
            name: std::any::type_name::<T>().to_string(),
            size: std::mem::size_of::<T>(),
            layout: ComponentLayout::Normal,
            default_value: None,
        };

        self.component_registry.metadata.insert(component_id, metadata);
        self.component_registry.next_id.0 += 1;

        log::info!("注册组件类型: {} (ID: {})", std::any::type_name::<T>(), component_id.0);
        component_id
    }

    /// 注册系统
    pub fn register_system(&mut self, system_group: String, system: Box<dyn System>) {
        self.system_scheduler.register_system(system_group, system);
    }

    /// 更新所有世界
    pub fn update(&mut self, delta_time: f32) {
        if let Some(world) = self.get_active_world_mut() {
            // 执行系统调度
            self.system_scheduler.execute_systems(world, delta_time);

            // 处理命令缓冲区
            world.process_command_buffer();

            // 更新统计信息
            world.update_stats();
        }
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> ECSStats {
        let mut total_stats = ECSStats::default();

        for world in self.worlds.values() {
            let world_stats = world.get_stats();
            total_stats.entity_count += world_stats.entity_count;
            total_stats.component_count += world_stats.component_count;
            total_stats.system_count += world_stats.system_count;
            total_stats.archetype_count += world_stats.archetype_count;
        }

        total_stats.world_count = self.worlds.len();
        total_stats
    }
}

impl ComponentRegistry {
    /// 创建新的组件注册表
    pub fn new() -> Self {
        Self {
            type_to_id: HashMap::new(),
            id_to_type: HashMap::new(),
            metadata: HashMap::new(),
            next_id: ComponentId(0),
        }
    }

    /// 获取组件ID
    pub fn get_component_id(&self, type_id: TypeId) -> Option<ComponentId> {
        self.type_to_id.get(&type_id).copied()
    }

    /// 获取类型ID
    pub fn get_type_id(&self, component_id: ComponentId) -> Option<TypeId> {
        self.id_to_type.get(&component_id).copied()
    }

    /// 获取组件元数据
    pub fn get_metadata(&self, component_id: ComponentId) -> Option<&ComponentMetadata> {
        self.metadata.get(&component_id)
    }
}

impl SystemScheduler {
    /// 创建新的系统调度器
    pub fn new() -> Self {
        Self {
            system_groups: HashMap::new(),
            execution_order: Vec::new(),
            dependencies: HashMap::new(),
        }
    }

    /// 注册系统
    pub fn register_system(&mut self, group_name: String, system: Box<dyn System>) {
        self.system_groups.entry(group_name.clone()).or_insert_with(|| SystemGroup {
            name: group_name.clone(),
            systems: Vec::new(),
            priority: SystemPriority::Normal,
        }).systems.push(system);

        // 添加到执行顺序（如果不存在）
        if !self.execution_order.contains(&group_name) {
            self.execution_order.push(group_name);
        }

        log::info!("注册系统组: {}", group_name);
    }

    /// 执行系统
    pub fn execute_systems(&mut self, world: &mut World, delta_time: f32) {
        // 按照优先级排序系统组
        self.execution_order.sort_by(|a, b| {
            let priority_a = self.system_groups.get(a).map(|g| g.priority).unwrap_or(SystemPriority::Normal);
            let priority_b = self.system_groups.get(b).map(|g| g.priority).unwrap_or(SystemPriority::Normal);
            priority_b.cmp(&priority_a)
        });

        // 执行每个系统组
        for group_name in &self.execution_order {
            if let Some(group) = self.system_groups.get_mut(group_name) {
                for system in &mut group.systems {
                    match system.execute(world, delta_time) {
                        SystemResult::Success => {
                            // 系统执行成功
                        }
                        SystemResult::Failure(error) => {
                            log::error!("系统执行失败: {}", error);
                        }
                        SystemResult::Skip => {
                            // 系统被跳过
                        }
                    }
                }
            }
        }
    }
}

impl World {
    /// 创建新的世界
    pub fn new(name: String) -> Self {
        Self {
            name,
            entities: HashMap::new(),
            components: HashMap::new(),
            systems: Vec::new(),
            command_buffer: CommandBuffer::new(),
            stats: ECSStats::default(),
        }
    }

    /// 创建实体
    pub fn create_entity(&mut self) -> Entity {
        let entity_id = uuid::Uuid::new_v4().to_string();
        let entity = Entity::new(entity_id.clone());

        self.entities.insert(entity_id.clone(), entity.clone());
        self.stats.entity_count += 1;

        log::debug!("创建实体: {}", entity_id);
        entity
    }

    /// 销毁实体
    pub fn destroy_entity(&mut self, entity: &Entity) {
        if let Some(entity_data) = self.entities.remove(&entity.id) {
            // 移除实体的所有组件
            for component_type in &entity_data.components {
                self.components.remove(component_type);
            }

            self.stats.entity_count -= 1;
            log::debug!("销毁实体: {}", entity.id);
        }
    }

    /// 添加组件到实体
    pub fn add_component<T: Component>(&mut self, entity: &Entity, component: T) {
        let component_id = ComponentId::new::<T>();

        // 添加到实体
        if let Some(entity_data) = self.entities.get_mut(&entity.id) {
            entity_data.components.push(component_id);
        }

        // 添加组件数据
        self.components.insert(component_id, Box::new(component));

        self.stats.component_count += 1;
        log::debug!("添加组件到实体 {}: {:?}", entity.id, std::any::type_name::<T>());
    }

    /// 从实体移除组件
    pub fn remove_component<T: Component>(&mut self, entity: &Entity) {
        let component_id = ComponentId::new::<T>();

        // 从实体移除
        if let Some(entity_data) = self.entities.get_mut(&entity.id) {
            entity_data.components.retain(|&id| id != component_id);
        }

        // 移除组件数据
        self.components.remove(&component_id);

        self.stats.component_count -= 1;
        log::debug!("从实体 {} 移除组件: {:?}", entity.id, std::any::type_name::<T>());
    }

    /// 获取组件
    pub fn get_component<T: Component>(&self, entity: &Entity) -> Option<&T> {
        let component_id = ComponentId::new::<T>();

        if let Some(entity_data) = self.entities.get(&entity.id) {
            if entity_data.components.contains(&component_id) {
                if let Some(component_data) = self.components.get(&component_id) {
                    return component_data.downcast_ref::<T>();
                }
            }
        }

        None
    }

    /// 获取组件（可变引用）
    pub fn get_component_mut<T: Component>(&mut self, entity: &Entity) -> Option<&mut T> {
        let component_id = ComponentId::new::<T>();

        if let Some(entity_data) = self.entities.get_mut(&entity.id) {
            if entity_data.components.contains(&component_id) {
                if let Some(component_data) = self.components.get_mut(&component_id) {
                    return component_data.downcast_mut::<T>();
                }
            }
        }

        None
    }

    /// 处理命令缓冲区
    pub fn process_command_buffer(&mut self) {
        // TODO: 处理命令缓冲区中的命令
    }

    /// 更新统计信息
    pub fn update_stats(&mut self) {
        self.stats.entity_count = self.entities.len();
        self.stats.component_count = self.components.len();
        self.stats.system_count = self.systems.len();
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> &ECSStats {
        &self.stats
    }
}

impl CommandBuffer {
    /// 创建新的命令缓冲区
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    /// 创建实体命令
    pub fn create_entity(&mut self, components: Vec<Box<dyn Any>>) {
        self.commands.push(ECSCommand::CreateEntity { components });
    }

    /// 销毁实体命令
    pub fn destroy_entity(&mut self, entity: Entity) {
        self.commands.push(ECSCommand::DestroyEntity { entity });
    }

    /// 添加组件命令
    pub fn add_component(&mut self, entity: Entity, component: Box<dyn Any>) {
        self.commands.push(ECSCommand::AddComponent { entity, component });
    }

    /// 移除组件命令
    pub fn remove_component(&mut self, entity: Entity, component_type: TypeId) {
        self.commands.push(ECSCommand::RemoveComponent { entity, component_type });
    }

    /// 修改组件命令
    pub fn modify_component(&mut self, entity: Entity, component: Box<dyn Any>) {
        self.commands.push(ECSCommand::ModifyComponent { entity, component });
    }

    /// 执行所有命令
    pub fn execute(&mut self, world: &mut World) {
        for command in self.commands.drain(..) {
            match command {
                ECSCommand::CreateEntity { components } => {
                    let entity = world.create_entity();
                    for component in components {
                        // TODO: 添加组件到实体
                    }
                }
                ECSCommand::DestroyEntity { entity } => {
                    world.destroy_entity(&entity);
                }
                ECSCommand::AddComponent { entity, component } => {
                    // TODO: 添加组件
                }
                ECSCommand::RemoveComponent { entity, component_type } => {
                    // TODO: 移除组件
                }
                ECSCommand::ModifyComponent { entity, component } => {
                    // TODO: 修改组件
                }
            }
        }
    }
}

impl Default for ECSManager {
    fn default() -> Self {
        Self::new()
    }
}

/// ECS统计信息
#[derive(Debug, Clone, Default)]
pub struct ECSStats {
    /// 世界数量
    pub world_count: usize,
    /// 实体数量
    pub entity_count: usize,
    /// 组件数量
    pub component_count: usize,
    /// 系统数量
    pub system_count: usize,
    /// 原型数量
    pub archetype_count: usize,
}

/// 组件ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ComponentId(usize);

impl ComponentId {
    /// 创建新的组件ID
    pub fn new<T: Component>() -> Self {
        // 这里应该从全局注册表获取ID
        // 暂时使用类型哈希作为ID
        Self::from_type::<T>()
    }

    /// 从类型创建组件ID
    pub fn from_type<T: Component>() -> Self {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        TypeId::of::<T>().hash(&mut hasher);
        Self(hasher.finish() as usize)
    }
}

/// 组件trait
pub trait Component: 'static + Send + Sync {
    /// 获取组件名称
    fn name() -> &'static str {
        std::any::type_name::<Self>()
    }

    /// 创建默认实例
    fn default() -> Self where Self: Sized {
        panic!("Component {} does not implement Default", Self::name());
    }
}

/// 实体数据
#[derive(Debug, Clone)]
pub struct EntityData {
    /// 实体ID
    pub id: String,
    /// 实体名称
    pub name: String,
    /// 组件列表
    pub components: Vec<ComponentId>,
    /// 是否激活
    pub active: bool,
    /// 标签
    pub tags: Vec<String>,
}

/// 系统trait
pub trait System {
    /// 执行系统
    fn execute(&mut self, world: &mut World, delta_time: f32) -> SystemResult;

    /// 获取系统名称
    fn name(&self) -> &str;

    /// 获取系统优先级
    fn priority(&self) -> SystemPriority {
        SystemPriority::Normal
    }

    /// 获取系统依赖
    fn dependencies(&self) -> Vec<&str> {
        Vec::new()
    }
}

/// 系统优先级
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum SystemPriority {
    /// 最低优先级
    Lowest = 0,
    /// 低优先级
    Low = 25,
    /// 普通优先级
    Normal = 50,
    /// 高优先级
    High = 75,
    /// 最高优先级
    Highest = 100,
}

/// 系统组
#[derive(Debug)]
pub struct SystemGroup {
    /// 组名称
    pub name: String,
    /// 系统列表
    pub systems: Vec<Box<dyn System>>,
    /// 组优先级
    pub priority: SystemPriority,
}

/// 系统执行结果
#[derive(Debug)]
pub enum SystemResult {
    /// 执行成功
    Success,
    /// 执行失败
    Failure(String),
    /// 跳过执行
    Skip,
}

