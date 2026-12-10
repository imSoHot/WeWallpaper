use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use tauri::{AppHandle, Manager, State};

use crate::error::AppError;
use crate::models::{AppSettings, ApplyOptions, ApplyResult, WallpaperItem};
use crate::settings::AppState;
use crate::{autostart, compositor, fetcher, win_wallpaper};

const MAX_LOGO_BYTES: usize = 8 * 1024 * 1024;

/// 拉取壁纸清单。`refresh = true` 时跳过本地缓存直连上游。
#[tauri::command]
pub async fn get_wallpapers(
    state: State<'_, AppState>,
    refresh: Option<bool>,
    limit: Option<usize>,
) -> Result<Vec<WallpaperItem>, AppError> {
    let client = state.client.clone();
    let cache_dir = state.cache_dir.clone();
    let configured = state.settings().catalog_url;
    let catalog_url = if configured.trim().is_empty() {
        fetcher::DEFAULT_CATALOG_URL.to_string()
    } else {
        configured
    };
    let items =
        fetcher::load_catalog(&client, &cache_dir, &catalog_url, refresh.unwrap_or(false)).await?;
    Ok(match limit {
        Some(count) => items.into_iter().take(count).collect(),
        None => items,
    })
}

/// 下载原图 -> 合成 LOGO -> 输出 JPEG，并按需应用到桌面 / 锁屏。
#[tauri::command]
pub async fn save_and_apply_wallpaper(
    state: State<'_, AppState>,
    options: ApplyOptions,
) -> Result<ApplyResult, AppError> {
    let client = state.client.clone();
    let cache_dir = state.cache_dir.clone();
    apply_with_state(&client, &cache_dir, options).await
}

/// 托盘「立即切换壁纸」：取清单里最新一张 + 已保存的 LOGO 配置直接应用。
#[tauri::command]
pub async fn quick_switch_now(app: AppHandle) -> Result<ApplyResult, AppError> {
    quick_switch(&app).await
}

/// 开机自启开关。
#[tauri::command]
pub async fn set_auto_start(
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    let exe = std::env::current_exe()
        .map_err(|err| AppError::Other(format!("无法获取可执行文件路径：{err}")))?;
    autostart::set_auto_start(enabled, &exe)?;

    let mut settings = state.settings();
    settings.auto_start = enabled;
    state.update_settings(settings)?;
    Ok(enabled)
}

#[tauri::command]
pub async fn get_auto_start() -> Result<bool, AppError> {
    autostart::is_auto_start_enabled()
}

/// 读取 LOGO 文件为 data URL，供前端画布直接预览（避免开 asset 协议）。
#[tauri::command]
pub async fn read_logo_data_url(path: String) -> Result<String, AppError> {
    let file = PathBuf::from(&path);
    let meta = tokio::fs::metadata(&file)
        .await
        .map_err(|err| AppError::Other(format!("读取 LOGO 失败：{err}")))?;
    if meta.len() as usize > MAX_LOGO_BYTES {
        return Err(AppError::Other("LOGO 文件过大（上限 8 MB）".to_string()));
    }

    let bytes = tokio::fs::read(&file).await?;
    let mime = match file
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("bmp") => "image/bmp",
        Some("gif") => "image/gif",
        _ => "image/jpeg",
    };

    Ok(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

#[tauri::command]
pub async fn load_settings(state: State<'_, AppState>) -> Result<AppSettings, AppError> {
    Ok(state.settings())
}

#[tauri::command]
pub async fn save_settings(
    settings: AppSettings,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    state.update_settings(settings)
}

/// 命令与托盘共用的核心流程。
pub(crate) async fn apply_with_state(
    client: &reqwest::Client,
    cache_dir: &Path,
    options: ApplyOptions,
) -> Result<ApplyResult, AppError> {
    let source = fetcher::ensure_image_cached(client, cache_dir, &options.wallpaper).await?;

    let output = match options.output_path.as_deref().map(str::trim) {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => cache_dir
            .join("composed")
            .join(format!("{}.jpg", options.wallpaper.date)),
    };
    if let Some(parent) = output.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    let logo = options.logo.clone();
    let compose_source = source.clone();
    let compose_output = output.clone();
    let composed = tauri::async_runtime::spawn_blocking(move || {
        compositor::compose(&compose_source, &compose_output, &logo)
    })
    .await
    .map_err(|err| AppError::Other(format!("合成任务执行失败：{err}")))??;

    let mut applied_desktop = false;
    let mut applied_lock_screen = false;

    if options.set_desktop {
        let path = composed.path.clone();
        tauri::async_runtime::spawn_blocking(move || win_wallpaper::set_desktop_wallpaper(&path))
            .await
            .map_err(|err| AppError::Other(format!("设置桌面壁纸失败：{err}")))??;
        applied_desktop = true;
    }

    if options.set_lock_screen {
        let path = composed.path.clone();
        tauri::async_runtime::spawn_blocking(move || win_wallpaper::set_lock_screen_wallpaper(&path))
            .await
            .map_err(|err| AppError::Other(format!("设置锁屏壁纸失败：{err}")))??;
        applied_lock_screen = true;
    }

    Ok(ApplyResult {
        output_path: composed.path.to_string_lossy().to_string(),
        width: composed.width,
        height: composed.height,
        applied_desktop,
        applied_lock_screen,
    })
}

pub(crate) async fn quick_switch(app: &AppHandle) -> Result<ApplyResult, AppError> {
    let (client, cache_dir, settings) = {
        let state = app.state::<AppState>();
        (
            state.client.clone(),
            state.cache_dir.clone(),
            state.settings(),
        )
    };

    let items = fetcher::load_catalog(&client, &cache_dir, &settings.catalog_url, false).await?;
    let latest = items
        .into_iter()
        .next()
        .ok_or_else(|| AppError::Other("壁纸清单为空".to_string()))?;

    apply_with_state(
        &client,
        &cache_dir,
        ApplyOptions {
            wallpaper: latest,
            logo: settings.logo,
            set_desktop: true,
            set_lock_screen: settings.sync_lock_screen,
            output_path: None,
        },
    )
    .await
}
