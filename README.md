# 每日壁纸 Welleast · v1.0.2

上游数据源参考 [niumoo/bing-wallpaper](https://github.com/niumoo/bing-wallpaper)：按日期归档必应每日 4K 壁纸的标题、版权说明与原图地址。
客户端由旧的 C# WinForms（`../WE-BING桌面壁纸`）迁移为 **Tauri 2 + React + TypeScript + Tailwind CSS + Rust**。

当前状态：**可编译、可运行**。前端通过 `tsc --noEmit` 与 `vite build`，Rust 侧通过 `cargo check --all-targets` 与 `cargo build --release`，已产出单文件可执行程序 `welleast-wallpaper.exe`（前端资源编译期嵌入，无需附带 `dist`）。

> 宿主机端到端已验收（2026-12-10）：静默安装 → 启动（WebView2 子进程 6 个）→ 自动更新落地 → 合成 3840×2160 壁纸 → 注册表 `HKCU\Control Panel\Desktop\WallPaper` 指向合成图。唯一注意点：**别从受限会话/作业对象里拉起 exe**（会得到空白窗口），用资源管理器双击即可。

## 功能

- **壁纸浏览**：拉取必应每日壁纸归档，「更早一张 / 较新一张 / 回到今日」+ 日期选择
- **画布预览**：LOGO 拖拽定位、角柄缩放、安全区遮罩、中央辅助线，比例与最终合成一致
- **水印合成**：按归一化比例叠加到原图，输出 JPEG
- **一键生效**：设为 Windows 桌面壁纸，可选同时设置锁屏
- **内置默认水印**：未自选 LOGO 时自动使用编译期嵌入的 `DefaultLogo.png`，首次运行释放到数据目录
- **自动更新**：启动 20 秒后检查一次，之后每 30 分钟检查；仅当上游出现比 `last_applied_date` 更新的壁纸才重新合成，无新图时只有一次清单请求
- **系统托盘**：打开主界面 / 立即切换壁纸 / 退出；关闭窗口最小化到托盘
- **开机自启**：写入 HKCU Run
- **三级数据回退**：远端清单 → 本地缓存 → 内置降级数据

---

> 换机器/从零搭环境：见 [docs/迁移到新主机.md](docs/迁移到新主机.md)（环境前置、构建、验收清单与四个已知坑）。
> 另一台机器上一键部署：`powershell -ExecutionPolicy Bypass -File scripts\bootstrap.ps1`（自动盘点环境、拉代码、装依赖、编译、验收产物；加 `-Installer` 顺带打 NSIS 安装包）。

## 目录结构

```
WeWallpaper-Tauri/
├─ package.json                 前端依赖与脚本（dev / build / tauri）
├─ vite.config.ts               Vite + React，固定 1420 端口供 Tauri 连接
├─ tailwind.config.js           Tailwind 内容扫描范围
├─ index.html
├─ README.md
├─ src/                         前端（React + TS + Tailwind）
│  ├─ main.tsx                  挂载入口
│  ├─ App.tsx                   主界面编排：状态、invoke 调用、设置持久化
│  ├─ api.ts                    所有 invoke 的类型化封装（唯一出口）
│  ├─ types.ts                  WallpaperItem / LogoConfig / ApplyOptions / ApplyResult / AppSettings
│  ├─ constants.ts              TODO 常量、默认 LOGO、安全区比例、日期上下限
│  ├─ runtime.ts                是否运行在 Tauri 容器内
│  ├─ devMock.ts                浏览器预览模式的 Mock 桥（无 Rust 也能看 UI）
│  ├─ index.css                 Tailwind 入口 + .btn/.input 等组件类
│  ├─ hooks/
│  │  └─ useWallpapers.ts       清单加载、索引切换、按日期选中
│  └─ components/
│     ├─ PreviewCanvas.tsx      壁纸画布：等比适配、LOGO 拖拽/缩放、安全区遮罩、中央辅助线
│     ├─ DateBar.tsx            更早一张 / 较新一张 / 回到今日 / 日期选择 / 刷新清单
│     ├─ WallpaperInfo.tsx      标题、版权、发布日期、原图地址
│     ├─ LogoSettings.tsx       启用开关、选择 LOGO、宽度滑杆、x/y 读数、重置
│     ├─ SettingsPanel.tsx      同步锁屏、自动更新、开机自启、清单地址
│     ├─ ActionBar.tsx          保存当前壁纸 / 保存并生效
│     └─ Ui.tsx                 Section / Toggle 复用组件
└─ src-tauri/                   后端（Rust）
   ├─ Cargo.toml                 Tauri 2 / reqwest / serde / image / tokio / windows-sys / winreg
   ├─ build.rs
   ├─ tauri.conf.json            productName、窗口、bundle、图标
   ├─ capabilities/default.json  权限：core:default + dialog + opener
   ├─ icons/                     icon.ico / icon.png（复用旧客户端图标）
   └─ src/
      ├─ main.rs                 入口，调用 lib::run()
      ├─ lib.rs                  Builder 初始化、注册命令、系统托盘、关闭即最小化到托盘
      ├─ models.rs               数据契约（serde）
      ├─ error.rs                AppError（thiserror，序列化为字符串跨 IPC）
      ├─ settings.rs             AppState：HTTP 客户端 / 缓存目录 / 持久化设置
      ├─ commands.rs             命令层 + 合成应用流水线 + 托盘快速切换
      ├─ fetcher.rs              清单获取（远端 → 缓存 → Mock）、图片缓存、归档索引扩展点
      ├─ compositor.rs           图像合成（image crate）
      ├─ win_wallpaper.rs        Windows 桌面/锁屏 API，非 Windows 提供 stub
      └─ autostart.rs            HKCU Run 自启开关，非 Windows 提供 stub
```

## 数据契约（前后端一一对应，均为 snake_case）

| 结构 | 字段 | 说明 |
|---|---|---|
| `WallpaperItem` | `date` `title` `copyright` `url` `hd_url?` `region?` | `date` 为 `YYYY-MM-DD`；`url` 为 4K/UHD 原图；`hd_url` 为高清备用 |
| `LogoConfig` | `enabled` `logo_path` `x_ratio` `y_ratio` `width_ratio` | **`x_ratio`/`y_ratio` 是 LOGO 中心点**的归一化坐标；`width_ratio` 是 LOGO 宽度占画布宽度的比例 |
| `ApplyOptions` | `wallpaper` `logo` `set_desktop` `set_lock_screen` `output_path?` | `output_path` 为空时写入缓存 `composed/<date>.jpg` |
| `ApplyResult` | `output_path` `width` `height` `applied_desktop` `applied_lock_screen` | 供界面回显 |
| `AppSettings` | `logo` `sync_lock_screen` `auto_start` `auto_update` `catalog_url` | 持久化到 `<app_data>/settings.json` |

比例语义的统一约定（画布与合成必须一致）：

```
画布尺寸 = 原图尺寸（等比缩放适配窗口，绝不 letterbox 内部）
LOGO 左上角 = (x_ratio * W - logoW/2, y_ratio * H - logoH/2)
logoW = width_ratio * W，logoH 按 LOGO 原图宽高比推导
越界时夹紧到画布内
```

前端用 `left/top` 百分比 + `translate(-50%,-50%)` 实现，Rust 用同一公式计算整数像素，因此预览与最终输出比例一致。

## 命令清单

| 命令 | 参数 | 返回 |
|---|---|---|
| `get_wallpapers` | `refresh?: bool`, `limit?: usize` | `WallpaperItem[]` |
| `save_and_apply_wallpaper` | `options: ApplyOptions` | `ApplyResult` |
| `quick_switch_now` | — | `ApplyResult`（托盘「立即切换壁纸」同款逻辑） |
| `set_auto_start` | `enabled: bool` | `bool` |
| `get_auto_start` | — | `bool` |
| `read_logo_data_url` | `path: String` | `data:image/...;base64,...` |
| `load_settings` / `save_settings` | — / `settings: AppSettings` | `AppSettings` / `()` |

## 运行

前置：Node 18+、Rust 1.77+（`rustup`）、Windows 上还需要 MSVC Build Tools 与 WebView2（Win10/11 自带）。

**直接运行（推荐）**：Release 里有两个资产——

- `WeWallpaper_1.0.2_x64-setup.exe`：NSIS 安装包，带安装/卸载、开始菜单快捷方式，推荐用这个
- `welleast-wallpaper.exe`：免安装单文件，双击即用

两者都无需额外依赖（Win10/11 自带 WebView2）。关闭按钮收进系统托盘，右键托盘图标可「打开主界面 / 立即切换壁纸 / 退出」。

从源码构建：

```bash
npm install

# 只跑前端（浏览器 Mock 模式，不需要 Rust）
npm run dev          # http://localhost:1420

# 完整桌面应用
npm run tauri dev
npm run tauri build  # 产出安装包

# 或只编单文件 exe（不打包安装器）
cd src-tauri && cargo build --release
# 产物：src-tauri/target/release/welleast-wallpaper.exe
```

运行时数据目录：`%APPDATA%\com.welleast.wallpaper`（`settings.json`、`cache/images` 原图、`cache/composed` 合成图）。

## 占位实现清单（下一步要补的）

| 位置 | 现状 | 说明 |
|---|---|---|
| `fetcher.rs::parse_archive_index` | 直接返回错误 | 预留解析 niumoo/bing-wallpaper 的 Markdown 归档索引，需补表格切分与相对路径转绝对 URL |
| `lib.rs` 定时调度 | 已接入 | 启动 20s 后首检 + 每 30 分钟一轮；`auto_update` 关闭时整轮跳过。状态与托盘改为 `build()` 后显式初始化（Tauri 2.13 的 `.setup()` 钩子在本项目从未被调用） |
| `AppSettings::auto_update` | 已生效 | 开关持久化，并由 `spawn_auto_update` 循环实时读取 |
| `win_wallpaper.rs` 锁屏 | PowerShell + WinRT | 沿用旧客户端验证过的方案，属于 best-effort，需在目标机实测 |
| 非 Windows 分支 | stub + `log::warn!` | 保证 `cargo check` 跨平台通过，不做真实设置 |
| `autostart.rs` | 写 `HKCU\...\Run` | `tauri dev` 下写入的是 `target\debug\*.exe`，正式发布前应改为安装后路径或换 `tauri-plugin-autostart` |
| 日志 | `log` 无后端 | 未接 `tauri-plugin-log`，`log::warn!` 与 `eprintln!` 目前不落地文件 |
| 多显示器/DPI | 未处理 | 合成按原图分辨率，跨屏与缩放场景需要再补 |

## 联调步骤建议

1. **先跑 UI**：`npm run dev`，确认拖拽/缩放/安全区与日期切换的手感（Mock 数据为真实必应原图）。
2. **装 Rust 后先 `cargo check`**：在 `src-tauri` 下执行，重点验证 `windows-sys` 常量签名与 `image` 编码 API。
3. **只验证合成**：`npm run tauri dev` 里点「保存当前壁纸」，对比输出 JPEG 与画布中 LOGO 位置是否一致（这是比例契约的关键验收点）。
4. **再接系统 API**：确认桌面壁纸生效后，再打开「同时设置锁屏背景」，单独排查 PowerShell 退出码。
5. **最后接调度与自启**：补 `lib.rs` 的定时任务与 `autostart` 的发布路径。
