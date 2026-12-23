pub mod platform;

use platform::{
    AppStatus, BootcStatus, InstalledInfo, OrcaStatus, PlatformInfo, PlasmoidStatus,
};
use tauri::{AppHandle, Manager};

#[tauri::command]
fn get_platform_info() -> PlatformInfo {
    platform::get_platform_info()
}

#[tauri::command]
async fn get_suite_status() -> Result<Vec<AppStatus>, String> {
    platform::get_suite_status().await
}

#[tauri::command]
async fn install_app(
    app: AppHandle,
    app_id: String,
    download_url: String,
    asset_name: String,
    installer_type: String,
    silent: bool,
) -> Result<InstalledInfo, String> {
    platform::install_app(app, app_id, download_url, asset_name, installer_type, silent).await
}

#[tauri::command]
async fn uninstall_app(
    app: AppHandle,
    app_id: String,
    silent: bool,
) -> Result<InstalledInfo, String> {
    platform::uninstall_app(app, app_id, silent).await
}

#[tauri::command]
fn launch_app(app_id: String) -> Result<(), String> {
    platform::launch_app(app_id)
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    platform::open_external_url(url)
}

#[tauri::command]
async fn get_plasmoids_status() -> Result<Vec<PlasmoidStatus>, String> {
    platform::get_plasmoids_status().await
}

#[tauri::command]
async fn toggle_plasmoid(plasmoid_id: String, enabled: bool) -> Result<PlasmoidStatus, String> {
    platform::toggle_plasmoid(plasmoid_id, enabled).await
}

#[tauri::command]
async fn get_bootc_status() -> Result<BootcStatus, String> {
    platform::get_bootc_status().await
}

#[tauri::command]
async fn get_orca_status() -> Result<OrcaStatus, String> {
    platform::get_orca_status().await
}

#[tauri::command]
fn launch_orca() -> Result<(), String> {
    platform::launch_orca()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                platform::init_glass_effect(&window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_platform_info,
            get_suite_status,
            install_app,
            uninstall_app,
            launch_app,
            open_external_url,
            get_plasmoids_status,
            toggle_plasmoid,
            get_bootc_status,
            get_orca_status,
            launch_orca
        ])
        .run(tauri::generate_context!())
        .expect("error while running Nothing OS 5.0 Suite Installer");
}
