use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
/// Arguments for the sync command
pub struct SyncArgs {}
pub async fn run_sync(sync_args: SyncArgs) -> Result<()> {
    let _ = sync_args;
    Ok(())
}
