use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use tauri::{AppHandle, Manager, State};

use crate::error::AppError;
use crate::models::{AppSettings, ApplyOptions, ApplyResult, WallpaperItem};
use crate::settings::AppState;
use crate::{autostart, compositor, fetcher, win_wallpaper};

const MAX_LOGO_BYTES: usize = 8 * 1024 * 1024;

/// 内置默认水印（沿用旧 C# 客户端的 `DefaultLogo.png`），编译期嵌入，
/// 首次使用时释放到数据目录，用户未自选 LOGO 也能合成出带水印的壁纸。
const DEFAULT_LOGO_BYTES: &[u8] = include_bytes!("../icons/logo-default.png");

fn default_logo_path(cache_dir: &Path) -> PathBuf {
    match cache_dir.parent() {
        Some(dir) => dir.join("logo-default.png"),
        None => cache_dir.join("logo-default.png"),
    }
}

/// 把内置 LOGO 落盘（已存在且大小一致则跳过），返回本地路径。
pub(crate) fn ensure_default_logo_on_disk(cache_dir: &Path) -> Result<PathBuf, AppError> {
    let path = default_logo_path(cache_dir);
    let up_to_date = std::fs::metadata(&path)
        .map(|meta| meta.len() as usize == DEFAULT_LOGO_BYTES.len())
        .unwrap_or(false);
    if !up_to_date {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, DEFAULT_LOGO_BYTES)?;
    }
    Ok(path)
}

/// 返回内置默认 LOGO 的本地路径，供前端画布预览与首次配置使用。
#[tauri::command]
pub fn ensure_default_logo(state: State<'_, AppState>) -> Result<String, AppError> {
    let path = ensure_default_logo_on_disk(&state.cache_dir)?;
    Ok(path.to_string_lossy().to_string())
}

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
    let date = options.wallpaper.date.clone();
    let applied_desktop = options.set_desktop;
    let result = apply_with_state(&client, &cache_dir, options).await?;
    if applied_desktop {
        record_applied_date(&state, &date);
    }
    Ok(result)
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
    mut settings: AppSettings,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    // `last_applied_date` 只由后端维护，前端保存设置时不覆盖它
    if settings.last_applied_date.is_none() {
        settings.last_applied_date = state.settings().last_applied_date;
    }
    state.update_settings(settings)
}

/// 记录一次成功落地的壁纸日期，供自动更新做增量判断。
fn record_applied_date(state: &AppState, date: &str) {
    let mut settings = state.settings();
    settings.last_applied_date = Some(date.to_string());
    if let Err(err) = state.update_settings(settings) {
        eprintln!("记录已应用壁纸日期失败：{err}");
    }
}

fn snapshot(app: &AppHandle) -> (reqwest::Client, PathBuf, AppSettings) {
    let state = app.state::<AppState>();
    (
        state.client.clone(),
        state.cache_dir.clone(),
        state.settings(),
    )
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

    let mut logo = options.logo.clone();
    // 用户没选 LOGO 时回落到内置水印，保证「保存并生效」一定有水印
    if logo.enabled
        && logo
            .logo_path
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
    {
        let fallback = ensure_default_logo_on_disk(cache_dir)?;
        logo.logo_path = Some(fallback.to_string_lossy().to_string());
    }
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
    let (client, cache_dir, settings) = snapshot(app);
    let AppSettings {
        logo,
        sync_lock_screen,
        catalog_url,
        ..
    } = settings;

    let items = fetcher::load_catalog(&client, &cache_dir, &catalog_url, false).await?;
    let latest = items
        .into_iter()
        .next()
        .ok_or_else(|| AppError::Other("壁纸清单为空".to_string()))?;
    let date = latest.date.clone();

    let result = apply_with_state(
        &client,
        &cache_dir,
        ApplyOptions {
            wallpaper: latest,
            logo,
            set_desktop: true,
            set_lock_screen: sync_lock_screen,
            output_path: None,
        },
    )
    .await?;

    record_applied_date(&app.state::<AppState>(), &date);
    Ok(result)
}

/// 自动更新：强制刷新清单，仅当出现比 `last_applied_date` 更新的壁纸才落地。
/// 返回 `None` 表示「已是最新，无需动作」。
pub(crate) async fn auto_update_once(app: &AppHandle) -> Result<Option<ApplyResult>, AppError> {
    let (client, cache_dir, settings) = snapshot(app);
    let AppSettings {
        logo,
        sync_lock_screen,
        catalog_url,
        last_applied_date,
        ..
    } = settings;

    let items = fetcher::load_catalog(&client, &cache_dir, &catalog_url, true).await?;
    let latest = items
        .into_iter()
        .next()
        .ok_or_else(|| AppError::Other("壁纸清单为空".to_string()))?;

    if last_applied_date.as_deref() == Some(latest.date.as_str()) {
        return Ok(None);
    }
    let date = latest.date.clone();

    let result = apply_with_state(
        &client,
        &cache_dir,
        ApplyOptions {
            wallpaper: latest,
            logo,
            set_desktop: true,
            set_lock_screen: sync_lock_screen,
            output_path: None,
        },
    )
    .await?;

    record_applied_date(&app.state::<AppState>(), &date);
    Ok(Some(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_default_logo_is_decodable() {
        let image = image::load_from_memory(DEFAULT_LOGO_BYTES).expect("内置 LOGO 应可解码");
        assert!(image.width() > 100, "内置 LOGO 宽度异常：{}", image.width());
        assert!(image.height() > 50, "内置 LOGO 高度异常：{}", image.height());
    }

    #[test]
    fn default_logo_released_to_data_dir() {
        let root = std::env::temp_dir().join("ww_logo_release_test");
        let cache = root.join("cache");
        std::fs::create_dir_all(&cache).unwrap();

        let path = ensure_default_logo_on_disk(&cache).unwrap();
        assert!(path.exists(), "默认 LOGO 未落盘：{}", path.display());
        assert_eq!(
            std::fs::metadata(&path).unwrap().len() as usize,
            DEFAULT_LOGO_BYTES.len()
        );
        // 落在数据目录（cache 的上一级），而不是 cache 内部
        assert_eq!(path.parent(), Some(cache.parent().unwrap()));

        // 重复调用应幂等
        let again = ensure_default_logo_on_disk(&cache).unwrap();
        assert_eq!(path, again);
    }
}
