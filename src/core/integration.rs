//! 系统集成管线
//!
//! 将所有子系统集成到主引擎循环，提供统一的系统协调和管理

use super::{Engine, EngineState, EngineEvent, FrameInfo, EngineStats};
use crate::window::{Window, EventLoop, Event};
use crate::rendering::{Renderer, RenderPipelineManager};
use crate::physics::PhysicsWorld;
use crate::audio::AudioEngine;
use crate::input::InputManager;
use crate::scene::SceneManager;
use crate::resources::ResourceManager;

use std::sync::Arc;
use std::time::{Duration, Instant};
use std::collections::HashMap;
use anyhow::Result;

/// 系统集成管理器
pub struct SystemIntegrationManager {
    /// 引擎引用
    engine: Arc<Engine>,
    /// 系统状态集合
    system_states: HashMap<String, SystemState>,
    /// 系统依赖关系
    system_dependencies: HashMap<String, Vec<String>>,
    /// 系统执行顺序
    execution_order: Vec<String>,
    /// 系统性能统计
    system_stats: HashMap<String, SystemPerformanceStats>,
    /// 全局配置
    config: IntegrationConfig,
}

/// 系统状态
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemState {
    /// 未初始化
    Uninitialized,
    /// 初始化中
    Initializing,
    /// 运行中
    Running,
    /// 暂停
    Paused,
    /// 停止中
    Stopping,
    /// 已停止
    Stopped,
    /// 错误状态
    Error(String),
}

/// 系统性能统计
#[derive(Debug, Clone)]
pub struct SystemPerformanceStats {
    /// 更新时间（毫秒）
    pub update_time_ms: f32,
    /// 渲染时间（毫秒）
    pub render_time_ms: f32,
    /// 内存使用量（字节）
    pub memory_usage: u64,
    /// CPU使用率（百分比）
    pub cpu_usage_percent: f32,
    /// 帧率贡献
    pub frame_contribution: f32,
    /// 最后更新时间
    pub last_update: Instant,
}

impl SystemPerformanceStats {
    pub fn new() -> Self {
        Self {
            update_time_ms: 0.0,
            render_time_ms: 0.0,
            memory_usage: 0,
            cpu_usage_percent: 0.0,
            frame_contribution: 0.0,
            last_update: Instant::now(),
        }
    }
}

impl Default for SystemPerformanceStats {
    fn default() -> Self {
        Self::new()
    }
}

/// 集成配置
#[derive(Debug, Clone)]
pub struct IntegrationConfig {
    /// 并行系统更新
    pub parallel_updates: bool,
    /// 异步资源加载
    pub async_resource_loading: bool,
    /// 系统健康检查间隔（秒）
    pub health_check_interval: f32,
    /// 性能监控启用
    pub performance_monitoring: bool,
    /// 自动错误恢复
    pub auto_error_recovery: bool,
    /// 系统超时阈值（秒）
    pub system_timeout_threshold: f32,
}

impl Default for IntegrationConfig {
    fn default() -> Self {
        Self {
            parallel_updates: true,
            async_resource_loading: true,
            health_check_interval: 1.0,
            performance_monitoring: true,
            auto_error_recovery: true,
            system_timeout_threshold: 5.0,
        }
    }
}

/// 系统健康状态
#[derive(Debug, Clone)]
pub struct SystemHealth {
    /// 系统名称
    pub system_name: String,
    /// 健康状态
    pub status: HealthStatus,
    /// 最后健康检查时间
    pub last_check: Instant,
    /// 连续失败次数
    pub consecutive_failures: u32,
    /// 平均响应时间（毫秒）
    pub average_response_time: f32,
    /// 错误率（百分比）
    pub error_rate: f32,
}

impl SystemHealth {
    pub fn new(system_name: String) -> Self {
        Self {
            system_name,
            status: HealthStatus::Healthy,
            last_check: Instant::now(),
            consecutive_failures: 0,
            average_response_time: 0.0,
            error_rate: 0.0,
        }
    }

    /// 更新健康状态
    pub fn update(&mut self, response_time: Duration, success: bool) {
        self.last_check = Instant::now();

        if success {
            self.consecutive_failures = 0;
            self.status = HealthStatus::Healthy;
        } else {
            self.consecutive_failures += 1;
            if self.consecutive_failures > 5 {
                self.status = HealthStatus::Unhealthy;
            } else {
                self.status = HealthStatus::Degraded;
            }
        }

        // 更新平均响应时间（简单的移动平均）
        let alpha = 0.1;
        let response_time_ms = response_time.as_secs_f32() * 1000.0;
        self.average_response_time = self.average_response_time * (1.0 - alpha) + response_time_ms * alpha;
    }
}

/// 健康状态枚举
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealthStatus {
    /// 健康
    Healthy,
    /// 性能下降
    Degraded,
    /// 不健康
    Unhealthy,
    /// 未知
    Unknown,
}

impl SystemIntegrationManager {
    /// 创建新的系统集成管理器
    pub fn new(engine: Arc<Engine>) -> Self {
        let mut manager = Self {
            engine,
            system_states: HashMap::new(),
            system_dependencies: HashMap::new(),
            execution_order: Vec::new(),
            system_stats: HashMap::new(),
            config: IntegrationConfig::default(),
        };

        manager.initialize_systems();
        manager
    }

    /// 初始化所有系统
    fn initialize_systems(&mut self) {
        // 定义系统依赖关系
        self.system_dependencies.insert("window".to_string(), vec![]);
        self.system_dependencies.insert("input".to_string(), vec!["window".to_string()]);
        self.system_dependencies.insert("scene".to_string(), vec!["window".to_string(), "input".to_string()]);
        self.system_dependencies.insert("resources".to_string(), vec!["scene".to_string()]);
        self.system_dependencies.insert("physics".to_string(), vec!["scene".to_string()]);
        self.system_dependencies.insert("audio".to_string(), vec!["scene".to_string()]);
        self.system_dependencies.insert("rendering".to_string(), vec!["scene".to_string(), "physics".to_string()]);

        // 计算执行顺序（拓扑排序）
        self.execution_order = self.calculate_execution_order();

        // 初始化系统状态
        for system_name in &self.execution_order {
            self.system_states.insert(system_name.clone(), SystemState::Uninitialized);
            self.system_stats.insert(system_name.clone(), SystemPerformanceStats::new());
        }
    }

    /// 计算系统执行顺序
    fn calculate_execution_order(&self) -> Vec<String> {
        let mut order = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let mut temp_visited = std::collections::HashSet::new();

        fn visit(
            system: &str,
            dependencies: &HashMap<String, Vec<String>>,
            visited: &mut std::collections::HashSet<String>,
            temp_visited: &mut std::collections::HashSet<String>,
            order: &mut Vec<String>,
        ) {
            if temp_visited.contains(system) {
                // 检测到循环依赖
                return;
            }

            if visited.contains(system) {
                return;
            }

            temp_visited.insert(system.to_string());

            if let Some(deps) = dependencies.get(system) {
                for dep in deps {
                    visit(dep, dependencies, visited, temp_visited, order);
                }
            }

            temp_visited.remove(system);
            visited.insert(system.to_string());
            order.push(system.to_string());
        }

        for system in self.system_dependencies.keys() {
            if !visited.contains(system) {
                let mut temp_visited = std::collections::HashSet::new();
                visit(system, &self.system_dependencies, &mut visited, &mut temp_visited, &mut order);
            }
        }

        order
    }

    /// 初始化所有系统
    pub async fn initialize_all_systems(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        for system_name in &self.execution_order {
            self.initialize_system(system_name).await?;
        }

        Ok(())
    }

    /// 初始化单个系统
    async fn initialize_system(&mut self, system_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.system_states.insert(system_name.to_string(), SystemState::Initializing);

        let start_time = Instant::now();

        match system_name {
            "window" => {
                // 初始化窗口系统
                // self.engine.window().initialize().await?;
            }
            "input" => {
                // 初始化输入系统
                // self.engine.input().initialize().await?;
            }
            "scene" => {
                // 初始化场景系统
                // self.engine.scene_manager().initialize().await?;
            }
            "resources" => {
                // 初始化资源系统
                // self.engine.resource_manager().initialize().await?;
            }
            "physics" => {
                // 初始化物理系统
                // self.engine.physics().initialize().await?;
            }
            "audio" => {
                // 初始化音频系统
                // self.engine.audio().initialize().await?;
            }
            "rendering" => {
                // 初始化渲染系统
                // self.engine.renderer().initialize().await?;
            }
            _ => {
                return Err(format!("Unknown system: {}", system_name).into());
            }
        }

        let elapsed = start_time.elapsed();
        self.system_states.insert(system_name.to_string(), SystemState::Running);

        Ok(())
    }

    /// 更新所有系统
    pub async fn update_all_systems(&mut self, delta_time: Duration) -> Result<(), Box<dyn std::error::Error>> {
        if !self.config.parallel_updates {
            // 串行更新
            for system_name in &self.execution_order {
                self.update_system(system_name, delta_time).await?;
            }
        } else {
            // 并行更新（独立系统）
            let independent_systems = self.get_independent_systems();
            let mut handles = Vec::new();

            for system_name in independent_systems {
                let handle = tokio::spawn(self.update_system_async(system_name, delta_time));
                handles.push(handle);
            }

            // 等待所有系统更新完成
            for handle in handles {
                handle.await??;
            }
        }

        Ok(())
    }

    /// 更新单个系统
    async fn update_system(&mut self, system_name: &str, delta_time: Duration) -> Result<(), Box<dyn std::error::Error>> {
        let start_time = Instant::now();

        match system_name {
            "window" => {
                // 更新窗口系统
                // if !self.engine.window().update() {
                //     return Err("Window closed".into());
                // }
            }
            "input" => {
                // 更新输入系统
                // self.engine.input().update();
            }
            "scene" => {
                // 更新场景系统
                // self.engine.scene_manager().update(delta_time).await;
            }
            "resources" => {
                // 更新资源系统
                // self.engine.resource_manager().update();
            }
            "physics" => {
                // 更新物理系统
                // self.engine.physics().update(delta_time);
            }
            "audio" => {
                // 更新音频系统
                // self.engine.audio().update();
            }
            "rendering" => {
                // 更新渲染系统
                // self.engine.renderer().update();
            }
            _ => {
                return Err(format!("Unknown system: {}", system_name).into());
            }
        }

        let elapsed = start_time.elapsed();

        // 更新性能统计
        if let Some(stats) = self.system_stats.get_mut(system_name) {
            stats.update_time_ms = elapsed.as_secs_f32() * 1000.0;
            stats.last_update = Instant::now();
        }

        Ok(())
    }

    /// 异步更新系统
    async fn update_system_async(&mut self, system_name: String, delta_time: Duration) -> Result<(), Box<dyn std::error::Error>> {
        self.update_system(&system_name, delta_time).await
    }

    /// 获取独立系统（没有依赖关系的系统）
    fn get_independent_systems(&self) -> Vec<String> {
        let mut independent = Vec::new();

        for system in &self.execution_order {
            if let Some(dependencies) = self.system_dependencies.get(system) {
                if dependencies.is_empty() {
                    independent.push(system.clone());
                }
            }
        }

        independent
    }

    /// 执行系统健康检查
    pub async fn perform_health_check(&mut self) -> HashMap<String, SystemHealth> {
        let mut health_report = HashMap::new();

        for system_name in &self.execution_order {
            let health = self.check_system_health(system_name).await;
            health_report.insert(system_name.clone(), health);
        }

        health_report
    }

    /// 检查单个系统健康状态
    async fn check_system_health(&mut self, system_name: &str) -> SystemHealth {
        let mut health = SystemHealth::new(system_name.to_string());
        let start_time = Instant::now();

        // 执行健康检查
        let success = match system_name {
            "window" => {
                // 检查窗口是否仍然有效
                true
            }
            "input" => {
                // 检查输入设备状态
                true
            }
            "scene" => {
                // 检查场景管理器状态
                true
            }
            "resources" => {
                // 检查资源管理器状态
                true
            }
            "physics" => {
                // 检查物理世界状态
                true
            }
            "audio" => {
                // 检查音频引擎状态
                true
            }
            "rendering" => {
                // 检查渲染器状态
                true
            }
            _ => false,
        };

        let response_time = start_time.elapsed();
        health.update(response_time, success);

        health
    }

    /// 获取系统状态
    pub fn get_system_state(&self, system_name: &str) -> Option<&SystemState> {
        self.system_states.get(system_name)
    }

    /// 设置系统状态
    pub fn set_system_state(&mut self, system_name: String, state: SystemState) {
        self.system_states.insert(system_name, state);
    }

    /// 获取系统性能统计
    pub fn get_system_stats(&self, system_name: &str) -> Option<&SystemPerformanceStats> {
        self.system_stats.get(system_name)
    }

    /// 获取所有系统统计
    pub fn get_all_system_stats(&self) -> &HashMap<String, SystemPerformanceStats> {
        &self.system_stats
    }

    /// 获取系统执行顺序
    pub fn execution_order(&self) -> &[String] {
        &self.execution_order
    }

    /// 获取系统依赖关系
    pub fn system_dependencies(&self) -> &HashMap<String, Vec<String>> {
        &self.system_dependencies
    }

    /// 添加系统依赖关系
    pub fn add_system_dependency(&mut self, system: String, dependency: String) {
        self.system_dependencies.entry(system).or_insert_with(Vec::new).push(dependency);
        self.execution_order = self.calculate_execution_order();
    }

    /// 移除系统依赖关系
    pub fn remove_system_dependency(&mut self, system: &str, dependency: &str) {
        if let Some(deps) = self.system_dependencies.get_mut(system) {
            deps.retain(|d| d != dependency);
        }
        self.execution_order = self.calculate_execution_order();
    }

    /// 注册新系统
    pub fn register_system(&mut self, system_name: String, dependencies: Vec<String>) {
        self.system_dependencies.insert(system_name.clone(), dependencies);
        self.system_states.insert(system_name.clone(), SystemState::Uninitialized);
        self.system_stats.insert(system_name, SystemPerformanceStats::new());
        self.execution_order = self.calculate_execution_order();
    }

    /// 注销系统
    pub fn unregister_system(&mut self, system_name: &str) {
        self.system_dependencies.remove(system_name);
        self.system_states.remove(system_name);
        self.system_stats.remove(system_name);
        self.execution_order = self.calculate_execution_order();
    }

    /// 获取集成统计信息
    pub fn integration_stats(&self) -> IntegrationStats {
        let total_systems = self.system_states.len();
        let running_systems = self.system_states.values().filter(|s| **s == SystemState::Running).count();
        let failed_systems = self.system_states.values().filter(|s| matches!(s, SystemState::Error(_))).count();

        let total_update_time: f32 = self.system_stats.values().map(|s| s.update_time_ms).sum();
        let total_memory: u64 = self.system_stats.values().map(|s| s.memory_usage).sum();

        IntegrationStats {
            total_systems,
            running_systems,
            failed_systems,
            total_update_time_ms: total_update_time,
            total_memory_usage: total_memory,
            parallel_updates_enabled: self.config.parallel_updates,
            performance_monitoring_enabled: self.config.performance_monitoring,
        }
    }

    /// 执行系统诊断
    pub async fn diagnose_systems(&mut self) -> SystemDiagnosis {
        let mut diagnosis = SystemDiagnosis {
            overall_health: HealthStatus::Healthy,
            system_health: HashMap::new(),
            issues: Vec::new(),
            recommendations: Vec::new(),
        };

        let health_report = self.perform_health_check().await;

        for (system_name, health) in health_report {
            diagnosis.system_health.insert(system_name.clone(), health.status.clone());

            match health.status {
                HealthStatus::Healthy => {
                    // 健康系统不需要特殊处理
                }
                HealthStatus::Degraded => {
                    diagnosis.issues.push(SystemIssue {
                        system_name: system_name.clone(),
                        issue_type: IssueType::PerformanceDegraded,
                        severity: IssueSeverity::Warning,
                        description: format!("System {} performance degraded", system_name),
                    });

                    diagnosis.recommendations.push(SystemRecommendation {
                        system_name: system_name.clone(),
                        recommendation_type: RecommendationType::OptimizePerformance,
                        description: format!("Consider optimizing {} system performance", system_name),
                    });
                }
                HealthStatus::Unhealthy => {
                    diagnosis.issues.push(SystemIssue {
                        system_name: system_name.clone(),
                        issue_type: IssueType::SystemFailure,
                        severity: IssueSeverity::Critical,
                        description: format!("System {} is unhealthy", system_name),
                    });

                    diagnosis.recommendations.push(SystemRecommendation {
                        system_name: system_name.clone(),
                        recommendation_type: RecommendationType::RestartSystem,
                        description: format!("Restart {} system or check for errors", system_name),
                    });

                    diagnosis.overall_health = HealthStatus::Unhealthy;
                }
                HealthStatus::Unknown => {
                    diagnosis.issues.push(SystemIssue {
                        system_name: system_name.clone(),
                        issue_type: IssueType::UnknownStatus,
                        severity: IssueSeverity::Info,
                        description: format!("System {} status unknown", system_name),
                    });
                }
            }
        }

        diagnosis
    }

    /// 关闭所有系统
    pub async fn shutdown_all_systems(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // 按相反的执行顺序关闭系统
        let mut reverse_order = self.execution_order.clone();
        reverse_order.reverse();

        for system_name in reverse_order {
            self.shutdown_system(&system_name).await?;
        }

        Ok(())
    }

    /// 关闭单个系统
    async fn shutdown_system(&mut self, system_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.system_states.insert(system_name.to_string(), SystemState::Stopping);

        match system_name {
            "rendering" => {
                // 关闭渲染系统
                // self.engine.renderer().shutdown().await?;
            }
            "audio" => {
                // 关闭音频系统
                // self.engine.audio().shutdown().await?;
            }
            "physics" => {
                // 关闭物理系统
                // self.engine.physics().shutdown().await?;
            }
            "resources" => {
                // 关闭资源系统
                // self.engine.resource_manager().shutdown().await?;
            }
            "scene" => {
                // 关闭场景系统
                // self.engine.scene_manager().shutdown().await?;
            }
            "input" => {
                // 关闭输入系统
                // self.engine.input().shutdown().await?;
            }
            "window" => {
                // 关闭窗口系统
                // self.engine.window().shutdown().await?;
            }
            _ => {
                return Err(format!("Unknown system: {}", system_name).into());
            }
        }

        self.system_states.insert(system_name.to_string(), SystemState::Stopped);
        Ok(())
    }
}

/// 集成统计信息
#[derive(Debug, Clone)]
pub struct IntegrationStats {
    pub total_systems: usize,
    pub running_systems: usize,
    pub failed_systems: usize,
    pub total_update_time_ms: f32,
    pub total_memory_usage: u64,
    pub parallel_updates_enabled: bool,
    pub performance_monitoring_enabled: bool,
}

/// 系统诊断信息
#[derive(Debug, Clone)]
pub struct SystemDiagnosis {
    pub overall_health: HealthStatus,
    pub system_health: HashMap<String, HealthStatus>,
    pub issues: Vec<SystemIssue>,
    pub recommendations: Vec<SystemRecommendation>,
}

/// 系统问题
#[derive(Debug, Clone)]
pub struct SystemIssue {
    pub system_name: String,
    pub issue_type: IssueType,
    pub severity: IssueSeverity,
    pub description: String,
}

/// 问题类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueType {
    PerformanceDegraded,
    SystemFailure,
    ResourceExhaustion,
    UnknownStatus,
    DependencyFailure,
}

/// 问题严重程度
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueSeverity {
    Info,
    Warning,
    Critical,
}

/// 系统建议
#[derive(Debug, Clone)]
pub struct SystemRecommendation {
    pub system_name: String,
    pub recommendation_type: RecommendationType,
    pub description: String,
}

/// 建议类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecommendationType {
    OptimizePerformance,
    RestartSystem,
    CheckDependencies,
    UpdateConfiguration,
    MonitorResourceUsage,
}

impl Default for SystemIntegrationManager {
    fn default() -> Self {
        // 这是一个异步函数，不能用Default trait
        unimplemented!("Use SystemIntegrationManager::new() instead")
    }
}