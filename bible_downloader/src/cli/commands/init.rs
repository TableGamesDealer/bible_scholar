use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug)]
/// Arguments for the init command
pub struct InitArgs {
    /// Path to the to be created project folder
    /// [default = current working directory.]
    #[arg(short, long, required = false)]
    pub path: PathBuf,
}
