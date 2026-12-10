use std::path::Path;

use crate::error::AppError;

/// 设置 Windows 桌面壁纸。
///
/// 非 Windows 平台提供可编译的 stub，便于在 CI / 其他平台上做 `cargo check`。
#[cfg(target_os = "windows")]
pub fn set_desktop_wallpaper(path: &Path) -> Result<(), AppError> {
    use std::ffi::c_void;

    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
    };

    let absolute = path
        .canonicalize()
        .map_err(|err| AppError::Other(format!("壁纸路径无效：{err}")))?;
    let mut text = absolute.to_string_lossy().to_string();
    // SPI 不接受 `\\?\` 前缀的 UNC 路径
    if let Some(stripped) = text.clone().strip_prefix(r"\\?\") {
        text = stripped.to_string();
    }
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0u16)).collect();

    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            wide.as_ptr() as *mut c_void,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };

    if ok == 0 {
        return Err(AppError::Other(
            "SystemParametersInfoW(SPI_SETDESKWALLPAPER) 调用失败".to_string(),
        ));
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn set_desktop_wallpaper(_path: &Path) -> Result<(), AppError> {
    log::warn!("当前平台不支持设置桌面壁纸，已跳过（stub）。");
    Ok(())
}

/// 设置 Windows 锁屏背景。
///
/// Windows 没有公开的托管 API，这里沿用旧客户端验证过的做法：
/// 起一个隐藏的 `powershell.exe`，通过 WinRT `UserProfile.LockScreen.SetImageFileAsync` 设置。
#[cfg(target_os = "windows")]
pub fn set_lock_screen_wallpaper(path: &Path) -> Result<(), AppError> {
    use std::os::windows::process::CommandExt;

    use base64::Engine as _;
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

    let absolute = path
        .canonicalize()
        .map_err(|err| AppError::Other(format!("锁屏图片路径无效：{err}")))?;

    let utf16: Vec<u8> = LOCK_SCREEN_SCRIPT
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    let encoded = base64::engine::general_purpose::STANDARD.encode(utf16);

    let status = std::process::Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ])
        .env("WELLEAST_LOCK_IMAGE", &absolute)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|err| AppError::Other(format!("无法启动 PowerShell：{err}")))?;

    if !status.success() {
        return Err(AppError::Other(format!(
            "设置锁屏失败，PowerShell 退出码 {:?}",
            status.code()
        )));
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn set_lock_screen_wallpaper(_path: &Path) -> Result<(), AppError> {
    log::warn!("当前平台不支持设置锁屏背景，已跳过（stub）。");
    Ok(())
}

#[cfg(target_os = "windows")]
const LOCK_SCREEN_SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$image = $env:WELLEAST_LOCK_IMAGE
if (-not (Test-Path -LiteralPath $image)) { throw "锁屏图片不存在: $image" }
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$fileOperation = [Windows.Storage.StorageFile, Windows.Storage, ContentType=WindowsRuntime]::GetFileFromPathAsync($image)
$methods = [System.WindowsRuntimeSystemExtensions].GetMethods()
$asTask = $methods | Where-Object { $_.Name -eq 'AsTask' -and $_.IsGenericMethodDefinition -and $_.GetGenericArguments().Length -eq 1 -and $_.GetParameters().Length -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' }
$fileTask = $asTask.MakeGenericMethod([Windows.Storage.StorageFile]).Invoke($null, @($fileOperation))
$file = $fileTask.GetAwaiter().GetResult()
$operation = [Windows.System.UserProfile.LockScreen, Windows.System.UserProfile, ContentType=WindowsRuntime]::SetImageFileAsync($file)
$asActionTask = $methods | Where-Object { $_.Name -eq 'AsTask' -and -not $_.IsGenericMethod -and $_.GetParameters().Length -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncAction' }
$actionTask = $asActionTask.Invoke($null, @($operation))
$actionTask.GetAwaiter().GetResult()
"#;
