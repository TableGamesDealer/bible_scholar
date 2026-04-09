use super::*;
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableTranslations {
    pub translations: Vec<HelloaoTranslation>,
}
impl ApiResponse for BibleApiResponseAvailableTranslations {}
impl FormatResponse for BibleApiResponseAvailableTranslations {
    type Doot = HelloaoTranslation;
    fn get_vec(&mut self) -> &mut Vec<Self::Doot> {
        &mut self.translations
    }
    fn what_am_i() -> &'static str {
        "Translation"
    }
    fn what_souce_am_i_from() -> &'static str {
        "helloao"
    }
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
pub struct HelloaoTranslation {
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
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableCommentaries {
    pub commentaries: Vec<HelloaoCommentary>,
}
impl ApiResponse for BibleApiResponseAvailableCommentaries {}
impl FormatResponse for BibleApiResponseAvailableCommentaries {
    type Doot = HelloaoCommentary;
    fn get_vec(&mut self) -> &mut Vec<Self::Doot> {
        &mut self.commentaries
    }
    fn what_am_i() -> &'static str {
        "Commentary"
    }
    fn what_souce_am_i_from() -> &'static str {
        "helloao"
    }
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
pub struct HelloaoCommentary {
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
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableDatasets {
    pub datasets: Vec<HelloaoDataset>,
}
impl ApiResponse for BibleApiResponseAvailableDatasets {}
impl FormatResponse for BibleApiResponseAvailableDatasets {
    type Doot = HelloaoDataset;
    fn get_vec(&mut self) -> &mut Vec<Self::Doot> {
        &mut self.datasets
    }
    fn what_am_i() -> &'static str {
        "Dataset"
    }
    fn what_souce_am_i_from() -> &'static str {
        "helloao"
    }
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
pub struct HelloaoDataset {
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
impl GetFromAPI for HelloaoBible {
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
