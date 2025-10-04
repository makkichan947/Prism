//! 材质系统
//!
//! 定义材质属性和渲染参数

use super::{Texture, Shader};
use crate::math::{Vec3, Vec4, Color};
use std::collections::HashMap;

/// 材质类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialType {
    /// 不透明材质
    Opaque,
    /// 透明材质
    Transparent,
    /// 自发光材质
    Emissive,
    /// 粒子材质
    Particle,
}

/// 混合模式
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlendMode {
    /// 不混合
    None,
    /// Alpha混合
    Alpha,
    /// 加法混合
    Additive,
    /// 乘法混合
    Multiply,
    /// 遮罩混合
    Mask,
}

/// 材质属性
#[derive(Debug, Clone)]
pub struct Material {
    /// 材质名称
    pub name: String,
    /// 材质类型
    pub material_type: MaterialType,
    /// 基础颜色
    pub base_color: Vec4,
    /// 金属度
    pub metallic: f32,
    /// 粗糙度
    pub roughness: f32,
    /// 自发光强度
    pub emissive_intensity: f32,
    /// 自发光颜色
    pub emissive_color: Vec3,
    /// 法线贴图强度
    pub normal_scale: f32,
    /// 遮挡强度
    pub occlusion_strength: f32,
    /// 混合模式
    pub blend_mode: BlendMode,
    /// 是否双面渲染
    pub double_sided: bool,
    /// 纹理贴图
    pub textures: HashMap<String, String>, // 纹理类型 -> 纹理名称
    /// 着色器参数
    pub shader_params: HashMap<String, f32>,
    /// 是否启用深度写入
    pub depth_write: bool,
    /// 深度测试模式
    pub depth_test: bool,
}

impl Material {
    /// 创建新材质
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            material_type: MaterialType::Opaque,
            base_color: Vec4::new(1.0, 1.0, 1.0, 1.0),
            metallic: 0.0,
            roughness: 0.5,
            emissive_intensity: 0.0,
            emissive_color: Vec3::zero(),
            normal_scale: 1.0,
            occlusion_strength: 1.0,
            blend_mode: BlendMode::None,
            double_sided: false,
            textures: HashMap::new(),
            shader_params: HashMap::new(),
            depth_write: true,
            depth_test: true,
        }
    }

    /// 设置材质类型
    pub fn with_type(mut self, material_type: MaterialType) -> Self {
        self.material_type = material_type;
        self
    }

    /// 设置基础颜色
    pub fn with_color(mut self, color: Vec4) -> Self {
        self.base_color = color;
        self
    }

    /// 设置金属度和粗糙度
    pub fn with_pbr(mut self, metallic: f32, roughness: f32) -> Self {
        self.metallic = metallic.clamp(0.0, 1.0);
        self.roughness = roughness.clamp(0.0, 1.0);
        self
    }

    /// 设置自发光属性
    pub fn with_emissive(mut self, color: Vec3, intensity: f32) -> Self {
        self.emissive_color = color;
        self.emissive_intensity = intensity.max(0.0);
        self
    }

    /// 设置透明材质
    pub fn transparent(mut self) -> Self {
        self.material_type = MaterialType::Transparent;
        self.blend_mode = BlendMode::Alpha;
        self
    }

    /// 设置加法混合材质
    pub fn additive(mut self) -> Self {
        self.material_type = MaterialType::Transparent;
        self.blend_mode = BlendMode::Additive;
        self
    }

    /// 设置双面渲染
    pub fn double_sided(mut self) -> Self {
        self.double_sided = true;
        self
    }

    /// 添加纹理贴图
    pub fn with_texture(mut self, texture_type: impl Into<String>, texture_name: impl Into<String>) -> Self {
        self.textures.insert(texture_type.into(), texture_name.into());
        self
    }

    /// 设置着色器参数
    pub fn with_shader_param(mut self, name: impl Into<String>, value: f32) -> Self {
        self.shader_params.insert(name.into(), value);
        self
    }

    /// 获取纹理名称
    pub fn get_texture(&self, texture_type: &str) -> Option<&str> {
        self.textures.get(texture_type).map(|s| s.as_str())
    }

    /// 获取着色器参数
    pub fn get_shader_param(&self, name: &str) -> Option<f32> {
        self.shader_params.get(name).copied()
    }

    /// 创建默认材质
    pub fn default() -> Self {
        Self::new("default")
            .with_color(Vec4::new(0.8, 0.8, 0.8, 1.0))
            .with_pbr(0.0, 0.5)
    }

    /// 创建金属材质
    pub fn metal(name: impl Into<String>) -> Self {
        Self::new(name)
            .with_color(Vec4::new(0.9, 0.9, 0.9, 1.0))
            .with_pbr(1.0, 0.2)
    }

    /// 创建塑料材质
    pub fn plastic(name: impl Into<String>) -> Self {
        Self::new(name)
            .with_color(Vec4::new(0.8, 0.8, 0.8, 1.0))
            .with_pbr(0.0, 0.1)
    }

    /// 创建玻璃材质
    pub fn glass(name: impl Into<String>) -> Self {
        Self::new(name)
            .with_color(Vec4::new(0.9, 0.9, 0.9, 0.1))
            .with_pbr(0.0, 0.0)
            .transparent()
    }

    /// 创建发光材质
    pub fn emissive(name: impl Into<String>, color: Vec3, intensity: f32) -> Self {
        Self::new(name)
            .with_color(Vec4::new(color.x, color.y, color.z, 1.0))
            .with_emissive(color, intensity)
            .with_pbr(0.0, 0.8)
    }
}

impl Default for Material {
    fn default() -> Self {
        Self::default()
    }
}

/// 材质实例
/// 用于在场景中实例化材质，支持参数覆盖
#[derive(Debug, Clone)]
pub struct MaterialInstance {
    /// 基础材质名称
    pub base_material: String,
    /// 覆盖参数
    pub overrides: HashMap<String, f32>,
    /// 纹理覆盖
    pub texture_overrides: HashMap<String, String>,
    /// 颜色覆盖
    pub color_override: Option<Vec4>,
}

impl MaterialInstance {
    /// 创建材质实例
    pub fn new(base_material: impl Into<String>) -> Self {
        Self {
            base_material: base_material.into(),
            overrides: HashMap::new(),
            texture_overrides: HashMap::new(),
            color_override: None,
        }
    }

    /// 设置颜色覆盖
    pub fn with_color(mut self, color: Vec4) -> Self {
        self.color_override = Some(color);
        self
    }

    /// 设置参数覆盖
    pub fn with_param(mut self, name: impl Into<String>, value: f32) -> Self {
        self.overrides.insert(name.into(), value);
        self
    }

    /// 设置纹理覆盖
    pub fn with_texture(mut self, texture_type: impl Into<String>, texture_name: impl Into<String>) -> Self {
        self.texture_overrides.insert(texture_type.into(), texture_name.into());
        self
    }
}

/// 材质库
/// 管理游戏中的所有材质
pub struct MaterialLibrary {
    materials: HashMap<String, Material>,
    instances: HashMap<String, MaterialInstance>,
}

impl MaterialLibrary {
    /// 创建新的材质库
    pub fn new() -> Self {
        let mut materials = HashMap::new();

        // 添加默认材质
        materials.insert("default".to_string(), Material::default());

        Self {
            materials,
            instances: HashMap::new(),
        }
    }

    /// 添加材质
    pub fn add_material(&mut self, material: Material) {
        self.materials.insert(material.name.clone(), material);
    }

    /// 获取材质
    pub fn get_material(&self, name: &str) -> Option<&Material> {
        self.materials.get(name)
    }

    /// 添加材质实例
    pub fn add_instance(&mut self, name: String, instance: MaterialInstance) {
        self.instances.insert(name, instance);
    }

    /// 获取材质实例
    pub fn get_instance(&self, name: &str) -> Option<&MaterialInstance> {
        self.instances.get(name)
    }

    /// 创建材质实例
    pub fn create_instance(&mut self, instance_name: impl Into<String>, base_material: impl Into<String>) {
        let instance = MaterialInstance::new(base_material);
        self.instances.insert(instance_name.into(), instance);
    }

    /// 移除材质
    pub fn remove_material(&mut self, name: &str) -> bool {
        self.materials.remove(name).is_some()
    }

    /// 移除材质实例
    pub fn remove_instance(&mut self, name: &str) -> bool {
        self.instances.remove(name).is_some()
    }

    /// 获取所有材质名称
    pub fn material_names(&self) -> Vec<&str> {
        self.materials.keys().map(|s| s.as_str()).collect()
    }

    /// 获取所有实例名称
    pub fn instance_names(&self) -> Vec<&str> {
        self.instances.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for MaterialLibrary {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_material_creation() {
        let material = Material::new("test_material");
        assert_eq!(material.name, "test_material");
        assert_eq!(material.material_type, MaterialType::Opaque);
        assert_eq!(material.base_color, Vec4::new(1.0, 1.0, 1.0, 1.0));
    }

    #[test]
    fn test_material_presets() {
        let metal = Material::metal("gold");
        assert_eq!(metal.metallic, 1.0);
        assert_eq!(metal.roughness, 0.2);

        let glass = Material::glass("window");
        assert_eq!(glass.material_type, MaterialType::Transparent);
        assert_eq!(glass.blend_mode, BlendMode::Alpha);

        let emissive = Material::emissive("glow", Vec3::new(1.0, 0.0, 0.0), 2.0);
        assert_eq!(emissive.emissive_color, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(emissive.emissive_intensity, 2.0);
    }

    #[test]
    fn test_material_library() {
        let mut library = MaterialLibrary::new();

        let material = Material::new("test");
        library.add_material(material);

        assert!(library.get_material("test").is_some());
        assert!(library.get_material("nonexistent").is_none());

        library.create_instance("test_instance", "test");
        assert!(library.get_instance("test_instance").is_some());
    }

    #[test]
    fn test_material_instance() {
        let instance = MaterialInstance::new("base_material")
            .with_color(Vec4::new(1.0, 0.0, 0.0, 1.0))
            .with_param("roughness", 0.5)
            .with_texture("diffuse", "red_texture");

        assert_eq!(instance.base_material, "base_material");
        assert_eq!(instance.color_override, Some(Vec4::new(1.0, 0.0, 0.0, 1.0)));
        assert_eq!(instance.get_shader_param("roughness"), Some(0.5));
        assert_eq!(instance.get_texture("diffuse"), Some("red_texture"));
    }
}
