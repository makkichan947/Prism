//! 依赖关系可视化系统
//!
//! 提供图形化的系统依赖和执行顺序显示

use super::{Engine, SystemState, SystemHealth, HealthStatus};
use crate::math::{Vec2, Vec3};

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

/// 依赖关系可视化器
pub struct DependencyVisualizer {
    /// 系统依赖图
    dependency_graph: DependencyGraph,
    /// 执行流程图
    execution_flow: ExecutionFlow,
    /// 可视化配置
    config: VisualizationConfig,
    /// 可视化输出
    outputs: Vec<Box<dyn VisualizationOutput>>,
}

/// 依赖图
#[derive(Debug, Clone)]
pub struct DependencyGraph {
    /// 节点集合
    nodes: HashMap<String, DependencyNode>,
    /// 边集合
    edges: Vec<DependencyEdge>,
    /// 图布局
    layout: GraphLayout,
}

/// 依赖节点
#[derive(Debug, Clone)]
pub struct DependencyNode {
    /// 节点ID
    pub id: String,
    /// 节点名称
    pub name: String,
    /// 节点类型
    pub node_type: NodeType,
    /// 节点状态
    pub state: SystemState,
    /// 健康状态
    pub health: HealthStatus,
    /// 执行时间（毫秒）
    pub execution_time_ms: f32,
    /// 内存使用量（字节）
    pub memory_usage_bytes: u64,
    /// 位置（用于布局）
    pub position: Vec2,
    /// 大小
    pub size: Vec2,
    /// 颜色
    pub color: Vec3,
}

/// 节点类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeType {
    /// 系统节点
    System,
    /// 组件节点
    Component,
    /// 资源节点
    Resource,
    /// 服务节点
    Service,
    /// 外部依赖
    External,
}

/// 依赖边
#[derive(Debug, Clone)]
pub struct DependencyEdge {
    /// 源节点ID
    pub from_id: String,
    /// 目标节点ID
    pub to_id: String,
    /// 边类型
    pub edge_type: EdgeType,
    /// 依赖强度（0.0 - 1.0）
    pub strength: f32,
    /// 边标签
    pub label: String,
}

/// 边类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EdgeType {
    /// 硬依赖（必须）
    HardDependency,
    /// 软依赖（可选）
    SoftDependency,
    /// 执行顺序
    ExecutionOrder,
    /// 数据流
    DataFlow,
    /// 资源依赖
    ResourceDependency,
}

/// 图布局
#[derive(Debug, Clone)]
pub struct GraphLayout {
    /// 布局算法
    pub algorithm: LayoutAlgorithm,
    /// 节点间距
    pub node_spacing: f32,
    /// 布局区域
    pub bounds: Vec2,
    /// 重力强度
    pub gravity_strength: f32,
    /// 弹簧强度
    pub spring_strength: f32,
    /// 斥力强度
    pub repulsion_strength: f32,
}

/// 布局算法
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutAlgorithm {
    /// 力导向布局
    ForceDirected,
    /// 层次布局
    Hierarchical,
    /// 圆形布局
    Circular,
    /// 网格布局
    Grid,
    /// 自定义布局
    Custom,
}

/// 执行流程图
#[derive(Debug, Clone)]
pub struct ExecutionFlow {
    /// 执行步骤
    steps: Vec<ExecutionStep>,
    /// 当前执行位置
    current_position: usize,
    /// 执行时间线
    timeline: ExecutionTimeline,
}

/// 执行步骤
#[derive(Debug, Clone)]
pub struct ExecutionStep {
    /// 步骤ID
    pub id: String,
    /// 步骤名称
    pub name: String,
    /// 执行系统
    pub system: String,
    /// 开始时间
    pub start_time: Instant,
    /// 结束时间
    pub end_time: Option<Instant>,
    /// 持续时间
    pub duration: Option<Duration>,
    /// 执行状态
    pub status: ExecutionStatus,
    /// 输入依赖
    pub input_dependencies: Vec<String>,
    /// 输出依赖
    pub output_dependencies: Vec<String>,
}

/// 执行状态
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionStatus {
    /// 等待中
    Waiting,
    /// 执行中
    Running,
    /// 已完成
    Completed,
    /// 失败
    Failed,
    /// 跳过
    Skipped,
}

/// 执行时间线
#[derive(Debug, Clone)]
pub struct ExecutionTimeline {
    /// 时间点事件
    events: Vec<TimelineEvent>,
    /// 时间范围
    time_range: Option<(Instant, Instant)>,
}

/// 时间线事件
#[derive(Debug, Clone)]
pub struct TimelineEvent {
    /// 事件时间
    pub timestamp: Instant,
    /// 事件类型
    pub event_type: TimelineEventType,
    /// 相关系统
    pub system: String,
    /// 事件描述
    pub description: String,
    /// 事件数据
    pub data: HashMap<String, String>,
}

/// 时间线事件类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimelineEventType {
    /// 系统启动
    SystemStarted,
    /// 系统停止
    SystemStopped,
    /// 系统初始化
    SystemInitialized,
    /// 系统更新开始
    SystemUpdateStarted,
    /// 系统更新完成
    SystemUpdateCompleted,
    /// 资源加载开始
    ResourceLoadStarted,
    /// 资源加载完成
    ResourceLoadCompleted,
    /// 错误发生
    ErrorOccurred,
    /// 警告发生
    WarningOccurred,
    /// 性能异常
    PerformanceAnomaly,
}

/// 可视化配置
#[derive(Debug, Clone)]
pub struct VisualizationConfig {
    /// 启用实时更新
    pub real_time_updates: bool,
    /// 更新频率（Hz）
    pub update_frequency: f32,
    /// 显示动画
    pub enable_animations: bool,
    /// 显示标签
    pub show_labels: bool,
    /// 显示性能指标
    pub show_performance_metrics: bool,
    /// 显示健康状态
    pub show_health_status: bool,
    /// 显示依赖强度
    pub show_dependency_strength: bool,
    /// 颜色主题
    pub color_theme: ColorTheme,
    /// 布局动画速度
    pub layout_animation_speed: f32,
}

impl Default for VisualizationConfig {
    fn default() -> Self {
        Self {
            real_time_updates: true,
            update_frequency: 10.0,
            enable_animations: true,
            show_labels: true,
            show_performance_metrics: true,
            show_health_status: true,
            show_dependency_strength: true,
            color_theme: ColorTheme::Default,
            layout_animation_speed: 0.5,
        }
    }
}

/// 颜色主题
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorTheme {
    /// 默认主题
    Default,
    /// 暗色主题
    Dark,
    /// 亮色主题
    Light,
    /// 高对比度主题
    HighContrast,
    /// 色盲友好主题
    ColorBlindFriendly,
}

/// 可视化输出trait
pub trait VisualizationOutput: Send + Sync {
    /// 渲染可视化
    fn render(&self, graph: &DependencyGraph, flow: &ExecutionFlow);

    /// 更新可视化
    fn update(&self, delta_time: Duration);

    /// 获取输出名称
    fn name(&self) -> &str;

    /// 获取支持的格式
    fn supported_formats(&self) -> Vec<VisualizationFormat>;
}

/// 可视化格式
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisualizationFormat {
    /// SVG格式
    SVG,
    /// PNG格式
    PNG,
    /// DOT格式（Graphviz）
    DOT,
    /// JSON格式
    JSON,
    /// HTML格式
    HTML,
    /// 终端ASCII艺术
    ASCII,
}

impl DependencyVisualizer {
    /// 创建新的依赖关系可视化器
    pub fn new(config: VisualizationConfig) -> Self {
        Self {
            dependency_graph: DependencyGraph::new(),
            execution_flow: ExecutionFlow::new(),
            config,
            outputs: Vec::new(),
        }
    }

    /// 更新依赖图
    pub fn update_dependency_graph(&mut self, system_states: &HashMap<String, SystemState>, system_health: &HashMap<String, SystemHealth>) {
        // 更新节点状态
        for (system_name, state) in system_states {
            self.dependency_graph.update_node_state(system_name, state.clone());

            if let Some(health) = system_health.get(system_name) {
                self.dependency_graph.update_node_health(system_name, health.status.clone());
            }
        }

        // 更新布局
        self.dependency_graph.update_layout(&self.config);
    }

    /// 添加执行步骤
    pub fn add_execution_step(&mut self, step: ExecutionStep) {
        self.execution_flow.add_step(step);
    }

    /// 开始系统执行追踪
    pub fn start_system_execution(&mut self, system_name: String) {
        let step = ExecutionStep {
            id: format!("exec_{}", system_name),
            name: format!("执行 {}", system_name),
            system: system_name,
            start_time: Instant::now(),
            end_time: None,
            duration: None,
            status: ExecutionStatus::Running,
            input_dependencies: Vec::new(),
            output_dependencies: Vec::new(),
        };

        self.add_execution_step(step);
    }

    /// 完成系统执行追踪
    pub fn complete_system_execution(&mut self, system_name: String, status: ExecutionStatus) {
        if let Some(step) = self.execution_flow.get_current_step_mut() {
            if step.system == system_name {
                step.end_time = Some(Instant::now());
                step.duration = Some(step.start_time.elapsed());
                step.status = status;
            }
        }
    }

    /// 添加可视化输出
    pub fn add_output(&mut self, output: Box<dyn VisualizationOutput>) {
        self.outputs.push(output);
    }

    /// 渲染可视化
    pub fn render(&self) {
        for output in &self.outputs {
            output.render(&self.dependency_graph, &self.execution_flow);
        }
    }

    /// 更新可视化
    pub fn update(&self, delta_time: Duration) {
        for output in &self.outputs {
            output.update(delta_time);
        }
    }

    /// 生成依赖图的DOT表示
    pub fn generate_dot(&self) -> String {
        self.dependency_graph.to_dot()
    }

    /// 生成执行流程的ASCII艺术
    pub fn generate_ascii_art(&self) -> String {
        self.execution_flow.to_ascii()
    }

    /// 获取依赖统计信息
    pub fn dependency_stats(&self) -> DependencyStats {
        self.dependency_graph.stats()
    }

    /// 获取执行统计信息
    pub fn execution_stats(&self) -> ExecutionStats {
        self.execution_flow.stats()
    }

    /// 导出可视化数据
    pub fn export_visualization(&self, format: VisualizationFormat) -> Result<String, Box<dyn std::error::Error>> {
        match format {
            VisualizationFormat::DOT => Ok(self.generate_dot()),
            VisualizationFormat::ASCII => Ok(self.generate_ascii_art()),
            VisualizationFormat::JSON => Ok(self.dependency_graph.to_json()?),
            _ => Err("Unsupported format".into()),
        }
    }
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            edges: Vec::new(),
            layout: GraphLayout::default(),
        }
    }

    /// 添加节点
    pub fn add_node(&mut self, node: DependencyNode) {
        self.nodes.insert(node.id.clone(), node);
    }

    /// 添加边
    pub fn add_edge(&mut self, edge: DependencyEdge) {
        self.edges.push(edge);
    }

    /// 更新节点状态
    pub fn update_node_state(&mut self, node_id: &str, state: SystemState) {
        if let Some(node) = self.nodes.get_mut(node_id) {
            node.state = state;
            node.color = Self::state_to_color(&node.state);
        }
    }

    /// 更新节点健康状态
    pub fn update_node_health(&mut self, node_id: &str, health: HealthStatus) {
        if let Some(node) = self.nodes.get_mut(node_id) {
            node.health = health;
            node.color = Self::health_to_color(&node.health);
        }
    }

    /// 更新布局
    pub fn update_layout(&mut self, config: &VisualizationConfig) {
        match self.layout.algorithm {
            LayoutAlgorithm::ForceDirected => {
                self.apply_force_directed_layout(config);
            }
            LayoutAlgorithm::Hierarchical => {
                self.apply_hierarchical_layout();
            }
            LayoutAlgorithm::Circular => {
                self.apply_circular_layout();
            }
            LayoutAlgorithm::Grid => {
                self.apply_grid_layout();
            }
            LayoutAlgorithm::Custom => {
                // 保持当前布局
            }
        }
    }

    /// 应用力导向布局
    fn apply_force_directed_layout(&mut self, config: &VisualizationConfig) {
        let bounds = self.layout.bounds;
        let node_spacing = self.layout.node_spacing;

        // 简单的力导向布局实现
        for node in self.nodes.values_mut() {
            let mut force = Vec2::zero();

            // 计算斥力
            for other_node in self.nodes.values() {
                if node.id != other_node.id {
                    let diff = node.position - other_node.position;
                    let distance = diff.length().max(0.1);
                    let repulsion_force = diff.normalize() / (distance * distance);
                    force += repulsion_force * self.layout.repulsion_strength;
                }
            }

            // 计算引力（针对连接的节点）
            for edge in &self.edges {
                if edge.from_id == node.id {
                    if let Some(target_node) = self.nodes.get(&edge.to_id) {
                        let diff = target_node.position - node.position;
                        let distance = diff.length().max(node_spacing);
                        let attraction_force = diff.normalize() * (distance - node_spacing);
                        force += attraction_force * self.layout.spring_strength;
                    }
                }
            }

            // 应用重力（向中心）
            let center = bounds * 0.5;
            let center_force = (center - node.position) * self.layout.gravity_strength;
            force += center_force;

            // 更新位置
            node.position += force * config.layout_animation_speed;
            node.position = node.position.clamp(Vec2::zero(), bounds);
        }
    }

    /// 应用层次布局
    fn apply_hierarchical_layout(&mut self) {
        // 拓扑排序确定层次
        let mut levels = HashMap::new();
        let mut visited = HashSet::new();

        fn assign_levels(
            node_id: &str,
            nodes: &HashMap<String, DependencyNode>,
            edges: &[DependencyEdge],
            levels: &mut HashMap<String, usize>,
            visited: &mut HashSet<String>,
        ) {
            if visited.contains(node_id) {
                return;
            }

            visited.insert(node_id.to_string());

            let mut max_parent_level = 0;

            // 找到所有父节点的最大层级
            for edge in edges {
                if edge.to_id == node_id {
                    if let Some(parent_level) = levels.get(&edge.from_id) {
                        max_parent_level = max_parent_level.max(*parent_level);
                    }
                }
            }

            levels.insert(node_id.to_string(), max_parent_level + 1);

            // 处理子节点
            for edge in edges {
                if edge.from_id == node_id {
                    assign_levels(&edge.to_id, nodes, edges, levels, visited);
                }
            }
        }

        for node_id in self.nodes.keys() {
            if !visited.contains(node_id) {
                assign_levels(node_id, &self.nodes, &self.edges, &mut levels, &mut visited);
            }
        }

        // 根据层级布局节点
        let bounds = self.layout.bounds;
        let node_spacing = self.layout.node_spacing;

        for (node_id, level) in levels {
            if let Some(node) = self.nodes.get(&node_id) {
                let level_height = bounds.y / levels.values().max().unwrap_or(&1).clone() as f32;
                let y = level as f32 * level_height;

                // 在层级内均匀分布
                let nodes_in_level: Vec<_> = levels.iter()
                    .filter(|(_, l)| **l == level)
                    .collect();

                let x = (nodes_in_level.iter().position(|(id, _)| **id == node_id).unwrap() as f32 + 0.5)
                    * (bounds.x / nodes_in_level.len().max(1) as f32);

                // 更新节点位置
                if let Some(node) = self.nodes.get_mut(&node_id) {
                    node.position = Vec2::new(x, y);
                }
            }
        }
    }

    /// 应用圆形布局
    fn apply_circular_layout(&mut self) {
        let center = self.layout.bounds * 0.5;
        let radius = self.layout.bounds.x.min(self.layout.bounds.y) * 0.3;

        let node_count = self.nodes.len();
        for (i, (node_id, node)) in self.nodes.iter().enumerate() {
            let angle = (i as f32 / node_count as f32) * std::f32::consts::TAU;
            let x = center.x + angle.cos() * radius;
            let y = center.y + angle.sin() * radius;

            if let Some(node) = self.nodes.get_mut(node_id) {
                node.position = Vec2::new(x, y);
            }
        }
    }

    /// 应用网格布局
    fn apply_grid_layout(&mut self) {
        let bounds = self.layout.bounds;
        let node_spacing = self.layout.node_spacing;

        let nodes_per_row = ((bounds.x / node_spacing) as usize).max(1);
        let row_count = (self.nodes.len() + nodes_per_row - 1) / nodes_per_row;

        for (i, (node_id, node)) in self.nodes.iter().enumerate() {
            let row = i / nodes_per_row;
            let col = i % nodes_per_row;

            let x = col as f32 * node_spacing + node_spacing * 0.5;
            let y = row as f32 * node_spacing + node_spacing * 0.5;

            if let Some(node) = self.nodes.get_mut(node_id) {
                node.position = Vec2::new(x, y);
            }
        }
    }

    /// 状态到颜色转换
    fn state_to_color(state: &SystemState) -> Vec3 {
        match state {
            SystemState::Uninitialized => Vec3::new(0.5, 0.5, 0.5),
            SystemState::Initializing => Vec3::new(0.2, 0.6, 1.0),
            SystemState::Running => Vec3::new(0.2, 1.0, 0.2),
            SystemState::Paused => Vec3::new(1.0, 1.0, 0.2),
            SystemState::Stopping => Vec3::new(1.0, 0.6, 0.2),
            SystemState::Stopped => Vec3::new(0.3, 0.3, 0.3),
            SystemState::Error(_) => Vec3::new(1.0, 0.2, 0.2),
        }
    }

    /// 健康状态到颜色转换
    fn health_to_color(health: &HealthStatus) -> Vec3 {
        match health {
            HealthStatus::Healthy => Vec3::new(0.2, 1.0, 0.2),
            HealthStatus::Degraded => Vec3::new(1.0, 1.0, 0.2),
            HealthStatus::Unhealthy => Vec3::new(1.0, 0.2, 0.2),
            HealthStatus::Unknown => Vec3::new(0.5, 0.5, 0.5),
        }
    }

    /// 生成DOT格式
    pub fn to_dot(&self) -> String {
        let mut dot = String::from("digraph DependencyGraph {\n");
        dot.push_str("    node [shape=box, style=filled];\n");
        dot.push_str("    rankdir=TB;\n");
        dot.push_str("    splines=ortho;\n");

        // 添加节点
        for node in self.nodes.values() {
            let color = format!("#{:02x}{:02x}{:02x}",
                (node.color.x * 255.0) as u8,
                (node.color.y * 255.0) as u8,
                (node.color.z * 255.0) as u8);

            let label = format!("{}\\n{:.1}ms\\n{}",
                node.name,
                node.execution_time_ms,
                format!("{:?}", node.state));

            dot.push_str(&format!(
                "    \"{}\" [label=\"{}\", fillcolor=\"{}\"];\n",
                node.id, label, color
            ));
        }

        // 添加边
        for edge in &self.edges {
            let color = match edge.edge_type {
                EdgeType::HardDependency => "red",
                EdgeType::SoftDependency => "blue",
                EdgeType::ExecutionOrder => "green",
                EdgeType::DataFlow => "purple",
                EdgeType::ResourceDependency => "orange",
            };

            let style = if matches!(edge.edge_type, EdgeType::HardDependency) {
                "bold"
            } else {
                "solid"
            };

            dot.push_str(&format!(
                "    \"{}\" -> \"{}\" [color={}, style={}, label=\"{}\"];\n",
                edge.from_id, edge.to_id, color, style, edge.label
            ));
        }

        dot.push_str("}\n");
        dot
    }

    /// 生成JSON格式
    pub fn to_json(&self) -> Result<String, Box<dyn std::error::Error>> {
        let json_data = serde_json::json!({
            "nodes": self.nodes.values().collect::<Vec<_>>(),
            "edges": self.edges,
            "layout": self.layout,
        });

        Ok(serde_json::to_string_pretty(&json_data)?)
    }

    /// 获取统计信息
    pub fn stats(&self) -> DependencyStats {
        let mut system_count = 0;
        let mut component_count = 0;
        let mut resource_count = 0;

        for node in self.nodes.values() {
            match node.node_type {
                NodeType::System => system_count += 1,
                NodeType::Component => component_count += 1,
                NodeType::Resource => resource_count += 1,
                _ => {}
            }
        }

        DependencyStats {
            total_nodes: self.nodes.len(),
            total_edges: self.edges.len(),
            system_nodes: system_count,
            component_nodes: component_count,
            resource_nodes: resource_count,
            hard_dependencies: self.edges.iter().filter(|e| matches!(e.edge_type, EdgeType::HardDependency)).count(),
            soft_dependencies: self.edges.iter().filter(|e| matches!(e.edge_type, EdgeType::SoftDependency)).count(),
        }
    }
}

impl ExecutionFlow {
    pub fn new() -> Self {
        Self {
            steps: Vec::new(),
            current_position: 0,
            timeline: ExecutionTimeline::new(),
        }
    }

    pub fn add_step(&mut self, step: ExecutionStep) {
        self.steps.push(step);
    }

    pub fn get_current_step_mut(&mut self) -> Option<&mut ExecutionStep> {
        self.steps.get_mut(self.current_position)
    }

    /// 生成ASCII艺术表示
    pub fn to_ascii(&self) -> String {
        let mut ascii = String::new();
        ascii.push_str("执行流程时间线:\n");
        ascii.push_str("================\n");

        for (i, step) in self.steps.iter().enumerate() {
            let status_char = match step.status {
                ExecutionStatus::Waiting => "○",
                ExecutionStatus::Running => "●",
                ExecutionStatus::Completed => "✓",
                ExecutionStatus::Failed => "✗",
                ExecutionStatus::Skipped => "⊝",
            };

            let duration_str = if let Some(duration) = step.duration {
                format!("{:.2}ms", duration.as_secs_f32() * 1000.0)
            } else {
                "运行中".to_string()
            };

            ascii.push_str(&format!(
                "{:2}: {} [{}] {} ({})\n",
                i, status_char, step.system, step.name, duration_str
            ));
        }

        ascii
    }

    /// 获取统计信息
    pub fn stats(&self) -> ExecutionStats {
        let total_steps = self.steps.len();
        let completed_steps = self.steps.iter().filter(|s| matches!(s.status, ExecutionStatus::Completed)).count();
        let failed_steps = self.steps.iter().filter(|s| matches!(s.status, ExecutionStatus::Failed)).count();

        let total_time: Duration = self.steps.iter()
            .filter_map(|s| s.duration)
            .sum();

        ExecutionStats {
            total_steps,
            completed_steps,
            failed_steps,
            total_execution_time_ms: total_time.as_secs_f32() * 1000.0,
            average_step_time_ms: if total_steps > 0 {
                total_time.as_secs_f32() * 1000.0 / total_steps as f32
            } else {
                0.0
            },
        }
    }
}

impl ExecutionTimeline {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            time_range: None,
        }
    }

    pub fn add_event(&mut self, event: TimelineEvent) {
        self.events.push(event);

        // 更新时间范围
        if let Some((start, end)) = &mut self.time_range {
            *start = (*start).min(event.timestamp);
            *end = (*end).max(event.timestamp);
        } else {
            self.time_range = Some((event.timestamp, event.timestamp));
        }
    }
}

impl GraphLayout {
    pub fn default() -> Self {
        Self {
            algorithm: LayoutAlgorithm::ForceDirected,
            node_spacing: 100.0,
            bounds: Vec2::new(800.0, 600.0),
            gravity_strength: 0.1,
            spring_strength: 0.05,
            repulsion_strength: 50.0,
        }
    }
}

impl Default for DependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for ExecutionFlow {
    fn default() -> Self {
        Self::new()
    }
}

/// 依赖统计信息
#[derive(Debug, Clone)]
pub struct DependencyStats {
    pub total_nodes: usize,
    pub total_edges: usize,
    pub system_nodes: usize,
    pub component_nodes: usize,
    pub resource_nodes: usize,
    pub hard_dependencies: usize,
    pub soft_dependencies: usize,
}

/// 执行统计信息
#[derive(Debug, Clone)]
pub struct ExecutionStats {
    pub total_steps: usize,
    pub completed_steps: usize,
    pub failed_steps: usize,
    pub total_execution_time_ms: f32,
    pub average_step_time_ms: f32,
}

/// ASCII艺术输出
struct AsciiOutput;

impl AsciiOutput {
    pub fn new() -> Self {
        Self
    }
}

impl VisualizationOutput for AsciiOutput {
    fn render(&self, graph: &DependencyGraph, flow: &ExecutionFlow) {
        println!("{}", flow.to_ascii());
    }

    fn update(&self, _delta_time: Duration) {
        // ASCII输出不需要更新
    }

    fn name(&self) -> &str {
        "ascii"
    }

    fn supported_formats(&self) -> Vec<VisualizationFormat> {
        vec![VisualizationFormat::ASCII]
    }
}

/// SVG输出
struct SvgOutput {
    width: f32,
    height: f32,
}

impl SvgOutput {
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
}

impl VisualizationOutput for SvgOutput {
    fn render(&self, graph: &DependencyGraph, _flow: &ExecutionFlow) {
        let mut svg = format!(
            "<svg width=\"{}\" height=\"{}\" xmlns=\"http://www.w3.org/2000/svg\">\n",
            self.width, self.height
        );

        // 绘制边
        for edge in &graph.edges {
            if let (Some(from_node), Some(to_node)) = (
                graph.nodes.get(&edge.from_id),
                graph.nodes.get(&edge.to_id),
            ) {
                svg.push_str(&format!(
                    "  <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"black\" stroke-width=\"2\"/>\n",
                    from_node.position.x, from_node.position.y,
                    to_node.position.x, to_node.position.y
                ));
            }
        }

        // 绘制节点
        for node in graph.nodes.values() {
            let color = format!("rgb({},{},{})",
                (node.color.x * 255.0) as u8,
                (node.color.y * 255.0) as u8,
                (node.color.z * 255.0) as u8);

            svg.push_str(&format!(
                "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" stroke=\"black\" stroke-width=\"2\"/>\n",
                node.position.x - node.size.x * 0.5,
                node.position.y - node.size.y * 0.5,
                node.size.x, node.size.y, color
            ));

            if self.config.show_labels {
                svg.push_str(&format!(
                    "  <text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"12\">{}</text>\n",
                    node.position.x, node.position.y + 4.0, node.name
                ));
            }
        }

        svg.push_str("</svg>\n");

        // 输出到文件或控制台
        println!("{}", svg);
    }

    fn update(&self, _delta_time: Duration) {
        // SVG输出不需要实时更新
    }

    fn name(&self) -> &str {
        "svg"
    }

    fn supported_formats(&self) -> Vec<VisualizationFormat> {
        vec![VisualizationFormat::SVG]
    }
}

impl Default for DependencyVisualizer {
    fn default() -> Self {
        Self::new(VisualizationConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dependency_graph_creation() {
        let mut graph = DependencyGraph::new();

        let node = DependencyNode {
            id: "test_system".to_string(),
            name: "测试系统".to_string(),
            node_type: NodeType::System,
            state: SystemState::Running,
            health: HealthStatus::Healthy,
            execution_time_ms: 10.0,
            memory_usage_bytes: 1024,
            position: Vec2::new(100.0, 100.0),
            size: Vec2::new(50.0, 30.0),
            color: Vec3::new(0.2, 1.0, 0.2),
        };

        graph.add_node(node);

        assert_eq!(graph.nodes.len(), 1);
        assert_eq!(graph.edges.len(), 0);
    }

    #[test]
    fn test_dependency_edge_creation() {
        let mut graph = DependencyGraph::new();

        let node1 = DependencyNode {
            id: "system1".to_string(),
            name: "系统1".to_string(),
            node_type: NodeType::System,
            state: SystemState::Running,
            health: HealthStatus::Healthy,
            execution_time_ms: 10.0,
            memory_usage_bytes: 1024,
            position: Vec2::new(100.0, 100.0),
            size: Vec2::new(50.0, 30.0),
            color: Vec3::new(0.2, 1.0, 0.2),
        };

        let node2 = DependencyNode {
            id: "system2".to_string(),
            name: "系统2".to_string(),
            node_type: NodeType::System,
            state: SystemState::Running,
            health: HealthStatus::Healthy,
            execution_time_ms: 15.0,
            memory_usage_bytes: 2048,
            position: Vec2::new(200.0, 100.0),
            size: Vec2::new(50.0, 30.0),
            color: Vec3::new(0.2, 1.0, 0.2),
        };

        graph.add_node(node1);
        graph.add_node(node2);

        let edge = DependencyEdge {
            from_id: "system1".to_string(),
            to_id: "system2".to_string(),
            edge_type: EdgeType::HardDependency,
            strength: 1.0,
            label: "依赖".to_string(),
        };

        graph.add_edge(edge);

        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(graph.edges.len(), 1);
    }

    #[test]
    fn test_dot_generation() {
        let mut graph = DependencyGraph::new();

        let node = DependencyNode {
            id: "test".to_string(),
            name: "测试节点".to_string(),
            node_type: NodeType::System,
            state: SystemState::Running,
            health: HealthStatus::Healthy,
            execution_time_ms: 10.0,
            memory_usage_bytes: 1024,
            position: Vec2::new(100.0, 100.0),
            size: Vec2::new(50.0, 30.0),
            color: Vec3::new(0.2, 1.0, 0.2),
        };

        graph.add_node(node);
        let dot = graph.to_dot();

        assert!(dot.contains("digraph DependencyGraph"));
        assert!(dot.contains("test"));
    }

    #[test]
    fn test_execution_flow() {
        let mut flow = ExecutionFlow::new();

        let step = ExecutionStep {
            id: "step1".to_string(),
            name: "步骤1".to_string(),
            system: "test_system".to_string(),
            start_time: Instant::now(),
            end_time: None,
            duration: None,
            status: ExecutionStatus::Running,
            input_dependencies: vec!["input1".to_string()],
            output_dependencies: vec!["output1".to_string()],
        };

        flow.add_step(step);

        assert_eq!(flow.steps.len(), 1);
        assert_eq!(flow.get_current_step_mut().unwrap().name, "步骤1");
    }

    #[test]
    fn test_ascii_generation() {
        let mut flow = ExecutionFlow::new();

        let step = ExecutionStep {
            id: "step1".to_string(),
            name: "测试步骤".to_string(),
            system: "test_system".to_string(),
            start_time: Instant::now(),
            end_time: Some(Instant::now() + Duration::from_millis(10)),
            duration: Some(Duration::from_millis(10)),
            status: ExecutionStatus::Completed,
            input_dependencies: Vec::new(),
            output_dependencies: Vec::new(),
        };

        flow.add_step(step);
        let ascii = flow.to_ascii();

        assert!(ascii.contains("执行流程时间线"));
        assert!(ascii.contains("测试步骤"));
        assert!(ascii.contains("10.00ms"));
    }
}