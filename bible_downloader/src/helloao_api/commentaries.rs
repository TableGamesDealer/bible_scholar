use serde::{Deserialize, Serialize};

use crate::traits::{ApiResponse, FormatResponse, GetEnglishName};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableCommentaries {
    commentaries: Vec<Commentary>,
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
    id: String,
    name: String,
    website: String,
    licenseUrl: String,
    licenseNotes: Option<String>,
    licenseNotice: Option<String>,
    englishName: String,
    language: String,
    textDirection: String,
    sha256: String,
    availableFormats: Vec<String>,
    listOfBooksApiLink: String,
    listOfProfilesApiLink: String,
    numberOfBooks: u32,
    totalNumberOfChapters: u32,
    totalNumberOfVerses: u32,
    totalNumberOfProfiles: u32,
    languageName: String,
    languageEnglishName: String,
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
