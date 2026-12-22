use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::window::{Color, Effect, EffectsBuilder};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tokio::io::AsyncWriteExt;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone)]
struct SuiteAppDef {
    id: &'static str,
    name: &'static str,
    repo: &'static str,
    product_names: &'static [&'static str],
    exe_hints: &'static [&'static str],
    category: &'static str,
}

const SUITE_APPS: &[SuiteAppDef] = &[
    SuiteAppDef {
        id: "widwatch",
        name: "WidWatch",
        repo: "angelvear/Widwatch",
        product_names: &["WidWatch"],
        exe_hints: &["widwatch.exe", "WidWatch.exe"],
        category: "widget",
    },
    SuiteAppDef {
        id: "dotnotch",
        name: "DotNotch",
        repo: "angelvear/nothingNotch",
        product_names: &["DotNotch", "Nothing Notch", "nothingNotch"],
        exe_hints: &["dotnotch.exe", "DotNotch.exe"],
        category: "utility",
    },
    SuiteAppDef {
        id: "notes50",
        name: "Notes 5.0",
        repo: "angelvear/Notes5.0",
        product_names: &["Notes 5.0", "Notes5.0", "Nothing Notes"],
        exe_hints: &["nothing-notes.exe", "Notes 5.0.exe", "notes-5-0.exe"],
        category: "productivity",
    },
    SuiteAppDef {
        id: "newsroom",
        name: "Nothing Newsroom",
        repo: "angelvear/Nothing-newsroom",
        product_names: &["Nothing News Widget", "Nothing Newsroom"],
        exe_hints: &[
            "nothing-news-widget.exe",
            "Nothing News Widget.exe",
            "nothing-newsroom.exe",
        ],
        category: "widget",
    },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledInfo {
    pub installed: bool,
    pub version: Option<String>,
    pub install_location: Option<String>,
    pub executable_path: Option<String>,
    pub uninstall_string: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: String,
    pub release_name: String,
    pub release_url: String,
    pub published_at: Option<String>,
    pub asset_name: Option<String>,
    pub download_url: Option<String>,
    pub asset_size_bytes: Option<u64>,
    pub installer_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    pub id: String,
    pub name: String,
    pub repo: String,
    pub repo_url: String,
    pub category: String,
    pub installed: InstalledInfo,
    pub release: Option<ReleaseInfo>,
    pub update_available: bool,
    pub fetch_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub app_id: String,
    pub stage: String,
    pub percent: Option<u8>,
    pub downloaded_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub message: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    html_url: String,
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

fn find_app_def(app_id: &str) -> Result<&'static SuiteAppDef, String> {
    SUITE_APPS
        .iter()
        .find(|a| a.id == app_id)
        .ok_or_else(|| format!("Unknown app id: {app_id}"))
}

fn normalize_version(v: &str) -> String {
    v.trim().trim_start_matches(['v', 'V']).to_string()
}

fn parse_semver_parts(v: &str) -> Vec<u64> {
    normalize_version(v)
        .split(['.', '-', '+'])
        .take(3)
        .filter_map(|p| p.parse::<u64>().ok())
        .collect()
}

fn is_newer_version(installed: &str, latest: &str) -> bool {
    let cur = parse_semver_parts(installed);
    let lat = parse_semver_parts(latest);
    if cur.is_empty() || lat.is_empty() {
        return normalize_version(installed) != normalize_version(latest);
    }
    let len = cur.len().max(lat.len());
    for i in 0..len {
        let a = *cur.get(i).unwrap_or(&0);
        let b = *lat.get(i).unwrap_or(&0);
        if b > a {
            return true;
        }
        if b < a {
            return false;
        }
    }
    false
}

fn clean_reg_path(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"').trim();
    // Strip trailing ",0" icon index if present
    if let Some((before_comma, after_comma)) = trimmed.rsplit_once(',') {
        if after_comma.trim().chars().all(|c| c.is_ascii_digit() || c == '-') {
            return before_comma.trim().trim_matches('"').to_string();
        }
    }
    trimmed.to_string()
}

fn find_exe_in_dir(dir: &Path, exe_hints: &[&str]) -> Option<String> {
    if !dir.is_dir() {
        return None;
    }
    for hint in exe_hints {
        let candidate = dir.join(hint);
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().to_string());
        }
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(ext) = path.extension() {
                if ext.eq_ignore_ascii_case("exe") {
                    let fname = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_lowercase())
                        .unwrap_or_default();
                    if !fname.contains("uninstall") && !fname.contains("unins") {
                        return Some(path.to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn detect_installed_app(def: &SuiteAppDef) -> InstalledInfo {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
    use winreg::RegKey;

    let roots = [
        (
            HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
        (
            HKEY_LOCAL_MACHINE,
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
        (
            HKEY_LOCAL_MACHINE,
            r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
    ];

    for (hive, subkey_path) in roots {
        let root = RegKey::predef(hive);
        let Ok(uninstall_key) = root.open_subkey_with_flags(subkey_path, KEY_READ) else {
            continue;
        };

        for key_name in uninstall_key.enum_keys().flatten() {
            let Ok(app_key) = uninstall_key.open_subkey_with_flags(&key_name, KEY_READ) else {
                continue;
            };
            let display_name: String = app_key.get_value("DisplayName").unwrap_or_default();
            if display_name.is_empty() {
                continue;
            }
            let dn_lower = display_name.to_lowercase();
            let matched = def
                .product_names
                .iter()
                .any(|p| dn_lower == p.to_lowercase() || dn_lower.contains(&p.to_lowercase()));

            if !matched {
                continue;
            }

            let version: Option<String> = app_key
                .get_value::<String, _>("DisplayVersion")
                .ok()
                .map(|v| normalize_version(&v))
                .filter(|v| !v.is_empty());

            let install_location: Option<String> = app_key
                .get_value::<String, _>("InstallLocation")
                .ok()
                .map(|s| clean_reg_path(&s))
                .filter(|s| !s.is_empty());

            let uninstall_string: Option<String> = app_key
                .get_value::<String, _>("UninstallString")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());

            let display_icon: Option<String> = app_key
                .get_value::<String, _>("DisplayIcon")
                .ok()
                .map(|s| clean_reg_path(&s))
                .filter(|s| !s.is_empty());

            let mut executable_path = None;
            if let Some(ref icon_path) = display_icon {
                let p = Path::new(icon_path);
                if p.is_file()
                    && p.extension()
                        .map(|e| e.eq_ignore_ascii_case("exe"))
                        .unwrap_or(false)
                {
                    executable_path = Some(icon_path.clone());
                }
            }
            if executable_path.is_none() {
                if let Some(ref loc) = install_location {
                    executable_path = find_exe_in_dir(Path::new(loc), def.exe_hints);
                }
            }

            return InstalledInfo {
                installed: true,
                version,
                install_location,
                executable_path,
                uninstall_string,
            };
        }
    }

    // Fallback: check %LOCALAPPDATA%\<ProductName>
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        for pname in def.product_names {
            let dir = PathBuf::from(&local_app_data).join(pname);
            if let Some(exe) = find_exe_in_dir(&dir, def.exe_hints) {
                let unins = dir.join("uninstall.exe");
                return InstalledInfo {
                    installed: true,
                    version: None,
                    install_location: Some(dir.to_string_lossy().to_string()),
                    executable_path: Some(exe),
                    uninstall_string: if unins.is_file() {
                        Some(format!("\"{}\"", unins.to_string_lossy()))
                    } else {
                        None
                    },
                };
            }
        }
    }

    InstalledInfo {
        installed: false,
        version: None,
        install_location: None,
        executable_path: None,
        uninstall_string: None,
    }
}

#[cfg(not(target_os = "windows"))]
fn detect_installed_app(_def: &SuiteAppDef) -> InstalledInfo {
    InstalledInfo {
        installed: false,
        version: None,
        install_location: None,
        executable_path: None,
        uninstall_string: None,
    }
}

async fn fetch_latest_release(
    client: &reqwest::Client,
    repo: &str,
) -> Result<ReleaseInfo, String> {
    let latest_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let resp = client
        .get(&latest_url)
        .header("User-Agent", "nothing-suite-installer/1.0")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    let gh: GhRelease = if resp.status().is_success() {
        resp.json()
            .await
            .map_err(|e| format!("Failed to parse GitHub release JSON: {e}"))?
    } else if resp.status().as_u16() == 404 {
        // Fallback for repos whose releases are marked as pre-release
        let list_url = format!("https://api.github.com/repos/{repo}/releases?per_page=10");
        let list_resp = client
            .get(&list_url)
            .header("User-Agent", "nothing-suite-installer/1.0")
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(|e| format!("Network error: {e}"))?;

        if !list_resp.status().is_success() {
            return Err(format!("GitHub API HTTP {}", list_resp.status().as_u16()));
        }

        let releases: Vec<GhRelease> = list_resp
            .json()
            .await
            .map_err(|e| format!("Failed to parse GitHub releases list: {e}"))?;

        releases
            .into_iter()
            .find(|r| !r.draft && !r.assets.is_empty())
            .ok_or_else(|| "No published releases found".to_string())?
    } else {
        return Err(format!("GitHub API HTTP {}", resp.status().as_u16()));
    };

    // Prefer NSIS *-setup.exe, fallback to .exe, then .msi
    let chosen_nsis = gh
        .assets
        .iter()
        .find(|a| a.name.to_lowercase().ends_with("-setup.exe"))
        .or_else(|| {
            gh.assets
                .iter()
                .find(|a| a.name.to_lowercase().ends_with(".exe"))
        });

    let chosen_msi = gh
        .assets
        .iter()
        .find(|a| a.name.to_lowercase().ends_with(".msi"));

    let (asset, installer_type) = if let Some(a) = chosen_nsis {
        (Some(a), Some("nsis".to_string()))
    } else if let Some(a) = chosen_msi {
        (Some(a), Some("msi".to_string()))
    } else {
        (None, None)
    };

    let version = normalize_version(&gh.tag_name);
    Ok(ReleaseInfo {
        tag_name: gh.tag_name.clone(),
        version,
        release_name: gh.name.unwrap_or_else(|| gh.tag_name.clone()),
        release_url: gh.html_url,
        published_at: gh.published_at,
        asset_name: asset.map(|a| a.name.clone()),
        download_url: asset.map(|a| a.browser_download_url.clone()),
        asset_size_bytes: asset.map(|a| a.size),
        installer_type,
    })
}

#[tauri::command]
async fn get_suite_status() -> Result<Vec<AppStatus>, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let mut handles = Vec::with_capacity(SUITE_APPS.len());
    for def in SUITE_APPS {
        let client_clone = client.clone();
        handles.push(tokio::spawn(async move {
            let installed = detect_installed_app(def);
            let (release, fetch_error) = match fetch_latest_release(&client_clone, def.repo).await {
                Ok(rel) => (Some(rel), None),
                Err(err) => (None, Some(err)),
            };

            let update_available = match (&installed.installed, &installed.version, &release) {
                (true, Some(cur), Some(rel)) => is_newer_version(cur, &rel.version),
                _ => false,
            };

            AppStatus {
                id: def.id.to_string(),
                name: def.name.to_string(),
                repo: def.repo.to_string(),
                repo_url: format!("https://github.com/{}", def.repo),
                category: def.category.to_string(),
                installed,
                release,
                update_available,
                fetch_error,
            }
        }));
    }

    let mut results = Vec::with_capacity(SUITE_APPS.len());
    for handle in handles {
        let item = handle
            .await
            .map_err(|e| format!("Task join error: {e}"))?;
        results.push(item);
    }

    Ok(results)
}

fn emit_progress(app: &AppHandle, event: ProgressEvent) {
    let _ = app.emit("app-progress", event);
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
    let def = find_app_def(&app_id)?;

    emit_progress(
        &app,
        ProgressEvent {
            app_id: app_id.clone(),
            stage: "downloading".to_string(),
            percent: Some(0),
            downloaded_bytes: Some(0),
            total_bytes: None,
            message: None,
        },
    );

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(&download_url)
        .header("User-Agent", "nothing-suite-installer/1.0")
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Download HTTP error {}",
            resp.status().as_u16()
        ));
    }

    let total_bytes = resp.content_length();
    let temp_dir = std::env::temp_dir().join("nothing-suite-installer");
    tokio::fs::create_dir_all(&temp_dir)
        .await
        .map_err(|e| format!("Failed to create temp dir: {e}"))?;

    let safe_name = asset_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();
    let installer_path = temp_dir.join(safe_name);

    let mut file = tokio::fs::File::create(&installer_path)
        .await
        .map_err(|e| format!("Failed to create temp installer file: {e}"))?;

    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_percent: u8 = 0;

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| format!("Download stream error: {e}"))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("File write error: {e}"))?;
        downloaded += chunk.len() as u64;

        let percent = total_bytes
            .filter(|&t| t > 0)
            .map(|t| ((downloaded as f64 / t as f64) * 100.0).min(100.0) as u8);

        if percent.map(|p| p != last_percent).unwrap_or(true) {
            if let Some(p) = percent {
                last_percent = p;
            }
            emit_progress(
                &app,
                ProgressEvent {
                    app_id: app_id.clone(),
                    stage: "downloading".to_string(),
                    percent,
                    downloaded_bytes: Some(downloaded),
                    total_bytes,
                    message: None,
                },
            );
        }
    }

    file.flush()
        .await
        .map_err(|e| format!("Flush error: {e}"))?;
    drop(file);

    emit_progress(
        &app,
        ProgressEvent {
            app_id: app_id.clone(),
            stage: "installing".to_string(),
            percent: Some(100),
            downloaded_bytes: Some(downloaded),
            total_bytes,
            message: None,
        },
    );

    #[cfg(target_os = "windows")]
    {
        let status = if installer_type == "msi" {
            let mut cmd = tokio::process::Command::new("msiexec");
            cmd.arg("/i").arg(&installer_path);
            if silent {
                cmd.arg("/qn").arg("/norestart");
            }
            cmd.creation_flags(CREATE_NO_WINDOW);
            cmd.status()
                .await
                .map_err(|e| format!("Failed to launch msiexec: {e}"))?
        } else {
            let mut cmd = tokio::process::Command::new(&installer_path);
            if silent {
                cmd.arg("/S");
            }
            cmd.status()
                .await
                .map_err(|e| format!("Failed to launch installer: {e}"))?
        };

        let _ = tokio::fs::remove_file(&installer_path).await;

        if !status.success() {
            let code = status.code().unwrap_or(-1);
            // 1602 = user cancelled MSI, 1223 = UAC cancelled
            return Err(format!("Installer exited with code {code}"));
        }

        // Wait briefly for Windows registry flush
        tokio::time::sleep(Duration::from_millis(600)).await;
    }

    let updated = detect_installed_app(def);
    emit_progress(
        &app,
        ProgressEvent {
            app_id: app_id.clone(),
            stage: "done".to_string(),
            percent: Some(100),
            downloaded_bytes: Some(downloaded),
            total_bytes,
            message: None,
        },
    );

    Ok(updated)
}

#[tauri::command]
async fn uninstall_app(
    app: AppHandle,
    app_id: String,
    silent: bool,
) -> Result<InstalledInfo, String> {
    let def = find_app_def(&app_id)?;
    let info = detect_installed_app(def);
    let uninstall_str = info
        .uninstall_string
        .ok_or_else(|| format!("No uninstall command found for {}", def.name))?;

    emit_progress(
        &app,
        ProgressEvent {
            app_id: app_id.clone(),
            stage: "uninstalling".to_string(),
            percent: None,
            downloaded_bytes: None,
            total_bytes: None,
            message: None,
        },
    );

    #[cfg(target_os = "windows")]
    {
        let lower = uninstall_str.to_lowercase();
        if lower.contains("msiexec") {
            let mut msi_args = uninstall_str
                .replace("/I", "/X")
                .replace("/i", "/X");
            if silent && !msi_args.to_lowercase().contains("/qn") {
                msi_args.push_str(" /qn /norestart");
            }
            let status = tokio::process::Command::new("cmd")
                .args(["/C", &msi_args])
                .creation_flags(CREATE_NO_WINDOW)
                .status()
                .await
                .map_err(|e| format!("Failed to run MSI uninstall: {e}"))?;
            if !status.success() {
                return Err(format!(
                    "Uninstaller exited with code {}",
                    status.code().unwrap_or(-1)
                ));
            }
        } else {
            let exe_path = clean_reg_path(&uninstall_str);
            let mut cmd = tokio::process::Command::new(&exe_path);
            if silent {
                cmd.arg("/S");
            }
            let status = cmd
                .status()
                .await
                .map_err(|e| format!("Failed to run uninstaller: {e}"))?;
            if !status.success() {
                return Err(format!(
                    "Uninstaller exited with code {}",
                    status.code().unwrap_or(-1)
                ));
            }
            // NSIS uninstallers copy themselves to %TEMP% and return immediately;
            // poll briefly until the uninstall registry entry disappears.
            for _ in 0..20 {
                tokio::time::sleep(Duration::from_millis(400)).await;
                if !detect_installed_app(def).installed {
                    break;
                }
            }
        }
    }

    let updated = detect_installed_app(def);
    emit_progress(
        &app,
        ProgressEvent {
            app_id: app_id.clone(),
            stage: "done".to_string(),
            percent: Some(100),
            downloaded_bytes: None,
            total_bytes: None,
            message: None,
        },
    );

    Ok(updated)
}

#[tauri::command]
fn launch_app(app_id: String) -> Result<(), String> {
    let def = find_app_def(&app_id)?;
    let info = detect_installed_app(def);
    let exe = info
        .executable_path
        .ok_or_else(|| format!("Executable not found for {}", def.name))?;

    std::process::Command::new(&exe)
        .spawn()
        .map_err(|e| format!("Failed to launch {}: {e}", def.name))?;
    Ok(())
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Invalid URL scheme".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed to open URL: {e}"))?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn init_glass_effect(window: &WebviewWindow) {
    let effects = EffectsBuilder::new()
        .effect(Effect::Acrylic)
        .color(Color(18, 20, 26, 32))
        .build();
    let _ = window.set_effects(effects);
}

#[cfg(not(target_os = "windows"))]
fn init_glass_effect(_window: &WebviewWindow) {}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                init_glass_effect(&window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_suite_status,
            install_app,
            uninstall_app,
            launch_app,
            open_external_url
        ])
        .run(tauri::generate_context!())
        .expect("error while running Nothing OS 5.0 Suite Installer");
}
