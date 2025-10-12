//! 算法库模块
//!
//! 提供游戏开发中常用的算法，包括噪声生成、路径查找、几何计算等

use crate::math::{Vec2, Vec3, Vec4, Mat4};
use std::collections::{HashMap, HashSet, BinaryHeap};

/// 噪声生成器
pub struct NoiseGenerator {
    /// 种子
    seed: u32,
    /// 八度数
    octaves: u32,
    /// 持久度
    persistence: f32,
    /// 频率缩放
    scale: f32,
}

/// Perlin噪声实现
pub struct PerlinNoise {
    /// 置换表
    permutation: Vec<usize>,
    /// 梯度向量
    gradients: Vec<Vec3>,
}

/// Simplex噪声实现
pub struct SimplexNoise {
    /// 置换表
    permutation: Vec<usize>,
}

/// 路径查找算法
pub struct Pathfinding {
    /// 启发函数类型
    heuristic: HeuristicType,
}

/// 启发函数类型
#[derive(Debug, Clone)]
pub enum HeuristicType {
    /// 曼哈顿距离
    Manhattan,
    /// 欧几里得距离
    Euclidean,
    /// 切比雪夫距离
    Chebyshev,
    /// 对角距离
    Diagonal,
}

/// 几何算法
pub struct GeometryAlgorithms;

/// 插值算法
pub struct InterpolationAlgorithms;

/// 随机算法
pub struct RandomAlgorithms;

/// 路径节点
#[derive(Debug, Clone, PartialEq)]
pub struct PathNode {
    /// 位置
    pub position: Vec2,
    /// G成本（从起点到当前节点的成本）
    pub g_cost: f32,
    /// H成本（从当前节点到终点的启发成本）
    pub h_cost: f32,
    /// F成本（G + H）
    pub f_cost: f32,
    /// 父节点索引
    pub parent: Option<usize>,
}

/// 路径结果
#[derive(Debug, Clone)]
pub struct PathResult {
    /// 路径点列表
    pub points: Vec<Vec2>,
    /// 路径长度
    pub length: f32,
    /// 是否找到路径
    pub found: bool,
    /// 搜索的节点数量
    pub nodes_searched: usize,
}

/// 多边形
#[derive(Debug, Clone)]
pub struct Polygon {
    /// 顶点列表
    pub vertices: Vec<Vec2>,
    /// 是否闭合
    pub closed: bool,
}

/// 三角形
#[derive(Debug, Clone)]
pub struct Triangle {
    /// 三个顶点
    pub vertices: [Vec2; 3],
}

/// 包围盒
#[derive(Debug, Clone)]
pub struct BoundingBox {
    /// 最小点
    pub min: Vec2,
    /// 最大点
    pub max: Vec2,
}

/// 圆形
#[derive(Debug, Clone)]
pub struct Circle {
    /// 中心点
    pub center: Vec2,
    /// 半径
    pub radius: f32,
}

/// 线段
#[derive(Debug, Clone)]
pub struct LineSegment {
    /// 起点
    pub start: Vec2,
    /// 终点
    pub end: Vec2,
}

impl NoiseGenerator {
    /// 创建新的噪声生成器
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            octaves: 4,
            persistence: 0.5,
            scale: 0.1,
        }
    }

    /// 设置八度数
    pub fn set_octaves(&mut self, octaves: u32) {
        self.octaves = octaves;
    }

    /// 设置持久度
    pub fn set_persistence(&mut self, persistence: f32) {
        self.persistence = persistence.clamp(0.0, 1.0);
    }

    /// 设置缩放
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale.max(0.001);
    }

    /// 生成2D Perlin噪声
    pub fn perlin_noise_2d(&self, x: f32, y: f32) -> f32 {
        let mut noise = 0.0;
        let mut amplitude = 1.0;
        let mut frequency = self.scale;
        let mut max_value = 0.0;

        for _ in 0..self.octaves {
            noise += self.perlin_2d(x * frequency, y * frequency) * amplitude;
            max_value += amplitude;
            amplitude *= self.persistence;
            frequency *= 2.0;
        }

        noise / max_value
    }

    /// 生成3D Perlin噪声
    pub fn perlin_noise_3d(&self, x: f32, y: f32, z: f32) -> f32 {
        let mut noise = 0.0;
        let mut amplitude = 1.0;
        let mut frequency = self.scale;
        let mut max_value = 0.0;

        for _ in 0..self.octaves {
            noise += self.perlin_3d(x * frequency, y * frequency, z * frequency) * amplitude;
            max_value += amplitude;
            amplitude *= self.persistence;
            frequency *= 2.0;
        }

        noise / max_value
    }

    /// 基础Perlin噪声2D
    fn perlin_2d(&self, x: f32, y: f32) -> f32 {
        let x0 = x.floor() as i32;
        let y0 = y.floor() as i32;
        let x1 = x0 + 1;
        let y1 = y0 + 1;

        let xs = self.interpolate(x - x0 as f32);
        let ys = self.interpolate(y - y0 as f32);

        let n0 = self.dot_grid_gradient_2d(x0, y0, x, y);
        let n1 = self.dot_grid_gradient_2d(x1, y0, x, y);
        let ix0 = self.lerp(n0, n1, xs);

        let n0 = self.dot_grid_gradient_2d(x0, y1, x, y);
        let n1 = self.dot_grid_gradient_2d(x1, y1, x, y);
        let ix1 = self.lerp(n0, n1, xs);

        self.lerp(ix0, ix1, ys)
    }

    /// 基础Perlin噪声3D
    fn perlin_3d(&self, x: f32, y: f32, z: f32) -> f32 {
        let x0 = x.floor() as i32;
        let y0 = y.floor() as i32;
        let z0 = z.floor() as i32;
        let x1 = x0 + 1;
        let y1 = y0 + 1;
        let z1 = z0 + 1;

        let xs = self.interpolate(x - x0 as f32);
        let ys = self.interpolate(y - y0 as f32);
        let zs = self.interpolate(z - z0 as f32);

        // 三线性插值
        let n000 = self.dot_grid_gradient_3d(x0, y0, z0, x, y, z);
        let n100 = self.dot_grid_gradient_3d(x1, y0, z0, x, y, z);
        let n010 = self.dot_grid_gradient_3d(x0, y1, z0, x, y, z);
        let n110 = self.dot_grid_gradient_3d(x1, y1, z0, x, y, z);
        let n001 = self.dot_grid_gradient_3d(x0, y0, z1, x, y, z);
        let n101 = self.dot_grid_gradient_3d(x1, y0, z1, x, y, z);
        let n011 = self.dot_grid_gradient_3d(x0, y1, z1, x, y, z);
        let n111 = self.dot_grid_gradient_3d(x1, y1, z1, x, y, z);

        let ix0 = self.lerp(n000, n100, xs);
        let ix1 = self.lerp(n010, n110, xs);
        let iy0 = self.lerp(ix0, ix1, ys);

        let ix0 = self.lerp(n001, n101, xs);
        let ix1 = self.lerp(n011, n111, xs);
        let iy1 = self.lerp(ix0, ix1, ys);

        self.lerp(iy0, iy1, zs)
    }

    /// 计算网格梯度点积（2D）
    fn dot_grid_gradient_2d(&self, ix: i32, iy: i32, x: f32, y: f32) -> f32 {
        let gradient = self.random_gradient_2d(ix, iy);
        let dx = x - ix as f32;
        let dy = y - iy as f32;
        dx * gradient.x + dy * gradient.y
    }

    /// 计算网格梯度点积（3D）
    fn dot_grid_gradient_3d(&self, ix: i32, iy: i32, iz: i32, x: f32, y: f32, z: f32) -> f32 {
        let gradient = self.random_gradient_3d(ix, iy, iz);
        let dx = x - ix as f32;
        let dy = y - iy as f32;
        let dz = z - iz as f32;
        dx * gradient.x + dy * gradient.y + dz * gradient.z
    }

    /// 随机梯度向量（2D）
    fn random_gradient_2d(&self, x: i32, y: i32) -> Vec2 {
        let hash = self.hash_2d(x, y) % 4;
        match hash {
            0 => Vec2::new(1.0, 0.0),
            1 => Vec2::new(-1.0, 0.0),
            2 => Vec2::new(0.0, 1.0),
            _ => Vec2::new(0.0, -1.0),
        }
    }

    /// 随机梯度向量（3D）
    fn random_gradient_3d(&self, x: i32, y: i32, z: i32) -> Vec3 {
        let hash = self.hash_3d(x, y, z) % 12;
        match hash {
            0 => Vec3::new(1.0, 1.0, 0.0),
            1 => Vec3::new(-1.0, 1.0, 0.0),
            2 => Vec3::new(1.0, -1.0, 0.0),
            3 => Vec3::new(-1.0, -1.0, 0.0),
            4 => Vec3::new(1.0, 0.0, 1.0),
            5 => Vec3::new(-1.0, 0.0, 1.0),
            6 => Vec3::new(1.0, 0.0, -1.0),
            7 => Vec3::new(-1.0, 0.0, -1.0),
            8 => Vec3::new(0.0, 1.0, 1.0),
            9 => Vec3::new(0.0, -1.0, 1.0),
            10 => Vec3::new(0.0, 1.0, -1.0),
            _ => Vec3::new(0.0, -1.0, -1.0),
        }
    }

    /// 哈希函数（2D）
    fn hash_2d(&self, x: i32, y: i32) -> u32 {
        let mut hash = self.seed;
        hash ^= x as u32;
        hash = hash.wrapping_mul(73856093);
        hash ^= y as u32;
        hash = hash.wrapping_mul(19349663);
        hash ^= hash >> 16;
        hash = hash.wrapping_mul(73856093);
        hash ^= hash >> 16;
        hash
    }

    /// 哈希函数（3D）
    fn hash_3d(&self, x: i32, y: i32, z: i32) -> u32 {
        let mut hash = self.seed;
        hash ^= x as u32;
        hash = hash.wrapping_mul(73856093);
        hash ^= y as u32;
        hash = hash.wrapping_mul(19349663);
        hash ^= z as u32;
        hash = hash.wrapping_mul(83492791);
        hash ^= hash >> 16;
        hash = hash.wrapping_mul(73856093);
        hash ^= hash >> 16;
        hash
    }

    /// 插值函数
    fn interpolate(&self, t: f32) -> f32 {
        // 使用平滑插值函数（smoothstep）
        t * t * (3.0 - 2.0 * t)
    }

    /// 线性插值
    fn lerp(&self, a: f32, b: f32, t: f32) -> f32 {
        a + t * (b - a)
    }
}

impl PerlinNoise {
    /// 创建新的Perlin噪声生成器
    pub fn new(seed: u32) -> Self {
        let mut permutation = (0..256).collect::<Vec<_>>();
        // 使用种子打乱置换表
        use rand::SeedableRng;
        use rand::seq::SliceRandom;
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed as u64);

        permutation.shuffle(&mut rng);

        // 复制一份以避免索引越界
        let mut full_permutation = permutation.clone();
        full_permutation.extend_from_slice(&permutation);

        // 生成梯度向量
        let gradients = generate_gradients();

        Self {
            permutation: full_permutation,
            gradients,
        }
    }

    /// 生成噪声值
    pub fn noise_2d(&self, x: f32, y: f32) -> f32 {
        let x0 = x.floor() as i32;
        let y0 = y.floor() as i32;
        let x1 = x0 + 1;
        let y1 = y0 + 1;

        let xs = self.fade(x - x0 as f32);
        let ys = self.fade(y - y0 as f32);

        let n0 = self.dot_grid_gradient(x0, y0, x, y);
        let n1 = self.dot_grid_gradient(x1, y0, x, y);
        let ix0 = self.lerp(n0, n1, xs);

        let n0 = self.dot_grid_gradient(x0, y1, x, y);
        let n1 = self.dot_grid_gradient(x1, y1, x, y);
        let ix1 = self.lerp(n0, n1, xs);

        self.lerp(ix0, ix1, ys)
    }

    /// 渐隐函数
    fn fade(&self, t: f32) -> f32 {
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    }

    /// 计算网格梯度点积
    fn dot_grid_gradient(&self, ix: i32, iy: i32, x: f32, y: f32) -> f32 {
        let gradient_index = self.permutation[(ix + self.permutation[iy as usize % 256]) as usize % 256];
        let gradient = &self.gradients[gradient_index % self.gradients.len()];

        let dx = x - ix as f32;
        let dy = y - iy as f32;

        dx * gradient.x + dy * gradient.y
    }
}

impl SimplexNoise {
    /// 创建新的Simplex噪声生成器
    pub fn new(seed: u32) -> Self {
        let mut permutation = (0..256).collect::<Vec<_>>();
        use rand::SeedableRng;
        use rand::seq::SliceRandom;
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed as u64);
        permutation.shuffle(&mut rng);

        let mut full_permutation = permutation.clone();
        full_permutation.extend_from_slice(&permutation);

        Self {
            permutation: full_permutation,
        }
    }

    /// 生成2D Simplex噪声
    pub fn noise_2d(&self, x: f32, y: f32) -> f32 {
        // Simplex噪声实现（简化版）
        // 这里使用Perlin噪声作为近似
        self.perlin_approximation(x, y)
    }

    /// Perlin近似实现
    fn perlin_approximation(&self, x: f32, y: f32) -> f32 {
        let x0 = x.floor() as i32;
        let y0 = y.floor() as i32;
        let xi = (x0 as u8 % 256) as usize;
        let yi = (y0 as u8 % 256) as usize;

        let xf = x - x0 as f32;
        let yf = y - y0 as f32;

        let u = xf * xf * (3.0 - 2.0 * xf);
        let v = yf * yf * (3.0 - 2.0 * yf);

        let x1 = self.permutation[xi] as f32 / 255.0;
        let x2 = self.permutation[xi + 1] as f32 / 255.0;
        let y1 = self.permutation[yi] as f32 / 255.0;
        let y2 = self.permutation[yi + 1] as f32 / 255.0;

        let n1 = self.grad(self.permutation[xi + self.permutation[yi % 256]], xf, yf);
        let n2 = self.grad(self.permutation[xi + 1 + self.permutation[yi % 256]], xf - 1.0, yf);
        let n3 = self.grad(self.permutation[xi + self.permutation[(yi + 1) % 256]], xf, yf - 1.0);
        let n4 = self.grad(self.permutation[xi + 1 + self.permutation[(yi + 1) % 256]], xf - 1.0, yf - 1.0);

        let x1_interp = self.lerp(n1, n2, u);
        let x2_interp = self.lerp(n3, n4, u);

        self.lerp(x1_interp, x2_interp, v) * 0.5 + 0.5
    }

    /// 梯度函数
    fn grad(&self, hash: usize, x: f32, y: f32) -> f32 {
        let h = hash & 3;
        let u = if h < 2 { x } else { y };
        let v = if h < 2 { y } else { x };
        (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
    }

    /// 线性插值
    fn lerp(&self, a: f32, b: f32, t: f32) -> f32 {
        a + t * (b - a)
    }
}

impl Pathfinding {
    /// 创建新的路径查找器
    pub fn new(heuristic: HeuristicType) -> Self {
        Self { heuristic }
    }

    /// A*路径查找
    pub fn find_path_a_star(&self, start: Vec2, goal: Vec2, grid: &Vec<Vec<bool>>, allow_diagonal: bool) -> PathResult {
        let mut open_set = BinaryHeap::new();
        let mut closed_set = HashSet::new();
        let mut came_from = HashMap::new();
        let mut g_score = HashMap::new();
        let mut f_score = HashMap::new();

        let start_key = self.position_to_key(start);
        let goal_key = self.position_to_key(goal);

        open_set.push(PathNode {
            position: start,
            g_cost: 0.0,
            h_cost: self.heuristic_cost(start, goal),
            f_cost: self.heuristic_cost(start, goal),
            parent: None,
        });

        g_score.insert(start_key, 0.0);
        f_score.insert(start_key, self.heuristic_cost(start, goal));

        let mut nodes_searched = 0;

        while let Some(current) = open_set.pop() {
            nodes_searched += 1;

            if self.position_to_key(current.position) == goal_key {
                return self.reconstruct_path(came_from, current, nodes_searched);
            }

            closed_set.insert(self.position_to_key(current.position));

            for neighbor in self.get_neighbors(current.position, grid, allow_diagonal) {
                let neighbor_key = self.position_to_key(neighbor);

                if closed_set.contains(&neighbor_key) {
                    continue;
                }

                let tentative_g_score = current.g_cost + self.distance(current.position, neighbor);

                if !g_score.contains_key(&neighbor_key) || tentative_g_score < *g_score.get(&neighbor_key).unwrap() {
                    came_from.insert(neighbor_key, current.position);
                    g_score.insert(neighbor_key, tentative_g_score);

                    let h_cost = self.heuristic_cost(neighbor, goal);
                    let f_cost = tentative_g_score + h_cost;

                    f_score.insert(neighbor_key, f_cost);

                    let neighbor_node = PathNode {
                        position: neighbor,
                        g_cost: tentative_g_score,
                        h_cost,
                        f_cost,
                        parent: Some(came_from.len()),
                    };

                    open_set.push(neighbor_node);
                }
            }
        }

        PathResult {
            points: Vec::new(),
            length: 0.0,
            found: false,
            nodes_searched,
        }
    }

    /// 获取邻居节点
    fn get_neighbors(&self, position: Vec2, grid: &Vec<Vec<bool>>, allow_diagonal: bool) -> Vec<Vec2> {
        let mut neighbors = Vec::new();
        let x = position.x as i32;
        let y = position.y as i32;

        // 四个基本方向
        let directions = [
            (0, 1), (1, 0), (0, -1), (-1, 0),
        ];

        for (dx, dy) in directions {
            let nx = x + dx;
            let ny = y + dy;

            if nx >= 0 && ny >= 0 && ny < grid.len() as i32 && nx < grid[0].len() as i32 {
                if !grid[ny as usize][nx as usize] {
                    neighbors.push(Vec2::new(nx as f32, ny as f32));
                }
            }
        }

        if allow_diagonal {
            // 对角线方向
            let diagonal_directions = [
                (1, 1), (1, -1), (-1, 1), (-1, -1),
            ];

            for (dx, dy) in diagonal_directions {
                let nx = x + dx;
                let ny = y + dy;

                if nx >= 0 && ny >= 0 && ny < grid.len() as i32 && nx < grid[0].len() as i32 {
                    if !grid[ny as usize][nx as usize] {
                        neighbors.push(Vec2::new(nx as f32, ny as f32));
                    }
                }
            }
        }

        neighbors
    }

    /// 计算启发成本
    fn heuristic_cost(&self, from: Vec2, to: Vec2) -> f32 {
        match self.heuristic {
            HeuristicType::Manhattan => self.manhattan_distance(from, to),
            HeuristicType::Euclidean => self.euclidean_distance(from, to),
            HeuristicType::Chebyshev => self.chebyshev_distance(from, to),
            HeuristicType::Diagonal => self.diagonal_distance(from, to),
        }
    }

    /// 曼哈顿距离
    fn manhattan_distance(&self, from: Vec2, to: Vec2) -> f32 {
        (from.x - to.x).abs() + (from.y - to.y).abs()
    }

    /// 欧几里得距离
    fn euclidean_distance(&self, from: Vec2, to: Vec2) -> f32 {
        from.distance(to)
    }

    /// 切比雪夫距离
    fn chebyshev_distance(&self, from: Vec2, to: Vec2) -> f32 {
        (from.x - to.x).abs().max((from.y - to.y).abs())
    }

    /// 对角距离
    fn diagonal_distance(&self, from: Vec2, to: Vec2) -> f32 {
        let dx = (from.x - to.x).abs();
        let dy = (from.y - to.y).abs();
        let min_d = dx.min(dy);
        let max_d = dx.max(dy);
        min_d * std::f32::consts::SQRT_2 + (max_d - min_d)
    }

    /// 计算两点距离
    fn distance(&self, from: Vec2, to: Vec2) -> f32 {
        from.distance(to)
    }

    /// 位置转键值
    fn position_to_key(&self, position: Vec2) -> (i32, i32) {
        (position.x as i32, position.y as i32)
    }

    /// 重建路径
    fn reconstruct_path(&self, came_from: HashMap<(i32, i32), Vec2>, mut current: PathNode, nodes_searched: usize) -> PathResult {
        let mut path = Vec::new();
        let mut length = 0.0;

        while let Some(parent_pos) = came_from.get(&self.position_to_key(current.position)) {
            path.push(current.position);
            length += current.position.distance(*parent_pos);
            current.position = *parent_pos;
        }

        path.push(current.position);
        path.reverse();

        PathResult {
            points: path,
            length,
            found: true,
            nodes_searched,
        }
    }
}

impl GeometryAlgorithms {
    /// 计算点到线段的距离
    pub fn point_to_line_distance(point: Vec2, line_start: Vec2, line_end: Vec2) -> f32 {
        let line_vec = line_end - line_start;
        let point_vec = point - line_start;

        let line_length = line_vec.length();
        if line_length == 0.0 {
            return point_vec.length();
        }

        let proj_length = point_vec.dot(line_vec) / line_length;
        let proj_length = proj_length.clamp(0.0, line_length);

        let closest_point = line_start + line_vec * (proj_length / line_length);
        point.distance(closest_point)
    }

    /// 计算点到多边形的距离
    pub fn point_to_polygon_distance(point: Vec2, polygon: &Polygon) -> f32 {
        if polygon.vertices.is_empty() {
            return f32::INFINITY;
        }

        if Self::point_in_polygon(point, polygon) {
            return 0.0;
        }

        let mut min_distance = f32::INFINITY;

        for i in 0..polygon.vertices.len() {
            let start = polygon.vertices[i];
            let end = polygon.vertices[(i + 1) % polygon.vertices.len()];
            let distance = Self::point_to_line_distance(point, start, end);
            min_distance = min_distance.min(distance);
        }

        min_distance
    }

    /// 判断点是否在多边形内（射线法）
    pub fn point_in_polygon(point: Vec2, polygon: &Polygon) -> bool {
        if polygon.vertices.len() < 3 {
            return false;
        }

        let mut inside = false;
        let n = polygon.vertices.len();

        for i in 0..n {
            let p1 = polygon.vertices[i];
            let p2 = polygon.vertices[(i + 1) % n];

            if point.y > p1.y.min(p2.y) && point.y <= p1.y.max(p2.y) {
                if point.x <= p1.x.max(p2.x) {
                    let x_intersect = (point.y - p1.y) * (p2.x - p1.x) / (p2.y - p1.y) + p1.x;
                    if p1.x == p2.x || point.x <= x_intersect {
                        inside = !inside;
                    }
                }
            }
        }

        inside
    }

    /// 计算凸包（Graham扫描法）
    pub fn convex_hull(points: &Vec<Vec2>) -> Vec<Vec2> {
        if points.len() < 3 {
            return points.clone();
        }

        // 找到最左下角的点
        let mut min_point = 0;
        for i in 1..points.len() {
            if points[i].y < points[min_point].y ||
               (points[i].y == points[min_point].y && points[i].x < points[min_point].x) {
                min_point = i;
            }
        }

        // 以最左下角的点为基准排序
        let mut sorted_points = points.iter().enumerate().collect::<Vec<_>>();
        sorted_points.sort_by(|a, b| {
            let p0 = points[min_point];
            let angle_a = (a.1.y - p0.y).atan2(a.1.x - p0.x);
            let angle_b = (b.1.y - p0.y).atan2(b.1.x - p0.x);
            angle_b.partial_cmp(&angle_a).unwrap_or(std::cmp::Ordering::Equal)
        });

        let mut hull = Vec::new();
        hull.push(*sorted_points[0].1);
        hull.push(*sorted_points[1].1);

        for i in 2..sorted_points.len() {
            let point = *sorted_points[i].1;

            while hull.len() >= 2 {
                let p1 = hull[hull.len() - 2];
                let p2 = hull[hull.len() - 1];

                if Self::cross_product(p1, p2, point) > 0.0 {
                    break;
                }

                hull.pop();
            }

            hull.push(point);
        }

        hull
    }

    /// 计算叉积
    fn cross_product(p1: Vec2, p2: Vec2, p3: Vec2) -> f32 {
        (p2.x - p1.x) * (p3.y - p1.y) - (p2.y - p1.y) * (p3.x - p1.x)
    }

    /// 计算多边形面积
    pub fn polygon_area(polygon: &Polygon) -> f32 {
        if polygon.vertices.len() < 3 {
            return 0.0;
        }

        let mut area = 0.0;
        let n = polygon.vertices.len();

        for i in 0..n {
            let j = (i + 1) % n;
            area += polygon.vertices[i].x * polygon.vertices[j].y;
            area -= polygon.vertices[j].x * polygon.vertices[i].y;
        }

        area.abs() / 2.0
    }

    /// 计算三角形面积
    pub fn triangle_area(triangle: &Triangle) -> f32 {
        let [p1, p2, p3] = triangle.vertices;
        ((p2 - p1).perp_dot(p3 - p1)) / 2.0
    }

    /// 计算包围盒
    pub fn bounding_box(points: &[Vec2]) -> BoundingBox {
        if points.is_empty() {
            return BoundingBox {
                min: Vec2::ZERO,
                max: Vec2::ZERO,
            };
        }

        let mut min = points[0];
        let mut max = points[0];

        for point in points.iter().skip(1) {
            min = min.min(*point);
            max = max.max(*point);
        }

        BoundingBox { min, max }
    }

    /// 检查圆形和矩形的碰撞
    pub fn circle_rect_collision(circle: &Circle, rect_min: Vec2, rect_max: Vec2) -> bool {
        let closest_x = circle.center.x.clamp(rect_min.x, rect_max.x);
        let closest_y = circle.center.y.clamp(rect_min.y, rect_max.y);

        let distance_squared = (circle.center.x - closest_x).powi(2) + (circle.center.y - closest_y).powi(2);
        distance_squared < circle.radius.powi(2)
    }

    /// 检查两个圆形的碰撞
    pub fn circle_circle_collision(circle1: &Circle, circle2: &Circle) -> bool {
        let distance = circle1.center.distance(circle2.center);
        distance < circle1.radius + circle2.radius
    }

    /// 检查两个矩形的碰撞（AABB）
    pub fn rect_rect_collision(min1: Vec2, max1: Vec2, min2: Vec2, max2: Vec2) -> bool {
        !(max1.x < min2.x || max2.x < min1.x || max1.y < min2.y || max2.y < min1.y)
    }
}

impl InterpolationAlgorithms {
    /// 线性插值
    pub fn lerp<T>(a: T, b: T, t: f32) -> T
    where
        T: std::ops::Mul<f32, Output = T> + std::ops::Add<T, Output = T>,
    {
        a + (b - a) * t.clamp(0.0, 1.0)
    }

    /// 双线性插值
    pub fn bilinear_interpolation(p00: f32, p10: f32, p01: f32, p11: f32, tx: f32, ty: f32) -> f32 {
        let top = Self::lerp(p00, p10, tx);
        let bottom = Self::lerp(p01, p11, tx);
        Self::lerp(top, bottom, ty)
    }

    /// 三线性插值
    pub fn trilinear_interpolation(p000: f32, p100: f32, p010: f32, p110: f32,
                                  p001: f32, p101: f32, p011: f32, p111: f32,
                                  tx: f32, ty: f32, tz: f32) -> f32 {
        let top_front = Self::bilinear_interpolation(p000, p100, p010, p110, tx, ty);
        let bottom_front = Self::bilinear_interpolation(p001, p101, p011, p111, tx, ty);
        Self::lerp(top_front, bottom_front, tz)
    }

    /// 贝塞尔曲线插值
    pub fn bezier_curve(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
        let u = 1.0 - t;
        let u2 = u * u;
        let u3 = u2 * u;
        let t2 = t * t;
        let t3 = t2 * t;

        p0 * u3 + p1 * 3.0 * u2 * t + p2 * 3.0 * u * t2 + p3 * t3
    }

    /// 埃尔米特插值
    pub fn hermite_interpolation(p0: Vec2, p1: Vec2, t0: Vec2, t1: Vec2, t: f32) -> Vec2 {
        let t2 = t * t;
        let t3 = t2 * t;

        let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
        let h10 = t3 - 2.0 * t2 + t;
        let h01 = -2.0 * t3 + 3.0 * t2;
        let h11 = t3 - t2;

        p0 * h00 + p1 * h01 + t0 * h10 + t1 * h11
    }

    /// 缓动函数插值
    pub fn ease_in_out(t: f32, easing_type: crate::blueprint::EasingType) -> f32 {
        match easing_type {
            crate::blueprint::EasingType::Linear => t,
            crate::blueprint::EasingType::Quadratic => t * t,
            crate::blueprint::EasingType::Cubic => t * t * t,
            crate::blueprint::EasingType::Sine => 1.0 - (t * std::f32::consts::PI / 2.0).cos(),
            crate::blueprint::EasingType::Exponential => {
                if t == 0.0 {
                    0.0
                } else {
                    2.0_f32.powf(10.0 * (t - 1.0))
                }
            }
            _ => t, // 默认线性
        }
    }
}

impl RandomAlgorithms {
    /// 生成高质量伪随机数
    pub fn random_float(&self, seed: &mut u32) -> f32 {
        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (*seed as f32) / (u32::MAX as f32)
    }

    /// 生成正态分布随机数（Box-Muller变换）
    pub fn random_normal(&self, seed: &mut u32, mean: f32, std_dev: f32) -> f32 {
        let u1 = self.random_float(seed);
        let u2 = self.random_float(seed);

        let z0 = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos();
        mean + std_dev * z0
    }

    /// 生成泊松分布随机数
    pub fn random_poisson(&self, seed: &mut u32, lambda: f32) -> u32 {
        let mut k = 0;
        let mut p = 1.0;
        let l = (-lambda).exp();

        loop {
            k += 1;
            p *= self.random_float(seed);
            if p <= l {
                break;
            }
        }

        k - 1
    }
}

/// 生成梯度向量表
fn generate_gradients() -> Vec<Vec3> {
    vec![
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(-1.0, 1.0, 0.0),
        Vec3::new(1.0, -1.0, 0.0),
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, 0.0, 1.0),
        Vec3::new(-1.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, -1.0),
        Vec3::new(-1.0, 0.0, -1.0),
        Vec3::new(0.0, 1.0, 1.0),
        Vec3::new(0.0, -1.0, 1.0),
        Vec3::new(0.0, 1.0, -1.0),
        Vec3::new(0.0, -1.0, -1.0),
    ]
}

impl Default for NoiseGenerator {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Default for Pathfinding {
    fn default() -> Self {
        Self::new(HeuristicType::Euclidean)
    }
}