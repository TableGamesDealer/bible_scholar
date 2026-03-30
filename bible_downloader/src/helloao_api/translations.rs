use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableTranslations {
    pub translations: Vec<Translation>,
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
