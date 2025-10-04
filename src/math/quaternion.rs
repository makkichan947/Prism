//! 四元数数学实现
//!
//! 提供四元数的数学运算，用于3D旋转。

use super::{Vec3, Mat4, EPSILON, approx_eq};
use std::ops::{Mul, Add, Sub, Neg};
use std::fmt;

/// 四元数
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    /// X分量
    pub x: f32,
    /// Y分量
    pub y: f32,
    /// Z分量
    pub z: f32,
    /// W分量
    pub w: f32,
}

impl Quat {
    /// 创建新的四元数
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// 单位四元数
    pub const fn identity() -> Self {
        Self::new(0.0, 0.0, 0.0, 1.0)
    }

    /// 零四元数
    pub const fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0, 0.0)
    }

    /// 从轴角创建四元数
    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Self {
        let half_angle = angle * 0.5;
        let sin_half = half_angle.sin();
        let cos_half = half_angle.cos();
        let normalized_axis = axis.normalize();

        Self::new(
            normalized_axis.x * sin_half,
            normalized_axis.y * sin_half,
            normalized_axis.z * sin_half,
            cos_half,
        )
    }

    /// 从欧拉角创建四元数（按Z-Y-X顺序）
    pub fn from_euler_angles(pitch: f32, yaw: f32, roll: f32) -> Self {
        let half_pitch = pitch * 0.5;
        let half_yaw = yaw * 0.5;
        let half_roll = roll * 0.5;

        let cos_pitch = half_pitch.cos();
        let sin_pitch = half_pitch.sin();
        let cos_yaw = half_yaw.cos();
        let sin_yaw = half_yaw.sin();
        let cos_roll = half_roll.cos();
        let sin_roll = half_roll.sin();

        Self::new(
            sin_roll * cos_pitch * cos_yaw - cos_roll * sin_pitch * sin_yaw,
            cos_roll * sin_pitch * cos_yaw + sin_roll * cos_pitch * sin_yaw,
            cos_roll * cos_pitch * sin_yaw - sin_roll * sin_pitch * cos_yaw,
            cos_roll * cos_pitch * cos_yaw + sin_roll * sin_pitch * sin_yaw,
        )
    }

    /// 四元数长度
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    /// 四元数长度平方
    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w
    }

    /// 四元数归一化
    pub fn normalize(self) -> Self {
        let len = self.length();
        if len < EPSILON {
            Self::identity()
        } else {
            self * (1.0 / len)
        }
    }

    /// 四元数共轭
    pub fn conjugate(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, self.w)
    }

    /// 四元数逆
    pub fn inverse(self) -> Self {
        let norm = self.length_squared();
        if norm < EPSILON {
            return Self::zero();
        }
        self.conjugate() * (1.0 / norm)
    }

    /// 点积
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    /// 球面线性插值
    pub fn slerp(self, other: Self, t: f32) -> Self {
        let mut cos_omega = self.dot(other);

        // 处理负角度
        let mut other = other;
        if cos_omega < 0.0 {
            cos_omega = -cos_omega;
            other = -other;
        }

        // 选择线性插值还是球面插值
        if cos_omega > 0.9999 {
            return self.lerp(other, t);
        }

        let omega = cos_omega.acos();
        let sin_omega = omega.sin();

        let scale0 = ((1.0 - t) * omega).sin() / sin_omega;
        let scale1 = (t * omega).sin() / sin_omega;

        self * scale0 + other * scale1
    }

    /// 线性插值
    pub fn lerp(self, other: Self, t: f32) -> Self {
        super::lerp(self, other, t)
    }

    /// 旋转向量
    pub fn rotate_vector(self, vector: Vec3) -> Vec3 {
        let vector_quat = Self::new(vector.x, vector.y, vector.z, 0.0);
        let conjugate = self.conjugate();
        let rotated = self * vector_quat * conjugate;
        Vec3::new(rotated.x, rotated.y, rotated.z)
    }

    /// 获取欧拉角（按Z-Y-X顺序）
    pub fn to_euler_angles(self) -> (f32, f32, f32) {
        let sin_pitch = 2.0 * (self.w * self.y - self.z * self.x);
        let pitch = sin_pitch.asin().clamp(-std::f32::consts::PI / 2.0, std::f32::consts::PI / 2.0);

        if approx_eq(sin_pitch.abs(), 1.0) {
            // 万向锁情况
            let yaw = 2.0 * (self.y * self.z + self.w * self.x).atan2(self.w * self.w + self.x * self.x - self.y * self.y - self.z * self.z);
            let roll = 0.0;
            (pitch, yaw, roll)
        } else {
            let yaw = (2.0 * (self.y * self.w + self.x * self.z)).atan2(self.w * self.w - self.x * self.x - self.y * self.y + self.z * self.z);
            let roll = (2.0 * (self.z * self.w + self.y * self.x)).atan2(self.w * self.w + self.x * self.x - self.y * self.y - self.z * self.z);
            (pitch, yaw, roll)
        }
    }

    /// 获取旋转轴和角度
    pub fn to_axis_angle(self) -> (Vec3, f32) {
        let normalized = self.normalize();
        let angle = 2.0 * normalized.w.acos();
        let s = (1.0 - normalized.w * normalized.w).sqrt();

        if s < EPSILON {
            (Vec3::new(1.0, 0.0, 0.0), angle)
        } else {
            let axis = Vec3::new(
                normalized.x / s,
                normalized.y / s,
                normalized.z / s,
            );
            (axis, angle)
        }
    }
}

impl Add for Quat {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(
            self.x + other.x,
            self.y + other.y,
            self.z + other.z,
            self.w + other.w,
        )
    }
}

impl Sub for Quat {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(
            self.x - other.x,
            self.y - other.y,
            self.z - other.z,
            self.w - other.w,
        )
    }
}

impl Mul<f32> for Quat {
    type Output = Self;
    fn mul(self, scalar: f32) -> Self {
        Self::new(
            self.x * scalar,
            self.y * scalar,
            self.z * scalar,
            self.w * scalar,
        )
    }
}

impl Mul for Quat {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self::new(
            self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
            self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
        )
    }
}

impl Neg for Quat {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, -self.w)
    }
}

impl fmt::Display for Quat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Quat({}, {}, {}, {})", self.x, self.y, self.z, self.w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quat_identity() {
        let identity = Quat::identity();
        assert_eq!(identity * Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_quat_from_axis_angle() {
        let axis = Vec3::new(0.0, 0.0, 1.0);
        let angle = std::f32::consts::PI / 2.0;
        let quat = Quat::from_axis_angle(axis, angle);

        let rotated = quat.rotate_vector(Vec3::new(1.0, 0.0, 0.0));
        assert!(approx_eq(rotated.x, 0.0));
        assert!(approx_eq(rotated.y, 1.0));
        assert!(approx_eq(rotated.z, 0.0));
    }

    #[test]
    fn test_quat_from_euler() {
        let quat = Quat::from_euler_angles(0.0, std::f32::consts::PI / 2.0, 0.0);
        let rotated = quat.rotate_vector(Vec3::new(1.0, 0.0, 0.0));
        assert!(approx_eq(rotated.x, 0.0));
        assert!(approx_eq(rotated.y, 0.0));
        assert!(approx_eq(rotated.z, -1.0));
    }

    #[test]
    fn test_quat_normalize() {
        let quat = Quat::new(1.0, 2.0, 3.0, 4.0);
        let normalized = quat.normalize();
        assert!(approx_eq(normalized.length(), 1.0));
    }

    #[test]
    fn test_quat_slerp() {
        let quat1 = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), 0.0);
        let quat2 = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), std::f32::consts::PI);

        let slerped = quat1.slerp(quat2, 0.5);
        assert!(approx_eq(slerped.length(), 1.0));
    }

    #[test]
    fn test_quat_to_euler() {
        let original_pitch = std::f32::consts::PI / 4.0;
        let original_yaw = std::f32::consts::PI / 3.0;
        let original_roll = std::f32::consts::PI / 6.0;

        let quat = Quat::from_euler_angles(original_pitch, original_yaw, original_roll);
        let (pitch, yaw, roll) = quat.to_euler_angles();

        assert!(approx_eq(pitch, original_pitch));
        assert!(approx_eq(yaw, original_yaw));
        assert!(approx_eq(roll, original_roll));
    }

    #[test]
    fn test_quat_to_axis_angle() {
        let axis = Vec3::new(0.0, 1.0, 0.0);
        let angle = std::f32::consts::PI / 3.0;
        let quat = Quat::from_axis_angle(axis, angle);

        let (result_axis, result_angle) = quat.to_axis_angle();

        assert!(approx_eq(result_axis.length(), 1.0));
        assert!(approx_eq(result_angle, angle));
        assert!(approx_eq(result_axis.dot(axis), 1.0));
    }
}