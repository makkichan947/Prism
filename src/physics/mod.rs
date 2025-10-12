//! 物理模拟模块
//!
//! 提供完整的物理模拟功能，包括刚体动力学、碰撞检测、关节系统等

pub mod world;
pub mod body;
pub mod collider;
pub mod joint;
pub mod material;
pub mod query;

// 重新导出主要类型
pub use world::{PhysicsWorld, RigidBody, Collider, Joint, CollisionShape, RigidBodyType, JointType, PhysicsQueryResult, RaycastQuery, CollisionEvent, CollisionEventType, ForceMode, PhysicsStats};
pub use body::PhysicsBody;
pub use collider::PhysicsCollider;
pub use joint::PhysicsJoint;
pub use material::{PhysicsMaterial, MaterialProperties};
pub use query::{PhysicsQuery, RaycastResult, OverlapResult};

use crate::math::{Vec3, Quat};
use std::collections::HashMap;

/// 物理引擎主管理器
pub struct PhysicsEngine {
    /// 物理世界集合
    worlds: HashMap<String, PhysicsWorld>,
    /// 当前活跃世界
    active_world: Option<String>,
    /// 全局物理设置
    global_settings: PhysicsSettings,
    /// 性能统计
    stats: PhysicsStats,
}

/// 全局物理设置
#[derive(Debug, Clone)]
pub struct PhysicsSettings {
    /// 默认重力
    pub default_gravity: Vec3,
    /// 默认时间步长
    pub default_time_step: f32,
    /// 最大线速度
    pub max_linear_velocity: f32,
    /// 最大角速度
    pub max_angular_velocity: f32,
    /// 迭代次数
    pub iterations: u32,
    /// 启用多线程
    pub multithreaded: bool,
    /// CCD启用
    pub ccd_enabled: bool,
    /// 睡眠阈值
    pub sleep_threshold: f32,
}

impl PhysicsEngine {
    /// 创建新的物理引擎
    pub fn new() -> Self {
        Self {
            worlds: HashMap::new(),
            active_world: None,
            global_settings: PhysicsSettings::default(),
            stats: PhysicsStats::default(),
        }
    }

    /// 创建物理世界
    pub fn create_world(&mut self, name: String) -> String {
        let world_id = uuid::Uuid::new_v4().to_string();
        let mut world = PhysicsWorld::new();
        world.set_gravity(self.global_settings.default_gravity);

        self.worlds.insert(world_id.clone(), world);

        if self.active_world.is_none() {
            self.active_world = Some(world_id.clone());
        }

        log::info!("创建物理世界: {}", world_id);
        world_id
    }

    /// 获取物理世界
    pub fn get_world(&self, world_id: &str) -> Option<&PhysicsWorld> {
        self.worlds.get(world_id)
    }

    /// 获取物理世界（可变引用）
    pub fn get_world_mut(&mut self, world_id: &str) -> Option<&mut PhysicsWorld> {
        self.worlds.get_mut(world_id)
    }

    /// 获取活跃世界
    pub fn get_active_world(&self) -> Option<&PhysicsWorld> {
        if let Some(ref world_id) = self.active_world {
            self.worlds.get(world_id)
        } else {
            None
        }
    }

    /// 获取活跃世界（可变引用）
    pub fn get_active_world_mut(&mut self) -> Option<&mut PhysicsWorld> {
        if let Some(ref world_id) = self.active_world {
            self.worlds.get_mut(world_id)
        } else {
            None
        }
    }

    /// 设置活跃世界
    pub fn set_active_world(&mut self, world_id: String) {
        if self.worlds.contains_key(&world_id) {
            self.active_world = Some(world_id);
            log::info!("设置活跃物理世界");
        } else {
            log::warn!("物理世界不存在: {}", world_id);
        }
    }

    /// 更新所有物理世界
    pub fn update(&mut self, delta_time: f32) {
        for world in self.worlds.values_mut() {
            world.step();
        }

        // 更新统计信息
        self.update_stats();
    }

    /// 更新统计信息
    fn update_stats(&mut self) {
        let mut total_stats = PhysicsStats::default();

        for world in self.worlds.values() {
            let world_stats = world.get_stats();
            total_stats.rigid_body_count += world_stats.rigid_body_count;
            total_stats.collider_count += world_stats.collider_count;
            total_stats.joint_count += world_stats.joint_count;
            total_stats.material_count += world_stats.material_count;
            total_stats.active_contacts += world_stats.active_contacts;
            total_stats.active_joints += world_stats.active_joints;
        }

        self.stats = total_stats;
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> &PhysicsStats {
        &self.stats
    }

    /// 射线投射（在活跃世界中）
    pub fn raycast(&self, query: &RaycastQuery) -> Vec<PhysicsQueryResult> {
        if let Some(world) = self.get_active_world() {
            world.raycast(query)
        } else {
            Vec::new()
        }
    }

    /// 创建刚体（在活跃世界中）
    pub fn create_rigid_body(&mut self, body_type: RigidBodyType, position: Vec3, rotation: Quat) -> Option<String> {
        if let Some(world) = self.get_active_world_mut() {
            Some(world.create_rigid_body(body_type, position, rotation))
        } else {
            None
        }
    }

    /// 创建碰撞体（在活跃世界中）
    pub fn create_collider(&mut self, shape: CollisionShape, rigid_body_id: &str) -> Option<String> {
        if let Some(world) = self.get_active_world_mut() {
            world.create_collider(shape, rigid_body_id)
        } else {
            None
        }
    }

    /// 创建关节（在活跃世界中）
    pub fn create_joint(&mut self, joint_type: JointType, body_a: &str, body_b: &str,
                       anchor_a: Vec3, anchor_b: Vec3) -> Option<String> {
        if let Some(world) = self.get_active_world_mut() {
            world.create_joint(joint_type, body_a, body_b, anchor_a, anchor_b)
        } else {
            None
        }
    }
}

impl Default for PhysicsSettings {
    fn default() -> Self {
        Self {
            default_gravity: Vec3::new(0.0, -9.81, 0.0),
            default_time_step: 1.0 / 60.0,
            max_linear_velocity: 100.0,
            max_angular_velocity: 50.0,
            iterations: 4,
            multithreaded: true,
            ccd_enabled: false,
            sleep_threshold: 0.01,
        }
    }
}

impl Default for PhysicsStats {
    fn default() -> Self {
        Self {
            rigid_body_count: 0,
            collider_count: 0,
            joint_count: 0,
            material_count: 0,
            active_contacts: 0,
            active_joints: 0,
        }
    }
}
