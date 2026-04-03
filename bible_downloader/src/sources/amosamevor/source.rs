use crate::{
    cli::commands::ListArgs,
    core::{
        models::NormalizedItem,
        provider::{BibleSource, BoxFuture},
        traits::{ApiResponse, GetFromAPI},
    },
    sources::amosamevor::list::{GitHubContentItem, GitHubDirectory},
};
use anyhow::Result;

#[derive(Default)]
pub struct AmosamevorSource;

impl BibleSource for AmosamevorSource {
    fn id(&self) -> &'static str {
        "amosamevor"
    }

    fn name(&self) -> &'static str {
        "Amosamevor Bible JSON (modern English translations)"
    }

    // For now we only implement fetch_complete_translation.
    // list_* can return empty or be implemented later by scraping the repo index.
    fn list_translations<'a>(
        &'a self,
        list_args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        Box::pin(async move {
            // Reuse your existing ApiCache via the ApiResponse trait
            // We treat the GitHub directory listing as a cached response
            let directory = GitHubDirectory::get_or_fetch_list(list_args).await?.items; // GitHub returns array directly, so we adjust

            let mut items: Vec<NormalizedItem> = directory
                .into_iter()
                .filter(|item| item.name.ends_with(".json"))
                .map(|item: GitHubContentItem| item.to_normalized())
                .collect();

            // Let your existing NormalizedList trait do filtering + sorting
            // (language, show_id, show_url, keep_format, etc.)
            Ok(items)
        })
    }
    fn list_commentaries<'a>(
        &'a self,
        _list_args: &'a crate::cli::commands::ListArgs,
    ) -> BoxFuture<'a, Result<Vec<crate::core::models::NormalizedItem>>> {
        Box::pin(async { Ok(vec![]) })
    }

    fn list_datasets<'a>(
        &'a self,
        _list_args: &'a crate::cli::commands::ListArgs,
    ) -> BoxFuture<'a, Result<Vec<crate::core::models::NormalizedItem>>> {
        Box::pin(async { Ok(vec![]) })
    }

    fn fetch_complete_translation<'a>(
        &'a self,
        import_args: &'a crate::cli::commands::ImportArgs,
    ) -> BoxFuture<'a, Result<crate::core::master_models::MasterCompleteTranslation>> {
        Box::pin(async move {
            // Prefer the complete_url from NormalizedItem if you store it,
            // otherwise fall back to building from translation_id
            let url = if !import_args.translation_id.is_empty() {
                // You can improve this with a small helper that builds URL from id
                format!(
                    "https://raw.githubusercontent.com/Amosamevor/Bible-json/main/versions/en/{}.json",
                    import_args.translation_id.replace(' ', "%20")
                )
            } else {
                // In future: look up from list or pass full URL
                return Err(anyhow::anyhow!("translation_id required for amosamevor"));
            };

            let raw: crate::sources::amosamevor::models::AmosamevorBible =
                reqwest::get(&url).await?.json().await?;

            let master = crate::core::master_models::MasterCompleteTranslation::from(raw);
            Ok(master)
        })
    }
    fn supports_feature(&self, feature: crate::core::registry::SourceFeature) -> bool {
        matches!(feature, crate::core::registry::SourceFeature::Translations)
    }
}
