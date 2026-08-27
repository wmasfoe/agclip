use std::env;

use crate::{
    config::Config,
    daemon::DEFAULT_PORT,
    errors::AgClipError,
    staging::DEFAULT_REMOTE_ROOT,
    terminal::{ghostty, kitty, wezterm},
    transport::{install_ssh_config, Transport},
};

pub fn handle_setup(
    host: &str,
    remote_dir: Option<String>,
    profile: Option<String>,
) -> Result<(), AgClipError> {
    println!("🚀 Setting up agclip for host '{}'...", host);

    let current_exe = env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "agclip".to_string());

    // 1. Check SSH connectivity
    let transport = Transport::discover()?;
    print!("  Checking SSH connectivity to {}...", host);
    match transport.run_ssh(host, "echo ok") {
        Ok(_) => println!(" ✅ Connected!"),
        Err(e) => {
            println!(" ⚠️ Warning: SSH connection probe failed: {e}");
            println!("  (Continuing setup anyway, please verify SSH credentials)");
        }
    }

    // 2. Configure ~/.ssh/config
    print!("  Configuring ~/.ssh/config (RemoteForward {})...", DEFAULT_PORT);
    install_ssh_config(host, DEFAULT_PORT)?;
    println!(" ✅ Done");

    // 3. Pre-create remote staging directory
    let rdir = remote_dir.clone().unwrap_or_else(|| DEFAULT_REMOTE_ROOT.to_string());
    print!("  Creating remote staging directory ({rdir})...");
    let _ = transport.ensure_remote_dir(host, &format!("{rdir}/probe"));
    println!(" ✅ Done");

    // 4. Detect and configure local terminals
    println!("  Detecting local terminal integrations:");

    // WezTerm
    let wezterm_conf = wezterm::config_path();
    if wezterm_conf.exists() || which::which("wezterm").is_ok() {
        if let Ok(p) = wezterm::install(&current_exe) {
            println!("    • WezTerm: ✅ Installed keyblock at {}", p.display());
        }
    } else {
        println!("    • WezTerm: Not detected (skipped)");
    }

    // Kitty
    let kitty_conf = kitty::config_path();
    if kitty_conf.exists() || which::which("kitty").is_ok() {
        if let Ok((c, k)) = kitty::install(&current_exe) {
            println!("    • Kitty: ✅ Installed kitten at {} and mapped in {}", k.display(), c.display());
        }
    } else {
        println!("    • Kitty: Not detected (skipped)");
    }

    // macOS launchd service / Ghostty helper
    if cfg!(target_os = "macos") {
        if let Ok(p) = ghostty::install_launchd_service(&current_exe) {
            println!("    • macOS Daemon (launchd): ✅ Installed and loaded at {}", p.display());
        }
    }

    // 5. Update local config
    let mut config = Config::load().unwrap_or_default();
    config.trust_host(host, remote_dir, profile);
    config.save()?;
    println!("  Updated local config at {}", Config::config_path().display());

    println!("\n✨ Setup complete! You're all set:");
    println!("   1. Run 'ssh {}'", host);
    println!("   2. Launch 'agy' or 'codex'");
    println!("   3. Copy any screenshot locally and press Ctrl+V (or Cmd+V) to paste!");

    Ok(())
}
