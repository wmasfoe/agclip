use crate::{
    config::Config,
    errors::AgClipError,
    transport::Transport,
};

pub fn handle_gc(host: &str, dry_run: bool, days_override: Option<u64>) -> Result<(), AgClipError> {
    let config = Config::load().unwrap_or_default();
    let ttl_days = days_override.unwrap_or(config.ttl_days);
    let remote_dir = config.remote_dir_for(host);

    println!(
        "🧹 Cleaning uploads on '{}' older than {} days (dir: {})...",
        host, ttl_days, remote_dir
    );

    let transport = Transport::discover()?;
    let files = transport.gc_expired(host, &remote_dir, ttl_days, dry_run)?;

    if files.is_empty() {
        println!("✨ No expired uploads found.");
    } else {
        println!("Deleted {} expired files:", files.len());
        for f in &files {
            println!("  • {f}");
        }
    }

    Ok(())
}
