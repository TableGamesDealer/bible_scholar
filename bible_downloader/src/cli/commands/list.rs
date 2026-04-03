use super::*;
use crate::core::{models::NormalizedList, registry::SourceRegistry};
use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
#[derive(Parser, Debug)]
/// Arguments for the list command
pub struct ListArgs {
    #[arg(short, long, required = false)]
    pub choose: Choose,
    #[arg(short, long, default_value = "helloao")]
    pub source: String,
    #[arg(
        short = 'a',
        long,
        required = false,
        conflicts_with = "filter_by_languages"
    )]
    /// Filter output with desired languages <english/Russian/GREEK>
    pub list_available_languages: bool,
    #[arg(
        short = 'f',
        long,
        required = false,
        conflicts_with = "list_available_languages",
        help = "list desired languages ex: english/russian/spanish"
    )]
    pub filter_by_languages: Option<String>,
    #[arg(
        short = 'l',
        long,
        required = false,
        conflicts_with = "list_available_languages"
    )]
    pub show_book_language: bool,
    #[arg(
        short = 'u',
        long,
        required = false,
        conflicts_with = "list_available_languages"
    )]
    pub show_book_url: bool,
    #[arg(
        short = 'i',
        long,
        required = false,
        conflicts_with = "list_available_languages"
    )]
    pub show_book_id: bool,
    #[arg(
            short = 'p',
            long,
            required = false,
            // conflicts_with = "list_available_languages"
        )]
    pub print_to_stdout: bool,
    #[arg(
        short = 'k',
        long,
        required = false,
        conflicts_with = "list_available_languages",
        default_value_t = false
    )]
    pub keep_format: bool,
    #[arg(
        short = 'o',
        long,
        required = false,
        conflicts_with = "list_available_languages"
    )]
    pub output_path: Option<PathBuf>,
    /// Overwrite destination file
    #[arg(short = 'F', long, required = false)]
    pub force_overwrite: bool,
}
impl WriteArgs for ListArgs {
    fn try_get_path(&self) -> Option<PathBuf> {
        self.output_path.clone()
    }
    fn get_force_overwrite(&self) -> bool {
        self.force_overwrite
    }
    fn get_format(&self) -> bool {
        self.keep_format
    }
    fn get_print(&self) -> bool {
        self.print_to_stdout
    }
}
/// Returns a list of desired items
pub async fn get_list(list_args: &ListArgs, registry: &SourceRegistry) -> Result<()> {
    let source = registry
        .get(&list_args.source)
        .unwrap_or_else(|| registry.default_source());
    let output = match list_args.choose {
        Choose::Translation => source.list_translations(list_args),
        Choose::Dataset => source.list_datasets(list_args),
        Choose::Commentary => source.list_commentaries(list_args),
    }
    .await?
    .format_list(list_args);
    list_args.write_to(output)
}
