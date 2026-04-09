use super::*;
/// Common normalized representation for any Bible-related resource
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedItem {
    pub source_id: String,
    pub id: String,
    pub english_name: String,
    pub name: String,
    pub language_english_name: String,
    pub short_name: Option<String>,
    pub complete_url: String,
    pub list_books_url: String,
    pub original_filename: String,
    pub raw_download_url: String,
}
impl NormalizedItem {
    /// Unified formatting logic
    pub fn format_string(&self, list_args: &ListArgs) -> String {
        let mut s = String::new();
        if list_args.show_book_id {
            s.push_str(&format!("id: {}", self.id));
        }
        if list_args.show_book_language {
            if !s.is_empty() {
                s.push_str(" | ");
            }
            s.push_str(&format!("Lang: {}", self.language_english_name));
        }
        if !s.is_empty() {
            s.push_str(" | ");
        }
        s.push_str(&format!("name: {}", self.english_name));
        if list_args.show_book_url {
            s.push_str(&format!(" | url: {}", self.complete_url));
        }
        s
    }
}
pub trait NormalizedList {
    fn format_list(&mut self, list_args: &ListArgs) -> String;
}
impl NormalizedList for Vec<NormalizedItem> {
    fn format_list(&mut self, list_args: &ListArgs) -> String {
        // Sort consistently: by language then name
        self.sort_by_key(|x| (x.language_english_name.clone(), x.name.clone()));
        self.iter()
            .map(|item| item.format_string(list_args))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
impl From<HelloaoTranslation> for NormalizedItem {
    fn from(hello: HelloaoTranslation) -> NormalizedItem {
        Self {
            source_id: "helloao".into(),
            id: hello.id.clone(),
            english_name: hello.englishName.clone(),
            name: hello.name.clone(),
            language_english_name: hello.languageEnglishName.clone(),
            short_name: Some(hello.shortName.clone()),
            complete_url: hello.completeTranslationApiLink.clone(),
            list_books_url: hello.listOfBooksApiLink.clone(),
            original_filename: hello
                .completeTranslationApiLink
                .split("/")
                .last()
                .unwrap()
                .into(),
            raw_download_url: hello.completeTranslationApiLink,
        }
    }
}
impl From<HelloaoCommentary> for NormalizedItem {
    fn from(hello: HelloaoCommentary) -> NormalizedItem {
        Self {
            source_id: "helloao".into(),
            id: hello.id.clone(),
            english_name: hello.englishName.clone(),
            name: hello.name.clone(),
            language_english_name: hello.languageEnglishName.clone(),
            short_name: None,
            complete_url: hello.website.clone(),
            list_books_url: hello.listOfBooksApiLink.clone(),
            // https://bible.helloao.org/
            // original_filename: hello.get_url().split("/").last().unwrap().into(),
            // raw_download_url: hello.get_url(),
            original_filename: format!("https://bible.helloao.org{}", hello.listOfBooksApiLink),
            raw_download_url: format!("https://bible.helloao.org{}", hello.listOfBooksApiLink),
        }
    }
}
impl From<HelloaoDataset> for NormalizedItem {
    fn from(hello: HelloaoDataset) -> NormalizedItem {
        Self {
            source_id: "helloao".into(),
            id: hello.id.clone(),
            english_name: hello.englishName.clone(),
            name: hello.name.clone(),
            language_english_name: hello.languageEnglishName.clone(),
            short_name: None,
            complete_url: hello.website.clone(),
            list_books_url: hello.listOfBooksApiLink.clone(),
            original_filename: format!("https://bible.helloao.org{}", hello.listOfBooksApiLink),
            raw_download_url: format!("https://bible.helloao.org{}", hello.listOfBooksApiLink),
        }
    }
}
