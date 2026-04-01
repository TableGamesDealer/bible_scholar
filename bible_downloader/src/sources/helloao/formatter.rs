// use serde_json::Value;

// use crate::{core::traits::TextFormat, sources::helloao::models::HelloaoCompleteTranslation};

// impl TextFormat for HelloaoCompleteTranslation {
//     fn format_to_txt(&self) -> String {
//         let mut output = String::new();
//         output.push_str(&self.translation.name);
//         output.push('\n');
//         output.push_str(&self.translation.short_name);
//         output.push('\n');
//         output.push_str("=====================================\n\n");
//         for book in &self.books {
//             output.push_str(&format!(
//                 "Book {}/{} - {}\n{}\n\n",
//                 book.order, self.translation.number_of_books, book.name, book.title
//             ));
//             for chapter in &book.chapters {
//                 output.push_str(&format!(
//                     "{} Chapter {}/{}\n",
//                     book.name, chapter.chapter.number, book.number_of_chapters
//                 ));
//                 output.push('\n');
//                 for verse in &chapter.chapter.content {
//                     let mut verse_text = String::new();
//                     if let Some(num) = verse.number {
//                         verse_text.push_str(&format!("{} ", num));
//                     }
//                     for item in &verse.content {
//                         match item {
//                             Value::String(text) => {
//                                 let trimmed = text.trim();
//                                 if !trimmed.is_empty() {
//                                     if trimmed.starts_with('¶') {
//                                         let trimmedd = trimmed.replacen('¶', "", 1);
//                                         let clean = trimmedd.trim_start();
//                                         if !verse_text.trim().is_empty() {
//                                             output.push('\n');
//                                         }
//                                         verse_text.push_str(clean);
//                                     } else {
//                                         verse_text.push_str(trimmed);
//                                     }
//                                     verse_text.push(' ');
//                                 }
//                             }
//                             Value::Array(arr) => {
//                                 for sub in arr {
//                                     if let Value::String(s) = sub {
//                                         verse_text.push_str(s.trim());
//                                         verse_text.push(' ');
//                                     }
//                                 }
//                             }
//                             Value::Object(obj) => {
//                                 if let Some(Value::String(t)) =
//                                     obj.get("value").or_else(|| obj.get("text"))
//                                 {
//                                     let trimmed = t.trim();
//                                     if !trimmed.is_empty() {
//                                         if trimmed.starts_with('¶')
//                                             || obj.get("type")
//                                                 == Some(&Value::String("paragraph".to_string()))
//                                         {
//                                             if !verse_text.trim().is_empty() {
//                                                 output.push('\n');
//                                             }
//                                             let trimmedd = trimmed.replacen('¶', "", 1);
//                                             let clean = trimmedd.trim_start();
//                                             verse_text.push_str(clean);
//                                         } else {
//                                             verse_text.push_str(trimmed);
//                                         }
//                                         verse_text.push(' ');
//                                     }
//                                 }
//                             }
//                             _ => {}
//                         }
//                     }
//                     let final_verse = verse_text.trim().to_string();
//                     if !final_verse.is_empty() {
//                         output.push_str(&final_verse);
//                         output.push('\n');
//                     }
//                 }
//                 output.push('\n');
//             }
//         }
//         output
//     }
// }
