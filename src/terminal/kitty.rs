use std::{env, fs, path::PathBuf};

use crate::{errors::AgClipError, transport::strip_managed_block};

pub const MANAGED_START: &str = "# BEGIN AGCLIP MANAGED BLOCK";
pub const MANAGED_END: &str = "# END AGCLIP MANAGED BLOCK";

pub fn config_path() -> PathBuf {
    if let Ok(p) = env::var("AGCLIP_KITTY_CONFIG_PATH") {
        return PathBuf::from(p);
    }
    if let Ok(config_home) = env::var("XDG_CONFIG_HOME") {
        return PathBuf::from(config_home).join("kitty").join("kitty.conf");
    }
    let home = env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".config").join("kitty").join("kitty.conf")
}

pub fn kitten_path() -> PathBuf {
    config_path()
        .parent()
        .map(|p| p.join("agclip.py"))
        .unwrap_or_else(|| PathBuf::from("agclip.py"))
}

pub fn render_kitten(binary_path: &str) -> String {
    let escaped = if cfg!(windows) {
        binary_path.replace('\\', "\\\\")
    } else {
        binary_path.to_string()
    };
    include_str!("../../assets/kitty/agclip.py").replace("__AGCLIP_BINARY__", &escaped)
}

pub fn install(binary_path: &str) -> Result<(PathBuf, PathBuf), AgClipError> {
    let conf_path = config_path();
    let py_path = kitten_path();

    if let Some(parent) = conf_path.parent() {
        fs::create_dir_all(parent).map_err(|source| AgClipError::ConfigIo {
            path: conf_path.clone(),
            source,
        })?;
    }

    // Write python kitten
    let kitten_content = render_kitten(binary_path);
    fs::write(&py_path, kitten_content).map_err(|source| AgClipError::ConfigIo {
        path: py_path.clone(),
        source,
    })?;

    // Update kitty.conf
    let original = if conf_path.exists() {
        fs::read_to_string(&conf_path).map_err(|source| AgClipError::ConfigIo {
            path: conf_path.clone(),
            source,
        })?
    } else {
        String::new()
    };

    let cleaned = strip_managed_block(&original, MANAGED_START, MANAGED_END);
    let managed_conf = include_str!("../../assets/kitty/managed_block.conf");
    let updated = format!("{}\n\n{}", cleaned.trim_end(), managed_conf);

    fs::write(&conf_path, updated).map_err(|source| AgClipError::ConfigIo {
        path: conf_path.clone(),
        source,
    })?;

    Ok((conf_path, py_path))
}

pub fn uninstall() -> Result<Option<PathBuf>, AgClipError> {
    let conf_path = config_path();
    let py_path = kitten_path();

    if py_path.exists() {
        let _ = fs::remove_file(&py_path);
    }

    if !conf_path.exists() {
        return Ok(None);
    }

    let original = fs::read_to_string(&conf_path).map_err(|source| AgClipError::ConfigIo {
        path: conf_path.clone(),
        source,
    })?;
    let cleaned = strip_managed_block(&original, MANAGED_START, MANAGED_END);
    fs::write(&conf_path, cleaned).map_err(|source| AgClipError::ConfigIo {
        path: conf_path.clone(),
        source,
    })?;

    Ok(Some(conf_path))
}
