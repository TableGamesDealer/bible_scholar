use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableDatasets {
    datasets: Vec<Dataset>,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
struct Dataset {
    id: String,
    name: String,
    website: String,
    licenseUrl: String,
    licenseNotes: String,
    englishName: String,
    language: String,
    textDirection: String,
    sha256: String,
    availableFormats: Vec<String>,
    listOfBooksApiLink: String,
    numberOfBooks: u32,
    totalNumberOfChapters: u32,
    totalNumberOfVerses: u32,
    totalNumberOfReferences: u32,
    languageName: String,
    languageEnglishName: String,
}
