//! 性能监控系统
//!
//! 提供实时性能分析、瓶颈检测和性能优化建议

use super::{Engine, EngineStats};
use crate::rendering::{Renderer, RenderStats};
use crate::physics::PhysicsWorld;
use crate::audio::AudioEngine;
use crate::scene::SceneManager;

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};
use std::sync::{Arc, RwLock};

/// 性能监控器
pub struct PerformanceMonitor {
    /// 性能采样历史
    samples: VecDeque<PerformanceSample>,
    /// 最大采样数量
    max_samples: usize,
    /// 采样间隔
    sample_interval: Duration,
    /// 最后采样时间
    last_sample: Instant,
    /// 性能阈值配置
    thresholds: PerformanceThresholds,
    /// 性能警报
    alerts: Vec<PerformanceAlert>,
    /// 性能分析器
    analyzers: HashMap<String, Box<dyn PerformanceAnalyzer>>,
    /// 监控配置
    config: MonitorConfig,
}

/// 性能采样
#[derive(Debug, Clone)]
pub struct PerformanceSample {
    /// 采样时间
    pub timestamp: Instant,
    /// 帧时间（毫秒）
    pub frame_time_ms: f32,
    /// FPS
    pub fps: f32,
    /// CPU使用率（百分比）
    pub cpu_usage_percent: f32,
    /// 内存使用量（字节）
    pub memory_usage_bytes: u64,
    /// 渲染时间（毫秒）
    pub render_time_ms: f32,
    /// 物理时间（毫秒）
    pub physics_time_ms: f32,
    /// 音频时间（毫秒）
    pub audio_time_ms: f32,
    /// 系统负载
    pub system_load: SystemLoad,
}

impl PerformanceSample {
    pub fn new() -> Self {
        Self {
            timestamp: Instant::now(),
            frame_time_ms: 0.0,
            fps: 0.0,
            cpu_usage_percent: 0.0,
            memory_usage_bytes: 0,
            render_time_ms: 0.0,
            physics_time_ms: 0.0,
            audio_time_ms: 0.0,
            system_load: SystemLoad::new(),
        }
    }

    /// 计算性能得分（0-100，100为最佳性能）
    pub fn performance_score(&self) -> f32 {
        let mut score = 100.0;

        // FPS评分（目标60 FPS）
        if self.fps > 0.0 {
            let fps_score = if self.fps >= 60.0 {
                100.0
            } else if self.fps >= 30.0 {
                50.0 + (self.fps - 30.0) / 30.0 * 50.0
            } else {
                (self.fps / 30.0) * 50.0
            };
            score = score.min(fps_score);
        }

        // 帧时间评分（目标16.67ms）
        if self.frame_time_ms > 0.0 {
            let frame_score = if self.frame_time_ms <= 16.67 {
                100.0
            } else if self.frame_time_ms <= 33.33 {
                100.0 - (self.frame_time_ms - 16.67) / 16.66 * 50.0
            } else {
                50.0 - (self.frame_time_ms - 33.33) / 33.33 * 50.0
            };
            score = score.min(frame_score.max(0.0));
        }

        // CPU使用率评分
        let cpu_score = 100.0 - self.cpu_usage_percent.min(100.0);
        score = score.min(cpu_score);

        // 内存使用评分（假设4GB为阈值）
        const MEMORY_THRESHOLD: u64 = 4 * 1024 * 1024 * 1024;
        if self.memory_usage_bytes > 0 {
            let memory_score = if self.memory_usage_bytes <= MEMORY_THRESHOLD {
                100.0
            } else {
                100.0 - ((self.memory_usage_bytes - MEMORY_THRESHOLD) as f32 / MEMORY_THRESHOLD as f32 * 50.0).min(50.0)
            };
            score = score.min(memory_score);
        }

        score
    }
}

impl Default for PerformanceSample {
    fn default() -> Self {
        Self::new()
    }
}

/// 系统负载信息
#[derive(Debug, Clone)]
pub struct SystemLoad {
    /// CPU核心数量
    pub cpu_cores: usize,
    /// CPU频率（MHz）
    pub cpu_frequency_mhz: u64,
    /// 总内存（字节）
    pub total_memory_bytes: u64,
    /// 可用内存（字节）
    pub available_memory_bytes: u64,
    /// GPU内存使用（字节）
    pub gpu_memory_bytes: u64,
    /// 磁盘I/O使用率（百分比）
    pub disk_io_percent: f32,
    /// 网络I/O使用率（百分比）
    pub network_io_percent: f32,
}

impl SystemLoad {
    pub fn new() -> Self {
        Self {
            cpu_cores: num_cpus::get(),
            cpu_frequency_mhz: 0, // 需要平台特定代码获取
            total_memory_bytes: 0,
            available_memory_bytes: 0,
            gpu_memory_bytes: 0,
            disk_io_percent: 0.0,
            network_io_percent: 0.0,
        }
    }

    /// 计算内存使用率
    pub fn memory_usage_percent(&self) -> f32 {
        if self.total_memory_bytes > 0 {
            ((self.total_memory_bytes - self.available_memory_bytes) as f32 / self.total_memory_bytes as f32) * 100.0
        } else {
            0.0
        }
    }
}

impl Default for SystemLoad {
    fn default() -> Self {
        Self::new()
    }
}

/// 性能阈值配置
#[derive(Debug, Clone)]
pub struct PerformanceThresholds {
    /// FPS警告阈值
    pub fps_warning: f32,
    /// FPS严重阈值
    pub fps_critical: f32,
    /// 帧时间警告阈值（毫秒）
    pub frame_time_warning_ms: f32,
    /// 帧时间严重阈值（毫秒）
    pub frame_time_critical_ms: f32,
    /// CPU使用率警告阈值（百分比）
    pub cpu_usage_warning_percent: f32,
    /// CPU使用率严重阈值（百分比）
    pub cpu_usage_critical_percent: f32,
    /// 内存使用率警告阈值（百分比）
    pub memory_usage_warning_percent: f32,
    /// 内存使用率严重阈值（百分比）
    pub memory_usage_critical_percent: f32,
}

impl Default for PerformanceThresholds {
    fn default() -> Self {
        Self {
            fps_warning: 45.0,
            fps_critical: 30.0,
            frame_time_warning_ms: 22.0,
            frame_time_critical_ms: 33.0,
            cpu_usage_warning_percent: 70.0,
            cpu_usage_critical_percent: 90.0,
            memory_usage_warning_percent: 80.0,
            memory_usage_critical_percent: 95.0,
        }
    }
}

/// 性能警报
#[derive(Debug, Clone)]
pub struct PerformanceAlert {
    /// 警报ID
    pub id: String,
    /// 警报类型
    pub alert_type: AlertType,
    /// 警报级别
    pub severity: AlertSeverity,
    /// 警报消息
    pub message: String,
    /// 触发时间
    pub timestamp: Instant,
    /// 持续时间
    pub duration: Duration,
    /// 相关系统
    pub related_system: Option<String>,
    /// 建议解决方案
    pub suggestions: Vec<String>,
}

impl PerformanceAlert {
    pub fn new(alert_type: AlertType, severity: AlertSeverity, message: String) -> Self {
        Self {
            id: format!("alert_{}", Instant::now().elapsed().as_nanos()),
            alert_type,
            severity,
            message,
            timestamp: Instant::now(),
            duration: Duration::from_secs(0),
            related_system: None,
            suggestions: Vec::new(),
        }
    }

    /// 添加建议
    pub fn with_suggestion(mut self, suggestion: String) -> Self {
        self.suggestions.push(suggestion);
        self
    }

    /// 设置相关系统
    pub fn with_system(mut self, system: String) -> Self {
        self.related_system = Some(system);
        self
    }
}

/// 警报类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlertType {
    /// FPS过低
    LowFPS,
    /// 帧时间过长
    HighFrameTime,
    /// CPU使用率过高
    HighCPUUsage,
    /// 内存使用率过高
    HighMemoryUsage,
    /// 渲染性能问题
    RenderPerformance,
    /// 物理性能问题
    PhysicsPerformance,
    /// 音频性能问题
    AudioPerformance,
    /// 系统资源耗尽
    ResourceExhaustion,
    /// 热量过高
    ThermalThrottling,
}

/// 警报严重程度
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlertSeverity {
    /// 信息
    Info,
    /// 警告
    Warning,
    /// 严重
    Critical,
    /// 致命
    Fatal,
}

/// 性能分析器trait
pub trait PerformanceAnalyzer: Send + Sync {
    /// 分析性能数据
    fn analyze(&self, samples: &[PerformanceSample]) -> AnalysisResult;

    /// 获取分析器名称
    fn name(&self) -> &str;

    /// 获取支持的指标类型
    fn supported_metrics(&self) -> Vec<MetricType>;
}

/// 分析结果
#[derive(Debug, Clone)]
pub struct AnalysisResult {
    /// 分析器名称
    pub analyzer_name: String,
    /// 分析时间
    pub analysis_time: Instant,
    /// 发现的问题
    pub issues: Vec<PerformanceIssue>,
    /// 优化建议
    pub recommendations: Vec<PerformanceRecommendation>,
    /// 性能评分
    pub score: f32,
    /// 趋势分析
    pub trend: PerformanceTrend,
}

/// 性能问题
#[derive(Debug, Clone)]
pub struct PerformanceIssue {
    /// 问题类型
    pub issue_type: IssueType,
    /// 严重程度
    pub severity: IssueSeverity,
    /// 问题描述
    pub description: String,
    /// 影响的系统
    pub affected_systems: Vec<String>,
    /// 发生频率
    pub frequency: f32,
}

/// 性能建议
#[derive(Debug, Clone)]
pub struct PerformanceRecommendation {
    /// 建议类型
    pub recommendation_type: RecommendationType,
    /// 建议描述
    pub description: String,
    /// 预期改进
    pub expected_improvement: String,
    /// 实施难度
    pub difficulty: ImplementationDifficulty,
    /// 优先级
    pub priority: RecommendationPriority,
}

/// 性能趋势
#[derive(Debug, Clone)]
pub struct PerformanceTrend {
    /// FPS趋势
    pub fps_trend: TrendDirection,
    /// 帧时间趋势
    pub frame_time_trend: TrendDirection,
    /// 内存使用趋势
    pub memory_trend: TrendDirection,
    /// CPU使用趋势
    pub cpu_trend: TrendDirection,
    /// 预测的性能变化
    pub predicted_change: f32,
}

/// 趋势方向
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrendDirection {
    /// 改善
    Improving,
    /// 稳定
    Stable,
    /// 恶化
    Degrading,
    /// 未知
    Unknown,
}

/// 指标类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetricType {
    /// 帧率
    FPS,
    /// 帧时间
    FrameTime,
    /// CPU使用率
    CPUUsage,
    /// 内存使用量
    MemoryUsage,
    /// 渲染时间
    RenderTime,
    /// 物理时间
    PhysicsTime,
    /// 音频时间
    AudioTime,
    /// 系统负载
    SystemLoad,
}

/// 实施难度
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImplementationDifficulty {
    /// 简单
    Easy,
    /// 中等
    Medium,
    /// 困难
    Hard,
    /// 非常困难
    VeryHard,
}

/// 建议优先级
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecommendationPriority {
    /// 低优先级
    Low,
    /// 中优先级
    Medium,
    /// 高优先级
    High,
    /// 紧急
    Urgent,
}

/// 监控配置
#[derive(Debug, Clone)]
pub struct MonitorConfig {
    /// 启用性能监控
    pub enabled: bool,
    /// 采样频率（每秒采样次数）
    pub sample_rate_hz: f32,
    /// 保留历史数据时长（秒）
    pub history_duration_secs: f32,
    /// 启用警报
    pub alerts_enabled: bool,
    /// 警报阈值
    pub alert_thresholds: PerformanceThresholds,
    /// 自动优化建议
    pub auto_optimization: bool,
    /// 详细日志记录
    pub detailed_logging: bool,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            sample_rate_hz: 10.0,
            history_duration_secs: 300.0, // 5分钟
            alerts_enabled: true,
            alert_thresholds: PerformanceThresholds::default(),
            auto_optimization: false,
            detailed_logging: false,
        }
    }
}

impl PerformanceMonitor {
    /// 创建新的性能监控器
    pub fn new(config: MonitorConfig) -> Self {
        let max_samples = (config.sample_rate_hz * config.history_duration_secs) as usize;

        Self {
            samples: VecDeque::with_capacity(max_samples),
            max_samples,
            sample_interval: Duration::from_secs_f32(1.0 / config.sample_rate_hz),
            last_sample: Instant::now(),
            thresholds: config.alert_thresholds.clone(),
            alerts: Vec::new(),
            analyzers: HashMap::new(),
            config,
        }
    }

    /// 更新性能监控
    pub fn update(&mut self, engine: &Engine) {
        if !self.config.enabled {
            return;
        }

        // 检查是否需要采样
        if self.last_sample.elapsed() >= self.sample_interval {
            self.collect_sample(engine);
            self.last_sample = Instant::now();
        }

        // 检查警报条件
        if self.config.alerts_enabled {
            self.check_alerts();
        }

        // 清理旧采样数据
        self.cleanup_old_samples();
    }

    /// 收集性能采样
    fn collect_sample(&mut self, engine: &Engine) {
        let mut sample = PerformanceSample::new();

        // 收集引擎统计信息
        let engine_stats = engine.stats();
        sample.fps = 1000.0 / engine_stats.average_fps.max(1.0);
        sample.frame_time_ms = 1000.0 / sample.fps;

        // 收集渲染统计
        if let Ok(render_stats) = engine.renderer().stats() {
            sample.render_time_ms = render_stats.render_time_ms;
        }

        // 收集系统信息
        sample.system_load = SystemLoad::new();

        // 添加采样
        self.samples.push_back(sample);

        // 限制采样数量
        while self.samples.len() > self.max_samples {
            self.samples.pop_front();
        }
    }

    /// 检查警报条件
    fn check_alerts(&mut self) {
        if let Some(latest_sample) = self.samples.back() {
            // 检查FPS警报
            if latest_sample.fps < self.thresholds.fps_critical {
                self.add_alert(
                    AlertType::LowFPS,
                    AlertSeverity::Critical,
                    format!("FPS过低: {:.2}", latest_sample.fps),
                );
            } else if latest_sample.fps < self.thresholds.fps_warning {
                self.add_alert(
                    AlertType::LowFPS,
                    AlertSeverity::Warning,
                    format!("FPS偏低: {:.2}", latest_sample.fps),
                );
            }

            // 检查帧时间警报
            if latest_sample.frame_time_ms > self.thresholds.frame_time_critical_ms {
                self.add_alert(
                    AlertType::HighFrameTime,
                    AlertSeverity::Critical,
                    format!("帧时间过长: {:.2}ms", latest_sample.frame_time_ms),
                );
            } else if latest_sample.frame_time_ms > self.thresholds.frame_time_warning_ms {
                self.add_alert(
                    AlertType::HighFrameTime,
                    AlertSeverity::Warning,
                    format!("帧时间偏长: {:.2}ms", latest_sample.frame_time_ms),
                );
            }

            // 检查CPU使用率警报
            if latest_sample.cpu_usage_percent > self.thresholds.cpu_usage_critical_percent {
                self.add_alert(
                    AlertType::HighCPUUsage,
                    AlertSeverity::Critical,
                    format!("CPU使用率过高: {:.1}%", latest_sample.cpu_usage_percent),
                );
            } else if latest_sample.cpu_usage_percent > self.thresholds.cpu_usage_warning_percent {
                self.add_alert(
                    AlertType::HighCPUUsage,
                    AlertSeverity::Warning,
                    format!("CPU使用率偏高: {:.1}%", latest_sample.cpu_usage_percent),
                );
            }

            // 检查内存使用率警报
            let memory_percent = latest_sample.system_load.memory_usage_percent();
            if memory_percent > self.thresholds.memory_usage_critical_percent {
                self.add_alert(
                    AlertType::HighMemoryUsage,
                    AlertSeverity::Critical,
                    format!("内存使用率过高: {:.1}%", memory_percent),
                );
            } else if memory_percent > self.thresholds.memory_usage_warning_percent {
                self.add_alert(
                    AlertType::HighMemoryUsage,
                    AlertSeverity::Warning,
                    format!("内存使用率偏高: {:.1}%", memory_percent),
                );
            }
        }
    }

    /// 添加警报
    fn add_alert(&mut self, alert_type: AlertType, severity: AlertSeverity, message: String) {
        let alert = PerformanceAlert::new(alert_type, severity, message);
        self.alerts.push(alert);
    }

    /// 清理旧采样数据
    fn cleanup_old_samples(&mut self) {
        let cutoff_time = Instant::now() - Duration::from_secs_f32(self.config.history_duration_secs);

        while let Some(sample) = self.samples.front() {
            if sample.timestamp < cutoff_time {
                self.samples.pop_front();
            } else {
                break;
            }
        }
    }

    /// 添加性能分析器
    pub fn add_analyzer(&mut self, name: String, analyzer: Box<dyn PerformanceAnalyzer>) {
        self.analyzers.insert(name, analyzer);
    }

    /// 运行性能分析
    pub fn analyze_performance(&self) -> HashMap<String, AnalysisResult> {
        let mut results = HashMap::new();

        for (name, analyzer) in &self.analyzers {
            let result = analyzer.analyze(self.samples.make_contiguous());
            results.insert(name.clone(), result);
        }

        results
    }

    /// 获取性能历史数据
    pub fn performance_history(&self) -> &[PerformanceSample] {
        &self.samples
    }

    /// 获取最近的性能采样
    pub fn latest_sample(&self) -> Option<&PerformanceSample> {
        self.samples.back()
    }

    /// 获取平均性能指标
    pub fn average_metrics(&self) -> PerformanceMetrics {
        if self.samples.is_empty() {
            return PerformanceMetrics::default();
        }

        let mut total_fps = 0.0;
        let mut total_frame_time = 0.0;
        let mut total_cpu = 0.0;
        let mut total_memory = 0.0;
        let mut total_render_time = 0.0;
        let mut total_physics_time = 0.0;
        let mut total_audio_time = 0.0;

        for sample in &self.samples {
            total_fps += sample.fps;
            total_frame_time += sample.frame_time_ms;
            total_cpu += sample.cpu_usage_percent;
            total_memory += sample.memory_usage_bytes as f64;
            total_render_time += sample.render_time_ms;
            total_physics_time += sample.physics_time_ms;
            total_audio_time += sample.audio_time_ms;
        }

        let count = self.samples.len() as f32;

        PerformanceMetrics {
            average_fps: total_fps / count,
            average_frame_time_ms: total_frame_time / count,
            average_cpu_usage_percent: total_cpu / count,
            average_memory_usage_bytes: (total_memory / count as f64) as u64,
            average_render_time_ms: total_render_time / count,
            average_physics_time_ms: total_physics_time / count,
            average_audio_time_ms: total_audio_time / count,
            sample_count: self.samples.len(),
        }
    }

    /// 获取当前警报
    pub fn current_alerts(&self) -> &[PerformanceAlert] {
        &self.alerts
    }

    /// 清除警报
    pub fn clear_alerts(&mut self) {
        self.alerts.clear();
    }

    /// 获取性能报告
    pub fn generate_report(&self) -> PerformanceReport {
        let metrics = self.average_metrics();
        let analysis_results = self.analyze_performance();

        PerformanceReport {
            timestamp: Instant::now(),
            duration: self.config.history_duration_secs,
            metrics,
            analysis_results,
            alerts: self.alerts.clone(),
            recommendations: self.generate_recommendations(),
        }
    }

    /// 生成优化建议
    fn generate_recommendations(&self) -> Vec<PerformanceRecommendation> {
        let mut recommendations = Vec::new();

        if let Some(latest) = self.latest_sample() {
            // 基于当前性能指标生成建议
            if latest.fps < 30.0 {
                recommendations.push(PerformanceRecommendation {
                    recommendation_type: crate::core::config_manager::RecommendationType::OptimizePerformance,
                    description: "帧率过低，建议降低渲染质量或优化场景复杂度".to_string(),
                    expected_improvement: "预期提升20-50%性能".to_string(),
                    difficulty: crate::core::config_manager::ImplementationDifficulty::Medium,
                    priority: crate::core::config_manager::RecommendationPriority::High,
                });
            }

            if latest.frame_time_ms > 33.0 {
                recommendations.push(PerformanceRecommendation {
                    recommendation_type: crate::core::config_manager::RecommendationType::OptimizePerformance,
                    description: "帧时间过长，建议启用多线程渲染或减少绘制调用".to_string(),
                    expected_improvement: "预期减少30-60%帧时间".to_string(),
                    difficulty: crate::core::config_manager::ImplementationDifficulty::Hard,
                    priority: crate::core::config_manager::RecommendationPriority::High,
                });
            }

            if latest.cpu_usage_percent > 80.0 {
                recommendations.push(PerformanceRecommendation {
                    recommendation_type: crate::core::config_manager::RecommendationType::OptimizePerformance,
                    description: "CPU使用率过高，建议优化物理模拟或减少AI计算".to_string(),
                    expected_improvement: "预期降低20-40%CPU使用率".to_string(),
                    difficulty: crate::core::config_manager::ImplementationDifficulty::Medium,
                    priority: crate::core::config_manager::RecommendationPriority::Medium,
                });
            }
        }

        recommendations
    }

    /// 重置监控器
    pub fn reset(&mut self) {
        self.samples.clear();
        self.alerts.clear();
        self.last_sample = Instant::now();
    }

    /// 获取监控统计信息
    pub fn stats(&self) -> MonitorStats {
        MonitorStats {
            total_samples: self.samples.len(),
            max_samples: self.max_samples,
            sample_rate_hz: 1.0 / self.sample_interval.as_secs_f32(),
            history_duration_secs: self.config.history_duration_secs,
            active_alerts: self.alerts.len(),
            analyzers_count: self.analyzers.len(),
            monitoring_enabled: self.config.enabled,
        }
    }
}

/// 性能指标
#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    pub average_fps: f32,
    pub average_frame_time_ms: f32,
    pub average_cpu_usage_percent: f32,
    pub average_memory_usage_bytes: u64,
    pub average_render_time_ms: f32,
    pub average_physics_time_ms: f32,
    pub average_audio_time_ms: f32,
    pub sample_count: usize,
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self {
            average_fps: 0.0,
            average_frame_time_ms: 0.0,
            average_cpu_usage_percent: 0.0,
            average_memory_usage_bytes: 0,
            average_render_time_ms: 0.0,
            average_physics_time_ms: 0.0,
            average_audio_time_ms: 0.0,
            sample_count: 0,
        }
    }
}

/// 性能报告
#[derive(Debug, Clone)]
pub struct PerformanceReport {
    pub timestamp: Instant,
    pub duration: f32,
    pub metrics: PerformanceMetrics,
    pub analysis_results: HashMap<String, AnalysisResult>,
    pub alerts: Vec<PerformanceAlert>,
    pub recommendations: Vec<PerformanceRecommendation>,
}

/// 监控统计信息
#[derive(Debug, Clone)]
pub struct MonitorStats {
    pub total_samples: usize,
    pub max_samples: usize,
    pub sample_rate_hz: f32,
    pub history_duration_secs: f32,
    pub active_alerts: usize,
    pub analyzers_count: usize,
    pub monitoring_enabled: bool,
}

impl Default for PerformanceMonitor {
    fn default() -> Self {
        Self::new(MonitorConfig::default())
    }
}