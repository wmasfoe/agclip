use std::path::Path;

pub fn resolve_target_host(
    explicit_host: Option<&str>,
    foreground_process: Option<&str>,
) -> Option<String> {
    if let Some(host) = explicit_host {
        let trimmed = host.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    if let Some(fg) = foreground_process {
        if let Some(host) = extract_ssh_target_from_cmdline(fg) {
            return Some(host);
        }
    }

    None
}

pub fn extract_ssh_target_from_cmdline(cmdline: &str) -> Option<String> {
    let tokens = tokenize(cmdline);
    if tokens.is_empty() {
        return None;
    }

    let first = get_basename(&tokens[0]);
    let (is_ssh, start_idx) = if first == "ssh" || first == "mosh" {
        (true, 1)
    } else if first == "kitten" && tokens.len() > 1 && tokens[1] == "ssh" {
        (true, 2)
    } else if first == "kitty" && tokens.len() > 2 && tokens[1] == "+kitten" && tokens[2] == "ssh" {
        (true, 3)
    } else if first == "wezterm" && tokens.len() > 1 && tokens[1] == "ssh" {
        (true, 2)
    } else {
        (false, 0)
    };

    if !is_ssh {
        return None;
    }

    let mut idx = start_idx;
    while idx < tokens.len() {
        let arg = &tokens[idx];
        if arg == "--" {
            idx += 1;
            if idx < tokens.len() {
                return Some(tokens[idx].clone());
            }
            break;
        }

        // Flags that take an argument
        if matches!(
            arg.as_str(),
            "-p" | "-i" | "-o" | "-J" | "-l" | "-c" | "-F" | "-E" | "-I" | "-L" | "-R" | "-D" | "-b" | "-W" | "-w"
        ) {
            idx += 2;
            continue;
        }

        // Compound flags like -p22, -oStrictHostKeyChecking=no
        if arg.starts_with("-p")
            || arg.starts_with("-i")
            || arg.starts_with("-o")
            || arg.starts_with("-J")
            || arg.starts_with("-l")
            || arg.starts_with("-F")
        {
            idx += 1;
            continue;
        }

        // Boolean flags like -v, -vvv, -A, -a, -X, -x, -Y, -y, -C, -N, -f, -n, -q, -t, -T, -V, -4, -6
        if arg.starts_with('-') {
            idx += 1;
            continue;
        }

        // Found the target host!
        return Some(arg.clone());
    }

    None
}

fn tokenize(cmdline: &str) -> Vec<String> {
    cmdline
        .split_whitespace()
        .map(|s| s.trim_matches('\'').trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn get_basename(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|f| f.to_str())
        .unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_ssh_targets() {
        assert_eq!(
            extract_ssh_target_from_cmdline("ssh user@serverA"),
            Some("user@serverA".to_string())
        );
        assert_eq!(
            extract_ssh_target_from_cmdline("/usr/bin/ssh -p 2222 devbox"),
            Some("devbox".to_string())
        );
        assert_eq!(
            extract_ssh_target_from_cmdline("ssh -i ~/.ssh/id_rsa -o StrictHostKeyChecking=no gpu-node"),
            Some("gpu-node".to_string())
        );
        assert_eq!(
            extract_ssh_target_from_cmdline("kitten ssh user@cluster.internal"),
            Some("user@cluster.internal".to_string())
        );
        assert_eq!(
            extract_ssh_target_from_cmdline("ssh -J jump.server prod.server"),
            Some("prod.server".to_string())
        );
    }

    #[test]
    fn test_non_ssh_commands_return_none() {
        assert_eq!(extract_ssh_target_from_cmdline("bash -l"), None);
        assert_eq!(extract_ssh_target_from_cmdline("zsh"), None);
        assert_eq!(extract_ssh_target_from_cmdline("agy --mode plan"), None);
        assert_eq!(extract_ssh_target_from_cmdline("codex"), None);
        assert_eq!(extract_ssh_target_from_cmdline("python3 script.py"), None);
    }
}
