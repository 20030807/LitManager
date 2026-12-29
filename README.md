# LitManager

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform: Windows](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D4.svg)](#快速开始)
[![Built with Rust](https://img.shields.io/badge/Rust-eframe%20%2B%20egui%200.31-orange.svg)](#技术栈)

一款 **100% 纯原生 Rust Windows 文献阅读管理系统**，采用 Apple macOS 原生设计语言与 Windows 11 DWM 毛玻璃质感，内置 **Axum + SQLite** 局域网同步服务，支持安卓手机扫码即用。

- **零浏览器内核**：无 WebView2、无 Electron、无 Edge 子进程，编译产物为单一独立可执行文件 **`LitManager.exe`（约 `8.1 MB`）**，双击秒开。
- **低内存占用**：采用 Win32 只读内存映射加载系统字体（零多余堆副本）、单线程 Tokio 运行时与启动后工作集自动回收，日常常驻轻量流畅。
- **本地优先 + 手机互联**：所有文献与笔记保存在本地 SQLite；同一 Wi-Fi 下安卓手机扫码即可访问内嵌 PWA，与电脑端通过 SSE 实时双向同步，零云端成本。

---

## 核心功能

### 文献管理与阅读工作流
- **拖拽 / 点击导入**：支持拖入 PDF、Word、PPT、EPUB、Markdown 等文件，自动解析 PDF 标题、作者、年份与页数（解析失败时自动清洗文件名兜底）。
- **已读状态与阅读进度**：点击状态胶囊一键切换「已读 / 未读」，自动记录完成时间，左下角进度卡片实时更新。
- **双击直接打开**：双击文献卡片或附件，直接调用 Windows 系统默认软件打开。
- **附加文件挂载**：每篇文献支持挂载多个附件（**中文翻译**、汇报 PPT、阅读笔记、代码数据等），可直接拖入右侧「附加文件」区域，自动识别中文翻译标签。
- **双存储模式**：默认**托管复制**到同级 `data/storage/`（移动或删除原文件不失效），可在设置中切换为**仅关联原路径**。
- **分类与标签**：支持自定义分类文件夹（创建 / 重命名 / 删除）与自动马卡龙配色标签，以及星标收藏、多维度排序和即时搜索。

### 界面与交互设计
- **Apple macOS 风格无边框圆角窗口**：支持边缘/四角缩放、顶部栏拖拽与双击最大化/还原、右侧磨砂窗口控制胶囊。
- **5 套外观主题**：`Apple 浅色原生`（默认）、`晴空冰蓝`、`暖霜晨雾`、`暮紫暖橙`、`极光深夜`，切换主题保持布局比例不变。
- **可调背景透明度与真实高斯模糊**：偏好设置内置实时透明度滑块（`55%–100%`）与 **Windows 11 DWM 原生毛玻璃高斯模糊开关**（`ACCENT_ENABLE_ACRYLICBLURBEHIND` + `DWMWCP_ROUND` 圆角裁切）。
- **细腻微交互**：可折叠左侧边栏（`Ctrl+B`）、Spotlight 风格搜索聚焦扩展、右侧详情栏 **Apple 滑动分段控件（Segmented Control）** 与方向性滑入动画、星标弹性动画、浮动右键/更多菜单及右上角 Toast 提示。

### 安卓手机局域网扫码连接
- 点击「手机扫码连接」即可生成局域网二维码（支持多网卡切换）。
- 可选启用 4–8 位访问 PIN 密码保护。
- 安卓 Chrome / Edge 扫码打开后，点击「添加到主屏幕」即可全屏使用 PWA，与桌面端数据实时同步。

---

## 快速开始

### 方式一：直接使用 Release（推荐）
前往本仓库 [Releases](https://github.com/20030807/LitManager/releases) 下载适合你的版本：

- **标准安装版（推荐）**：`LitManager-vX.Y.Z-Setup.exe`
  - 提供 Windows 安装向导，可自定义安装目录、自动创建桌面与开始菜单快捷方式，并支持系统「应用与功能」一键卸载。
  - 安装版数据自动保存在 `%LOCALAPPDATA%\LitManager\data`，升级或卸载不会丢失文献与笔记。
- **绿色免安装便携版**：`LitManager-windows-x64.exe`
  - 无需安装，放在任意可写文件夹中双击即可运行。
  - 首次运行会自动在程序同级目录创建 `data/`（包含 `library.db` 与托管附件），**整体备份 `data/` 目录即可完成全部备份与迁移**。

### 方式二：从源码构建

#### 仅构建原生桌面端（只需 Rust）
仓库已包含预构建的移动端静态资源 `dist/`，无需安装 Node.js：

```powershell
cd app-native
cargo build --release
```

生成的可执行文件位于 `app-native\target\release\lit-manager.exe`。

#### 完整构建（重新构建移动端 PWA + 原生桌面端）
需要 Node.js / pnpm 与 Rust 工具链：

```powershell
pnpm install
.\build.ps1
```

脚本会先编译 `src/` → `dist/`，再执行 `cargo build --release` 并将可执行文件复制为根目录下的 `LitManager.exe`。

> 也可通过环境变量 `LITMANAGER_DATA_DIR` 指定自定义数据目录（便于测试或多库隔离）。

---

## 项目结构

```text
LitManager/
├── app-native/               # 纯原生 Rust 桌面端 + Axum/SQLite 后端
│   ├── src/
│   │   ├── main.rs           # 入口、单线程 Tokio 运行时与窗口初始化
│   │   ├── db.rs             # SQLite 模型与查询（WAL 模式、低缓存占用）
│   │   ├── api.rs            # 局域网 HTTP/SSE API（rust-embed 内嵌 dist/）
│   │   ├── lan.rs            # 网卡枚举与二维码生成
│   │   ├── pdf_meta.rs       # PDF 元数据解析
│   │   ├── storage.rs        # 托管复制 / 关联路径文件管理
│   │   └── ui/               # eframe/egui 原生界面与 Win32 DWM 模糊
│   └── Cargo.toml
├── src/                      # 安卓手机端 PWA 源码（React + TypeScript + Vite）
├── dist/                     # 预构建 PWA 静态资源（由 Rust 内嵌进 EXE）
├── assets/                   # 应用图标资源
├── scripts/gen_icons.py      # 图标生成脚本
├── .github/workflows/        # GitHub Actions 自动构建发布 Windows Release
├── build.ps1                 # 一键构建脚本
├── LICENSE                   # MIT 开源协议
└── README.md
```

---

## 技术栈

- **桌面 GUI**：Rust、`eframe` / `egui 0.31`（OpenGL GPU 渲染）、`rfd`、`image`、Win32 DWM / 只读内存映射 FFI
- **后端与存储**：`axum 0.7`、`tokio`（`current_thread`）、`rusqlite`（bundled SQLite）、`rust-embed`、`lopdf`、`qrcode`
- **手机端 PWA**：React 18、TypeScript、Vite、SSE 实时同步

---

## 开源协议

本项目基于 [MIT License](LICENSE) 开源。欢迎提交 Issue 或 Pull Request！
