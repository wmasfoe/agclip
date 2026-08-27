use std::{env, fs, path::PathBuf};

use crate::errors::AgClipError;

pub fn config_path() -> PathBuf {
    if let Ok(p) = env::var("AGCLIP_GHOSTTY_CONFIG_PATH") {
        return PathBuf::from(p);
    }
    if let Ok(config_home) = env::var("XDG_CONFIG_HOME") {
        return PathBuf::from(config_home).join("ghostty").join("config");
    }
    let home = env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    
    // On macOS, Ghostty config can be in ~/.config/ghostty/config or ~/Library/Application Support/com.mitchellh.ghostty/config
    let standard_path = PathBuf::from(&home).join(".config").join("ghostty").join("config");
    if standard_path.exists() {
        return standard_path;
    }
    let mac_app_support = PathBuf::from(&home)
        .join("Library")
        .join("Application Support")
        .join("com.mitchellh.ghostty")
        .join("config");
    if mac_app_support.exists() {
        return mac_app_support;
    }
    standard_path
}

pub fn launchd_plist_path() -> PathBuf {
    let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join("Library")
        .join("LaunchAgents")
        .join("com.antigravity.agclip.plist")
}

pub fn render_launchd_plist(binary_path: &str) -> String {
    include_str!("../../assets/launchd/com.antigravity.agclip.plist")
        .replace("__AGCLIP_BINARY__", binary_path)
}

pub fn install_launchd_service(binary_path: &str) -> Result<PathBuf, AgClipError> {
    let plist_path = launchd_plist_path();
    if let Some(parent) = plist_path.parent() {
        fs::create_dir_all(parent).map_err(|source| AgClipError::ConfigIo {
            path: plist_path.clone(),
            source,
        })?;
    }
    let content = render_launchd_plist(binary_path);
    fs::write(&plist_path, content).map_err(|source| AgClipError::ConfigIo {
        path: plist_path.clone(),
        source,
    })?;

    // On macOS, load the launchd service
    if cfg!(target_os = "macos") {
        let _ = std::process::Command::new("launchctl")
            .arg("load")
            .arg("-w")
            .arg(&plist_path)
            .status();
    }

    Ok(plist_path)
}

pub fn uninstall_launchd_service() -> Result<Option<PathBuf>, AgClipError> {
    let plist_path = launchd_plist_path();
    if !plist_path.exists() {
        return Ok(None);
    }
    if cfg!(target_os = "macos") {
        let _ = std::process::Command::new("launchctl")
            .arg("unload")
            .arg(&plist_path)
            .status();
    }
    let _ = fs::remove_file(&plist_path);
    Ok(Some(plist_path))
}
