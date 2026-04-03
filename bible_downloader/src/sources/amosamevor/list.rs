use serde::{Deserialize, Serialize};

use crate::core::traits::ApiResponse;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubContentItem {
    pub name: String,
    pub download_url: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubDirectory {
    #[serde(flatten)]
    pub items: Vec<GitHubContentItem>,
}

impl ApiResponse for GitHubDirectory {}
impl GitHubContentItem {
    pub fn to_normalized(&self) -> crate::core::models::NormalizedItem {
        let filename = &self.name;
        let base_name = filename.trim_end_matches(".json").trim().to_string();
        let id = base_name.to_lowercase().replace(' ', "-").replace('®', "");
        crate::core::models::NormalizedItem {
            source_id: "amosamevor".to_string(),
            id,
            english_name: base_name.clone(),
            name: base_name.clone(),
            language_english_name: "English".to_string(),
            short_name: None,
            complete_url: self.download_url.clone(),
            list_books_url: String::new(),
        }
    }
}
