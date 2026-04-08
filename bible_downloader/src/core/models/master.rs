use serde::{Deserialize, Serialize};
use serde_json::{Value, to_string_pretty};
use std::fmt::Display;
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// Complete translation from Master API
pub struct MasterCompleteTranslation {
    pub translation: MasterTranslation,
    pub books: Vec<MasterBook>,
}
impl Display for MasterCompleteTranslation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", to_string_pretty(self).unwrap())
    }
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// translation from Master API
pub struct MasterTranslation {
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
/// translation from Master API
pub struct MasterBook {
    pub id: String,
    pub name: String,
    pub common_name: String,
    pub title: String,
    pub order: i64,
    pub number_of_chapters: i64,
    pub total_number_of_verses: i64,
    pub chapters: Vec<MasterChapter>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// chapter from Master API
pub struct MasterChapter {
    pub number_of_verses: i64,
    pub this_chapter_audio_links: MasterThisChapterAudioLinks,
    pub chapter: MasterChapter2,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// this chapter audio links from Master API
pub struct MasterThisChapterAudioLinks {}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// chapter 2 from Master API
pub struct MasterChapter2 {
    pub number: i64,
    pub content: Vec<MasterContent>,
    pub footnotes: Vec<MasterFootnote>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// content from Master API
pub struct MasterContent {
    #[serde(rename = "type")]
    pub type_field: String,
    pub number: Option<i64>,
    #[serde(default)]
    pub content: Vec<Value>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// footnote from Master API
pub struct MasterFootnote {
    pub note_id: i64,
    pub caller: String,
    pub text: String,
    pub reference: MasterReference,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(unused)]
#[serde(rename_all = "camelCase")]
/// reference from Master API
pub struct MasterReference {
    pub chapter: i64,
    pub verse: i64,
}
