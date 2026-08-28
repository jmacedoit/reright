mod ergonomic;

use tauri::Manager;
use tauri_plugin_log::{Target, TargetKind};
use tauri_plugin_store::StoreExt;

/// The store file name and settings key must match what the frontend uses
/// (see src/config.ts: storage.path and storage.key).
const STORE_FILE: &str = "settings.json";
const SETTINGS_KEY: &str = "settings";

#[tauri::command]
fn test(name: &str) -> String {
    format!("Test, {}! Interop with Rust works!", name)
}

/// Check whether `launchMinimized` is set to `true` in the persisted store.
/// Any error (file missing, key absent, wrong type) returns `false` so the
/// default behaviour is always to show the window.
#[cfg(target_os = "macos")]
fn should_launch_minimized(app: &tauri::App) -> bool {
    let Ok(store) = app.store(STORE_FILE) else {
        return false;
    };

    store
        .get(SETTINGS_KEY)
        .and_then(|s| s.get("launchMinimized").cloned())
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "macos")]
            if should_launch_minimized(app) {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }

            Ok(())
        })
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::Webview),
                    Target::new(TargetKind::LogDir {
                        file_name: Some("logs".to_string()),
                    }),
                ])
                .level(log::LevelFilter::Debug)
                .build(),
        )
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            test,
            ergonomic::get_ergonomic_capabilities,
            ergonomic::check_ergonomic_permissions,
            ergonomic::request_ergonomic_permissions,
            ergonomic::simulate_copy,
            ergonomic::simulate_paste
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
