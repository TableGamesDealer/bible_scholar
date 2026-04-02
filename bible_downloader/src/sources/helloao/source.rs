use crate::cli::commands::{ImportArgs, ListArgs};
use crate::core::master_models::MasterCompleteTranslation;
use crate::core::models::{NormalizedCommentary, NormalizedDataset, NormalizedTranslation};
use crate::core::provider::BibleSource;
use crate::core::provider::BoxFuture;
use crate::core::traits::ApiResponse;
use crate::core::traits::GetFromAPI;
use crate::sources::helloao::api::{
    BibleApiResponseAvailableCommentaries, BibleApiResponseAvailableDatasets,
};
use crate::sources::helloao::{
    api::BibleApiResponseAvailableTranslations, models::HelloaoCompleteTranslation,
};
use anyhow::Result;

#[derive(Default)]
pub struct HelloaoSource;
impl BibleSource for HelloaoSource {
    fn id(&self) -> &'static str {
        "helloao"
    }

    fn name(&self) -> &'static str {
        "Helloao Bible API"
    }

    fn list_translations<'a>(
        &'a self,
        list_args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedTranslation>>> {
        let _ = list_args;
        Box::pin(async move {
            let response = BibleApiResponseAvailableTranslations::get(
                "available_translations",
                "https://bible.helloao.org/api/available_translations.json",
                None,
            )
            .await?;

            let normalized: Vec<NormalizedTranslation> = response
                .translations
                .into_iter()
                .map(|t| NormalizedTranslation::from_helloao(&t, self.id()))
                .collect();

            // Optional: apply filtering from list_args here (language filter, etc.)
            // For now we can keep simple and let old resolve logic die slowly

            Ok(normalized)
        })
    }
    fn list_commentaries<'a>(
        &'a self,
        list_args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedCommentary>>> {
        let _ = list_args;
        Box::pin(async move {
            let response = BibleApiResponseAvailableCommentaries::get(
                "available_commentaries",
                "https://bible.helloao.org/api/available_commentaries.json",
                None,
            )
            .await?;

            let normalized: Vec<NormalizedCommentary> = response
                .commentaries
                .into_iter()
                .map(|t| NormalizedCommentary::from_helloao(&t, self.id()))
                .collect();

            // Optional: apply filtering from list_args here (language filter, etc.)
            // For now we can keep simple and let old resolve logic die slowly

            Ok(normalized)
        })
    }

    fn list_datasets<'a>(
        &'a self,
        list_args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedDataset>>> {
        let _ = list_args;
        Box::pin(async move {
            let response = BibleApiResponseAvailableDatasets::get(
                "available_datasets",
                "https://bible.helloao.org/api/available_datasets.json",
                None,
            )
            .await?;

            let normalized: Vec<NormalizedDataset> = response
                .datasets // assuming your struct has .translations
                .into_iter()
                .map(|t| NormalizedDataset::from_helloao(&t, self.id()))
                .collect();

            // Optional: apply filtering from list_args here (language filter, etc.)
            // For now we can keep simple and let old resolve logic die slowly

            Ok(normalized)
        })
    }

    fn fetch_complete_translation<'a>(
        &'a self,
        import_args: &'a ImportArgs,
    ) -> BoxFuture<'a, Result<MasterCompleteTranslation>> {
        Box::pin(async move {
            let raw: HelloaoCompleteTranslation =
                HelloaoCompleteTranslation::get_or_fetch(import_args).await?;

            let master: MasterCompleteTranslation = raw.into();
            Ok(master)
        })
    }
}
