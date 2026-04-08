use super::*;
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
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        let _ = list_args;
        Box::pin(async move {
            let response = BibleApiResponseAvailableTranslations::get(
                "helloao_translations",
                "https://bible.helloao.org/api/available_translations.json",
                None,
            )
            .await?;
            let normalized: Vec<NormalizedItem> = response
                .translations
                .into_iter()
                .map(|t| t.into())
                .collect();
            // Optional: apply filtering from list_args here (language filter, etc.)
            // For now we can keep simple and let old resolve logic die slowly
            Ok(normalized)
        })
    }
    fn list_commentaries<'a>(
        &'a self,
        list_args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        let _ = list_args;
        Box::pin(async move {
            let response = BibleApiResponseAvailableCommentaries::get(
                "available_commentaries",
                "https://bible.helloao.org/api/available_commentaries.json",
                None,
            )
            .await?;
            let normalized: Vec<NormalizedItem> = response
                .commentaries
                .into_iter()
                .map(|t| t.into())
                .collect();
            // Optional: apply filtering from list_args here (language filter, etc.)
            // For now we can keep simple and let old resolve logic die slowly
            Ok(normalized)
        })
    }
    fn list_datasets<'a>(
        &'a self,
        list_args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedItem>>> {
        let _ = list_args;
        Box::pin(async move {
            let response = BibleApiResponseAvailableDatasets::get(
                "available_datasets",
                "https://bible.helloao.org/api/available_datasets.json",
                None,
            )
            .await?;
            let normalized: Vec<NormalizedItem> =
                response.datasets.into_iter().map(|t| t.into()).collect();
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
            let raw: HelloaoBible = HelloaoBible::get_or_fetch(import_args).await?;
            let master: MasterCompleteTranslation = raw.into();
            Ok(master)
        })
    }
}
