pub mod response_available_translations;
pub mod response_complete_translations;

use clap::Subcommand;

use crate::translation::{
    response_available_translations::translation_get_list_action,
    response_complete_translations::translation_get_complete_bible_action,
};

#[derive(Subcommand, Debug)]
pub enum TranslationAction {
    List {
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
    EntireBible {
        #[arg(short, long, required = true)]
        translation_id: String,
        #[arg(short, long, required = false)]
        output_path: String,
        #[arg(short, long, required = false)]
        format: bool,
        #[arg(short = 'F', long, required = false)]
        force_overwrite: bool,
    },
    Books {
        #[arg(short, long, required = true)]
        translation: String,
    },
    Chapter {
        #[arg(short, long, required = true)]
        translation: String,
        #[arg(short, long, required = true)]
        book: String,
        #[arg(short, long, required = true)]
        chapter: u32,
    },
}
#[allow(unused)]
pub async fn resolve_translation_action(translations_action: TranslationAction) {
    match translations_action {
        TranslationAction::List {
            list_available_languages,
            filter_by_languages,
            show_book_url,
            show_book_id,
            show_book_language,
        } => {
            translation_get_list_action(
                list_available_languages,
                filter_by_languages,
                show_book_url,
                show_book_id,
                show_book_language,
            )
            .await
        }
        TranslationAction::EntireBible {
            translation_id,
            output_path,
            format,
            force_overwrite,
        } => {
            translation_get_complete_bible_action(
                translation_id,
                output_path,
                format,
                force_overwrite,
            )
            .await;
        }
        TranslationAction::Books { translation } => todo!(),
        TranslationAction::Chapter {
            translation,
            book,
            chapter,
        } => todo!(),
    }
}
