# Prism游戏引擎构建指南

本指南介绍如何在不同平台上构建、测试和部署Prism游戏引擎。

## 系统要求

### 最低配置
- **CPU**: Intel Core i5-7200U 或同等AMD处理器（六代酷睿架构）
- **内存**: 8GB RAM
- **磁盘**: 2GB 可用空间
- **操作系统**:
  - Windows 10 64位 (1903+)
  - macOS 11.0 (Big Sur)+
  - Ubuntu 20.04 LTS 或同等Linux发行版

### 推荐配置
- **CPU**: Intel Core i7 或 AMD Ryzen 5
- **内存**: 16GB RAM
- **磁盘**: 10GB 可用空间（包含开发工具）
- **显卡**: 支持Vulkan 1.2 或 DirectX 12 的独立显卡

## 开发环境设置

### 1. 安装Rust工具链

```bash
# 安装Rustup（推荐）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 更新到最新稳定版
rustup update stable

# 添加nightly工具链（用于某些高级功能）
rustup toolchain install nightly

# 添加目标平台支持
rustup target add wasm32-unknown-unknown  # WebAssembly支持
```

### 2. 安装系统依赖

#### Windows
```bash
# 使用vcpkg安装依赖（推荐）
vcpkg install --triplet x64-windows glew glfw3

# 或者使用Chocolatey
choco install visualstudio2019buildtools
```

#### macOS
```bash
# 使用Homebrew安装依赖
brew install cmake pkg-config

# 安装音频和图形库
brew install portaudio libvorbis flac
```

#### Linux (Ubuntu/Debian)
```bash
sudo apt update
sudo apt install -y build-essential cmake pkg-config

# 图形和音频库
sudo apt install -y libasound2-dev libx11-dev libxrandr-dev libxi-dev
sudo apt install -y libgl1-mesa-dev libxcursor-dev libxinerama-dev

# 可选：安装Vulkan开发库
sudo apt install -y libvulkan-dev vulkan-validationlayers
```

### 3. 克隆项目
```bash
git clone https://github.com/your-org/prism-engine.git
cd prism-engine
```

## 构建项目

### 开发构建
```bash
# 构建库和示例
cargo build

# 运行测试
cargo test

# 运行示例游戏
cargo run --bin prism-demo-2d
```

### 发布构建
```bash
# 针对特定平台构建
cargo build --release --target x86_64-unknown-linux-gnu
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-apple-darwin
```

### 高级构建选项

#### 使用特定功能
```bash
# 启用所有功能
cargo build --release --features "bevy_x11,bevy_wayland"

# 禁用默认功能
cargo build --release --no-default-features --features "wgpu,rapier3d"
```

#### 交叉编译

**Linux上交叉编译到Windows:**
```bash
sudo apt install -y gcc-mingw-w64-x86-64
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

**macOS上交叉编译到Linux:**
```bash
brew install x86_64-unknown-linux-gnu
rustup target add x86_64-unknown-linux-gnu
cargo build --release --target x86_64-unknown-linux-gnu
```

## 运行示例

### 2D演示游戏
```bash
cargo run --bin prism-demo-2d
```

### 3D演示游戏
```bash
cargo run --bin prism-demo-3d
```

### 性能测试
```bash
cargo run --bin prism-benchmark
```

## 故障排除

### 常见问题

#### 1. 编译错误：找不到库
```
error: couldn't find library -lX11
```
**解决方案**: 确保安装了所需的系统依赖。

#### 2. 链接错误：Vulkan库
```
error: could not find native static library `vulkan`
```
**解决方案**: 安装Vulkan开发库：
```bash
# Ubuntu/Debian
sudo apt install -y libvulkan-dev

# CentOS/RHEL
sudo yum install -y vulkan-devel
```

#### 3. WGPU设备创建失败
```
wgpu error: Failed to create surface
```
**解决方案**: 确保系统有可用的图形驱动和显示服务器。

### 平台特定问题

#### Windows特定
- 确保安装了最新的图形驱动
- 如果使用MSVC，确保安装了Visual Studio Build Tools
- 对于音频问题，检查音频驱动程序

#### macOS特定
- 确保系统版本在支持范围内
- 对于M1/M2 Mac，确保使用正确的目标架构
- 检查系统安全设置是否阻止了音频访问

#### Linux特定
- 确保使用支持的发行版
- 检查图形驱动（推荐使用开源驱动）
- 对于NVIDIA显卡，确保安装了正确版本的驱动

## 性能优化

### 编译时优化
```bash
# 使用LTO和优化的发布构建
cargo build --release --target-cpu=native

# 使用profile优化
cargo build --profile bench
```

### 运行时优化
- 使用`--release`模式运行
- 确保垂直同步设置正确
- 调整图形设置以匹配硬件能力

## 打包和分发

### 创建发布包
```bash
# Linux tarball
tar -czf prism-engine-linux-x64.tar.gz target/release/

# Windows ZIP
zip -r prism-engine-windows-x64.zip target/release/

# macOS tarball
tar -czf prism-engine-macos-x64.tar.gz target/release/
```

### 容器化部署
```dockerfile
FROM rust:1.75-slim as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM ubuntu:22.04
RUN apt-get update && apt-get install -y libasound2-dev libx11-dev
COPY --from=builder /app/target/release/prism-engine /usr/local/bin/
CMD ["prism-engine"]
```

## 开发工作流

### 推荐的开发设置

1. **编辑器配置**
   - 使用rust-analyzer进行智能提示
   - 配置cargo-check为保存时运行
   - 设置格式化在保存时运行

2. **调试配置**
   ```json
   {
     "version": "0.2.0",
     "configurations": [
       {
         "type": "lldb",
         "request": "launch",
         "name": "Debug executable 'prism-engine'",
         "cargo": {
           "args": ["build", "--bin=prism-engine","--package=prism-engine"],
           "filter": {
             "name": "prism-engine",
             "kind": "bin"
           }
         },
         "args": [],
         "cwd": "${workspaceFolder}"
       }
     ]
   }
   ```

3. **热重载开发**
   ```bash
   # 使用cargo-watch进行热重载
   cargo install cargo-watch
   cargo watch -x run
   ```

## 获取帮助

- **文档**: 查看`docs/`目录中的详细文档
- **示例**: 研究`examples/`目录中的示例代码
- **社区**: 在GitHub上提交问题和功能请求
- **贡献**: 阅读`CONTRIBUTING.md`了解贡献指南

## 许可证

Prism游戏引擎使用MIT或Apache-2.0许可证。详见LICENSE文件。