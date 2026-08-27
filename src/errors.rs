use std::{io, path::PathBuf};

#[derive(Debug)]
pub enum AgClipError {
    ClipboardUnavailable { message: String },
    ClipboardNotImage,
    ClipboardIo { source: io::Error },
    ClipboardImageEncoding { source: image::ImageError },
    ConfigIo { path: PathBuf, source: io::Error },
    ConfigParse { path: PathBuf, source: toml::de::Error },
    MissingTool(String),
    SpawnTransport { command: PathBuf, source: io::Error },
    TransportFailed { command: PathBuf, code: Option<i32> },
    UntrustedHost(String),
    InvalidProfile(String),
    HttpError(String),
    General(String),
}

impl std::fmt::Display for AgClipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ClipboardUnavailable { message } => write!(f, "clipboard unavailable: {message}"),
            Self::ClipboardNotImage => write!(f, "clipboard does not contain an image"),
            Self::ClipboardIo { source } => write!(f, "clipboard I/O error: {source}"),
            Self::ClipboardImageEncoding { source } => write!(f, "image encoding error: {source}"),
            Self::ConfigIo { path, source } => write!(f, "failed to access config file at {}: {source}", path.display()),
            Self::ConfigParse { path, source } => write!(f, "failed to parse config file at {}: {source}", path.display()),
            Self::MissingTool(tool) => write!(f, "required tool '{tool}' is missing in PATH"),
            Self::SpawnTransport { command, source } => write!(f, "failed to spawn {}: {source}", command.display()),
            Self::TransportFailed { command, code } => {
                if let Some(c) = code {
                    write!(f, "command {} failed with exit code {c}", command.display())
                } else {
                    write!(f, "command {} failed", command.display())
                }
            }
            Self::UntrustedHost(host) => write!(f, "host '{host}' is not in the trusted host allowlist. Run 'agclip trust --host {host}' first."),
            Self::InvalidProfile(p) => write!(f, "invalid path profile: {p}"),
            Self::HttpError(msg) => write!(f, "HTTP daemon error: {msg}"),
            Self::General(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for AgClipError {}
