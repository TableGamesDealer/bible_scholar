use serde::{Deserialize, Serialize};

use crate::sources::helloao::api::{Commentary, Dataset, Translation};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedTranslation {
    pub source_id: String,
    pub id: String,
    pub english_name: String,
    pub name: String,
    pub language_english_name: String,
    pub short_name: String,
    pub complete_url: String,
    pub list_books_url: String,
}
impl NormalizedTranslation {
    pub fn from_helloao(trans: &Translation, source_id: &str) -> Self {
        Self {
            source_id: source_id.to_string(),
            id: trans.id.clone(),
            english_name: trans.englishName.clone(),
            name: trans.name.clone(),
            language_english_name: trans.languageEnglishName.clone(),
            short_name: trans.shortName.clone(),
            complete_url: trans.completeTranslationApiLink.clone(),
            list_books_url: trans.listOfBooksApiLink.clone(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedCommentary {
    pub source_id: String,
    pub id: String,
    pub english_name: String,
    pub name: String,
    pub language_english_name: String,
    pub complete_url: String,
    pub list_books_url: String,
}
impl NormalizedCommentary {
    pub fn from_helloao(comms: &Commentary, source_id: &str) -> Self {
        Self {
            source_id: source_id.to_string(),
            id: comms.id.clone(),
            english_name: comms.englishName.clone(),
            name: comms.name.clone(),
            language_english_name: comms.languageEnglishName.clone(),
            complete_url: comms.website.clone(),
            list_books_url: comms.listOfBooksApiLink.clone(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedDataset {
    pub source_id: String,
    pub id: String,
    pub english_name: String,
    pub name: String,
    pub language_english_name: String,
    pub complete_url: String,
    pub list_books_url: String,
}
impl NormalizedDataset {
    pub fn from_helloao(datas: &Dataset, source_id: &str) -> Self {
        Self {
            source_id: source_id.to_string(),
            id: datas.id.clone(),
            english_name: datas.englishName.clone(),
            name: datas.name.clone(),
            language_english_name: datas.languageEnglishName.clone(),
            complete_url: datas.website.clone(),
            list_books_url: datas.listOfBooksApiLink.clone(),
        }
    }
}
