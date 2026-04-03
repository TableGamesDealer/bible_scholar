use crate::{
    cli::commands::{ImportArgs, ListArgs},
    core::{
        master_models::MasterCompleteTranslation,
        models::NormalizedItem,
        provider::{BibleSource, BoxFuture},
        traits::ApiResponse,
    },
    sources::amosamevor::{list::GitHubDir, models::AmosamevorBible},
};
use anyhow::Result;
use serde::{Deserialize, Serialize};
const VERSIONS_BASE: &str = "https://api.github.com/repos/Amosamevor/Bible-json/contents/versions";
#[derive(Debug, Clone, Serialize, Deserialize)]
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
        list_args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        let _ = list_args;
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
                println!("list_translations amosamevor");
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
        import_args: &'a ImportArgs,
    ) -> BoxFuture<'a, Result<MasterCompleteTranslation>> {
        Box::pin(async move {
            let id = &import_args.translation_id;
            let parts: Vec<&str> = id.splitn(3, '-').collect();
            if parts.len() != 3 || parts[0] != "amosamevor" {
                return Err(anyhow::anyhow!(
                    "Invalid amosamevor id format. Expected: amosamevor-<lang>-<translation_id>"
                ));
            }
            let language = parts[1];
            let translation_slug = parts[2].replace('-', " ");
            let url = format!(
                "https://raw.githubusercontent.com/Amosamevor/Bible-json/main/versions/{}/{}.json",
                language, translation_slug
            );
            println!("Fetching Amosamevor: {} / {}", language, translation_slug);
            let raw: AmosamevorBible = AmosamevorBible::get(
                &format!("amosamevor_complete_{}_{}", language, translation_slug),
                &url,
                None,
            )
            .await?;
            let mut master: MasterCompleteTranslation = raw.into();
            master.translation.id = id.clone();
            master.translation.name = format!(
                "{} ({})",
                translation_slug.to_uppercase().replace('-', " "),
                language.to_uppercase()
            );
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
