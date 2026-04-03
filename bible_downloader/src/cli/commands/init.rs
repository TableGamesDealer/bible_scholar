use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
/// Arguments for the init command
pub struct InitArgs {
    /// Path to the to be created project folder
    /// [default = current working directory.]
    #[arg(short, long, required = false)]
    pub path: PathBuf,
}
pub async fn run_init(init_args: InitArgs) -> Result<()> {
    let _ = init_args;
    Ok(())
}
