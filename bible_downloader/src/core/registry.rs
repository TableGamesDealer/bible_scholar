use crate::core::provider::BibleSource;
use crate::sources::amosamevor::source::AmosamevorSource;
use crate::sources::helloao::source::HelloaoSource;
use std::collections::HashMap;
use std::sync::Arc;
pub struct SourceRegistry {
    sources: HashMap<String, Arc<dyn BibleSource>>,
}
impl Default for SourceRegistry {
    fn default() -> Self {
        let mut reg = Self {
            sources: HashMap::new(),
        };
        reg.register(Arc::new(HelloaoSource));
        reg.register(Arc::new(AmosamevorSource));
        reg
    }
}
impl SourceRegistry {
    pub fn register<S: BibleSource>(&mut self, source: Arc<S>) {
        self.sources.insert(source.id().to_string(), source);
    }
    pub fn get(&self, id: &str) -> Option<Arc<dyn BibleSource>> {
        self.sources.get(id).cloned()
    }
    pub fn default_source(&self) -> Arc<dyn BibleSource> {
        // TODO: make configurable later
        self.get("helloao")
            .expect("helloao source must be registered")
    }
    pub fn list_sources(&self) -> Vec<&str> {
        self.sources.keys().map(|s| s.as_str()).collect()
    }
    pub fn source_names(&self) -> String {
        self.list_sources().join(", ")
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFeature {
    Translations,
    Commentaries,
    Datasets,
    Audio,
    // etc.
}
