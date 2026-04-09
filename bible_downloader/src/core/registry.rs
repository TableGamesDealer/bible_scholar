use super::*;
pub struct SourceRegistry {
    pub hello: HelloaoSource,
    pub amosamevor: AmosamevorSource,
}
impl Default for SourceRegistry {
    fn default() -> Self {
        Self {
            hello: HelloaoSource,
            amosamevor: AmosamevorSource,
        }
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
#[derive(ValueEnum, Debug, Clone, PartialEq)]
pub enum Source {
    Helloao,
    Amosamevor,
}
