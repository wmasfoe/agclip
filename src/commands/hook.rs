use crate::{
    clipboard::read_clipboard_image,
    config::Config,
    errors::AgClipError,
    staging::{generate_remote_path, Profile},
    target::resolve_target_host,
    terminal::HookResponse,
    transport::Transport,
};

pub fn handle_hook(
    _terminal_name: &str,
    explicit_host: Option<&str>,
    foreground_process: Option<&str>,
    _cwd: Option<&str>,
) -> Result<HookResponse, AgClipError> {
    // 1. Resolve target host from active window/foreground command line
    let host = match resolve_target_host(explicit_host, foreground_process) {
        Some(h) => h,
        None => {
            // Local non-SSH session -> pass through to native paste
            return Ok(HookResponse::passthrough_key());
        }
    };

    // 2. Load config & check if host is trusted
    let config = Config::load().unwrap_or_default();
    if !config.is_host_trusted(&host) {
        return Ok(HookResponse::error(format!(
            "agclip: untrusted host '{host}'. Run 'agclip trust --host {host}' first."
        )));
    }

    // 3. Check clipboard contents
    let clip_image = match read_clipboard_image() {
        Ok(img) => img,
        Err(AgClipError::ClipboardNotImage) => {
            // Clipboard contains text or non-image -> pass through to native paste
            return Ok(HookResponse::passthrough_key());
        }
        Err(e) => {
            return Ok(HookResponse::error(format!("agclip: clipboard error: {e}")));
        }
    };

    // 4. Check image size limit
    let max_bytes = config.max_image_mb * 1024 * 1024;
    if clip_image.size_bytes > max_bytes {
        return Ok(HookResponse::error(format!(
            "agclip: clipboard image ({:.1}MB) exceeds configured max size ({}MB)",
            clip_image.size_bytes as f64 / (1024.0 * 1024.0),
            config.max_image_mb
        )));
    }

    // 5. Generate remote path & profile format
    let remote_dir = config.remote_dir_for(&host);
    let remote_path = generate_remote_path(&remote_dir, "png");
    let profile_str = config.profile_for(&host);
    let profile = Profile::parse(&profile_str).unwrap_or_default();
    let formatted_text = profile.format_path(&remote_path);

    // 6. Upload via transport
    let transport = Transport::discover()?;
    if let Err(e) = transport.ensure_remote_dir(&host, &remote_path) {
        return Ok(HookResponse::error(format!("agclip: failed to create remote dir: {e}")));
    }

    if let Err(e) = transport.upload_file(&host, clip_image.file.path(), &remote_path) {
        return Ok(HookResponse::error(format!("agclip: upload failed: {e}")));
    }

    Ok(HookResponse::inject_text(formatted_text))
}
