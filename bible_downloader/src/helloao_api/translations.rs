use serde::{Deserialize, Serialize};

use crate::traits::{ApiResponse, FormatResponse, GetEnglishName};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableTranslations {
    pub translations: Vec<Translation>,
}
impl ApiResponse for BibleApiResponseAvailableTranslations {}
impl FormatResponse for BibleApiResponseAvailableTranslations {
    type Doot = Translation;

    fn get_vec(&mut self) -> &mut Vec<Self::Doot> {
        &mut self.translations
    }
    fn what_am_i() -> &'static str {
        "Translation"
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
pub struct Translation {
    pub id: String,
    pub name: String,
    pub website: String,
    pub licenseUrl: String,
    pub shortName: String,
    pub englishName: String,
    pub language: String,
    pub textDirection: String,
    pub sha256: String,
    pub availableFormats: Vec<String>,
    pub listOfBooksApiLink: String,
    pub completeTranslationApiLink: String,
    pub numberOfBooks: u32,
    pub totalNumberOfChapters: u32,
    pub totalNumberOfVerses: u32,
    pub languageName: String,
    pub languageEnglishName: String,
}
impl GetEnglishName for Translation {
    fn get_english_name(&self) -> String {
        self.englishName.clone()
    }

    fn get_language_english_name(&self) -> String {
        self.languageEnglishName.clone()
    }

    fn get_id(&self) -> String {
        self.id.clone()
    }

    fn get_url(&self) -> String {
        self.completeTranslationApiLink.clone()
    }
}
