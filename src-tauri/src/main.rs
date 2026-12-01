#![windows_subsystem = "windows"]

mod commands;
mod config;
mod engine;
mod firewall;
mod interceptor;
mod launcher;
mod privilege;
mod process;
mod proxy;
mod relay;
mod sni;
mod tray;

use commands::*;
use engine::AppEngine;
use std::sync::Arc;
use tauri::Manager;

fn main() {
    let engine = Arc::new(AppEngine::new(None));
    let engine_window_clone = engine.clone();
    let engine_setup_clone = engine.clone();
    let engine_tray_clone = engine.clone();

    tauri::Builder::default()
        .manage(engine)
        .system_tray(tray::build_tray())
        .on_system_tray_event(move |app, event| {
            tray::handle_tray_event(app, event, &engine_tray_clone);
        })
        .setup(move |app| {
            // Connection logs are pushed to the frontend through the app handle
            engine_setup_clone.relay.set_app_handle(app.app_handle());

            let has_minimized_arg = std::env::args().any(|arg| arg == "--minimized");
            let start_minimized =
                has_minimized_arg || engine_setup_clone.current_config.read().settings.start_minimized;

            if !start_minimized {
                if let Some(window) = app.get_window("main") {
                    let _ = window.show();
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            check_admin_status,
            trigger_restart_as_admin,
            get_config,
            save_config,
            start_proxy,
            stop_proxy,
            get_proxy_status,
            list_running_processes,
            test_proxy_connection,
            launch_program,
        ])
        .on_window_event(move |event| match event.event() {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                if engine_window_clone.current_config.read().settings.minimize_to_tray {
                    api.prevent_close();
                    let _ = event.window().hide();
                }
            }
            tauri::WindowEvent::Destroyed => {
                // Ensure interceptor handle and sockets are cleanly dropped on close
                engine_window_clone.stop();
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
