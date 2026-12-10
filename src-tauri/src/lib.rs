mod autostart;
mod commands;
mod compositor;
mod error;
mod fetcher;
mod models;
mod settings;
mod win_wallpaper;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};

pub fn run() {
    let mut app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_wallpapers,
            commands::save_and_apply_wallpaper,
            commands::quick_switch_now,
            commands::set_auto_start,
            commands::get_auto_start,
            commands::read_logo_data_url,
            commands::load_settings,
            commands::save_settings,
        ])
        .on_window_event(|window, event| {
            // 关闭窗口 = 收进托盘，不退出进程
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("构建 Tauri 应用失败");

    // 显式初始化状态与托盘（不依赖 setup 钩子），保证前端首个 invoke 之前状态已就绪
    let init = (|| -> Result<(), Box<dyn std::error::Error>> {
        let state = settings::AppState::init(app.handle())?;
        app.manage(state);
        build_tray(&mut app)?;
        Ok(())
    })();

    if let Err(err) = init {
        eprintln!("状态/托盘初始化失败：{err}");
    }

    // TODO(step-3): 「登录后自动更新」调度。计划用 tokio interval
    // （每 15 分钟）读取 AppSettings::auto_update 与 catalog_url，
    // 命中时调用 commands::quick_switch(app.handle())。

    app.run(|_, _| {});
}

/// 系统托盘：打开主界面 / 立即切换壁纸 / 退出。
fn build_tray(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let show = MenuItem::with_id(app, "show", "打开主界面", true, None::<&str>)?;
    let switch = MenuItem::with_id(app, "switch", "立即切换壁纸", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &switch, &quit])?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("每日壁纸 Welleast");
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "switch" => {
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(err) = commands::quick_switch(&handle).await {
                        eprintln!("立即切换壁纸失败：{err}");
                    }
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}
