//! 算法库模块
//!
//! 提供游戏开发中常用的数学算法和生成算法

use super::{Vec2, Vec3, Vec4, Mat4, Quat, EPSILON};
use std::collections::{HashMap, HashSet, VecDeque};

/// 随机数生成器
pub mod random {
    use super::*;

    /// 伪随机数生成器状态
    pub struct Random {
        seed: u64,
    }

    impl Random {
        /// 创建新的随机数生成器
        pub fn new(seed: u64) -> Self {
            Self { seed }
        }

        /// 生成下一个随机数
        fn next(&mut self) -> u64 {
            self.seed = self.seed.wrapping_mul(1103515245).wrapping_add(12345);
            self.seed
        }

        /// 生成0.0到1.0之间的浮点数
        pub fn next_f32(&mut self) -> f32 {
            const SCALE: f64 = 1.0 / (u64::MAX as f64 + 1.0);
            (self.next() as f64 * SCALE) as f32
        }

        /// 生成指定范围内的浮点数
        pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
            min + (max - min) * self.next_f32()
        }

        /// 生成随机整数
        pub fn next_u32(&mut self) -> u32 {
            self.next() as u32
        }

        /// 生成指定范围内的整数
        pub fn range_u32(&mut self, min: u32, max: u32) -> u32 {
            min + (self.next_u32() % (max - min + 1))
        }

        /// 生成随机向量
        pub fn random_vec2(&mut self) -> Vec2 {
            Vec2::new(self.next_f32(), self.next_f32())
        }

        /// 生成单位圆内的随机点
        pub fn random_in_unit_circle(&mut self) -> Vec2 {
            let angle = self.next_f32() * std::f32::consts::TAU;
            let radius = self.next_f32().sqrt();
            Vec2::new(angle.cos() * radius, angle.sin() * radius)
        }

        /// 生成单位球内的随机点
        pub fn random_in_unit_sphere(&mut self) -> Vec3 {
            loop {
                let v = Vec3::new(
                    self.range_f32(-1.0, 1.0),
                    self.range_f32(-1.0, 1.0),
                    self.range_f32(-1.0, 1.0),
                );
                if v.length_squared() <= 1.0 {
                    return v;
                }
            }
        }

        /// 生成球面上的随机点
        pub fn random_on_unit_sphere(&mut self) -> Vec3 {
            let phi = self.range_f32(0.0, std::f32::consts::TAU);
            let theta = (2.0 * self.next_f32() - 1.0).acos();

            Vec3::new(
                phi.sin() * theta.sin(),
                theta.cos(),
                phi.cos() * theta.sin(),
            )
        }

        /// 生成随机四元数
        pub fn random_quaternion(&mut self) -> Quat {
            let u = self.next_f32();
            let v = self.next_f32();
            let w = self.next_f32();

            let r1 = (2.0 * u - 1.0).sqrt();
            let r2 = (2.0 * v - 1.0).sqrt();
            let r3 = (2.0 * w - 1.0).sqrt();

            Quat::new(
                (phi.sin() * r1),
                (phi.cos() * r1),
                (2.0 * v - 1.0) * r2,
                (2.0 * w - 1.0) * r3,
            )
        }

        /// 生成随机布尔值
        pub fn random_bool(&mut self, probability: f32) -> bool {
            self.next_f32() < probability
        }

        /// 从列表中随机选择元素
        pub fn choose<T>(&mut self, items: &[T]) -> Option<&T> {
            if items.is_empty() {
                None
            } else {
                let index = self.range_u32(0, items.len() as u32 - 1) as usize;
                Some(&items[index])
            }
        }

        /// 打乱向量顺序
        pub fn shuffle<T>(&mut self, items: &mut [T]) {
            for i in (1..items.len()).rev() {
                let j = self.range_u32(0, i as u32) as usize;
                items.swap(i, j);
            }
        }
    }

    impl Default for Random {
        fn default() -> Self {
            use std::time::{SystemTime, UNIX_EPOCH};
            let seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
            Self::new(seed)
        }
    }
}

/// 噪声生成算法
pub mod noise {
    use super::*;

    /// Perlin噪声生成器
    pub struct PerlinNoise {
        permutations: [usize; 512],
        gradients: Vec<Vec3>,
    }

    impl PerlinNoise {
        /// 创建新的Perlin噪声生成器
        pub fn new(seed: u64) -> Self {
            let mut random = random::Random::new(seed);

            // 生成置换表
            let mut permutations = [0; 512];
            for i in 0..256 {
                permutations[i] = i;
                permutations[i + 256] = i;
            }
            random.shuffle(&mut permutations[0..256]);

            // 生成梯度向量
            let mut gradients = Vec::new();
            for _ in 0..256 {
                let theta = random.range_f32(0.0, std::f32::consts::TAU);
                gradients.push(Vec3::new(theta.cos(), theta.sin(), 0.0));
            }

            Self {
                permutations,
                gradients,
            }
        }

        /// 生成1D Perlin噪声
        pub fn noise1d(&self, x: f32) -> f32 {
            let x0 = x.floor() as i32;
            let x1 = x0 + 1;

            let t = x - x0 as f32;
            let u = fade(t);

            let p0 = self.permutations[(x0 & 255) as usize];
            let p1 = self.permutations[(x1 & 255) as usize];

            let g0 = self.gradients[p0 & 255];
            let g1 = self.gradients[p1 & 255];

            let n0 = g0.x * (x - x0 as f32);
            let n1 = g1.x * (x - x1 as f32);

            lerp(n0, n1, u)
        }

        /// 生成2D Perlin噪声
        pub fn noise2d(&self, x: f32, y: f32) -> f32 {
            let x0 = x.floor() as i32;
            let y0 = y.floor() as i32;
            let x1 = x0 + 1;
            let y1 = y0 + 1;

            let tx = x - x0 as f32;
            let ty = y - y0 as f32;
            let u = fade(tx);
            let v = fade(ty);

            let p00 = self.permutations[(x0 & 255) as usize];
            let p01 = self.permutations[(x1 & 255) as usize];
            let p10 = self.permutations[((x0 & 255) + (y0 & 255)) as usize];
            let p11 = self.permutations[((x1 & 255) + (y1 & 255)) as usize];

            let g00 = self.gradients[p00 & 255];
            let g01 = self.gradients[p01 & 255];
            let g10 = self.gradients[p10 & 255];
            let g11 = self.gradients[p11 & 255];

            let n00 = g00.dot(Vec3::new(tx, ty, 0.0));
            let n01 = g01.dot(Vec3::new(tx - 1.0, ty, 0.0));
            let n10 = g10.dot(Vec3::new(tx, ty - 1.0, 0.0));
            let n11 = g11.dot(Vec3::new(tx - 1.0, ty - 1.0, 0.0));

            let nx0 = lerp(n00, n01, u);
            let nx1 = lerp(n10, n11, u);

            lerp(nx0, nx1, v)
        }

        /// 生成3D Perlin噪声
        pub fn noise3d(&self, x: f32, y: f32, z: f32) -> f32 {
            let x0 = x.floor() as i32;
            let y0 = y.floor() as i32;
            let z0 = z.floor() as i32;
            let x1 = x0 + 1;
            let y1 = y0 + 1;
            let z1 = z0 + 1;

            let tx = x - x0 as f32;
            let ty = y - y0 as f32;
            let tz = z - z0 as f32;
            let u = fade(tx);
            let v = fade(ty);
            let w = fade(tz);

            let p000 = self.permutations[(x0 & 255) as usize];
            let p001 = self.permutations[(x1 & 255) as usize];
            let p010 = self.permutations[((x0 & 255) + (y0 & 255)) as usize];
            let p011 = self.permutations[((x1 & 255) + (y1 & 255)) as usize];
            let p100 = self.permutations[((x0 & 255) + (z0 & 255)) as usize];
            let p101 = self.permutations[((x1 & 255) + (z1 & 255)) as usize];
            let p110 = self.permutations[((x0 & 255) + (y0 & 255) + (z0 & 255)) as usize];
            let p111 = self.permutations[((x1 & 255) + (y1 & 255) + (z1 & 255)) as usize];

            let g000 = self.gradients[p000 & 255];
            let g001 = self.gradients[p001 & 255];
            let g010 = self.gradients[p010 & 255];
            let g011 = self.gradients[p011 & 255];
            let g100 = self.gradients[p100 & 255];
            let g101 = self.gradients[p101 & 255];
            let g110 = self.gradients[p110 & 255];
            let g111 = self.gradients[p111 & 255];

            let n000 = g000.dot(Vec3::new(tx, ty, tz));
            let n001 = g001.dot(Vec3::new(tx - 1.0, ty, tz));
            let n010 = g010.dot(Vec3::new(tx, ty - 1.0, tz));
            let n011 = g011.dot(Vec3::new(tx - 1.0, ty - 1.0, tz));
            let n100 = g100.dot(Vec3::new(tx, ty, tz - 1.0));
            let n101 = g101.dot(Vec3::new(tx - 1.0, ty, tz - 1.0));
            let n110 = g110.dot(Vec3::new(tx, ty - 1.0, tz - 1.0));
            let n111 = g111.dot(Vec3::new(tx - 1.0, ty - 1.0, tz - 1.0));

            let nx00 = lerp(n000, n001, u);
            let nx01 = lerp(n010, n011, u);
            let nx10 = lerp(n100, n101, u);
            let nx11 = lerp(n110, n111, u);

            let nxy0 = lerp(nx00, nx01, v);
            let nxy1 = lerp(nx10, nx11, v);

            lerp(nxy0, nxy1, w)
        }

        /// 生成分形噪声（多个八度叠加）
        pub fn fractal_noise2d(&self, x: f32, y: f32, octaves: usize, persistence: f32) -> f32 {
            let mut value = 0.0;
            let mut amplitude = 1.0;
            let mut frequency = 1.0;
            let mut max_value = 0.0;

            for _ in 0..octaves {
                value += self.noise2d(x * frequency, y * frequency) * amplitude;
                max_value += amplitude;
                amplitude *= persistence;
                frequency *= 2.0;
            }

            value / max_value
        }

        /// 生成湍流噪声
        pub fn turbulence2d(&self, x: f32, y: f32, octaves: usize) -> f32 {
            let mut value = 0.0;
            let mut frequency = 1.0;

            for _ in 0..octaves {
                value += self.noise2d(x * frequency, y * frequency).abs() / frequency;
                frequency *= 2.0;
            }

            value
        }
    }

    /// 淡化函数（平滑插值）
    fn fade(t: f32) -> f32 {
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    }

    impl Default for PerlinNoise {
        fn default() -> Self {
            Self::new(0)
        }
    }

    /// Simplex噪声生成器
    pub struct SimplexNoise {
        perm: [usize; 512],
        perm_mod12: [usize; 512],
    }

    impl SimplexNoise {
        /// 创建新的Simplex噪声生成器
        pub fn new(seed: u64) -> Self {
            let mut random = random::Random::new(seed);
            let mut perm = [0; 512];

            for i in 0..256 {
                perm[i] = i;
                perm[i + 256] = i;
            }

            random.shuffle(&mut perm[0..256]);

            let mut perm_mod12 = [0; 512];
            for i in 0..512 {
                perm_mod12[i] = perm[i] % 12;
            }

            Self { perm, perm_mod12 }
        }

        /// 生成2D Simplex噪声
        pub fn noise2d(&self, x: f32, y: f32) -> f32 {
            const F2: f32 = 0.5 * (std::f32::consts::SQRT_3 - 1.0);
            const G2: f32 = (3.0 - std::f32::consts::SQRT_3) / 6.0;

            let s = (x + y) * F2;
            let i = (x + s).floor() as i32;
            let j = (y + s).floor() as i32;

            let t = (i + j) as f32 * G2;
            let x0 = i as f32 - t;
            let y0 = j as f32 - t;
            let x0 = x - x0;
            let y0 = y - y0;

            let i1 = if x0 > y0 { 1 } else { 0 };
            let j1 = if x0 > y0 { 0 } else { 1 };

            let x1 = x0 - i1 as f32 + G2;
            let y1 = y0 - j1 as f32 + G2;
            let x2 = x0 - 1.0 + 2.0 * G2;
            let y2 = y0 - 1.0 + 2.0 * G2;

            let ii = i & 255;
            let jj = j & 255;
            let gi0 = self.perm_mod12[ii + self.perm[jj] as usize];
            let gi1 = self.perm_mod12[ii + i1 + self.perm[jj + j1] as usize];
            let gi2 = self.perm_mod12[ii + 1 + self.perm[jj + 1] as usize];

            let mut n0 = 0.0;
            let mut n1 = 0.0;
            let mut n2 = 0.0;

            let t0 = 0.5 - x0 * x0 - y0 * y0;
            if t0 >= 0.0 {
                let t0 = t0 * t0;
                n0 = t0 * t0 * dot2d(gi0, x0, y0);
            }

            let t1 = 0.5 - x1 * x1 - y1 * y1;
            if t1 >= 0.0 {
                let t1 = t1 * t1;
                n1 = t1 * t1 * dot2d(gi1, x1, y1);
            }

            let t2 = 0.5 - x2 * x2 - y2 * y2;
            if t2 >= 0.0 {
                let t2 = t2 * t2;
                n2 = t2 * t2 * dot2d(gi2, x2, y2);
            }

            70.0 * (n0 + n1 + n2)
        }

        /// 生成3D Simplex噪声
        pub fn noise3d(&self, x: f32, y: f32, z: f32) -> f32 {
            const F3: f32 = 1.0 / 3.0;
            const G3: f32 = 1.0 / 6.0;

            let s = (x + y + z) * F3;
            let i = (x + s).floor() as i32;
            let j = (y + s).floor() as i32;
            let k = (z + s).floor() as i32;

            let t = (i + j + k) as f32 * G3;
            let x0 = i as f32 - t;
            let y0 = j as f32 - t;
            let z0 = k as f32 - t;
            let x0 = x - x0;
            let y0 = y - y0;
            let z0 = z - z0;

            let i1 = if x0 >= y0 {
                if y0 >= z0 { 1 } else if x0 >= z0 { 1 } else { 0 }
            } else {
                if y0 < z0 { 2 } else if x0 < z0 { 2 } else { 0 }
            };

            let j1 = if y0 >= z0 {
                if x0 >= y0 { 1 } else if x0 >= z0 { 1 } else { 0 }
            } else {
                if y0 < z0 { 2 } else if x0 < z0 { 2 } else { 0 }
            };

            let k1 = if z0 >= x0 {
                if y0 >= z0 { 1 } else if x0 >= y0 { 1 } else { 0 }
            } else {
                if z0 < y0 { 2 } else if x0 < y0 { 2 } else { 0 }
            };

            let x1 = x0 - i1 as f32 + G3;
            let y1 = y0 - j1 as f32 + G3;
            let z1 = z0 - k1 as f32 + G3;
            let x2 = x0 - 1.0 + 2.0 * G3;
            let y2 = y0 - 1.0 + 2.0 * G3;
            let z2 = z0 - 1.0 + 2.0 * G3;
            let x3 = x0 - 1.0 + 3.0 * G3;
            let y3 = y0 - 1.0 + 3.0 * G3;
            let z3 = z0 - 1.0 + 3.0 * G3;

            // 计算梯度贡献
            let n0 = calculate_gradient_contribution(gi0, x0, y0, z0);
            let n1 = calculate_gradient_contribution(gi1, x1, y1, z1);
            let n2 = calculate_gradient_contribution(gi2, x2, y2, z2);
            let n3 = calculate_gradient_contribution(gi3, x3, y3, z3);

            32.0 * (n0 + n1 + n2 + n3)
        }
    }

    /// 计算2D梯度点积
    fn dot2d(grad: usize, x: f32, y: f32) -> f32 {
        match grad {
            0 => x + y,
            1 => -x + y,
            2 => x - y,
            3 => -x - y,
            4 => x,
            5 => -x,
            6 => y,
            7 => -y,
            8 => 0.0,
            9 => -x,
            10 => -y,
            _ => 0.0,
        }
    }

    /// 计算梯度贡献（用于3D Simplex噪声）
    fn calculate_gradient_contribution(grad: usize, x: f32, y: f32, z: f32) -> f32 {
        let t = 0.5 - x * x - y * y - z * z;
        if t < 0.0 {
            0.0
        } else {
            let t = t * t;
            t * t * dot3d(grad, x, y, z)
        }
    }

    /// 计算3D梯度点积
    fn dot3d(grad: usize, x: f32, y: f32, z: f32) -> f32 {
        match grad {
            0 => x + y,
            1 => -x + y,
            2 => x - y,
            3 => -x - y,
            4 => x + z,
            5 => -x + z,
            6 => x - z,
            7 => -x - z,
            8 => y + z,
            9 => -y + z,
            10 => y - z,
            11 => -y - z,
            _ => 0.0,
        }
    }

    impl Default for SimplexNoise {
        fn default() -> Self {
            Self::new(0)
        }
    }
}

/// 路径查找算法
pub mod pathfinding {
    use super::*;

    /// A*路径查找算法
    pub struct AStar {
        open_set: VecDeque<(usize, usize)>,
        closed_set: HashSet<(usize, usize)>,
        came_from: HashMap<(usize, usize), (usize, usize)>,
        g_score: HashMap<(usize, usize), f32>,
        f_score: HashMap<(usize, usize), f32>,
    }

    impl AStar {
        pub fn new() -> Self {
            Self {
                open_set: VecDeque::new(),
                closed_set: HashSet::new(),
                came_from: HashMap::new(),
                g_score: HashMap::new(),
                f_score: HashMap::new(),
            }
        }

        /// 查找路径
        pub fn find_path<F>(
            &mut self,
            start: (usize, usize),
            goal: (usize, usize),
            is_walkable: F,
            heuristic: fn((usize, usize), (usize, usize)) -> f32,
        ) -> Option<Vec<(usize, usize)>>
        where
            F: Fn((usize, usize)) -> bool,
        {
            self.clear();

            if !is_walkable(start) || !is_walkable(goal) {
                return None;
            }

            self.open_set.push_back(start);
            self.g_score.insert(start, 0.0);
            self.f_score.insert(start, heuristic(start, goal));

            while let Some(current) = self.open_set.pop_front() {
                if current == goal {
                    return Some(self.reconstruct_path(current));
                }

                self.closed_set.insert(current);

                // 检查邻居节点
                for neighbor in self.get_neighbors(current) {
                    if self.closed_set.contains(&neighbor) || !is_walkable(neighbor) {
                        continue;
                    }

                    let tentative_g_score = self.g_score[&current] + 1.0;

                    if !self.open_set.contains(&neighbor) {
                        self.open_set.push_back(neighbor);
                    } else if tentative_g_score >= *self.g_score.get(&neighbor).unwrap_or(&f32::INFINITY) {
                        continue;
                    }

                    self.came_from.insert(neighbor, current);
                    self.g_score.insert(neighbor, tentative_g_score);
                    self.f_score.insert(neighbor, tentative_g_score + heuristic(neighbor, goal));
                }

                // 保持开放集合按f_score排序
                self.open_set.make_contiguous();
                self.open_set.sort_by(|a, b| {
                    self.f_score.get(a).unwrap_or(&f32::INFINITY)
                        .partial_cmp(self.f_score.get(b).unwrap_or(&f32::INFINITY))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            }

            None
        }

        /// 获取邻居节点
        fn get_neighbors(&self, pos: (usize, usize)) -> Vec<(usize, usize)> {
            let (x, y) = pos;
            vec![
                (x + 1, y),
                (x, y + 1),
                (x.saturating_sub(1), y),
                (x, y.saturating_sub(1)),
                (x + 1, y + 1),
                (x + 1, y.saturating_sub(1)),
                (x.saturating_sub(1), y + 1),
                (x.saturating_sub(1), y.saturating_sub(1)),
            ]
        }

        /// 重建路径
        fn reconstruct_path(&self, current: (usize, usize)) -> Vec<(usize, usize)> {
            let mut path = vec![current];
            let mut current = current;

            while let Some(&prev) = self.came_from.get(&current) {
                path.push(prev);
                current = prev;
            }

            path.reverse();
            path
        }

        /// 清空搜索状态
        fn clear(&mut self) {
            self.open_set.clear();
            self.closed_set.clear();
            self.came_from.clear();
            self.g_score.clear();
            self.f_score.clear();
        }
    }

    /// 曼哈顿距离启发函数
    pub fn manhattan_heuristic(a: (usize, usize), b: (usize, usize)) -> f32 {
        let dx = (a.0 as f32 - b.0 as f32).abs();
        let dy = (a.1 as f32 - b.1 as f32).abs();
        dx + dy
    }

    /// 欧几里得距离启发函数
    pub fn euclidean_heuristic(a: (usize, usize), b: (usize, usize)) -> f32 {
        let dx = a.0 as f32 - b.0 as f32;
        let dy = a.1 as f32 - b.1 as f32;
        (dx * dx + dy * dy).sqrt()
    }

    /// 对角距离启发函数
    pub fn diagonal_heuristic(a: (usize, usize), b: (usize, usize)) -> f32 {
        let dx = (a.0 as f32 - b.0 as f32).abs();
        let dy = (a.1 as f32 - b.1 as f32).abs();
        (dx + dy) + (std::f32::consts::SQRT_2 - 2.0) * dx.min(dy)
    }
}

/// 几何算法
pub mod geometry {
    use super::*;

    /// 计算点到线段的距离
    pub fn point_to_line_distance(point: Vec2, line_start: Vec2, line_end: Vec2) -> f32 {
        let line_vec = line_end - line_start;
        let point_vec = point - line_start;

        let line_len = line_vec.length();
        if line_len < EPSILON {
            return point_vec.length();
        }

        let proj = point_vec.dot(line_vec) / line_len;
        let clamped_proj = proj.clamp(0.0, line_len);

        let closest_point = line_start + line_vec * (clamped_proj / line_len);
        (point - closest_point).length()
    }

    /// 计算点到三角形的距离
    pub fn point_to_triangle_distance(point: Vec3, triangle: [Vec3; 3]) -> f32 {
        // 这里应该实现完整的点到三角形距离计算
        // 暂时返回到第一个顶点的距离作为占位符
        (point - triangle[0]).length()
    }

    /// 计算两个球体的碰撞检测
    pub fn sphere_collision(center1: Vec3, radius1: f32, center2: Vec3, radius2: f32) -> bool {
        let distance = (center1 - center2).length();
        distance <= radius1 + radius2
    }

    /// 计算球体和平面的碰撞检测
    pub fn sphere_plane_collision(sphere_center: Vec3, sphere_radius: f32, plane_normal: Vec3, plane_distance: f32) -> bool {
        let distance = sphere_center.dot(plane_normal) - plane_distance;
        distance.abs() <= sphere_radius
    }

    /// 计算AABB包围盒碰撞检测
    pub fn aabb_collision(min1: Vec3, max1: Vec3, min2: Vec3, max2: Vec3) -> bool {
        !(max1.x < min2.x || min1.x > max2.x ||
          max1.y < min2.y || min1.y > max2.y ||
          max1.z < min2.z || min1.z > max2.z)
    }

    /// 计算线段和三角形的相交测试
    pub fn line_triangle_intersection(
        line_start: Vec3,
        line_end: Vec3,
        triangle: [Vec3; 3],
    ) -> Option<f32> {
        // Möller-Trumbore三角形相交算法
        let v0 = triangle[0];
        let v1 = triangle[1];
        let v2 = triangle[2];

        let edge1 = v1 - v0;
        let edge2 = v2 - v0;

        let h = line_end - line_start;
        let s = line_start - v0;

        let a = edge1.dot(h);
        if a.abs() < EPSILON {
            return None; // 射线平行于三角形
        }

        let f = 1.0 / a;
        let u = f * s.dot(h);

        if u < 0.0 || u > 1.0 {
            return None;
        }

        let q = s.cross(h);
        let v = f * edge2.dot(q);

        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        let t = f * edge1.dot(q);

        if t > EPSILON && t < 1.0 {
            Some(t)
        } else {
            None
        }
    }

    /// 计算凸包（Graham扫描算法）
    pub fn convex_hull(points: &[Vec2]) -> Vec<Vec2> {
        if points.len() < 3 {
            return points.to_vec();
        }

        // 找到最低点
        let mut min_y = points[0].y;
        let mut min_index = 0;

        for (i, point) in points.iter().enumerate() {
            if point.y < min_y || (point.y == min_y && point.x < points[min_index].x) {
                min_y = point.y;
                min_index = i;
            }
        }

        // 以最低点为基准排序
        let mut sorted_points = points.to_vec();
        sorted_points.swap(0, min_index);

        let pivot = sorted_points[0];
        sorted_points[1..].sort_by(|a, b| {
            let angle_a = (a.y - pivot.y).atan2(a.x - pivot.x);
            let angle_b = (b.y - pivot.y).atan2(b.x - pivot.x);
            angle_a.partial_cmp(&angle_b).unwrap_or(std::cmp::Ordering::Equal)
        });

        // 构建凸包
        let mut hull = vec![sorted_points[0], sorted_points[1]];

        for i in 2..sorted_points.len() {
            while hull.len() >= 2 {
                let p1 = hull[hull.len() - 2];
                let p2 = hull[hull.len() - 1];
                let p3 = sorted_points[i];

                if (p2 - p1).cross(p3 - p1) > 0.0 {
                    break;
                }
                hull.pop();
            }
            hull.push(sorted_points[i]);
        }

        hull
    }

    /// 计算多边形面积
    pub fn polygon_area(points: &[Vec2]) -> f32 {
        if points.len() < 3 {
            return 0.0;
        }

        let mut area = 0.0;
        let n = points.len();

        for i in 0..n {
            let j = (i + 1) % n;
            area += points[i].x * points[j].y;
            area -= points[j].x * points[i].y;
        }

        area.abs() / 2.0
    }

    /// 检查点是否在多边形内（射线投射算法）
    pub fn point_in_polygon(point: Vec2, polygon: &[Vec2]) -> bool {
        if polygon.len() < 3 {
            return false;
        }

        let mut inside = false;
        let n = polygon.len();

        for i in 0..n {
            let j = (i + 1) % n;
            let pi = polygon[i];
            let pj = polygon[j];

            if ((pi.y > point.y) != (pj.y > point.y)) &&
               (point.x < (pj.x - pi.x) * (point.y - pi.y) / (pj.y - pi.y) + pi.x) {
                inside = !inside;
            }
        }

        inside
    }

    /// 计算两个向量的叉积
    pub fn cross_product_2d(a: Vec2, b: Vec2) -> f32 {
        a.x * b.y - a.y * b.x
    }

    /// 计算向量夹角
    pub fn angle_between_vectors(a: Vec3, b: Vec3) -> f32 {
        let dot = a.dot(b);
        let len_a = a.length();
        let len_b = b.length();

        if len_a == 0.0 || len_b == 0.0 {
            0.0
        } else {
            (dot / (len_a * len_b)).clamp(-1.0, 1.0).acos()
        }
    }

    /// 计算三角形法线
    pub fn triangle_normal(v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3 {
        let edge1 = v1 - v0;
        let edge2 = v2 - v0;
        edge1.cross(edge2).normalize()
    }

    /// 计算多边形法线
    pub fn polygon_normal(vertices: &[Vec3]) -> Vec3 {
        if vertices.len() < 3 {
            return Vec3::zero();
        }

        let mut normal = Vec3::zero();

        for i in 0..vertices.len() {
            let j = (i + 1) % vertices.len();
            normal += (vertices[i] - vertices[0]).cross(vertices[j] - vertices[0]);
        }

        normal.normalize()
    }
}

/// 插值算法
pub mod interpolation {
    use super::*;

    /// 线性插值
    pub fn lerp<T>(a: T, b: T, t: f32) -> T
    where
        T: std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T> + std::ops::Add<Output = T> + Copy,
    {
        a + (b - a) * t.clamp(0.0, 1.0)
    }

    /// 双线性插值
    pub fn bilinear_lerp(a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32) -> f32 {
        let top = lerp(a, b, tx);
        let bottom = lerp(c, d, tx);
        lerp(top, bottom, ty)
    }

    /// 三线性插值
    pub fn trilinear_lerp(
        a: f32, b: f32, c: f32, d: f32,
        e: f32, f: f32, g: f32, h: f32,
        tx: f32, ty: f32, tz: f32,
    ) -> f32 {
        let top_front = bilinear_lerp(a, b, c, d, tx, ty);
        let bottom_front = bilinear_lerp(e, f, g, h, tx, ty);
        lerp(top_front, bottom_front, tz)
    }

    /// 球面线性插值（四元数）
    pub fn slerp(q1: Quat, q2: Quat, t: f32) -> Quat {
        let t = t.clamp(0.0, 1.0);

        let dot = q1.dot(q2);

        // 处理负角度
        let (q1, q2) = if dot < 0.0 {
            (-q1, q2)
        } else {
            (q1, q2)
        };

        let dot = dot.clamp(-1.0, 1.0);
        let theta = dot.acos();

        if theta.abs() < EPSILON {
            return q1;
        }

        let sin_theta = theta.sin();
        let scale1 = ((1.0 - t) * theta).sin() / sin_theta;
        let scale2 = (t * theta).sin() / sin_theta;

        q1 * scale1 + q2 * scale2
    }

    /// 贝塞尔曲线插值
    pub fn bezier_curve(points: &[Vec2], t: f32) -> Vec2 {
        let t = t.clamp(0.0, 1.0);
        let n = points.len() - 1;

        let mut result = Vec2::zero();

        for (i, point) in points.iter().enumerate() {
            let coefficient = binomial_coefficient(n, i) as f32 * t.powi(i as i32) * (1.0 - t).powi((n - i) as i32);
            result += *point * coefficient;
        }

        result
    }

    /// 埃尔米特插值
    pub fn hermite_interpolation(p0: Vec2, p1: Vec2, t0: Vec2, t1: Vec2, t: f32) -> Vec2 {
        let t = t.clamp(0.0, 1.0);
        let t2 = t * t;
        let t3 = t2 * t;

        let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
        let h10 = t3 - 2.0 * t2 + t;
        let h01 = -2.0 * t3 + 3.0 * t2;
        let h11 = t3 - t2;

        p0 * h00 + t0 * h10 + p1 * h01 + t1 * h11
    }

    /// 计算二项式系数
    fn binomial_coefficient(n: usize, k: usize) -> usize {
        if k > n {
            0
        } else {
            (1..=k).fold(1, |acc, i| acc * (n - k + i) / i)
        }
    }
}

/// 数学常数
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_random_generation() {
        let mut random = random::Random::new(12345);

        let f32_val = random.next_f32();
        assert!(f32_val >= 0.0 && f32_val <= 1.0);

        let range_val = random.range_f32(-1.0, 1.0);
        assert!(range_val >= -1.0 && range_val <= 1.0);

        let vec2 = random.random_vec2();
        assert!(vec2.length() <= std::f32::consts::SQRT_2);
    }

    #[test]
    fn test_perlin_noise() {
        let noise = noise::PerlinNoise::new(12345);

        let n1 = noise.noise1d(0.5);
        assert!(n1 >= -1.0 && n1 <= 1.0);

        let n2 = noise.noise2d(0.5, 0.5);
        assert!(n2 >= -1.0 && n2 <= 1.0);

        let n3 = noise.noise3d(0.5, 0.5, 0.5);
        assert!(n3 >= -1.0 && n3 <= 1.0);
    }

    #[test]
    fn test_a_star_pathfinding() {
        let mut astar = pathfinding::AStar::new();

        // 创建简单的可行走性函数（所有点都可行走）
        let is_walkable = |_: (usize, usize)| true;

        let start = (0, 0);
        let goal = (5, 5);

        let path = astar.find_path(start, goal, is_walkable, pathfinding::manhattan_heuristic);

        assert!(path.is_some());
        let path = path.unwrap();
        assert!(!path.is_empty());
        assert_eq!(path[0], start);
        assert_eq!(path[path.len() - 1], goal);
    }

    #[test]
    fn test_geometry_calculations() {
        let point = Vec2::new(0.0, 1.0);
        let line_start = Vec2::new(0.0, 0.0);
        let line_end = Vec2::new(2.0, 0.0);

        let distance = geometry::point_to_line_distance(point, line_start, line_end);
        assert!(distance > 0.0);

        let sphere1 = (Vec3::new(0.0, 0.0, 0.0), 1.0);
        let sphere2 = (Vec3::new(2.0, 0.0, 0.0), 1.0);

        assert!(geometry::sphere_collision(sphere1.0, sphere1.1, sphere2.0, sphere2.1));
    }

    #[test]
    fn test_interpolation() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(1.0, 1.0);

        let result = interpolation::lerp(a, b, 0.5);
        assert_eq!(result, Vec2::new(0.5, 0.5));

        let bilinear = interpolation::bilinear_lerp(0.0, 1.0, 2.0, 3.0, 0.5, 0.5);
        assert_eq!(bilinear, 1.5);
    }

    #[test]
    fn test_convex_hull() {
        let points = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, 1.0),
            Vec2::new(0.5, 0.5),
        ];

        let hull = geometry::convex_hull(&points);
        assert!(hull.len() <= points.len());
    }
}