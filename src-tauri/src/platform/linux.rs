use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tauri::{AppHandle, WebviewWindow};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use super::{
    default_linux_manifest, emit_progress, is_newer_version, normalize_version, parse_apps_yaml,
    parse_bootc_status_json, parse_flatpak_list, parse_os_suite_status, parse_plasma_appletsrc,
    parse_progress_percent, AppStatus, BootcStatus, InstalledInfo, LinuxAppManifestEntry,
    OrcaStatus, OsSuiteAppStatus, PlatformInfo, PlasmoidDef, PlasmoidStatus, ProgressEvent,
    ReleaseInfo, PLASMOID_DEFS,
};

const DEFAULT_MANIFEST_PATHS: &[&str] = &[
    "/usr/share/os-orca/apps.yaml",
    "/usr/share/nothing-ai-os/apps.yaml",
];

fn find_in_path(binary: &str) -> Option<PathBuf> {
    if binary.contains('/') {
        let p = PathBuf::from(binary);
        return if p.is_file() { Some(p) } else { None };
    }
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(binary);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn load_linux_manifest() -> Vec<LinuxAppManifestEntry> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(env_path) = std::env::var("OS_APPS_MANIFEST") {
        let trimmed = env_path.trim();
        if !trimmed.is_empty() {
            candidates.push(PathBuf::from(trimmed));
        }
    }
    for p in DEFAULT_MANIFEST_PATHS {
        candidates.push(PathBuf::from(p));
    }

    for path in candidates {
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(entries) = parse_apps_yaml(&raw) {
                if !entries.is_empty() {
                    return entries;
                }
            }
        }
    }

    default_linux_manifest()
}

fn find_manifest_entry(app_id: &str) -> Result<LinuxAppManifestEntry, String> {
    load_linux_manifest()
        .into_iter()
        .find(|entry| entry.id == app_id)
        .ok_or_else(|| format!("Unknown Linux suite app id: {app_id}"))
}

pub fn get_platform_info() -> PlatformInfo {
    let desktop_env = std::env::var("XDG_CURRENT_DESKTOP")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let session_type = std::env::var("XDG_SESSION_TYPE")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let package_backend = if find_in_path("os-suite").is_some() {
        "os-suite".to_string()
    } else if find_in_path("flatpak").is_some() {
        "flatpak".to_string()
    } else if find_in_path("rpm").is_some() {
        "rpm".to_string()
    } else {
        "linux".to_string()
    };

    PlatformInfo {
        os: "linux".to_string(),
        arch: std::env::consts::ARCH.to_string(),
        is_linux_hub: true,
        desktop_env,
        session_type,
        supports_silent_install: false,
        package_backend,
    }
}

async fn query_os_suite_status() -> Option<HashMap<String, OsSuiteAppStatus>> {
    let bin = find_in_path("os-suite")?;
    let output = Command::new(bin)
        .args(["status", "--json"])
        .output()
        .await
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed = parse_os_suite_status(&stdout).ok()?;
    let mut map = HashMap::with_capacity(parsed.len());
    for item in parsed {
        map.insert(item.id.clone(), item);
    }
    Some(map)
}

async fn query_flatpak_installed() -> HashMap<String, Option<String>> {
    let mut map = HashMap::new();
    let Some(bin) = find_in_path("flatpak") else {
        return map;
    };
    let Ok(output) = Command::new(bin)
        .args(["list", "--app", "--columns=application,version"])
        .output()
        .await
    else {
        return map;
    };
    if !output.status.success() {
        return map;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    for entry in parse_flatpak_list(&stdout) {
        map.insert(entry.application, entry.version);
    }
    map
}

async fn query_rpm_version(pkg: &str) -> Option<String> {
    let bin = find_in_path("rpm")?;
    let output = Command::new(bin)
        .args(["-q", "--qf", "%{VERSION}\n", pkg])
        .output()
        .await
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let ver = normalize_version(&String::from_utf8_lossy(&output.stdout));
    if ver.is_empty() {
        None
    } else {
        Some(ver)
    }
}

async fn detect_linux_app_installed(
    entry: &LinuxAppManifestEntry,
    os_suite_map: Option<&HashMap<String, OsSuiteAppStatus>>,
    flatpak_map: &HashMap<String, Option<String>>,
    has_os_suite: bool,
) -> (InstalledInfo, Option<String>, Option<bool>) {
    if let Some(suite_entry) = os_suite_map.and_then(|m| m.get(&entry.id)) {
        let executable_path = suite_entry
            .executable_path
            .clone()
            .or_else(|| resolve_launch_hint(entry, flatpak_map));
        let uninstall_string = if suite_entry.installed {
            Some(format!("os-suite:{}", entry.id))
        } else {
            None
        };
        let installed = InstalledInfo {
            installed: suite_entry.installed,
            version: suite_entry.version.as_deref().map(normalize_version),
            install_location: suite_entry.install_location.clone(),
            executable_path,
            uninstall_string,
        };
        return (
            installed,
            suite_entry.latest_version.as_deref().map(normalize_version),
            suite_entry.update_available,
        );
    }

    if let Some(ref flatpak_ref) = entry.flatpak_ref {
        if let Some(ver) = flatpak_map.get(flatpak_ref) {
            return (
                InstalledInfo {
                    installed: true,
                    version: ver.clone(),
                    install_location: Some(format!("flatpak:{flatpak_ref}")),
                    executable_path: Some(format!("flatpak:{flatpak_ref}")),
                    uninstall_string: Some(if has_os_suite {
                        format!("os-suite:{}", entry.id)
                    } else {
                        format!("flatpak:{flatpak_ref}")
                    }),
                },
                None,
                None,
            );
        }
    }

    if let Some(ref rpm_pkg) = entry.rpm_package {
        if let Some(ver) = query_rpm_version(rpm_pkg).await {
            return (
                InstalledInfo {
                    installed: true,
                    version: Some(ver),
                    install_location: Some(format!("rpm:{rpm_pkg}")),
                    executable_path: resolve_launch_hint(entry, flatpak_map),
                    uninstall_string: if has_os_suite {
                        Some(format!("os-suite:{}", entry.id))
                    } else {
                        None
                    },
                },
                None,
                None,
            );
        }
    }

    if let Some(ref binary) = entry.binary {
        if let Some(bin_path) = find_in_path(binary) {
            return (
                InstalledInfo {
                    installed: true,
                    version: None,
                    install_location: bin_path
                        .parent()
                        .map(|p| p.to_string_lossy().to_string()),
                    executable_path: Some(bin_path.to_string_lossy().to_string()),
                    uninstall_string: if has_os_suite {
                        Some(format!("os-suite:{}", entry.id))
                    } else {
                        None
                    },
                },
                None,
                None,
            );
        }
    }

    (
        InstalledInfo {
            installed: false,
            version: None,
            install_location: None,
            executable_path: None,
            uninstall_string: None,
        },
        None,
        None,
    )
}

fn resolve_launch_hint(
    entry: &LinuxAppManifestEntry,
    flatpak_map: &HashMap<String, Option<String>>,
) -> Option<String> {
    if let Some(ref flatpak_ref) = entry.flatpak_ref {
        if flatpak_map.contains_key(flatpak_ref) {
            return Some(format!("flatpak:{flatpak_ref}"));
        }
    }
    if let Some(ref desktop_id) = entry.desktop_id {
        if find_in_path("gtk-launch").is_some() {
            return Some(format!("desktop:{desktop_id}"));
        }
    }
    if let Some(ref binary) = entry.binary {
        if let Some(bin_path) = find_in_path(binary) {
            return Some(bin_path.to_string_lossy().to_string());
        }
    }
    entry.flatpak_ref.as_ref().map(|r| format!("flatpak:{r}"))
}

pub async fn get_suite_status() -> Result<Vec<AppStatus>, String> {
    let manifest = load_linux_manifest();
    let has_os_suite = find_in_path("os-suite").is_some();
    let has_flatpak = find_in_path("flatpak").is_some();

    let os_suite_map = query_os_suite_status().await;
    let flatpak_map = query_flatpak_installed().await;

    let mut results = Vec::with_capacity(manifest.len());
    for entry in &manifest {
        let (installed, suite_latest, suite_update) =
            detect_linux_app_installed(entry, os_suite_map.as_ref(), &flatpak_map, has_os_suite)
                .await;

        let latest_version = suite_latest
            .or_else(|| entry.version.as_deref().map(normalize_version))
            .or_else(|| installed.version.clone())
            .unwrap_or_else(|| "latest".to_string());

        let repo = if entry.repo.is_empty() {
            format!("angelvear/{}", entry.id)
        } else {
            entry.repo.clone()
        };
        let repo_url = format!("https://github.com/{repo}");

        let release = if has_os_suite {
            Some(ReleaseInfo {
                tag_name: latest_version.clone(),
                version: latest_version.clone(),
                release_name: format!("os-suite ({})", entry.id),
                release_url: repo_url.clone(),
                published_at: None,
                asset_name: Some(entry.id.clone()),
                download_url: Some(format!("os-suite://{}", entry.id)),
                asset_size_bytes: None,
                installer_type: Some("os-suite".to_string()),
            })
        } else if has_flatpak && entry.flatpak_ref.is_some() {
            let fref = entry.flatpak_ref.clone().unwrap_or_default();
            Some(ReleaseInfo {
                tag_name: latest_version.clone(),
                version: latest_version.clone(),
                release_name: format!("Flatpak ({fref})"),
                release_url: repo_url.clone(),
                published_at: None,
                asset_name: Some(fref.clone()),
                download_url: Some(format!("flatpak://{fref}")),
                asset_size_bytes: None,
                installer_type: Some("flatpak".to_string()),
            })
        } else {
            None
        };

        let update_available = match suite_update {
            Some(flag) => flag,
            None => match (&installed.installed, &installed.version) {
                (true, Some(cur)) if latest_version != "latest" => {
                    is_newer_version(cur, &latest_version)
                }
                _ => false,
            },
        };

        results.push(AppStatus {
            id: entry.id.clone(),
            name: entry.name.clone(),
            repo,
            repo_url,
            category: entry.category.clone(),
            installed,
            release,
            update_available,
            fetch_error: None,
        });
    }

    Ok(results)
}

async fn run_streaming_command(
    app: &AppHandle,
    app_id: &str,
    stage: &str,
    mut cmd: Command,
) -> Result<(), String> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn package manager command: {e}"))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let app_out = app.clone();
    let id_out = app_id.to_string();
    let stage_out = stage.to_string();
    let stdout_task = tokio::spawn(async move {
        if let Some(out) = stdout {
            let mut lines = BufReader::new(out).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let pct = parse_progress_percent(trimmed);
                emit_progress(
                    &app_out,
                    ProgressEvent {
                        app_id: id_out.clone(),
                        stage: stage_out.clone(),
                        percent: pct,
                        downloaded_bytes: None,
                        total_bytes: None,
                        message: Some(trimmed.to_string()),
                    },
                );
            }
        }
    });

    let app_err = app.clone();
    let id_err = app_id.to_string();
    let stage_err = stage.to_string();
    let stderr_task = tokio::spawn(async move {
        let mut last_err_line: Option<String> = None;
        if let Some(err) = stderr {
            let mut lines = BufReader::new(err).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                last_err_line = Some(trimmed.to_string());
                let pct = parse_progress_percent(trimmed);
                emit_progress(
                    &app_err,
                    ProgressEvent {
                        app_id: id_err.clone(),
                        stage: stage_err.clone(),
                        percent: pct,
                        downloaded_bytes: None,
                        total_bytes: None,
                        message: Some(trimmed.to_string()),
                    },
                );
            }
        }
        last_err_line
    });

    let status = child
        .wait()
        .await
        .map_err(|e| format!("Failed while waiting for command: {e}"))?;

    let _ = stdout_task.await;
    let last_err = stderr_task.await.ok().flatten();

    if !status.success() {
        let code = status.code().unwrap_or(-1);
        let detail = last_err
            .map(|l| format!(": {l}"))
            .unwrap_or_default();
        return Err(format!("Command exited with code {code}{detail}"));
    }

    Ok(())
}

pub async fn install_app(
    app: AppHandle,
    app_id: String,
    _download_url: String,
    _asset_name: String,
    _installer_type: String,
    _silent: bool,
) -> Result<InstalledInfo, String> {
    let entry = find_manifest_entry(&app_id)?;
    let has_os_suite = find_in_path("os-suite").is_some();
    let os_suite_map = query_os_suite_status().await;
    let flatpak_map = query_flatpak_installed().await;
    let (current, _, _) =
        detect_linux_app_installed(&entry, os_suite_map.as_ref(), &flatpak_map, has_os_suite).await;

    emit_progress(
        &app,
        ProgressEvent {
            app_id: app_id.clone(),
            stage: "downloading".to_string(),
            percent: Some(0),
            downloaded_bytes: None,
            total_bytes: None,
            message: Some(format!("Preparing {}", entry.name)),
        },
    );

    if let Some(os_suite_bin) = find_in_path("os-suite") {
        let mut cmd = Command::new(os_suite_bin);
        if current.installed {
            cmd.args(["update", &entry.id]);
        } else {
            cmd.args(["install", &entry.id]);
        }
        run_streaming_command(&app, &app_id, "installing", cmd).await?;
    } else if let (Some(flatpak_bin), Some(ref flatpak_ref)) =
        (find_in_path("flatpak"), &entry.flatpak_ref)
    {
        let mut cmd = Command::new(flatpak_bin);
        if current.installed {
            cmd.args(["update", "-y", "--noninteractive", flatpak_ref]);
        } else {
            let remote = entry
                .flatpak_remote
                .as_deref()
                .filter(|r| !r.is_empty())
                .unwrap_or("flathub");
            cmd.args(["install", "-y", "--noninteractive", remote, flatpak_ref]);
        }
        run_streaming_command(&app, &app_id, "installing", cmd).await?;
    } else {
        return Err(format!(
            "Neither os-suite nor flatpak is available to install {}",
            entry.name
        ));
    }

    let os_suite_after = query_os_suite_status().await;
    let flatpak_after = query_flatpak_installed().await;
    let (updated, _, _) =
        detect_linux_app_installed(&entry, os_suite_after.as_ref(), &flatpak_after, has_os_suite)
            .await;

    emit_progress(
        &app,
        ProgressEvent {
            app_id,
            stage: "done".to_string(),
            percent: Some(100),
            downloaded_bytes: None,
            total_bytes: None,
            message: None,
        },
    );

    Ok(updated)
}

pub async fn uninstall_app(
    app: AppHandle,
    app_id: String,
    _silent: bool,
) -> Result<InstalledInfo, String> {
    let entry = find_manifest_entry(&app_id)?;
    let has_os_suite = find_in_path("os-suite").is_some();

    emit_progress(
        &app,
        ProgressEvent {
            app_id: app_id.clone(),
            stage: "uninstalling".to_string(),
            percent: None,
            downloaded_bytes: None,
            total_bytes: None,
            message: Some(format!("Removing {}", entry.name)),
        },
    );

    if let Some(os_suite_bin) = find_in_path("os-suite") {
        let mut cmd = Command::new(os_suite_bin);
        cmd.args(["uninstall", &entry.id]);
        run_streaming_command(&app, &app_id, "uninstalling", cmd).await?;
    } else if let (Some(flatpak_bin), Some(ref flatpak_ref)) =
        (find_in_path("flatpak"), &entry.flatpak_ref)
    {
        let mut cmd = Command::new(flatpak_bin);
        cmd.args(["uninstall", "-y", "--noninteractive", flatpak_ref]);
        run_streaming_command(&app, &app_id, "uninstalling", cmd).await?;
    } else {
        return Err(format!(
            "No supported uninstaller (os-suite or flatpak) found for {}",
            entry.name
        ));
    }

    let os_suite_after = query_os_suite_status().await;
    let flatpak_after = query_flatpak_installed().await;
    let (updated, _, _) =
        detect_linux_app_installed(&entry, os_suite_after.as_ref(), &flatpak_after, has_os_suite)
            .await;

    emit_progress(
        &app,
        ProgressEvent {
            app_id,
            stage: "done".to_string(),
            percent: Some(100),
            downloaded_bytes: None,
            total_bytes: None,
            message: None,
        },
    );

    Ok(updated)
}

pub fn launch_app(app_id: String) -> Result<(), String> {
    let entry = find_manifest_entry(&app_id)?;

    if let (Some(flatpak_bin), Some(ref flatpak_ref)) =
        (find_in_path("flatpak"), &entry.flatpak_ref)
    {
        if std::process::Command::new(&flatpak_bin)
            .args(["info", flatpak_ref])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            std::process::Command::new(flatpak_bin)
                .args(["run", flatpak_ref])
                .spawn()
                .map_err(|e| format!("Failed to launch {} via flatpak: {e}", entry.name))?;
            return Ok(());
        }
    }

    if let (Some(gtk_launch), Some(ref desktop_id)) =
        (find_in_path("gtk-launch"), &entry.desktop_id)
    {
        std::process::Command::new(gtk_launch)
            .arg(desktop_id)
            .spawn()
            .map_err(|e| format!("Failed to launch {} via gtk-launch: {e}", entry.name))?;
        return Ok(());
    }

    if let Some(ref binary) = entry.binary {
        if let Some(bin_path) = find_in_path(binary) {
            std::process::Command::new(bin_path)
                .spawn()
                .map_err(|e| format!("Failed to launch {}: {e}", entry.name))?;
            return Ok(());
        }
    }

    Err(format!(
        "No runnable Flatpak ref, desktop entry, or binary found for {}",
        entry.name
    ))
}

pub fn open_external_url(url: String) -> Result<(), String> {
    std::process::Command::new("xdg-open")
        .arg(&url)
        .spawn()
        .map_err(|e| format!("Failed to open URL via xdg-open: {e}"))?;
    Ok(())
}

pub fn init_glass_effect(_window: &WebviewWindow) {
    // On KDE Plasma 6 Wayland, KWin handles frosted-glass blur via the packaged
    // com.angelvear.nothing-suite-installer.kwinrule and transparent WebView window.
}

// ============================================================================
// Plasma 6 QML Plasmoid Management
// ============================================================================

fn plasma_appletsrc_path() -> Option<PathBuf> {
    if let Ok(xdg_cfg) = std::env::var("XDG_CONFIG_HOME") {
        let trimmed = xdg_cfg.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed).join("plasma-org.kde.plasma.desktop-appletsrc"));
        }
    }
    let home = std::env::var("HOME").ok()?;
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("plasma-org.kde.plasma.desktop-appletsrc"),
    )
}

fn is_plasmoid_installed(plugin_id: &str) -> bool {
    let mut search_dirs: Vec<PathBuf> = Vec::new();
    let mut added_user_dir = false;
    if let Ok(xdg_data) = std::env::var("XDG_DATA_HOME") {
        let trimmed = xdg_data.trim();
        if !trimmed.is_empty() {
            search_dirs.push(PathBuf::from(trimmed).join("plasma/plasmoids"));
            added_user_dir = true;
        }
    }
    if !added_user_dir {
        if let Ok(home) = std::env::var("HOME") {
            search_dirs.push(PathBuf::from(home).join(".local/share/plasma/plasmoids"));
        }
    }
    search_dirs.push(PathBuf::from("/usr/share/plasma/plasmoids"));
    search_dirs.push(PathBuf::from("/usr/local/share/plasma/plasmoids"));

    search_dirs
        .iter()
        .any(|dir| Path::new(dir).join(plugin_id).is_dir())
}

fn find_plasmoid_def(plasmoid_id: &str) -> Result<&'static PlasmoidDef, String> {
    PLASMOID_DEFS
        .iter()
        .find(|p| p.id == plasmoid_id || p.plugin_id == plasmoid_id)
        .ok_or_else(|| format!("Unknown Plasma 6 plasmoid id: {plasmoid_id}"))
}

fn build_plasmoid_status(def: &PlasmoidDef, appletsrc_content: &str) -> PlasmoidStatus {
    let installed = is_plasmoid_installed(def.plugin_id);
    let active_match = parse_plasma_appletsrc(appletsrc_content, def.plugin_id);
    let (enabled, containment_id, applet_id) = match active_match {
        Some((cid, aid)) => (true, Some(cid), Some(aid)),
        None => (false, None, None),
    };

    PlasmoidStatus {
        id: def.id.to_string(),
        plugin_id: def.plugin_id.to_string(),
        name: def.name.to_string(),
        description: def.description.to_string(),
        installed,
        enabled,
        containment_id,
        applet_id,
        message: None,
    }
}

pub async fn get_plasmoids_status() -> Result<Vec<PlasmoidStatus>, String> {
    let content = plasma_appletsrc_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();

    Ok(PLASMOID_DEFS
        .iter()
        .map(|def| build_plasmoid_status(def, &content))
        .collect())
}

async fn run_plasmashell_script(script: &str) -> Result<(), String> {
    for qdbus_bin in ["qdbus6", "qdbus-qt6", "qdbus"] {
        if let Some(path) = find_in_path(qdbus_bin) {
            let out = Command::new(path)
                .args([
                    "org.kde.plasmashell",
                    "/PlasmaShell",
                    "org.kde.PlasmaShell.evaluateScript",
                    script,
                ])
                .output()
                .await
                .map_err(|e| format!("Failed to execute {qdbus_bin}: {e}"))?;
            if out.status.success() {
                return Ok(());
            }
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(format!("{qdbus_bin} PlasmaShell D-Bus error: {err}"));
        }
    }

    if let Some(dbus_send) = find_in_path("dbus-send") {
        let arg = format!("string:{script}");
        let out = Command::new(dbus_send)
            .args([
                "--session",
                "--type=method_call",
                "--print-reply",
                "--dest=org.kde.plasmashell",
                "/PlasmaShell",
                "org.kde.PlasmaShell.evaluateScript",
                &arg,
            ])
            .output()
            .await
            .map_err(|e| format!("Failed to execute dbus-send: {e}"))?;
        if out.status.success() {
            return Ok(());
        }
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!("dbus-send PlasmaShell D-Bus error: {err}"));
    }

    Err("No Plasma 6 D-Bus client (qdbus6, qdbus-qt6, qdbus, or dbus-send) found in PATH".to_string())
}

pub async fn toggle_plasmoid(plasmoid_id: String, enabled: bool) -> Result<PlasmoidStatus, String> {
    let def = find_plasmoid_def(&plasmoid_id)?;
    let plugin = def.plugin_id;

    let script = if enabled {
        format!(
            r#"var plugin = "{plugin}";
var exists = false;
var allDesktops = desktops();
for (var i = 0; i < allDesktops.length; i++) {{
  var ws = allDesktops[i].widgets(plugin);
  if (ws && ws.length > 0) {{ exists = true; break; }}
}}
if (!exists) {{
  var allPanels = panels();
  for (var j = 0; j < allPanels.length; j++) {{
    var pws = allPanels[j].widgets(plugin);
    if (pws && pws.length > 0) {{ exists = true; break; }}
  }}
}}
if (!exists && allDesktops.length > 0) {{
  allDesktops[0].addWidget(plugin);
}}"#
        )
    } else {
        format!(
            r#"var plugin = "{plugin}";
var allDesktops = desktops();
for (var i = 0; i < allDesktops.length; i++) {{
  var ws = allDesktops[i].widgets(plugin);
  for (var k = 0; k < ws.length; k++) {{ ws[k].remove(); }}
}}
var allPanels = panels();
for (var j = 0; j < allPanels.length; j++) {{
  var pws = allPanels[j].widgets(plugin);
  for (var m = 0; m < pws.length; m++) {{ pws[m].remove(); }}
}}"#
        )
    };

    run_plasmashell_script(&script).await?;
    tokio::time::sleep(Duration::from_millis(250)).await;

    let content = plasma_appletsrc_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    let mut status = build_plasmoid_status(def, &content);
    status.enabled = enabled;
    status.message = Some(if enabled {
        format!("{} enabled in Plasma 6", def.name)
    } else {
        format!("{} disabled in Plasma 6", def.name)
    });
    Ok(status)
}

// ============================================================================
// Fedora Atomic bootc Status
// ============================================================================

pub async fn get_bootc_status() -> Result<BootcStatus, String> {
    let Some(bootc_bin) = find_in_path("bootc") else {
        return Ok(BootcStatus::unavailable(
            "bootc binary not found in PATH",
        ));
    };

    let output = match Command::new(bootc_bin)
        .args(["status", "--json"])
        .output()
        .await
    {
        Ok(out) => out,
        Err(e) => {
            return Ok(BootcStatus::unavailable(format!(
                "Failed to execute bootc: {e}"
            )));
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let reason = if stderr.is_empty() {
            format!("bootc exited with code {}", output.status.code().unwrap_or(-1))
        } else {
            stderr
        };
        return Ok(BootcStatus::unavailable(reason));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    match parse_bootc_status_json(&stdout) {
        Ok(status) => Ok(status),
        Err(err) => Ok(BootcStatus::unavailable(err)),
    }
}

// ============================================================================
// Orca Linux Integration
// ============================================================================

pub async fn get_orca_status() -> Result<OrcaStatus, String> {
    let binary_path = find_in_path("orca").map(|p| p.to_string_lossy().to_string());

    let (service_state, service_active, error) = if let Some(systemctl) = find_in_path("systemctl")
    {
        match Command::new(systemctl)
            .args(["--user", "is-active", "orca.service"])
            .output()
            .await
        {
            Ok(out) => {
                let state = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let state = if state.is_empty() {
                    "inactive".to_string()
                } else {
                    state
                };
                let active = out.status.success() && state == "active";
                (state, active, None)
            }
            Err(e) => (
                "unavailable".to_string(),
                false,
                Some(format!("systemctl error: {e}")),
            ),
        }
    } else {
        (
            "unavailable".to_string(),
            false,
            Some("systemctl not found in PATH".to_string()),
        )
    };

    let available = binary_path.is_some() || service_active;

    Ok(OrcaStatus {
        available,
        binary_path,
        service_state,
        service_active,
        error,
    })
}

pub fn launch_orca() -> Result<(), String> {
    if let Some(orca_bin) = find_in_path("orca") {
        std::process::Command::new(orca_bin)
            .spawn()
            .map_err(|e| format!("Failed to launch orca: {e}"))?;
        return Ok(());
    }

    std::process::Command::new("xdg-open")
        .arg("orca://")
        .spawn()
        .map_err(|e| format!("Failed to launch Orca via xdg-open orca://: {e}"))?;
    Ok(())
}
