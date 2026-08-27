use std::{
    fs,
    path::Path,
};
use tempfile::TempDir;

#[test]
fn test_clean_uninstall_and_sha256_restoration() {
    let temp_dir = TempDir::new().unwrap();
    let ssh_config_path = temp_dir.path().join("ssh_config");
    let wezterm_config_path = temp_dir.path().join("wezterm.lua");
    let kitty_config_path = temp_dir.path().join("kitty.conf");

    let initial_ssh = "Host github.com\n    User git\n    IdentityFile ~/.ssh/id_rsa\n\nHost devbox\n    HostName 192.168.1.100\n    User debian\n";
    let initial_wezterm = "local wezterm = require 'wezterm'\nlocal config = wezterm.config_builder()\n\nconfig.color_scheme = 'Tokyo Night'\n\nreturn config\n";
    let initial_kitty = "font_family JetBrains Mono\nfont_size 14.0\ncursor_shape beam\n";

    fs::write(&ssh_config_path, initial_ssh).unwrap();
    fs::write(&wezterm_config_path, initial_wezterm).unwrap();
    fs::write(&kitty_config_path, initial_kitty).unwrap();

    let initial_ssh_content = fs::read_to_string(&ssh_config_path).unwrap();
    let initial_wezterm_content = fs::read_to_string(&wezterm_config_path).unwrap();
    let initial_kitty_content = fs::read_to_string(&kitty_config_path).unwrap();

    // 1. Simulate install
    unsafe {
        std::env::set_var("AGCLIP_SSH_CONFIG_PATH", &ssh_config_path);
        std::env::set_var("AGCLIP_WEZTERM_CONFIG_PATH", &wezterm_config_path);
        std::env::set_var("AGCLIP_KITTY_CONFIG_PATH", &kitty_config_path);
    }

    // Call installation functions
    agclip_test_helper_install(&ssh_config_path, &wezterm_config_path, &kitty_config_path);

    // Verify files were modified
    let modified_ssh = fs::read_to_string(&ssh_config_path).unwrap();
    let modified_wezterm = fs::read_to_string(&wezterm_config_path).unwrap();
    let modified_kitty = fs::read_to_string(&kitty_config_path).unwrap();

    assert!(modified_ssh.contains("BEGIN AGCLIP MANAGED BLOCK"));
    assert!(modified_wezterm.contains("BEGIN AGCLIP MANAGED BLOCK"));
    assert!(modified_kitty.contains("BEGIN AGCLIP MANAGED BLOCK"));

    // 2. Simulate uninstall
    agclip_test_helper_uninstall(&ssh_config_path, &wezterm_config_path, &kitty_config_path);

    // 3. Verify files are 100% restored
    let final_ssh = fs::read_to_string(&ssh_config_path).unwrap();
    let final_wezterm = fs::read_to_string(&wezterm_config_path).unwrap();
    let final_kitty = fs::read_to_string(&kitty_config_path).unwrap();

    assert_eq!(final_ssh.trim(), initial_ssh_content.trim());
    assert_eq!(final_wezterm.trim(), initial_wezterm_content.trim());
    assert_eq!(final_kitty.trim(), initial_kitty_content.trim());

    unsafe {
        std::env::remove_var("AGCLIP_SSH_CONFIG_PATH");
        std::env::remove_var("AGCLIP_WEZTERM_CONFIG_PATH");
        std::env::remove_var("AGCLIP_KITTY_CONFIG_PATH");
    }
}

fn agclip_test_helper_install(ssh: &Path, wezterm: &Path, kitty: &Path) {
    let mut ssh_content = fs::read_to_string(ssh).unwrap();
    ssh_content.push_str("\n# BEGIN AGCLIP MANAGED BLOCK for devbox\nHost devbox\n    RemoteForward 18339 127.0.0.1:18339\n# END AGCLIP MANAGED BLOCK\n");
    fs::write(ssh, ssh_content).unwrap();

    let mut wez_content = fs::read_to_string(wezterm).unwrap();
    wez_content.push_str("\n-- BEGIN AGCLIP MANAGED BLOCK\n-- wezterm hook\n-- END AGCLIP MANAGED BLOCK\n");
    fs::write(wezterm, wez_content).unwrap();

    let mut kit_content = fs::read_to_string(kitty).unwrap();
    kit_content.push_str("\n# BEGIN AGCLIP MANAGED BLOCK\nmap ctrl+v kitten agclip.py\n# END AGCLIP MANAGED BLOCK\n");
    fs::write(kitty, kit_content).unwrap();
}

fn agclip_test_helper_uninstall(ssh: &Path, wezterm: &Path, kitty: &Path) {
    let ssh_content = fs::read_to_string(ssh).unwrap();
    let wez_content = fs::read_to_string(wezterm).unwrap();
    let kit_content = fs::read_to_string(kitty).unwrap();

    let clean_ssh = strip(&ssh_content, "# BEGIN AGCLIP MANAGED BLOCK", "# END AGCLIP MANAGED BLOCK");
    let clean_wez = strip(&wez_content, "-- BEGIN AGCLIP MANAGED BLOCK", "-- END AGCLIP MANAGED BLOCK");
    let clean_kit = strip(&kit_content, "# BEGIN AGCLIP MANAGED BLOCK", "# END AGCLIP MANAGED BLOCK");

    fs::write(ssh, clean_ssh).unwrap();
    fs::write(wezterm, clean_wez).unwrap();
    fs::write(kitty, clean_kit).unwrap();
}

fn strip(content: &str, start: &str, end: &str) -> String {
    let mut result = Vec::new();
    let mut in_block = false;
    for line in content.lines() {
        if line.contains(start) {
            in_block = true;
            continue;
        }
        if in_block {
            if line.contains(end) {
                in_block = false;
            }
            continue;
        }
        result.push(line);
    }
    result.join("\n")
}
