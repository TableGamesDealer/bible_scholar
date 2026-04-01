use std::fmt::Display;

use serde::{Deserialize, Serialize};
use serde_json::{Value, to_string_pretty};

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
#[serde(rename = "CompleteTranslations")]
/// Complete translation from Helloao API
pub struct HelloaoCompleteTranslation {
    pub translation: HelloaoTranslation,
    pub books: Vec<HelloaoBook>,
}

impl Display for HelloaoCompleteTranslation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", to_string_pretty(self).unwrap())
    }
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
#[serde(rename = "Translation")]
/// translation from Helloao API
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
    pub numberOfBooks: i64,
    pub totalNumberOfChapters: i64,
    pub totalNumberOfVerses: i64,
    pub languageName: String,
    pub languageEnglishName: String,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
#[serde(rename = "Book")]
/// translation from Helloao API
pub struct HelloaoBook {
    pub id: String,
    pub name: String,
    pub commonName: String,
    pub title: String,
    pub order: i64,
    pub numberOfChapters: i64,
    pub totalNumberOfVerses: i64,
    pub chapters: Vec<HelloaoChapter>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
#[serde(rename = "Chapter")]
/// chapter from Helloao API
pub struct HelloaoChapter {
    pub numberOfVerses: i64,
    pub thisChapterAudioLinks: HelloaoThisChapterAudioLinks,
    pub chapter: HelloaoChapter2,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
#[serde(rename = "ThisChapterAudioLinks")]
/// this chapter audio links from Helloao API
pub struct HelloaoThisChapterAudioLinks {}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
#[serde(rename = "Chapter2")]
/// chapter 2 from Helloao API
pub struct HelloaoChapter2 {
    pub number: i64,
    pub content: Vec<HelloaoContent>,
    pub footnotes: Vec<HelloaoFootnote>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
#[serde(rename = "Content")]
/// content from Helloao API
pub struct HelloaoContent {
    #[serde(rename = "type")]
    pub typeField: String,
    pub number: Option<i64>,
    #[serde(default)]
    pub content: Vec<Value>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
#[serde(rename = "Footnote")]
/// footnote from Helloao API
pub struct HelloaoFootnote {
    pub noteId: i64,
    pub caller: String,
    pub text: String,
    pub reference: HelloaoReference,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
#[serde(rename = "Reference")]
/// reference from Helloao API
pub struct HelloaoReference {
    pub chapter: i64,
    pub verse: i64,
}
