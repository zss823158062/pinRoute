use crate::engine::AppEngine;
use crate::privilege::is_admin;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{
    AppHandle, CustomMenuItem, Manager, SystemTray, SystemTrayEvent, SystemTrayMenu,
    SystemTrayMenuItem,
};

pub const MENU_ID_SHOW: &str = "show";
pub const MENU_ID_TOGGLE_PROXY: &str = "toggle_proxy";
pub const MENU_ID_QUIT: &str = "quit";

pub fn build_tray() -> SystemTray {
    let show = CustomMenuItem::new(MENU_ID_SHOW, "显示主窗口");
    let toggle_proxy = CustomMenuItem::new(MENU_ID_TOGGLE_PROXY, "启动代理");
    let quit = CustomMenuItem::new(MENU_ID_QUIT, "退出 Pinroute");

    let tray_menu = SystemTrayMenu::new()
        .add_item(show)
        .add_item(toggle_proxy)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(quit);

    SystemTray::new()
        .with_menu(tray_menu)
        .with_tooltip("Pinroute - 代理未启动")
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn update_tray_status(app: &AppHandle, is_running: bool) {
    let tray = app.tray_handle();
    let label = if is_running { "停止代理" } else { "启动代理" };
    let tooltip = if is_running {
        "Pinroute - 代理运行中"
    } else {
        "Pinroute - 代理未启动"
    };

    let _ = tray.get_item(MENU_ID_TOGGLE_PROXY).set_title(label);
    let _ = tray.set_tooltip(tooltip);
    let _ = app.emit_all("proxy-status-changed", is_running);
}

pub fn handle_tray_event(app: &AppHandle, event: SystemTrayEvent, engine: &Arc<AppEngine>) {
    match event {
        SystemTrayEvent::LeftClick { .. } | SystemTrayEvent::DoubleClick { .. } => {
            show_main_window(app);
        }
        SystemTrayEvent::MenuItemClick { id, .. } => match id.as_str() {
            MENU_ID_SHOW => {
                show_main_window(app);
            }
            MENU_ID_TOGGLE_PROXY => {
                if engine.is_running.load(Ordering::SeqCst) {
                    engine.stop();
                    update_tray_status(app, false);
                } else if !is_admin() {
                    show_main_window(app);
                    let _ = app.emit_all(
                        "tray-error",
                        "启动代理需要管理员权限，请在主窗口点击「立即提权重启」",
                    );
                } else {
                    let engine_clone = engine.clone();
                    let app_handle = app.clone();
                    tauri::async_runtime::spawn(async move {
                        match engine_clone.start().await {
                            Ok(()) => update_tray_status(&app_handle, true),
                            Err(e) => {
                                show_main_window(&app_handle);
                                let _ = app_handle.emit_all("tray-error", e);
                            }
                        }
                    });
                }
            }
            MENU_ID_QUIT => {
                engine.stop();
                app.exit(0);
            }
            _ => {}
        },
        _ => {}
    }
}
