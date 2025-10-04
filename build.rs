//! 构建脚本
//!
//! 处理跨平台编译和资源生成

use std::env;
use std::path::Path;

fn main() {
    // 获取目标平台
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_else(|_| "unknown".to_string());
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_else(|_| "unknown".to_string());

    println!("cargo:warning=构建目标: {} ({})", target_os, target_arch);

    // 平台特定的配置
    match target_os.as_str() {
        "windows" => {
            println!("cargo:rustc-link-lib=d3d11");
            println!("cargo:rustc-link-lib=d3d12");
            println!("cargo:rustc-link-lib=dxgi");
            println!("cargo:rustc-link-lib=user32");
            println!("cargo:rustc-link-lib=gdi32");
            println!("cargo:rustc-link-lib=winmm");
            println!("cargo:rustc-link-lib=ws2_32");

            // Windows特定的编译标志
            println!("cargo:rustc-cfg=windows");
        }
        "macos" => {
            println!("cargo:rustc-link-lib=framework=CoreFoundation");
            println!("cargo:rustc-link-lib=framework=CoreGraphics");
            println!("cargo:rustc-link-lib=framework=CoreAudio");
            println!("cargo:rustc-link-lib=framework=AudioToolbox");
            println!("cargo:rustc-link-lib=framework=Metal");
            println!("cargo:rustc-link-lib=framework=QuartzCore");
            println!("cargo:rustc-link-lib=framework=Cocoa");
            println!("cargo:rustc-link-lib=framework=IOKit");
            println!("cargo:rustc-link-lib=framework=AppKit");

            // macOS特定的编译标志
            println!("cargo:rustc-cfg=macos");
        }
        "linux" => {
            println!("cargo:rustc-link-lib=X11");
            println!("cargo:rustc-link-lib=Xcursor");
            println!("cargo:rustc-link-lib=Xrandr");
            println!("cargo:rustc-link-lib=Xi");
            println!("cargo:rustc-link-lib=GL");
            println!("cargo:rustc-link-lib=asound");
            println!("cargo:rustc-link-lib=pthread");
            println!("cargo:rustc-link-lib=m");
            println!("cargo:rustc-link-lib=dl");

            // Linux特定的编译标志
            println!("cargo:rustc-cfg=linux");
        }
        _ => {
            println!("cargo:warning=未知平台: {}", target_os);
        }
    }

    // 架构特定的配置
    match target_arch.as_str() {
        "x86_64" => {
            println!("cargo:rustc-cfg=target_arch_x86_64");
        }
        "aarch64" => {
            println!("cargo:rustc-cfg=target_arch_aarch64");
        }
        "arm" => {
            println!("cargo:rustc-cfg=target_arch_arm");
        }
        _ => {
            println!("cargo:warning=未知架构: {}", target_arch);
        }
    }

    // 检查是否为调试构建
    let profile = env::var("PROFILE").unwrap_or_else(|_| "debug".to_string());
    if profile == "debug" {
        println!("cargo:rustc-cfg=debug_build");
    } else {
        println!("cargo:rustc-cfg=release_build");
    }

    // 生成版本信息
    println!("cargo:rustc-env=BUILD_DATE={}", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"));
    println!("cargo:rustc-env=GIT_HASH={}", git_version::git_version!());

    // 复制着色器文件
    copy_shaders();

    // 复制资源文件
    copy_assets();
}

fn copy_shaders() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();

    let shader_src = Path::new(&manifest_dir).join("assets").join("shaders");
    let shader_dst = Path::new(&out_dir).join("shaders");

    if shader_src.exists() {
        std::fs::create_dir_all(&shader_dst).unwrap_or_else(|e| {
            println!("cargo:warning=无法创建着色器输出目录: {}", e);
        });

        copy_directory(&shader_src, &shader_dst).unwrap_or_else(|e| {
            println!("cargo:warning=复制着色器文件失败: {}", e);
        });
    }
}

fn copy_assets() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();

    let assets_src = Path::new(&manifest_dir).join("assets");
    let assets_dst = Path::new(&out_dir).join("assets");

    if assets_src.exists() {
        copy_directory(&assets_src, &assets_dst).unwrap_or_else(|e| {
            println!("cargo:warning=复制资源文件失败: {}", e);
        });
    }
}

fn copy_directory(src: &Path, dst: &Path) -> std::io::Result<()> {
    if !dst.exists() {
        std::fs::create_dir_all(dst)?;
    }

    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            copy_directory(&path, &dst.join(entry.file_name()))?;
        } else {
            std::fs::copy(&path, dst.join(entry.file_name()))?;
        }
    }

    Ok(())
}