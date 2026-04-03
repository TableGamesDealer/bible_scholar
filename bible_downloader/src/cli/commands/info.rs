use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
/// Arguments for the info command
pub struct InfoArgs {}
pub async fn run_info(info_args: InfoArgs) -> Result<()> {
    let _ = info_args;
    Ok(())
}
