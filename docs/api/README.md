# Prism游戏引擎API文档

## 概述

Prism游戏引擎提供了现代、易用的Rust API，支持高性能3D游戏开发。本文档详细描述了引擎的所有公共API接口和使用方法。

## 核心模块

### 引擎核心 (`prism::core`)

#### Engine - 游戏引擎主类

```rust
use prism::core::{Engine, EngineBuilder};

// 创建引擎实例
let mut engine = Engine::builder()
    .with_config(EngineConfig {
        target_fps: 60,
        vsync: true,
        multithreaded_rendering: true,
        debug_mode: false,
        max_frame_time: Duration::from_millis(100),
    })
    .with_window_config(WindowConfig::game_window("My Game"))
    .build()
    .await?;

// 初始化引擎
engine.initialize().await?;

// 运行游戏循环
engine.run().await?;
```

#### EngineBuilder - 引擎构建器

```rust
let engine = Engine::builder()
    .with_config(engine_config)
    .with_window_config(window_config)
    .with_render_config(render_config)
    .with_physics_config(physics_config)
    .with_audio_config(audio_config)
    .build()
    .await?;
```

### 数学库 (`prism::math`)

#### 向量操作

```rust
use prism::math::{Vec2, Vec3, Vec4};

// 创建向量
let vec2 = Vec2::new(1.0, 2.0);
let vec3 = Vec3::new(1.0, 2.0, 3.0);
let vec4 = Vec4::new(1.0, 2.0, 3.0, 4.0);

// 向量运算
let result = vec3 + Vec3::new(0.0, 1.0, 0.0);
let length = vec3.length();
let normalized = vec3.normalize();
let dot_product = vec3.dot(Vec3::new(0.0, 1.0, 0.0));
```

#### 矩阵变换

```rust
use prism::math::{Mat4, Vec3};

// 创建变换矩阵
let translation = Mat4::translate(Vec3::new(1.0, 0.0, 0.0));
let rotation = Mat4::rotate_y(std::f32::consts::PI / 4.0);
let scale = Mat4::scale(Vec3::new(2.0, 2.0, 2.0));

// 矩阵组合
let transform = translation * rotation * scale;

// 应用变换到向量
let transformed_vec = transform * Vec4::new(1.0, 0.0, 0.0, 1.0);
```

#### 四元数旋转

```rust
use prism::math::{Quat, Vec3};

// 创建四元数
let rotation = Quat::from_axis_angle(Vec3::unit_y(), std::f32::consts::PI / 4.0);

// 旋转向量
let rotated_vec = rotation.rotate_vector(Vec3::new(1.0, 0.0, 0.0));

// 四元数插值
let q1 = Quat::from_euler_angles(0.0, 0.0, 0.0);
let q2 = Quat::from_euler_angles(0.0, std::f32::consts::PI, 0.0);
let interpolated = q1.slerp(q2, 0.5);
```

### 渲染系统 (`prism::rendering`)

#### 渲染器

```rust
use prism::rendering::{Renderer, RenderConfig};

// 创建渲染器
let renderer = Renderer::new(window, render_config).await?;

// 渲染帧
renderer.render().await?;

// 调整窗口大小
renderer.resize(window_size);
```

#### 相机系统

```rust
use prism::rendering::Camera;

// 创建透视相机
let camera = Camera::perspective(90.0, 16.0/9.0, 0.1, 100.0);

// 创建正交相机
let ortho_camera = Camera::orthographic(-10.0, 10.0, -10.0, 10.0, 0.1, 100.0);

// 设置相机位置和朝向
camera.set_position(Vec3::new(0.0, 5.0, 10.0));
camera.look_at(Vec3::new(0.0, 0.0, 0.0), Vec3::unit_y());
```

#### 网格和材质

```rust
use prism::rendering::{Mesh, Material, Vertex};

// 创建网格
let vertices = vec![
    Vertex::new(Vec3::new(-1.0, -1.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(0.0, 0.0)),
    Vertex::new(Vec3::new(1.0, -1.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(1.0, 0.0)),
    Vertex::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(0.5, 1.0)),
];

let indices = vec![0, 1, 2];
let mesh = Mesh::new(vertices, indices);

// 创建材质
let material = Material::new("my_material")
    .with_color(Vec4::new(1.0, 0.0, 0.0, 1.0))
    .with_pbr(0.0, 0.5) // 金属度、粗糙度
    .with_texture("diffuse", "textures/diffuse.png");
```

### 物理系统 (`prism::physics`)

#### 物理世界

```rust
use prism::physics::{PhysicsWorld, RigidBody, Collider};

// 创建物理世界
let physics_world = PhysicsWorld::new(physics_config).await?;

// 创建刚体
let rigid_body = RigidBody::new(RigidBodyType::Dynamic)
    .with_mass(1.0)
    .with_position(Vec3::new(0.0, 0.0, 0.0));

// 创建碰撞体
let collider = Collider::new(ColliderShape::Box(Vec3::new(1.0, 1.0, 1.0)))
    .with_friction(0.5)
    .with_restitution(0.8);

// 添加到物理世界
physics_world.add_rigid_body(entity_id, rigid_body)?;
physics_world.add_collider(entity_id, collider, rigid_body_handle)?;

// 更新物理模拟
physics_world.update(delta_time);
```

#### 碰撞检测

```rust
// 射线投射
if let Some(hit) = physics_world.raycast(origin, direction, max_distance) {
    println!("命中实体: {}, 距离: {}", hit.entity_id, hit.distance);
}

// 形状投射
if let Some(hit) = physics_world.shape_cast(&collider, origin, direction, max_distance) {
    println!("形状投射命中: {}", hit.entity_id);
}
```

### 音频系统 (`prism::audio`)

#### 音频引擎

```rust
use prism::audio::{AudioEngine, Sound};

// 创建音频引擎
let audio_engine = AudioEngine::new(audio_config).await?;

// 加载音频文件
audio_engine.load_sound("background_music", "audio/music.mp3")?;

// 播放音效
let sfx_id = audio_engine.play_sfx("explosion", 0.8)?;

// 播放音乐
let music_id = audio_engine.play_music("background", 0.5, true)?;

// 播放3D音效
let spatial_id = audio_engine.play_sfx_3d("footsteps", player_position, 0.6)?;

// 设置监听者位置
audio_engine.set_listener(camera_position, camera_forward, camera_up);
```

### 输入系统 (`prism::input`)

#### 输入管理器

```rust
use prism::input::InputManager;

// 创建输入管理器
let input_manager = InputManager::new(input_config).await?;

// 检查键盘输入
if input_manager.is_key_pressed(KeyCode::Space) {
    player.jump();
}

if input_manager.is_key_just_pressed(KeyCode::Escape) {
    game.pause();
}

// 检查鼠标输入
if input_manager.is_mouse_button_pressed(MouseButton::Left) {
    player.attack();
}

let mouse_pos = input_manager.mouse_position();
let mouse_delta = input_manager.mouse_delta();

// 检查手柄输入
if let Some(gamepad) = input_manager.gamepad(0) {
    let left_stick = gamepad.left_stick();
    player.move_by(left_stick);
}
```

### ECS系统 (`prism::ecs`)

#### 实体组件系统

```rust
use prism::ecs::{World, Entity, Component};

// 创建世界
let mut world = World::new();

// 创建实体
let player_entity = world.create_entity();

// 添加组件
world.add_component(player_entity, TransformComponent {
    position: Vec3::new(0.0, 0.0, 0.0),
    rotation: Quat::identity(),
    scale: Vec3::one(),
});

world.add_component(player_entity, HealthComponent {
    current_health: 100,
    max_health: 100,
});

// 查询实体
for (entity, (transform, health)) in world.query::<(&TransformComponent, &mut HealthComponent)>() {
    // 处理实体逻辑
    if health.current_health <= 0 {
        world.destroy_entity(entity);
    }
}
```

### 场景系统 (`prism::scene`)

#### 场景管理

```rust
use prism::scene::{SceneManager, Scene, SceneConfig};

// 创建场景管理器
let mut scene_manager = SceneManager::new(scene_config).await?;

// 创建场景
let scene = Scene::new("main_menu", SceneType::MainMenu, scene_config).await?;
scene_manager.add_scene("main_menu", scene).await?;

// 设置活跃场景
scene_manager.set_active_scene("main_menu")?;

// 更新场景
scene_manager.update(delta_time).await?;

// 渲染场景
scene_manager.render().await?;
```

### 资源系统 (`prism::resources`)

#### 资源管理

```rust
use prism::resources::{ResourceManager, Asset, AssetType};

// 创建资源管理器
let mut resource_manager = ResourceManager::new(resource_config).await?;

// 加载纹理
let texture_handle = resource_manager.load_texture("textures/diffuse.png").await?;

// 加载模型
let model_handle = resource_manager.load_model("models/player.glb").await?;

// 加载着色器
let shader_handle = resource_manager.load_shader("shaders/pbr.vert", "shaders/pbr.frag").await?;

// 获取资源
if let Some(texture) = resource_manager.get_texture(&texture_handle) {
    renderer.set_texture(texture);
}
```

## 高级功能

### 自动化性能优化

```rust
use prism::core::{AutoOptimizer, PerformanceMonitor};

// 创建性能监控器
let performance_monitor = Arc::new(RwLock::new(PerformanceMonitor::new(monitor_config)));

// 创建自动化优化器
let mut optimizer = AutoOptimizer::new(
    performance_monitor,
    pipeline_manager,
    scene_manager,
    resource_manager,
);

// 建立性能基准
optimizer.establish_baseline().await?;

// 执行自动化优化
let results = optimizer.perform_automatic_optimization().await?;
```

### 游戏平衡系统

```rust
use prism::core::{GameBalancer, PlayerBehaviorData};

// 创建游戏平衡器
let mut balancer = GameBalancer::new(performance_monitor);

// 更新玩家技能评估
balancer.update_player_skill_assessment(player_id, behavior_data);

// 执行自动化平衡调整
let balance_results = balancer.perform_automatic_balancing().await?;
```

### 配置管理

```rust
use prism::core::{ConfigManager, ConfigPreset};

// 创建配置管理器
let mut config_manager = ConfigManager::new();

// 应用高质量预设
let high_quality_preset = ConfigPreset::high_quality();
config_manager.apply_preset(&high_quality_preset)?;

// 启用热重载
config_manager.enable_hot_reload("render_config", "config/render.json".into())?;

// 保存配置
config_manager.save_config_to_file("render_config", Path::new("config/render.json"))?;
```

### 调试工具

```rust
use prism::core::{DebugToolsManager, TreeLogger};

// 创建调试工具管理器
let mut debug_tools = DebugToolsManager::new(debug_config);

// 开始调试会话
debug_tools.start_debug_session("main_game".to_string()).await?;

// 执行调试命令
let result = debug_tools.execute_debug_command("break main.rs:42")?;

// 创建树形日志
let mut logger = TreeLogger::new(logger_config);
let node_id = logger.begin_node(
    "game_system".to_string(),
    LogNodeType::System("game".to_string()),
    LogLevel::Info,
    "游戏系统初始化".to_string(),
);
```

## 最佳实践

### 性能优化

1. **资源管理**
   ```rust
   // 预加载常用资源
   resource_manager.preload_resources(&preload_list).await?;

   // 使用对象池
   let object_pool = ObjectPool::new(|| GameObject::new());
   ```

2. **渲染优化**
   ```rust
   // 使用实例化渲染
   renderer.enable_instancing();

   // 视锥剔除
   renderer.enable_frustum_culling();
   ```

3. **物理优化**
   ```rust
   // 使用连续碰撞检测
   physics_world.enable_continuous_collision_detection();

   // 优化物理步长
   physics_world.set_time_step(Duration::from_secs_f64(1.0 / 120.0));
   ```

### 内存管理

1. **智能指针使用**
   ```rust
   // 使用Arc<RwLock<T>>进行线程安全的共享状态
   let shared_data = Arc::new(RwLock::new(GameData::new()));

   // 使用弱引用避免循环引用
   let weak_ref = Arc::downgrade(&shared_data);
   ```

2. **资源生命周期**
   ```rust
   // 显式资源管理
   {
       let texture = resource_manager.load_texture("temp.png").await?;
       // 使用纹理
   } // 纹理自动卸载
   ```

### 错误处理

1. **Result类型使用**
   ```rust
   fn load_game_level(&self, level_name: &str) -> Result<(), GameError> {
       self.scene_manager.load_scene(level_name)
           .await
           .map_err(|e| GameError::SceneLoadError(e.to_string()))?;

       Ok(())
   }
   ```

2. **自定义错误类型**
   ```rust
   #[derive(Debug, thiserror::Error)]
   pub enum GameError {
       #[error("场景加载失败: {0}")]
       SceneLoadError(String),

       #[error("资源未找到: {0}")]
       ResourceNotFound(String),

       #[error("网络连接错误: {0}")]
       NetworkError(String),
   }
   ```

## 扩展开发

### 创建自定义组件

```rust
use prism::ecs::{Component, World};

#[derive(Component, Clone)]
pub struct CustomComponent {
    pub value: f32,
    pub name: String,
}

impl CustomComponent {
    pub fn new(value: f32, name: String) -> Self {
        Self { value, name }
    }
}

// 在系统中使用
for (entity, mut custom) in world.query::<&mut CustomComponent>() {
    custom.value += delta_time;
}
```

### 创建自定义系统

```rust
use prism::ecs::{System, World, Query};

pub struct CustomSystem;

impl System for CustomSystem {
    fn update(&mut self, world: &mut World, query: &Query) {
        // 系统更新逻辑
    }
}
```

### 创建自定义渲染管线

```rust
use prism::rendering::{RenderPipeline, RenderStrategy};

pub struct CustomPipeline {
    // 管线实现
}

impl RenderPipeline for CustomPipeline {
    fn render(&self, render_pass: &mut RenderPass) -> Result<(), RenderError> {
        // 自定义渲染逻辑
        Ok(())
    }
}
```

## 故障排除

### 常见问题

1. **渲染问题**
   ```rust
   // 检查渲染器状态
   let stats = renderer.stats();
   if stats.frame_count == 0 {
       println!("渲染器可能未正确初始化");
   }
   ```

2. **性能问题**
   ```rust
   // 检查性能热点
   let hotspots = performance_monitor.analyze_performance_hotspots();
   for hotspot in hotspots {
       println!("性能热点: {} - {:.2}ms", hotspot.node_name, hotspot.execution_time_ms);
   }
   ```

3. **内存泄露**
   ```rust
   // 使用内存检查器
   let memory_inspector = debug_tools.get_memory_inspector("standard")?;
   let leaks = memory_inspector.check_memory_leaks();
   for leak in leaks {
       println!("内存泄露: {} - {} bytes", leak.location, leak.size_bytes);
   }
   ```

## API参考

### 类型定义

- `Engine` - 游戏引擎主类
- `Vec2`, `Vec3`, `Vec4` - 向量类型
- `Mat4` - 4x4矩阵
- `Quat` - 四元数
- `Camera` - 相机
- `Mesh` - 网格
- `Material` - 材质
- `Texture` - 纹理
- `Shader` - 着色器
- `World` - ECS世界
- `Entity` - ECS实体
- `Component` - ECS组件

### 常量

- `VERSION` - 引擎版本
- `ENGINE_NAME` - 引擎名称
- `EPSILON` - 浮点数比较容差
- `DEG_TO_RAD` - 角度转弧度
- `RAD_TO_DEG` - 弧度转角度

## 更新日志

### v0.1.0 (2025-10-04)
- 初始版本发布
- 核心引擎架构
- 数学库
- 渲染系统（wgpu集成）
- 物理系统（rapier集成）
- 音频系统（rodio集成）
- 输入系统
- ECS架构
- 场景管理
- 资源加载
- 自动化性能优化
- 游戏平衡系统
- 高级开发工具

## 许可证

Prism游戏引擎使用MIT或Apache-2.0许可证。详见LICENSE文件。

## 支持

- **问题反馈**: 在GitHub上提交Issue
- **功能请求**: 创建Feature Request
- **讨论交流**: 参与GitHub Discussions
- **贡献指南**: 阅读CONTRIBUTING.md

---

**Prism游戏引擎API文档** - 现代游戏开发的强大工具！