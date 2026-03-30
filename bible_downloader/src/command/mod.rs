use crate::import::get_bible;
use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

use crate::list::get_list_action;

#[derive(Parser, Debug)]
#[command(
    version,
    about,long_about = None,
    long_about = "A CLI to install and automate the creation of study workspaces."
)]
#[command(propagate_version = true)]
pub struct Args {
    #[command(subcommand)]
    command: Commands,
    #[arg(short, long, default_value_t = true)]
    bool: bool,
}
#[derive(ValueEnum, Debug, Clone)]
pub enum Choose {
    Translation,
    Dataset,
    Commentary,
}
#[derive(Subcommand, Debug)]
enum Commands {
    /// Initalize the bible_scholar project folder
    Init {
        /// Path to the to be created project folder
        /// [default = current working directory.]
        #[arg(short, long, required = false)]
        path: PathBuf,
    },
    /// List available Translations / Commentaries / Datasets
    List {
        #[arg(short, long, required = false)]
        types: Choose,
        #[arg(short, long, required = false)]
        source: bool,
        #[arg(
            short = 'a',
            long,
            required = false,
            conflicts_with = "filter_by_languages"
        )]
        list_available_languages: bool,
        #[arg(
            short = 'f',
            long,
            required = false,
            conflicts_with = "list_available_languages",
            help = "list desired languages ex: english/russian/spanish"
        )]
        filter_by_languages: Option<String>,
        #[arg(
            short = 'l',
            long,
            required = false,
            conflicts_with = "list_available_languages"
        )]
        show_book_language: bool,
        #[arg(
            short = 'u',
            long,
            required = false,
            conflicts_with = "list_available_languages"
        )]
        show_book_url: bool,
        #[arg(
            short = 'i',
            long,
            required = false,
            conflicts_with = "list_available_languages"
        )]
        show_book_id: bool,
    },
    /// Download + format from remote sources (helloao, others later)
    Import {
        /// Choose which to get
        #[arg(short, long, required = false)]
        choose: Choose,
        /// Choose which source to get from [TODO: does nothing]
        #[arg(short, long, required = false)]
        source: bool,
        /// ID to get specific translation
        #[arg(short, long, required = true)]
        translation_id: String,
        /// Where to save the file to
        #[arg(short, long, required = false)]
        output_path: String,
        /// Choose what to format as
        #[arg(short, long, required = false)]
        format: bool,
        /// Overwrite destination file
        #[arg(short = 'F', long, required = false)]
        force_overwrite: bool,
    },
    /// Re-format already downloaded raw JSON
    Format {},
    /// Create virtual views (monofile, book, chapter)
    Workspace {},
    /// Merge user edits/notes from workspace back to storage
    Sync {},
    /// Export to other formats (usfm, json, epub, etc. — future)
    Export {},
    /// Show details about an installed translation
    Info {},
    /// Remove cached JSON or broken files
    Clean {},
    // /// Foo Bar Baz
    // Translations {
    //     #[command(subcommand)]
    //     translations_action: TranslationAction,
    // },
    //  /// Foo Bar Baz
    //  Commentaries {
    //      #[command(subcommand)]
    //      commentary_action: CommentaryAction,
    //  },
    //  /// Foo Bar Baz
    //  Datasets {
    //      #[command(subcommand)]
    //      dataset_action: DatasetAction,
    //  },
}
#[allow(unused)]
pub async fn resolve_args(args: Args) {
    match args.command {
        Commands::Init { path } => todo!(),
        Commands::List {
            types,
            source,
            list_available_languages,
            filter_by_languages,
            show_book_language,
            show_book_url,
            show_book_id,
        } => {
            get_list_action(
                types,
                source,
                list_available_languages,
                filter_by_languages,
                show_book_url,
                show_book_id,
                show_book_language,
            )
            .await
        }
        Commands::Import {
            choose: types,
            source,
            translation_id,
            output_path,
            format,
            force_overwrite,
        } => {
            get_bible(translation_id, output_path, format, force_overwrite).await;
        }
        Commands::Format {} => todo!(),
        Commands::Workspace {} => todo!(),
        Commands::Sync {} => todo!(),
        Commands::Export {} => todo!(),
        Commands::Info {} => todo!(),
        Commands::Clean {} => todo!(),
    }
}
