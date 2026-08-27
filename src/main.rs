use std::{path::PathBuf, process};

use clap::{Parser, Subcommand};

mod clipboard;
mod commands;
mod config;
mod daemon;
mod errors;
mod staging;
mod target;
mod terminal;
mod transport;

use commands::{
    attach::handle_attach,
    doctor::handle_doctor,
    gc::handle_gc,
    hook::handle_hook,
    setup::handle_setup,
    uninstall::handle_uninstall,
};
use config::Config;
use daemon::{run_server, DEFAULT_PORT};

#[derive(Parser)]
#[command(
    name = "agclip",
    author = "Antigravity Team",
    version = "0.1.0",
    about = "Seamless SSH image paste companion tool for agy cli and codex cli",
    long_about = "Uploads clipboard images or files to remote SSH hosts and automatically injects paths for agy cli and codex cli."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Configure SSH and terminal integration for a remote host
    Setup {
        /// Remote SSH target (e.g. user@devbox or SSH host alias)
        host: String,

        /// Override default remote staging directory
        #[arg(long)]
        remote_dir: Option<String>,

        /// Path formatting profile (at-path, plain-path, quoted-path)
        #[arg(long)]
        profile: Option<String>,
    },

    /// Terminal integration hook entrypoint (called by WezTerm, Kitty, Ghostty)
    Hook {
        /// Terminal identifier (wezterm, kitty, ghostty)
        terminal: String,

        /// Explicit target host override
        #[arg(long)]
        host: Option<String>,

        /// Foreground process command line from terminal pane
        #[arg(long)]
        foreground_process: Option<String>,

        /// Current working directory of the terminal pane
        #[arg(long)]
        cwd: Option<String>,
    },

    /// Upload files or clipboard image to a remote host
    Attach {
        /// Files to upload
        files: Vec<PathBuf>,

        /// Upload current clipboard image
        #[arg(long)]
        clipboard: bool,

        /// Target remote SSH host
        #[arg(long)]
        host: String,

        /// Override remote staging directory
        #[arg(long)]
        remote_dir: Option<String>,

        /// Path formatting profile (at-path, plain-path, quoted-path)
        #[arg(long)]
        profile: Option<String>,

        /// Copy resulting remote path back to local clipboard
        #[arg(long)]
        copy_path: bool,

        /// Preview what would be uploaded without uploading
        #[arg(long)]
        dry_run: bool,
    },

    /// Run local HTTP daemon for SSH tunnel access
    Serve {
        /// Port to listen on (default 18339)
        #[arg(short, long, default_value_t = DEFAULT_PORT)]
        port: u16,
    },

    /// Check system environment and diagnostics
    Doctor {
        /// Check connection to specific remote host
        #[arg(long)]
        host: Option<String>,
    },

    /// Clean expired uploads from remote host
    Gc {
        /// Target remote host
        #[arg(long)]
        host: String,

        /// Days threshold (overrides config)
        #[arg(long)]
        days: Option<u64>,

        /// Preview files that would be deleted without deleting
        #[arg(long)]
        dry_run: bool,
    },

    /// Trust a remote SSH host for uploads
    Trust {
        /// Target remote host
        #[arg(long)]
        host: String,

        /// Remote staging directory
        #[arg(long)]
        remote_dir: Option<String>,

        /// Path formatting profile
        #[arg(long)]
        profile: Option<String>,
    },

    /// Uninstall agclip and completely restore all configurations
    Uninstall {
        /// Purge all local cache, token, and config directories
        #[arg(long)]
        purge: bool,

        /// Also purge staging directory on remote host
        #[arg(long)]
        remote: Option<String>,

        /// Remove agclip binary itself
        #[arg(long = "self")]
        remove_self: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Setup {
            host,
            remote_dir,
            profile,
        } => handle_setup(&host, remote_dir, profile),

        Commands::Hook {
            terminal,
            host,
            foreground_process,
            cwd,
        } => match handle_hook(&terminal, host.as_deref(), foreground_process.as_deref(), cwd.as_deref()) {
            Ok(resp) => {
                if let Ok(json) = resp.to_json() {
                    println!("{json}");
                }
                Ok(())
            }
            Err(e) => {
                let err_resp = terminal::HookResponse::error(e.to_string());
                if let Ok(json) = err_resp.to_json() {
                    println!("{json}");
                }
                Ok(())
            }
        },

        Commands::Attach {
            files,
            clipboard,
            host,
            remote_dir,
            profile,
            copy_path,
            dry_run,
        } => handle_attach(files, clipboard, &host, remote_dir, profile, copy_path, dry_run).map(|_| ()),

        Commands::Serve { port } => run_server(port),

        Commands::Doctor { host } => handle_doctor(host.as_deref()),

        Commands::Gc {
            host,
            days,
            dry_run,
        } => handle_gc(&host, dry_run, days),

        Commands::Trust {
            host,
            remote_dir,
            profile,
        } => {
            let mut config = Config::load().unwrap_or_default();
            config.trust_host(&host, remote_dir, profile);
            config.save().map(|_| {
                println!("✅ Host '{host}' added to trusted allowlist.");
            })
        }

        Commands::Uninstall {
            purge,
            remote,
            remove_self,
        } => handle_uninstall(purge, remote.as_deref(), remove_self),
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}
