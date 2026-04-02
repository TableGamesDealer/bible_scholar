use crate::{
    cli::commands::{ImportArgs, ListArgs},
    core::{
        master_models::MasterCompleteTranslation,
        models::{NormalizedCommentary, NormalizedDataset, NormalizedTranslation},
        registry::SourceFeature,
    },
};
use anyhow::Result;
use std::pin::Pin;
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
pub trait BibleSource: Send + Sync + 'static {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn list_translations<'a>(
        &'a self,
        args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedTranslation>>>;
    fn list_commentaries<'a>(
        &'a self,
        args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedCommentary>>>;
    fn list_datasets<'a>(
        &'a self,
        args: &'a ListArgs,
    ) -> BoxFuture<'a, Result<Vec<NormalizedDataset>>>;
    fn fetch_complete_translation<'a>(
        &'a self,
        import_args: &'a ImportArgs,
    ) -> BoxFuture<'a, Result<MasterCompleteTranslation>>;
    fn supports_feature(&self, _feature: SourceFeature) -> bool {
        false
    }
}
pub struct OutputFormat;
