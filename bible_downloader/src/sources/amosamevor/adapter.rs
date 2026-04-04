use crate::core::master_models::*;
use crate::sources::amosamevor::models::AmosamevorBible;
use serde_json::Value;
impl From<AmosamevorBible> for MasterCompleteTranslation {
    fn from(raw: AmosamevorBible) -> Self {
        let mut master_books = Vec::new();
        for (book_idx, (book_name, chapters_val)) in raw.books.into_iter().enumerate() {
            let mut master_book = MasterBook {
                id: book_name.clone(),
                name: book_name.clone(),
                common_name: book_name.clone(),
                title: book_name.clone(),
                order: (book_idx + 1) as i64,
                number_of_chapters: 0,
                total_number_of_verses: 0,
                chapters: Vec::new(),
            };
            let mut total_verses = 0i64;
            if let Value::Object(chapters_map) = chapters_val {
                master_book.number_of_chapters = chapters_map.len() as i64;
                let mut chapter_entries: Vec<_> = chapters_map.into_iter().collect();
                chapter_entries.sort_by_key(|(ch, _)| ch.parse::<i64>().unwrap_or(i64::MAX));
                for (ch_str, verses_val) in chapter_entries {
                    let chapter_num = ch_str.parse::<i64>().unwrap_or(0);
                    let mut verse_contents = Vec::new();
                    if let Value::Object(verses_map) = verses_val {
                        let mut verse_entries: Vec<_> = verses_map.into_iter().collect();
                        verse_entries.sort_by_key(|(v, _)| v.parse::<i64>().unwrap_or(i64::MAX));
                        for (v_str, text_val) in verse_entries {
                            let verse_num = v_str.parse::<i64>().unwrap_or(0);
                            let text = match text_val {
                                Value::String(s) => s,
                                other => other.to_string(),
                            };
                            verse_contents.push(MasterContent {
                                type_field: "verse".to_string(),
                                number: Some(verse_num),
                                content: vec![Value::String(text)],
                            });
                            total_verses += 1;
                        }
                    }
                    master_book.chapters.push(MasterChapter {
                        number_of_verses: verse_contents.len() as i64,
                        this_chapter_audio_links: MasterThisChapterAudioLinks {},
                        chapter: MasterChapter2 {
                            number: chapter_num,
                            content: verse_contents,
                            footnotes: vec![],
                        },
                    });
                }
            }
            master_book.total_number_of_verses = total_verses;
            master_books.push(master_book);
        }
        MasterCompleteTranslation {
            translation: MasterTranslation {
                id: "amosamevor-unknown".to_string(),
                name: "Amosamevor Bible".to_string(),
                short_name: "AV".to_string(),
                language: "en".to_string(),
                language_english_name: "English".to_string(),
                ..Default::default()
            },
            books: master_books,
        }
    }
}
