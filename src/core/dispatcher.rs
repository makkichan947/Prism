//! 系统调度器模块
//!
//! 提供ECS系统的调度和执行，参考Amethyst的Dispatcher系统

use crate::core::{Resources, World};
use crate::error::Error;
use std::collections::HashMap;
use std::any::TypeId;

/// 系统trait
pub trait System {
    /// 执行系统
    fn execute(&mut self, world: &mut World, resources: &mut Resources) -> SystemResult;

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

/// 系统调度器
pub struct Dispatcher {
    /// 系统集合
    systems: Vec<Box<dyn System>>,
    /// 系统执行顺序
    execution_order: Vec<usize>,
    /// 系统依赖图
    dependency_graph: HashMap<usize, Vec<usize>>,
}

impl Dispatcher {
    /// 创建新的调度器
    pub fn new() -> Self {
        Self {
            systems: Vec::new(),
            execution_order: Vec::new(),
            dependency_graph: HashMap::new(),
        }
    }

    /// 添加系统
    pub fn add_system(&mut self, system: Box<dyn System>) {
        let system_index = self.systems.len();
        self.systems.push(system);
        self.execution_order.push(system_index);
    }

    /// 构建执行顺序
    pub fn build(&mut self) -> Result<(), Error> {
        // 解析依赖关系
        self.build_dependency_graph();

        // 拓扑排序
        self.execution_order = self.topological_sort()?;

        Ok(())
    }

    /// 执行所有系统
    pub fn execute(&mut self, world: &mut World, resources: &mut Resources) {
        for &system_index in &self.execution_order {
            if let Some(system) = self.systems.get_mut(system_index) {
                match system.execute(world, resources) {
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

    /// 卸载调度器
    pub fn unload(&mut self, world: &mut World, resources: &mut Resources) -> Result<(), Error> {
        // 清理所有系统
        for system in &mut self.systems {
            // TODO: 执行系统清理逻辑
        }

        Ok(())
    }

    /// 构建依赖图
    fn build_dependency_graph(&mut self) {
        self.dependency_graph.clear();

        for (i, system) in self.systems.iter().enumerate() {
            let dependencies = system.dependencies();
            let mut deps = Vec::new();

            for dep_name in dependencies {
                // 查找依赖系统
                for (j, dep_system) in self.systems.iter().enumerate() {
                    if dep_system.name() == dep_name {
                        deps.push(j);
                        break;
                    }
                }
            }

            self.dependency_graph.insert(i, deps);
        }
    }

    /// 拓扑排序
    fn topological_sort(&self) -> Result<Vec<usize>, Error> {
        let mut in_degree = vec![0; self.systems.len()];
        let mut result = Vec::new();
        let mut queue: Vec<usize> = Vec::new();

        // 计算入度
        for deps in self.dependency_graph.values() {
            for &dep in deps {
                in_degree[dep] += 1;
            }
        }

        // 找到入度为0的节点
        for (i, &degree) in in_degree.iter().enumerate() {
            if degree == 0 {
                queue.push(i);
            }
        }

        while !queue.is_empty() {
            let current = queue.remove(0);
            result.push(current);

            // 减少相关节点的入度
            if let Some(deps) = self.dependency_graph.get(&current) {
                for &dep in deps {
                    in_degree[dep] -= 1;
                    if in_degree[dep] == 0 {
                        queue.push(dep);
                    }
                }
            }
        }

        if result.len() == self.systems.len() {
            Ok(result)
        } else {
            Err(Error::SystemError("检测到循环依赖".to_string()))
        }
    }
}

/// 系统调度器构建器
pub struct DispatcherBuilder {
    /// 系统集合
    systems: Vec<Box<dyn System>>,
    /// 系统名称映射
    system_names: HashMap<String, usize>,
}

impl DispatcherBuilder {
    /// 创建新的调度器构建器
    pub fn new() -> Self {
        Self {
            systems: Vec::new(),
            system_names: HashMap::new(),
        }
    }

    /// 添加系统
    pub fn add_system(mut self, system: Box<dyn System>) -> Self {
        let system_index = self.systems.len();
        let system_name = system.name().to_string();

        self.systems.push(system);
        self.system_names.insert(system_name, system_index);

        self
    }

    /// 添加系统（带依赖）
    pub fn add_system_with_dependencies(mut self, system: Box<dyn System>, dependencies: Vec<String>) -> Self {
        // TODO: 处理系统依赖
        self.systems.push(system);
        self
    }

    /// 构建调度器
    pub fn build(mut self, world: &mut World, resources: &mut Resources) -> Result<Dispatcher, Error> {
        let mut dispatcher = Dispatcher::new();

        // 添加所有系统
        for system in self.systems {
            dispatcher.add_system(system);
        }

        // 构建执行顺序
        dispatcher.build()?;

        Ok(dispatcher)
    }
}

impl Default for Dispatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for DispatcherBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// 常用的系统实现示例

/// 物理系统
pub struct PhysicsSystem;

impl System for PhysicsSystem {
    fn execute(&mut self, world: &mut World, resources: &mut Resources) -> SystemResult {
        // 更新物理模拟
        if let Some(physics_engine) = resources.get_mut::<crate::physics::PhysicsEngine>() {
            let delta_time = resources.get::<crate::core::Time>()
                .map(|t| t.delta_time().as_secs_f32())
                .unwrap_or(1.0 / 60.0);
            physics_engine.update(delta_time);
        }

        SystemResult::Success
    }

    fn name(&self) -> &str {
        "PhysicsSystem"
    }

    fn priority(&self) -> SystemPriority {
        SystemPriority::High
    }
}

/// 渲染系统
pub struct RenderSystem;

impl System for RenderSystem {
    fn execute(&mut self, world: &mut World, resources: &mut Resources) -> SystemResult {
        // 执行渲染
        if let Some(renderer) = resources.get_mut::<crate::rendering::Renderer>() {
            // TODO: 执行渲染逻辑
        }

        SystemResult::Success
    }

    fn name(&self) -> &str {
        "RenderSystem"
    }

    fn priority(&self) -> SystemPriority {
        SystemPriority::Highest
    }
}

/// 输入系统
pub struct InputSystem;

impl System for InputSystem {
    fn execute(&mut self, world: &mut World, resources: &mut Resources) -> SystemResult {
        // 处理输入
        if let Some(input_manager) = resources.get_mut::<crate::input::InputManager>() {
            let delta_time = resources.get::<crate::core::Time>()
                .map(|t| t.delta_time())
                .unwrap_or(std::time::Duration::from_secs_f32(1.0 / 60.0));
            input_manager.update(delta_time);
        }

        SystemResult::Success
    }

    fn name(&self) -> &str {
        "InputSystem"
    }

    fn priority(&self) -> SystemPriority {
        SystemPriority::Highest
    }
}

/// 音频系统
pub struct AudioSystem;

impl System for AudioSystem {
    fn execute(&mut self, world: &mut World, resources: &mut Resources) -> SystemResult {
        // 更新音频
        if let Some(audio_engine) = resources.get_mut::<crate::audio::AudioEngine>() {
            let delta_time = resources.get::<crate::core::Time>()
                .map(|t| t.delta_time().as_secs_f32())
                .unwrap_or(1.0 / 60.0);
            audio_engine.update(delta_time);
        }

        SystemResult::Success
    }

    fn name(&self) -> &str {
        "AudioSystem"
    }

    fn priority(&self) -> SystemPriority {
        SystemPriority::Normal
    }
}

/// 变换系统
pub struct TransformSystem;

impl System for TransformSystem {
    fn execute(&mut self, world: &mut World, resources: &mut Resources) -> SystemResult {
        // 更新变换
        // TODO: 实现变换更新逻辑

        SystemResult::Success
    }

    fn name(&self) -> &str {
        "TransformSystem"
    }

    fn priority(&self) -> SystemPriority {
        SystemPriority::High
    }
}

/// 动画系统
pub struct AnimationSystem;

impl System for AnimationSystem {
    fn execute(&mut self, world: &mut World, resources: &mut Resources) -> SystemResult {
        // 更新动画
        let delta_time = resources.get::<crate::core::Time>()
            .map(|t| t.delta_time().as_secs_f32())
            .unwrap_or(1.0 / 60.0);

        // TODO: 实现动画更新逻辑

        SystemResult::Success
    }

    fn name(&self) -> &str {
        "AnimationSystem"
    }

    fn priority(&self) -> SystemPriority {
        SystemPriority::Normal
    }
}

/// 碰撞检测系统
pub struct CollisionSystem;

impl System for CollisionSystem {
    fn execute(&mut self, world: &mut World, resources: &mut Resources) -> SystemResult {
        // 检测碰撞
        // TODO: 实现碰撞检测逻辑

        SystemResult::Success
    }

    fn name(&self) -> &str {
        "CollisionSystem"
    }

    fn priority(&self) -> SystemPriority {
        SystemPriority::High
    }

    fn dependencies(&self) -> Vec<&str> {
        vec!["TransformSystem"]
    }
}

/// 清理系统
pub struct CleanupSystem;

impl System for CleanupSystem {
    fn execute(&mut self, world: &mut World, resources: &mut Resources) -> SystemResult {
        // 清理过期对象
        // TODO: 实现清理逻辑

        SystemResult::Success
    }

    fn name(&self) -> &str {
        "CleanupSystem"
    }

    fn priority(&self) -> SystemPriority {
        SystemPriority::Lowest
    }
}