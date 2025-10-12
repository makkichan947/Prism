//! 物理刚体模块
//!
//! 提供刚体动力学和物理行为的实现

use crate::math::{Vec3, Quat, Mat4};
use crate::physics::{RigidBody, RigidBodyType, ForceMode};
use rapier3d::prelude::*;
use std::collections::HashMap;

/// 物理刚体管理器
pub struct PhysicsBodyManager {
    /// 刚体集合
    bodies: HashMap<String, PhysicsBody>,
    /// 刚体约束
    constraints: HashMap<String, BodyConstraint>,
    /// 力场集合
    force_fields: HashMap<String, ForceField>,
}

/// 物理刚体
#[derive(Debug, Clone)]
pub struct PhysicsBody {
    /// 刚体ID
    pub id: String,
    /// 刚体名称
    pub name: String,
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
    /// 冻结旋转轴
    pub freeze_rotation: [bool; 3],
    /// 冻结位置轴
    pub freeze_position: [bool; 3],
    /// 物理材质ID
    pub material_id: Option<String>,
    /// 用户数据
    pub user_data: HashMap<String, String>,
}

/// 刚体约束
#[derive(Debug, Clone)]
pub struct BodyConstraint {
    /// 约束ID
    pub id: String,
    /// 约束类型
    pub constraint_type: ConstraintType,
    /// 约束刚度
    pub stiffness: f32,
    /// 约束阻尼
    pub damping: f32,
    /// 最小值
    pub min_value: f32,
    /// 最大值
    pub max_value: f32,
}

/// 约束类型
#[derive(Debug, Clone)]
pub enum ConstraintType {
    /// 位置约束
    Position,
    /// 旋转约束
    Rotation,
    /// 距离约束
    Distance,
    /// 角度约束
    Angle,
}

/// 力场
#[derive(Debug, Clone)]
pub struct ForceField {
    /// 力场ID
    pub id: String,
    /// 力场类型
    pub field_type: ForceFieldType,
    /// 力场强度
    pub strength: f32,
    /// 力场范围
    pub range: f32,
    /// 力场中心
    pub center: Vec3,
    /// 力场方向
    pub direction: Vec3,
    /// 是否衰减
    pub attenuation: bool,
}

/// 力场类型
#[derive(Debug, Clone)]
pub enum ForceFieldType {
    /// 点力场
    Point,
    /// 方向力场
    Directional,
    /// 径向力场
    Radial,
    /// 漩涡力场
    Vortex,
    /// 爆炸力场
    Explosion,
    /// 风力场
    Wind,
    /// 磁场
    Magnetic,
    /// 湍流场
    Turbulence,
}

impl PhysicsBodyManager {
    /// 创建新的物理刚体管理器
    pub fn new() -> Self {
        Self {
            bodies: HashMap::new(),
            constraints: HashMap::new(),
            force_fields: HashMap::new(),
        }
    }

    /// 创建刚体
    pub fn create_body(&mut self, name: String, body_type: RigidBodyType, position: Vec3, rotation: Quat) -> String {
        let body_id = uuid::Uuid::new_v4().to_string();

        let body = PhysicsBody {
            id: body_id.clone(),
            name,
            body_type,
            mass: 1.0,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            position,
            rotation,
            linear_damping: 0.0,
            angular_damping: 0.0,
            gravity_scale: 1.0,
            use_gravity: true,
            collision_response: true,
            freeze_rotation: [false, false, false],
            freeze_position: [false, false, false],
            material_id: None,
            user_data: HashMap::new(),
        };

        self.bodies.insert(body_id.clone(), body);
        log::info!("创建物理刚体: {}", body_id);
        body_id
    }

    /// 获取刚体
    pub fn get_body(&self, body_id: &str) -> Option<&PhysicsBody> {
        self.bodies.get(body_id)
    }

    /// 获取刚体（可变引用）
    pub fn get_body_mut(&mut self, body_id: &str) -> Option<&mut PhysicsBody> {
        self.bodies.get_mut(body_id)
    }

    /// 更新刚体
    pub fn update_body(&mut self, body_id: &str, delta_time: f32) {
        if let Some(body) = self.bodies.get_mut(body_id) {
            // 应用阻尼
            body.linear_velocity *= 1.0 - body.linear_damping * delta_time;
            body.angular_velocity *= 1.0 - body.angular_damping * delta_time;

            // 应用重力（如果启用）
            if body.use_gravity {
                // 重力将在世界中统一应用
            }

            // 应用力场
            self.apply_force_fields(body, delta_time);

            // 更新位置和旋转
            if body.body_type != RigidBodyType::Static {
                body.position += body.linear_velocity * delta_time;
                body.rotation = self.integrate_rotation(body.rotation, body.angular_velocity, delta_time);
            }
        }
    }

    /// 对刚体施加力
    pub fn add_force(&mut self, body_id: &str, force: Vec3, force_mode: ForceMode) {
        if let Some(body) = self.bodies.get_mut(body_id) {
            match force_mode {
                ForceMode::Force => {
                    // F = ma，所以a = F/m
                    if body.mass > 0.0 {
                        body.linear_velocity += force / body.mass;
                    }
                }
                ForceMode::Impulse => {
                    // 冲量直接改变速度
                    if body.mass > 0.0 {
                        body.linear_velocity += force / body.mass;
                    }
                }
                ForceMode::Acceleration => {
                    // 加速度直接改变速度
                    body.linear_velocity += force;
                }
                ForceMode::VelocityChange => {
                    // 直接改变速度
                    body.linear_velocity += force;
                }
            }
        }
    }

    /// 对刚体施加扭矩
    pub fn add_torque(&mut self, body_id: &str, torque: Vec3, force_mode: ForceMode) {
        if let Some(body) = self.bodies.get_mut(body_id) {
            match force_mode {
                ForceMode::Force => {
                    // 扭矩需要考虑转动惯量
                    body.angular_velocity += torque * 0.1; // 简化计算
                }
                ForceMode::Impulse => {
                    body.angular_velocity += torque * 0.1;
                }
                ForceMode::Acceleration => {
                    body.angular_velocity += torque;
                }
                ForceMode::VelocityChange => {
                    body.angular_velocity += torque;
                }
            }
        }
    }

    /// 设置刚体位置
    pub fn set_position(&mut self, body_id: &str, position: Vec3, teleport: bool) {
        if let Some(body) = self.bodies.get_mut(body_id) {
            body.position = position;

            if teleport {
                // 传送时清除速度
                body.linear_velocity = Vec3::ZERO;
                body.angular_velocity = Vec3::ZERO;
            }
        }
    }

    /// 设置刚体旋转
    pub fn set_rotation(&mut self, body_id: &str, rotation: Quat) {
        if let Some(body) = self.bodies.get_mut(body_id) {
            body.rotation = rotation;
        }
    }

    /// 设置刚体速度
    pub fn set_velocity(&mut self, body_id: &str, linear_velocity: Vec3, angular_velocity: Vec3) {
        if let Some(body) = self.bodies.get_mut(body_id) {
            body.linear_velocity = linear_velocity;
            body.angular_velocity = angular_velocity;
        }
    }

    /// 添加力场
    pub fn add_force_field(&mut self, field: ForceField) {
        self.force_fields.insert(field.id.clone(), field);
        log::info!("添加力场: {}", field.id);
    }

    /// 移除力场
    pub fn remove_force_field(&mut self, field_id: &str) {
        self.force_fields.remove(field_id);
        log::info!("移除力场: {}", field_id);
    }

    /// 应用力场到刚体
    fn apply_force_fields(&self, body: &mut PhysicsBody, delta_time: f32) {
        for field in self.force_fields.values() {
            let distance = (body.position - field.center).length();

            if distance < field.range && distance > 0.0 {
                let force = self.calculate_force_field_effect(field, body, distance);

                if force.length_squared() > 0.0 {
                    self.add_force(&body.id, force * delta_time, ForceMode::Force);
                }
            }
        }
    }

    /// 计算力场效果
    fn calculate_force_field_effect(&self, field: &ForceField, body: &PhysicsBody, distance: f32) -> Vec3 {
        let direction = match field.field_type {
            ForceFieldType::Point => {
                (field.center - body.position).normalize()
            }
            ForceFieldType::Directional => {
                field.direction.normalize()
            }
            ForceFieldType::Radial => {
                (field.center - body.position).normalize()
            }
            ForceFieldType::Vortex => {
                // 垂直于到中心的向量
                let to_center = body.position - field.center;
                Vec3::new(-to_center.y, to_center.x, 0.0).normalize()
            }
            ForceFieldType::Explosion => {
                (body.position - field.center).normalize()
            }
            ForceFieldType::Wind => {
                field.direction.normalize()
            }
            ForceFieldType::Magnetic => {
                // 简化的磁场力
                (field.center - body.position).normalize()
            }
            ForceFieldType::Turbulence => {
                // 随机湍流方向
                use rand::Rng;
                let mut rng = rand::thread_rng();
                Vec3::new(
                    rng.gen_range(-1.0..1.0),
                    rng.gen_range(-1.0..1.0),
                    rng.gen_range(-1.0..1.0),
                ).normalize()
            }
        };

        let strength = if field.attenuation {
            field.strength * (1.0 - distance / field.range).max(0.0)
        } else {
            field.strength
        };

        direction * strength
    }

    /// 积分旋转
    fn integrate_rotation(&self, rotation: Quat, angular_velocity: Vec3, delta_time: f32) -> Quat {
        if angular_velocity.length_squared() < 1e-10 {
            return rotation;
        }

        let half_delta_time = delta_time * 0.5;
        let angular_velocity_quat = Quat::from(Vec3::new(
            angular_velocity.x * half_delta_time,
            angular_velocity.y * half_delta_time,
            angular_velocity.z * half_delta_time,
        ));

        rotation + angular_velocity_quat * rotation
    }

    /// 获取刚体数量
    pub fn get_body_count(&self) -> usize {
        self.bodies.len()
    }

    /// 获取力场数量
    pub fn get_force_field_count(&self) -> usize {
        self.force_fields.len()
    }

    /// 清空所有刚体
    pub fn clear(&mut self) {
        self.bodies.clear();
        self.constraints.clear();
        self.force_fields.clear();
        log::info!("清空物理刚体管理器");
    }
}

impl PhysicsBody {
    /// 创建立方体刚体
    pub fn cube(name: String, size: Vec3, position: Vec3, mass: f32) -> Self {
        let mut body = Self::dynamic();
        body.name = name;
        body.position = position;
        body.mass = mass;

        // 设置用户数据标识为立方体
        body.user_data.insert("shape".to_string(), "cube".to_string());
        body.user_data.insert("size".to_string(), format!("{},{},{}", size.x, size.y, size.z));

        body
    }

    /// 创建球体刚体
    pub fn sphere(name: String, radius: f32, position: Vec3, mass: f32) -> Self {
        let mut body = Self::dynamic();
        body.name = name;
        body.position = position;
        body.mass = mass;

        // 设置用户数据标识为球体
        body.user_data.insert("shape".to_string(), "sphere".to_string());
        body.user_data.insert("radius".to_string(), radius.to_string());

        body
    }

    /// 创建胶囊体刚体
    pub fn capsule(name: String, radius: f32, height: f32, position: Vec3, mass: f32) -> Self {
        let mut body = Self::dynamic();
        body.name = name;
        body.position = position;
        body.mass = mass;

        // 设置用户数据标识为胶囊体
        body.user_data.insert("shape".to_string(), "capsule".to_string());
        body.user_data.insert("radius".to_string(), radius.to_string());
        body.user_data.insert("height".to_string(), height.to_string());

        body
    }

    /// 设置质量
    pub fn set_mass(&mut self, mass: f32) {
        self.mass = mass.max(0.0);
    }

    /// 设置阻尼
    pub fn set_damping(&mut self, linear_damping: f32, angular_damping: f32) {
        self.linear_damping = linear_damping.max(0.0);
        self.angular_damping = angular_damping.max(0.0);
    }

    /// 设置重力缩放
    pub fn set_gravity_scale(&mut self, scale: f32) {
        self.gravity_scale = scale;
    }

    /// 冻结位置轴
    pub fn freeze_position_axis(&mut self, x: bool, y: bool, z: bool) {
        self.freeze_position = [x, y, z];
    }

    /// 冻结旋转轴
    pub fn freeze_rotation_axis(&mut self, x: bool, y: bool, z: bool) {
        self.freeze_rotation = [x, y, z];
    }

    /// 添加用户数据
    pub fn set_user_data(&mut self, key: String, value: String) {
        self.user_data.insert(key, value);
    }

    /// 获取用户数据
    pub fn get_user_data(&self, key: &str) -> Option<&String> {
        self.user_data.get(key)
    }

    /// 计算动能
    pub fn kinetic_energy(&self) -> f32 {
        0.5 * self.mass * self.linear_velocity.length_squared()
    }

    /// 计算势能（相对于地面）
    pub fn potential_energy(&self) -> f32 {
        self.mass * 9.81 * self.position.y.abs()
    }

    /// 计算总能量
    pub fn total_energy(&self) -> f32 {
        self.kinetic_energy() + self.potential_energy()
    }

    /// 获取世界变换矩阵
    pub fn world_matrix(&self) -> Mat4 {
        Mat4::from_translation(self.position) * Mat4::from_quat(self.rotation)
    }

    /// 获取逆世界变换矩阵
    pub fn inverse_world_matrix(&self) -> Mat4 {
        self.world_matrix().invert().unwrap_or(Mat4::IDENTITY)
    }

    /// 应用变换
    pub fn transform(&self, point: Vec3) -> Vec3 {
        self.world_matrix().transform_point(point)
    }

    /// 逆变换
    pub fn inverse_transform(&self, point: Vec3) -> Vec3 {
        self.inverse_world_matrix().transform_point(point)
    }
}

impl ForceField {
    /// 创建点力场
    pub fn point(id: String, center: Vec3, strength: f32, range: f32) -> Self {
        Self {
            id,
            field_type: ForceFieldType::Point,
            strength,
            range,
            center,
            direction: Vec3::ZERO,
            attenuation: true,
        }
    }

    /// 创建方向力场
    pub fn directional(id: String, direction: Vec3, strength: f32, range: f32) -> Self {
        Self {
            id,
            field_type: ForceFieldType::Directional,
            strength,
            range,
            center: Vec3::ZERO,
            direction,
            attenuation: true,
        }
    }

    /// 创建爆炸力场
    pub fn explosion(id: String, center: Vec3, strength: f32, range: f32) -> Self {
        Self {
            id,
            field_type: ForceFieldType::Explosion,
            strength,
            range,
            center,
            direction: Vec3::ZERO,
            attenuation: true,
        }
    }

    /// 创建风力场
    pub fn wind(id: String, direction: Vec3, strength: f32, range: f32) -> Self {
        Self {
            id,
            field_type: ForceFieldType::Wind,
            strength,
            range,
            center: Vec3::ZERO,
            direction,
            attenuation: false,
        }
    }

    /// 创建漩涡力场
    pub fn vortex(id: String, center: Vec3, strength: f32, range: f32) -> Self {
        Self {
            id,
            field_type: ForceFieldType::Vortex,
            strength,
            range,
            center,
            direction: Vec3::ZERO,
            attenuation: true,
        }
    }
}

impl Default for PhysicsBodyManager {
    fn default() -> Self {
        Self::new()
    }
}
