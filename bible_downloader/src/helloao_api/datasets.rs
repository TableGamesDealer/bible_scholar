use serde::{Deserialize, Serialize};

use crate::traits::{ApiResponse, FormatResponse, GetEnglishName};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableDatasets {
    datasets: Vec<Dataset>,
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
