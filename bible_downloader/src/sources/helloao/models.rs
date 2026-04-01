use std::fmt::Display;

use serde::{Deserialize, Serialize};
use serde_json::{Value, to_string_pretty};

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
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
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// translation from Helloao API
pub struct HelloaoTranslation {
    pub id: String,
    pub name: String,
    pub website: String,
    pub license_url: String,
    pub short_name: String,
    pub english_name: String,
    pub language: String,
    pub text_direction: String,
    pub sha256: String,
    pub available_formats: Vec<String>,
    pub list_of_books_api_link: String,
    pub complete_translation_api_link: String,
    pub number_of_books: i64,
    pub total_number_of_chapters: i64,
    pub total_number_of_verses: i64,
    pub language_name: String,
    pub language_english_name: String,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// translation from Helloao API
pub struct HelloaoBook {
    pub id: String,
    pub name: String,
    pub common_name: String,
    pub title: String,
    pub order: i64,
    pub number_of_chapters: i64,
    pub total_number_of_verses: i64,
    pub chapters: Vec<HelloaoChapter>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// chapter from Helloao API
pub struct HelloaoChapter {
    pub number_of_verses: i64,
    pub this_chapter_audio_links: HelloaoThisChapterAudioLinks,
    pub chapter: HelloaoChapter2,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// this chapter audio links from Helloao API
pub struct HelloaoThisChapterAudioLinks {}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// chapter 2 from Helloao API
pub struct HelloaoChapter2 {
    pub number: i64,
    pub content: Vec<HelloaoContent>,
    pub footnotes: Vec<HelloaoFootnote>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// content from Helloao API
pub struct HelloaoContent {
    #[serde(rename = "type")]
    pub type_field: String,
    pub number: Option<i64>,
    #[serde(default)]
    pub content: Vec<Value>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// footnote from Helloao API
pub struct HelloaoFootnote {
    pub note_id: i64,
    pub caller: String,
    pub text: String,
    pub reference: HelloaoReference,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// reference from Helloao API
pub struct HelloaoReference {
    pub chapter: i64,
    pub verse: i64,
}
