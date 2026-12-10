use std::path::PathBuf;
use std::sync::Mutex;

use tauri::{AppHandle, Manager};

use crate::error::AppError;
use crate::models::AppSettings;

/// 全局应用状态：HTTP 客户端、缓存目录与持久化设置。
/// 由 `lib.rs` 的 `setup` 创建并 `app.manage(...)`，命令通过 `State<'_, AppState>` 读取。
pub struct AppState {
    pub client: reqwest::Client,
    pub cache_dir: PathBuf,
    pub config_path: PathBuf,
    settings: Mutex<AppSettings>,
}

impl AppState {
    pub fn init(app: &AppHandle) -> Result<Self, AppError> {
        let data_dir = app
            .path()
            .app_data_dir()
            .map_err(|err| AppError::Other(format!("无法定位应用数据目录：{err}")))?;
        let cache_dir = data_dir.join("cache");
        std::fs::create_dir_all(cache_dir.join("images"))?;
        std::fs::create_dir_all(cache_dir.join("composed"))?;

        let config_path = data_dir.join("settings.json");
        let settings = std::fs::read_to_string(&config_path)
            .ok()
            .and_then(|text| serde_json::from_str::<AppSettings>(&text).ok())
            .unwrap_or_default();

        let client = reqwest::Client::builder()
            .user_agent(format!(
                "WelleastWallpaper/{} (https://github.com/imSoHot/bing-wallpaper)",
                env!("CARGO_PKG_VERSION")
            ))
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|err| AppError::Other(format!("HTTP 客户端初始化失败：{err}")))?;

        Ok(Self {
            client,
            cache_dir,
            config_path,
            settings: Mutex::new(settings),
        })
    }

    /// 读取设置副本（避免把锁带出作用域）。
    pub fn settings(&self) -> AppSettings {
        self.settings
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn update_settings(&self, settings: AppSettings) -> Result<(), AppError> {
        if let Some(parent) = self.config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(&settings)?;
        std::fs::write(&self.config_path, text)?;
        if let Ok(mut guard) = self.settings.lock() {
            *guard = settings;
        }
        Ok(())
    }
}
