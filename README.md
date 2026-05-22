# 胡氏屏保 (基于QuickShotter汉化)

<p align="center">
  <strong>快速跨平台截图工具</strong><br>
  <em>Fast Cross-Platform Screenshot Tool</em>
</p>

<p align="center">
  <img src="src-tauri/icons/logo.png" alt="胡氏屏保 Logo" width="120" height="120">
</p>

---

## ✨ 功能特性

### 📸 截图功能

- **区域截图** - 自由选择屏幕区域进行截图
- **全屏截图** - 支持所有屏幕、当前屏幕或选择特定屏幕
- **窗口截图** - 智能识别并截取窗口
- **截图模式**:
  - 🔄 **实时模式** - 在选择时显示真实桌面内容
  - ❄️ **冻结模式** - 先截取屏幕，内容不会移动
- **延迟截图** - 支持倒计时，方便设置菜单或窗口

### 🎬 屏幕录制

- **MP4 录制** - H.264 编码，高质量视频录制
- **GIF 录制** - 轻量级动画 GIF，可调节最大时长和尺寸
- **可调帧率** - 灵活控制录制流畅度

### ✏️ 标注编辑器

截图后打开功能强大的标注编辑器：

- 🖌️ 自由绘制、箭头、椭圆、矩形
- 📝 文字标注工具
- ✂️ 裁剪、模糊区域
- 🔢 步骤编号
- 📄 OCR 文字识别
- ↩️ 撤销/重做支持

### 🌐 OCR 文字识别

- 快速识别屏幕上的文字
- 选择区域即可提取文本

### ⚙️ 其他特性

- **多格式保存** - 支持 JPG、PNG、WebP 格式
- **剪贴板操作** - 复制图片或上传到 catbox.moe 获取分享链接
- **系统托盘** - 常驻后台，随时调用
- **全局快捷键** - 自定义快捷键快速截图
- **开机自启** - 可选开机自动启动
- **资源管理器集成** - 右键菜单快速标注图片
- **自动更新** - 内置更新检查机制
- **GPU 加速** - 使用 wgpu 实现高性能 overlay 渲染
- **国际化** - 完整的中文（简体）和英文界面支持

## 🛠️ 技术栈

| 组件     | 技术                                    |
| -------- | --------------------------------------- |
| 前端框架 | TypeScript + Vite                       |
| 后端框架 | Tauri 2 (Rust)                          |
| GPU 渲染 | wgpu (Vulkan/Metal)                     |
| 视频编码 | OpenH264 / Media Foundation             |
| 截图库   | xcap, windows-capture, ScreenCaptureKit |
| 剪贴板   | arboard                                 |
| 图像处理 | image crate                             |

## 💻 系统要求

### Windows

- Windows 10/11 (64-bit)
- 支持 NSIS 安装包

## 🚀 快速开始

### 环境准备

**前置依赖：**

- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://www.rust-lang.org/) 工具链
- Tauri CLI: `npm install -g @tauri-apps/cli`

### 开发模式

```bash
# 克隆项目
git clone https://github.com/ChefJulio/quickshotter.git
cd quickshotter

# 安装前端依赖
npm install

# 首次运行需要构建 overlay daemon
cd overlay && cargo build && cd ..

# 启动开发服务器
npm run tauri dev
```

### 生产构建

```bash
# 构建应用
npm run tauri build

# 构建产物位置：
# Windows: src-tauri/target/release/bundle/nsis/
# macOS: src-tauri/target/release/bundle/dmg/ 或 .app/
```

## 📁 项目结构

```
quickshotter/
├── src/                      # 前端 TypeScript 源码
│   ├── i18n/                 # 国际化翻译文件
│   │   ├── zh-CN.ts         # 中文翻译
│   │   └── en-US.ts         # 英文翻译
│   ├── main.ts              # 主入口
│   ├── overlay.ts           # 覆盖层逻辑
│   ├── annotation.ts        # 标注编辑器
│   └── recording-indicator.ts # 录制指示器
│
├── src-tauri/               # Rust 后端
│   ├── src/
│   │   ├── commands.rs      # Tauri 命令处理
│   │   ├── capture.rs       # 截图核心逻辑
│   │   ├── tray.rs          # 系统托盘
│   │   ├── hotkeys.rs       # 全局快捷键
│   │   ├── ocr.rs           # OCR 文字识别
│   │   └── recording/       # 录制模块
│   │       ├── encoder.rs   # 编码器
│   │       └── pipeline.rs  # 录制管道
│   └── tauri.conf.json      # Tauri 配置
│
├── overlay/                 # GPU 加速覆盖层 (独立进程)
│   ├── src/
│   │   ├── main.rs          # Overlay 入口
│   │   ├── renderer.rs      # 渲染器
│   │   └── shader.wgsl      # WGSL 着色器
│   └── Cargo.toml
│
├── public/                  # 静态资源
└── docs/                    # 项目文档
```

## ⌨️ 默认快捷键

| 功能          | 默认快捷键           |
| ------------- | -------------------- |
| 区域截图      | `Ctrl + Shift + A` |
| 全屏截图      | `Ctrl + Shift + F` |
| 窗口截图      | `Ctrl + Shift + W` |
| OCR 文字识别  | `Ctrl + Shift + O` |
| 开始/停止录屏 | `Ctrl + Shift + R` |

> 可在设置中自定义所有快捷键

## 🌍 国际化

本项目支持完整的中文和英文界面：

- **中文 (简体)** - zh-CN
- **English** - en-US

语言切换通过 i18n 模块实现，采用轻量级的字典方案，无第三方依赖。

### 开发流程

1. Fork 本仓库
2. 创建特性分支 (`git checkout -b feature/amazing-feature`)
3. 提交更改 (`git commit -m 'Add amazing feature'`)
4. 推送到分支 (`git push origin feature/amazing-feature`)
5. 提交 Pull Request

## 📄 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情

## 🙏 致谢

- [Tauri](https://tauri.app/) - 强大的跨平台桌面应用框架
- [wgpu](https://wgpu.rs/) - 现代 GPU 加速图形 API
- 所有开源贡献者

---

<p align="center">
  <strong>⭐ 如果这个项目对你有帮助，请给个 Star！⭐</strong>
</p>

<p align="center">
  Made with ❤️ using Tauri 2
</p>
