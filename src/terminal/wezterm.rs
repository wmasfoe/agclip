use std::{env, fs, path::PathBuf};

use crate::{errors::AgClipError, transport::strip_managed_block};

pub const MANAGED_START: &str = "-- BEGIN AGCLIP MANAGED BLOCK";
pub const MANAGED_END: &str = "-- END AGCLIP MANAGED BLOCK";

pub fn config_path() -> PathBuf {
    if let Ok(p) = env::var("AGCLIP_WEZTERM_CONFIG_PATH") {
        return PathBuf::from(p);
    }
    if let Ok(config_home) = env::var("XDG_CONFIG_HOME") {
        return PathBuf::from(config_home).join("wezterm").join("wezterm.lua");
    }
    let home = env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("wezterm")
        .join("wezterm.lua")
}

pub fn render(binary_path: &str) -> String {
    let escaped = if cfg!(windows) {
        binary_path.replace('\\', "\\\\")
    } else {
        binary_path.to_string()
    };
    include_str!("../../assets/wezterm/managed_block.lua").replace("__AGCLIP_BINARY__", &escaped)
}

pub fn install(binary_path: &str) -> Result<PathBuf, AgClipError> {
    let path = config_path();
    let original = if path.exists() {
        fs::read_to_string(&path).map_err(|source| AgClipError::ConfigIo {
            path: path.clone(),
            source,
        })?
    } else {
        "local wezterm = require 'wezterm'\nlocal config = wezterm.config_builder()\n\nreturn config\n"
            .to_string()
    };

    let cleaned = strip_managed_block(&original, MANAGED_START, MANAGED_END);
    let block = render(binary_path);

    let updated = if let Some(idx) = cleaned.rfind("return config") {
        let (before, after) = cleaned.split_at(idx);
        format!("{}\n{}\n\n{}", before.trim_end(), block, after)
    } else {
        format!("{}\n\n{}", cleaned.trim_end(), block)
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| AgClipError::ConfigIo {
            path: path.clone(),
            source,
        })?;
    }
    fs::write(&path, updated).map_err(|source| AgClipError::ConfigIo {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

pub fn uninstall() -> Result<Option<PathBuf>, AgClipError> {
    let path = config_path();
    if !path.exists() {
        return Ok(None);
    }
    let original = fs::read_to_string(&path).map_err(|source| AgClipError::ConfigIo {
        path: path.clone(),
        source,
    })?;
    let cleaned = strip_managed_block(&original, MANAGED_START, MANAGED_END);
    fs::write(&path, cleaned).map_err(|source| AgClipError::ConfigIo {
        path: path.clone(),
        source,
    })?;
    Ok(Some(path))
}
