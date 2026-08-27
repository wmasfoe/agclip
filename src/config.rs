use std::{
    collections::HashMap,
    env, fs,
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use crate::{errors::AgClipError, staging::DEFAULT_REMOTE_ROOT};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HostConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_true")]
    pub auto_trust_ssh_config: bool,
    #[serde(default = "default_max_image_mb")]
    pub max_image_mb: u64,
    #[serde(default = "default_ttl_days")]
    pub ttl_days: u64,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default = "default_remote_dir")]
    pub default_remote_dir: String,
    #[serde(default)]
    pub hosts: HashMap<String, HostConfig>,
}

fn default_true() -> bool {
    true
}

fn default_max_image_mb() -> u64 {
    25
}

fn default_ttl_days() -> u64 {
    7
}

fn default_profile() -> String {
    "at-path".to_string()
}

fn default_remote_dir() -> String {
    DEFAULT_REMOTE_ROOT.to_string()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            auto_trust_ssh_config: default_true(),
            max_image_mb: default_max_image_mb(),
            ttl_days: default_ttl_days(),
            profile: default_profile(),
            default_remote_dir: default_remote_dir(),
            hosts: HashMap::new(),
        }
    }
}

impl Config {
    pub fn config_path() -> PathBuf {
        if let Ok(p) = env::var("AGCLIP_CONFIG_PATH") {
            return PathBuf::from(p);
        }
        if let Ok(config_home) = env::var("XDG_CONFIG_HOME") {
            return PathBuf::from(config_home).join("agclip").join("config.toml");
        }
        let home = env::var("HOME")
            .or_else(|_| env::var("USERPROFILE"))
            .unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home)
            .join(".config")
            .join("agclip")
            .join("config.toml")
    }

    pub fn load() -> Result<Self, AgClipError> {
        let path = Self::config_path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = fs::read_to_string(&path).map_err(|source| AgClipError::ConfigIo {
            path: path.clone(),
            source,
        })?;
        toml::from_str(&content).map_err(|source| AgClipError::ConfigParse { path, source })
    }

    pub fn save(&self) -> Result<(), AgClipError> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| AgClipError::ConfigIo {
                path: path.clone(),
                source,
            })?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| AgClipError::General(format!("failed to serialize config: {e}")))?;
        fs::write(&path, content).map_err(|source| AgClipError::ConfigIo { path, source })
    }

    pub fn trust_host(&mut self, host: &str, remote_dir: Option<String>, profile: Option<String>) {
        self.hosts.insert(
            host.to_string(),
            HostConfig {
                remote_dir,
                profile,
            },
        );
    }

    pub fn is_host_trusted(&self, host: &str) -> bool {
        if self.auto_trust_ssh_config {
            return true;
        }
        self.hosts.contains_key(host)
    }

    pub fn remote_dir_for(&self, host: &str) -> String {
        self.hosts
            .get(host)
            .and_then(|h| h.remote_dir.clone())
            .unwrap_or_else(|| self.default_remote_dir.clone())
    }

    pub fn profile_for(&self, host: &str) -> String {
        self.hosts
            .get(host)
            .and_then(|h| h.profile.clone())
            .unwrap_or_else(|| self.profile.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_defaults() {
        let cfg = Config::default();
        assert!(cfg.auto_trust_ssh_config);
        assert_eq!(cfg.max_image_mb, 25);
        assert_eq!(cfg.ttl_days, 7);
        assert_eq!(cfg.default_remote_dir, "~/.cache/agy/attachments");
    }

    #[test]
    fn test_trust_host() {
        let mut cfg = Config::default();
        cfg.auto_trust_ssh_config = false;
        assert!(!cfg.is_host_trusted("devbox"));
        cfg.trust_host("devbox", Some("/tmp/uploads".to_string()), None);
        assert!(cfg.is_host_trusted("devbox"));
        assert_eq!(cfg.remote_dir_for("devbox"), "/tmp/uploads");
    }
}
