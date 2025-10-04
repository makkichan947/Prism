//! 场景管理模块
//!
//! 提供灵活的场景切换、实体管理和资源管理功能

pub mod scene;
pub mod manager;
pub mod entity;
pub mod camera;
pub mod lighting;

// 重新导出主要类型
pub use scene::{Scene, SceneConfig, SceneState};
pub use manager::{SceneManager, SceneTransition};
pub use entity::{SceneEntity, EntityComponent};
pub use camera::{SceneCamera, CameraController};
pub use lighting::{Light, LightType, LightingSystem};

use std::collections::HashMap;
use std::time::{Duration, Instant};
use anyhow::Result;

/// 场景错误类型
#[derive(Debug, thiserror::Error)]
pub enum SceneError {
    #[error("场景未找到: {0}")]
    SceneNotFound(String),

    #[error("场景加载失败: {0}")]
    SceneLoadFailed(String),

    #[error("实体未找到: {0}")]
    EntityNotFound(u64),

    #[error("资源加载失败: {0}")]
    ResourceLoadFailed(String),

    #[error("场景过渡失败: {0}")]
    TransitionFailed(String),
}

/// 场景类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneType {
    /// 主菜单场景
    MainMenu,
    /// 游戏场景
    GameLevel,
    /// 加载场景
    Loading,
    /// 测试场景
    Test,
    /// 自定义场景
    Custom(String),
}

/// 场景优先级
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ScenePriority {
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

/// 场景更新模式
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateMode {
    /// 每帧更新
    EveryFrame,
    /// 固定时间步长更新
    FixedTimeStep,
    /// 手动更新
    Manual,
}

/// 场景渲染模式
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderMode {
    /// 每帧渲染
    EveryFrame,
    /// 按需渲染
    OnDemand,
    /// 暂停渲染
    Paused,
}

/// 场景统计信息
#[derive(Debug, Clone)]
pub struct SceneStats {
    /// 实体数量
    pub entity_count: usize,
    /// 活跃实体数量
    pub active_entity_count: usize,
    /// 组件数量
    pub component_count: usize,
    /// 光源数量
    pub light_count: usize,
    /// 相机数量
    pub camera_count: usize,
    /// 渲染对象数量
    pub renderable_count: usize,
    /// 物理对象数量
    pub physics_count: usize,
    /// 音频源数量
    pub audio_source_count: usize,
    /// 场景更新时间（毫秒）
    pub update_time_ms: f32,
    /// 场景渲染时间（毫秒）
    pub render_time_ms: f32,
    /// 内存使用量（字节）
    pub memory_usage: u64,
}

impl SceneStats {
    pub fn new() -> Self {
        Self {
            entity_count: 0,
            active_entity_count: 0,
            component_count: 0,
            light_count: 0,
            camera_count: 0,
            renderable_count: 0,
            physics_count: 0,
            audio_source_count: 0,
            update_time_ms: 0.0,
            render_time_ms: 0.0,
            memory_usage: 0,
        }
    }
}

impl Default for SceneStats {
    fn default() -> Self {
        Self::new()
    }
}

/// 场景事件
#[derive(Debug, Clone)]
pub enum SceneEvent {
    /// 场景加载开始
    SceneLoadStarted { scene_name: String },
    /// 场景加载完成
    SceneLoadCompleted { scene_name: String },
    /// 场景卸载开始
    SceneUnloadStarted { scene_name: String },
    /// 场景卸载完成
    SceneUnloadCompleted { scene_name: String },
    /// 实体创建
    EntityCreated { entity_id: u64, entity_type: String },
    /// 实体销毁
    EntityDestroyed { entity_id: u64 },
    /// 场景过渡开始
    TransitionStarted { from_scene: String, to_scene: String },
    /// 场景过渡完成
    TransitionCompleted { from_scene: String, to_scene: String },
    /// 资源加载完成
    ResourceLoaded { resource_type: String, resource_name: String },
    /// 资源卸载完成
    ResourceUnloaded { resource_type: String, resource_name: String },
}

/// 场景管理器配置
#[derive(Debug, Clone)]
pub struct SceneManagerConfig {
    /// 默认场景名称
    pub default_scene: String,
    /// 最大并发场景数量
    pub max_scenes: usize,
    /// 场景预加载距离
    pub preload_distance: f32,
    /// 场景卸载延迟（秒）
    pub unload_delay: f32,
    /// 启用场景统计
    pub enable_stats: bool,
    /// 启用异步加载
    pub async_loading: bool,
    /// 资源缓存大小
    pub resource_cache_size: usize,
}

impl Default for SceneManagerConfig {
    fn default() -> Self {
        Self {
            default_scene: "main_menu".to_string(),
            max_scenes: 10,
            preload_distance: 100.0,
            unload_delay: 5.0,
            enable_stats: true,
            async_loading: true,
            resource_cache_size: 1000,
        }
    }
}

/// 场景查询过滤器
pub struct SceneQuery {
    /// 位置过滤
    pub position: Option<crate::math::Vec3>,
    /// 半径过滤
    pub radius: Option<f32>,
    /// 类型过滤
    pub entity_types: Option<Vec<String>>,
    /// 组件过滤
    pub component_types: Option<Vec<String>>,
    /// 标签过滤
    pub tags: Option<Vec<String>>,
    /// 活跃状态过滤
    pub active_only: bool,
}

impl SceneQuery {
    /// 创建新的查询
    pub fn new() -> Self {
        Self {
            position: None,
            radius: None,
            entity_types: None,
            component_types: None,
            tags: None,
            active_only: true,
        }
    }

    /// 设置位置过滤
    pub fn with_position(mut self, position: crate::math::Vec3, radius: f32) -> Self {
        self.position = Some(position);
        self.radius = Some(radius);
        self
    }

    /// 设置类型过滤
    pub fn with_entity_types(mut self, types: Vec<String>) -> Self {
        self.entity_types = Some(types);
        self
    }

    /// 设置组件过滤
    pub fn with_component_types(mut self, types: Vec<String>) -> Self {
        self.component_types = Some(types);
        self
    }

    /// 设置标签过滤
    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = Some(tags);
        self
    }

    /// 设置只查询活跃实体
    pub fn active_only(mut self) -> Self {
        self.active_only = true;
        self
    }

    /// 设置查询所有实体
    pub fn all_entities(mut self) -> Self {
        self.active_only = false;
        self
    }
}

impl Default for SceneQuery {
    fn default() -> Self {
        Self::new()
    }
}

/// 场景资源引用
#[derive(Debug, Clone)]
pub struct ResourceRef {
    /// 资源类型
    pub resource_type: String,
    /// 资源名称
    pub resource_name: String,
    /// 引用计数
    pub ref_count: u32,
    /// 最后访问时间
    pub last_access: Instant,
    /// 资源大小（字节）
    pub size_bytes: u64,
}

impl ResourceRef {
    pub fn new(resource_type: String, resource_name: String) -> Self {
        Self {
            resource_type,
            resource_name,
            ref_count: 1,
            last_access: Instant::now(),
            size_bytes: 0,
        }
    }

    /// 增加引用计数
    pub fn add_ref(&mut self) {
        self.ref_count += 1;
        self.last_access = Instant::now();
    }

    /// 减少引用计数
    pub fn remove_ref(&mut self) -> bool {
        if self.ref_count > 0 {
            self.ref_count -= 1;
            self.last_access = Instant::now();
        }
        self.ref_count == 0
    }

    /// 更新访问时间
    pub fn touch(&mut self) {
        self.last_access = Instant::now();
    }
}

/// 场景资源管理器
pub struct ResourceManager {
    /// 资源引用映射
    resources: HashMap<String, ResourceRef>,
    /// 资源缓存
    cache: HashMap<String, Vec<u8>>,
    /// 最大缓存大小
    max_cache_size: usize,
    /// 当前缓存大小
    current_cache_size: usize,
}

impl ResourceManager {
    pub fn new(max_cache_size: usize) -> Self {
        Self {
            resources: HashMap::new(),
            cache: HashMap::new(),
            max_cache_size,
            current_cache_size: 0,
        }
    }

    /// 加载资源
    pub fn load_resource(&mut self, resource_type: &str, resource_name: &str, data: Vec<u8>) -> Result<()> {
        let key = format!("{}:{}", resource_type, resource_name);

        // 检查是否超出缓存大小限制
        if self.current_cache_size + data.len() > self.max_cache_size {
            self.evict_lru_resources(data.len());
        }

        // 添加到缓存
        self.cache.insert(key.clone(), data);
        self.current_cache_size += data.len();

        // 添加资源引用
        self.resources.insert(key, ResourceRef::new(resource_type.to_string(), resource_name.to_string()));

        Ok(())
    }

    /// 获取资源
    pub fn get_resource(&mut self, resource_type: &str, resource_name: &str) -> Option<&[u8]> {
        let key = format!("{}:{}", resource_type, resource_name);

        if let Some(resource) = self.resources.get_mut(&key) {
            resource.touch();

            if let Some(data) = self.cache.get(&key) {
                return Some(data);
            }
        }

        None
    }

    /// 释放资源
    pub fn unload_resource(&mut self, resource_type: &str, resource_name: &str) -> bool {
        let key = format!("{}:{}", resource_type, resource_name);

        if let Some(mut resource) = self.resources.remove(&key) {
            if resource.remove_ref() {
                if let Some(data) = self.cache.remove(&key) {
                    self.current_cache_size -= data.len();
                    return true;
                }
            } else {
                self.resources.insert(key, resource);
            }
        }

        false
    }

    /// 清理未使用的资源
    pub fn cleanup_unused(&mut self) {
        let mut to_remove = Vec::new();

        for (key, resource) in &self.resources {
            if resource.ref_count == 0 {
                to_remove.push(key.clone());
            }
        }

        for key in to_remove {
            if let Some(resource) = self.resources.remove(&key) {
                if let Some(data) = self.cache.remove(&key) {
                    self.current_cache_size -= data.len();
                }
            }
        }
    }

    /// 驱逐最少使用的资源
    fn evict_lru_resources(&mut self, needed_space: usize) {
        let mut sorted_resources: Vec<_> = self.resources.iter().collect();
        sorted_resources.sort_by_key(|(_, resource)| resource.last_access);

        let mut freed_space = 0;
        let mut to_remove = Vec::new();

        for (key, _) in sorted_resources {
            if freed_space >= needed_space {
                break;
            }

            if let Some(data) = self.cache.get(key) {
                freed_space += data.len();
                to_remove.push(key.clone());
            }
        }

        for key in to_remove {
            if let Some(resource) = self.resources.remove(&key) {
                if let Some(data) = self.cache.remove(&key) {
                    self.current_cache_size -= data.len();
                }
            }
        }
    }

    /// 获取统计信息
    pub fn stats(&self) -> ResourceStats {
        ResourceStats {
            total_resources: self.resources.len(),
            cached_resources: self.cache.len(),
            cache_size_bytes: self.current_cache_size,
            max_cache_size_bytes: self.max_cache_size,
            cache_hit_rate: 0.0, // 这里应该计算实际的命中率
        }
    }
}

/// 资源统计信息
#[derive(Debug, Clone)]
pub struct ResourceStats {
    pub total_resources: usize,
    pub cached_resources: usize,
    pub cache_size_bytes: usize,
    pub max_cache_size_bytes: usize,
    pub cache_hit_rate: f32,
}

/// 场景节点类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneNodeType {
    /// 根节点
    Root,
    /// 实体节点
    Entity,
    /// 相机节点
    Camera,
    /// 光源节点
    Light,
    /// 组节点
    Group,
    /// 骨骼节点
    Bone,
}

/// 场景节点变换
#[derive(Debug, Clone)]
pub struct SceneNodeTransform {
    /// 位置
    pub position: crate::math::Vec3,
    /// 旋转
    pub rotation: crate::math::Quat,
    /// 缩放
    pub scale: crate::math::Vec3,
    /// 局部变换矩阵
    pub local_matrix: crate::math::Mat4,
    /// 世界变换矩阵
    pub world_matrix: crate::math::Mat4,
}

impl SceneNodeTransform {
    pub fn new() -> Self {
        Self {
            position: crate::math::Vec3::zero(),
            rotation: crate::math::Quat::identity(),
            scale: crate::math::Vec3::one(),
            local_matrix: crate::math::Mat4::identity(),
            world_matrix: crate::math::Mat4::identity(),
        }
    }

    /// 更新变换矩阵
    pub fn update_matrices(&mut self) {
        // 计算局部变换矩阵
        let translation = crate::math::Mat4::translate(self.position);
        let rotation = crate::math::Mat4::from_quaternion(self.rotation);
        let scale = crate::math::Mat4::scale(self.scale);

        self.local_matrix = translation * rotation * scale;
    }
}

impl Default for SceneNodeTransform {
    fn default() -> Self {
        Self::new()
    }
}

/// 场景节点
pub struct SceneNode {
    /// 节点ID
    pub id: u64,
    /// 节点名称
    pub name: String,
    /// 节点类型
    pub node_type: SceneNodeType,
    /// 父节点ID
    pub parent_id: Option<u64>,
    /// 子节点ID列表
    pub children: Vec<u64>,
    /// 节点变换
    pub transform: SceneNodeTransform,
    /// 是否活跃
    pub active: bool,
    /// 标签
    pub tags: Vec<String>,
    /// 自定义属性
    pub properties: HashMap<String, String>,
}

impl SceneNode {
    pub fn new(id: u64, name: String, node_type: SceneNodeType) -> Self {
        Self {
            id,
            name,
            node_type,
            parent_id: None,
            children: Vec::new(),
            transform: SceneNodeTransform::new(),
            active: true,
            tags: Vec::new(),
            properties: HashMap::new(),
        }
    }

    /// 添加标签
    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
        }
    }

    /// 移除标签
    pub fn remove_tag(&mut self, tag: &str) -> bool {
        if let Some(index) = self.tags.iter().position(|t| t == tag) {
            self.tags.remove(index);
            true
        } else {
            false
        }
    }

    /// 检查是否有指定标签
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.contains(&tag.to_string())
    }

    /// 设置属性
    pub fn set_property(&mut self, key: String, value: String) {
        self.properties.insert(key, value);
    }

    /// 获取属性
    pub fn get_property(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(|s| s.as_str())
    }
}

/// 场景图
pub struct SceneGraph {
    /// 根节点ID
    pub root_id: u64,
    /// 所有节点
    nodes: HashMap<u64, SceneNode>,
    /// 节点名称映射
    name_to_id: HashMap<String, u64>,
    /// 下一个可用ID
    next_id: u64,
}

impl SceneGraph {
    pub fn new() -> Self {
        let mut nodes = HashMap::new();
        let root_id = 0;

        let root_node = SceneNode::new(root_id, "Root".to_string(), SceneNodeType::Root);
        nodes.insert(root_id, root_node);
        let mut name_to_id = HashMap::new();
        name_to_id.insert("Root".to_string(), root_id);

        Self {
            root_id,
            nodes,
            name_to_id,
            next_id: 1,
        }
    }

    /// 创建新节点
    pub fn create_node(&mut self, name: String, node_type: SceneNodeType, parent_id: Option<u64>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let mut node = SceneNode::new(id, name.clone(), node_type);
        node.parent_id = parent_id;

        // 添加到父节点
        if let Some(parent_id) = parent_id {
            if let Some(parent) = self.nodes.get_mut(&parent_id) {
                parent.children.push(id);
            }
        }

        self.nodes.insert(id, node);
        self.name_to_id.insert(name, id);

        id
    }

    /// 获取节点
    pub fn get_node(&self, id: u64) -> Option<&SceneNode> {
        self.nodes.get(&id)
    }

    /// 获取可变节点引用
    pub fn get_node_mut(&mut self, id: u64) -> Option<&mut SceneNode> {
        self.nodes.get_mut(&id)
    }

    /// 根据名称获取节点
    pub fn get_node_by_name(&self, name: &str) -> Option<&SceneNode> {
        if let Some(id) = self.name_to_id.get(name) {
            self.get_node(*id)
        } else {
            None
        }
    }

    /// 移除节点
    pub fn remove_node(&mut self, id: u64) -> bool {
        if id == self.root_id {
            return false; // 不能移除根节点
        }

        // 递归移除所有子节点
        if let Some(node) = self.nodes.get(&id) {
            for child_id in &node.children.clone() {
                self.remove_node(*child_id);
            }
        }

        // 从父节点中移除
        if let Some(node) = self.nodes.get(&id) {
            if let Some(parent_id) = node.parent_id {
                if let Some(parent) = self.nodes.get_mut(&parent_id) {
                    parent.children.retain(|&child_id| child_id != id);
                }
            }
        }

        // 移除节点本身
        if let Some(node) = self.nodes.remove(&id) {
            self.name_to_id.remove(&node.name);
            true
        } else {
            false
        }
    }

    /// 更新世界变换
    pub fn update_world_transforms(&mut self) {
        self.update_node_transform(self.root_id);
    }

    /// 递归更新节点变换
    fn update_node_transform(&mut self, node_id: u64) {
        if let Some(node) = self.nodes.get_mut(&node_id) {
            // 更新局部变换矩阵
            node.transform.update_matrices();

            // 计算世界变换矩阵
            if let Some(parent_id) = node.parent_id {
                if let Some(parent) = self.nodes.get(&parent_id) {
                    node.transform.world_matrix = parent.transform.world_matrix * node.transform.local_matrix;
                }
            } else {
                node.transform.world_matrix = node.transform.local_matrix;
            }

            // 递归更新子节点
            for child_id in &node.children {
                self.update_node_transform(*child_id);
            }
        }
    }

    /// 获取节点数量
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 获取根节点
    pub fn root_node(&self) -> &SceneNode {
        self.nodes.get(&self.root_id).unwrap()
    }

    /// 遍历场景图
    pub fn traverse<F>(&self, mut callback: F)
    where
        F: FnMut(&SceneNode),
    {
        self.traverse_node(self.root_id, &mut callback);
    }

    /// 递归遍历节点
    fn traverse_node<F>(&self, node_id: u64, callback: &mut F)
    where
        F: FnMut(&SceneNode),
    {
        if let Some(node) = self.nodes.get(&node_id) {
            callback(node);

            for child_id in &node.children {
                self.traverse_node(*child_id, callback);
            }
        }
    }
}

impl Default for SceneGraph {
    fn default() -> Self {
        Self::new()
    }
}
