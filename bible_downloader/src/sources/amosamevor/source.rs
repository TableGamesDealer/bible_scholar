use crate::{
    cli::commands::ImportArgs,
    core::{
        cache::ApiCache,
        master_models::MasterCompleteTranslation,
        models::NormalizedItem,
        provider::{BibleSource, BoxFuture},
        traits::ApiResponse,
    },
    sources::amosamevor::{list::GitHubDir, models::AmosamevorBible},
};
use anyhow::Result;
const VERSIONS_BASE: &str = "https://api.github.com/repos/Amosamevor/Bible-json/contents/versions";
#[derive(Debug, Clone, Copy)]
pub struct AmosamevorSource;
impl BibleSource for AmosamevorSource {
    fn id(&self) -> &'static str {
        "amosamevor"
    }
    fn name(&self) -> &'static str {
        "Amosamevor Bible JSON (Multi-language)"
    }
    fn list_translations<'a>(
        &'a self,
        _list_args: &'a crate::cli::commands::ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        Box::pin(async move {
            let langs: GitHubDir =
                GitHubDir::get("amosamevor_versions", VERSIONS_BASE, None).await?;
            let lang_items: Vec<_> = langs
                .into_items()
                .into_iter()
                .filter(|item| !item.name.contains('.') && item.name.len() <= 5)
                .collect();
            let mut all_translations = Vec::new();
            for lang_item in lang_items {
                let lang = &lang_item.name;
                let lang_url = format!("{}/{}", VERSIONS_BASE, lang);
                let translations: GitHubDir = GitHubDir::get(
                    &format!("amosamevor_{}_translations", lang),
                    &lang_url,
                    None,
                )
                .await?;
                let normalized: Vec<NormalizedItem> = translations
                    .into_items()
                    .into_iter()
                    .filter(|item| item.name.ends_with(".json"))
                    .map(|item| item.to_normalized(self.id(), lang))
                    .collect();
                all_translations.extend(normalized);
            }
            Ok(all_translations)
        })
    }
    fn list_commentaries<'a>(
        &'a self,
        _list_args: &'a crate::cli::commands::ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        Box::pin(async { Ok(vec![]) })
    }
    fn list_datasets<'a>(
        &'a self,
        _list_args: &'a crate::cli::commands::ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        Box::pin(async { Ok(vec![]) })
    }
    fn fetch_complete_translation<'a>(
        &'a self,
        import_args: &'a ImportArgs,
    ) -> BoxFuture<'a, Result<MasterCompleteTranslation>> {
        Box::pin(async move {
            let id = &import_args.translation_id;
            let parts: Vec<&str> = id.splitn(3, '-').collect();
            if parts.len() != 3 || parts[0] != "amosamevor" {
                return Err(anyhow::anyhow!(
                    "Invalid amosamevor id format. Expected: amosamevor-<lang>-<kebab-slug>"
                ));
            }
            let language = parts[1];
            let kebab_slug = parts[2];
            // Proper title-case + %20 encoding for GitHub raw URLs
            let filename = kebab_slug
                .split('-')
                .map(|word| {
                    let mut chars = word.chars();
                    match chars.next() {
                        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join("%20");
            let mut master: MasterCompleteTranslation = AmosamevorBible::from_raw_json(
                ApiCache::new()?
                    .get_or_fetch_raw_text(
                        &format!("amosamevor_complete_{}_{}", language, kebab_slug),
                        &format!(
                "https://raw.githubusercontent.com/Amosamevor/Bible-json/main/versions/{}/{}.json",
                language,
                filename.to_uppercase()
            ),
                        None,
                    )
                    .await?,
            )?
            .into();
            // Metadata overrides
            master.translation.id = id.clone();
            master.translation.name = format!(
                "{} ({})",
                filename.trim_end_matches(".json").replace("%20", " "),
                language.to_uppercase()
            );
            master.translation.short_name =
                kebab_slug.split('-').next().unwrap_or("AV").to_uppercase();
            master.translation.language = language.to_string();
            master.translation.language_english_name =
                crate::sources::amosamevor::list::language_code_to_english(language);
            Ok(master)
        })
    }
    fn supports_feature(&self, feature: crate::core::registry::SourceFeature) -> bool {
        matches!(feature, crate::core::registry::SourceFeature::Translations)
    }
}
