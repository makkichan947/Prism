//! 数学库模块
//!
//! 提供游戏开发所需的数学运算，包括向量、矩阵、四元数等。

pub mod vector;
pub mod matrix;
pub mod quaternion;
pub mod utils;
pub mod algorithms;

// 重新导出常用类型
pub use vector::{Vec2, Vec3, Vec4};
pub use matrix::Mat4;
pub use quaternion::Quat;
pub use utils::*;
pub use algorithms::{NoiseGenerator, PerlinNoise, SimplexNoise, Pathfinding, GeometryAlgorithms, InterpolationAlgorithms, RandomAlgorithms, HeuristicType, PathResult, Polygon, Triangle, BoundingBox, Circle, LineSegment};

/// 浮点数比较的容差
pub const EPSILON: f32 = 1e-6;

/// 角度转弧度
pub const DEG_TO_RAD: f32 = std::f32::consts::PI / 180.0;

/// 弧度转角度
pub const RAD_TO_DEG: f32 = 180.0 / std::f32::consts::PI;

/// 数学工具函数
pub mod utils {
    use super::*;

    /// 线性插值
    pub fn lerp<T>(a: T, b: T, t: T) -> T
    where
        T: std::ops::Mul<Output = T> + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + Copy,
    {
        a + (b - a) * t
    }

    /// 平滑插值（缓动函数）
    pub fn smooth_step(edge0: f32, edge1: f32, x: f32) -> f32 {
        let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// 浮点数比较
    pub fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < EPSILON
    }

    /// 角度转弧度
    pub fn deg_to_rad(degrees: f32) -> f32 {
        degrees * DEG_TO_RAD
    }

    /// 弧度转角度
    pub fn rad_to_deg(radians: f32) -> f32 {
        radians * RAD_TO_DEG
    }

    /// 限制值在指定范围内
    pub fn clamp<T: PartialOrd>(value: T, min: T, max: T) -> T {
        if value < min {
            min
        } else if value > max {
            max
        } else {
            value
        }
    }

    /// 限制值在0.0到1.0之间
    pub fn saturate(value: f32) -> f32 {
        clamp(value, 0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lerp() {
        assert_eq!(lerp(0.0, 10.0, 0.5), 5.0);
        assert_eq!(lerp(0.0, 10.0, 0.0), 0.0);
        assert_eq!(lerp(0.0, 10.0, 1.0), 10.0);
    }

    #[test]
    fn test_smooth_step() {
        assert_eq!(smooth_step(0.0, 1.0, 0.0), 0.0);
        assert_eq!(smooth_step(0.0, 1.0, 1.0), 1.0);
        assert_eq!(smooth_step(0.0, 1.0, 0.5), 0.5);
    }

    #[test]
    fn test_approx_eq() {
        assert!(approx_eq(1.0, 1.0000001));
        assert!(!approx_eq(1.0, 1.001));
    }

    #[test]
    fn test_deg_rad_conversion() {
        assert!(approx_eq(deg_to_rad(180.0), std::f32::consts::PI));
        assert!(approx_eq(rad_to_deg(std::f32::consts::PI), 180.0));
    }

    #[test]
    fn test_clamp() {
        assert_eq!(clamp(5, 0, 10), 5);
        assert_eq!(clamp(-5, 0, 10), 0);
        assert_eq!(clamp(15, 0, 10), 10);
    }

    #[test]
    fn test_saturate() {
        assert_eq!(saturate(0.5), 0.5);
        assert_eq!(saturate(-0.5), 0.0);
        assert_eq!(saturate(1.5), 1.0);
    }
}