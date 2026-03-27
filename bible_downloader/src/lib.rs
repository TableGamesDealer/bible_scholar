pub mod cache;

use clap::{Parser, Subcommand};
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    command: Commands,
    #[arg(short, long, default_value_t = true)]
    bool: bool,
}
#[derive(Subcommand, Debug)]
enum Commands {
    Translations {
        #[command(subcommand)]
        translations_action: TranslationAction,
    },
    Commentaries {
        #[command(subcommand)]
        commentary_action: CommentaryAction,
    },
    Datasets {
        #[command(subcommand)]
        dataset_action: DatasetAction,
    },
}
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
#[derive(Subcommand, Debug)]
pub enum CommentaryAction {
    List,
    Books {/* ... */},
    Chapter {/* ... */},
    Profiles {/* list profiles */},
    Profile {/* get specific profile */},
}
#[derive(Subcommand, Debug)]
pub enum DatasetAction {
    List,
    Books {/* ... */},
    Chapter {/* ... */},
}
#[allow(unused)]
pub async fn resolve_args(args: Args) {
    match args.command {
        Commands::Translations {
            translations_action,
        } => resolve_translation_action(translations_action).await,
        Commands::Commentaries { commentary_action } => {
            resolve_commentary_action(commentary_action).await
        }
        Commands::Datasets { dataset_action } => resolve_dataset_action(dataset_action).await,
    }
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
            let mut available_translations: BibleApiResponseAvailableTranslations =
                reqwest::get("https://bible.helloao.org/api/available_translations.json")
                    .await
                    .expect("Request error")
                    .json()
                    .await
                    .expect("JSON parse error");
            available_translations.translations.sort_by_key(|item| {
                (
                    item.languageEnglishName.to_lowercase(),
                    item.englishName.to_lowercase(),
                )
            });
            println!("Got here 1!");
            if list_available_languages {
                println!("Got here 2!");
                available_translations
                    .translations
                    .dedup_by_key(|x| x.languageEnglishName.clone());
                let languages = available_translations
                    .translations
                    .iter()
                    .map(|x| x.languageEnglishName.clone())
                    .collect::<Vec<_>>()
                    .join("\n");
                println!("{}", languages)
            } else {
                println!("Got here 3!");
                if let Some(string) = filter_by_languages {
                    println!("Got here 4!");
                    available_translations.translations.retain(|translation| {
                        let lang = translation.languageEnglishName.to_lowercase();
                        string.to_lowercase().contains(&lang)
                    });
                }
                println!(
                    "Got here 5! len: {}",
                    available_translations.translations.len()
                );
                let to_print = available_translations
                    .translations
                    .iter()
                    .map(|x| {
                        let mut string = "".to_string();
                        if show_book_language {
                            string = format!("Language: {}", &x.languageEnglishName);
                        }
                        if show_book_id && string.is_empty() {
                            string = format!("id: {}", &x.id);
                        } else if show_book_id {
                            string = format!("{} | id: {}", string, &x.id);
                        }
                        if string.is_empty() {
                            string = format!("bible_name: {}", &x.englishName);
                        } else {
                            string = format!("{} | bible_name: {}", string, &x.englishName);
                        }
                        if show_book_url {
                            string = format!(
                                "{} | book_url: https://bible.helloao.org{}",
                                string, &x.completeTranslationApiLink
                            );
                        }
                        string
                    })
                    .collect::<Vec<String>>()
                    .join("\n");
                println!("{}", to_print);
            }
        }
        TranslationAction::Books { translation } => todo!(),
        TranslationAction::Chapter {
            translation,
            book,
            chapter,
        } => todo!(),
    }
}
#[allow(unused)]
pub async fn resolve_commentary_action(commentary_action: CommentaryAction) {
    todo!()
}
#[allow(unused)]
pub async fn resolve_dataset_action(dataset_action: DatasetAction) {
    todo!()
}
use serde::Deserialize;
#[derive(Deserialize, Debug)]
#[allow(non_snake_case, unused)]
struct Translation {
    id: String,
    name: String,
    shortName: String,
    englishName: String,
    language: String,
    languageName: String,
    languageEnglishName: String,
    website: String,
    licenseUrl: String,
    textDirection: String,
    sha256: String,
    availableFormats: Vec<String>,
    listOfBooksApiLink: String,
    completeTranslationApiLink: String,
    numberOfBooks: u32,
    totalNumberOfChapters: u32,
    totalNumberOfVerses: u32,
}
#[derive(Deserialize, Debug)]
struct BibleApiResponseAvailableTranslations {
    translations: Vec<Translation>,
}
