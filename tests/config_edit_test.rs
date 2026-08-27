use std::fs;
use tempfile::TempDir;

#[test]
fn test_user_modifications_after_install() {
    let temp_dir = TempDir::new().unwrap();
    let ssh_config_path = temp_dir.path().join("config");

    // 1. Initial user config
    let initial = "Host github.com\n    User git\n\nHost devbox\n    HostName 10.0.0.1\n";
    fs::write(&ssh_config_path, initial).unwrap();

    // 2. agclip installs its managed block
    let with_agclip = format!(
        "{initial}\n# BEGIN AGCLIP MANAGED BLOCK for devbox\nHost devbox\n    RemoteForward 18339 127.0.0.1:18339\n# END AGCLIP MANAGED BLOCK\n"
    );
    fs::write(&ssh_config_path, with_agclip).unwrap();

    // 3. User modifies ssh config later (adds new hosts before and after, modifies existing configs)
    let user_edited = "# Custom Comment Added By User\nHost server-c\n    HostName 192.168.1.50\n    User root\n\n# BEGIN AGCLIP MANAGED BLOCK for devbox\nHost devbox\n    RemoteForward 18339 127.0.0.1:18339\n# END AGCLIP MANAGED BLOCK\n\nHost devbox\n    HostName 10.0.0.1\n    Port 2222\n    IdentityFile ~/.ssh/custom_key\n\nHost gitlab.com\n    User git\n";
    fs::write(&ssh_config_path, user_edited).unwrap();

    // 4. Uninstall is triggered
    let content = fs::read_to_string(&ssh_config_path).unwrap();
    let cleaned = strip_block(&content, "# BEGIN AGCLIP MANAGED BLOCK for devbox", "# END AGCLIP MANAGED BLOCK");
    fs::write(&ssh_config_path, cleaned).unwrap();

    let final_content = fs::read_to_string(&ssh_config_path).unwrap();

    // Verify:
    // - AGCLIP block is completely gone
    // - User's newly added server-c, gitlab.com, Port 2222, and comments are 100% preserved
    assert!(!final_content.contains("RemoteForward 18339"));
    assert!(!final_content.contains("BEGIN AGCLIP MANAGED BLOCK"));
    assert!(final_content.contains("# Custom Comment Added By User"));
    assert!(final_content.contains("Host server-c"));
    assert!(final_content.contains("Port 2222"));
    assert!(final_content.contains("IdentityFile ~/.ssh/custom_key"));
    assert!(final_content.contains("Host gitlab.com"));
}

fn strip_block(content: &str, start_tag: &str, end_tag: &str) -> String {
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
