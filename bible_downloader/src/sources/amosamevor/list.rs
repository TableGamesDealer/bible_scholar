use crate::core::{models::NormalizedItem, traits::ApiResponse};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GitHubDir(pub Vec<GitHubContentItem>);
impl ApiResponse for GitHubDir {}
impl GitHubDir {
    pub fn into_items(self) -> Vec<GitHubContentItem> {
        self.0
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubContentItem {
    pub name: String,
    #[serde(default)]
    pub download_url: Option<String>,
    #[serde(flatten)]
    pub _extra: serde_json::Value,
}
impl GitHubContentItem {
    pub fn to_normalized(&self, source_id: &str, language_code: &str) -> NormalizedItem {
        let base_name = self.name.trim_end_matches(".json").trim().to_string();
        let id = base_name
            .to_lowercase()
            .replace([' ', '®', '’', '\'', '(', ')', '&', '#', '.'], "-")
            .replace("--", "-")
            .trim_matches('-')
            .to_string();
        let full_id = format!("amosamevor-{}-{}", language_code, id);
        NormalizedItem {
            source_id: source_id.to_string(),
            id: full_id,
            english_name: base_name.clone(),
            name: base_name,
            language_english_name: language_code_to_english(language_code),
            short_name: None,
            complete_url: self.download_url.clone().unwrap(),
            list_books_url: String::new(),
        }
    }
}
pub fn language_code_to_english(code: &str) -> String {
    match code.to_lowercase().as_str() {
        "en" => "English".into(),
        "es" => "Spanish".into(),
        "de" => "German".into(),
        "fr" => "French".into(),
        "zh" => "Chinese".into(),
        "pt" => "Portuguese".into(),
        "ru" => "Russian".into(),
        "it" => "Italian".into(),
        "ko" => "Korean".into(),
        "ar" => "Arabic".into(),
        "he" => "Hebrew".into(),
        "af" => "Afrikaans".into(),
        _ => code.to_uppercase(),
    }
}
