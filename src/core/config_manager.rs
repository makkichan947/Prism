//! 配置管理系统
//!
//! 提供统一的配置管理，支持运行时配置切换和热重载

use super::{EngineConfig, WindowConfig, RenderConfig};
use crate::physics::PhysicsConfig;
use crate::audio::AudioConfig;
use crate::input::InputConfig;
use crate::scene::SceneConfig;
use crate::resources::ResourceConfig;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use anyhow::Result;

/// 配置管理器
pub struct ConfigManager {
    /// 当前配置集合
    configs: HashMap<String, Box<dyn ConfigTrait>>,
    /// 配置变更监听器
    change_listeners: Vec<Box<dyn ConfigChangeListener>>,
    /// 配置热重载监视器
    hot_reload_watchers: HashMap<String, HotReloadWatcher>,
    /// 配置验证器
    validators: HashMap<String, Box<dyn ConfigValidator>>,
    /// 配置历史记录
    history: Vec<ConfigSnapshot>,
    /// 最大历史记录数量
    max_history_size: usize,
    /// 自动保存间隔
    auto_save_interval: Duration,
    /// 最后自动保存时间
    last_auto_save: Instant,
}

/// 配置特征trait
pub trait ConfigTrait: Send + Sync {
    /// 获取配置名称
    fn name(&self) -> &str;

    /// 获取配置类型
    fn config_type(&self) -> ConfigType;

    /// 序列化为字符串
    fn serialize(&self) -> Result<String>;

    /// 从字符串反序列化
    fn deserialize(&mut self, data: &str) -> Result<()>;

    /// 获取配置版本
    fn version(&self) -> u32;

    /// 创建配置副本
    fn clone_box(&self) -> Box<dyn ConfigTrait>;

    /// 验证配置有效性
    fn validate(&self) -> Result<()>;

    /// 获取配置描述
    fn description(&self) -> &str;
}

/// 配置类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConfigType {
    /// 引擎配置
    Engine,
    /// 窗口配置
    Window,
    /// 渲染配置
    Render,
    /// 物理配置
    Physics,
    /// 音频配置
    Audio,
    /// 输入配置
    Input,
    /// 场景配置
    Scene,
    /// 资源配置
    Resource,
    /// 自定义配置
    Custom(String),
}

/// 配置变更监听器trait
pub trait ConfigChangeListener: Send + Sync {
    /// 配置变更回调
    fn on_config_changed(&self, config_name: &str, config_type: ConfigType, old_version: u32, new_version: u32);

    /// 配置加载回调
    fn on_config_loaded(&self, config_name: &str, config_type: ConfigType);

    /// 配置保存回调
    fn on_config_saved(&self, config_name: &str, config_type: ConfigType);
}

/// 配置验证器trait
pub trait ConfigValidator: Send + Sync {
    /// 验证配置
    fn validate(&self, config: &dyn ConfigTrait) -> Result<ValidationResult>;
}

/// 验证结果
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// 是否有效
    pub is_valid: bool,
    /// 警告信息
    pub warnings: Vec<String>,
    /// 错误信息
    pub errors: Vec<String>,
    /// 建议
    pub suggestions: Vec<String>,
}

impl ValidationResult {
    pub fn valid() -> Self {
        Self {
            is_valid: true,
            warnings: Vec::new(),
            errors: Vec::new(),
            suggestions: Vec::new(),
        }
    }

    pub fn invalid(errors: Vec<String>) -> Self {
        Self {
            is_valid: false,
            warnings: Vec::new(),
            errors,
            suggestions: Vec::new(),
        }
    }

    pub fn with_warning(warning: String) -> Self {
        Self {
            is_valid: true,
            warnings: vec![warning],
            errors: Vec::new(),
            suggestions: Vec::new(),
        }
    }
}

/// 配置快照（用于历史记录）
#[derive(Debug, Clone)]
pub struct ConfigSnapshot {
    /// 快照时间
    pub timestamp: Instant,
    /// 配置名称
    pub config_name: String,
    /// 配置类型
    pub config_type: ConfigType,
    /// 配置数据
    pub data: String,
    /// 配置版本
    pub version: u32,
    /// 变更描述
    pub description: String,
}

impl ConfigSnapshot {
    pub fn new(config_name: String, config_type: ConfigType, data: String, version: u32, description: String) -> Self {
        Self {
            timestamp: Instant::now(),
            config_name,
            config_type,
            data,
            version,
            description,
        }
    }
}

/// 热重载监视器
#[derive(Debug)]
struct HotReloadWatcher {
    /// 配置文件路径
    file_path: PathBuf,
    /// 最后修改时间
    last_modified: std::time::SystemTime,
    /// 监视间隔
    watch_interval: Duration,
    /// 最后检查时间
    last_check: Instant,
}

impl HotReloadWatcher {
    pub fn new(file_path: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let metadata = std::fs::metadata(&file_path)?;
        let last_modified = metadata.modified()?;

        Ok(Self {
            file_path,
            last_modified,
            watch_interval: Duration::from_secs(1),
            last_check: Instant::now(),
        })
    }

    /// 检查文件是否变更
    pub fn check_for_changes(&mut self) -> Result<bool, Box<dyn std::error::Error>> {
        if self.last_check.elapsed() < self.watch_interval {
            return Ok(false);
        }

        self.last_check = Instant::now();

        let metadata = std::fs::metadata(&self.file_path)?;
        let modified = metadata.modified()?;

        if modified > self.last_modified {
            self.last_modified = modified;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

/// 配置预设
#[derive(Debug, Clone)]
pub struct ConfigPreset {
    /// 预设名称
    pub name: String,
    /// 预设描述
    pub description: String,
    /// 引擎配置
    pub engine_config: Option<EngineConfig>,
    /// 窗口配置
    pub window_config: Option<WindowConfig>,
    /// 渲染配置
    pub render_config: Option<RenderConfig>,
    /// 物理配置
    pub physics_config: Option<PhysicsConfig>,
    /// 音频配置
    pub audio_config: Option<AudioConfig>,
    /// 输入配置
    pub input_config: Option<InputConfig>,
    /// 场景配置
    pub scene_config: Option<SceneConfig>,
    /// 资源配置
    pub resource_config: Option<ResourceConfig>,
    /// 自定义配置
    pub custom_configs: HashMap<String, Box<dyn ConfigTrait>>,
}

impl ConfigPreset {
    /// 创建新预设
    pub fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            engine_config: None,
            window_config: None,
            render_config: None,
            physics_config: None,
            audio_config: None,
            input_config: None,
            scene_config: None,
            resource_config: None,
            custom_configs: HashMap::new(),
        }
    }

    /// 设置引擎配置
    pub fn with_engine_config(mut self, config: EngineConfig) -> Self {
        self.engine_config = Some(config);
        self
    }

    /// 设置窗口配置
    pub fn with_window_config(mut self, config: WindowConfig) -> Self {
        self.window_config = Some(config);
        self
    }

    /// 设置渲染配置
    pub fn with_render_config(mut self, config: RenderConfig) -> Self {
        self.render_config = Some(config);
        self
    }

    /// 设置物理配置
    pub fn with_physics_config(mut self, config: PhysicsConfig) -> Self {
        self.physics_config = Some(config);
        self
    }

    /// 设置音频配置
    pub fn with_audio_config(mut self, config: AudioConfig) -> Self {
        self.audio_config = Some(config);
        self
    }

    /// 设置输入配置
    pub fn with_input_config(mut self, config: InputConfig) -> Self {
        self.input_config = Some(config);
        self
    }

    /// 设置场景配置
    pub fn with_scene_config(mut self, config: SceneConfig) -> Self {
        self.scene_config = Some(config);
        self
    }

    /// 设置资源配置
    pub fn with_resource_config(mut self, config: ResourceConfig) -> Self {
        self.resource_config = Some(config);
        self
    }

    /// 添加自定义配置
    pub fn with_custom_config(mut self, name: String, config: Box<dyn ConfigTrait>) -> Self {
        self.custom_configs.insert(name, config);
        self
    }

    /// 创建高质量预设
    pub fn high_quality() -> Self {
        Self::new(
            "高质量".to_string(),
            "高质量渲染和物理模拟设置".to_string(),
        )
        .with_engine_config(EngineConfig {
            target_fps: 60,
            vsync: true,
            multithreaded_rendering: true,
            debug_mode: false,
            max_frame_time: Duration::from_millis(100),
        })
        .with_render_config(RenderConfig {
            clear_color: [0.1, 0.1, 0.1, 1.0],
            depth_test: true,
            backface_culling: true,
            blending: true,
            wireframe: false,
            debug_mode: false,
        })
    }

    /// 创建性能优先预设
    pub fn performance() -> Self {
        Self::new(
            "性能优先".to_string(),
            "优化性能的设置，牺牲一些视觉效果".to_string(),
        )
        .with_engine_config(EngineConfig {
            target_fps: 120,
            vsync: false,
            multithreaded_rendering: true,
            debug_mode: false,
            max_frame_time: Duration::from_millis(50),
        })
        .with_render_config(RenderConfig {
            clear_color: [0.0, 0.0, 0.0, 1.0],
            depth_test: true,
            backface_culling: true,
            blending: false,
            wireframe: false,
            debug_mode: false,
        })
    }

    /// 创建调试预设
    pub fn debug() -> Self {
        Self::new(
            "调试模式".to_string(),
            "启用调试功能和详细信息显示".to_string(),
        )
        .with_engine_config(EngineConfig {
            target_fps: 30,
            vsync: true,
            multithreaded_rendering: false,
            debug_mode: true,
            max_frame_time: Duration::from_millis(200),
        })
        .with_render_config(RenderConfig {
            clear_color: [0.2, 0.2, 0.2, 1.0],
            depth_test: true,
            backface_culling: false,
            blending: true,
            wireframe: false,
            debug_mode: true,
        })
    }
}

impl ConfigManager {
    /// 创建新的配置管理器
    pub fn new() -> Self {
        Self {
            configs: HashMap::new(),
            change_listeners: Vec::new(),
            hot_reload_watchers: HashMap::new(),
            validators: HashMap::new(),
            history: Vec::new(),
            max_history_size: 100,
            auto_save_interval: Duration::from_secs(300), // 5分钟
            last_auto_save: Instant::now(),
        }
    }

    /// 注册配置
    pub fn register_config(&mut self, config: Box<dyn ConfigTrait>) -> Result<()> {
        let name = config.name().to_string();

        // 验证配置
        if let Some(validator) = self.validators.get(config.name()) {
            let result = validator.validate(config.as_ref());
            if !result.is_valid {
                return Err(anyhow::anyhow!("Configuration validation failed: {:?}", result.errors));
            }
        } else {
            // 默认验证
            config.validate()?;
        }

        let old_version = self.configs.get(&name)
            .map(|c| c.version())
            .unwrap_or(0);

        let new_version = config.version();
        self.configs.insert(name.clone(), config);

        // 添加到历史记录
        if let Some(config) = self.configs.get(&name) {
            let snapshot = ConfigSnapshot::new(
                name.clone(),
                config.config_type(),
                config.serialize()?,
                new_version,
                "配置注册".to_string(),
            );
            self.add_to_history(snapshot);
        }

        // 通知监听器
        for listener in &self.change_listeners {
            listener.on_config_loaded(&name, self.configs[&name].config_type());
        }

        Ok(())
    }

    /// 获取配置
    pub fn get_config<T: 'static>(&self, name: &str) -> Option<&T>
    where
        T: ConfigTrait,
    {
        self.configs.get(name)
            .and_then(|config| config.as_ref().as_any().downcast_ref::<T>())
    }

    /// 获取可变配置引用
    pub fn get_config_mut<T: 'static>(&mut self, name: &str) -> Option<&mut T>
    where
        T: ConfigTrait,
    {
        if let Some(config) = self.configs.get_mut(name) {
            config.as_mut().as_any_mut().downcast_mut::<T>()
        } else {
            None
        }
    }

    /// 更新配置
    pub fn update_config(&mut self, name: &str, mut new_config: Box<dyn ConfigTrait>) -> Result<()> {
        if let Some(old_config) = self.configs.get(name) {
            let old_version = old_config.version();

            // 验证新配置
            new_config.validate()?;

            let new_version = new_config.version();

            // 创建历史快照
            let snapshot = ConfigSnapshot::new(
                name.to_string(),
                old_config.config_type(),
                old_config.serialize()?,
                old_version,
                "配置更新前".to_string(),
            );
            self.add_to_history(snapshot);

            // 更新配置
            self.configs.insert(name.to_string(), new_config);

            // 通知监听器
            for listener in &self.change_listeners {
                listener.on_config_changed(name, old_config.config_type(), old_version, new_version);
            }

            Ok(())
        } else {
            Err(anyhow::anyhow!("Configuration '{}' not found", name))
        }
    }

    /// 应用配置预设
    pub fn apply_preset(&mut self, preset: &ConfigPreset) -> Result<()> {
        if let Some(config) = &preset.engine_config {
            self.register_config(Box::new(config.clone()))?;
        }

        if let Some(config) = &preset.window_config {
            self.register_config(Box::new(config.clone()))?;
        }

        if let Some(config) = &preset.render_config {
            self.register_config(Box::new(config.clone()))?;
        }

        if let Some(config) = &preset.physics_config {
            self.register_config(Box::new(config.clone()))?;
        }

        if let Some(config) = &preset.audio_config {
            self.register_config(Box::new(config.clone()))?;
        }

        if let Some(config) = &preset.input_config {
            self.register_config(Box::new(config.clone()))?;
        }

        if let Some(config) = &preset.scene_config {
            self.register_config(Box::new(config.clone()))?;
        }

        if let Some(config) = &preset.resource_config {
            self.register_config(Box::new(config.clone()))?;
        }

        // 应用自定义配置
        for (name, config) in &preset.custom_configs {
            self.register_config(config.clone_box())?;
        }

        Ok(())
    }

    /// 保存配置到文件
    pub fn save_config_to_file(&self, name: &str, path: &Path) -> Result<()> {
        if let Some(config) = self.configs.get(name) {
            let data = config.serialize()?;
            std::fs::write(path, data)?;

            // 通知监听器
            for listener in &self.change_listeners {
                listener.on_config_saved(name, config.config_type());
            }

            Ok(())
        } else {
            Err(anyhow::anyhow!("Configuration '{}' not found", name))
        }
    }

    /// 从文件加载配置
    pub fn load_config_from_file(&mut self, path: &Path) -> Result<String> {
        let data = std::fs::read_to_string(path)?;
        let mut config_name = "unknown".to_string();

        // 这里应该解析配置文件格式（JSON、TOML、YAML等）
        // 暂时作为占位符

        Ok(config_name)
    }

    /// 启用热重载
    pub fn enable_hot_reload(&mut self, config_name: &str, file_path: PathBuf) -> Result<()> {
        let watcher = HotReloadWatcher::new(file_path)?;
        self.hot_reload_watchers.insert(config_name.to_string(), watcher);
        Ok(())
    }

    /// 禁用热重载
    pub fn disable_hot_reload(&mut self, config_name: &str) {
        self.hot_reload_watchers.remove(config_name);
    }

    /// 检查热重载
    pub fn check_hot_reload(&mut self) -> Result<Vec<String>> {
        let mut changed_configs = Vec::new();

        for (config_name, watcher) in &mut self.hot_reload_watchers {
            if watcher.check_for_changes()? {
                if let Some(config) = self.configs.get_mut(config_name) {
                    // 重新加载配置文件
                    if let Ok(data) = std::fs::read_to_string(&watcher.file_path) {
                        if let Err(e) = config.deserialize(&data) {
                            eprintln!("Failed to hot reload config '{}': {}", config_name, e);
                        } else {
                            changed_configs.push(config_name.clone());
                        }
                    }
                }
            }
        }

        Ok(changed_configs)
    }

    /// 添加配置变更监听器
    pub fn add_change_listener(&mut self, listener: Box<dyn ConfigChangeListener>) {
        self.change_listeners.push(listener);
    }

    /// 移除配置变更监听器
    pub fn remove_change_listener(&mut self, listener: &dyn ConfigChangeListener) {
        self.change_listeners.retain(|l| !std::ptr::eq(l.as_ref(), listener));
    }

    /// 添加配置验证器
    pub fn add_validator(&mut self, config_type: &str, validator: Box<dyn ConfigValidator>) {
        self.validators.insert(config_type.to_string(), validator);
    }

    /// 添加历史记录
    fn add_to_history(&mut self, snapshot: ConfigSnapshot) {
        self.history.push(snapshot);

        // 限制历史记录数量
        if self.history.len() > self.max_history_size {
            self.history.remove(0);
        }
    }

    /// 获取历史记录
    pub fn history(&self) -> &[ConfigSnapshot] {
        &self.history
    }

    /// 回退到历史版本
    pub fn rollback_to_version(&mut self, config_name: &str, version: u32) -> Result<()> {
        for snapshot in self.history.iter().rev() {
            if snapshot.config_name == config_name && snapshot.version == version {
                if let Some(config) = self.configs.get_mut(config_name) {
                    config.deserialize(&snapshot.data)?;
                    return Ok(());
                }
            }
        }

        Err(anyhow::anyhow!("Configuration version {} not found in history", version))
    }

    /// 获取配置统计信息
    pub fn stats(&self) -> ConfigStats {
        let mut type_counts = HashMap::new();

        for config in self.configs.values() {
            *type_counts.entry(config.config_type()).or_insert(0) += 1;
        }

        ConfigStats {
            total_configs: self.configs.len(),
            type_counts,
            history_size: self.history.len(),
            max_history_size: self.max_history_size,
            hot_reload_watchers: self.hot_reload_watchers.len(),
            change_listeners: self.change_listeners.len(),
        }
    }

    /// 自动保存检查
    pub fn check_auto_save(&mut self) -> Result<()> {
        if self.last_auto_save.elapsed() >= self.auto_save_interval {
            self.auto_save()?;
            self.last_auto_save = Instant::now();
        }

        Ok(())
    }

    /// 自动保存所有配置
    fn auto_save(&self) -> Result<()> {
        let auto_save_dir = PathBuf::from("config/auto_save");

        if !auto_save_dir.exists() {
            std::fs::create_dir_all(&auto_save_dir)?;
        }

        for (name, config) in &self.configs {
            let file_path = auto_save_dir.join(format!("{}.json", name));
            self.save_config_to_file(name, &file_path)?;
        }

        Ok(())
    }

    /// 导出所有配置
    pub fn export_configs(&self, path: &Path) -> Result<()> {
        // 创建导出数据结构
        let mut export_data = HashMap::new();

        for (name, config) in &self.configs {
            export_data.insert(name.clone(), config.serialize()?);
        }

        let json_data = serde_json::to_string_pretty(&export_data)?;
        std::fs::write(path, json_data)?;

        Ok(())
    }

    /// 导入配置
    pub fn import_configs(&mut self, path: &Path) -> Result<()> {
        let data = std::fs::read_to_string(path)?;
        let import_data: HashMap<String, String> = serde_json::from_str(&data)?;

        for (name, config_data) in import_data {
            if let Some(config) = self.configs.get_mut(&name) {
                config.deserialize(&config_data)?;
            }
        }

        Ok(())
    }

    /// 验证所有配置
    pub fn validate_all_configs(&self) -> Result<HashMap<String, ValidationResult>> {
        let mut results = HashMap::new();

        for (name, config) in &self.configs {
            if let Some(validator) = self.validators.get(config.name()) {
                results.insert(name.clone(), validator.validate(config.as_ref()));
            } else {
                // 默认验证
                match config.validate() {
                    Ok(_) => {
                        results.insert(name.clone(), ValidationResult::valid());
                    }
                    Err(e) => {
                        results.insert(name.clone(), ValidationResult::invalid(vec![e.to_string()]));
                    }
                }
            }
        }

        Ok(results)
    }

    /// 获取配置列表
    pub fn list_configs(&self) -> Vec<&str> {
        self.configs.keys().map(|s| s.as_str()).collect()
    }

    /// 检查配置是否存在
    pub fn config_exists(&self, name: &str) -> bool {
        self.configs.contains_key(name)
    }

    /// 删除配置
    pub fn remove_config(&mut self, name: &str) -> bool {
        if let Some(config) = self.configs.remove(name) {
            // 添加删除记录到历史
            let snapshot = ConfigSnapshot::new(
                name.to_string(),
                config.config_type(),
                config.serialize().unwrap_or_default(),
                config.version(),
                "配置删除".to_string(),
            );
            self.add_to_history(snapshot);

            true
        } else {
            false
        }
    }

    /// 清空所有配置
    pub fn clear_all_configs(&mut self) {
        self.configs.clear();
        self.history.clear();
    }

    /// 重置配置到默认值
    pub fn reset_to_defaults(&mut self) -> Result<()> {
        // 这里应该重置所有配置到默认值
        // 暂时作为占位符
        Ok(())
    }
}

/// 配置统计信息
#[derive(Debug, Clone)]
pub struct ConfigStats {
    pub total_configs: usize,
    pub type_counts: HashMap<ConfigType, usize>,
    pub history_size: usize,
    pub max_history_size: usize,
    pub hot_reload_watchers: usize,
    pub change_listeners: usize,
}

impl Default for ConfigManager {
    fn default() -> Self {
        Self::new()
    }
}