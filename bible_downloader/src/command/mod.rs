use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::{
    commentary::{CommentaryAction, resolve_commentary_action},
    dataset::{DatasetAction, resolve_dataset_action},
    translation::{TranslationAction, resolve_translation_action},
};

#[derive(Parser, Debug)]
#[command(
    version,
    about,
    long_about = "A CLI to install and automate the creation of study workspaces."
)]
pub struct Args {
    #[command(subcommand)]
    command: Commands,
    #[arg(short, long, default_value_t = true)]
    bool: bool,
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
    /// Foo Bar Baz
    Translations {
        #[command(subcommand)]
        translations_action: TranslationAction,
    },
    /// Foo Bar Baz
    Commentaries {
        #[command(subcommand)]
        commentary_action: CommentaryAction,
    },
    /// Foo Bar Baz
    Datasets {
        #[command(subcommand)]
        dataset_action: DatasetAction,
    },
}
#[allow(unused)]
pub async fn resolve_args(args: Args) {
    match args.command {
        Commands::Init { path } => todo!(),
        Commands::Translations {
            translations_action,
        } => resolve_translation_action(translations_action).await,
        Commands::Commentaries { commentary_action } => {
            resolve_commentary_action(commentary_action).await
        }
        Commands::Datasets { dataset_action } => resolve_dataset_action(dataset_action).await,
    }
}
