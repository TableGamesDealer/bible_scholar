use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmosamevorBible {
    // Top-level: book_name -> { chapter_str -> { verse_str -> String } }
    #[serde(flatten)]
    pub books: HashMap<String, HashMap<String, HashMap<String, String>>>,
}

// Optional: if some files have "metadata" key (some variants do)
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
    pub language: Option<String>, // "en"
                                  // add more fields as you discover them
}
