//! ECS世界模块
//!
//! 提供ECS世界的核心实现和管理功能

use crate::ecs::{Entity, Component, ComponentId, ECSStats, CommandBuffer, ECSCommand};
use std::collections::HashMap;
use std::any::{TypeId, Any};

/// ECS世界
#[derive(Debug)]
pub struct World {
    /// 世界名称
    pub name: String,
    /// 实体集合
    pub entities: HashMap<String, EntityData>,
    /// 组件存储
    pub components: HashMap<ComponentId, Box<dyn ComponentStorage>>,
    /// 系统集合
    pub systems: Vec<Box<dyn crate::ecs::System>>,
    /// 命令缓冲区
    pub command_buffer: CommandBuffer,
    /// 统计信息
    pub stats: ECSStats,
    /// 资源管理器
    pub resources: crate::ecs::ResourceManager,
}

/// 实体数据
#[derive(Debug, Clone)]
pub struct EntityData {
    /// 实体ID
    pub id: String,
    /// 实体名称
    pub name: String,
    /// 组件ID列表
    pub components: Vec<ComponentId>,
    /// 是否激活
    pub active: bool,
    /// 标签列表
    pub tags: Vec<String>,
    /// 创建时间
    pub created_time: std::time::SystemTime,
    /// 最后修改时间
    pub modified_time: std::time::SystemTime,
}

/// 组件存储trait
pub trait ComponentStorage: Send + Sync {
    /// 获取组件数量
    fn len(&self) -> usize;

    /// 是否为空
    fn is_empty(&self) -> bool;

    /// 获取组件类型ID
    fn component_type_id(&self) -> TypeId;

    /// 获取组件类型名称
    fn component_type_name(&self) -> &'static str;

    /// 添加组件
    fn add_component(&mut self, entity: &Entity, component: Box<dyn Any>) -> Result<(), String>;

    /// 移除组件
    fn remove_component(&mut self, entity: &Entity) -> Result<(), String>;

    /// 获取组件
    fn get_component(&self, entity: &Entity) -> Option<&dyn Any>;

    /// 获取组件（可变引用）
    fn get_component_mut(&mut self, entity: &Entity) -> Option<&mut dyn Any>;

    /// 检查实体是否有该组件
    fn has_component(&self, entity: &Entity) -> bool;

    /// 清空存储
    fn clear(&mut self);
}

/// 密集数组组件存储
pub struct DenseComponentStorage<T> {
    /// 实体到组件的映射
    entity_to_index: HashMap<String, usize>,
    /// 索引到实体的映射
    index_to_entity: Vec<String>,
    /// 组件数据
    components: Vec<T>,
    /// 空闲索引列表
    free_indices: Vec<usize>,
}

/// 稀疏集合组件存储
pub struct SparseComponentStorage<T> {
    /// 实体ID到组件的映射
    components: HashMap<String, T>,
}

/// 世界构建器
pub struct WorldBuilder {
    /// 世界名称
    name: String,
    /// 预注册的组件类型
    component_types: Vec<TypeId>,
    /// 预注册的系统
    systems: Vec<Box<dyn crate::ecs::System>>,
}

impl World {
    /// 创建新世界
    pub fn new(name: String) -> Self {
        Self {
            name,
            entities: HashMap::new(),
            components: HashMap::new(),
            systems: Vec::new(),
            command_buffer: CommandBuffer::new(),
            stats: ECSStats::default(),
            resources: crate::ecs::ResourceManager::new(),
        }
    }

    /// 创建实体
    pub fn create_entity(&mut self) -> Entity {
        let entity_id = uuid::Uuid::new_v4().to_string();
        let now = std::time::SystemTime::now();

        let entity_data = EntityData {
            id: entity_id.clone(),
            name: format!("Entity_{}", self.entities.len()),
            components: Vec::new(),
            active: true,
            tags: Vec::new(),
            created_time: now,
            modified_time: now,
        };

        self.entities.insert(entity_id.clone(), entity_data);
        self.stats.entity_count += 1;

        Entity::new(entity_id)
    }

    /// 销毁实体
    pub fn destroy_entity(&mut self, entity: &Entity) {
        if let Some(entity_data) = self.entities.remove(&entity.id) {
            // 移除实体的所有组件
            for component_id in &entity_data.components {
                if let Some(storage) = self.components.get_mut(component_id) {
                    let _ = storage.remove_component(entity);
                }
            }

            self.stats.entity_count -= 1;
            log::debug!("销毁实体: {}", entity.id);
        }
    }

    /// 添加组件到实体
    pub fn add_component<T: Component>(&mut self, entity: &Entity, component: T) -> Result<(), String> {
        let component_id = ComponentId::new::<T>();

        // 获取或创建组件存储
        let storage = self.components.entry(component_id).or_insert_with(|| {
            Box::new(DenseComponentStorage::<T>::new())
        });

        // 添加组件到存储
        storage.add_component(entity, Box::new(component))?;

        // 更新实体数据
        if let Some(entity_data) = self.entities.get_mut(&entity.id) {
            if !entity_data.components.contains(&component_id) {
                entity_data.components.push(component_id);
                entity_data.modified_time = std::time::SystemTime::now();
            }
        }

        self.stats.component_count += 1;
        Ok(())
    }

    /// 从实体移除组件
    pub fn remove_component<T: Component>(&mut self, entity: &Entity) -> Result<(), String> {
        let component_id = ComponentId::new::<T>();

        // 从存储中移除组件
        if let Some(storage) = self.components.get_mut(&component_id) {
            storage.remove_component(entity)?;

            // 从实体数据中移除
            if let Some(entity_data) = self.entities.get_mut(&entity.id) {
                entity_data.components.retain(|&id| id != component_id);
                entity_data.modified_time = std::time::SystemTime::now();
            }

            self.stats.component_count -= 1;
        }

        Ok(())
    }

    /// 获取组件
    pub fn get_component<T: Component>(&self, entity: &Entity) -> Option<&T> {
        let component_id = ComponentId::new::<T>();

        if let Some(storage) = self.components.get(&component_id) {
            if let Some(component) = storage.get_component(entity) {
                return component.downcast_ref::<T>();
            }
        }

        None
    }

    /// 获取组件（可变引用）
    pub fn get_component_mut<T: Component>(&mut self, entity: &Entity) -> Option<&mut T> {
        let component_id = ComponentId::new::<T>();

        if let Some(storage) = self.components.get_mut(&component_id) {
            if let Some(component) = storage.get_component_mut(entity) {
                return component.downcast_mut::<T>();
            }
        }

        None
    }

    /// 检查实体是否有指定组件
    pub fn has_component<T: Component>(&self, entity: &Entity) -> bool {
        let component_id = ComponentId::new::<T>();

        if let Some(entity_data) = self.entities.get(&entity.id) {
            entity_data.components.contains(&component_id)
        } else {
            false
        }
    }

    /// 获取具有指定组件的实体
    pub fn get_entities_with_component<T: Component>(&self) -> Vec<&Entity> {
        let component_id = ComponentId::new::<T>();
        let mut entities = Vec::new();

        for (entity_id, entity_data) in &self.entities {
            if entity_data.components.contains(&component_id) && entity_data.active {
                // 这里需要重新构造Entity，暂时简化处理
                // entities.push(Entity::new(entity_id.clone()));
            }
        }

        entities
    }

    /// 注册系统
    pub fn register_system(&mut self, system: Box<dyn crate::ecs::System>) {
        self.systems.push(system);
        self.stats.system_count += 1;
        log::info!("注册系统到世界: {}", self.name);
    }

    /// 添加资源
    pub fn insert_resource<R: crate::ecs::Resource>(&mut self, resource: R) {
        self.resources.insert_resource(resource);
    }

    /// 获取资源
    pub fn get_resource<R: crate::ecs::Resource>(&self) -> Option<&R> {
        self.resources.get_resource::<R>()
    }

    /// 获取资源（可变引用）
    pub fn get_resource_mut<R: crate::ecs::Resource>(&mut self) -> Option<&mut R> {
        self.resources.get_resource_mut::<R>()
    }

    /// 处理命令缓冲区
    pub fn process_command_buffer(&mut self) {
        self.command_buffer.execute(self);
    }

    /// 更新世界
    pub fn update(&mut self, delta_time: f32) {
        // 执行所有系统
        for system in &mut self.systems {
            let _ = system.execute(self, delta_time);
        }

        // 处理命令缓冲区
        self.process_command_buffer();

        // 更新统计信息
        self.update_stats();
    }

    /// 更新统计信息
    fn update_stats(&mut self) {
        self.stats.entity_count = self.entities.len();
        self.stats.component_count = self.components.values().map(|s| s.len()).sum();
        self.stats.system_count = self.systems.len();
    }
}

impl WorldBuilder {
    /// 创建新的世界构建器
    pub fn new(name: String) -> Self {
        Self {
            name,
            component_types: Vec::new(),
            systems: Vec::new(),
        }
    }

    /// 注册组件类型
    pub fn register_component<T: Component>(mut self) -> Self {
        self.component_types.push(TypeId::of::<T>());
        self
    }

    /// 注册系统
    pub fn register_system(mut self, system: Box<dyn crate::ecs::System>) -> Self {
        self.systems.push(system);
        self
    }

    /// 构建世界
    pub fn build(self) -> World {
        let mut world = World::new(self.name);

        // 注册系统
        for system in self.systems {
            world.register_system(system);
        }

        world
    }
}

impl<T> DenseComponentStorage<T> {
    /// 创建新的密集数组存储
    pub fn new() -> Self {
        Self {
            entity_to_index: HashMap::new(),
            index_to_entity: Vec::new(),
            components: Vec::new(),
            free_indices: Vec::new(),
        }
    }
}

impl<T> ComponentStorage for DenseComponentStorage<T>
where
    T: 'static + Send + Sync,
{
    fn len(&self) -> usize {
        self.components.len() - self.free_indices.len()
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn component_type_id(&self) -> TypeId {
        TypeId::of::<T>()
    }

    fn component_type_name(&self) -> &'static str {
        std::any::type_name::<T>()
    }

    fn add_component(&mut self, entity: &Entity, component: Box<dyn Any>) -> Result<(), String> {
        let component = component.downcast::<T>()
            .map_err(|_| format!("类型不匹配，期望: {}", std::any::type_name::<T>()))?;

        if let Some(index) = self.free_indices.pop() {
            // 复用空闲索引
            self.index_to_entity[index] = entity.id.clone();
            self.components[index] = *component;
        } else {
            // 添加到末尾
            let index = self.components.len();
            self.entity_to_index.insert(entity.id.clone(), index);
            self.index_to_entity.push(entity.id.clone());
            self.components.push(*component);
        }

        Ok(())
    }

    fn remove_component(&mut self, entity: &Entity) -> Result<(), String> {
        if let Some(index) = self.entity_to_index.remove(&entity.id) {
            // 将索引添加到空闲列表
            self.free_indices.push(index);

            // 将最后一个元素移动到当前位置（如果不是最后一个）
            if index < self.components.len() - 1 {
                let last_entity = self.index_to_entity.pop().unwrap();
                self.index_to_entity.insert(index, last_entity.clone());
                self.components[index] = self.components.pop().unwrap();
                *self.entity_to_index.get_mut(&last_entity).unwrap() = index;
            } else {
                self.components.pop();
                self.index_to_entity.pop();
            }

            Ok(())
        } else {
            Err(format!("实体 {} 没有该组件", entity.id))
        }
    }

    fn get_component(&self, entity: &Entity) -> Option<&dyn Any> {
        if let Some(index) = self.entity_to_index.get(&entity.id) {
            if *index < self.components.len() {
                return Some(&self.components[*index]);
            }
        }
        None
    }

    fn get_component_mut(&mut self, entity: &Entity) -> Option<&mut dyn Any> {
        if let Some(index) = self.entity_to_index.get(&entity.id) {
            if *index < self.components.len() {
                return Some(&mut self.components[*index]);
            }
        }
        None
    }

    fn has_component(&self, entity: &Entity) -> bool {
        self.entity_to_index.contains_key(&entity.id)
    }

    fn clear(&mut self) {
        self.entity_to_index.clear();
        self.index_to_entity.clear();
        self.components.clear();
        self.free_indices.clear();
    }
}

impl<T> SparseComponentStorage<T> {
    /// 创建新的稀疏集合存储
    pub fn new() -> Self {
        Self {
            components: HashMap::new(),
        }
    }
}

impl<T> ComponentStorage for SparseComponentStorage<T>
where
    T: 'static + Send + Sync,
{
    fn len(&self) -> usize {
        self.components.len()
    }

    fn is_empty(&self) -> bool {
        self.components.is_empty()
    }

    fn component_type_id(&self) -> TypeId {
        TypeId::of::<T>()
    }

    fn component_type_name(&self) -> &'static str {
        std::any::type_name::<T>()
    }

    fn add_component(&mut self, entity: &Entity, component: Box<dyn Any>) -> Result<(), String> {
        let component = component.downcast::<T>()
            .map_err(|_| format!("类型不匹配，期望: {}", std::any::type_name::<T>()))?;

        self.components.insert(entity.id.clone(), *component);
        Ok(())
    }

    fn remove_component(&mut self, entity: &Entity) -> Result<(), String> {
        if self.components.remove(&entity.id).is_some() {
            Ok(())
        } else {
            Err(format!("实体 {} 没有该组件", entity.id))
        }
    }

    fn get_component(&self, entity: &Entity) -> Option<&dyn Any> {
        self.components.get(&entity.id).map(|c| c as &dyn Any)
    }

    fn get_component_mut(&mut self, entity: &Entity) -> Option<&mut dyn Any> {
        self.components.get_mut(&entity.id).map(|c| c as &mut dyn Any)
    }

    fn has_component(&self, entity: &Entity) -> bool {
        self.components.contains_key(&entity.id)
    }

    fn clear(&mut self) {
        self.components.clear();
    }
}

impl EntityData {
    /// 创建新的实体数据
    pub fn new(id: String, name: String) -> Self {
        let now = std::time::SystemTime::now();
        Self {
            id,
            name,
            components: Vec::new(),
            active: true,
            tags: Vec::new(),
            created_time: now,
            modified_time: now,
        }
    }

    /// 添加标签
    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.modified_time = std::time::SystemTime::now();
        }
    }

    /// 移除标签
    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| t != tag);
        self.modified_time = std::time::SystemTime::now();
    }

    /// 检查是否有标签
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.contains(&tag.to_string())
    }

    /// 设置激活状态
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
        self.modified_time = std::time::SystemTime::now();
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new("Default World".to_string())
    }
}

impl crate::ecs::ResourceManager {
    /// 创建新的资源管理器
    pub fn new() -> Self {
        Self {
            resources: HashMap::new(),
        }
    }

    /// 插入资源
    pub fn insert_resource<R: crate::ecs::Resource>(&mut self, resource: R) {
        let type_id = TypeId::of::<R>();
        self.resources.insert(type_id, Box::new(resource));
    }

    /// 获取资源
    pub fn get_resource<R: crate::ecs::Resource>(&self) -> Option<&R> {
        let type_id = TypeId::of::<R>();
        if let Some(resource) = self.resources.get(&type_id) {
            resource.downcast_ref::<R>()
        } else {
            None
        }
    }

    /// 获取资源（可变引用）
    pub fn get_resource_mut<R: crate::ecs::Resource>(&mut self) -> Option<&mut R> {
        let type_id = TypeId::of::<R>();
        if let Some(resource) = self.resources.get_mut(&type_id) {
            resource.downcast_mut::<R>()
        } else {
            None
        }
    }

    /// 检查是否有资源
    pub fn has_resource<R: crate::ecs::Resource>(&self) -> bool {
        let type_id = TypeId::of::<R>();
        self.resources.contains_key(&type_id)
    }

    /// 移除资源
    pub fn remove_resource<R: crate::ecs::Resource>(&mut self) -> Option<R> {
        let type_id = TypeId::of::<R>();
        if let Some(resource) = self.resources.remove(&type_id) {
            resource.downcast::<R>().ok().map(|r| *r)
        } else {
            None
        }
    }
}
