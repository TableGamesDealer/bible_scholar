// cli/args.rs
use crate::{cli::commands::*, core::registry::SourceRegistry};
use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
#[derive(Parser, Debug)]
#[command(
    version,
    about = "Bible Downloader & Study Workspace Manager",
    long_about = "CLI for downloading, formatting, and managing Bible translations, commentaries, and datasets from free APIs."
)]
#[command(propagate_version = true)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,
}
impl Args {
    pub async fn resolve_args(self, registry: SourceRegistry) -> Result<()> {
        self.command.resolve_command(registry).await
    }
}
#[derive(ValueEnum, Debug, Clone, PartialEq)]
pub enum Choose {
    Translation,
    Dataset,
    Commentary,
}
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Initialize a new bible_scholar study workspace
    Init(InitArgs),
    /// List available translations, commentaries, or datasets
    List(ListArgs),
    /// Download and format a complete translation (or other resource)
    Import(ImportArgs),
    /// Re-format already downloaded raw JSON files
    Format(FormatArgs),
    /// Create virtual study views (single file, per-book, per-chapter, etc.)
    Workspace(WorkspaceArgs),
    /// Sync user notes/edits from workspace back to main storage
    Sync(SyncArgs),
    /// Export to other formats (USFM, EPUB, JSON, etc.)
    Export(ExportArgs),
    /// Show detailed information about an installed resource
    Info(InfoArgs),
    /// Clean cache or corrupted files
    Clean(CleanArgs),
}
impl Commands {
    pub async fn resolve_command(self, registry: SourceRegistry) -> Result<()> {
        match self {
            Commands::Init(args) => run_init(args).await,
            Commands::List(args) => get_list(&args, &registry).await,
            Commands::Import(args) => get_bible(args, registry).await,
            Commands::Format(args) => run_format(args).await,
            Commands::Workspace(args) => run_workspace(args).await,
            Commands::Sync(args) => run_sync(args).await,
            Commands::Export(args) => run_export(args).await,
            Commands::Info(args) => run_info(args).await,
            Commands::Clean(args) => run_clean(args).await,
        }
    }
}
