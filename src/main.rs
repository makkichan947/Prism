//! Prism游戏引擎2D演示
//!
//! 展示引擎的基本功能和使用方法

use prism::{
    core::{Engine, EngineBuilder},
    math::{Vec2, Vec3, Color},
    window::{WindowConfig, KeyCode, MouseButton},
    rendering::{Camera, Mesh, Material, Vertex},
    physics::{PhysicsWorld, RigidBody, Collider},
    audio::{AudioEngine, Sound},
    input::InputManager,
    ecs::{World, Entity, Component},
    scene::Scene,
    resources::ResourceManager,
};

use std::f32::consts::PI;
use std::time::Duration;

/// 玩家组件
#[derive(Component)]
struct Player {
    speed: f32,
    health: i32,
}

/// 敌人组件
#[derive(Component)]
struct Enemy {
    damage: i32,
    speed: f32,
}

/// 游戏主函数
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化日志
    prism::init_logger();
    log::info!("启动Prism游戏引擎2D演示");

    // 创建引擎配置
    let engine_config = prism::core::EngineConfig {
        target_fps: 60,
        vsync: true,
        multithreaded_rendering: true,
        debug_mode: true,
        max_frame_time: Duration::from_millis(100),
    };

    // 创建窗口配置
    let window_config = WindowConfig::game_window("Prism 2D演示")
        .with_size(1280, 720)
        .centered()
        .resizable()
        .decorated();

    // 构建并启动引擎
    let mut engine = Engine::builder()
        .with_config(engine_config)
        .with_window_config(window_config)
        .build()
        .await?;

    // 初始化引擎
    engine.initialize().await?;

    // 创建游戏世界
    let mut world = World::new();

    // 创建玩家实体
    let player_entity = world.create_entity();
    world.add_component(player_entity, Player {
        speed: 200.0,
        health: 100,
    });

    // 创建相机
    let camera = Camera::orthographic(1280.0, 720.0, -1.0, 1.0);

    // 创建网格（四边形）
    let vertices = vec![
        Vertex::new(Vec3::new(-50.0, -50.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(0.0, 0.0)),
        Vertex::new(Vec3::new(50.0, -50.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(1.0, 0.0)),
        Vertex::new(Vec3::new(50.0, 50.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(1.0, 1.0)),
        Vertex::new(Vec3::new(-50.0, 50.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec2::new(0.0, 1.0)),
    ];

    let indices = vec![0, 1, 2, 2, 3, 0];

    let mesh = Mesh::new(vertices, indices);

    // 创建材质
    let material = Material::new()
        .with_color(Color::new(0.0, 1.0, 0.0, 1.0));

    // 创建敌人实体
    for i in 0..5 {
        let enemy_entity = world.create_entity();
        world.add_component(enemy_entity, Enemy {
            damage: 10,
            speed: 50.0 + i as f32 * 10.0,
        });
    }

    // 游戏循环
    let mut frame_count = 0u64;
    let mut last_time = std::time::Instant::now();

    while engine.state() == prism::core::EngineState::Running {
        let delta_time = last_time.elapsed();
        last_time = std::time::Instant::now();

        // 更新输入
        let input = engine.input();
        if input.is_key_pressed(KeyCode::Escape) {
            engine.stop();
            break;
        }

        // 更新玩家位置（鼠标控制）
        if let Some(mouse_pos) = input.mouse_position() {
            // 这里应该更新玩家位置
            log::debug!("鼠标位置: {:?}", mouse_pos);
        }

        // 更新敌人AI
        update_enemies(&mut world, delta_time);

        // 渲染场景
        render_scene(&engine, &camera, &mesh, &material, &world)?;

        // 更新帧计数
        frame_count += 1;
        if frame_count % 60 == 0 {
            let fps = 60.0 / delta_time.as_secs_f32();
            log::info!("FPS: {:.2}", fps);
        }

        // 控制帧率
        tokio::time::sleep(Duration::from_millis(16)).await; // ~60 FPS
    }

    log::info!("游戏结束，总帧数: {}", frame_count);
    Ok(())
}

/// 更新敌人AI
fn update_enemies(world: &mut World, delta_time: Duration) {
    let dt = delta_time.as_secs_f32();

    // 这里应该实现敌人移动逻辑
    // 由于我们还没有完整的ECS系统，这里只是一个占位符
    log::debug!("更新敌人AI，时间增量: {}", dt);
}

/// 渲染场景
fn render_scene(
    engine: &Engine,
    camera: &Camera,
    mesh: &Mesh,
    material: &Material,
    world: &World,
) -> Result<(), Box<dyn std::error::Error>> {
    // 这里应该实现渲染逻辑
    // 由于我们还没有完整的渲染系统，这里只是一个占位符
    log::debug!("渲染场景");

    Ok(())
}