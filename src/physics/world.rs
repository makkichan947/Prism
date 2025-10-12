//! 物理世界模块
//!
//! 提供完整的物理模拟世界，包括刚体、碰撞检测、关节系统等

use crate::math::{Vec2, Vec3, Quat, Mat4};
use rapier3d::prelude::*;
use std::collections::HashMap;

/// 物理世界
pub struct PhysicsWorld {
    /// Rapier物理世界
    rapier_world: World,
    /// 刚体映射
    rigid_bodies: HashMap<String, RigidBodyHandle>,
    /// 碰撞器映射
    colliders: HashMap<String, ColliderHandle>,
    /// 关节映射
    joints: HashMap<String, ImpulseJointHandle>,
    /// 物理材质
    materials: HashMap<String, PhysicsMaterial>,
    /// 重力设置
    gravity: Vec3,
    /// 时间步长
    time_step: f32,
}

/// 物理材质
#[derive(Debug, Clone)]
pub struct PhysicsMaterial {
    /// 材质ID
    pub id: String,
    /// 材质名称
    pub name: String,
    /// 摩擦系数
    pub friction: f32,
    /// 弹性系数
    pub restitution: f32,
    /// 密度
    pub density: f32,
}

/// 刚体组件
#[derive(Debug, Clone)]
pub struct RigidBody {
    /// 刚体句柄
    pub handle: Option<RigidBodyHandle>,
    /// 刚体类型
    pub body_type: RigidBodyType,
    /// 质量
    pub mass: f32,
    /// 线速度
    pub linear_velocity: Vec3,
    /// 角速度
    pub angular_velocity: Vec3,
    /// 位置
    pub position: Vec3,
    /// 旋转
    pub rotation: Quat,
    /// 是否启用重力
    pub gravity_enabled: bool,
    /// 是否启用碰撞
    pub collision_enabled: bool,
    /// 物理材质ID
    pub material_id: Option<String>,
}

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

/// 碰撞体组件
#[derive(Debug, Clone)]
pub struct Collider {
    /// 碰撞体句柄
    pub handle: Option<ColliderHandle>,
    /// 碰撞形状
    pub shape: CollisionShape,
    /// 是否触发器
    pub is_trigger: bool,
    /// 摩擦系数
    pub friction: f32,
    /// 弹性系数
    pub restitution: f32,
    /// 碰撞检测模式
    pub collision_detection: CollisionDetectionMode,
}

/// 碰撞形状
#[derive(Debug, Clone)]
pub enum CollisionShape {
    /// 球体
    Sphere { radius: f32 },
    /// 立方体
    Box { half_extents: Vec3 },
    /// 胶囊体
    Capsule { radius: f32, height: f32 },
    /// 圆柱体
    Cylinder { radius: f32, height: f32 },
    /// 平面
    Plane { normal: Vec3 },
    /// 凸包
    ConvexHull { points: Vec<Vec3> },
    /// 三角网格
    TriMesh { vertices: Vec<Vec3>, indices: Vec<[u32; 3]> },
    /// 复合形状
    Compound { shapes: Vec<(Vec3, Quat, CollisionShape)> },
}

/// 碰撞检测模式
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollisionDetectionMode {
    /// 离散碰撞检测
    Discrete,
    /// 连续碰撞检测
    Continuous,
    /// 投机性连续碰撞检测
    Speculative,
}

/// 关节组件
#[derive(Debug, Clone)]
pub struct Joint {
    /// 关节句柄
    pub handle: Option<ImpulseJointHandle>,
    /// 关节类型
    pub joint_type: JointType,
    /// 连接的实体A
    pub entity_a: String,
    /// 连接的实体B
    pub entity_b: String,
    /// 本地锚点A
    pub local_anchor_a: Vec3,
    /// 本地锚点B
    pub local_anchor_b: Vec3,
    /// 本地轴A
    pub local_axis_a: Vec3,
    /// 本地轴B
    pub local_axis_b: Vec3,
}

/// 关节类型
#[derive(Debug, Clone)]
pub enum JointType {
    /// 球关节
    Spherical,
    /// 铰链关节
    Revolute,
    /// 固定关节
    Fixed,
    /// 棱柱关节
    Prismatic,
    /// 距离关节
    Distance,
    /// 焊接关节
    Weld,
    /// 通用关节
    Generic,
}

/// 物理查询结果
#[derive(Debug, Clone)]
pub struct PhysicsQueryResult {
    /// 是否命中
    pub hit: bool,
    /// 命中点
    pub hit_point: Vec3,
    /// 命中法线
    pub hit_normal: Vec3,
    /// 命中距离
    pub hit_distance: f32,
    /// 命中的碰撞体
    pub hit_collider: Option<String>,
}

/// 射线投射查询
#[derive(Debug, Clone)]
pub struct RaycastQuery {
    /// 射线起点
    pub origin: Vec3,
    /// 射线方向
    pub direction: Vec3,
    /// 射线长度
    pub max_distance: f32,
    /// 碰撞组
    pub collision_groups: InteractionGroups,
}

/// 碰撞事件
#[derive(Debug, Clone)]
pub struct CollisionEvent {
    /// 碰撞类型
    pub event_type: CollisionEventType,
    /// 碰撞体A
    pub collider_a: String,
    /// 碰撞体B
    pub collider_b: String,
    /// 接触点
    pub contact_points: Vec<Vec3>,
    /// 接触法线
    pub contact_normals: Vec<Vec3>,
    /// 碰撞冲量
    pub impulse: f32,
}

/// 碰撞事件类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollisionEventType {
    /// 开始碰撞
    Started,
    /// 持续碰撞
    Ongoing,
    /// 结束碰撞
    Stopped,
}

impl PhysicsWorld {
    /// 创建新的物理世界
    pub fn new() -> Self {
        let mut rapier_world = World::new();
        rapier_world.gravity = vector![0.0, -9.81, 0.0];

        Self {
            rapier_world,
            rigid_bodies: HashMap::new(),
            colliders: HashMap::new(),
            joints: HashMap::new(),
            materials: HashMap::new(),
            gravity: Vec3::new(0.0, -9.81, 0.0),
            time_step: 1.0 / 60.0,
        }
    }

    /// 设置重力
    pub fn set_gravity(&mut self, gravity: Vec3) {
        self.gravity = gravity;
        self.rapier_world.gravity = gravity.to_na_vector();
    }

    /// 创建物理材质
    pub fn create_material(&mut self, name: String, friction: f32, restitution: f32, density: f32) -> String {
        let material_id = uuid::Uuid::new_v4().to_string();
        let material = PhysicsMaterial {
            id: material_id.clone(),
            name,
            friction,
            restitution,
            density,
        };

        self.materials.insert(material_id.clone(), material);
        log::info!("创建物理材质: {}", material_id);
        material_id
    }

    /// 创建刚体
    pub fn create_rigid_body(&mut self, body_type: RigidBodyType, position: Vec3, rotation: Quat) -> String {
        let body_id = uuid::Uuid::new_v4().to_string();

        let rapier_body_type = match body_type {
            RigidBodyType::Dynamic => RigidBodyType::Dynamic,
            RigidBodyType::Static => RigidBodyType::Static,
            RigidBodyType::Kinematic => RigidBodyType::Kinematic,
        };

        let rigid_body = RigidBodyBuilder::new(rapier_body_type)
            .position(Isometry::from_parts(
                position.to_na_vector().into(),
                rotation.to_na_quaternion(),
            ))
            .build();

        let handle = self.rapier_world.bodies.insert(rigid_body);
        self.rigid_bodies.insert(body_id.clone(), handle);

        log::info!("创建刚体: {} ({:?})", body_id, body_type);
        body_id
    }

    /// 创建碰撞体
    pub fn create_collider(&mut self, shape: CollisionShape, rigid_body_id: &str) -> Option<String> {
        let collider_id = uuid::Uuid::new_v4().to_string();

        if let Some(body_handle) = self.rigid_bodies.get(rigid_body_id) {
            let rapier_shape = self.convert_to_rapier_shape(&shape)?;

            let mut collider_builder = ColliderBuilder::new(rapier_shape)
                .sensor(shape.is_trigger());

            let handle = self.rapier_world.colliders.insert_with_parent(
                *body_handle,
                collider_builder,
                &mut self.rapier_world.bodies,
            );

            self.colliders.insert(collider_id.clone(), handle);
            log::info!("创建碰撞体: {} (附加到刚体: {})", collider_id, rigid_body_id);
            Some(collider_id)
        } else {
            log::warn!("未找到刚体: {}", rigid_body_id);
            None
        }
    }

    /// 创建关节
    pub fn create_joint(&mut self, joint_type: JointType, body_a: &str, body_b: &str,
                       anchor_a: Vec3, anchor_b: Vec3) -> Option<String> {
        let joint_id = uuid::Uuid::new_v4().to_string();

        if let (Some(handle_a), Some(handle_b)) = (
            self.rigid_bodies.get(body_a),
            self.rigid_bodies.get(body_b)
        ) {
            let rapier_joint = match joint_type {
                JointType::Spherical => {
                    SphericalJointBuilder::new()
                        .local_anchor1(anchor_a.to_na_vector())
                        .local_anchor2(anchor_b.to_na_vector())
                }
                JointType::Revolute => {
                    RevoluteJointBuilder::new()
                        .local_anchor1(anchor_a.to_na_vector())
                        .local_anchor2(anchor_b.to_na_vector())
                        .local_axis1(vector![0.0, 0.0, 1.0])
                        .local_axis2(vector![0.0, 0.0, 1.0])
                }
                JointType::Fixed => {
                    FixedJointBuilder::new()
                        .local_anchor1(anchor_a.to_na_vector())
                        .local_anchor2(anchor_b.to_na_vector())
                }
                JointType::Prismatic => {
                    PrismaticJointBuilder::new()
                        .local_anchor1(anchor_a.to_na_vector())
                        .local_anchor2(anchor_b.to_na_vector())
                        .local_axis1(vector![1.0, 0.0, 0.0])
                        .local_axis2(vector![1.0, 0.0, 0.0])
                }
                _ => return None, // 不支持的关节类型
            };

            let handle = self.rapier_world.impulse_joints.insert(
                *handle_a,
                *handle_b,
                rapier_joint,
                true,
            );

            self.joints.insert(joint_id.clone(), handle);
            log::info!("创建关节: {} ({:?})", joint_id, joint_type);
            Some(joint_id)
        } else {
            log::warn!("未找到关节连接的刚体: {} 或 {}", body_a, body_b);
            None
        }
    }

    /// 射线投射
    pub fn raycast(&self, query: &RaycastQuery) -> Vec<PhysicsQueryResult> {
        let ray = Ray::new(query.origin.to_na_point(), query.direction.to_na_vector());
        let max_toi = query.max_distance;
        let solid = true;
        let groups = query.collision_groups;

        let mut results = Vec::new();

        self.rapier_world.intersections_with_ray(
            &self.rapier_world.bodies,
            &self.rapier_world.colliders,
            &ray,
            max_toi,
            solid,
            groups,
            |handle, intersection| {
                results.push(PhysicsQueryResult {
                    hit: true,
                    hit_point: intersection.point.coords.to_prism_vec3(),
                    hit_normal: intersection.normal.to_prism_vec3(),
                    hit_distance: intersection.toi,
                    hit_collider: self.colliders.iter()
                        .find(|(_, h)| **h == handle)
                        .map(|(id, _)| id.clone()),
                });
                true // 继续检测
            },
        );

        results
    }

    /// 更新物理模拟
    pub fn step(&mut self) {
        self.rapier_world.integration_parameters.dt = self.time_step;
        self.rapier_world.step();
    }

    /// 获取刚体变换
    pub fn get_rigid_body_transform(&self, body_id: &str) -> Option<(Vec3, Quat)> {
        if let Some(handle) = self.rigid_bodies.get(body_id) {
            if let Some(body) = self.rapier_world.bodies.get(*handle) {
                let position = body.position().translation.to_prism_vec3();
                let rotation = body.position().rotation.to_prism_quat();
                Some((position, rotation))
            } else {
                None
            }
        } else {
            None
        }
    }

    /// 设置刚体位置
    pub fn set_rigid_body_position(&mut self, body_id: &str, position: Vec3, rotation: Quat) {
        if let Some(handle) = self.rigid_bodies.get(body_id) {
            if let Some(body) = self.rapier_world.bodies.get_mut(*handle) {
                body.set_position(Isometry::from_parts(
                    position.to_na_vector().into(),
                    rotation.to_na_quaternion(),
                ), true);
            }
        }
    }

    /// 设置刚体速度
    pub fn set_rigid_body_velocity(&mut self, body_id: &str, linear_velocity: Vec3, angular_velocity: Vec3) {
        if let Some(handle) = self.rigid_bodies.get(body_id) {
            if let Some(body) = self.rapier_world.bodies.get_mut(*handle) {
                body.set_linvel(linear_velocity.to_na_vector(), true);
                body.set_angvel(angular_velocity.to_na_vector(), true);
            }
        }
    }

    /// 对刚体施加力
    pub fn add_force(&mut self, body_id: &str, force: Vec3, force_mode: ForceMode) {
        if let Some(handle) = self.rigid_bodies.get(body_id) {
            if let Some(body) = self.rapier_world.bodies.get_mut(*handle) {
                match force_mode {
                    ForceMode::Force => {
                        body.add_force(force.to_na_vector(), true);
                    }
                    ForceMode::Impulse => {
                        body.apply_impulse(force.to_na_vector(), true);
                    }
                    ForceMode::Acceleration => {
                        body.add_force(force.to_na_vector() * body.mass(), true);
                    }
                    ForceMode::VelocityChange => {
                        body.set_linvel(body.linvel() + force.to_na_vector(), true);
                    }
                }
            }
        }
    }

    /// 对刚体施加扭矩
    pub fn add_torque(&mut self, body_id: &str, torque: Vec3, force_mode: ForceMode) {
        if let Some(handle) = self.rigid_bodies.get(body_id) {
            if let Some(body) = self.rapier_world.bodies.get_mut(*handle) {
                match force_mode {
                    ForceMode::Force => {
                        body.add_torque(torque.to_na_vector(), true);
                    }
                    ForceMode::Impulse => {
                        body.apply_torque_impulse(torque.to_na_vector(), true);
                    }
                    ForceMode::Acceleration => {
                        // 扭矩不需要质量缩放
                        body.add_torque(torque.to_na_vector(), true);
                    }
                    ForceMode::VelocityChange => {
                        body.set_angvel(body.angvel() + torque.to_na_vector(), true);
                    }
                }
            }
        }
    }

    /// 获取碰撞事件
    pub fn get_collision_events(&self) -> Vec<CollisionEvent> {
        // TODO: 从Rapier世界中收集碰撞事件
        Vec::new()
    }

    /// 转换碰撞形状到Rapier格式
    fn convert_to_rapier_shape(&self, shape: &CollisionShape) -> Option<SharedShape> {
        match shape {
            CollisionShape::Sphere { radius } => {
                Some(SharedShape::ball(*radius))
            }
            CollisionShape::Box { half_extents } => {
                Some(SharedShape::cuboid(
                    half_extents.x,
                    half_extents.y,
                    half_extents.z,
                ))
            }
            CollisionShape::Capsule { radius, height } => {
                Some(SharedShape::capsule(
                    (*height - radius * 2.0).max(0.0) / 2.0,
                    *radius,
                ))
            }
            CollisionShape::Cylinder { radius, height } => {
                Some(SharedShape::cylinder(*height / 2.0, *radius))
            }
            CollisionShape::Plane { normal } => {
                Some(SharedShape::halfspace(normal.to_na_vector().into()))
            }
            CollisionShape::ConvexHull { points } => {
                let na_points: Vec<Point<Real>> = points.iter()
                    .map(|p| p.to_na_vector().into())
                    .collect();
                Some(SharedShape::convex_hull(&na_points)?)
            }
            CollisionShape::TriMesh { vertices, indices } => {
                let na_vertices: Vec<Point<Real>> = vertices.iter()
                    .map(|v| v.to_na_vector().into())
                    .collect();
                let na_indices: Vec<[u32; 3]> = indices.clone();
                Some(SharedShape::trimesh(na_vertices, na_indices))
            }
            CollisionShape::Compound { shapes } => {
                let mut rapier_shapes = Vec::new();
                for (position, rotation, shape) in shapes {
                    if let Some(rapier_shape) = self.convert_to_rapier_shape(shape) {
                        rapier_shapes.push((
                            position.to_na_vector().into(),
                            rotation.to_na_quaternion(),
                            rapier_shape,
                        ));
                    }
                }
                Some(SharedShape::compound(rapier_shapes))
            }
        }
    }

    /// 获取物理统计信息
    pub fn get_stats(&self) -> PhysicsStats {
        PhysicsStats {
            rigid_body_count: self.rigid_bodies.len(),
            collider_count: self.colliders.len(),
            joint_count: self.joints.len(),
            material_count: self.materials.len(),
            active_contacts: 0, // TODO: 从Rapier获取
            active_joints: self.joints.len(),
        }
    }
}

/// 力模式
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForceMode {
    /// 力（牛顿）
    Force,
    /// 冲量（牛顿·秒）
    Impulse,
    /// 加速度（米/秒²）
    Acceleration,
    /// 速度变化（米/秒）
    VelocityChange,
}

/// 物理统计信息
#[derive(Debug, Clone)]
pub struct PhysicsStats {
    /// 刚体数量
    pub rigid_body_count: usize,
    /// 碰撞体数量
    pub collider_count: usize,
    /// 关节数量
    pub joint_count: usize,
    /// 材质数量
    pub material_count: usize,
    /// 活跃接触点数量
    pub active_contacts: usize,
    /// 活跃关节数量
    pub active_joints: usize,
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        Self::new()
    }
}

// 扩展trait，用于在rapier和prism类型之间转换
pub trait Vector3Ext {
    fn to_na_vector(self) -> Vector<Real>;
    fn to_prism_vec3(self) -> Vec3;
}

impl Vector3Ext for Vec3 {
    fn to_na_vector(self) -> Vector<Real> {
        vector![self.x, self.y, self.z]
    }

    fn to_prism_vec3(self) -> Vec3 {
        self
    }
}

impl Vector3Ext for Vector<Real> {
    fn to_na_vector(self) -> Vector<Real> {
        self
    }

    fn to_prism_vec3(self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }
}

pub trait PointExt {
    fn to_na_point(self) -> Point<Real>;
    fn to_prism_vec3(self) -> Vec3;
}

impl PointExt for Vec3 {
    fn to_na_point(self) -> Point<Real> {
        point![self.x, self.y, self.z]
    }

    fn to_prism_vec3(self) -> Vec3 {
        self
    }
}

impl PointExt for Point<Real> {
    fn to_na_point(self) -> Point<Real> {
        self
    }

    fn to_prism_vec3(self) -> Vec3 {
        Vec3::new(self.coords.x, self.coords.y, self.coords.z)
    }
}

pub trait QuaternionExt {
    fn to_na_quaternion(self) -> UnitQuaternion<Real>;
    fn to_prism_quat(self) -> Quat;
}

impl QuaternionExt for Quat {
    fn to_na_quaternion(self) -> UnitQuaternion<Real> {
        UnitQuaternion::from_quaternion(*self.as_ref())
    }

    fn to_prism_quat(self) -> Quat {
        self
    }
}

impl QuaternionExt for UnitQuaternion<Real> {
    fn to_na_quaternion(self) -> UnitQuaternion<Real> {
        self
    }

    fn to_prism_quat(self) -> Quat {
        Quat::from(self.quaternion().coords)
    }
}

impl CollisionShape {
    /// 检查是否为触发器形状
    pub fn is_trigger(&self) -> bool {
        false // 默认不是触发器
    }
}

impl Collider {
    /// 创建球体碰撞器
    pub fn sphere(radius: f32) -> Self {
        Self {
            handle: None,
            shape: CollisionShape::Sphere { radius },
            is_trigger: false,
            friction: 0.5,
            restitution: 0.3,
            collision_detection: CollisionDetectionMode::Discrete,
        }
    }

    /// 创建立方体碰撞器
    pub fn box_shape(half_extents: Vec3) -> Self {
        Self {
            handle: None,
            shape: CollisionShape::Box { half_extents },
            is_trigger: false,
            friction: 0.5,
            restitution: 0.3,
            collision_detection: CollisionDetectionMode::Discrete,
        }
    }

    /// 创建胶囊体碰撞器
    pub fn capsule(radius: f32, height: f32) -> Self {
        Self {
            handle: None,
            shape: CollisionShape::Capsule { radius, height },
            is_trigger: false,
            friction: 0.5,
            restitution: 0.3,
            collision_detection: CollisionDetectionMode::Discrete,
        }
    }

    /// 创建平面碰撞器
    pub fn plane(normal: Vec3) -> Self {
        Self {
            handle: None,
            shape: CollisionShape::Plane { normal },
            is_trigger: false,
            friction: 0.5,
            restitution: 0.3,
            collision_detection: CollisionDetectionMode::Discrete,
        }
    }
}

impl RigidBody {
    /// 创建动态刚体
    pub fn dynamic() -> Self {
        Self {
            handle: None,
            body_type: RigidBodyType::Dynamic,
            mass: 1.0,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            gravity_enabled: true,
            collision_enabled: true,
            material_id: None,
        }
    }

    /// 创建静态刚体
    pub fn static_body() -> Self {
        Self {
            handle: None,
            body_type: RigidBodyType::Static,
            mass: 0.0,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            gravity_enabled: false,
            collision_enabled: true,
            material_id: None,
        }
    }

    /// 创建运动学刚体
    pub fn kinematic() -> Self {
        Self {
            handle: None,
            body_type: RigidBodyType::Kinematic,
            mass: 1.0,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            gravity_enabled: false,
            collision_enabled: true,
            material_id: None,
        }
    }
}

impl Joint {
    /// 创建球关节
    pub fn spherical(entity_a: String, entity_b: String, anchor_a: Vec3, anchor_b: Vec3) -> Self {
        Self {
            handle: None,
            joint_type: JointType::Spherical,
            entity_a,
            entity_b,
            local_anchor_a: anchor_a,
            local_anchor_b: anchor_b,
            local_axis_a: Vec3::Z,
            local_axis_b: Vec3::Z,
        }
    }

    /// 创建铰链关节
    pub fn revolute(entity_a: String, entity_b: String, anchor_a: Vec3, anchor_b: Vec3, axis_a: Vec3, axis_b: Vec3) -> Self {
        Self {
            handle: None,
            joint_type: JointType::Revolute,
            entity_a,
            entity_b,
            local_anchor_a: anchor_a,
            local_anchor_b: anchor_b,
            local_axis_a: axis_a,
            local_axis_b: axis_b,
        }
    }

    /// 创建固定关节
    pub fn fixed(entity_a: String, entity_b: String, anchor_a: Vec3, anchor_b: Vec3) -> Self {
        Self {
            handle: None,
            joint_type: JointType::Fixed,
            entity_a,
            entity_b,
            local_anchor_a: anchor_a,
            local_anchor_b: anchor_b,
            local_axis_a: Vec3::Z,
            local_axis_b: Vec3::Z,
        }
    }
}
