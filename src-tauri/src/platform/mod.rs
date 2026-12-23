use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, WebviewWindow};

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
mod linux;

#[derive(Debug, Clone)]
pub struct SuiteAppDef {
    pub id: &'static str,
    pub name: &'static str,
    pub repo: &'static str,
    pub product_names: &'static [&'static str],
    pub exe_hints: &'static [&'static str],
    pub category: &'static str,
}

pub const SUITE_APPS: &[SuiteAppDef] = &[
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

#[derive(Debug, Clone)]
pub struct PlasmoidDef {
    pub id: &'static str,
    pub plugin_id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const PLASMOID_DEFS: &[PlasmoidDef] = &[
    PlasmoidDef {
        id: "dotnotch",
        plugin_id: "com.angelvear.dotnotch",
        name: "DotNotch",
        description: "Interactive top-edge dynamic notch plasmoid for KDE Plasma 6",
    },
    PlasmoidDef {
        id: "widwatch",
        plugin_id: "com.angelvear.widwatch",
        name: "WidWatch",
        description: "Dot Matrix desktop clock & Pomodoro plasmoid for KDE Plasma 6",
    },
    PlasmoidDef {
        id: "newsroom",
        plugin_id: "com.angelvear.newsroom",
        name: "Nothing Newsroom",
        description: "Nothing Community Newsroom headlines plasmoid for KDE Plasma 6",
    },
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlatformInfo {
    pub os: String,
    pub arch: String,
    pub is_linux_hub: bool,
    pub desktop_env: Option<String>,
    pub session_type: Option<String>,
    pub supports_silent_install: bool,
    pub package_backend: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InstalledInfo {
    pub installed: bool,
    pub version: Option<String>,
    pub install_location: Option<String>,
    pub executable_path: Option<String>,
    pub uninstall_string: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub app_id: String,
    pub stage: String,
    pub percent: Option<u8>,
    pub downloaded_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlasmoidStatus {
    pub id: String,
    pub plugin_id: String,
    pub name: String,
    pub description: String,
    pub installed: bool,
    pub enabled: bool,
    pub containment_id: Option<String>,
    pub applet_id: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BootcStatus {
    pub available: bool,
    pub booted_image: Option<String>,
    pub booted_tag: Option<String>,
    pub booted_digest: Option<String>,
    pub booted_version: Option<String>,
    pub staged_update: bool,
    pub staged_image: Option<String>,
    pub staged_digest: Option<String>,
    pub rollback_available: bool,
    pub rollback_image: Option<String>,
    pub error: Option<String>,
}

impl BootcStatus {
    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self {
            available: false,
            booted_image: None,
            booted_tag: None,
            booted_digest: None,
            booted_version: None,
            staged_update: false,
            staged_image: None,
            staged_digest: None,
            rollback_available: false,
            rollback_image: None,
            error: Some(reason.into()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OrcaStatus {
    pub available: bool,
    pub binary_path: Option<String>,
    pub service_state: String,
    pub service_active: bool,
    pub error: Option<String>,
}

// ============================================================================
// Shared Version & Progress Helpers
// ============================================================================

pub fn find_app_def(app_id: &str) -> Result<&'static SuiteAppDef, String> {
    SUITE_APPS
        .iter()
        .find(|a| a.id == app_id)
        .ok_or_else(|| format!("Unknown app id: {app_id}"))
}

pub fn normalize_version(v: &str) -> String {
    v.trim().trim_start_matches(['v', 'V']).to_string()
}

pub fn parse_semver_parts(v: &str) -> Vec<u64> {
    normalize_version(v)
        .split(['.', '-', '+'])
        .take(3)
        .filter_map(|p| p.parse::<u64>().ok())
        .collect()
}

pub fn is_newer_version(installed: &str, latest: &str) -> bool {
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

pub fn emit_progress(app: &AppHandle, event: ProgressEvent) {
    let _ = app.emit("app-progress", event);
}

// ============================================================================
// Cross-Platform Linux Manifest, Flatpak, os-suite, bootc & Plasma Parsers
// (Compiled on ALL targets so unit tests run identically on Windows and Linux)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LinuxAppManifestEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub repo: String,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default, alias = "flatpakRef", alias = "flatpak")]
    pub flatpak_ref: Option<String>,
    #[serde(default, alias = "flatpakRemote", alias = "remote")]
    pub flatpak_remote: Option<String>,
    #[serde(default, alias = "rpmPackage", alias = "rpm")]
    pub rpm_package: Option<String>,
    #[serde(default, alias = "desktopId")]
    pub desktop_id: Option<String>,
    #[serde(default, alias = "exec")]
    pub binary: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
}

fn default_category() -> String {
    "utility".to_string()
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum AppsManifestDoc {
    Wrapped { apps: Vec<LinuxAppManifestEntry> },
    List(Vec<LinuxAppManifestEntry>),
}

pub fn parse_apps_yaml(raw: &str) -> Result<Vec<LinuxAppManifestEntry>, String> {
    let doc: AppsManifestDoc =
        serde_yaml::from_str(raw).map_err(|e| format!("Failed to parse apps.yaml: {e}"))?;
    let entries = match doc {
        AppsManifestDoc::Wrapped { apps } => apps,
        AppsManifestDoc::List(apps) => apps,
    };
    Ok(entries)
}

pub fn default_linux_manifest() -> Vec<LinuxAppManifestEntry> {
    vec![
        LinuxAppManifestEntry {
            id: "widwatch".to_string(),
            name: "WidWatch".to_string(),
            repo: "angelvear/Widwatch".to_string(),
            category: "widget".to_string(),
            flatpak_ref: Some("com.angelvear.WidWatch".to_string()),
            flatpak_remote: Some("flathub".to_string()),
            rpm_package: Some("nothing-widwatch".to_string()),
            desktop_id: Some("com.angelvear.WidWatch.desktop".to_string()),
            binary: Some("widwatch".to_string()),
            version: None,
        },
        LinuxAppManifestEntry {
            id: "dotnotch".to_string(),
            name: "DotNotch".to_string(),
            repo: "angelvear/nothingNotch".to_string(),
            category: "utility".to_string(),
            flatpak_ref: Some("com.angelvear.DotNotch".to_string()),
            flatpak_remote: Some("flathub".to_string()),
            rpm_package: Some("nothing-dotnotch".to_string()),
            desktop_id: Some("com.angelvear.DotNotch.desktop".to_string()),
            binary: Some("dotnotch".to_string()),
            version: None,
        },
        LinuxAppManifestEntry {
            id: "notes50".to_string(),
            name: "Notes 5.0".to_string(),
            repo: "angelvear/Notes5.0".to_string(),
            category: "productivity".to_string(),
            flatpak_ref: Some("com.angelvear.Notes50".to_string()),
            flatpak_remote: Some("flathub".to_string()),
            rpm_package: Some("nothing-notes".to_string()),
            desktop_id: Some("com.angelvear.Notes50.desktop".to_string()),
            binary: Some("nothing-notes".to_string()),
            version: None,
        },
        LinuxAppManifestEntry {
            id: "newsroom".to_string(),
            name: "Nothing Newsroom".to_string(),
            repo: "angelvear/Nothing-newsroom".to_string(),
            category: "widget".to_string(),
            flatpak_ref: Some("com.angelvear.NothingNewsroom".to_string()),
            flatpak_remote: Some("flathub".to_string()),
            rpm_package: Some("nothing-newsroom".to_string()),
            desktop_id: Some("com.angelvear.NothingNewsroom.desktop".to_string()),
            binary: Some("nothing-newsroom".to_string()),
            version: None,
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatpakAppEntry {
    pub application: String,
    pub version: Option<String>,
}

pub fn parse_flatpak_list(output: &str) -> Vec<FlatpakAppEntry> {
    let mut entries = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (app_col, ver_col) = if let Some((a, v)) = trimmed.split_once('\t') {
            (a.trim(), Some(v.trim()))
        } else {
            let mut parts = trimmed.split_whitespace();
            let a = parts.next().unwrap_or("");
            let v = parts.next();
            (a, v)
        };
        if app_col.is_empty() {
            continue;
        }
        let version = ver_col
            .map(normalize_version)
            .filter(|v| !v.is_empty());
        entries.push(FlatpakAppEntry {
            application: app_col.to_string(),
            version,
        });
    }
    entries
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct OsSuiteAppStatus {
    pub id: String,
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default, alias = "latestVersion")]
    pub latest_version: Option<String>,
    #[serde(default, alias = "updateAvailable")]
    pub update_available: Option<bool>,
    #[serde(default, alias = "installLocation")]
    pub install_location: Option<String>,
    #[serde(default, alias = "executablePath", alias = "executable")]
    pub executable_path: Option<String>,
    #[serde(default, alias = "backend")]
    pub source: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum OsSuiteStatusDoc {
    Wrapped { apps: Vec<OsSuiteAppStatus> },
    List(Vec<OsSuiteAppStatus>),
}

pub fn parse_os_suite_status(raw: &str) -> Result<Vec<OsSuiteAppStatus>, String> {
    let doc: OsSuiteStatusDoc = serde_json::from_str(raw)
        .map_err(|e| format!("Failed to parse os-suite status JSON: {e}"))?;
    Ok(match doc {
        OsSuiteStatusDoc::Wrapped { apps } => apps,
        OsSuiteStatusDoc::List(apps) => apps,
    })
}

pub fn extract_image_tag(image_ref: &str) -> Option<String> {
    let trimmed = image_ref.trim();
    if trimmed.is_empty() {
        return None;
    }
    // Strip digest suffix if present (e.g. repo:tag@sha256:...)
    let without_digest = trimmed.split('@').next().unwrap_or(trimmed);
    let last_segment = without_digest.rsplit('/').next().unwrap_or(without_digest);
    if let Some((_, tag)) = last_segment.split_once(':') {
        let tag = tag.trim();
        if !tag.is_empty() {
            return Some(tag.to_string());
        }
    }
    None
}

fn extract_deployment_fields(
    deployment: Option<&serde_json::Value>,
) -> (Option<String>, Option<String>, Option<String>) {
    let Some(dep) = deployment else {
        return (None, None, None);
    };
    if dep.is_null() {
        return (None, None, None);
    }

    let image_obj = dep.get("image");
    let image_ref = image_obj
        .and_then(|img| {
            img.get("image")
                .and_then(|inner| inner.get("image").and_then(|s| s.as_str()).or_else(|| inner.as_str()))
                .or_else(|| img.as_str())
        })
        .or_else(|| dep.get("imageRef").and_then(|s| s.as_str()))
        .map(|s| s.to_string());

    let digest = image_obj
        .and_then(|img| {
            img.get("imageDigest")
                .or_else(|| img.get("digest"))
                .and_then(|s| s.as_str())
        })
        .or_else(|| dep.get("imageDigest").and_then(|s| s.as_str()))
        .map(|s| s.to_string());

    let version = image_obj
        .and_then(|img| img.get("version").and_then(|s| s.as_str()))
        .or_else(|| dep.get("version").and_then(|s| s.as_str()))
        .map(|s| s.to_string());

    (image_ref, digest, version)
}

pub fn parse_bootc_status_json(raw: &str) -> Result<BootcStatus, String> {
    let root: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("Failed to parse bootc JSON: {e}"))?;

    let status = root.get("status").unwrap_or(&root);
    let (booted_image, booted_digest, booted_version) =
        extract_deployment_fields(status.get("booted"));
    let (staged_image, staged_digest, _) = extract_deployment_fields(status.get("staged"));
    let (rollback_image, _, _) = extract_deployment_fields(status.get("rollback"));

    let booted_tag = booted_image
        .as_deref()
        .and_then(extract_image_tag);

    let staged_update = status
        .get("staged")
        .map(|v| !v.is_null())
        .unwrap_or(false)
        && (staged_image.is_some() || staged_digest.is_some());

    let rollback_available = status
        .get("rollback")
        .map(|v| !v.is_null())
        .unwrap_or(false)
        && rollback_image.is_some();

    Ok(BootcStatus {
        available: true,
        booted_image,
        booted_tag,
        booted_digest,
        booted_version,
        staged_update,
        staged_image,
        staged_digest,
        rollback_available,
        rollback_image,
        error: None,
    })
}

/// Parse Plasma 6 `plasma-org.kde.plasma.desktop-appletsrc` INI text and return
/// `(containment_id, applet_id)` if `plugin_id` is configured on any containment.
pub fn parse_plasma_appletsrc(content: &str, plugin_id: &str) -> Option<(String, String)> {
    let mut current_containment: Option<String> = None;
    let mut current_applet: Option<String> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current_containment = None;
            current_applet = None;
            // Match exact section header: [Containments][<cid>][Applets][<aid>]
            let segments: Vec<&str> = line
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split("][")
                .collect();
            if segments.len() == 4 && segments[0] == "Containments" && segments[2] == "Applets" {
                current_containment = Some(segments[1].to_string());
                current_applet = Some(segments[3].to_string());
            }
            continue;
        }
        if let (Some(cid), Some(aid)) = (&current_containment, &current_applet) {
            if let Some((key, val)) = line.split_once('=') {
                if key.trim() == "plugin" && val.trim() == plugin_id {
                    return Some((cid.clone(), aid.clone()));
                }
            }
        }
    }
    None
}

/// Extract a percentage (0..=100) from CLI progress output such as Flatpak or os-suite.
pub fn parse_progress_percent(line: &str) -> Option<u8> {
    let bytes = line.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'%' && idx > 0 {
            let mut start = idx;
            while start > 0 && bytes[start - 1].is_ascii_digit() {
                start -= 1;
            }
            if start < idx {
                if let Ok(num) = line[start..idx].parse::<u8>() {
                    if num <= 100 {
                        return Some(num);
                    }
                }
            }
        }
    }
    None
}

// ============================================================================
// Platform Dispatch
// ============================================================================

pub fn get_platform_info() -> PlatformInfo {
    #[cfg(target_os = "windows")]
    {
        windows::get_platform_info()
    }
    #[cfg(target_os = "linux")]
    {
        linux::get_platform_info()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        PlatformInfo {
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            is_linux_hub: false,
            desktop_env: None,
            session_type: None,
            supports_silent_install: false,
            package_backend: "unsupported".to_string(),
        }
    }
}

pub async fn get_suite_status() -> Result<Vec<AppStatus>, String> {
    #[cfg(target_os = "windows")]
    {
        windows::get_suite_status().await
    }
    #[cfg(target_os = "linux")]
    {
        linux::get_suite_status().await
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Ok(Vec::new())
    }
}

pub async fn install_app(
    app: AppHandle,
    app_id: String,
    download_url: String,
    asset_name: String,
    installer_type: String,
    silent: bool,
) -> Result<InstalledInfo, String> {
    #[cfg(target_os = "windows")]
    {
        windows::install_app(app, app_id, download_url, asset_name, installer_type, silent).await
    }
    #[cfg(target_os = "linux")]
    {
        linux::install_app(app, app_id, download_url, asset_name, installer_type, silent).await
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = (app, app_id, download_url, asset_name, installer_type, silent);
        Err("App installation is not supported on this platform".to_string())
    }
}

pub async fn uninstall_app(
    app: AppHandle,
    app_id: String,
    silent: bool,
) -> Result<InstalledInfo, String> {
    #[cfg(target_os = "windows")]
    {
        windows::uninstall_app(app, app_id, silent).await
    }
    #[cfg(target_os = "linux")]
    {
        linux::uninstall_app(app, app_id, silent).await
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = (app, app_id, silent);
        Err("App uninstallation is not supported on this platform".to_string())
    }
}

pub fn launch_app(app_id: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        windows::launch_app(app_id)
    }
    #[cfg(target_os = "linux")]
    {
        linux::launch_app(app_id)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = app_id;
        Err("Launching apps is not supported on this platform".to_string())
    }
}

pub fn open_external_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Invalid URL scheme".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        windows::open_external_url(url)
    }
    #[cfg(target_os = "linux")]
    {
        linux::open_external_url(url)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = url;
        Ok(())
    }
}

pub fn init_glass_effect(window: &WebviewWindow) {
    #[cfg(target_os = "windows")]
    {
        windows::init_glass_effect(window);
    }
    #[cfg(target_os = "linux")]
    {
        linux::init_glass_effect(window);
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = window;
    }
}

// ============================================================================
// Linux Nothing Suite Hub Commands (Native on Linux, Graceful Stubs Elsewhere)
// ============================================================================

#[cfg(target_os = "linux")]
pub async fn get_plasmoids_status() -> Result<Vec<PlasmoidStatus>, String> {
    linux::get_plasmoids_status().await
}

#[cfg(not(target_os = "linux"))]
pub async fn get_plasmoids_status() -> Result<Vec<PlasmoidStatus>, String> {
    Ok(Vec::new())
}

#[cfg(target_os = "linux")]
pub async fn toggle_plasmoid(plasmoid_id: String, enabled: bool) -> Result<PlasmoidStatus, String> {
    linux::toggle_plasmoid(plasmoid_id, enabled).await
}

#[cfg(not(target_os = "linux"))]
pub async fn toggle_plasmoid(plasmoid_id: String, _enabled: bool) -> Result<PlasmoidStatus, String> {
    Err(format!(
        "Plasma 6 plasmoid toggles are only available on Linux (requested: {plasmoid_id})"
    ))
}

#[cfg(target_os = "linux")]
pub async fn get_bootc_status() -> Result<BootcStatus, String> {
    linux::get_bootc_status().await
}

#[cfg(not(target_os = "linux"))]
pub async fn get_bootc_status() -> Result<BootcStatus, String> {
    Ok(BootcStatus::unavailable(
        "bootc status is only available on Linux",
    ))
}

#[cfg(target_os = "linux")]
pub async fn get_orca_status() -> Result<OrcaStatus, String> {
    linux::get_orca_status().await
}

#[cfg(not(target_os = "linux"))]
pub async fn get_orca_status() -> Result<OrcaStatus, String> {
    Ok(OrcaStatus {
        available: false,
        binary_path: None,
        service_state: "unavailable".to_string(),
        service_active: false,
        error: Some("Orca Linux Hub integration is only available on Linux".to_string()),
    })
}

#[cfg(target_os = "linux")]
pub fn launch_orca() -> Result<(), String> {
    linux::launch_orca()
}

#[cfg(not(target_os = "linux"))]
pub fn launch_orca() -> Result<(), String> {
    Err("Orca Linux launcher is only available on Linux".to_string())
}

// ============================================================================
// Cross-Platform Unit Tests (run on both Windows and Linux)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_apps_yaml_wrapped_mapping() {
        let yaml = r#"
apps:
  - id: notes50
    name: Notes 5.0
    repo: angelvear/Notes5.0
    category: productivity
    flatpak_ref: com.angelvear.Notes50
    flatpak_remote: flathub
    rpm_package: nothing-notes
    desktop_id: com.angelvear.Notes50.desktop
    binary: nothing-notes
    version: "1.4.2"
  - id: widwatch
    name: WidWatch
    repo: angelvear/Widwatch
    category: widget
    flatpakRef: com.angelvear.WidWatch
    desktopId: com.angelvear.WidWatch.desktop
"#;
        let parsed = parse_apps_yaml(yaml).expect("should parse wrapped apps.yaml");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].id, "notes50");
        assert_eq!(parsed[0].flatpak_ref.as_deref(), Some("com.angelvear.Notes50"));
        assert_eq!(parsed[0].flatpak_remote.as_deref(), Some("flathub"));
        assert_eq!(parsed[0].rpm_package.as_deref(), Some("nothing-notes"));
        assert_eq!(parsed[0].version.as_deref(), Some("1.4.2"));
        assert_eq!(parsed[1].id, "widwatch");
        assert_eq!(parsed[1].flatpak_ref.as_deref(), Some("com.angelvear.WidWatch"));
        assert_eq!(
            parsed[1].desktop_id.as_deref(),
            Some("com.angelvear.WidWatch.desktop")
        );
    }

    #[test]
    fn test_parse_apps_yaml_top_level_list_and_invalid() {
        let yaml = r#"
- id: dotnotch
  name: DotNotch
  repo: angelvear/nothingNotch
  flatpak: com.angelvear.DotNotch
  exec: dotnotch
"#;
        let parsed = parse_apps_yaml(yaml).expect("should parse top-level list");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].category, "utility");
        assert_eq!(parsed[0].flatpak_ref.as_deref(), Some("com.angelvear.DotNotch"));
        assert_eq!(parsed[0].binary.as_deref(), Some("dotnotch"));

        let invalid = "apps: [unterminated";
        assert!(parse_apps_yaml(invalid).is_err());
    }

    #[test]
    fn test_parse_flatpak_list_output() {
        let output = "\
com.angelvear.Notes50\t1.3.0
com.angelvear.WidWatch\tv0.9.1
com.spotify.Client\t
org.mozilla.firefox 132.0.1

";
        let entries = parse_flatpak_list(output);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].application, "com.angelvear.Notes50");
        assert_eq!(entries[0].version.as_deref(), Some("1.3.0"));
        assert_eq!(entries[1].application, "com.angelvear.WidWatch");
        assert_eq!(entries[1].version.as_deref(), Some("0.9.1"));
        assert_eq!(entries[2].application, "com.spotify.Client");
        assert_eq!(entries[2].version, None);
        assert_eq!(entries[3].application, "org.mozilla.firefox");
        assert_eq!(entries[3].version.as_deref(), Some("132.0.1"));
    }

    #[test]
    fn test_parse_os_suite_status_variants() {
        let wrapped = r#"{
            "apps": [
                {
                    "id": "notes50",
                    "installed": true,
                    "version": "1.2.0",
                    "latest_version": "1.3.0",
                    "update_available": true,
                    "executable_path": "/usr/bin/nothing-notes"
                }
            ]
        }"#;
        let list = parse_os_suite_status(wrapped).expect("wrapped os-suite JSON should parse");
        assert_eq!(list.len(), 1);
        assert!(list[0].installed);
        assert_eq!(list[0].version.as_deref(), Some("1.2.0"));
        assert_eq!(list[0].latest_version.as_deref(), Some("1.3.0"));
        assert_eq!(list[0].update_available, Some(true));

        let bare = r#"[{"id":"dotnotch","installed":false,"latestVersion":"2.0.0"}]"#;
        let list2 = parse_os_suite_status(bare).expect("array os-suite JSON should parse");
        assert_eq!(list2.len(), 1);
        assert!(!list2[0].installed);
        assert_eq!(list2[0].latest_version.as_deref(), Some("2.0.0"));
    }

    #[test]
    fn test_parse_bootc_status_json_full() {
        let json = r#"{
            "apiVersion": "org.containers.bootc/v1alpha1",
            "kind": "BootcHost",
            "status": {
                "staged": {
                    "image": {
                        "image": {
                            "image": "ghcr.io/angelvear/nothing-ai-os:latest",
                            "transport": "registry"
                        },
                        "version": "42.20261224.0",
                        "imageDigest": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                    }
                },
                "booted": {
                    "image": {
                        "image": {
                            "image": "registry.local:5000/angelvear/nothing-ai-os:stable",
                            "transport": "registry"
                        },
                        "version": "42.20261220.0",
                        "imageDigest": "sha256:0123456789abcdef0123456789abcdef"
                    }
                },
                "rollback": {
                    "image": {
                        "image": {
                            "image": "ghcr.io/angelvear/nothing-ai-os:prev",
                            "transport": "registry"
                        },
                        "imageDigest": "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
                    }
                }
            }
        }"#;

        let parsed = parse_bootc_status_json(json).expect("bootc JSON should parse");
        assert!(parsed.available);
        assert_eq!(
            parsed.booted_image.as_deref(),
            Some("registry.local:5000/angelvear/nothing-ai-os:stable")
        );
        assert_eq!(parsed.booted_tag.as_deref(), Some("stable"));
        assert_eq!(
            parsed.booted_digest.as_deref(),
            Some("sha256:0123456789abcdef0123456789abcdef")
        );
        assert_eq!(parsed.booted_version.as_deref(), Some("42.20261220.0"));
        assert!(parsed.staged_update);
        assert_eq!(
            parsed.staged_image.as_deref(),
            Some("ghcr.io/angelvear/nothing-ai-os:latest")
        );
        assert!(parsed.rollback_available);
        assert_eq!(
            parsed.rollback_image.as_deref(),
            Some("ghcr.io/angelvear/nothing-ai-os:prev")
        );
    }

    #[test]
    fn test_parse_bootc_status_json_minimal_and_invalid() {
        let json = r#"{
            "status": {
                "staged": null,
                "booted": {
                    "image": {
                        "image": {
                            "image": "ghcr.io/angelvear/nothing-ai-os:42"
                        },
                        "imageDigest": "sha256:123456"
                    }
                },
                "rollback": null
            }
        }"#;
        let parsed = parse_bootc_status_json(json).expect("minimal bootc JSON should parse");
        assert!(parsed.available);
        assert_eq!(parsed.booted_tag.as_deref(), Some("42"));
        assert!(!parsed.staged_update);
        assert!(!parsed.rollback_available);

        assert!(parse_bootc_status_json("not valid json").is_err());
    }

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("1.0.0", "1.0.1"));
        assert!(is_newer_version("v1.0.0", "V1.2.0"));
        assert!(is_newer_version("1.9.9", "2.0.0"));
        assert!(is_newer_version("1.0", "1.0.1"));
        assert!(!is_newer_version("1.2.0", "1.2.0"));
        assert!(!is_newer_version("2.0.0", "1.9.9"));
        assert!(!is_newer_version("1.2.0-beta.1", "1.2.0"));
        assert!(is_newer_version("nightly-20260101", "nightly-20260201"));
        assert!(!is_newer_version("nightly-20260101", "nightly-20260101"));
    }

    #[test]
    fn test_parse_plasma_appletsrc() {
        let ini = r#"
[Containments][1]
activityId=abc
plugin=org.kde.plasma.folder

[Containments][1][Applets][14]
immutability=1
plugin=com.angelvear.widwatch

[Containments][2][Applets][22]
immutability=1
plugin=com.angelvear.dotnotch
"#;
        assert_eq!(
            parse_plasma_appletsrc(ini, "com.angelvear.widwatch"),
            Some(("1".to_string(), "14".to_string()))
        );
        assert_eq!(
            parse_plasma_appletsrc(ini, "com.angelvear.dotnotch"),
            Some(("2".to_string(), "22".to_string()))
        );
        assert_eq!(parse_plasma_appletsrc(ini, "com.angelvear.newsroom"), None);
    }

    #[test]
    fn test_parse_progress_percent() {
        assert_eq!(parse_progress_percent("Installing com.angelvear.Notes50 45%"), Some(45));
        assert_eq!(parse_progress_percent("100% complete"), Some(100));
        assert_eq!(parse_progress_percent("Fetching metadata..."), None);
        assert_eq!(parse_progress_percent("Value 150% out of range"), None);
    }
}
