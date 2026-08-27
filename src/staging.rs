use std::path::{Path, PathBuf};
use chrono::Utc;
use uuid::Uuid;

use crate::errors::AgClipError;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Profile {
    #[default]
    AtPath,     // e.g. @~/.cache/agy/attachments/2026-08-27/12-30-00-1234.png
    PlainPath,  // e.g. ~/.cache/agy/attachments/2026-08-27/12-30-00-1234.png
    QuotedPath, // e.g. "~/.cache/agy/attachments/2026-08-27/12-30-00-1234.png"
}

impl Profile {
    pub fn parse(s: &str) -> Result<Self, AgClipError> {
        match s.trim().to_lowercase().as_str() {
            "at-path" | "at" | "default" => Ok(Self::AtPath),
            "plain-path" | "plain" => Ok(Self::PlainPath),
            "quoted-path" | "quoted" => Ok(Self::QuotedPath),
            other => Err(AgClipError::InvalidProfile(other.to_string())),
        }
    }

    pub fn format_path(&self, path: &str) -> String {
        match self {
            Self::AtPath => format!("@{path}"),
            Self::PlainPath => path.to_string(),
            Self::QuotedPath => format!("\"{path}\""),
        }
    }
}

pub const DEFAULT_REMOTE_ROOT: &str = "~/.cache/agy/attachments";

pub fn generate_remote_filename(ext: &str) -> String {
    let now = Utc::now();
    let short_uuid = &Uuid::new_v4().to_string()[..8];
    let ext_clean = ext.trim_start_matches('.');
    format!(
        "{}-{}-{}.{}",
        now.format("%H-%M-%S"),
        now.timestamp_subsec_millis(),
        short_uuid,
        if ext_clean.is_empty() { "png" } else { ext_clean }
    )
}

pub fn generate_remote_path(remote_root: &str, ext: &str) -> String {
    let now = Utc::now();
    let date_str = now.format("%Y-%m-%d").to_string();
    let filename = generate_remote_filename(ext);
    let root_clean = remote_root.trim_end_matches('/');
    format!("{root_clean}/{date_str}/{filename}")
}

pub fn remote_directory_for(remote_path: &str) -> PathBuf {
    Path::new(remote_path)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_REMOTE_ROOT))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profile_formatting() {
        let path = "~/.cache/agy/attachments/2026-08-27/test.png";
        assert_eq!(Profile::AtPath.format_path(path), "@~/.cache/agy/attachments/2026-08-27/test.png");
        assert_eq!(Profile::PlainPath.format_path(path), "~/.cache/agy/attachments/2026-08-27/test.png");
        assert_eq!(Profile::QuotedPath.format_path(path), "\"~/.cache/agy/attachments/2026-08-27/test.png\"");
    }

    #[test]
    fn test_generate_remote_path() {
        let path = generate_remote_path(DEFAULT_REMOTE_ROOT, "png");
        assert!(path.starts_with("~/.cache/agy/attachments/"));
        assert!(path.ends_with(".png"));
    }
}
