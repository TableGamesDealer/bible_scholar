// sources/amosamevor/models.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubContentItem {
    pub name: String, // e.g. "NEW INTERNATIONAL VERSION.json"
    pub download_url: String, // raw URL
                      // other fields like size, sha ignored for now
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubDirectory {
    #[serde(flatten)]
    pub items: Vec<GitHubContentItem>, // GitHub returns array directly
}

// Helper to normalize filename → clean id and display name
impl GitHubContentItem {
    pub fn to_normalized(&self) -> crate::core::models::NormalizedItem {
        let filename = &self.name;
        let base_name = filename.trim_end_matches(".json").trim().to_string();

        // Create a URL-safe id (replace spaces with -, remove special chars if needed)
        let id = base_name.to_lowercase().replace(' ', "-").replace('®', ""); // strip trademark symbol for cleanliness

        crate::core::models::NormalizedItem {
            source_id: "amosamevor".to_string(),
            id,
            english_name: base_name.clone(),
            name: base_name.clone(),
            language_english_name: "English".to_string(),
            short_name: None, // could parse if metadata added later
            complete_url: self.download_url.clone(),
            list_books_url: String::new(),
        }
    }
}
