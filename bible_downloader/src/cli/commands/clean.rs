use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
/// Arguments for the clean command
pub struct CleanArgs {}
pub async fn run_clean(clean_args: CleanArgs) -> Result<()> {
    let _ = clean_args;
    Ok(())
}
