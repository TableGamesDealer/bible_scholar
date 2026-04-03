use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
/// Arguments for the export command
pub struct ExportArgs {}
pub async fn run_export(export_args: ExportArgs) -> Result<()> {
    let _ = export_args;
    Ok(())
}
