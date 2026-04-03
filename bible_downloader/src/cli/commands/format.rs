use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
/// Arguments for the format command
pub struct FormatArgs {}
pub async fn run_format(init_args: FormatArgs) -> Result<()> {
    let _ = init_args;
    Ok(())
}
