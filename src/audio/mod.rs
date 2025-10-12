//! 音频系统模块
//!
//! 提供完整的音频处理功能，包括3D音频、音效管理和混音器

pub mod engine;
pub mod mixer;
pub mod effects;
pub mod spatial;
pub mod player;

// 重新导出主要类型
pub use engine::{AudioEngine, AudioSource, AudioListener, SpatialAudioSettings, AttenuationMode, AudioSettings, AudioStats};
pub use mixer::{AudioMixer, AudioBus};
pub use effects::{DSPEffect, ReverbEffect, EqualizerEffect, CompressorEffect};
pub use spatial::{SpatialAudioProcessor, HRTFProcessor};
pub use player::{AudioPlayer, PlayMode, VolumePoint, InterpolationType};

use crate::math::{Vec3, Quat};
use rodio::{Decoder, OutputStream, Sink, Source};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 音频引擎
pub struct AudioEngine {
    /// 输出流
    _stream: OutputStream,
    /// 主混音器
    master_sink: Sink,
    /// 音频源集合
    audio_sources: HashMap<String, AudioSource>,
    /// 音频监听器
    listener: AudioListener,
    /// 音频设置
    settings: AudioSettings,
    /// DSP效果器
    dsp_effects: Vec<Box<dyn DSPEffect>>,
}

/// 音频源
#[derive(Debug, Clone)]
pub struct AudioSource {
    /// 音频源ID
    pub id: String,
    /// 音频源名称
    pub name: String,
    /// 音频数据
    pub audio_data: Vec<u8>,
    /// 音频格式
    pub format: AudioFormat,
    /// 播放状态
    pub play_state: PlayState,
    /// 音量
    pub volume: f32,
    /// 音调
    pub pitch: f32,
    /// 循环播放
    pub loop_playback: bool,
    /// 3D音频设置
    pub spatial_settings: Option<SpatialAudioSettings>,
    /// DSP效果链
    pub effects_chain: Vec<String>,
}

/// 音频格式
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioFormat {
    /// WAV格式
    Wav,
    /// MP3格式
    Mp3,
    /// FLAC格式
    Flac,
    /// OGG格式
    Ogg,
    /// 未压缩PCM
    Pcm,
}

/// 播放状态
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayState {
    /// 停止
    Stopped,
    /// 播放中
    Playing,
    /// 暂停
    Paused,
    /// 淡入
    FadingIn,
    /// 淡出
    FadingOut,
}

/// 音频监听器
#[derive(Debug, Clone)]
pub struct AudioListener {
    /// 位置
    pub position: Vec3,
    /// 前方方向
    pub forward: Vec3,
    /// 上方方向
    pub up: Vec3,
    /// 速度
    pub velocity: Vec3,
}

/// 空间音频设置
#[derive(Debug, Clone)]
pub struct SpatialAudioSettings {
    /// 音频源位置
    pub position: Vec3,
    /// 音频源速度
    pub velocity: Vec3,
    /// 最小距离（全音量范围）
    pub min_distance: f32,
    /// 最大距离（无声范围）
    pub max_distance: f32,
    /// 衰减模式
    pub attenuation: AttenuationMode,
    /// 多普勒效果强度
    pub doppler_factor: f32,
}

/// 衰减模式
#[derive(Debug, Clone)]
pub enum AttenuationMode {
    /// 线性衰减
    Linear,
    /// 平方衰减
    InverseSquare,
    /// 对数衰减
    Logarithmic,
    /// 自定义衰减曲线
    Custom(Vec<f32>),
}

/// 音频设置
#[derive(Debug, Clone)]
pub struct AudioSettings {
    /// 主音量
    pub master_volume: f32,
    /// 音效音量
    pub sfx_volume: f32,
    /// 音乐音量
    pub music_volume: f32,
    /// 语音音量
    pub voice_volume: f32,
    /// 采样率
    pub sample_rate: u32,
    /// 缓冲区大小
    pub buffer_size: usize,
    /// 启用3D音频
    pub enable_spatial_audio: bool,
    /// 启用多普勒效果
    pub enable_doppler: bool,
    /// 全局混响
    pub global_reverb: f32,
}

/// DSP效果trait
pub trait DSPEffect: Send + Sync {
    /// 处理音频数据
    fn process(&mut self, input: &[f32], output: &mut [f32], sample_rate: u32);

    /// 获取效果名称
    fn name(&self) -> &str;

    /// 设置参数
    fn set_parameter(&mut self, name: &str, value: f32);

    /// 获取参数
    fn get_parameter(&self, name: &str) -> Option<f32>;

    /// 重置效果状态
    fn reset(&mut self);
}

/// 混响效果
pub struct ReverbEffect {
    /// 房间大小
    pub room_size: f32,
    /// 阻尼
    pub damping: f32,
    /// 湿信号比例
    pub wet_level: f32,
    /// 干信号比例
    pub dry_level: f32,
    /// 延迟缓冲区
    delay_buffers: Vec<Vec<f32>>,
    /// 延迟索引
    delay_indices: Vec<usize>,
}

/// 均衡器效果
pub struct EqualizerEffect {
    /// 频段增益
    pub band_gains: [f32; 10],
    /// 滤波器状态
    filter_states: Vec<f32>,
}

/// 压缩器效果
pub struct CompressorEffect {
    /// 阈值
    pub threshold: f32,
    /// 压缩比
    pub ratio: f32,
    /// 攻击时间
    pub attack_time: f32,
    /// 释放时间
    pub release_time: f32,
    /// 增益补偿
    pub makeup_gain: f32,
    /// 压缩器状态
    state: CompressorState,
}

/// 压缩器状态
#[derive(Debug, Clone)]
struct CompressorState {
    /// 当前增益
    current_gain: f32,
    /// 增益变化率
    gain_change_rate: f32,
    /// 压缩指示器
    compression_meter: f32,
}

/// 音频总线
pub struct AudioBus {
    /// 总线名称
    pub name: String,
    /// 音量
    pub volume: f32,
    /// 静音状态
    pub muted: bool,
    /// 独奏状态
    pub solo: bool,
    /// 输入音频源
    pub inputs: Vec<String>,
    /// 输出总线
    pub output_bus: Option<String>,
    /// DSP效果链
    pub effects: Vec<String>,
}

/// 音频混音器
pub struct AudioMixer {
    /// 主总线
    pub master_bus: AudioBus,
    /// 子总线集合
    pub buses: HashMap<String, AudioBus>,
    /// 音频源路由
    pub routing: HashMap<String, String>,
}

/// 音频播放器
pub struct AudioPlayer {
    /// 播放列表
    pub playlist: Vec<String>,
    /// 当前播放索引
    pub current_index: usize,
    /// 播放模式
    pub play_mode: PlayMode,
    /// 淡入淡出时间
    pub fade_time: Duration,
    /// 音量自动化
    pub volume_automation: Vec<VolumePoint>,
}

/// 播放模式
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayMode {
    /// 顺序播放
    Sequential,
    /// 随机播放
    Shuffle,
    /// 单曲循环
    SingleLoop,
    /// 列表循环
    PlaylistLoop,
}

/// 音量自动化点
#[derive(Debug, Clone)]
pub struct VolumePoint {
    /// 时间点（秒）
    pub time: f32,
    /// 音量值
    pub volume: f32,
    /// 插值类型
    pub interpolation: InterpolationType,
}

/// 插值类型
#[derive(Debug, Clone)]
pub enum InterpolationType {
    /// 线性插值
    Linear,
    /// 平滑插值
    Smooth,
    /// 阶梯插值
    Step,
}

impl AudioEngine {
    /// 创建新的音频引擎
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (_stream, stream_handle) = OutputStream::try_default()?;
        let master_sink = Sink::try_new(&stream_handle)?;

        Ok(Self {
            _stream,
            master_sink,
            audio_sources: HashMap::new(),
            listener: AudioListener::default(),
            settings: AudioSettings::default(),
            dsp_effects: Vec::new(),
        })
    }

    /// 加载音频文件
    pub fn load_audio_file(&mut self, file_path: &str) -> Result<String, Box<dyn std::error::Error>> {
        let audio_id = uuid::Uuid::new_v4().to_string();

        // 读取音频文件
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);

        // 检测音频格式并解码
        let audio_data = Vec::new(); // 简化为占位符，实际需要解码音频数据

        let format = self.detect_audio_format(file_path);

        let audio_source = AudioSource {
            id: audio_id.clone(),
            name: file_path.split('/').last().unwrap_or("Unknown").to_string(),
            audio_data,
            format,
            play_state: PlayState::Stopped,
            volume: 1.0,
            pitch: 1.0,
            loop_playback: false,
            spatial_settings: None,
            effects_chain: Vec::new(),
        };

        self.audio_sources.insert(audio_id.clone(), audio_source);
        log::info!("加载音频文件: {} -> {}", file_path, audio_id);

        Ok(audio_id)
    }

    /// 播放音频
    pub fn play_audio(&mut self, audio_id: &str, fade_in: Option<Duration>) -> Result<(), String> {
        if let Some(source) = self.audio_sources.get_mut(audio_id) {
            source.play_state = if fade_in.is_some() {
                PlayState::FadingIn
            } else {
                PlayState::Playing
            };

            // TODO: 实际播放音频
            log::info!("播放音频: {}", audio_id);
            Ok(())
        } else {
            Err(format!("音频源不存在: {}", audio_id))
        }
    }

    /// 停止音频
    pub fn stop_audio(&mut self, audio_id: &str, fade_out: Option<Duration>) -> Result<(), String> {
        if let Some(source) = self.audio_sources.get_mut(audio_id) {
            source.play_state = if fade_out.is_some() {
                PlayState::FadingOut
            } else {
                PlayState::Stopped
            };

            log::info!("停止音频: {}", audio_id);
            Ok(())
        } else {
            Err(format!("音频源不存在: {}", audio_id))
        }
    }

    /// 暂停音频
    pub fn pause_audio(&mut self, audio_id: &str) -> Result<(), String> {
        if let Some(source) = self.audio_sources.get_mut(audio_id) {
            source.play_state = PlayState::Paused;
            log::info!("暂停音频: {}", audio_id);
            Ok(())
        } else {
            Err(format!("音频源不存在: {}", audio_id))
        }
    }

    /// 设置音频音量
    pub fn set_audio_volume(&mut self, audio_id: &str, volume: f32) -> Result<(), String> {
        if let Some(source) = self.audio_sources.get_mut(audio_id) {
            source.volume = volume.clamp(0.0, 2.0);
            Ok(())
        } else {
            Err(format!("音频源不存在: {}", audio_id))
        }
    }

    /// 设置音频音调
    pub fn set_audio_pitch(&mut self, audio_id: &str, pitch: f32) -> Result<(), String> {
        if let Some(source) = self.audio_sources.get_mut(audio_id) {
            source.pitch = pitch.max(0.1);
            Ok(())
        } else {
            Err(format!("音频源不存在: {}", audio_id))
        }
    }

    /// 设置音频3D属性
    pub fn set_audio_spatial(&mut self, audio_id: &str, position: Vec3, velocity: Vec3) -> Result<(), String> {
        if let Some(source) = self.audio_sources.get_mut(audio_id) {
            source.spatial_settings = Some(SpatialAudioSettings {
                position,
                velocity,
                min_distance: 1.0,
                max_distance: 50.0,
                attenuation: AttenuationMode::InverseSquare,
                doppler_factor: 1.0,
            });
            Ok(())
        } else {
            Err(format!("音频源不存在: {}", audio_id))
        }
    }

    /// 设置监听器属性
    pub fn set_listener(&mut self, position: Vec3, forward: Vec3, up: Vec3, velocity: Vec3) {
        self.listener = AudioListener {
            position,
            forward: forward.normalize(),
            up: up.normalize(),
            velocity,
        };
    }

    /// 更新音频系统
    pub fn update(&mut self, delta_time: f32) {
        // 更新所有音频源
        for source in self.audio_sources.values_mut() {
            self.update_audio_source(source, delta_time);
        }

        // 更新DSP效果
        for effect in &mut self.dsp_effects {
            // TODO: 更新效果参数
        }

        // 更新空间音频
        if self.settings.enable_spatial_audio {
            self.update_spatial_audio();
        }
    }

    /// 更新音频源
    fn update_audio_source(&mut self, source: &mut AudioSource, delta_time: f32) {
        match source.play_state {
            PlayState::FadingIn => {
                // 处理淡入
                source.volume += delta_time * 2.0; // 淡入速度
                if source.volume >= 1.0 {
                    source.volume = 1.0;
                    source.play_state = PlayState::Playing;
                }
            }
            PlayState::FadingOut => {
                // 处理淡出
                source.volume -= delta_time * 2.0; // 淡出速度
                if source.volume <= 0.0 {
                    source.volume = 0.0;
                    source.play_state = PlayState::Stopped;
                }
            }
            _ => {}
        }
    }

    /// 更新空间音频
    fn update_spatial_audio(&mut self) {
        for source in self.audio_sources.values_mut() {
            if let Some(spatial) = &source.spatial_settings {
                // 计算距离衰减
                let distance = self.listener.position.distance(spatial.position);
                let attenuation = self.calculate_attenuation(distance, &spatial.attenuation, spatial.min_distance, spatial.max_distance);

                // 计算多普勒效果
                let doppler_shift = if self.settings.enable_doppler {
                    self.calculate_doppler_shift(spatial.velocity, self.listener.velocity)
                } else {
                    1.0
                };

                // 应用空间音频效果
                source.volume *= attenuation;
                source.pitch *= doppler_shift;
            }
        }
    }

    /// 计算衰减
    fn calculate_attenuation(&self, distance: f32, mode: &AttenuationMode, min_distance: f32, max_distance: f32) -> f32 {
        if distance <= min_distance {
            return 1.0;
        }

        if distance >= max_distance {
            return 0.0;
        }

        let normalized_distance = (distance - min_distance) / (max_distance - min_distance);

        match mode {
            AttenuationMode::Linear => 1.0 - normalized_distance,
            AttenuationMode::InverseSquare => 1.0 / (1.0 + normalized_distance * normalized_distance),
            AttenuationMode::Logarithmic => 1.0 - normalized_distance.log10().max(0.0),
            AttenuationMode::Custom(curve) => {
                let index = (normalized_distance * (curve.len() - 1) as f32) as usize;
                curve.get(index).copied().unwrap_or(0.0)
            }
        }
    }

    /// 计算多普勒频移
    fn calculate_doppler_shift(&self, source_velocity: Vec3, listener_velocity: Vec3) -> f32 {
        const SPEED_OF_SOUND: f32 = 343.0; // 声速（米/秒）

        // 简化的多普勒效果计算
        let relative_velocity = source_velocity.dot(self.listener.forward) - listener_velocity.dot(self.listener.forward);
        let doppler_shift = 1.0 + relative_velocity / SPEED_OF_SOUND;

        doppler_shift.max(0.1) // 防止音调过低
    }

    /// 检测音频格式
    fn detect_audio_format(&self, file_path: &str) -> AudioFormat {
        match file_path.split('.').last().unwrap_or("").to_lowercase().as_str() {
            "wav" => AudioFormat::Wav,
            "mp3" => AudioFormat::Mp3,
            "flac" => AudioFormat::Flac,
            "ogg" => AudioFormat::Ogg,
            _ => AudioFormat::Pcm,
        }
    }

    /// 添加DSP效果
    pub fn add_dsp_effect(&mut self, effect: Box<dyn DSPEffect>) {
        self.dsp_effects.push(effect);
        log::info!("添加DSP效果: {}", self.dsp_effects.last().unwrap().name());
    }

    /// 获取音频源
    pub fn get_audio_source(&self, audio_id: &str) -> Option<&AudioSource> {
        self.audio_sources.get(audio_id)
    }

    /// 获取音频源（可变引用）
    pub fn get_audio_source_mut(&mut self, audio_id: &str) -> Option<&mut AudioSource> {
        self.audio_sources.get_mut(audio_id)
    }

    /// 设置主音量
    pub fn set_master_volume(&mut self, volume: f32) {
        self.settings.master_volume = volume.clamp(0.0, 2.0);
        self.master_sink.set_volume(volume);
    }

    /// 获取音频统计信息
    pub fn get_stats(&self) -> AudioStats {
        AudioStats {
            active_sources: self.audio_sources.values().filter(|s| s.play_state == PlayState::Playing).count(),
            total_sources: self.audio_sources.len(),
            dsp_effects_count: self.dsp_effects.len(),
            master_volume: self.settings.master_volume,
            memory_usage: 0, // TODO: 计算实际内存使用
        }
    }
}

impl AudioListener {
    /// 创建新的音频监听器
    pub fn new(position: Vec3, forward: Vec3, up: Vec3) -> Self {
        Self {
            position,
            forward: forward.normalize(),
            up: up.normalize(),
            velocity: Vec3::ZERO,
        }
    }

    /// 更新监听器朝向
    pub fn look_at(&mut self, target: Vec3) {
        self.forward = (target - self.position).normalize();
    }

    /// 获取右向量
    pub fn right(&self) -> Vec3 {
        self.forward.cross(self.up).normalize()
    }

    /// 获取世界变换矩阵
    pub fn world_matrix(&self) -> crate::math::Mat4 {
        let right = self.right();
        crate::math::Mat4::from_cols(
            right.extend(0.0).into(),
            self.up.extend(0.0).into(),
            self.forward.extend(0.0).into(),
            self.position.extend(1.0).into(),
        )
    }
}

impl Default for AudioListener {
    fn default() -> Self {
        Self::new(Vec3::ZERO, Vec3::Z, Vec3::Y)
    }
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master_volume: 1.0,
            sfx_volume: 1.0,
            music_volume: 1.0,
            voice_volume: 1.0,
            sample_rate: 44100,
            buffer_size: 2048,
            enable_spatial_audio: true,
            enable_doppler: true,
            global_reverb: 0.1,
        }
    }
}

impl DSPEffect for ReverbEffect {
    fn process(&mut self, input: &[f32], output: &mut [f32], sample_rate: u32) {
        // 简化的混响算法
        for (i, &sample) in input.iter().enumerate() {
            let mut processed_sample = sample;

            // 添加延迟和反馈
            for (delay_index, &delay) in self.delay_indices.iter().enumerate() {
                if i >= delay {
                    let delay_sample = input[i - delay];
                    processed_sample += delay_sample * self.wet_level * 0.5;
                }
            }

            output[i] = processed_sample * self.dry_level + sample * self.wet_level;
        }

        // 更新延迟索引
        for delay_index in &mut self.delay_indices {
            *delay_index = (*delay_index + 1) % 44100; // 1秒延迟
        }
    }

    fn name(&self) -> &str {
        "Reverb"
    }

    fn set_parameter(&mut self, name: &str, value: f32) {
        match name {
            "room_size" => self.room_size = value.clamp(0.0, 1.0),
            "damping" => self.damping = value.clamp(0.0, 1.0),
            "wet_level" => self.wet_level = value.clamp(0.0, 1.0),
            "dry_level" => self.dry_level = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    fn get_parameter(&self, name: &str) -> Option<f32> {
        match name {
            "room_size" => Some(self.room_size),
            "damping" => Some(self.damping),
            "wet_level" => Some(self.wet_level),
            "dry_level" => Some(self.dry_level),
            _ => None,
        }
    }

    fn reset(&mut self) {
        for buffer in &mut self.delay_buffers {
            buffer.fill(0.0);
        }
        self.delay_indices.fill(0);
    }
}

impl ReverbEffect {
    /// 创建新的混响效果
    pub fn new(room_size: f32, damping: f32) -> Self {
        Self {
            room_size: room_size.clamp(0.0, 1.0),
            damping: damping.clamp(0.0, 1.0),
            wet_level: 0.3,
            dry_level: 0.7,
            delay_buffers: vec![vec![0.0; 44100]; 4], // 4个延迟缓冲区
            delay_indices: vec![0, 11025, 22050, 33075], // 不同延迟时间
        }
    }
}

impl DSPEffect for EqualizerEffect {
    fn process(&mut self, input: &[f32], output: &mut [f32], sample_rate: u32) {
        // 简化的均衡器实现
        for (i, &sample) in input.iter().enumerate() {
            let mut processed_sample = sample;

            // 应用频段增益（简化处理）
            for (band, &gain) in self.band_gains.iter().enumerate() {
                // 根据频段应用不同的滤波
                let filter_factor = match band {
                    0 => 0.1,  // 低频
                    1 => 0.3,
                    2 => 0.5,
                    3 => 0.7,
                    4 => 0.9,  // 高频
                    _ => 1.0,
                };

                processed_sample *= 1.0 + (gain - 1.0) * filter_factor;
            }

            output[i] = processed_sample;
        }
    }

    fn name(&self) -> &str {
        "Equalizer"
    }

    fn set_parameter(&mut self, name: &str, value: f32) {
        if let Ok(band_index) = name.parse::<usize>() {
            if band_index < self.band_gains.len() {
                self.band_gains[band_index] = value.clamp(0.1, 3.0);
            }
        }
    }

    fn get_parameter(&self, name: &str) -> Option<f32> {
        if let Ok(band_index) = name.parse::<usize>() {
            if band_index < self.band_gains.len() {
                return Some(self.band_gains[band_index]);
            }
        }
        None
    }

    fn reset(&mut self) {
        self.band_gains.fill(1.0);
        self.filter_states.fill(0.0);
    }
}

impl EqualizerEffect {
    /// 创建新的均衡器效果
    pub fn new() -> Self {
        Self {
            band_gains: [1.0; 10], // 10个频段，默认增益为1.0
            filter_states: vec![0.0; 20], // 滤波器状态
        }
    }

    /// 设置频段增益
    pub fn set_band_gain(&mut self, band: usize, gain: f32) {
        if band < self.band_gains.len() {
            self.band_gains[band] = gain.clamp(0.1, 3.0);
        }
    }

    /// 获取频段增益
    pub fn get_band_gain(&self, band: usize) -> Option<f32> {
        if band < self.band_gains.len() {
            Some(self.band_gains[band])
        } else {
            None
        }
    }
}

impl DSPEffect for CompressorEffect {
    fn process(&mut self, input: &[f32], output: &mut [f32], sample_rate: u32) {
        let attack_samples = (self.attack_time * sample_rate as f32 / 1000.0) as usize;
        let release_samples = (self.release_time * sample_rate as f32 / 1000.0) as usize;

        for (i, &sample) in input.iter().enumerate() {
            let input_level = sample.abs();

            // 计算需要的增益
            let desired_gain = if input_level > self.threshold {
                (self.threshold / input_level).powf(1.0 / self.ratio)
            } else {
                1.0
            };

            // 平滑增益变化
            let gain_change_rate = if desired_gain < self.state.current_gain {
                // 攻击阶段
                if attack_samples > 0 {
                    1.0 / attack_samples as f32
                } else {
                    1.0
                }
            } else {
                // 释放阶段
                if release_samples > 0 {
                    1.0 / release_samples as f32
                } else {
                    1.0
                }
            };

            // 更新增益
            if desired_gain < self.state.current_gain {
                self.state.current_gain -= gain_change_rate;
            } else {
                self.state.current_gain += gain_change_rate;
            }

            self.state.current_gain = self.state.current_gain.clamp(desired_gain, 1.0);

            // 应用压缩和增益补偿
            let compressed_sample = sample * self.state.current_gain;
            output[i] = compressed_sample * self.makeup_gain;

            // 更新压缩指示器
            self.state.compression_meter = if self.state.current_gain < 1.0 {
                1.0 - self.state.current_gain
            } else {
                0.0
            };
        }
    }

    fn name(&self) -> &str {
        "Compressor"
    }

    fn set_parameter(&mut self, name: &str, value: f32) {
        match name {
            "threshold" => self.threshold = value.clamp(-60.0, 0.0),
            "ratio" => self.ratio = value.clamp(1.0, 20.0),
            "attack" => self.attack_time = value.clamp(0.1, 100.0),
            "release" => self.release_time = value.clamp(10.0, 1000.0),
            "makeup_gain" => self.makeup_gain = value.clamp(0.0, 20.0),
            _ => {}
        }
    }

    fn get_parameter(&self, name: &str) -> Option<f32> {
        match name {
            "threshold" => Some(self.threshold),
            "ratio" => Some(self.ratio),
            "attack" => Some(self.attack_time),
            "release" => Some(self.release_time),
            "makeup_gain" => Some(self.makeup_gain),
            "compression" => Some(self.state.compression_meter),
            _ => None,
        }
    }

    fn reset(&mut self) {
        self.state.current_gain = 1.0;
        self.state.gain_change_rate = 0.0;
        self.state.compression_meter = 0.0;
    }
}

impl CompressorEffect {
    /// 创建新的压缩器效果
    pub fn new(threshold: f32, ratio: f32, attack_time: f32, release_time: f32) -> Self {
        Self {
            threshold: threshold.clamp(-60.0, 0.0),
            ratio: ratio.clamp(1.0, 20.0),
            attack_time: attack_time.clamp(0.1, 100.0),
            release_time: release_time.clamp(10.0, 1000.0),
            makeup_gain: 1.0,
            state: CompressorState {
                current_gain: 1.0,
                gain_change_rate: 0.0,
                compression_meter: 0.0,
            },
        }
    }
}

impl AudioMixer {
    /// 创建新的音频混音器
    pub fn new() -> Self {
        Self {
            master_bus: AudioBus {
                name: "Master".to_string(),
                volume: 1.0,
                muted: false,
                solo: false,
                inputs: Vec::new(),
                output_bus: None,
                effects: Vec::new(),
            },
            buses: HashMap::new(),
            routing: HashMap::new(),
        }
    }

    /// 创建子总线
    pub fn create_bus(&mut self, name: String, parent_bus: Option<String>) -> String {
        let bus_id = uuid::Uuid::new_v4().to_string();

        let bus = AudioBus {
            name: name.clone(),
            volume: 1.0,
            muted: false,
            solo: false,
            inputs: Vec::new(),
            output_bus: parent_bus,
            effects: Vec::new(),
        };

        self.buses.insert(bus_id.clone(), bus);
        log::info!("创建音频总线: {}", name);

        bus_id
    }

    /// 路由音频源到总线
    pub fn route_to_bus(&mut self, audio_id: String, bus_id: String) {
        self.routing.insert(audio_id, bus_id.clone());

        if let Some(bus) = self.buses.get_mut(&bus_id) {
            if !bus.inputs.contains(&audio_id) {
                bus.inputs.push(audio_id);
            }
        }
    }

    /// 设置总线音量
    pub fn set_bus_volume(&mut self, bus_id: &str, volume: f32) {
        if bus_id == "Master" {
            self.master_bus.volume = volume.clamp(0.0, 2.0);
        } else if let Some(bus) = self.buses.get_mut(bus_id) {
            bus.volume = volume.clamp(0.0, 2.0);
        }
    }

    /// 设置总线静音
    pub fn set_bus_mute(&mut self, bus_id: &str, muted: bool) {
        if bus_id == "Master" {
            self.master_bus.muted = muted;
        } else if let Some(bus) = self.buses.get_mut(bus_id) {
            bus.muted = muted;
        }
    }

    /// 设置总线独奏
    pub fn set_bus_solo(&mut self, bus_id: &str, solo: bool) {
        if bus_id == "Master" {
            self.master_bus.solo = solo;
        } else if let Some(bus) = self.buses.get_mut(bus_id) {
            bus.solo = solo;
        }
    }
}

impl AudioPlayer {
    /// 创建新的音频播放器
    pub fn new() -> Self {
        Self {
            playlist: Vec::new(),
            current_index: 0,
            play_mode: PlayMode::Sequential,
            fade_time: Duration::from_secs(1),
            volume_automation: Vec::new(),
        }
    }

    /// 添加音频到播放列表
    pub fn add_to_playlist(&mut self, audio_id: String) {
        self.playlist.push(audio_id);
    }

    /// 播放播放列表
    pub fn play(&mut self) -> Option<&String> {
        if self.playlist.is_empty() {
            return None;
        }

        self.playlist.get(self.current_index)
    }

    /// 下一首
    pub fn next(&mut self) -> Option<&String> {
        match self.play_mode {
            PlayMode::Sequential | PlayMode::PlaylistLoop => {
                self.current_index = (self.current_index + 1) % self.playlist.len();
            }
            PlayMode::Shuffle => {
                use rand::Rng;
                let mut rng = rand::thread_rng();
                self.current_index = rng.gen_range(0..self.playlist.len());
            }
            PlayMode::SingleLoop => {
                // 单曲循环不改变索引
            }
        }

        self.playlist.get(self.current_index)
    }

    /// 上一首
    pub fn previous(&mut self) -> Option<&String> {
        match self.play_mode {
            PlayMode::Sequential | PlayMode::PlaylistLoop => {
                if self.current_index == 0 {
                    self.current_index = self.playlist.len() - 1;
                } else {
                    self.current_index -= 1;
                }
            }
            PlayMode::Shuffle => {
                use rand::Rng;
                let mut rng = rand::thread_rng();
                self.current_index = rng.gen_range(0..self.playlist.len());
            }
            PlayMode::SingleLoop => {
                // 单曲循环不改变索引
            }
        }

        self.playlist.get(self.current_index)
    }

    /// 设置播放模式
    pub fn set_play_mode(&mut self, mode: PlayMode) {
        self.play_mode = mode;
    }

    /// 添加音量自动化点
    pub fn add_volume_point(&mut self, time: f32, volume: f32, interpolation: InterpolationType) {
        let point = VolumePoint {
            time,
            volume: volume.clamp(0.0, 2.0),
            interpolation,
        };

        self.volume_automation.push(point);
        self.volume_automation.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap());
    }

    /// 获取当前音量（考虑自动化）
    pub fn get_current_volume(&self, current_time: f32) -> f32 {
        if self.volume_automation.is_empty() {
            return 1.0;
        }

        // 找到当前时间对应的音量
        let mut current_volume = 1.0;

        for i in 0..self.volume_automation.len() {
            if self.volume_automation[i].time <= current_time {
                if i + 1 < self.volume_automation.len() {
                    let next_point = &self.volume_automation[i + 1];
                    let current_point = &self.volume_automation[i];

                    if current_time <= next_point.time {
                        // 在两个点之间插值
                        let t = (current_time - current_point.time) / (next_point.time - current_point.time);
                        current_volume = match current_point.interpolation {
                            InterpolationType::Linear => {
                                current_point.volume + t * (next_point.volume - current_point.volume)
                            }
                            InterpolationType::Smooth => {
                                let t_smooth = t * t * (3.0 - 2.0 * t);
                                current_point.volume + t_smooth * (next_point.volume - current_point.volume)
                            }
                            InterpolationType::Step => current_point.volume,
                        };
                        break;
                    }
                } else {
                    current_volume = self.volume_automation[i].volume;
                }
            }
        }

        current_volume
    }
}

/// 音频统计信息
#[derive(Debug, Clone, Default)]
pub struct AudioStats {
    /// 活跃音频源数量
    pub active_sources: usize,
    /// 总音频源数量
    pub total_sources: usize,
    /// DSP效果数量
    pub dsp_effects_count: usize,
    /// 主音量
    pub master_volume: f32,
    /// 内存使用（字节）
    pub memory_usage: u64,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| {
            // 如果创建失败，返回一个基本的引擎实例
            Self {
                _stream: OutputStream::try_default().unwrap(),
                master_sink: Sink::try_new(&OutputStream::try_default().unwrap().1).unwrap(),
                audio_sources: HashMap::new(),
                listener: AudioListener::default(),
                settings: AudioSettings::default(),
                dsp_effects: Vec::new(),
            }
        })
    }
}
