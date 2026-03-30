use crate::helloao_api::{
    BibleApiResponseAvailableCommentaries, BibleApiResponseAvailableDatasets,
    BibleApiResponseAvailableTranslations,
};
use crate::{cache::ApiCache, command::Choose};

pub async fn get_list_action(
    types: Choose,
    _source: bool,
    list_available_languages: bool,
    filter_by_languages: Option<String>,
    show_book_url: bool,
    show_book_id: bool,
    show_book_language: bool,
) {
    let cache = ApiCache::new().unwrap();
    match types {
        Choose::Translation => {
            let mut available_translations: BibleApiResponseAvailableTranslations = cache
                .get_or_fetch(
                    "available_translations",
                    "https://bible.helloao.org/api/available_translations.json",
                    None,
                )
                .await
                .unwrap();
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
        Choose::Dataset => {
            // TODO: Fix some better logic here. TBD LATER.
            let available_datasets: BibleApiResponseAvailableDatasets = cache
                .get_or_fetch(
                    "available_datasets",
                    "https://bible.helloao.org/api/available_datasets.json",
                    None,
                )
                .await
                .unwrap();
            println!("{:?}", available_datasets);
        }
        Choose::Commentary => {
            // TODO: Fix some better logic here. TBD LATER.
            let available_commentaries: BibleApiResponseAvailableCommentaries = cache
                .get_or_fetch(
                    "available_commentaries",
                    "https://bible.helloao.org/api/available_commentaries.json",
                    None,
                )
                .await
                .unwrap();
            println!("{:?}", available_commentaries);
        }
    }
}
