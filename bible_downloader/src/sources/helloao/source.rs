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
    async fn list_translations(&self) -> Result<Vec<NormalizedItem>> {
        Ok(BibleApiResponseAvailableTranslations::get(
            "helloao_translations",
            "https://bible.helloao.org/api/available_translations.json",
            None,
        )
        .await?
        .translations
        .into_iter()
        .map(|t| t.into())
        .collect())
    }
    async fn list_commentaries(&self) -> Result<Vec<NormalizedItem>> {
        Ok(BibleApiResponseAvailableCommentaries::get(
            "helloao_commentaries",
            "https://bible.helloao.org/api/available_commentaries.json",
            None,
        )
        .await?
        .commentaries
        .into_iter()
        .map(|t| t.into())
        .collect())
    }
    async fn list_datasets(&self) -> Result<Vec<NormalizedItem>> {
        Ok(BibleApiResponseAvailableDatasets::get(
            "helloao_datasets",
            "https://bible.helloao.org/api/available_datasets.json",
            None,
        )
        .await?
        .datasets
        .into_iter()
        .map(|t| t.into())
        .collect())
    }
    async fn fetch_complete_translation(
        &self,
        import_args: &ImportArgs,
    ) -> Result<MasterCompleteTranslation> {
        Ok(HelloaoBible::get_or_fetch(import_args).await?.into())
    }
}
