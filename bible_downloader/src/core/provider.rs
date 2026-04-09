use super::*;
#[allow(async_fn_in_trait)]
pub trait BibleSource: Send + Sync + 'static {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    /// We must return none as some sources have no translations available.
    async fn list_translations(&self) -> Result<Vec<NormalizedItem>>;
    /// We must return none as some sources have no commentaries available.
    async fn list_commentaries(&self) -> Result<Vec<NormalizedItem>>;
    /// We must return none as some sources have no datasets available.
    async fn list_datasets(&self) -> Result<Vec<NormalizedItem>>;
    /// fetch complete translation from source
    async fn fetch_complete_translation(
        &self,
        import_args: &ImportArgs,
    ) -> Result<MasterCompleteTranslation>;
    fn supports_feature(&self, _feature: SourceFeature) -> bool {
        true
    }
}
pub struct OutputFormat;
