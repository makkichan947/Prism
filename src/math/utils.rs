//! 数学工具函数
//!
//! 提供常用的数学辅助函数和常量。

// 重新导出常用函数
pub use super::{lerp, smooth_step, approx_eq, deg_to_rad, rad_to_deg, clamp, saturate, EPSILON, DEG_TO_RAD, RAD_TO_DEG};

/// 数学常量
pub mod constants {
    /// 圆周率
    pub const PI: f32 = std::f32::consts::PI;
    /// 2倍圆周率
    pub const TAU: f32 = std::f32::consts::PI * 2.0;
    /// 半圆周率
    pub const HALF_PI: f32 = std::f32::consts::PI * 0.5;
    /// 四分之一圆周率
    pub const QUARTER_PI: f32 = std::f32::consts::PI * 0.25;
    /// 自然对数的底
    pub const E: f32 = std::f32::consts::E;
    /// 平方根2
    pub const SQRT_2: f32 = std::f32::consts::SQRT_2;
    /// 平方根3
    pub const SQRT_3: f32 = 1.73205080757;
    /// 黄金分割比
    pub const GOLDEN_RATIO: f32 = 1.61803398875;
}

/// 颜色相关函数
pub mod color {
    use super::*;

    /// RGB颜色
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Color {
        pub r: f32,
        pub g: f32,
        pub b: f32,
        pub a: f32,
    }

    impl Color {
        /// 创建新颜色
        pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
            Self { r, g, b, a }
        }

        /// 白色
        pub const fn white() -> Self {
            Self::new(1.0, 1.0, 1.0, 1.0)
        }

        /// 黑色
        pub const fn black() -> Self {
            Self::new(0.0, 0.0, 0.0, 1.0)
        }

        /// 红色
        pub const fn red() -> Self {
            Self::new(1.0, 0.0, 0.0, 1.0)
        }

        /// 绿色
        pub const fn green() -> Self {
            Self::new(0.0, 1.0, 0.0, 1.0)
        }

        /// 蓝色
        pub const fn blue() -> Self {
            Self::new(0.0, 0.0, 1.0, 1.0)
        }

        /// 透明色
        pub const fn transparent() -> Self {
            Self::new(0.0, 0.0, 0.0, 0.0)
        }

        /// 线性插值
        pub fn lerp(self, other: Self, t: f32) -> Self {
            Self::new(
                super::lerp(self.r, other.r, t),
                super::lerp(self.g, other.g, t),
                super::lerp(self.b, other.b, t),
                super::lerp(self.a, other.a, t),
            )
        }

        /// 转换为u8数组（用于渲染）
        pub fn to_rgba_u8(self) -> [u8; 4] {
            [
                (saturate(self.r) * 255.0) as u8,
                (saturate(self.g) * 255.0) as u8,
                (saturate(self.b) * 255.0) as u8,
                (saturate(self.a) * 255.0) as u8,
            ]
        }
    }

    impl Default for Color {
        fn default() -> Self {
            Self::white()
        }
    }
}

/// 随机数生成
pub mod random {
    use super::*;

    /// 生成0.0到1.0之间的随机浮点数
    pub fn random_f32() -> f32 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        use std::time::{SystemTime, UNIX_EPOCH};

        let mut hasher = DefaultHasher::new();
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
            .hash(&mut hasher);

        let hash = hasher.finish();
        (hash % 10000) as f32 / 10000.0
    }

    /// 生成指定范围内的随机浮点数
    pub fn random_range(min: f32, max: f32) -> f32 {
        min + (max - min) * random_f32()
    }

    /// 生成随机布尔值
    pub fn random_bool() -> bool {
        random_f32() > 0.5
    }
}

/// 几何计算
pub mod geometry {
    use super::*;
    use crate::math::{Vec2, Vec3};

    /// 计算两点之间的距离
    pub fn distance_2d(a: Vec2, b: Vec2) -> f32 {
        (a - b).length()
    }

    /// 计算三点之间的距离
    pub fn distance_3d(a: Vec3, b: Vec3) -> f32 {
        (a - b).length()
    }

    /// 计算点到线段的距离（2D）
    pub fn point_to_line_distance_2d(point: Vec2, line_start: Vec2, line_end: Vec2) -> f32 {
        let line_vec = line_end - line_start;
        let point_vec = point - line_start;

        let line_len = line_vec.length();
        if line_len < EPSILON {
            return point_vec.length();
        }

        let proj = point_vec.dot(line_vec) / line_len;
        let clamped_proj = clamp(proj, 0.0, line_len);

        let closest_point = line_start + line_vec * (clamped_proj / line_len);
        (point - closest_point).length()
    }

    /// 计算点到线段的距离（3D）
    pub fn point_to_line_distance_3d(point: Vec3, line_start: Vec3, line_end: Vec3) -> f32 {
        let line_vec = line_end - line_start;
        let point_vec = point - line_start;

        let line_len = line_vec.length();
        if line_len < EPSILON {
            return point_vec.length();
        }

        let proj = point_vec.dot(line_vec) / line_len;
        let clamped_proj = clamp(proj, 0.0, line_len);

        let closest_point = line_start + line_vec * (clamped_proj / line_len);
        (point - closest_point).length()
    }

    /// 计算球面坐标
    pub fn spherical_to_cartesian(radius: f32, theta: f32, phi: f32) -> Vec3 {
        Vec3::new(
            radius * theta.sin() * phi.cos(),
            radius * theta.cos(),
            radius * theta.sin() * phi.sin(),
        )
    }

    /// 计算笛卡尔坐标到球面坐标
    pub fn cartesian_to_spherical(point: Vec3) -> (f32, f32, f32) {
        let radius = point.length();
        if radius < EPSILON {
            return (0.0, 0.0, 0.0);
        }

        let theta = point.z.acos() / radius;
        let phi = point.y.atan2(point.x);
        (radius, theta, phi)
    }
}

/// 缓动函数
pub mod easing {
    use super::*;

    /// 线性缓动
    pub fn linear(t: f32) -> f32 {
        t
    }

    /// 二次方缓动（进）
    pub fn ease_in_quad(t: f32) -> f32 {
        t * t
    }

    /// 二次方缓动（出）
    pub fn ease_out_quad(t: f32) -> f32 {
        t * (2.0 - t)
    }

    /// 二次方缓动（进出）
    pub fn ease_in_out_quad(t: f32) -> f32 {
        if t < 0.5 {
            2.0 * t * t
        } else {
            -1.0 + (4.0 - 2.0 * t) * t
        }
    }

    /// 三次方缓动（进）
    pub fn ease_in_cubic(t: f32) -> f32 {
        t * t * t
    }

    /// 三次方缓动（出）
    pub fn ease_out_cubic(t: f32) -> f32 {
        (t - 1.0) * (t - 1.0) * (t - 1.0) + 1.0
    }

    /// 三次方缓动（进出）
    pub fn ease_in_out_cubic(t: f32) -> f32 {
        if t < 0.5 {
            4.0 * t * t * t
        } else {
            (t - 1.0) * (2.0 * t - 2.0) * (2.0 * t - 2.0) + 1.0
        }
    }

    /// 正弦缓动（进出）
    pub fn ease_in_out_sine(t: f32) -> f32 {
        -(std::f32::consts::TAU * t).cos() * 0.5 + 0.5
    }

    /// 指数缓动（出）
    pub fn ease_out_expo(t: f32) -> f32 {
        if approx_eq(t, 1.0) {
            1.0
        } else {
            1.0 - 2.0_f32.powf(-10.0 * t)
        }
    }

    /// 弹性缓动（出）
    pub fn ease_out_elastic(t: f32) -> f32 {
        if approx_eq(t, 0.0) {
            0.0
        } else if approx_eq(t, 1.0) {
            1.0
        } else {
            let c4 = (2.0 * std::f32::consts::PI) / 3.0;
            2.0_f32.powf(-10.0 * t) * (c4 * t).sin() + 1.0
        }
    }

    /// 反弹缓动（出）
    pub fn ease_out_bounce(t: f32) -> f32 {
        const N1: f32 = 7.5625;
        const D1: f32 = 2.75;

        if t < 1.0 / D1 {
            N1 * t * t
        } else if t < 2.0 / D1 {
            let t = t - 1.5 / D1;
            N1 * t * t + 0.75
        } else if t < 2.5 / D1 {
            let t = t - 2.25 / D1;
            N1 * t * t + 0.9375
        } else {
            let t = t - 2.625 / D1;
            N1 * t * t + 0.984375
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_creation() {
        let color = color::Color::new(1.0, 0.5, 0.0, 1.0);
        assert_eq!(color.r, 1.0);
        assert_eq!(color.g, 0.5);
        assert_eq!(color.b, 0.0);
        assert_eq!(color.a, 1.0);
    }

    #[test]
    fn test_color_lerp() {
        let color1 = color::Color::red();
        let color2 = color::Color::blue();
        let lerped = color1.lerp(color2, 0.5);

        assert_eq!(lerped.r, 0.5);
        assert_eq!(lerped.g, 0.0);
        assert_eq!(lerped.b, 0.5);
        assert_eq!(lerped.a, 1.0);
    }

    #[test]
    fn test_random() {
        for _ in 0..100 {
            let r = random::random_f32();
            assert!(r >= 0.0 && r <= 1.0);
        }
    }

    #[test]
    fn test_random_range() {
        for _ in 0..100 {
            let r = random::random_range(-1.0, 1.0);
            assert!(r >= -1.0 && r <= 1.0);
        }
    }

    #[test]
    fn test_distance_2d() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(3.0, 4.0);
        assert_eq!(geometry::distance_2d(a, b), 5.0);
    }

    #[test]
    fn test_spherical_conversion() {
        let cartesian = Vec3::new(1.0, 0.0, 0.0);
        let (radius, theta, phi) = geometry::cartesian_to_spherical(cartesian);

        assert!(approx_eq(radius, 1.0));
        assert!(approx_eq(theta, std::f32::consts::PI / 2.0));
        assert!(approx_eq(phi, 0.0));

        let back_to_cartesian = geometry::spherical_to_cartesian(radius, theta, phi);
        assert!(approx_eq(back_to_cartesian.x, 1.0));
        assert!(approx_eq(back_to_cartesian.y, 0.0));
        assert!(approx_eq(back_to_cartesian.z, 0.0));
    }

    #[test]
    fn test_easing_functions() {
        // 测试缓动函数在边界值的行为
        assert_eq!(easing::ease_in_quad(0.0), 0.0);
        assert_eq!(easing::ease_in_quad(1.0), 1.0);

        assert_eq!(easing::ease_out_quad(0.0), 0.0);
        assert_eq!(easing::ease_out_quad(1.0), 1.0);

        assert_eq!(easing::ease_in_out_quad(0.0), 0.0);
        assert_eq!(easing::ease_in_out_quad(1.0), 1.0);
        assert_eq!(easing::ease_in_out_quad(0.5), 0.5);
    }
}