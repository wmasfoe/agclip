# agclip

> **Seamless SSH Image Paste Companion for `agy cli` & `codex cli`**  
> Paste images from your local clipboard directly into remote AI coding agents over SSH using your natural `Ctrl+V` / `Cmd+V` workflow.

---

## What It Does

When working with terminal AI coding agents like **`agy cli` (Antigravity CLI)** and **`codex cli` (Codex CLI)** on a remote server over SSH:
- Normal image paste fails because remote headless environments cannot access your local operating system's clipboard.
- **`agclip`** transparently intercepts `Ctrl+V` / `Cmd+V`, uploads your clipboard image (or screenshot) to the remote server, and seamlessly delivers it to `agy` or `codex`.

## Features

- 🚀 **Zero Manual Friction**: Just press `Ctrl+V` (or `Cmd+V` on macOS). No manual saving, no scp commands, no pasting file paths.
- 🎯 **Dual AI Agent Optimized**:
  - **`agy cli`**: Automatically uploads to `~/.cache/agy/attachments/YYYY-MM-DD/` and injects `@/remote/path/image.png` into the prompt.
  - **`codex cli`**: Feeds image bytes directly into Codex's internal X11 clipboard reader in memory.
- 💻 **All-Terminal Compatible**:
  - **Ghostty**: macOS AppKit / accessibility paste integration.
  - **WezTerm**: Native Lua keybinding managed block.
  - **Kitty**: Native Python kitten managed block.
  - **iTerm2 / Alacritty**: Native or global hotkey support.
- 🔒 **Multi-SSH & Host Isolation**:
  - Detects the active foreground SSH host of the current focused window.
  - If you have Server A and Server B open in separate tabs, pasting in Server A **only** uploads to Server A.
  - Local non-SSH terminal sessions always pass through to native text paste with zero network requests.
- 🧹 **Pristine Zero-Residual Uninstall**:
  - `agclip uninstall --purge` removes all managed SSH config blocks, terminal hooks, and cache files, leaving your system 100% pristine.

---

## Installation

### One-Line Install
```bash
curl -fsSL https://raw.githubusercontent.com/wmasfoe/agclip/main/scripts/install.sh | bash
```

Or build from source with Cargo:
```bash
cargo install --path .
```

---

## Remote Server Requirements (Zero Setup)

`agclip` is built with a **client-only architecture**:
- **0 Remote Daemons**: No background services or agents need to run on your remote machine.
- **0 Remote Binary Installation**: You do **NOT** need to install `agclip`, compilers, or runtimes on the remote server.
- **No Root / Sudo Required**: Works with standard unprivileged user accounts out of the box.
- **Universal Linux Compatibility**: Uses standard POSIX tools (`mkdir`, `sh`, `find`) and standard OpenSSH/SCP file transport.

---

## Quick Start

### 1. One-Time Setup (on your local machine)
```bash
agclip setup my-remote-server
```

This will automatically:
1. Verify SSH connectivity to `my-remote-server`.
2. Configure `RemoteForward` in `~/.ssh/config`.
3. Detect your local terminal (Ghostty, WezTerm, Kitty) and configure the paste hook.
4. Pre-create the remote staging cache directory.

### 2. Daily Usage (Zero extra steps)
```bash
# In your terminal (Ghostty, WezTerm, Kitty, etc.)
ssh my-remote-server

# Run your preferred AI agent
agy     # or codex

# Take a screenshot anywhere on your local computer
# Press Ctrl+V (or Cmd+V on macOS) in the terminal
# The image is immediately pasted and ready!
```

---

## CLI Commands

| Command | Description |
| :--- | :--- |
| `agclip setup <host>` | Configure SSH and terminal integration for a remote host |
| `agclip doctor [--host <host>]` | Verify local clipboard, terminal configs, and remote SSH health |
| `agclip attach [files...] [--clipboard] --host <host>` | Scriptable file and clipboard upload command |
| `agclip serve [--port 18339]` | Start local HTTP daemon for SSH tunnel access |
| `agclip gc --host <host> [--days 7]` | Clean expired uploads from remote host |
| `agclip uninstall [--purge] [--remote <host>]` | Completely uninstall agclip and restore all configs |

---

## Configuration

Configuration is stored at `~/.config/agclip/config.toml`:

```toml
auto_trust_ssh_config = true
max_image_mb = 25
ttl_days = 7
default_remote_dir = "~/.cache/agy/attachments"
profile = "at-path" # at-path (@path), plain-path (path), quoted-path ("path")

[hosts.my-server]
remote_dir = "~/.cache/agy/attachments"
profile = "at-path"
```

---

## License

MIT License.
