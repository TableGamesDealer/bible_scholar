use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableCommentaries {
    commentaries: Vec<Commentary>,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
struct Commentary {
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
