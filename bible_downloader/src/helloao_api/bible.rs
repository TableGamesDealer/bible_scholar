use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
pub struct CompleteTranslation {
    pub translation: Translation,
    pub books: Vec<Book>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
pub struct Translation {
    pub id: String,
    pub name: String,
    pub website: String,
    pub licenseUrl: String,
    pub shortName: String,
    pub englishName: String,
    pub language: String,
    pub textDirection: String,
    pub sha256: String,
    pub availableFormats: Vec<String>,
    pub listOfBooksApiLink: String,
    pub completeTranslationApiLink: String,
    pub numberOfBooks: i64,
    pub totalNumberOfChapters: i64,
    pub totalNumberOfVerses: i64,
    pub languageName: String,
    pub languageEnglishName: String,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
pub struct Book {
    pub id: String,
    pub name: String,
    pub commonName: String,
    pub title: String,
    pub order: i64,
    pub numberOfChapters: i64,
    pub totalNumberOfVerses: i64,
    pub chapters: Vec<Chapter>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
pub struct Chapter {
    pub numberOfVerses: i64,
    pub thisChapterAudioLinks: ThisChapterAudioLinks,
    pub chapter: Chapter2,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
pub struct ThisChapterAudioLinks {}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
pub struct Chapter2 {
    pub number: i64,
    pub content: Vec<Content>,
    pub footnotes: Vec<Footnote>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
pub struct Content {
    #[serde(rename = "type")]
    pub typeField: String,
    pub number: Option<i64>,
    #[serde(default)]
    pub content: Vec<Value>,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
pub struct Footnote {
    pub noteId: i64,
    pub caller: String,
    pub text: String,
    pub reference: Reference,
}
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(non_snake_case, unused)]
pub struct Reference {
    pub chapter: i64,
    pub verse: i64,
}

pub fn format_translation(complete_translation: &CompleteTranslation) -> String {
    let mut output = String::new();

    output.push_str(&complete_translation.translation.name);
    output.push('\n');
    output.push_str(&complete_translation.translation.shortName);
    output.push('\n');
    output.push_str("=====================================\n\n");

    for book in &complete_translation.books {
        output.push_str(&format!(
            "Book {}/{} - {}\n{}\n\n",
            book.order, complete_translation.translation.numberOfBooks, book.name, book.title
        ));

        for chapter in &book.chapters {
            output.push_str(&format!(
                "{} Chapter {}/{}\n",
                book.name, chapter.chapter.number, book.numberOfChapters
            ));
            output.push('\n');

            for verse in &chapter.chapter.content {
                let mut verse_text = String::new();

                if let Some(num) = verse.number {
                    verse_text.push_str(&format!("{} ", num));
                }

                for item in &verse.content {
                    match item {
                        Value::String(text) => {
                            let trimmed = text.trim();
                            if !trimmed.is_empty() {
                                if trimmed.starts_with('¶') {
                                    let trimmedd = trimmed.replacen('¶', "", 1);
                                    let clean = trimmedd.trim_start();
                                    if !verse_text.trim().is_empty() {
                                        output.push('\n');
                                    }
                                    verse_text.push_str(clean);
                                } else {
                                    verse_text.push_str(trimmed);
                                }
                                verse_text.push(' ');
                            }
                        }
                        Value::Array(arr) => {
                            for sub in arr {
                                if let Value::String(s) = sub {
                                    verse_text.push_str(s.trim());
                                    verse_text.push(' ');
                                }
                            }
                        }
                        Value::Object(obj) => {
                            if let Some(Value::String(t)) =
                                obj.get("value").or_else(|| obj.get("text"))
                            {
                                let trimmed = t.trim();
                                if !trimmed.is_empty() {
                                    if trimmed.starts_with('¶')
                                        || obj.get("type")
                                            == Some(&Value::String("paragraph".to_string()))
                                    {
                                        if !verse_text.trim().is_empty() {
                                            output.push('\n');
                                        }
                                        let trimmedd = trimmed.replacen('¶', "", 1);
                                        let clean = trimmedd.trim_start();
                                        verse_text.push_str(clean);
                                    } else {
                                        verse_text.push_str(trimmed);
                                    }
                                    verse_text.push(' ');
                                }
                            }
                        }
                        _ => {}
                    }
                }

                let final_verse = verse_text.trim().to_string();
                if !final_verse.is_empty() {
                    output.push_str(&final_verse);
                    output.push('\n');
                }
            }

            output.push('\n');
        }
    }

    output
}
