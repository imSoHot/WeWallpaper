use serde::{Deserialize, Serialize};

/// 单张壁纸。字段名与前端 `src/types.ts` 中的 `WallpaperItem` 一一对应（snake_case）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperItem {
    /// 发布日期，`YYYY-MM-DD`
    pub date: String,
    /// 标题（必应 `desc` 中 `(©` 之前的部分）
    pub title: String,
    /// 版权说明（必应 `desc` 中 `(© ...)` 部分）
    pub copyright: String,
    /// 4K / UHD 原图地址
    pub url: String,
    /// 高清（1920×1080）备用地址，下载失败时回退
    #[serde(default)]
    pub hd_url: Option<String>,
    /// 地区标识，例如 `zh-cn`
    #[serde(default)]
    pub region: Option<String>,
}

/// LOGO 水印配置。所有位置与尺寸均为 0.0 ~ 1.0 的归一化比例，
/// 语义是「LOGO 中心点」与「LOGO 宽度占画布宽度的比例」，
/// 前端画布（`left/top` + `translate(-50%,-50%)`）与 Rust 合成器的算法完全一致。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogoConfig {
    pub enabled: bool,
    #[serde(default)]
    pub logo_path: Option<String>,
    pub x_ratio: f64,
    pub y_ratio: f64,
    pub width_ratio: f64,
}

impl Default for LogoConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            logo_path: None,
            x_ratio: 0.5,
            y_ratio: 0.86,
            width_ratio: 0.30,
        }
    }
}

fn default_true() -> bool {
    true
}

/// 一次「保存 / 应用」的参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyOptions {
    pub wallpaper: WallpaperItem,
    pub logo: LogoConfig,
    #[serde(default = "default_true")]
    pub set_desktop: bool,
    #[serde(default)]
    pub set_lock_screen: bool,
    /// 为空时写入缓存目录 `composed/<date>.jpg`
    #[serde(default)]
    pub output_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApplyResult {
    pub output_path: String,
    pub width: u32,
    pub height: u32,
    pub applied_desktop: bool,
    pub applied_lock_screen: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub logo: LogoConfig,
    #[serde(default)]
    pub sync_lock_screen: bool,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default = "default_true")]
    pub auto_update: bool,
    #[serde(default = "default_catalog_url")]
    pub catalog_url: String,
    /// 最近一次成功应用到桌面的壁纸日期（`YYYY-MM-DD`）。
    /// 自动更新靠它判断「上游是否已有新图」，避免重复合成与重复写盘。
    #[serde(default)]
    pub last_applied_date: Option<String>,
}

pub fn default_catalog_url() -> String {
    "https://bing.wdbyte.com/images.json".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            logo: LogoConfig::default(),
            sync_lock_screen: false,
            auto_start: false,
            auto_update: true,
            catalog_url: default_catalog_url(),
            last_applied_date: None,
        }
    }
}
