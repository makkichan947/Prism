//! 场景管理器实现
//!
//! 提供场景的创建、切换、更新和销毁功能

use super::{Scene, SceneConfig, SceneState, SceneManagerConfig, SceneEvent, SceneError, SceneType, ScenePriority, UpdateMode, RenderMode, SceneStats, SceneQuery, ResourceManager, SceneGraph};
use crate::math::{Vec3, Quat, Mat4};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use anyhow::Result;

/// 场景过渡信息
#[derive(Debug, Clone)]
pub struct SceneTransition {
    /// 源场景名称
    pub from_scene: String,
    /// 目标场景名称
    pub to_scene: String,
    /// 过渡类型
    pub transition_type: TransitionType,
    /// 过渡持续时间
    pub duration: Duration,
    /// 过渡进度（0.0 - 1.0）
    pub progress: f32,
    /// 过渡开始时间
    pub start_time: Instant,
    /// 是否完成
    pub completed: bool,
}

impl SceneTransition {
    pub fn new(from_scene: String, to_scene: String, transition_type: TransitionType, duration: Duration) -> Self {
        Self {
            from_scene,
            to_scene,
            transition_type,
            duration,
            progress: 0.0,
            start_time: Instant::now(),
            completed: false,
        }
    }

    /// 更新过渡进度
    pub fn update(&mut self) {
        let elapsed = self.start_time.elapsed();
        self.progress = (elapsed.as_secs_f32() / self.duration.as_secs_f32()).min(1.0);
        self.completed = self.progress >= 1.0;
    }

    /// 获取过渡插值因子
    pub fn interpolation_factor(&self) -> f32 {
        match self.transition_type {
            TransitionType::Fade => self.progress,
            TransitionType::SlideLeft => self.progress,
            TransitionType::SlideRight => self.progress,
            TransitionType::Zoom => self.progress,
            TransitionType::Dissolve => self.progress,
            TransitionType::Instant => 1.0,
        }
    }
}

/// 过渡类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransitionType {
    /// 淡入淡出
    Fade,
    /// 向左滑动
    SlideLeft,
    /// 向右滑动
    SlideRight,
    /// 缩放过渡
    Zoom,
    /// 溶解过渡
    Dissolve,
    /// 即时切换
    Instant,
}

/// 场景管理器
pub struct SceneManager {
    /// 场景集合
    scenes: HashMap<String, Arc<RwLock<Scene>>>,
    /// 当前活跃场景
    active_scene: Option<String>,
    /// 场景过渡
    transition: Option<SceneTransition>,
    /// 资源管理器
    resource_manager: ResourceManager,
    /// 场景图
    scene_graph: SceneGraph,
    /// 配置
    config: SceneManagerConfig,
    /// 场景事件监听器
    event_listeners: Vec<Box<dyn SceneEventListener>>,
    /// 场景统计信息
    stats: SceneStats,
    /// 上次更新时间
    last_update: Instant,
}

impl SceneManager {
    /// 创建新的场景管理器
    pub async fn new(config: SceneManagerConfig) -> Result<Self, SceneError> {
        Ok(Self {
            scenes: HashMap::new(),
            active_scene: None,
            transition: None,
            resource_manager: ResourceManager::new(config.resource_cache_size),
            scene_graph: SceneGraph::new(),
            config,
            event_listeners: Vec::new(),
            stats: SceneStats::new(),
            last_update: Instant::now(),
        })
    }

    /// 初始化场景管理器
    pub async fn initialize(&mut self) -> Result<(), SceneError> {
        // 加载默认场景
        if !self.config.default_scene.is_empty() {
            self.load_scene(&self.config.default_scene).await?;
            self.set_active_scene(&self.config.default_scene)?;
        }

        Ok(())
    }

    /// 创建新场景
    pub async fn create_scene(&mut self, name: String, scene_type: SceneType, config: SceneConfig) -> Result<Arc<RwLock<Scene>>, SceneError> {
        if self.scenes.len() >= self.config.max_scenes {
            return Err(SceneError::SceneLoadFailed("Maximum number of scenes reached".to_string()));
        }

        let scene = Scene::new(name.clone(), scene_type, config).await?;
        let scene_arc = Arc::new(RwLock::new(scene));

        self.scenes.insert(name.clone(), scene_arc.clone());

        // 发送场景创建事件
        self.emit_event(SceneEvent::SceneLoadCompleted { scene_name: name.clone() });

        Ok(scene_arc)
    }

    /// 加载场景
    pub async fn load_scene(&mut self, name: &str) -> Result<(), SceneError> {
        if self.scenes.contains_key(name) {
            return Ok(()); // 场景已加载
        }

        // 发送场景加载开始事件
        self.emit_event(SceneEvent::SceneLoadStarted { scene_name: name.to_string() });

        // 创建场景配置
        let config = SceneConfig {
            priority: ScenePriority::Normal,
            update_mode: UpdateMode::EveryFrame,
            render_mode: RenderMode::EveryFrame,
            preload_resources: true,
            enable_physics: true,
            enable_audio: true,
            enable_rendering: true,
        };

        // 创建场景
        self.create_scene(name.to_string(), SceneType::Custom(name.to_string()), config).await?;

        Ok(())
    }

    /// 卸载场景
    pub async fn unload_scene(&mut self, name: &str) -> Result<(), SceneError> {
        if !self.scenes.contains_key(name) {
            return Err(SceneError::SceneNotFound(name.to_string()));
        }

        // 发送场景卸载开始事件
        self.emit_event(SceneEvent::SceneUnloadStarted { scene_name: name.to_string() });

        // 移除场景
        self.scenes.remove(name);

        // 发送场景卸载完成事件
        self.emit_event(SceneEvent::SceneUnloadCompleted { scene_name: name.to_string() });

        Ok(())
    }

    /// 设置活跃场景
    pub fn set_active_scene(&mut self, name: &str) -> Result<(), SceneError> {
        if !self.scenes.contains_key(name) {
            return Err(SceneError::SceneNotFound(name.to_string()));
        }

        let previous_scene = self.active_scene.clone();
        self.active_scene = Some(name.to_string());

        // 如果有前一个场景，创建过渡
        if let Some(from_scene) = previous_scene {
            if from_scene != name {
                self.start_transition(from_scene, name.to_string(), TransitionType::Fade, Duration::from_secs_f32(0.5));
            }
        }

        Ok(())
    }

    /// 获取当前活跃场景
    pub fn active_scene(&self) -> Option<&str> {
        self.active_scene.as_deref()
    }

    /// 获取场景
    pub fn get_scene(&self, name: &str) -> Option<&Arc<RwLock<Scene>>> {
        self.scenes.get(name)
    }

    /// 开始场景过渡
    pub fn start_transition(&mut self, from_scene: String, to_scene: String, transition_type: TransitionType, duration: Duration) {
        self.transition = Some(SceneTransition::new(from_scene, to_scene, transition_type, duration));
    }

    /// 更新场景管理器
    pub async fn update(&mut self, delta_time: Duration) {
        let update_start = Instant::now();

        // 更新场景过渡
        if let Some(transition) = &mut self.transition {
            transition.update();

            if transition.completed {
                // 过渡完成，清理过渡状态
                self.transition = None;
            }
        }

        // 更新所有活跃场景
        for (name, scene) in &self.scenes {
            if let Ok(mut scene_guard) = scene.write() {
                if scene_guard.state() == SceneState::Active {
                    scene_guard.update(delta_time).await;
                }
            }
        }

        // 更新场景图
        self.scene_graph.update_world_transforms();

        // 更新统计信息
        if self.config.enable_stats {
            self.update_stats();
        }

        self.stats.update_time_ms = update_start.elapsed().as_secs_f32() * 1000.0;
        self.last_update = Instant::now();
    }

    /// 渲染场景
    pub async fn render(&self) -> Result<(), SceneError> {
        let render_start = Instant::now();

        // 如果有场景过渡，渲染过渡效果
        if let Some(transition) = &self.transition {
            self.render_transition(transition).await?;
        } else if let Some(active_scene_name) = &self.active_scene {
            if let Some(scene) = self.scenes.get(active_scene_name) {
                if let Ok(scene_guard) = scene.read() {
                    scene_guard.render().await?;
                }
            }
        }

        self.stats.render_time_ms = render_start.elapsed().as_secs_f32() * 1000.0;
        Ok(())
    }

    /// 渲染场景过渡
    async fn render_transition(&self, transition: &SceneTransition) -> Result<(), SceneError> {
        // 获取源场景和目标场景
        if let (Some(from_scene), Some(to_scene)) = (
            self.scenes.get(&transition.from_scene),
            self.scenes.get(&transition.to_scene),
        ) {
            let factor = transition.interpolation_factor();

            // 根据过渡类型渲染
            match transition.transition_type {
                TransitionType::Fade => {
                    // 渲染目标场景
                    if let Ok(to_scene_guard) = to_scene.read() {
                        to_scene_guard.render().await?;
                    }

                    // 应用淡出效果到源场景
                    if factor < 1.0 {
                        if let Ok(from_scene_guard) = from_scene.read() {
                            // 这里应该应用淡出效果
                            // from_scene_guard.render_with_fade(1.0 - factor).await?;
                        }
                    }
                }
                TransitionType::SlideLeft => {
                    // 实现滑动过渡效果
                    // 这里应该实现相机的平移和场景的滑动
                }
                TransitionType::SlideRight => {
                    // 实现向右滑动过渡效果
                }
                TransitionType::Zoom => {
                    // 实现缩放过渡效果
                }
                TransitionType::Dissolve => {
                    // 实现溶解过渡效果
                }
                TransitionType::Instant => {
                    // 即时切换，直接渲染目标场景
                    if let Ok(to_scene_guard) = to_scene.read() {
                        to_scene_guard.render().await?;
                    }
                }
            }
        }

        Ok(())
    }

    /// 查询场景中的实体
    pub fn query_entities(&self, query: &SceneQuery) -> Vec<u64> {
        let mut results = Vec::new();

        if let Some(active_scene_name) = &self.active_scene {
            if let Some(scene) = self.scenes.get(active_scene_name) {
                if let Ok(scene_guard) = scene.read() {
                    results = scene_guard.query_entities(query);
                }
            }
        }

        results
    }

    /// 添加场景事件监听器
    pub fn add_event_listener(&mut self, listener: Box<dyn SceneEventListener>) {
        self.event_listeners.push(listener);
    }

    /// 移除场景事件监听器
    pub fn remove_event_listener(&mut self, listener: &dyn SceneEventListener) {
        self.event_listeners.retain(|l| !std::ptr::eq(l.as_ref(), listener));
    }

    /// 发送场景事件
    fn emit_event(&self, event: SceneEvent) {
        for listener in &self.event_listeners {
            listener.on_scene_event(&event);
        }
    }

    /// 更新统计信息
    fn update_stats(&mut self) {
        let mut total_entities = 0;
        let mut active_entities = 0;
        let mut total_components = 0;
        let mut lights = 0;
        let mut cameras = 0;
        let mut renderables = 0;
        let mut physics_objects = 0;
        let mut audio_sources = 0;

        for scene in self.scenes.values() {
            if let Ok(scene_guard) = scene.read() {
                let scene_stats = scene_guard.stats();
                total_entities += scene_stats.entity_count;
                active_entities += scene_stats.active_entity_count;
                total_components += scene_stats.component_count;
                lights += scene_stats.light_count;
                cameras += scene_stats.camera_count;
                renderables += scene_stats.renderable_count;
                physics_objects += scene_stats.physics_count;
                audio_sources += scene_stats.audio_source_count;
            }
        }

        self.stats.entity_count = total_entities;
        self.stats.active_entity_count = active_entities;
        self.stats.component_count = total_components;
        self.stats.light_count = lights;
        self.stats.camera_count = cameras;
        self.stats.renderable_count = renderables;
        self.stats.physics_count = physics_objects;
        self.stats.audio_source_count = audio_sources;
    }

    /// 获取场景统计信息
    pub fn stats(&self) -> &SceneStats {
        &self.stats
    }

    /// 获取资源管理器引用
    pub fn resource_manager(&self) -> &ResourceManager {
        &self.resource_manager
    }

    /// 获取可变资源管理器引用
    pub fn resource_manager_mut(&mut self) -> &mut ResourceManager {
        &mut self.resource_manager
    }

    /// 获取场景图引用
    pub fn scene_graph(&self) -> &SceneGraph {
        &self.scene_graph
    }

    /// 获取可变场景图引用
    pub fn scene_graph_mut(&mut self) -> &mut SceneGraph {
        &mut self.scene_graph
    }

    /// 获取场景数量
    pub fn scene_count(&self) -> usize {
        self.scenes.len()
    }

    /// 获取所有场景名称
    pub fn scene_names(&self) -> Vec<&str> {
        self.scenes.keys().map(|s| s.as_str()).collect()
    }

    /// 检查场景是否存在
    pub fn scene_exists(&self, name: &str) -> bool {
        self.scenes.contains_key(name)
    }

    /// 暂停所有场景
    pub async fn pause_all_scenes(&self) -> Result<(), SceneError> {
        for scene in self.scenes.values() {
            if let Ok(mut scene_guard) = scene.write() {
                scene_guard.pause();
            }
        }
        Ok(())
    }

    /// 恢复所有场景
    pub async fn resume_all_scenes(&self) -> Result<(), SceneError> {
        for scene in self.scenes.values() {
            if let Ok(mut scene_guard) = scene.write() {
                scene_guard.resume();
            }
        }
        Ok(())
    }

    /// 停止所有场景
    pub async fn stop_all_scenes(&self) -> Result<(), SceneError> {
        for scene in self.scenes.values() {
            if let Ok(mut scene_guard) = scene.write() {
                scene_guard.stop();
            }
        }
        Ok(())
    }

    /// 关闭场景管理器
    pub async fn shutdown(&mut self) -> Result<(), SceneError> {
        // 停止所有场景
        self.stop_all_scenes().await?;

        // 清空场景集合
        self.scenes.clear();
        self.active_scene = None;
        self.transition = None;

        // 清空事件监听器
        self.event_listeners.clear();

        Ok(())
    }
}

/// 场景事件监听器 trait
pub trait SceneEventListener: Send + Sync {
    /// 场景事件回调
    fn on_scene_event(&self, event: &SceneEvent);
}

impl Default for SceneManager {
    fn default() -> Self {
        // 这是一个异步函数，不能用Default trait
        unimplemented!("Use SceneManager::new() instead")
    }
}
