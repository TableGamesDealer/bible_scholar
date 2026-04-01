use anyhow::Result;

use crate::{cli::commands::ListArgs, core::master_models::MasterCompleteTranslation};

#[async_trait::async_trait]
pub trait BibleSource: Send + Sync + 'static {
    fn id(&self) -> &'static str; // "helloao", "youversion", etc.
    fn name(&self) -> &'static str;

    // List operations
    async fn list_translations(&self, args: &ListArgs) -> Result<Vec<NormalizedTranslation>>;
    async fn list_commentaries(&self) -> Result<()>;
    async fn list_datasets(&self) -> Result<()>;

    // Import / Fetch
    async fn fetch_complete_translation(&self, id: &str) -> Result<MasterCompleteTranslation>;

    // Optional: metadata, capabilities, rate limits, etc.
    fn supports_format(&self, format: OutputFormat) -> bool;
}
///Temp:
pub struct OutputFormat;
pub struct NormalizedTranslation;
pub struct SourceRegistry {
    sources: std::collections::HashMap<String, Box<dyn BibleSource>>,
}
