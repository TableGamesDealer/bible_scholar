use serde::{Deserialize, Serialize};

use crate::cache::ApiCache;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableTranslations {
    translations: Vec<Translation>,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
struct Translation {
    id: String,
    name: String,
    website: String,
    licenseUrl: String,
    shortName: String,
    englishName: String,
    language: String,
    textDirection: String,
    sha256: String,
    availableFormats: Vec<String>,
    listOfBooksApiLink: String,
    completeTranslationApiLink: String,
    numberOfBooks: u32,
    totalNumberOfChapters: u32,
    totalNumberOfVerses: u32,
    languageName: String,
    languageEnglishName: String,
}
pub async fn translation_get_list_action(
    list_available_languages: bool,
    filter_by_languages: Option<String>,
    show_book_url: bool,
    show_book_id: bool,
    show_book_language: bool,
) {
    let cache = ApiCache::new().unwrap();

    let mut available_translations: BibleApiResponseAvailableTranslations = cache
        .get_or_fetch(
            "available_translations",
            "https://bible.helloao.org/api/available_translations.json",
            None,
        )
        .await
        .unwrap();
    available_translations.translations.sort_by_key(|item| {
        (
            item.languageEnglishName.to_lowercase(),
            item.englishName.to_lowercase(),
        )
    });
    if list_available_languages {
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
        if let Some(string) = filter_by_languages {
            available_translations.translations.retain(|translation| {
                let lang = translation.languageEnglishName.to_lowercase();
                string.to_lowercase().contains(&lang)
            });
        }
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
