use crate::cli::commands::ListArgs;
use crate::core::traits::GetEnglishName;
use crate::sources::helloao::api::{Commentary, Dataset, Translation};
use serde::{Deserialize, Serialize};

/// Common normalized representation for any Bible-related resource
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedItem {
    pub source_id: String,
    pub id: String,
    pub english_name: String,
    pub name: String,
    pub language_english_name: String,
    pub short_name: Option<String>, // only used by translations
    pub complete_url: String,
    pub list_books_url: String,
    pub original_filename: String,
    pub raw_download_url: String,
}

impl NormalizedItem {
    /// Unified formatting logic — no more copy-paste
    pub fn format_string(&self, list_args: &ListArgs) -> String {
        let mut s = String::new();

        if list_args.show_book_id {
            s.push_str(&format!("id: {}", self.id));
        }

        if list_args.show_book_language {
            if !s.is_empty() {
                s.push_str(" | ");
            }
            s.push_str(&format!("Lang: {}", self.language_english_name));
        }

        if !s.is_empty() {
            s.push_str(" | ");
        }
        s.push_str(&format!("name: {}", self.english_name));

        if list_args.show_book_url {
            s.push_str(&format!(" | url: {}", self.complete_url));
        }

        s
    }

    pub fn from_helloao_translation(trans: &Translation, source_id: &str) -> Self {
        Self {
            source_id: source_id.to_string(),
            id: trans.id.clone(),
            english_name: trans.englishName.clone(),
            name: trans.name.clone(),
            language_english_name: trans.languageEnglishName.clone(),
            short_name: Some(trans.shortName.clone()),
            complete_url: trans.completeTranslationApiLink.clone(),
            list_books_url: trans.listOfBooksApiLink.clone(),
            original_filename: trans.get_url().split("/").last().unwrap().into(),
            raw_download_url: trans.get_url(),
        }
    }

    pub fn from_helloao_commentary(comms: &Commentary, source_id: &str) -> Self {
        Self {
            source_id: source_id.to_string(),
            id: comms.id.clone(),
            english_name: comms.englishName.clone(),
            name: comms.name.clone(),
            language_english_name: comms.languageEnglishName.clone(),
            short_name: None,
            complete_url: comms.website.clone(),
            list_books_url: comms.listOfBooksApiLink.clone(),
            original_filename: comms.get_url().split("/").last().unwrap().into(),
            raw_download_url: comms.get_url(),
        }
    }

    pub fn from_helloao_dataset(datas: &Dataset, source_id: &str) -> Self {
        Self {
            source_id: source_id.to_string(),
            id: datas.id.clone(),
            english_name: datas.englishName.clone(),
            name: datas.name.clone(),
            language_english_name: datas.languageEnglishName.clone(),
            short_name: None,
            complete_url: datas.website.clone(),
            list_books_url: datas.listOfBooksApiLink.clone(),
            original_filename: datas.get_url().split("/").last().unwrap().into(),
            raw_download_url: datas.get_url(),
        }
    }
}
pub trait NormalizedList {
    fn format_list(&mut self, list_args: &ListArgs) -> String;
}

impl NormalizedList for Vec<NormalizedItem> {
    fn format_list(&mut self, list_args: &ListArgs) -> String {
        // Sort consistently: by language then name
        self.sort_by_key(|x| (x.language_english_name.clone(), x.name.clone()));

        self.iter()
            .map(|item| item.format_string(list_args))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
