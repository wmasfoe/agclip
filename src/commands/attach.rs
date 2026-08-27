use std::path::PathBuf;

use crate::{
    clipboard::{read_clipboard_image, write_clipboard_text},
    config::Config,
    errors::AgClipError,
    staging::{generate_remote_path, Profile},
    transport::Transport,
};

pub fn handle_attach(
    files: Vec<PathBuf>,
    clipboard: bool,
    host: &str,
    remote_dir: Option<String>,
    profile: Option<String>,
    copy_path: bool,
    dry_run: bool,
) -> Result<Vec<String>, AgClipError> {
    let config = Config::load().unwrap_or_default();
    if !config.is_host_trusted(host) {
        return Err(AgClipError::UntrustedHost(host.to_string()));
    }

    let rdir = remote_dir
        .or_else(|| Some(config.remote_dir_for(host)))
        .unwrap();
    let prof_str = profile.unwrap_or_else(|| config.profile_for(host));
    let prof = Profile::parse(&prof_str).unwrap_or_default();

    let mut uploads = Vec::new();

    if clipboard {
        let clip_img = read_clipboard_image()?;
        let remote_path = generate_remote_path(&rdir, "png");
        uploads.push((clip_img.file.path().to_path_buf(), remote_path));
    }

    for file in files {
        if !file.exists() {
            return Err(AgClipError::General(format!(
                "file not found: {}",
                file.display()
            )));
        }
        let ext = file
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("bin");
        let remote_path = generate_remote_path(&rdir, ext);
        uploads.push((file, remote_path));
    }

    if uploads.is_empty() {
        return Err(AgClipError::General(
            "no files specified and --clipboard not provided".to_string(),
        ));
    }

    let transport = Transport::discover()?;
    let mut results = Vec::new();

    for (local_path, remote_path) in uploads {
        let formatted = prof.format_path(&remote_path);
        if dry_run {
            println!("[dry-run] upload {} -> {}:{}", local_path.display(), host, remote_path);
        } else {
            transport.ensure_remote_dir(host, &remote_path)?;
            transport.upload_file(host, &local_path, &remote_path)?;
            println!("{formatted}");
        }
        results.push(formatted);
    }

    if copy_path && !results.is_empty() {
        let joined = results.join(" ");
        let _ = write_clipboard_text(&joined);
    }

    Ok(results)
}
