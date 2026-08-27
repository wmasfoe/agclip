use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use crate::{errors::AgClipError, staging::remote_directory_for};

pub const SSH_MANAGED_START: &str = "# BEGIN AGCLIP MANAGED BLOCK";
pub const SSH_MANAGED_END: &str = "# END AGCLIP MANAGED BLOCK";

#[derive(Clone, Debug)]
pub struct Transport {
    pub ssh_bin: PathBuf,
    pub scp_bin: PathBuf,
}

impl Transport {
    pub fn discover() -> Result<Self, AgClipError> {
        Ok(Self {
            ssh_bin: discover_bin("AGCLIP_SSH_BIN", "ssh")?,
            scp_bin: discover_bin("AGCLIP_SCP_BIN", "scp")?,
        })
    }

    pub fn ensure_remote_dir(&self, host: &str, remote_path: &str) -> Result<(), AgClipError> {
        let remote_dir = remote_directory_for(remote_path);
        let script = format!(
            "mkdir -p -- {}",
            shell_quote_path(&remote_dir.display().to_string())
        );
        self.run_ssh(host, &script).map(|_| ())
    }

    pub fn upload_file(
        &self,
        host: &str,
        local_path: &Path,
        remote_path: &str,
    ) -> Result<(), AgClipError> {
        let destination = format!("{host}:{remote_path}");
        let status = Command::new(&self.scp_bin)
            .arg(local_path)
            .arg(&destination)
            .status()
            .map_err(|source| AgClipError::SpawnTransport {
                command: self.scp_bin.clone(),
                source,
            })?;

        if status.success() {
            Ok(())
        } else {
            Err(AgClipError::TransportFailed {
                command: self.scp_bin.clone(),
                code: status.code(),
            })
        }
    }

    pub fn gc_expired(
        &self,
        host: &str,
        remote_root: &str,
        ttl_days: u64,
        dry_run: bool,
    ) -> Result<Vec<String>, AgClipError> {
        let minutes = ttl_days.saturating_mul(24 * 60);
        let script = if dry_run {
            format!(
                "find {} -type f -mmin +{} -print 2>/dev/null || true",
                shell_quote_path(remote_root),
                minutes
            )
        } else {
            format!(
                "find {} -type f -mmin +{} -print -delete 2>/dev/null || true",
                shell_quote_path(remote_root),
                minutes
            )
        };

        let output = self.run_ssh(host, &script)?;
        Ok(output
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_owned)
            .collect())
    }

    pub fn purge_remote(&self, host: &str, remote_root: &str) -> Result<(), AgClipError> {
        let script = format!(
            "rm -rf {} ~/.cache/agclip 2>/dev/null || true",
            shell_quote_path(remote_root)
        );
        self.run_ssh(host, &script).map(|_| ())
    }

    pub fn run_ssh(&self, host: &str, script: &str) -> Result<String, AgClipError> {
        let remote_command = format!("sh -lc {}", shell_quote(script));
        let output = Command::new(&self.ssh_bin)
            .arg(host)
            .arg(&remote_command)
            .output()
            .map_err(|source| AgClipError::SpawnTransport {
                command: self.ssh_bin.clone(),
                source,
            })?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        } else {
            Err(AgClipError::TransportFailed {
                command: self.ssh_bin.clone(),
                code: output.status.code(),
            })
        }
    }
}

pub fn ssh_config_path() -> PathBuf {
    if let Ok(p) = env::var("AGCLIP_SSH_CONFIG_PATH") {
        return PathBuf::from(p);
    }
    let home = env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".ssh").join("config")
}

pub fn install_ssh_config(host: &str, forward_port: u16) -> Result<(), AgClipError> {
    let path = ssh_config_path();
    let original = if path.exists() {
        fs::read_to_string(&path).map_err(|source| AgClipError::ConfigIo {
            path: path.clone(),
            source,
        })?
    } else {
        String::new()
    };

    let host_tag = format!("{SSH_MANAGED_START} for {host}");
    let cleaned = strip_managed_block(&original, &host_tag, SSH_MANAGED_END);

    let block = format!(
        "\n{host_tag}\nHost {host}\n    RemoteForward {forward_port} 127.0.0.1:{forward_port}\n    StreamLocalBindUnlink yes\n{SSH_MANAGED_END}\n"
    );

    let updated = format!("{}{}", cleaned.trim_end(), block);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| AgClipError::ConfigIo {
            path: path.clone(),
            source,
        })?;
    }
    fs::write(&path, updated).map_err(|source| AgClipError::ConfigIo { path, source })
}

pub fn uninstall_ssh_config(host: Option<&str>) -> Result<(), AgClipError> {
    let path = ssh_config_path();
    if !path.exists() {
        return Ok(());
    }
    let original = fs::read_to_string(&path).map_err(|source| AgClipError::ConfigIo {
        path: path.clone(),
        source,
    })?;

    let updated = if let Some(h) = host {
        let host_tag = format!("{SSH_MANAGED_START} for {h}");
        strip_managed_block(&original, &host_tag, SSH_MANAGED_END)
    } else {
        strip_all_managed_blocks(&original, SSH_MANAGED_START, SSH_MANAGED_END)
    };

    fs::write(&path, updated).map_err(|source| AgClipError::ConfigIo { path, source })
}

pub fn strip_managed_block(content: &str, start_tag: &str, end_tag: &str) -> String {
    let mut result = Vec::new();
    let mut in_block = false;

    for line in content.lines() {
        if line.contains(start_tag) {
            in_block = true;
            continue;
        }
        if in_block {
            if line.contains(end_tag) {
                in_block = false;
            }
            continue;
        }
        result.push(line);
    }
    result.join("\n")
}

pub fn strip_all_managed_blocks(content: &str, start_tag: &str, end_tag: &str) -> String {
    let mut result = Vec::new();
    let mut in_block = false;

    for line in content.lines() {
        if line.contains(start_tag) {
            in_block = true;
            continue;
        }
        if in_block {
            if line.contains(end_tag) {
                in_block = false;
            }
            continue;
        }
        result.push(line);
    }
    result.join("\n")
}

fn discover_bin(env_name: &str, default_name: &str) -> Result<PathBuf, AgClipError> {
    if let Some(value) = env::var_os(env_name).filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(value));
    }
    which::which(default_name).map_err(|_| AgClipError::MissingTool(default_name.to_string()))
}

pub fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

pub fn shell_quote_path(value: &str) -> String {
    if let Some(rest) = value.strip_prefix("~/") {
        format!(
            "\"$HOME/{}\"",
            rest.replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('$', "\\$")
                .replace('`', "\\`")
        )
    } else {
        shell_quote(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_managed_block() {
        let content = "Host github.com\n    User git\n\n# BEGIN AGCLIP MANAGED BLOCK for myserver\nHost myserver\n    RemoteForward 18339 127.0.0.1:18339\n# END AGCLIP MANAGED BLOCK\n\nHost bitbucket.org\n    User git";
        let cleaned = strip_managed_block(content, "# BEGIN AGCLIP MANAGED BLOCK for myserver", "# END AGCLIP MANAGED BLOCK");
        assert!(!cleaned.contains("RemoteForward"));
        assert!(cleaned.contains("Host github.com"));
        assert!(cleaned.contains("Host bitbucket.org"));
    }

    #[test]
    fn test_shell_quote_path() {
        assert_eq!(
            shell_quote_path("~/.cache/agy/attachments"),
            "\"$HOME/.cache/agy/attachments\""
        );
        assert_eq!(shell_quote_path("/srv/uploads"), "'/srv/uploads'");
    }
}
