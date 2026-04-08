use crate::{
    cli::commands::ListArgs,
    core::{models::MasterCompleteTranslation, traits::write::WriteArgs},
};
use anyhow::{Result, anyhow};
use serde::Serialize;
use serde_json::Value;

pub trait TextFormat {
    fn format_to_txt(&self) -> String;
}
impl TextFormat for String {
    fn format_to_txt(&self) -> String {
        self.clone()
    }
}
impl TextFormat for MasterCompleteTranslation {
    fn format_to_txt(&self) -> String {
        let mut output = String::new();
        output.push_str(&self.translation.name);
        output.push('\n');
        output.push_str(&self.translation.short_name);
        output.push('\n');
        output.push_str("=====================================\n\n");
        for book in &self.books {
            output.push_str(&format!(
                "Book {}/{} - {}\n{}\n\n",
                book.order, self.translation.number_of_books, book.name, book.title
            ));
            for chapter in &book.chapters {
                output.push_str(&format!(
                    "{} Chapter {}/{}\n",
                    book.name, chapter.chapter.number, book.number_of_chapters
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
}

pub trait GetEnglishName {
    fn get_english_name(&self) -> String;
    fn get_language_english_name(&self) -> String;
    fn get_id(&self) -> String;
    fn get_url(&self) -> String;
}
pub trait FormatResponse: Sized + Serialize {
    type Doot: 'static + GetEnglishName;
    fn get_vec(&mut self) -> &mut Vec<Self::Doot>;
    fn what_am_i() -> &'static str;
    fn what_souce_am_i_from() -> &'static str;
    fn resolve(&mut self, list_args: &ListArgs) -> Result<()> {
        let str = if list_args.list_available_languages {
            self.get_vec().dedup_by_key(|x| x.get_english_name());
            self.get_vec()
                .iter()
                .map(|x| x.get_language_english_name().clone())
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            if let Some(string) = &list_args.filter_by_languages {
                self.get_vec().retain(|translation| {
                    let lang = translation.get_language_english_name().to_lowercase();
                    string.to_lowercase().contains(&lang)
                });
            }
            if list_args.keep_format {
                serde_json::to_string(&self).map_err(|x| anyhow!("{x}"))?
            } else {
                self.get_vec()
                    .iter()
                    .map(|x| {
                        let mut s = String::new();
                        if list_args.show_book_language {
                            s = format!("Language: {}", &x.get_language_english_name());
                        }
                        if list_args.show_book_id && s.is_empty() {
                            s = format!("id: {}", &x.get_id());
                        } else if list_args.show_book_id {
                            s = format!("{} | id: {}", s, &x.get_id());
                        }
                        if s.is_empty() {
                            s = format!("{}: {}", Self::what_am_i(), &x.get_english_name());
                        } else {
                            s = format!("{} | bible_name: {}", s, &x.get_english_name());
                        }
                        if list_args.show_book_url {
                            s = format!(
                                "{} | book_url: https://bible.helloao.org{}",
                                s,
                                &x.get_url()
                            );
                        }
                        s
                    })
                    .collect::<Vec<String>>()
                    .join("\n")
            }
        };
        list_args.print_if(&str).write_to(str)
    }
}
