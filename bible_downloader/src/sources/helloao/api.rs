use crate::{core::traits::GetFromAPI, sources::helloao::models::HelloaoCompleteTranslation};

use super::*;
use serde::{Deserialize, Serialize};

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

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableCommentaries {
    pub commentaries: Vec<Commentary>,
}
impl ApiResponse for BibleApiResponseAvailableCommentaries {}
impl FormatResponse for BibleApiResponseAvailableCommentaries {
    type Doot = Commentary;

    fn get_vec(&mut self) -> &mut Vec<Self::Doot> {
        &mut self.commentaries
    }
    fn what_am_i() -> &'static str {
        "Commentary"
    }
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
pub struct Commentary {
    pub id: String,
    pub name: String,
    pub website: String,
    pub licenseUrl: String,
    pub licenseNotes: Option<String>,
    pub licenseNotice: Option<String>,
    pub englishName: String,
    pub language: String,
    pub textDirection: String,
    pub sha256: String,
    pub availableFormats: Vec<String>,
    pub listOfBooksApiLink: String,
    pub listOfProfilesApiLink: String,
    pub numberOfBooks: u32,
    pub totalNumberOfChapters: u32,
    pub totalNumberOfVerses: u32,
    pub totalNumberOfProfiles: u32,
    pub languageName: String,
    pub languageEnglishName: String,
}
impl GetEnglishName for Commentary {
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
        self.listOfBooksApiLink.clone()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableDatasets {
    pub datasets: Vec<Dataset>,
}
impl ApiResponse for BibleApiResponseAvailableDatasets {}
impl FormatResponse for BibleApiResponseAvailableDatasets {
    type Doot = Dataset;

    fn get_vec(&mut self) -> &mut Vec<Self::Doot> {
        &mut self.datasets
    }
    fn what_am_i() -> &'static str {
        "Dataset"
    }
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
pub struct Dataset {
    pub id: String,
    pub name: String,
    pub website: String,
    pub licenseUrl: String,
    pub licenseNotes: String,
    pub englishName: String,
    pub language: String,
    pub textDirection: String,
    pub sha256: String,
    pub availableFormats: Vec<String>,
    pub listOfBooksApiLink: String,
    pub numberOfBooks: u32,
    pub totalNumberOfChapters: u32,
    pub totalNumberOfVerses: u32,
    pub totalNumberOfReferences: u32,
    pub languageName: String,
    pub languageEnglishName: String,
}
impl GetEnglishName for Dataset {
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
        self.listOfBooksApiLink.clone()
    }
}
impl GetFromAPI for HelloaoCompleteTranslation {
    fn make_cache_key(translation_id: &str) -> String {
        format!("helloao_{}_translation", translation_id)
    }
    fn make_url(translation_id: &str) -> String {
        format!(
            "https://bible.helloao.org/api/{}/complete.json",
            translation_id
        )
    }
}
