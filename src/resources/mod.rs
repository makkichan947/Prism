//! 资源加载系统模块
//!
//! 提供异步资源加载、缓存管理和资源生命周期管理

pub mod loader;
pub mod manager;
pub mod asset;
pub mod cache;
pub mod async_loader;

// 重新导出主要类型
pub use loader::{ResourceLoader, LoadContext, LoadRequest};
pub use manager::{ResourceManager, ResourceHandle, ResourceState};
pub use asset::{Asset, AssetType, AssetMetadata};
pub use cache::{ResourceCache, CachePolicy, CacheStats};
pub use async_loader::{AsyncResourceLoader, AsyncLoadRequest};

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use anyhow::Result;

/// 资源类型枚举
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ResourceType {
    /// 纹理资源
    Texture,
    /// 模型资源
    Model,
    /// 着色器资源
    Shader,
    /// 音频资源
    Audio,
    /// 字体资源
    Font,
    /// 材质资源
    Material,
    /// 动画资源
    Animation,
    /// 粒子系统资源
    ParticleSystem,
    /// 场景资源
    Scene,
    /// 脚本资源
    Script,
    /// 配置资源
    Config,
    /// 自定义资源
    Custom(String),
}

impl std::fmt::Display for ResourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResourceType::Texture => write!(f, "texture"),
            ResourceType::Model => write!(f, "model"),
            ResourceType::Shader => write!(f, "shader"),
            ResourceType::Audio => write!(f, "audio"),
            ResourceType::Font => write!(f, "font"),
            ResourceType::Material => write!(f, "material"),
            ResourceType::Animation => write!(f, "animation"),
            ResourceType::ParticleSystem => write!(f, "particle_system"),
            ResourceType::Scene => write!(f, "scene"),
            ResourceType::Script => write!(f, "script"),
            ResourceType::Config => write!(f, "config"),
            ResourceType::Custom(name) => write!(f, "custom:{}", name),
        }
    }
}

/// 资源优先级
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ResourcePriority {
    /// 低优先级（背景加载）
    Low = 0,
    /// 普通优先级
    Normal = 50,
    /// 高优先级（立即加载）
    High = 100,
    /// 紧急优先级（阻塞加载）
    Critical = 200,
}

/// 资源加载状态
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadStatus {
    /// 未加载
    NotLoaded,
    /// 正在加载
    Loading,
    /// 加载完成
    Loaded,
    /// 加载失败
    Failed,
    /// 正在卸载
    Unloading,
    /// 已卸载
    Unloaded,
}

/// 资源加载选项
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// 加载优先级
    pub priority: ResourcePriority,
    /// 是否异步加载
    pub async_load: bool,
    /// 是否预加载到内存
    pub preload: bool,
    /// 是否压缩资源
    pub compressed: bool,
    /// 缓存策略
    pub cache_policy: CachePolicy,
    /// 超时时间
    pub timeout: Duration,
    /// 重试次数
    pub retry_count: u32,
}

impl Default for LoadOptions {
    fn default() -> Self {
        Self {
            priority: ResourcePriority::Normal,
            async_load: true,
            preload: false,
            compressed: false,
            cache_policy: CachePolicy::Default,
            timeout: Duration::from_secs(30),
            retry_count: 3,
        }
    }
}

/// 资源依赖关系
#[derive(Debug, Clone)]
pub struct ResourceDependency {
    /// 依赖的资源类型
    pub resource_type: ResourceType,
    /// 依赖的资源名称
    pub resource_name: String,
    /// 是否必须依赖
    pub required: bool,
    /// 加载顺序
    pub load_order: i32,
}

impl ResourceDependency {
    pub fn new(resource_type: ResourceType, resource_name: String, required: bool) -> Self {
        Self {
            resource_type,
            resource_name,
            required,
            load_order: 0,
        }
    }

    /// 设置加载顺序
    pub fn with_load_order(mut self, order: i32) -> Self {
        self.load_order = order;
        self
    }
}

/// 资源加载进度
#[derive(Debug, Clone)]
pub struct LoadProgress {
    /// 资源名称
    pub resource_name: String,
    /// 资源类型
    pub resource_type: ResourceType,
    /// 加载进度（0.0 - 1.0）
    pub progress: f32,
    /// 已加载字节数
    pub loaded_bytes: u64,
    /// 总字节数
    pub total_bytes: u64,
    /// 当前加载阶段
    pub stage: String,
    /// 预计剩余时间
    pub estimated_time_remaining: Duration,
    /// 开始加载时间
    pub start_time: Instant,
}

impl LoadProgress {
    pub fn new(resource_name: String, resource_type: ResourceType) -> Self {
        Self {
            resource_name,
            resource_type,
            progress: 0.0,
            loaded_bytes: 0,
            total_bytes: 0,
            stage: "初始化".to_string(),
            estimated_time_remaining: Duration::from_secs(0),
            start_time: Instant::now(),
        }
    }

    /// 更新进度
    pub fn update(&mut self, loaded_bytes: u64, total_bytes: u64, stage: String) {
        self.loaded_bytes = loaded_bytes;
        self.total_bytes = total_bytes;
        self.stage = stage;

        if total_bytes > 0 {
            self.progress = loaded_bytes as f32 / total_bytes as f32;
        }

        // 估算剩余时间（简单的线性估算）
        if self.progress > 0.0 {
            let elapsed = self.start_time.elapsed();
            let total_estimated = elapsed.div_f32(self.progress);
            self.estimated_time_remaining = total_estimated.saturating_sub(elapsed);
        }
    }

    /// 完成加载
    pub fn complete(&mut self) {
        self.progress = 1.0;
        self.loaded_bytes = self.total_bytes;
        self.stage = "完成".to_string();
        self.estimated_time_remaining = Duration::from_secs(0);
    }

    /// 检查是否完成
    pub fn is_completed(&self) -> bool {
        self.progress >= 1.0
    }

    /// 获取加载速度（字节/秒）
    pub fn load_speed(&self) -> f64 {
        let elapsed = self.start_time.elapsed();
        if elapsed.as_secs_f32() > 0.0 {
            self.loaded_bytes as f64 / elapsed.as_secs_f64()
        } else {
            0.0
        }
    }
}

/// 资源加载器 trait
pub trait ResourceLoaderTrait: Send + Sync {
    /// 加载资源
    fn load(&self, path: &Path, options: &LoadOptions) -> Result<Box<dyn Asset>>;

    /// 支持的资源类型
    fn supported_types(&self) -> Vec<ResourceType>;

    /// 检查是否支持指定类型
    fn supports_type(&self, resource_type: &ResourceType) -> bool {
        self.supported_types().contains(resource_type)
    }

    /// 获取加载器名称
    fn name(&self) -> &str;
}

/// 资源加载错误
#[derive(Debug, thiserror::Error)]
pub enum ResourceError {
    #[error("资源未找到: {0}")]
    NotFound(String),

    #[error("资源加载失败: {0}")]
    LoadFailed(String),

    #[error("资源解析失败: {0}")]
    ParseFailed(String),

    #[error("不支持的资源类型: {0}")]
    UnsupportedType(String),

    #[error("资源验证失败: {0}")]
    ValidationFailed(String),

    #[error("异步加载失败: {0}")]
    AsyncLoadFailed(String),

    #[error("缓存操作失败: {0}")]
    CacheFailed(String),

    #[error("依赖关系错误: {0}")]
    DependencyError(String),
}

/// 资源事件
#[derive(Debug, Clone)]
pub enum ResourceEvent {
    /// 资源加载开始
    LoadStarted {
        resource_type: ResourceType,
        resource_name: String,
        priority: ResourcePriority,
    },
    /// 资源加载进度更新
    LoadProgress {
        resource_type: ResourceType,
        resource_name: String,
        progress: LoadProgress,
    },
    /// 资源加载完成
    LoadCompleted {
        resource_type: ResourceType,
        resource_name: String,
        load_time: Duration,
    },
    /// 资源加载失败
    LoadFailed {
        resource_type: ResourceType,
        resource_name: String,
        error: String,
    },
    /// 资源卸载开始
    UnloadStarted {
        resource_type: ResourceType,
        resource_name: String,
    },
    /// 资源卸载完成
    UnloadCompleted {
        resource_type: ResourceType,
        resource_name: String,
    },
    /// 缓存清理开始
    CacheCleanupStarted,
    /// 缓存清理完成
    CacheCleanupCompleted {
        freed_bytes: u64,
        remaining_resources: usize,
    },
}

/// 资源加载器注册表
pub struct ResourceLoaderRegistry {
    loaders: HashMap<ResourceType, Box<dyn ResourceLoaderTrait>>,
}

impl ResourceLoaderRegistry {
    pub fn new() -> Self {
        Self {
            loaders: HashMap::new(),
        }
    }

    /// 注册资源加载器
    pub fn register_loader(&mut self, resource_type: ResourceType, loader: Box<dyn ResourceLoaderTrait>) {
        self.loaders.insert(resource_type, loader);
    }

    /// 获取资源加载器
    pub fn get_loader(&self, resource_type: &ResourceType) -> Option<&dyn ResourceLoaderTrait> {
        self.loaders.get(resource_type).map(|boxed| boxed.as_ref())
    }

    /// 获取支持的资源类型
    pub fn supported_types(&self) -> Vec<ResourceType> {
        self.loaders.keys().cloned().collect()
    }

    /// 检查是否支持资源类型
    pub fn supports_type(&self, resource_type: &ResourceType) -> bool {
        self.loaders.contains_key(resource_type)
    }
}

impl Default for ResourceLoaderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 资源路径解析器
pub struct ResourcePathResolver {
    /// 搜索路径列表
    search_paths: Vec<PathBuf>,
    /// 资源类型映射
    type_extensions: HashMap<ResourceType, Vec<String>>,
}

impl ResourcePathResolver {
    pub fn new() -> Self {
        let mut type_extensions = HashMap::new();

        // 纹理文件扩展名
        type_extensions.insert(ResourceType::Texture, vec![
            "png".to_string(), "jpg".to_string(), "jpeg".to_string(),
            "bmp".to_string(), "tiff".to_string(), "tga".to_string(),
            "dds".to_string(), "ktx".to_string(),
        ]);

        // 模型文件扩展名
        type_extensions.insert(ResourceType::Model, vec![
            "obj".to_string(), "fbx".to_string(), "gltf".to_string(),
            "glb".to_string(), "dae".to_string(), "3ds".to_string(),
        ]);

        // 着色器文件扩展名
        type_extensions.insert(ResourceType::Shader, vec![
            "vert".to_string(), "frag".to_string(), "glsl".to_string(),
            "hlsl".to_string(), "spv".to_string(),
        ]);

        // 音频文件扩展名
        type_extensions.insert(ResourceType::Audio, vec![
            "wav".to_string(), "mp3".to_string(), "ogg".to_string(),
            "flac".to_string(), "aac".to_string(),
        ]);

        // 字体文件扩展名
        type_extensions.insert(ResourceType::Font, vec![
            "ttf".to_string(), "otf".to_string(), "woff".to_string(),
            "woff2".to_string(),
        ]);

        Self {
            search_paths: vec![PathBuf::from("assets")],
            type_extensions,
        }
    }

    /// 添加搜索路径
    pub fn add_search_path(&mut self, path: PathBuf) {
        self.search_paths.push(path);
    }

    /// 解析资源路径
    pub fn resolve_path(&self, resource_type: &ResourceType, resource_name: &str) -> Option<PathBuf> {
        // 如果资源名称已经是完整路径，直接返回
        let path = Path::new(resource_name);
        if path.is_absolute() {
            return Some(path.to_path_buf());
        }

        // 根据资源类型获取可能的文件扩展名
        let extensions = self.type_extensions.get(resource_type)?;

        // 在搜索路径中查找文件
        for search_path in &self.search_paths {
            for ext in extensions {
                let full_path = search_path.join(format!("{}.{}", resource_name, ext));

                if full_path.exists() {
                    return Some(full_path);
                }

                // 尝试子目录
                let subdir_path = search_path.join(resource_type.to_string().to_lowercase()).join(format!("{}.{}", resource_name, ext));

                if subdir_path.exists() {
                    return Some(subdir_path);
                }
            }
        }

        None
    }

    /// 获取资源类型对应的扩展名
    pub fn get_extensions(&self, resource_type: &ResourceType) -> Option<&Vec<String>> {
        self.type_extensions.get(resource_type)
    }
}

impl Default for ResourcePathResolver {
    fn default() -> Self {
        Self::new()
    }
}

/// 资源预加载器
pub struct ResourcePreloader {
    /// 要预加载的资源列表
    preload_list: Vec<(ResourceType, String, LoadOptions)>,
    /// 预加载进度回调
    progress_callback: Option<Box<dyn Fn(&LoadProgress) + Send + Sync>>,
    /// 并发加载数量限制
    max_concurrent_loads: usize,
}

impl ResourcePreloader {
    pub fn new() -> Self {
        Self {
            preload_list: Vec::new(),
            progress_callback: None,
            max_concurrent_loads: 4,
        }
    }

    /// 添加预加载资源
    pub fn add_resource(&mut self, resource_type: ResourceType, resource_name: String, options: LoadOptions) {
        self.preload_list.push((resource_type, resource_name, options));
    }

    /// 设置进度回调
    pub fn set_progress_callback(&mut self, callback: Box<dyn Fn(&LoadProgress) + Send + Sync>) {
        self.progress_callback = Some(callback);
    }

    /// 设置最大并发加载数量
    pub fn set_max_concurrent_loads(&mut self, max: usize) {
        self.max_concurrent_loads = max;
    }

    /// 开始预加载
    pub async fn preload(&self, resource_manager: &mut ResourceManager) -> Result<PreloadResult, ResourceError> {
        let total_resources = self.preload_list.len();
        let mut completed = 0;
        let mut failed = 0;
        let mut total_load_time = Duration::from_secs(0);

        // 这里应该实现实际的预加载逻辑
        // 暂时作为占位符

        Ok(PreloadResult {
            total_resources,
            completed_resources: completed,
            failed_resources: failed,
            total_load_time,
        })
    }
}

/// 预加载结果
#[derive(Debug, Clone)]
pub struct PreloadResult {
    pub total_resources: usize,
    pub completed_resources: usize,
    pub failed_resources: usize,
    pub total_load_time: Duration,
}

/// 资源热重载系统
pub struct ResourceHotReloader {
    /// 监视的文件路径
    watched_paths: HashMap<PathBuf, (ResourceType, String)>,
    /// 文件修改时间缓存
    modification_times: HashMap<PathBuf, std::time::SystemTime>,
    /// 热重载回调
    reload_callbacks: Vec<Box<dyn Fn(&ResourceType, &str) + Send + Sync>>,
}

impl ResourceHotReloader {
    pub fn new() -> Self {
        Self {
            watched_paths: HashMap::new(),
            modification_times: HashMap::new(),
            reload_callbacks: Vec::new(),
        }
    }

    /// 添加监视路径
    pub fn watch_path(&mut self, path: PathBuf, resource_type: ResourceType, resource_name: String) {
        self.watched_paths.insert(path.clone(), (resource_type, resource_name));

        if let Ok(metadata) = std::fs::metadata(&path) {
            if let Ok(modified) = metadata.modified() {
                self.modification_times.insert(path, modified);
            }
        }
    }

    /// 检查文件变更
    pub fn check_for_changes(&mut self) -> Vec<(ResourceType, String)> {
        let mut changed_resources = Vec::new();

        for (path, (resource_type, resource_name)) in &self.watched_paths {
            if let Ok(metadata) = std::fs::metadata(path) {
                if let Ok(modified) = metadata.modified() {
                    if let Some(last_modified) = self.modification_times.get(path) {
                        if modified > *last_modified {
                            changed_resources.push((resource_type.clone(), resource_name.clone()));
                            self.modification_times.insert(path.clone(), modified);
                        }
                    }
                }
            }
        }

        changed_resources
    }

    /// 添加重载回调
    pub fn add_reload_callback(&mut self, callback: Box<dyn Fn(&ResourceType, &str) + Send + Sync>) {
        self.reload_callbacks.push(callback);
    }

    /// 执行热重载
    pub fn hot_reload(&self, resource_type: &ResourceType, resource_name: &str) {
        for callback in &self.reload_callbacks {
            callback(resource_type, resource_name);
        }
    }
}

impl Default for ResourceHotReloader {
    fn default() -> Self {
        Self::new()
    }
}

/// 资源打包器
pub struct ResourcePacker {
    /// 打包的资源
    packed_resources: HashMap<String, Vec<u8>>,
    /// 资源元数据
    metadata: HashMap<String, AssetMetadata>,
}

impl ResourcePacker {
    pub fn new() -> Self {
        Self {
            packed_resources: HashMap::new(),
            metadata: HashMap::new(),
        }
    }

    /// 添加资源到打包器
    pub fn add_resource(&mut self, name: String, data: Vec<u8>, metadata: AssetMetadata) {
        self.packed_resources.insert(name.clone(), data);
        self.metadata.insert(name, metadata);
    }

    /// 打包所有资源
    pub fn pack(&self) -> Result<Vec<u8>, ResourceError> {
        // 这里应该实现资源打包逻辑
        // 暂时作为占位符
        Ok(Vec::new())
    }

    /// 保存打包文件
    pub fn save_to_file(&self, path: &Path) -> Result<(), ResourceError> {
        let packed_data = self.pack()?;
        std::fs::write(path, packed_data)
            .map_err(|e| ResourceError::LoadFailed(format!("Failed to save packed resources: {}", e)))?;
        Ok(())
    }
}

impl Default for ResourcePacker {
    fn default() -> Self {
        Self::new()
    }
}

/// 资源解包器
pub struct ResourceUnpacker {
    /// 已解包的资源
    unpacked_resources: HashMap<String, Vec<u8>>,
    /// 资源元数据
    metadata: HashMap<String, AssetMetadata>,
}

impl ResourceUnpacker {
    pub fn new() -> Self {
        Self {
            unpacked_resources: HashMap::new(),
            metadata: HashMap::new(),
        }
    }

    /// 从打包文件加载
    pub fn load_from_file(&mut self, path: &Path) -> Result<(), ResourceError> {
        let packed_data = std::fs::read(path)
            .map_err(|e| ResourceError::LoadFailed(format!("Failed to read packed file: {}", e)))?;

        self.unpack(&packed_data)?;
        Ok(())
    }

    /// 解包资源数据
    pub fn unpack(&mut self, packed_data: &[u8]) -> Result<(), ResourceError> {
        // 这里应该实现资源解包逻辑
        // 暂时作为占位符
        Ok(())
    }

    /// 获取解包的资源
    pub fn get_resource(&self, name: &str) -> Option<&[u8]> {
        self.unpacked_resources.get(name).map(|v| v.as_slice())
    }

    /// 获取资源元数据
    pub fn get_metadata(&self, name: &str) -> Option<&AssetMetadata> {
        self.metadata.get(name)
    }
}

impl Default for ResourceUnpacker {
    fn default() -> Self {
        Self::new()
    }
}

/// 资源内存管理器
pub struct ResourceMemoryManager {
    /// 资源内存使用统计
    memory_stats: ResourceMemoryStats,
    /// 内存阈值警告
    warning_thresholds: HashMap<ResourceType, u64>,
    /// 自动清理间隔
    cleanup_interval: Duration,
    /// 上次清理时间
    last_cleanup: Instant,
}

impl ResourceMemoryManager {
    pub fn new() -> Self {
        let mut warning_thresholds = HashMap::new();
        warning_thresholds.insert(ResourceType::Texture, 512 * 1024 * 1024); // 512MB
        warning_thresholds.insert(ResourceType::Model, 256 * 1024 * 1024);   // 256MB
        warning_thresholds.insert(ResourceType::Audio, 128 * 1024 * 1024);   // 128MB

        Self {
            memory_stats: ResourceMemoryStats::new(),
            warning_thresholds,
            cleanup_interval: Duration::from_secs(60), // 每分钟清理一次
            last_cleanup: Instant::now(),
        }
    }

    /// 记录内存分配
    pub fn allocate_memory(&mut self, resource_type: &ResourceType, size: u64) {
        self.memory_stats.total_allocated += size;

        if let Some(type_stats) = self.memory_stats.type_stats.get_mut(resource_type) {
            type_stats.allocated += size;
        } else {
            let type_stats = ResourceTypeMemoryStats {
                allocated: size,
                freed: 0,
                peak_usage: size,
            };
            self.memory_stats.type_stats.insert(resource_type.clone(), type_stats);
        }
    }

    /// 记录内存释放
    pub fn free_memory(&mut self, resource_type: &ResourceType, size: u64) {
        self.memory_stats.total_freed += size;

        if let Some(type_stats) = self.memory_stats.type_stats.get_mut(resource_type) {
            type_stats.freed += size;
        }
    }

    /// 检查是否需要清理内存
    pub fn should_cleanup(&self) -> bool {
        self.last_cleanup.elapsed() >= self.cleanup_interval
    }

    /// 执行内存清理
    pub fn cleanup(&mut self) {
        self.last_cleanup = Instant::now();
        // 这里应该触发资源缓存清理
    }

    /// 检查内存警告阈值
    pub fn check_warnings(&self) -> Vec<ResourceMemoryWarning> {
        let mut warnings = Vec::new();

        for (resource_type, threshold) in &self.warning_thresholds {
            if let Some(type_stats) = self.memory_stats.type_stats.get(resource_type) {
                if type_stats.allocated > *threshold {
                    warnings.push(ResourceMemoryWarning {
                        resource_type: resource_type.clone(),
                        current_usage: type_stats.allocated,
                        threshold: *threshold,
                        severity: if type_stats.allocated > *threshold * 2 {
                            WarningSeverity::Critical
                        } else {
                            WarningSeverity::Warning
                        },
                    });
                }
            }
        }

        warnings
    }

    /// 获取内存统计信息
    pub fn stats(&self) -> &ResourceMemoryStats {
        &self.memory_stats
    }
}

/// 资源内存统计
#[derive(Debug, Clone)]
pub struct ResourceMemoryStats {
    pub total_allocated: u64,
    pub total_freed: u64,
    pub type_stats: HashMap<ResourceType, ResourceTypeMemoryStats>,
}

impl ResourceMemoryStats {
    pub fn new() -> Self {
        Self {
            total_allocated: 0,
            total_freed: 0,
            type_stats: HashMap::new(),
        }
    }

    /// 获取当前内存使用量
    pub fn current_usage(&self) -> u64 {
        self.total_allocated.saturating_sub(self.total_freed)
    }

    /// 获取内存使用效率
    pub fn efficiency(&self) -> f32 {
        if self.total_allocated > 0 {
            self.current_usage() as f32 / self.total_allocated as f32
        } else {
            0.0
        }
    }
}

/// 资源类型内存统计
#[derive(Debug, Clone)]
pub struct ResourceTypeMemoryStats {
    pub allocated: u64,
    pub freed: u64,
    pub peak_usage: u64,
}

/// 资源内存警告
#[derive(Debug, Clone)]
pub struct ResourceMemoryWarning {
    pub resource_type: ResourceType,
    pub current_usage: u64,
    pub threshold: u64,
    pub severity: WarningSeverity,
}

/// 警告严重程度
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WarningSeverity {
    Info,
    Warning,
    Critical,
}

impl Default for ResourceMemoryManager {
    fn default() -> Self {
        Self::new()
    }
}
