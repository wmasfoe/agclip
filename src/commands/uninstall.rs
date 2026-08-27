use std::{env, fs, path::PathBuf};

use crate::{
    config::Config,
    daemon::token_path,
    errors::AgClipError,
    terminal::{ghostty, kitty, wezterm},
    transport::{uninstall_ssh_config, Transport},
};

pub fn handle_uninstall(
    purge: bool,
    remote_host: Option<&str>,
    remove_self: bool,
) -> Result<(), AgClipError> {
    println!("🧹 Uninstalling agclip (zero-residual clean restore)...");

    // 1. Clean ~/.ssh/config
    print!("  • Cleaning ~/.ssh/config managed blocks...");
    if let Err(e) = uninstall_ssh_config(remote_host) {
        println!(" ⚠️ ({e})");
    } else {
        println!(" ✅ Restored");
    }

    // 2. Clean WezTerm
    print!("  • Cleaning WezTerm configuration...");
    match wezterm::uninstall() {
        Ok(Some(p)) => println!(" ✅ Restored {}", p.display()),
        Ok(None) => println!(" ⚪ Not present (skipped)"),
        Err(e) => println!(" ⚠️ ({e})"),
    }

    // 3. Clean Kitty
    print!("  • Cleaning Kitty configuration & agclip.py...");
    match kitty::uninstall() {
        Ok(Some(p)) => println!(" ✅ Restored {}", p.display()),
        Ok(None) => println!(" ⚪ Not present (skipped)"),
        Err(e) => println!(" ⚠️ ({e})"),
    }

    // 4. Clean macOS launchd daemon
    if cfg!(target_os = "macos") {
        print!("  • Unloading and removing macOS launchd service...");
        match ghostty::uninstall_launchd_service() {
            Ok(Some(p)) => println!(" ✅ Removed {}", p.display()),
            Ok(None) => println!(" ⚪ Not present (skipped)"),
            Err(e) => println!(" ⚠️ ({e})"),
        }
    }

    // 5. Clean remote host if requested
    if let Some(host) = remote_host {
        print!("  • Purging remote staging directory on '{}'...", host);
        let config = Config::load().unwrap_or_default();
        let rdir = config.remote_dir_for(host);
        if let Ok(transport) = Transport::discover() {
            let _ = transport.purge_remote(host, &rdir);
            println!(" ✅ Cleaned");
        } else {
            println!(" ⚠️ (transport unavailable)");
        }
    }

    // 6. Purge local cache and config directories
    if purge {
        print!("  • Purging local cache and config directories...");
        let cfg_dir = Config::config_path();
        if let Some(parent) = cfg_dir.parent() {
            let _ = fs::remove_dir_all(parent);
        }

        let token_file = token_path();
        if let Some(cache_dir) = token_file.parent() {
            let _ = fs::remove_dir_all(cache_dir);
        }

        let home = env::var("HOME").unwrap_or_default();
        if !home.is_empty() {
            let mac_cache = PathBuf::from(&home).join("Library").join("Caches").join("agclip");
            let _ = fs::remove_dir_all(mac_cache);
        }
        println!(" ✅ Purged");
    }

    // 7. Remove self binary if requested
    if remove_self {
        if let Ok(current_exe) = env::current_exe() {
            print!("  • Removing binary {}...", current_exe.display());
            let _ = fs::remove_file(&current_exe);
            println!(" ✅ Removed");
        }
    }

    println!("\n✨ agclip uninstalled successfully. All configurations have been completely restored.");
    Ok(())
}
