use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::core::traits::ApiResponse;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmosamevorBible {
    // Top-level: book_name -> { chapter_str -> { verse_str -> String } }
    #[serde(flatten)]
    pub books: HashMap<String, HashMap<String, HashMap<String, String>>>,
}
impl ApiResponse for AmosamevorBible {}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmosamevorBibleWithMeta {
    pub metadata: Option<AmosamevorMetadata>,
    #[serde(flatten)]
    pub books: HashMap<String, HashMap<String, HashMap<String, String>>>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmosamevorMetadata {
    pub name: String,
    pub abbreviation: Option<String>,
    pub language: Option<String>,
}
