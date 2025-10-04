//! 矩阵数学实现
//!
//! 提供4x4矩阵的数学运算，用于3D图形变换。

use super::{Vec3, Vec4, Quat, EPSILON, approx_eq};
use std::ops::{Mul, Index, IndexMut};
use std::fmt;

/// 4x4矩阵
#[derive(Debug, Clone, Copy)]
pub struct Mat4 {
    /// 矩阵数据，按列主序存储
    pub data: [[f32; 4]; 4],
}

impl Mat4 {
    /// 创建新矩阵
    pub const fn new(data: [[f32; 4]; 4]) -> Self {
        Self { data }
    }

    /// 单位矩阵
    pub const fn identity() -> Self {
        Self::new([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// 零矩阵
    pub const fn zero() -> Self {
        Self::new([
            [0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ])
    }

    /// 创建平移矩阵
    pub fn translate(translation: Vec3) -> Self {
        let mut matrix = Self::identity();
        matrix.data[3][0] = translation.x;
        matrix.data[3][1] = translation.y;
        matrix.data[3][2] = translation.z;
        matrix
    }

    /// 创建缩放矩阵
    pub fn scale(scale: Vec3) -> Self {
        Self::new([
            [scale.x, 0.0, 0.0, 0.0],
            [0.0, scale.y, 0.0, 0.0],
            [0.0, 0.0, scale.z, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// 创建旋转矩阵（绕X轴）
    pub fn rotate_x(angle: f32) -> Self {
        let cos = angle.cos();
        let sin = angle.sin();
        Self::new([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, cos, -sin, 0.0],
            [0.0, sin, cos, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// 创建旋转矩阵（绕Y轴）
    pub fn rotate_y(angle: f32) -> Self {
        let cos = angle.cos();
        let sin = angle.sin();
        Self::new([
            [cos, 0.0, sin, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [-sin, 0.0, cos, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// 创建旋转矩阵（绕Z轴）
    pub fn rotate_z(angle: f32) -> Self {
        let cos = angle.cos();
        let sin = angle.sin();
        Self::new([
            [cos, -sin, 0.0, 0.0],
            [sin, cos, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// 从四元数创建旋转矩阵
    pub fn from_quaternion(quaternion: Quat) -> Self {
        let x2 = quaternion.x + quaternion.x;
        let y2 = quaternion.y + quaternion.y;
        let z2 = quaternion.z + quaternion.z;

        let xx2 = quaternion.x * x2;
        let xy2 = quaternion.x * y2;
        let xz2 = quaternion.x * z2;

        let yy2 = quaternion.y * y2;
        let yz2 = quaternion.y * z2;
        let zz2 = quaternion.z * z2;

        let wx2 = quaternion.w * x2;
        let wy2 = quaternion.w * y2;
        let wz2 = quaternion.w * z2;

        Self::new([
            [1.0 - (yy2 + zz2), xy2 + wz2, xz2 - wy2, 0.0],
            [xy2 - wz2, 1.0 - (xx2 + zz2), yz2 + wx2, 0.0],
            [xz2 + wy2, yz2 - wx2, 1.0 - (xx2 + yy2), 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// 创建透视投影矩阵
    pub fn perspective(fov: f32, aspect: f32, near: f32, far: f32) -> Self {
        let fov_rad = super::deg_to_rad(fov / 2.0);
        let f = 1.0 / fov_rad.tan();
        let nf = 1.0 / (near - far);

        Self::new([
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, (far + near) * nf, -1.0],
            [0.0, 0.0, 2.0 * far * near * nf, 0.0],
        ])
    }

    /// 创建正交投影矩阵
    pub fn orthographic(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self {
        let lr = 1.0 / (left - right);
        let bt = 1.0 / (bottom - top);
        let nf = 1.0 / (near - far);

        Self::new([
            [-2.0 * lr, 0.0, 0.0, 0.0],
            [0.0, -2.0 * bt, 0.0, 0.0],
            [0.0, 0.0, 2.0 * nf, 0.0],
            [(left + right) * lr, (top + bottom) * bt, (far + near) * nf, 1.0],
        ])
    }

    /// 创建视口矩阵
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Self {
        let f = (target - eye).normalize();
        let s = f.cross(up).normalize();
        let u = s.cross(f);

        let mut matrix = Self::identity();
        matrix.data[0][0] = s.x;
        matrix.data[1][0] = s.y;
        matrix.data[2][0] = s.z;

        matrix.data[0][1] = u.x;
        matrix.data[1][1] = u.y;
        matrix.data[2][1] = u.z;

        matrix.data[0][2] = -f.x;
        matrix.data[1][2] = -f.y;
        matrix.data[2][2] = -f.z;

        matrix.data[3][0] = -s.dot(eye);
        matrix.data[3][1] = -u.dot(eye);
        matrix.data[3][2] = f.dot(eye);

        matrix
    }

    /// 矩阵转置
    pub fn transpose(self) -> Self {
        let mut result = Self::zero();
        for i in 0..4 {
            for j in 0..4 {
                result.data[i][j] = self.data[j][i];
            }
        }
        result
    }

    /// 矩阵行列式
    pub fn determinant(self) -> f32 {
        let m = &self.data;

        m[0][0] * m[1][1] * m[2][2] * m[3][3] - m[0][0] * m[1][1] * m[2][3] * m[3][2]
        + m[0][0] * m[1][2] * m[2][3] * m[3][1] - m[0][0] * m[1][2] * m[2][1] * m[3][3]
        + m[0][0] * m[1][3] * m[2][1] * m[3][2] - m[0][0] * m[1][3] * m[2][2] * m[3][1]
        - m[0][1] * m[1][0] * m[2][2] * m[3][3] + m[0][1] * m[1][0] * m[2][3] * m[3][2]
        - m[0][1] * m[1][2] * m[2][3] * m[3][0] + m[0][1] * m[1][2] * m[2][0] * m[3][3]
        - m[0][1] * m[1][3] * m[2][0] * m[3][2] + m[0][1] * m[1][3] * m[2][2] * m[3][0]
        + m[0][2] * m[1][0] * m[2][1] * m[3][3] - m[0][2] * m[1][0] * m[2][3] * m[3][1]
        + m[0][2] * m[1][1] * m[2][3] * m[3][0] - m[0][2] * m[1][1] * m[2][0] * m[3][3]
        + m[0][2] * m[1][3] * m[2][0] * m[3][1] - m[0][2] * m[1][3] * m[2][1] * m[3][0]
        - m[0][3] * m[1][0] * m[2][1] * m[3][2] + m[0][3] * m[1][0] * m[2][2] * m[3][1]
        - m[0][3] * m[1][1] * m[2][2] * m[3][0] + m[0][3] * m[1][1] * m[2][0] * m[3][2]
        - m[0][3] * m[1][2] * m[2][0] * m[3][1] + m[0][3] * m[1][2] * m[2][1] * m[3][0]
    }

    /// 矩阵逆
    pub fn inverse(self) -> Option<Self> {
        let det = self.determinant();
        if approx_eq(det, 0.0) {
            return None;
        }

        let inv_det = 1.0 / det;
        let m = &self.data;

        let mut inv = Self::zero();

        inv.data[0][0] = (m[1][1] * m[2][2] * m[3][3] - m[1][1] * m[2][3] * m[3][2] - m[1][2] * m[2][1] * m[3][3] + m[1][2] * m[2][3] * m[3][1] + m[1][3] * m[2][1] * m[3][2] - m[1][3] * m[2][2] * m[3][1]) * inv_det;
        inv.data[0][1] = (-m[0][1] * m[2][2] * m[3][3] + m[0][1] * m[2][3] * m[3][2] + m[0][2] * m[2][1] * m[3][3] - m[0][2] * m[2][3] * m[3][1] - m[0][3] * m[2][1] * m[3][2] + m[0][3] * m[2][2] * m[3][1]) * inv_det;
        inv.data[0][2] = (m[0][1] * m[1][2] * m[3][3] - m[0][1] * m[1][3] * m[3][2] - m[0][2] * m[1][1] * m[3][3] + m[0][2] * m[1][3] * m[3][1] + m[0][3] * m[1][1] * m[3][2] - m[0][3] * m[1][2] * m[3][1]) * inv_det;
        inv.data[0][3] = (-m[0][1] * m[1][2] * m[2][3] + m[0][1] * m[1][3] * m[2][2] + m[0][2] * m[1][1] * m[2][3] - m[0][2] * m[1][3] * m[2][1] - m[0][3] * m[1][1] * m[2][2] + m[0][3] * m[1][2] * m[2][1]) * inv_det;

        inv.data[1][0] = (-m[1][0] * m[2][2] * m[3][3] + m[1][0] * m[2][3] * m[3][2] + m[1][2] * m[2][0] * m[3][3] - m[1][2] * m[2][3] * m[3][0] - m[1][3] * m[2][0] * m[3][2] + m[1][3] * m[2][2] * m[3][0]) * inv_det;
        inv.data[1][1] = (m[0][0] * m[2][2] * m[3][3] - m[0][0] * m[2][3] * m[3][2] - m[0][2] * m[2][0] * m[3][3] + m[0][2] * m[2][3] * m[3][0] + m[0][3] * m[2][0] * m[3][2] - m[0][3] * m[2][2] * m[3][0]) * inv_det;
        inv.data[1][2] = (-m[0][0] * m[1][2] * m[3][3] + m[0][0] * m[1][3] * m[3][2] + m[0][2] * m[1][0] * m[3][3] - m[0][2] * m[1][3] * m[3][0] - m[0][3] * m[1][0] * m[3][2] + m[0][3] * m[1][2] * m[3][0]) * inv_det;
        inv.data[1][3] = (m[0][0] * m[1][2] * m[2][3] - m[0][0] * m[1][3] * m[2][2] - m[0][2] * m[1][0] * m[2][3] + m[0][2] * m[1][3] * m[2][0] + m[0][3] * m[1][0] * m[2][2] - m[0][3] * m[1][2] * m[2][0]) * inv_det;

        inv.data[2][0] = (m[1][0] * m[2][1] * m[3][3] - m[1][0] * m[2][3] * m[3][1] - m[1][1] * m[2][0] * m[3][3] + m[1][1] * m[2][3] * m[3][0] + m[1][3] * m[2][0] * m[3][1] - m[1][3] * m[2][1] * m[3][0]) * inv_det;
        inv.data[2][1] = (-m[0][0] * m[2][1] * m[3][3] + m[0][0] * m[2][3] * m[3][1] + m[0][1] * m[2][0] * m[3][3] - m[0][1] * m[2][3] * m[3][0] - m[0][3] * m[2][0] * m[3][1] + m[0][3] * m[2][1] * m[3][0]) * inv_det;
        inv.data[2][2] = (m[0][0] * m[1][1] * m[3][3] - m[0][0] * m[1][3] * m[3][1] - m[0][1] * m[1][0] * m[3][3] + m[0][1] * m[1][3] * m[3][0] + m[0][3] * m[1][0] * m[3][1] - m[0][3] * m[1][1] * m[3][0]) * inv_det;
        inv.data[2][3] = (-m[0][0] * m[1][1] * m[2][3] + m[0][0] * m[1][3] * m[2][1] + m[0][1] * m[1][0] * m[2][3] - m[0][1] * m[1][3] * m[2][0] - m[0][3] * m[1][0] * m[2][1] + m[0][3] * m[1][1] * m[2][0]) * inv_det;

        inv.data[3][0] = (-m[1][0] * m[2][1] * m[3][2] + m[1][0] * m[2][2] * m[3][1] + m[1][1] * m[2][0] * m[3][2] - m[1][1] * m[2][2] * m[3][0] - m[1][2] * m[2][0] * m[3][1] + m[1][2] * m[2][1] * m[3][0]) * inv_det;
        inv.data[3][1] = (m[0][0] * m[2][1] * m[3][2] - m[0][0] * m[2][2] * m[3][1] - m[0][1] * m[2][0] * m[3][2] + m[0][1] * m[2][2] * m[3][0] + m[0][2] * m[2][0] * m[3][1] - m[0][2] * m[2][1] * m[3][0]) * inv_det;
        inv.data[3][2] = (-m[0][0] * m[1][1] * m[3][2] + m[0][0] * m[1][2] * m[3][1] + m[0][1] * m[1][0] * m[3][2] - m[0][1] * m[1][2] * m[3][0] - m[0][2] * m[1][0] * m[3][1] + m[0][2] * m[1][1] * m[3][0]) * inv_det;
        inv.data[3][3] = (m[0][0] * m[1][1] * m[2][2] - m[0][0] * m[1][2] * m[2][1] - m[0][1] * m[1][0] * m[2][2] + m[0][1] * m[1][2] * m[2][0] + m[0][2] * m[1][0] * m[2][1] - m[0][2] * m[1][1] * m[2][0]) * inv_det;

        Some(inv)
    }
}

impl Mul for Mat4 {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        let mut result = Self::zero();
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    result.data[i][j] += self.data[k][j] * other.data[i][k];
                }
            }
        }
        result
    }
}

impl Mul<Vec4> for Mat4 {
    type Output = Vec4;

    fn mul(self, vec: Vec4) -> Vec4 {
        Vec4::new(
            self.data[0][0] * vec.x + self.data[1][0] * vec.y + self.data[2][0] * vec.z + self.data[3][0] * vec.w,
            self.data[0][1] * vec.x + self.data[1][1] * vec.y + self.data[2][1] * vec.z + self.data[3][1] * vec.w,
            self.data[0][2] * vec.x + self.data[1][2] * vec.y + self.data[2][2] * vec.z + self.data[3][2] * vec.w,
            self.data[0][3] * vec.x + self.data[1][3] * vec.y + self.data[2][3] * vec.z + self.data[3][3] * vec.w,
        )
    }
}

impl Index<usize> for Mat4 {
    type Output = [f32; 4];

    fn index(&self, index: usize) -> &[f32; 4] {
        &self.data[index]
    }
}

impl IndexMut<usize> for Mat4 {
    fn index_mut(&mut self, index: usize) -> &mut [f32; 4] {
        &mut self.data[index]
    }
}

impl fmt::Display for Mat4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "[{}, {}, {}, {}]", self.data[0][0], self.data[1][0], self.data[2][0], self.data[3][0])?;
        writeln!(f, "[{}, {}, {}, {}]", self.data[0][1], self.data[1][1], self.data[2][1], self.data[3][1])?;
        writeln!(f, "[{}, {}, {}, {}]", self.data[0][2], self.data[1][2], self.data[2][2], self.data[3][2])?;
        write!(f, "[{}, {}, {}, {}]", self.data[0][3], self.data[1][3], self.data[2][3], self.data[3][3])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mat4_identity() {
        let identity = Mat4::identity();
        assert_eq!(identity * Vec4::new(1.0, 2.0, 3.0, 4.0), Vec4::new(1.0, 2.0, 3.0, 4.0));
    }

    #[test]
    fn test_mat4_translate() {
        let translate = Mat4::translate(Vec3::new(1.0, 2.0, 3.0));
        let result = translate * Vec4::new(0.0, 0.0, 0.0, 1.0);
        assert_eq!(result, Vec4::new(1.0, 2.0, 3.0, 1.0));
    }

    #[test]
    fn test_mat4_scale() {
        let scale = Mat4::scale(Vec3::new(2.0, 3.0, 4.0));
        let result = scale * Vec4::new(1.0, 1.0, 1.0, 1.0);
        assert_eq!(result, Vec4::new(2.0, 3.0, 4.0, 1.0));
    }

    #[test]
    fn test_mat4_rotate_x() {
        let rotate = Mat4::rotate_x(std::f32::consts::PI / 2.0);
        let result = rotate * Vec4::new(0.0, 1.0, 0.0, 1.0);
        assert!(super::approx_eq(result.x, 0.0));
        assert!(super::approx_eq(result.y, 0.0));
        assert!(super::approx_eq(result.z, 1.0));
    }

    #[test]
    fn test_mat4_transpose() {
        let matrix = Mat4::new([
            [1.0, 2.0, 3.0, 4.0],
            [5.0, 6.0, 7.0, 8.0],
            [9.0, 10.0, 11.0, 12.0],
            [13.0, 14.0, 15.0, 16.0],
        ]);
        let transpose = matrix.transpose();
        assert_eq!(transpose[0][1], 2.0);
        assert_eq!(transpose[1][0], 5.0);
    }

    #[test]
    fn test_mat4_perspective() {
        let perspective = Mat4::perspective(90.0, 16.0/9.0, 0.1, 100.0);
        assert_ne!(perspective, Mat4::zero());
        assert_ne!(perspective.determinant(), 0.0);
    }

    #[test]
    fn test_mat4_orthographic() {
        let ortho = Mat4::orthographic(-1.0, 1.0, -1.0, 1.0, 0.1, 100.0);
        assert_ne!(ortho, Mat4::zero());
    }

    #[test]
    fn test_mat4_look_at() {
        let eye = Vec3::new(0.0, 0.0, 5.0);
        let target = Vec3::new(0.0, 0.0, 0.0);
        let up = Vec3::new(0.0, 1.0, 0.0);
        let look_at = Mat4::look_at(eye, target, up);
        assert_ne!(look_at, Mat4::zero());
    }
}