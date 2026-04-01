use super::*;
use crate::{
    core::traits::{ApiResponse, FormatResponse},
    sources::helloao::api::{
        BibleApiResponseAvailableCommentaries, BibleApiResponseAvailableDatasets,
        BibleApiResponseAvailableTranslations,
    },
};
use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
#[derive(Parser, Debug)]
/// Arguments for the list command
pub struct ListArgs {
    #[arg(short, long, required = false)]
    pub choose: Choose,
    #[arg(short, long, required = false)]
    pub source: bool,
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
#[allow(clippy::too_many_arguments)]
pub async fn get_list(list_args: &ListArgs) -> Result<()> {
    match list_args.choose {
        Choose::Translation => BibleApiResponseAvailableTranslations::get(
            "available_translations",
            "https://bible.helloao.org/api/available_translations.json",
            None,
        )
        .await?
        .resolve(list_args),
        Choose::Dataset => BibleApiResponseAvailableDatasets::get(
            "available_datasets",
            "https://bible.helloao.org/api/available_datasets.json",
            None,
        )
        .await?
        .resolve(list_args),

        Choose::Commentary => BibleApiResponseAvailableCommentaries::get(
            "available_commentaries",
            "https://bible.helloao.org/api/available_commentaries.json",
            None,
        )
        .await?
        .resolve(list_args),
    }
}
