use crate::{
    cli::commands::ListArgs,
    core::{
        models::NormalizedItem,
        provider::{BibleSource, BoxFuture},
        traits::ApiResponse,
    },
    sources::amosamevor::list::{GitHubContentItem, GitHubDirectory},
};
use anyhow::Result;

const AMOSAMEVOR_INDEX_URL: &str =
    "https://api.github.com/repos/Amosamevor/Bible-json/contents/versions/en";

#[derive(Default)]
pub struct AmosamevorSource;

impl BibleSource for AmosamevorSource {
    fn id(&self) -> &'static str {
        "amosamevor"
    }

    fn name(&self) -> &'static str {
        "Amosamevor Bible JSON (Modern English Translations)"
    }

    fn list_translations<'a>(
        &'a self,
        list_args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        let _ = list_args;
        Box::pin(async move {
            let directory: Vec<GitHubContentItem> =
                GitHubDirectory::get("amosamevor_index", AMOSAMEVOR_INDEX_URL, None)
                    .await?
                    .items;

            let items: Vec<NormalizedItem> = directory
                .into_iter()
                .filter(|item| item.name.ends_with(".json"))
                .map(|item| item.to_normalized())
                .collect();

            Ok(items)
        })
    }

    fn list_commentaries<'a>(
        &'a self,
        _list_args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        Box::pin(async { Ok(vec![]) })
    }

    fn list_datasets<'a>(
        &'a self,
        _list_args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        Box::pin(async { Ok(vec![]) })
    }

    fn fetch_complete_translation<'a>(
        &'a self,
        import_args: &'a crate::cli::commands::ImportArgs,
    ) -> BoxFuture<'a, Result<crate::core::master_models::MasterCompleteTranslation>> {
        Box::pin(async move {
            let url = if !import_args.translation_id.is_empty() {
                format!(
                    "https://raw.githubusercontent.com/Amosamevor/Bible-json/main/versions/en/{}.json",
                    import_args.translation_id.replace(' ', "%20")
                )
            } else {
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
