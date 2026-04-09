use super::*;
/// Bibles from Amosamevor are stored in flat json. After much foolery
/// it was found that they only way to parse it was doing a raw read.
/// Serde was inadmissable here as it corrupts the order that it comes in.
#[derive(Debug, Clone)]
pub struct AmosamevorBible {
    /// List of (book_name, chapters_object) — order is preserved from JSON
    pub books: Vec<(String, Value)>,
}
impl AmosamevorBible {
    /// Parse raw JSON text directly into ordered book list
    pub fn from_raw_json(json_text: String) -> Result<Self> {
        let value: Value = match serde_json::from_str(&json_text)
            .map_err(|e| anyhow!("Failed to parse Amosamevor JSON: {}", e))
        {
            Ok(a) => a,
            Err(e) => Err(anyhow!("{}\n{}", e, json_text))?,
        };
        let mut books = Vec::new();
        if let Value::Object(map) = value {
            for (book_name, chapters_val) in map {
                books.push((book_name, chapters_val));
            }
        }
        Ok(AmosamevorBible { books })
    }
}
