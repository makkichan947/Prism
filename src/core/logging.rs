//! 高级树形日志系统
//!
//! 支持依赖关系追踪、树形结构显示和智能日志分析

use super::{Engine, EngineState};
use crate::math::{Vec2, Vec3};

use std::collections::{HashMap, VecDeque, HashSet};
use std::sync::{Arc, RwLock, Mutex};
use std::time::{Duration, Instant, SystemTime};
use std::fmt;

/// 日志级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    /// 追踪信息
    Trace = 0,
    /// 调试信息
    Debug = 1,
    /// 一般信息
    Info = 2,
    /// 警告信息
    Warn = 3,
    /// 错误信息
    Error = 4,
    /// 致命错误
    Fatal = 5,
    /// 关闭日志
    Off = 6,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogLevel::Trace => write!(f, "TRACE"),
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
            LogLevel::Fatal => write!(f, "FATAL"),
            LogLevel::Off => write!(f, "OFF"),
        }
    }
}

/// 日志节点类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogNodeType {
    /// 根节点
    Root,
    /// 系统节点
    System(String),
    /// 组件节点
    Component(String),
    /// 函数调用节点
    Function(String),
    /// 循环节点
    Loop(String),
    /// 条件节点
    Condition(String),
    /// 资源节点
    Resource(String),
    /// 性能节点
    Performance(String),
    /// 错误节点
    Error(String),
}

/// 日志节点状态
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogNodeState {
    /// 节点开始
    Started,
    /// 节点进行中
    Running,
    /// 节点完成
    Completed,
    /// 节点失败
    Failed,
    /// 节点跳过
    Skipped,
    /// 节点取消
    Cancelled,
}

/// 日志节点
#[derive(Debug, Clone)]
pub struct LogNode {
    /// 节点ID
    pub id: u64,
    /// 节点名称
    pub name: String,
    /// 节点类型
    pub node_type: LogNodeType,
    /// 节点状态
    pub state: LogNodeState,
    /// 父节点ID
    pub parent_id: Option<u64>,
    /// 子节点ID列表
    pub children: Vec<u64>,
    /// 开始时间
    pub start_time: Instant,
    /// 结束时间
    pub end_time: Option<Instant>,
    /// 持续时间
    pub duration: Option<Duration>,
    /// 日志级别
    pub level: LogLevel,
    /// 日志消息
    pub message: String,
    /// 附加数据
    pub data: HashMap<String, String>,
    /// 标签
    pub tags: Vec<String>,
    /// 调用栈深度
    pub depth: usize,
    /// 线程ID
    pub thread_id: std::thread::ThreadId,
    /// 源代码位置
    pub source_location: Option<String>,
}

impl LogNode {
    pub fn new(name: String, node_type: LogNodeType, level: LogLevel, message: String) -> Self {
        Self {
            id: generate_node_id(),
            name,
            node_type,
            state: LogNodeState::Started,
            parent_id: None,
            children: Vec::new(),
            start_time: Instant::now(),
            end_time: None,
            duration: None,
            level,
            message,
            data: HashMap::new(),
            tags: Vec::new(),
            depth: 0,
            thread_id: std::thread::current().id(),
            source_location: None,
        }
    }

    /// 完成节点
    pub fn complete(&mut self, state: LogNodeState) {
        self.end_time = Some(Instant::now());
        self.duration = Some(self.start_time.elapsed());
        self.state = state;
    }

    /// 添加数据
    pub fn with_data(mut self, key: String, value: String) -> Self {
        self.data.insert(key, value);
        self
    }

    /// 添加标签
    pub fn with_tag(mut self, tag: String) -> Self {
        self.tags.push(tag);
        self
    }

    /// 设置源代码位置
    pub fn with_source_location(mut self, location: String) -> Self {
        self.source_location = Some(location);
        self
    }

    /// 计算执行时间（毫秒）
    pub fn execution_time_ms(&self) -> f32 {
        if let Some(duration) = self.duration {
            duration.as_secs_f32() * 1000.0
        } else {
            self.start_time.elapsed().as_secs_f32() * 1000.0
        }
    }

    /// 检查是否包含标签
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.contains(&tag.to_string())
    }

    /// 获取数据
    pub fn get_data(&self, key: &str) -> Option<&str> {
        self.data.get(key).map(|s| s.as_str())
    }
}

/// 树形日志管理器
pub struct TreeLogger {
    /// 根节点ID
    root_id: u64,
    /// 所有节点
    nodes: HashMap<u64, LogNode>,
    /// 当前活动节点栈
    active_nodes: Vec<u64>,
    /// 节点计数器
    node_counter: u64,
    /// 日志过滤器
    filters: Vec<Box<dyn LogFilter>>,
    /// 日志格式化器
    formatters: HashMap<String, Box<dyn LogFormatter>>,
    /// 日志输出目标
    outputs: Vec<Box<dyn LogOutput>>,
    /// 配置
    config: TreeLoggerConfig,
    /// 性能统计
    stats: LoggerStats,
}

/// 树形日志配置
#[derive(Debug, Clone)]
pub struct TreeLoggerConfig {
    /// 启用树形结构
    pub enable_tree_structure: bool,
    /// 启用依赖追踪
    pub enable_dependency_tracking: bool,
    /// 启用性能分析
    pub enable_performance_analysis: bool,
    /// 最大节点数量
    pub max_nodes: usize,
    /// 自动清理间隔（秒）
    pub cleanup_interval_secs: f32,
    /// 启用彩色输出
    pub enable_colors: bool,
    /// 启用时间戳
    pub enable_timestamps: bool,
    /// 启用线程信息
    pub enable_thread_info: bool,
    /// 启用源代码位置
    pub enable_source_location: bool,
}

impl Default for TreeLoggerConfig {
    fn default() -> Self {
        Self {
            enable_tree_structure: true,
            enable_dependency_tracking: true,
            enable_performance_analysis: true,
            max_nodes: 10000,
            cleanup_interval_secs: 60.0,
            enable_colors: true,
            enable_timestamps: true,
            enable_thread_info: true,
            enable_source_location: true,
        }
    }
}

/// 日志过滤器trait
pub trait LogFilter: Send + Sync {
    /// 检查日志是否应该被记录
    fn should_log(&self, node: &LogNode) -> bool;

    /// 获取过滤器名称
    fn name(&self) -> &str;
}

/// 日志格式化器trait
pub trait LogFormatter: Send + Sync {
    /// 格式化日志节点
    fn format(&self, node: &LogNode, config: &TreeLoggerConfig) -> String;

    /// 获取格式化器名称
    fn name(&self) -> &str;

    /// 支持的输出格式
    fn supported_formats(&self) -> Vec<String>;
}

/// 日志输出trait
pub trait LogOutput: Send + Sync {
    /// 输出日志节点
    fn output(&self, node: &LogNode);

    /// 刷新输出缓冲区
    fn flush(&self);

    /// 获取输出目标名称
    fn name(&self) -> &str;
}

/// 日志统计信息
#[derive(Debug, Clone)]
pub struct LoggerStats {
    /// 总节点数量
    pub total_nodes: u64,
    /// 当前活跃节点数量
    pub active_nodes: usize,
    /// 错误节点数量
    pub error_nodes: u64,
    /// 平均执行时间（毫秒）
    pub average_execution_time_ms: f32,
    /// 最长执行时间（毫秒）
    pub max_execution_time_ms: f32,
    /// 日志输出数量
    pub log_output_count: u64,
    /// 过滤掉的日志数量
    pub filtered_count: u64,
    /// 最后清理时间
    pub last_cleanup: Instant,
}

impl LoggerStats {
    pub fn new() -> Self {
        Self {
            total_nodes: 0,
            active_nodes: 0,
            error_nodes: 0,
            average_execution_time_ms: 0.0,
            max_execution_time_ms: 0.0,
            log_output_count: 0,
            filtered_count: 0,
            last_cleanup: Instant::now(),
        }
    }
}

impl Default for LoggerStats {
    fn default() -> Self {
        Self::new()
    }
}

/// 依赖关系追踪器
pub struct DependencyTracker {
    /// 系统依赖图
    dependency_graph: HashMap<String, Vec<String>>,
    /// 执行依赖图
    execution_dependencies: HashMap<String, Vec<String>>,
    /// 循环依赖检测
    cycle_detector: CycleDetector,
    /// 依赖解析器
    dependency_resolver: DependencyResolver,
}

/// 循环依赖检测器
struct CycleDetector {
    /// 访问状态
    visiting: HashSet<String>,
    /// 已访问节点
    visited: HashSet<String>,
}

impl CycleDetector {
    pub fn new() -> Self {
        Self {
            visiting: HashSet::new(),
            visited: HashSet::new(),
        }
    }

    /// 检测循环依赖
    pub fn detect_cycles(&mut self, dependencies: &HashMap<String, Vec<String>>) -> Vec<Vec<String>> {
        self.visiting.clear();
        self.visited.clear();

        let mut cycles = Vec::new();

        for node in dependencies.keys() {
            if !self.visited.contains(node) {
                if let Some(cycle) = self.dfs_detect(node, dependencies) {
                    cycles.push(cycle);
                }
            }
        }

        cycles
    }

    /// 深度优先搜索检测循环
    fn dfs_detect(&mut self, node: &str, dependencies: &HashMap<String, Vec<String>>) -> Option<Vec<String>> {
        if self.visiting.contains(node) {
            return Some(vec![node.to_string()]);
        }

        if self.visited.contains(node) {
            return None;
        }

        self.visiting.insert(node.to_string());

        if let Some(deps) = dependencies.get(node) {
            for dep in deps {
                if let Some(mut cycle) = self.dfs_detect(dep, dependencies) {
                    if cycle.last() == Some(node) {
                        cycle.push(node.to_string());
                        return Some(cycle);
                    }
                }
            }
        }

        self.visiting.remove(node);
        self.visited.insert(node.to_string());

        None
    }
}

/// 依赖关系解析器
struct DependencyResolver {
    /// 拓扑排序结果
    sorted_order: Vec<String>,
    /// 访问状态
    visited: HashSet<String>,
    /// 临时访问状态
    temp_visited: HashSet<String>,
}

impl DependencyResolver {
    pub fn new() -> Self {
        Self {
            sorted_order: Vec::new(),
            visited: HashSet::new(),
            temp_visited: HashSet::new(),
        }
    }

    /// 执行拓扑排序
    pub fn topological_sort(&mut self, dependencies: &HashMap<String, Vec<String>>) -> Result<Vec<String>, String> {
        self.sorted_order.clear();
        self.visited.clear();
        self.temp_visited.clear();

        for node in dependencies.keys() {
            if !self.visited.contains(node) {
                self.dfs_sort(node, dependencies)?;
            }
        }

        self.sorted_order.reverse();
        Ok(self.sorted_order.clone())
    }

    /// 深度优先排序
    fn dfs_sort(&mut self, node: &str, dependencies: &HashMap<String, Vec<String>>) -> Result<(), String> {
        if self.temp_visited.contains(node) {
            return Err(format!("Circular dependency detected involving: {}", node));
        }

        if self.visited.contains(node) {
            return Ok(());
        }

        self.temp_visited.insert(node.to_string());

        if let Some(deps) = dependencies.get(node) {
            for dep in deps {
                self.dfs_sort(dep, dependencies)?;
            }
        }

        self.temp_visited.remove(node);
        self.visited.insert(node.to_string());
        self.sorted_order.push(node.to_string());

        Ok(())
    }
}

impl TreeLogger {
    /// 创建新的树形日志管理器
    pub fn new(config: TreeLoggerConfig) -> Self {
        let mut logger = Self {
            root_id: 0,
            nodes: HashMap::new(),
            active_nodes: Vec::new(),
            node_counter: 1,
            filters: Vec::new(),
            formatters: HashMap::new(),
            outputs: Vec::new(),
            config,
            stats: LoggerStats::new(),
        };

        // 创建根节点
        let root_node = LogNode::new("Root".to_string(), LogNodeType::Root, LogLevel::Info, "日志树根节点".to_string());
        logger.nodes.insert(logger.root_id, root_node);

        // 添加默认格式化器
        logger.add_default_formatters();

        // 添加默认输出
        logger.add_default_outputs();

        logger
    }

    /// 开始新的日志节点
    pub fn begin_node(&mut self, name: String, node_type: LogNodeType, level: LogLevel, message: String) -> u64 {
        let node_id = self.node_counter;
        self.node_counter += 1;

        let mut node = LogNode::new(name, node_type, level, message);
        node.depth = self.active_nodes.len();

        // 设置父节点
        if let Some(parent_id) = self.active_nodes.last() {
            node.parent_id = Some(*parent_id);

            if let Some(parent) = self.nodes.get_mut(parent_id) {
                parent.children.push(node_id);
            }
        }

        self.nodes.insert(node_id, node);
        self.active_nodes.push(node_id);
        self.stats.total_nodes += 1;

        node_id
    }

    /// 结束当前日志节点
    pub fn end_node(&mut self, node_id: u64, state: LogNodeState) {
        if let Some(node) = self.nodes.get_mut(&node_id) {
            node.complete(state);

            // 从活跃节点栈中移除
            if let Some(last_active) = self.active_nodes.last() {
                if *last_active == node_id {
                    self.active_nodes.pop();
                }
            }

            // 输出日志
            self.output_node(node);

            // 更新统计
            if matches!(state, LogNodeState::Failed) {
                self.stats.error_nodes += 1;
            }

            if let Some(duration) = node.duration {
                let duration_ms = duration.as_secs_f32() * 1000.0;
                if duration_ms > self.stats.max_execution_time_ms {
                    self.stats.max_execution_time_ms = duration_ms;
                }
            }
        }
    }

    /// 结束当前最深层的节点
    pub fn end_current_node(&mut self, state: LogNodeState) {
        if let Some(current_node_id) = self.active_nodes.last() {
            self.end_node(*current_node_id, state);
        }
    }

    /// 添加日志过滤器
    pub fn add_filter(&mut self, filter: Box<dyn LogFilter>) {
        self.filters.push(filter);
    }

    /// 添加日志格式化器
    pub fn add_formatter(&mut self, name: String, formatter: Box<dyn LogFormatter>) {
        self.formatters.insert(name, formatter);
    }

    /// 添加日志输出
    pub fn add_output(&mut self, output: Box<dyn LogOutput>) {
        self.outputs.push(output);
    }

    /// 输出日志节点
    fn output_node(&mut self, node: &LogNode) {
        // 应用过滤器
        let mut should_output = true;
        for filter in &self.filters {
            if !filter.should_log(node) {
                should_output = false;
                self.stats.filtered_count += 1;
                break;
            }
        }

        if should_output {
            // 格式化日志
            let formatter = self.formatters.get("default").unwrap();
            let formatted = formatter.format(node, &self.config);

            // 输出日志
            for output in &self.outputs {
                output.output(node);
            }

            self.stats.log_output_count += 1;
        }
    }

    /// 添加默认格式化器
    fn add_default_formatters(&mut self) {
        // 树形格式化器
        let tree_formatter = TreeFormatter::new();
        self.formatters.insert("tree".to_string(), Box::new(tree_formatter));

        // JSON格式化器
        let json_formatter = JsonFormatter::new();
        self.formatters.insert("json".to_string(), Box::new(json_formatter));

        // 简洁格式化器
        let compact_formatter = CompactFormatter::new();
        self.formatters.insert("compact".to_string(), Box::new(compact_formatter));

        // 设置默认格式化器
        if self.config.enable_tree_structure {
            self.formatters.insert("default".to_string(), Box::new(TreeFormatter::new()));
        } else {
            self.formatters.insert("default".to_string(), Box::new(CompactFormatter::new()));
        }
    }

    /// 添加默认输出
    fn add_default_outputs(&mut self) {
        // 控制台输出
        let console_output = ConsoleOutput::new(self.config.enable_colors);
        self.outputs.push(Box::new(console_output));

        // 文件输出
        if let Ok(file_output) = FileOutput::new("prism.log") {
            self.outputs.push(Box::new(file_output));
        }
    }

    /// 生成依赖关系树
    pub fn generate_dependency_tree(&self) -> DependencyTree {
        let mut tree = DependencyTree::new();

        for node in self.nodes.values() {
            tree.add_node(node.clone());
        }

        tree
    }

    /// 分析性能热点
    pub fn analyze_performance_hotspots(&self) -> Vec<PerformanceHotspot> {
        let mut hotspots = Vec::new();

        for node in self.nodes.values() {
            if let Some(duration) = node.duration {
                let duration_ms = duration.as_secs_f32() * 1000.0;

                if duration_ms > 10.0 { // 超过10ms的任务
                    hotspots.push(PerformanceHotspot {
                        node_id: node.id,
                        node_name: node.name.clone(),
                        node_type: node.node_type.clone(),
                        execution_time_ms: duration_ms,
                        call_count: 1,
                        average_time_ms: duration_ms,
                        max_time_ms: duration_ms,
                        total_time_ms: duration_ms,
                    });
                }
            }
        }

        // 按执行时间排序
        hotspots.sort_by(|a, b| b.execution_time_ms.partial_cmp(&a.execution_time_ms).unwrap_or(std::cmp::Ordering::Equal));

        hotspots
    }

    /// 生成执行时间线
    pub fn generate_timeline(&self) -> ExecutionTimeline {
        let mut timeline = ExecutionTimeline::new();

        for node in self.nodes.values() {
            timeline.add_event(ExecutionEvent {
                timestamp: node.start_time,
                node_id: node.id,
                event_type: ExecutionEventType::NodeStarted,
                node_name: node.name.clone(),
                duration: node.duration,
            });

            if let Some(end_time) = node.end_time {
                timeline.add_event(ExecutionEvent {
                    timestamp: end_time,
                    node_id: node.id,
                    event_type: ExecutionEventType::NodeCompleted,
                    node_name: node.name.clone(),
                    duration: node.duration,
                });
            }
        }

        timeline
    }

    /// 清理旧节点
    pub fn cleanup_old_nodes(&mut self) {
        let cutoff_time = Instant::now() - Duration::from_secs_f32(self.config.cleanup_interval_secs);

        let mut to_remove = Vec::new();
        for (id, node) in &self.nodes {
            if node.start_time < cutoff_time && node.duration.is_some() {
                to_remove.push(*id);
            }
        }

        for id in to_remove {
            self.nodes.remove(&id);
        }

        self.stats.last_cleanup = Instant::now();
    }

    /// 获取日志树
    pub fn log_tree(&self) -> &HashMap<u64, LogNode> {
        &self.nodes
    }

    /// 获取统计信息
    pub fn stats(&self) -> &LoggerStats {
        &self.stats
    }

    /// 导出日志树为JSON
    pub fn export_as_json(&self) -> Result<String, Box<dyn std::error::Error>> {
        let tree = self.generate_dependency_tree();
        Ok(serde_json::to_string_pretty(&tree)?)
    }

    /// 导出日志树为DOT格式（Graphviz）
    pub fn export_as_dot(&self) -> String {
        let mut dot = String::from("digraph LogTree {\n");
        dot.push_str("    node [shape=box];\n");
        dot.push_str("    rankdir=TB;\n");

        for node in self.nodes.values() {
            let color = match node.level {
                LogLevel::Trace => "lightblue",
                LogLevel::Debug => "lightgreen",
                LogLevel::Info => "white",
                LogLevel::Warn => "yellow",
                LogLevel::Error => "red",
                LogLevel::Fatal => "darkred",
                LogLevel::Off => "gray",
            };

            dot.push_str(&format!(
                "    node_{} [label=\"{}\\n{:.2}ms\", fillcolor={}, style=filled];\n",
                node.id, node.name, node.execution_time_ms(), color
            ));
        }

        for node in self.nodes.values() {
            for child_id in &node.children {
                dot.push_str(&format!("    node_{} -> node_{};\n", node.id, child_id));
            }
        }

        dot.push_str("}\n");
        dot
    }
}

/// 树形格式化器
struct TreeFormatter {
    show_timestamps: bool,
    show_thread_id: bool,
    show_source_location: bool,
}

impl TreeFormatter {
    pub fn new() -> Self {
        Self {
            show_timestamps: true,
            show_thread_id: true,
            show_source_location: true,
        }
    }
}

impl LogFormatter for TreeFormatter {
    fn format(&self, node: &LogNode, config: &TreeLoggerConfig) -> String {
        let mut output = String::new();

        // 添加树形结构前缀
        for _ in 0..node.depth {
            output.push_str("  ");
        }

        if node.depth > 0 {
            output.push_str("└─ ");
        }

        // 添加级别指示符
        let level_indicator = match node.level {
            LogLevel::Trace => "🔍",
            LogLevel::Debug => "🐛",
            LogLevel::Info => "ℹ️",
            LogLevel::Warn => "⚠️",
            LogLevel::Error => "❌",
            LogLevel::Fatal => "💀",
            LogLevel::Off => "🚫",
        };

        output.push_str(&format!("{} ", level_indicator));

        // 添加节点名称和消息
        output.push_str(&format!("[{}] {}", node.name, node.message));

        // 添加执行时间
        if let Some(duration) = node.duration {
            output.push_str(&format!(" ({:.2}ms)", duration.as_secs_f32() * 1000.0));
        }

        // 添加时间戳
        if config.enable_timestamps {
            let timestamp = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs_f32();
            output.push_str(&format!(" @ {:.3}s", timestamp));
        }

        // 添加线程ID
        if config.enable_thread_info {
            output.push_str(&format!(" [Thread: {:?}]", node.thread_id));
        }

        // 添加源代码位置
        if config.enable_source_location {
            if let Some(location) = &node.source_location {
                output.push_str(&format!(" ({})", location));
            }
        }

        // 添加状态指示符
        let state_indicator = match node.state {
            LogNodeState::Started => "▶️",
            LogNodeState::Running => "⏳",
            LogNodeState::Completed => "✅",
            LogNodeState::Failed => "❌",
            LogNodeState::Skipped => "⏭️",
            LogNodeState::Cancelled => "⏹️",
        };

        output.push_str(&format!(" {}", state_indicator));

        output
    }

    fn name(&self) -> &str {
        "tree"
    }

    fn supported_formats(&self) -> Vec<String> {
        vec!["tree".to_string(), "hierarchical".to_string()]
    }
}

/// JSON格式化器
struct JsonFormatter {
    pretty_print: bool,
}

impl JsonFormatter {
    pub fn new() -> Self {
        Self {
            pretty_print: true,
        }
    }
}

impl LogFormatter for JsonFormatter {
    fn format(&self, node: &LogNode, _config: &TreeLoggerConfig) -> String {
        let json_value = serde_json::json!({
            "id": node.id,
            "name": node.name,
            "type": format!("{:?}", node.node_type),
            "state": format!("{:?}", node.state),
            "level": format!("{}", node.level),
            "message": node.message,
            "start_time": node.start_time.elapsed().as_secs_f32(),
            "duration_ms": node.execution_time_ms(),
            "depth": node.depth,
            "thread_id": format!("{:?}", node.thread_id),
            "source_location": node.source_location,
            "data": node.data,
            "tags": node.tags,
        });

        if self.pretty_print {
            serde_json::to_string_pretty(&json_value).unwrap_or_else(|_| json_value.to_string())
        } else {
            json_value.to_string()
        }
    }

    fn name(&self) -> &str {
        "json"
    }

    fn supported_formats(&self) -> Vec<String> {
        vec!["json".to_string(), "json_pretty".to_string()]
    }
}

/// 简洁格式化器
struct CompactFormatter {
    show_essential_only: bool,
}

impl CompactFormatter {
    pub fn new() -> Self {
        Self {
            show_essential_only: true,
        }
    }
}

impl LogFormatter for CompactFormatter {
    fn format(&self, node: &LogNode, _config: &TreeLoggerConfig) -> String {
        format!(
            "[{}] {} - {} ({:.1}ms)",
            node.level,
            node.name,
            node.message,
            node.execution_time_ms()
        )
    }

    fn name(&self) -> &str {
        "compact"
    }

    fn supported_formats(&self) -> Vec<String> {
        vec!["compact".to_string(), "minimal".to_string()]
    }
}

/// 控制台输出
struct ConsoleOutput {
    enable_colors: bool,
}

impl ConsoleOutput {
    pub fn new(enable_colors: bool) -> Self {
        Self { enable_colors }
    }
}

impl LogOutput for ConsoleOutput {
    fn output(&self, node: &LogNode) {
        println!("{}", self.format_node(node));
    }

    fn flush(&self) {
        use std::io::{self, Write};
        io::stdout().flush().ok();
    }

    fn name(&self) -> &str {
        "console"
    }
}

impl ConsoleOutput {
    fn format_node(&self, node: &LogNode) -> String {
        if !self.enable_colors {
            return format!("[{}] {} - {}", node.level, node.name, node.message);
        }

        let color_code = match node.level {
            LogLevel::Trace => "\x1b[36m",    // 青色
            LogLevel::Debug => "\x1b[35m",    // 紫色
            LogLevel::Info => "\x1b[32m",     // 绿色
            LogLevel::Warn => "\x1b[33m",     // 黄色
            LogLevel::Error => "\x1b[31m",    // 红色
            LogLevel::Fatal => "\x1b[91m",    // 亮红色
            LogLevel::Off => "\x1b[90m",      // 灰色
        };

        let reset_code = "\x1b[0m";

        format!(
            "{}[{}]{} {} - {}",
            color_code, node.level, reset_code, node.name, node.message
        )
    }
}

/// 文件输出
struct FileOutput {
    file_path: String,
}

impl FileOutput {
    pub fn new(file_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            file_path: file_path.to_string(),
        })
    }
}

impl LogOutput for FileOutput {
    fn output(&self, node: &LogNode) {
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)
        {
            use std::io::Write;
            writeln!(file, "[{}] {} - {}", node.level, node.name, node.message).ok();
        }
    }

    fn flush(&self) {
        // 文件输出不需要显式刷新
    }

    fn name(&self) -> &str {
        "file"
    }
}

/// 依赖关系树
#[derive(Debug, Clone)]
pub struct DependencyTree {
    nodes: HashMap<u64, LogNode>,
}

impl DependencyTree {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
        }
    }

    pub fn add_node(&mut self, node: LogNode) {
        self.nodes.insert(node.id, node);
    }

    /// 生成DOT格式的依赖图
    pub fn to_dot(&self) -> String {
        let mut dot = String::from("digraph DependencyTree {\n");
        dot.push_str("    node [shape=box];\n");
        dot.push_str("    rankdir=TB;\n");

        for node in self.nodes.values() {
            let color = match node.level {
                LogLevel::Trace => "lightblue",
                LogLevel::Debug => "lightgreen",
                LogLevel::Info => "white",
                LogLevel::Warn => "yellow",
                LogLevel::Error => "red",
                LogLevel::Fatal => "darkred",
                LogLevel::Off => "gray",
            };

            dot.push_str(&format!(
                "    node_{} [label=\"{}\\n{:.2}ms\", fillcolor={}, style=filled];\n",
                node.id, node.name, node.execution_time_ms(), color
            ));
        }

        for node in self.nodes.values() {
            for child_id in &node.children {
                dot.push_str(&format!("    node_{} -> node_{};\n", node.id, child_id));
            }
        }

        dot.push_str("}\n");
        dot
    }

    /// 获取根节点
    pub fn root_nodes(&self) -> Vec<&LogNode> {
        self.nodes.values().filter(|node| node.parent_id.is_none()).collect()
    }

    /// 获取叶子节点
    pub fn leaf_nodes(&self) -> Vec<&LogNode> {
        self.nodes.values().filter(|node| node.children.is_empty()).collect()
    }

    /// 计算树的高度
    pub fn height(&self) -> usize {
        fn node_height(nodes: &HashMap<u64, LogNode>, node_id: u64, visited: &mut HashSet<u64>) -> usize {
            if visited.contains(&node_id) {
                return 0;
            }

            visited.insert(node_id);

            if let Some(node) = nodes.get(&node_id) {
                let mut max_child_height = 0;
                for child_id in &node.children {
                    max_child_height = max_child_height.max(node_height(nodes, *child_id, visited));
                }
                max_child_height + 1
            } else {
                0
            }
        }

        let mut visited = HashSet::new();
        let mut max_height = 0;

        for node in self.nodes.values() {
            if node.parent_id.is_none() {
                max_height = max_height.max(node_height(&self.nodes, node.id, &mut visited));
            }
        }

        max_height
    }
}

/// 执行时间线
#[derive(Debug, Clone)]
pub struct ExecutionTimeline {
    events: Vec<ExecutionEvent>,
}

impl ExecutionTimeline {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
        }
    }

    pub fn add_event(&mut self, event: ExecutionEvent) {
        self.events.push(event);
    }

    /// 按时间排序事件
    pub fn sort_by_time(&mut self) {
        self.events.sort_by_key(|e| e.timestamp);
    }

    /// 获取时间范围
    pub fn time_range(&self) -> Option<(Instant, Instant)> {
        if self.events.is_empty() {
            return None;
        }

        let start = self.events.iter().map(|e| e.timestamp).min()?;
        let end = self.events.iter().map(|e| e.timestamp).max()?;
        Some((start, end))
    }

    /// 获取总执行时间
    pub fn total_duration(&self) -> Option<Duration> {
        self.time_range().map(|(start, end)| end.duration_since(start))
    }
}

/// 执行事件
#[derive(Debug, Clone)]
pub struct ExecutionEvent {
    pub timestamp: Instant,
    pub node_id: u64,
    pub event_type: ExecutionEventType,
    pub node_name: String,
    pub duration: Option<Duration>,
}

/// 执行事件类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionEventType {
    NodeStarted,
    NodeCompleted,
    SystemStarted,
    SystemCompleted,
}

/// 性能热点
#[derive(Debug, Clone)]
pub struct PerformanceHotspot {
    pub node_id: u64,
    pub node_name: String,
    pub node_type: LogNodeType,
    pub execution_time_ms: f32,
    pub call_count: u32,
    pub average_time_ms: f32,
    pub max_time_ms: f32,
    pub total_time_ms: f32,
}

/// 生成节点ID
fn generate_node_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    COUNTER.fetch_add(1, Ordering::Relaxed)
}

impl Default for TreeLogger {
    fn default() -> Self {
        Self::new(TreeLoggerConfig::default())
    }
}

/// 级别过滤器
pub struct LevelFilter {
    min_level: LogLevel,
}

impl LevelFilter {
    pub fn new(min_level: LogLevel) -> Self {
        Self { min_level }
    }
}

impl LogFilter for LevelFilter {
    fn should_log(&self, node: &LogNode) -> bool {
        node.level >= self.min_level
    }

    fn name(&self) -> &str {
        "level_filter"
    }
}

/// 类型过滤器
pub struct TypeFilter {
    allowed_types: HashSet<LogNodeType>,
}

impl TypeFilter {
    pub fn new(allowed_types: Vec<LogNodeType>) -> Self {
        Self {
            allowed_types: allowed_types.into_iter().collect(),
        }
    }
}

impl LogFilter for TypeFilter {
    fn should_log(&self, node: &LogNode) -> bool {
        self.allowed_types.contains(&node.node_type)
    }

    fn name(&self) -> &str {
        "type_filter"
    }
}

/// 性能过滤器
pub struct PerformanceFilter {
    max_execution_time_ms: f32,
}

impl PerformanceFilter {
    pub fn new(max_execution_time_ms: f32) -> Self {
        Self { max_execution_time_ms }
    }
}

impl LogFilter for PerformanceFilter {
    fn should_log(&self, node: &LogNode) -> bool {
        node.execution_time_ms() <= self.max_execution_time_ms
    }

    fn name(&self) -> &str {
        "performance_filter"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_node_creation() {
        let node = LogNode::new(
            "test_node".to_string(),
            LogNodeType::System("test".to_string()),
            LogLevel::Info,
            "测试节点".to_string(),
        );

        assert_eq!(node.name, "test_node");
        assert_eq!(node.level, LogLevel::Info);
        assert_eq!(node.state, LogNodeState::Started);
        assert!(node.duration.is_none());
    }

    #[test]
    fn test_log_node_completion() {
        let mut node = LogNode::new(
            "test_node".to_string(),
            LogNodeType::System("test".to_string()),
            LogLevel::Info,
            "测试节点".to_string(),
        );

        std::thread::sleep(Duration::from_millis(10));
        node.complete(LogNodeState::Completed);

        assert_eq!(node.state, LogNodeState::Completed);
        assert!(node.duration.is_some());
        assert!(node.execution_time_ms() >= 10.0);
    }

    #[test]
    fn test_tree_logger() {
        let mut logger = TreeLogger::new(TreeLoggerConfig::default());

        let node_id = logger.begin_node(
            "test_system".to_string(),
            LogNodeType::System("test".to_string()),
            LogLevel::Info,
            "测试系统".to_string(),
        );

        std::thread::sleep(Duration::from_millis(5));

        logger.end_node(node_id, LogNodeState::Completed);

        assert!(logger.nodes.contains_key(&node_id));
        assert_eq!(logger.active_nodes.len(), 0);
    }

    #[test]
    fn test_dependency_tree() {
        let mut tree = DependencyTree::new();

        let node1 = LogNode::new(
            "node1".to_string(),
            LogNodeType::System("system1".to_string()),
            LogLevel::Info,
            "节点1".to_string(),
        );

        let node2 = LogNode::new(
            "node2".to_string(),
            LogNodeType::System("system2".to_string()),
            LogLevel::Info,
            "节点2".to_string(),
        );

        tree.add_node(node1);
        tree.add_node(node2);

        let dot_output = tree.to_dot();
        assert!(dot_output.contains("digraph DependencyTree"));
        assert!(dot_output.contains("node_"));
    }

    #[test]
    fn test_log_filters() {
        let node = LogNode::new(
            "test".to_string(),
            LogNodeType::System("test".to_string()),
            LogLevel::Warn,
            "测试".to_string(),
        );

        // 测试级别过滤器
        let level_filter = LevelFilter::new(LogLevel::Error);
        assert!(!level_filter.should_log(&node));

        let level_filter2 = LevelFilter::new(LogLevel::Warn);
        assert!(level_filter2.should_log(&node));

        // 测试类型过滤器
        let type_filter = TypeFilter::new(vec![LogNodeType::System("test".to_string())]);
        assert!(type_filter.should_log(&node));

        let type_filter2 = TypeFilter::new(vec![LogNodeType::Component("other".to_string())]);
        assert!(!type_filter2.should_log(&node));
    }
}