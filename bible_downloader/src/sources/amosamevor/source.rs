use super::*;
/* Here is some manual foolery. Amosamevor bibles are stored as flat json.
the only way that we can reliably procure them without losing the order is
to manually parse as value. Serde is unavailable to parse them, as it scrambles
even when useing serde_json + feature preserve_order
There has to be a better way, but this works as intended for now. */
const VERSIONS_BASE: &str = "https://api.github.com/repos/Amosamevor/Bible-json/contents/versions";
#[derive(Debug, Clone, Copy)]
pub struct AmosamevorSource;
impl AmosamevorSource {
    const INDEX_CACHE_KEY: &str = "amosamevor_full_index";
    async fn build_or_get_full_index(&self) -> Result<Vec<NormalizedItem>> {
        let cache = ApiCache::new()?;
        // Try cached index first (long TTL)
        if let Ok(Some(index)) = cache
            .load_from_disk::<Vec<NormalizedItem>>(&cache.get_cache_path(Self::INDEX_CACHE_KEY))
            .await
        {
            println!(
                "Using cached amosamevor index ({} translations)",
                index.get_data().len()
            );
            return Ok(index.get_data().clone());
        }
        println!("Building fresh amosamevor index... (this may take a moment)");
        let langs: GitHubDir =
            GitHubDir::get("amosamevor_translations", VERSIONS_BASE, None).await?;
        let lang_items: Vec<_> = langs
            .into_items()
            .into_iter()
            .filter(|item| !item.name.contains('.') && item.name.len() <= 5)
            .collect();
        let mut all_translations = Vec::new();
        for lang_item in lang_items {
            let lang = &lang_item.name;
            let lang_url = format!("{}/{}", VERSIONS_BASE, lang);
            let normalized: Vec<NormalizedItem> = GitHubDir::get(
                &format!("amosamevor_{}_translations", lang),
                &lang_url,
                None,
            )
            .await?
            .into_items()
            .into_iter()
            .filter(|item| item.name.ends_with(".json"))
            .map(|item| {
                let base_name = item.name.trim_end_matches(".json").trim().to_string();
                NormalizedItem {
                    source_id: self.id().to_string(),
                    id: format!(
                        "amosamevor-{}-{}",
                        lang,
                        Self::slugify_amosamevor(&base_name)
                    ),
                    english_name: base_name.clone(),
                    name: base_name,
                    language_english_name: Self::language_code_to_english(lang),
                    short_name: None,
                    original_filename: item.name.trim_end_matches(".json").to_string(),
                    raw_download_url: item.download_url.clone().unwrap_or_default(),
                    complete_url: item.download_url.clone().unwrap_or_default(),
                    list_books_url: String::new(),
                }
            })
            .collect();
            all_translations.extend(normalized);
        }
        // Save the full index with long TTL
        cache
            .save_to_disk::<Vec<NormalizedItem>>(
                &cache.get_cache_path(Self::INDEX_CACHE_KEY),
                &all_translations,
            )
            .await
            .map_err(|e| anyhow::anyhow!("Failed to cache index: {}", e))?;
        println!(
            "Built and cached amosamevor index with {} translations",
            all_translations.len()
        );
        Ok(all_translations)
    }
    pub fn slugify_amosamevor(name: &str) -> String {
        name.to_lowercase()
            .replace(
                [
                    ' ', '®', '’', '\'', '(', ')', '&', '#', '.', ':', '–', '—', ',',
                ],
                "-",
            )
            .replace("--", "-")
            .trim_matches('-')
            .to_string()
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
}
impl BibleSource for AmosamevorSource {
    fn id(&self) -> &'static str {
        "amosamevor"
    }
    fn name(&self) -> &'static str {
        "Amosamevor Bible JSON (&selfMulti-language)"
    }
    async fn list_translations(&self) -> Result<Vec<NormalizedItem>> {
        let lang_items: Vec<_> = GitHubDir::get("amosamevor_versions", VERSIONS_BASE, None)
            .await?
            .into_items()
            .into_iter()
            .filter(|item| !item.name.contains('.') && item.name.len() <= 5)
            .collect();
        let mut all_translations = Vec::new();
        for lang_item in lang_items {
            let lang = &lang_item.name;
            all_translations.extend(
                GitHubDir::get(
                    &format!("amosamevor_{}_translations", lang),
                    &format!("{}/{}", VERSIONS_BASE, lang),
                    None,
                )
                .await?
                .into_items()
                .into_iter()
                // .filter(|item| item.name.ends_with(".json"))
                .map(|item| item.to_normalized(self.id(), lang))
                .collect::<Vec<NormalizedItem>>(),
            );
        }
        println!("Length of Asmon list: {}", all_translations.len());
        Ok(all_translations)
    }
    async fn list_commentaries(&self) -> Result<Vec<NormalizedItem>> {
        Result::Err(anyhow::Error::msg(""))
    }
    async fn list_datasets(&self) -> Result<Vec<NormalizedItem>> {
        Result::Err(anyhow::Error::msg(""))
    }
    // In AmosamevorSource::fetch_complete_translation
    async fn fetch_complete_translation(
        &self,
        import_args: &ImportArgs,
    ) -> Result<MasterCompleteTranslation> {
        let id = &import_args.translation_id;
        let binding = self.build_or_get_full_index().await?;
        let item = binding
            .iter()
            .find(|i| i.id == *id)
            .ok_or_else(|| anyhow::anyhow!("Translation not found: {}", id))?;
        println!("Resolved: {} → {}", id, item.original_filename);
        // here is the foolery where we have to directly parse the json blob
        let mut master: MasterCompleteTranslation = AmosamevorBible::from_raw_json(
            ApiCache::new()?
                .get_or_fetch_raw_text(
                    &format!("amosamevor_{}", id.replace('-', "_")),
                    &item.raw_download_url,
                    None,
                )
                .await?,
        )?
        .into();
        master.translation.id = id.clone();
        master.translation.name = format!(
            "{} ({})",
            item.original_filename, item.language_english_name
        );
        master.translation.short_name = item.short_name.clone().unwrap_or_else(|| "AV".to_string());
        // master.translation.language = /* extract from id or store it */;
        master.translation.language_english_name = item.language_english_name.clone();
        Ok(master)
    }
    fn supports_feature(&self, feature: SourceFeature) -> bool {
        matches!(feature, SourceFeature::Translations)
    }
}
