use super::*;
/* Amosamevor is a github repo that we will first walk to determine the
available languages, then translations such that we can always pull a
fresh list. There is an API timeout if we spam this multiple times,
We should be wary not to get timed out. */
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
        // Create a clean, URL-safe ID while preserving readability
        let slug = base_name
            .to_lowercase()
            .replace(
                [
                    ' ', '®', '’', '\'', '(', ')', '&', '#', '.', ':', '–', '—', ',',
                ],
                "-",
            )
            .replace("--", "-")
            .replace("--", "-") // catch double replacements
            .replace("--", "-") // catch triple replacements
            .trim_matches('-')
            .to_string();
        let full_id = format!("amosamevor-{}-{}", language_code, slug);
        NormalizedItem {
            source_id: source_id.to_string(),
            id: full_id,
            english_name: base_name.clone(),
            name: self.name.clone(),
            language_english_name: AmosamevorSource::language_code_to_english(language_code),
            short_name: None,
            complete_url: self.download_url.clone().unwrap_or_default(),
            list_books_url: String::new(),
            original_filename: self.name.trim_end_matches(".json").to_string(),
            raw_download_url: self.download_url.clone().unwrap_or_default(),
        }
    }
}
