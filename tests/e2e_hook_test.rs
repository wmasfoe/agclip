use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
};
use tempfile::TempDir;

#[test]
fn test_cli_hook_with_fake_ssh_and_clipboard() {
    let temp_dir = TempDir::new().unwrap();
    let bin_dir = temp_dir.path().join("bin");
    let logs_dir = temp_dir.path().join("logs");
    fs::create_dir_all(&bin_dir).unwrap();
    fs::create_dir_all(&logs_dir).unwrap();

    let ssh_path = bin_dir.join("ssh");
    let scp_path = bin_dir.join("scp");
    let fake_img_path = temp_dir.path().join("fake_clip.png");
    let config_path = temp_dir.path().join("config.toml");

    // Write a dummy PNG
    let img_buffer: image::ImageBuffer<image::Rgba<u8>, Vec<u8>> =
        image::ImageBuffer::from_fn(2, 2, |_, _| image::Rgba([100, 150, 200, 255]));
    img_buffer.save(&fake_img_path).unwrap();

    // Mock ssh and scp scripts
    write_executable_script(
        &ssh_path,
        &format!("#!/bin/sh\necho \"ssh: $@\" >> {}/transport.log\nexit 0\n", logs_dir.display()),
    );
    write_executable_script(
        &scp_path,
        &format!("#!/bin/sh\necho \"scp: $@\" >> {}/transport.log\nexit 0\n", logs_dir.display()),
    );

    // Write test config
    fs::write(
        &config_path,
        "auto_trust_ssh_config = true\ndefault_remote_dir = '~/.cache/agy/attachments'\nprofile = 'at-path'\n",
    )
    .unwrap();

    // Run the compiled agclip binary
    let cargo_bin = env!("CARGO_BIN_EXE_agclip");
    let output = Command::new(cargo_bin)
        .arg("hook")
        .arg("wezterm")
        .arg("--foreground-process=ssh user@my-remote-gpu")
        .env("AGCLIP_SSH_BIN", &ssh_path)
        .env("AGCLIP_SCP_BIN", &scp_path)
        .env("AGCLIP_FAKE_CLIPBOARD_IMAGE", &fake_img_path)
        .env("AGCLIP_CONFIG_PATH", &config_path)
        .output()
        .expect("should execute agclip hook");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("\"action\":\"inject_text\""));
    assert!(stdout.contains("@~/.cache/agy/attachments/"));
    assert!(stdout.contains(".png"));

    // Verify transport log
    let log_content = fs::read_to_string(logs_dir.join("transport.log")).unwrap();
    assert!(log_content.contains("ssh: user@my-remote-gpu sh -lc"));
    assert!(log_content.contains("mkdir -p"));
    assert!(log_content.contains("scp:"));
    assert!(log_content.contains("user@my-remote-gpu:~/.cache/agy/attachments/"));
}

fn write_executable_script(path: &Path, content: &str) {
    fs::write(path, content).unwrap();
    let mut perms = fs::metadata(path).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(path, perms).unwrap();
}
