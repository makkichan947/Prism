//! 游戏数据模块
//!
//! 提供游戏数据的初始化和清理，参考Amethyst的GameData系统

use crate::core::{Resources, World};
use crate::error::Error;

/// 游戏数据初始化trait
pub trait DataInit<T> {
    /// 构建游戏数据
    fn build(self, world: &mut World, resources: &mut Resources) -> Result<T, Error>;
}

/// 游戏数据清理trait
pub trait DataDispose {
    /// 执行清理
    fn dispose(&mut self, world: &mut World, resources: &mut Resources);
}

/// 默认游戏数据
pub struct GameData {
    /// 系统调度器
    dispatcher: Option<crate::core::dispatcher::Dispatcher>,
}

impl GameData {
    /// 创建新的游戏数据
    pub fn new(dispatcher: crate::core::dispatcher::Dispatcher) -> Self {
        Self {
            dispatcher: Some(dispatcher),
        }
    }

    /// 更新游戏数据
    pub fn update(&mut self, world: &mut World, resources: &mut Resources) {
        if let Some(dispatcher) = &mut self.dispatcher {
            dispatcher.execute(world, resources);
        }
    }

    /// 清理游戏数据
    pub fn dispose(&mut self, world: &mut World, resources: &mut Resources) {
        if let Some(dispatcher) = self.dispatcher.take() {
            dispatcher.unload(world, resources).unwrap_or_else(|e| {
                log::error!("清理游戏数据时出错: {}", e);
            });
        }
    }
}

impl DataDispose for GameData {
    fn dispose(&mut self, world: &mut World, resources: &mut Resources) {
        self.dispose(world, resources);
    }
}

impl DataInit<GameData> for crate::core::dispatcher::DispatcherBuilder {
    fn build(mut self, world: &mut World, resources: &mut Resources) -> Result<GameData, Error> {
        let dispatcher = crate::core::dispatcher::DispatcherBuilder::build(&mut self, world, resources)?;
        Ok(GameData::new(dispatcher))
    }
}

impl DataInit<()> for () {
    fn build(self, _: &mut World, _: &mut Resources) -> Result<(), Error> {
        Ok(())
    }
}

impl DataDispose for () {
    fn dispose(&mut self, _world: &mut World, _resources: &mut Resources) {}
}