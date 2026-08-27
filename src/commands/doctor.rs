use crate::{
    clipboard::read_clipboard_image,
    config::Config,
    errors::AgClipError,
    terminal::{ghostty, kitty, wezterm},
    transport::Transport,
};

pub fn handle_doctor(host: Option<&str>) -> Result<(), AgClipError> {
    println!("🩺 Running agclip doctor checks...\n");

    // 1. Check tools
    println!("1. System tools:");
    match which::which("ssh") {
        Ok(p) => println!("   • ssh: ✅ Found at {}", p.display()),
        Err(_) => println!("   • ssh: ❌ NOT FOUND in PATH"),
    }
    match which::which("scp") {
        Ok(p) => println!("   • scp: ✅ Found at {}", p.display()),
        Err(_) => println!("   • scp: ❌ NOT FOUND in PATH"),
    }

    // 2. Check Clipboard
    println!("\n2. Local Clipboard access:");
    match read_clipboard_image() {
        Ok(img) => {
            println!(
                "   • Image present in clipboard: ✅ {}x{}, {:.1} KB",
                img.width,
                img.height,
                img.size_bytes as f64 / 1024.0
            );
        }
        Err(AgClipError::ClipboardNotImage) => {
            println!("   • Clipboard access: ✅ Working (currently contains non-image data)");
        }
        Err(e) => {
            println!("   • Clipboard access: ⚠️ {e}");
        }
    }

    // 3. Check Terminals
    println!("\n3. Terminal integrations:");
    let wezterm_conf = wezterm::config_path();
    if wezterm_conf.exists() {
        println!("   • WezTerm config: ✅ Found at {}", wezterm_conf.display());
    } else {
        println!("   • WezTerm config: ⚪ Not present");
    }

    let kitty_conf = kitty::config_path();
    if kitty_conf.exists() {
        println!("   • Kitty config: ✅ Found at {}", kitty_conf.display());
    } else {
        println!("   • Kitty config: ⚪ Not present");
    }

    let ghostty_conf = ghostty::config_path();
    if ghostty_conf.exists() {
        println!("   • Ghostty config: ✅ Found at {}", ghostty_conf.display());
    } else {
        println!("   • Ghostty config: ⚪ Not present");
    }

    // 4. Check Config
    println!("\n4. Configuration:");
    let cfg = Config::load().unwrap_or_default();
    println!("   • Config file: {}", Config::config_path().display());
    println!("   • Trusted hosts count: {}", cfg.hosts.len());
    for (h, details) in &cfg.hosts {
        println!(
            "     - {} (remote_dir: {})",
            h,
            details.remote_dir.as_deref().unwrap_or(&cfg.default_remote_dir)
        );
    }

    // 5. Check remote host if requested
    if let Some(h) = host {
        println!("\n5. Remote host check for '{h}':");
        let transport = Transport::discover()?;
        match transport.run_ssh(h, "echo 'ssh-ok'") {
            Ok(out) if out.contains("ssh-ok") => println!("   • SSH connection: ✅ Connected successfully"),
            Ok(out) => println!("   • SSH connection: ⚠️ Unexpected response: {out}"),
            Err(e) => println!("   • SSH connection: ❌ Failed: {e}"),
        }
    }

    println!("\n✅ Doctor check completed.");
    Ok(())
}
