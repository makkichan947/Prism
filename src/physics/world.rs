//! 物理世界实现
//!
//! 基于rapier的物理模拟系统

use super::{PhysicsConfig, PhysicsError, RigidBody, Collider};
use crate::math::{Vec3, Quat, Isometry3};

use rapier3d::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

/// 物理世界配置
#[derive(Debug, Clone)]
pub struct PhysicsWorldConfig {
    /// 重力加速度
    pub gravity: Vec3,
    /// 物理时间步长
    pub time_step: Duration,
    /// 最大速度
    pub max_velocity: f32,
    /// 最大角速度
    pub max_angular_velocity: f32,
    /// 睡眠阈值线速度
    pub sleep_linear_threshold: f32,
    /// 睡眠阈值角速度
    pub sleep_angular_threshold: f32,
}

impl Default for PhysicsWorldConfig {
    fn default() -> Self {
        Self {
            gravity: Vec3::new(0.0, -9.81, 0.0),
            time_step: Duration::from_secs_f64(1.0 / 60.0),
            max_velocity: 100.0,
            max_angular_velocity: 100.0,
            sleep_linear_threshold: 0.1,
            sleep_angular_threshold: 0.1,
        }
    }
}

/// 物理世界
pub struct PhysicsWorld {
    /// Rapier物理管道
    pipeline: PhysicsPipeline,
    /// 重力
    gravity: Vector<f32>,
    /// 积分参数
    integration_parameters: IntegrationParameters,
    /// 岛管理器
    island_manager: IslandManager,
    /// 碰撞体集合
    broad_phase: BroadPhase,
    /// 窄相碰撞检测
    narrow_phase: NarrowPhase,
    /// 刚体集合
    rigid_body_set: RigidBodySet,
    /// 碰撞体集合
    collider_set: ColliderSet,
    /// 关节集合
    joint_set: JointSet,
    /// CCD求解器
    ccd_solver: CCDSolver,
    /// 刚体映射（游戏实体ID -> Rapier刚体句柄）
    rigid_body_handles: HashMap<u64, RigidBodyHandle>,
    /// 碰撞体映射（游戏实体ID -> Rapier碰撞体句柄）
    collider_handles: HashMap<u64, ColliderHandle>,
    /// 配置
    config: PhysicsWorldConfig,
}

impl PhysicsWorld {
    /// 创建新的物理世界
    pub async fn new(config: PhysicsConfig) -> Result<Self, PhysicsError> {
        let gravity = Vector::new(config.gravity.x, config.gravity.y, config.gravity.z);
        let mut integration_parameters = IntegrationParameters::default();
        integration_parameters.dt = 1.0 / 60.0; // 60 FPS

        Ok(Self {
            pipeline: PhysicsPipeline::new(),
            gravity,
            integration_parameters,
            island_manager: IslandManager::new(),
            broad_phase: BroadPhase::new(),
            narrow_phase: NarrowPhase::new(),
            rigid_body_set: RigidBodySet::new(),
            collider_set: ColliderSet::new(),
            joint_set: JointSet::new(),
            ccd_solver: CCDSolver::new(),
            rigid_body_handles: HashMap::new(),
            collider_handles: HashMap::new(),
            config: PhysicsWorldConfig::default(),
        })
    }

    /// 初始化物理世界
    pub async fn initialize(&mut self) -> Result<(), PhysicsError> {
        // 设置重力
        self.integration_parameters.gravity = self.gravity;

        // 设置睡眠阈值
        self.integration_parameters.sleep_threshold = self.config.sleep_linear_threshold;

        Ok(())
    }

    /// 更新物理模拟
    pub fn update(&mut self, delta_time: Duration) {
        // 转换时间步长
        let dt = delta_time.as_secs_f32();

        // 执行物理模拟步进
        self.pipeline.step(
            &self.gravity,
            &self.integration_parameters,
            &mut self.island_manager,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.rigid_body_set,
            &mut self.collider_set,
            &mut self.joint_set,
            &mut self.ccd_solver,
            &(),
            &(),
        );

        // 更新游戏对象的物理状态
        self.sync_rigid_bodies();
    }

    /// 添加刚体到物理世界
    pub fn add_rigid_body(&mut self, entity_id: u64, mut rigid_body: RigidBody) -> Result<RigidBodyHandle, PhysicsError> {
        // 转换游戏刚体到Rapier刚体
        let rapier_rigid_body = self.create_rapier_rigid_body(&rigid_body)?;

        // 插入到物理世界
        let handle = self.rigid_body_set.insert(rapier_rigid_body);

        // 记录映射关系
        self.rigid_body_handles.insert(entity_id, handle);

        // 更新刚体句柄
        rigid_body.handle = Some(handle);

        Ok(handle)
    }

    /// 添加碰撞体到物理世界
    pub fn add_collider(&mut self, entity_id: u64, collider: Collider, rigid_body_handle: RigidBodyHandle) -> Result<ColliderHandle, PhysicsError> {
        // 转换游戏碰撞体到Rapier碰撞体
        let rapier_collider = self.create_rapier_collider(&collider)?;

        // 插入到物理世界
        let handle = self.collider_set.insert_with_parent(rapier_collider, rigid_body_handle, &mut self.rigid_body_set);

        // 记录映射关系
        self.collider_handles.insert(entity_id, handle);

        Ok(handle)
    }

    /// 获取刚体
    pub fn get_rigid_body(&self, entity_id: u64) -> Option<&RigidBody> {
        if let Some(handle) = self.rigid_body_handles.get(&entity_id) {
            if let Some(rigid_body) = self.rigid_body_set.get(*handle) {
                // 这里需要转换回游戏刚体格式
                // 暂时返回None作为占位符
                None
            } else {
                None
            }
        } else {
            None
        }
    }

    /// 获取碰撞体
    pub fn get_collider(&self, entity_id: u64) -> Option<&Collider> {
        if let Some(handle) = self.collider_handles.get(&entity_id) {
            if let Some(collider) = self.collider_set.get(*handle) {
                // 这里需要转换回游戏碰撞体格式
                // 暂时返回None作为占位符
                None
            } else {
                None
            }
        } else {
            None
        }
    }

    /// 移除刚体
    pub fn remove_rigid_body(&mut self, entity_id: u64) -> bool {
        if let Some(handle) = self.rigid_body_handles.remove(&entity_id) {
            self.rigid_body_set.remove(handle, &mut self.island_manager, &mut self.collider_set, &mut self.joint_set);
            true
        } else {
            false
        }
    }

    /// 移除碰撞体
    pub fn remove_collider(&mut self, entity_id: u64) -> bool {
        if let Some(handle) = self.collider_handles.remove(&entity_id) {
            self.collider_set.remove(handle, &mut self.island_manager, &mut self.rigid_body_set, false);
            true
        } else {
            false
        }
    }

    /// 执行射线投射
    pub fn raycast(&self, origin: Vec3, direction: Vec3, max_distance: f32) -> Option<RaycastHit> {
        let ray = Ray::new(Point::new(origin.x, origin.y, origin.z), Vector::new(direction.x, direction.y, direction.z));

        if let Some((handle, intersection)) = self.query_pipeline.cast_ray(
            &self.rigid_body_set,
            &self.collider_set,
            &ray,
            max_distance,
            true,
            InteractionGroups::all(),
            None,
        ) {
            Some(RaycastHit {
                entity_id: self.get_entity_id_from_collider_handle(handle)?,
                point: Vec3::new(intersection.point.x, intersection.point.y, intersection.point.z),
                normal: Vec3::new(intersection.normal.x, intersection.normal.y, intersection.normal.z),
                distance: intersection.toi,
            })
        } else {
            None
        }
    }

    /// 执行形状投射
    pub fn shape_cast(&self, shape: &Collider, origin: Vec3, direction: Vec3, max_distance: f32) -> Option<ShapeCastHit> {
        // 转换形状和参数
        let shape_pos = Isometry::new(Vector::new(origin.x, origin.y, origin.z), Vector::zeros());
        let shape_vel = Vector::new(direction.x, direction.y, direction.z) * max_distance;

        // 执行形状投射
        if let Some((handle, hit)) = self.query_pipeline.cast_shape(
            &self.rigid_body_set,
            &self.collider_set,
            &shape_pos,
            &shape_vel,
            shape,
            max_distance,
            true,
            InteractionGroups::all(),
            None,
        ) {
            Some(ShapeCastHit {
                entity_id: self.get_entity_id_from_collider_handle(handle)?,
                point: Vec3::new(hit.point1.x, hit.point1.y, hit.point1.z),
                normal: Vec3::new(hit.normal1.x, hit.normal1.y, hit.normal1.z),
                distance: hit.toi,
            })
        } else {
            None
        }
    }

    /// 获取重叠的碰撞体
    pub fn overlapping_colliders(&self, collider: &Collider) -> Vec<u64> {
        let mut overlapping = Vec::new();

        // 这里需要实现重叠检测逻辑
        // 暂时返回空向量作为占位符

        overlapping
    }

    /// 创建Rapier刚体
    fn create_rapier_rigid_body(&self, game_rigid_body: &RigidBody) -> Result<RigidBody, PhysicsError> {
        let mut rigid_body = RigidBodyBuilder::new(game_rigid_body.body_type.into())
            .position(game_rigid_body.position.into())
            .linvel(game_rigid_body.linear_velocity.into())
            .angvel(game_rigid_body.angular_velocity.into())
            .build();

        // 设置物理属性
        rigid_body.set_mass(game_rigid_body.mass, true);
        rigid_body.set_linear_damping(game_rigid_body.linear_damping);
        rigid_body.set_angular_damping(game_rigid_body.angular_damping);

        Ok(rigid_body)
    }

    /// 创建Rapier碰撞体
    fn create_rapier_collider(&self, game_collider: &Collider) -> Result<Collider, PhysicsError> {
        let mut collider_builder = ColliderBuilder::new(game_collider.shape.into())
            .position(game_collider.position.into());

        // 设置碰撞体属性
        if let Some(friction) = game_collider.friction {
            collider_builder = collider_builder.friction(friction);
        }

        if let Some(restitution) = game_collider.restitution {
            collider_builder = collider_builder.restitution(restitution);
        }

        if let Some(density) = game_collider.density {
            collider_builder = collider_builder.density(density);
        }

        Ok(collider_builder.build())
    }

    /// 同步刚体状态到游戏对象
    fn sync_rigid_bodies(&mut self) {
        // 遍历所有刚体，同步状态到游戏对象
        for (entity_id, handle) in &self.rigid_body_handles.clone() {
            if let Some(rigid_body) = self.rigid_body_set.get(*handle) {
                // 这里应该同步物理状态到游戏对象
                // 暂时作为占位符
            }
        }
    }

    /// 从碰撞体句柄获取实体ID
    fn get_entity_id_from_collider_handle(&self, handle: ColliderHandle) -> Option<u64> {
        for (entity_id, collider_handle) in &self.collider_handles {
            if *collider_handle == handle {
                return Some(*entity_id);
            }
        }
        None
    }

    /// 获取刚体数量
    pub fn rigid_body_count(&self) -> usize {
        self.rigid_body_set.len()
    }

    /// 获取碰撞体数量
    pub fn collider_count(&self) -> usize {
        self.collider_set.len()
    }

    /// 获取关节数量
    pub fn joint_count(&self) -> usize {
        self.joint_set.len()
    }

    /// 设置重力
    pub fn set_gravity(&mut self, gravity: Vec3) {
        self.gravity = Vector::new(gravity.x, gravity.y, gravity.z);
        self.integration_parameters.gravity = self.gravity;
    }

    /// 获取重力
    pub fn gravity(&self) -> Vec3 {
        Vec3::new(self.gravity.x, self.gravity.y, self.gravity.z)
    }

    /// 设置时间步长
    pub fn set_time_step(&mut self, time_step: Duration) {
        self.integration_parameters.dt = time_step.as_secs_f32();
    }

    /// 获取时间步长
    pub fn time_step(&self) -> Duration {
        Duration::from_secs_f32(self.integration_parameters.dt)
    }

    /// 关闭物理世界
    pub async fn shutdown(&mut self) -> Result<(), PhysicsError> {
        // 清理所有物理对象
        self.rigid_body_handles.clear();
        self.collider_handles.clear();
        self.rigid_body_set.clear();
        self.collider_set.clear();
        self.joint_set.clear();

        Ok(())
    }
}

/// 射线投射命中结果
#[derive(Debug, Clone)]
pub struct RaycastHit {
    /// 命中的实体ID
    pub entity_id: u64,
    /// 命中点
    pub point: Vec3,
    /// 命中法线
    pub normal: Vec3,
    /// 命中距离
    pub distance: f32,
}

/// 形状投射命中结果
#[derive(Debug, Clone)]
pub struct ShapeCastHit {
    /// 命中的实体ID
    pub entity_id: u64,
    /// 命中点
    pub point: Vec3,
    /// 命中法线
    pub normal: Vec3,
    /// 命中距离
    pub distance: f32,
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        // 这是一个异步函数，不能用Default trait
        unimplemented!("Use PhysicsWorld::new() instead")
    }
}
