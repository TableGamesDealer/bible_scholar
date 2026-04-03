use crate::core::master_models::*;
use crate::sources::amosamevor::models::AmosamevorBible;
impl From<AmosamevorBible> for MasterCompleteTranslation {
    fn from(raw: AmosamevorBible) -> Self {
        let mut books = vec![];

        // You need a canonical book order + standard names.
        // For simplicity, we can sort by a known order or use a static map.
        // Here is a minimal version – improve with a proper book list later.

        // let book_order: Vec<&str> = vec![
        //     "Genesis",
        //     "Exodus",
        //     "Leviticus", /* ... all 66 books ... */
        // ];

        for (book_name, chapters_map) in raw.books {
            let mut master_book = MasterBook {
                id: book_name.clone(), // or normalize to OSIS
                name: book_name.clone(),
                common_name: book_name.clone(),
                title: book_name.clone(),
                order: 0, // TODO: map to real order
                number_of_chapters: chapters_map.len() as i64,
                total_number_of_verses: 0,
                chapters: vec![],
            };

            let mut total_verses = 0i64;

            // Sort chapters numerically
            let mut chapter_nums: Vec<_> = chapters_map.keys().collect();
            chapter_nums.sort_by_key(|k| k.parse::<i64>().unwrap_or(0));

            for ch_str in chapter_nums {
                let verses_map = &chapters_map[ch_str];
                let chapter_num = ch_str.parse::<i64>().unwrap_or(0);

                let mut master_chapters = vec![];

                let mut verse_nums: Vec<_> = verses_map.keys().collect();
                verse_nums.sort_by_key(|k| k.parse::<i64>().unwrap_or(0));

                for v_str in verse_nums {
                    let text = verses_map[v_str].clone();
                    let verse_num = v_str.parse::<i64>().unwrap_or(0);

                    master_chapters.push(MasterContent {
                        type_field: "verse".to_string(),
                        number: Some(verse_num),
                        content: vec![serde_json::Value::String(text)],
                    });

                    total_verses += 1;
                }

                master_book.chapters.push(MasterChapter {
                    number_of_verses: verses_map.len() as i64,
                    this_chapter_audio_links: MasterThisChapterAudioLinks {},
                    chapter: MasterChapter2 {
                        number: chapter_num,
                        content: master_chapters, // your current MasterContent expects this shape
                        footnotes: vec![],
                    },
                });
            }

            master_book.total_number_of_verses = total_verses;
            // master_book.order = book_order
            //     .iter()
            //     .position(|&b| b == book_name.as_str())
            //     .unwrap_or(0) as i64
            //     + 1;

            books.push(master_book);
        }

        MasterCompleteTranslation {
            translation: MasterTranslation {
                id: "amosamevor-unknown".to_string(), // improve with metadata when available
                name: "Amosamevor Import".to_string(),
                short_name: "AV".to_string(),
                language: "en".to_string(),
                language_english_name: "English".to_string(),
                // fill other fields reasonably or make them optional later
                ..Default::default()
            },
            books,
        }
    }
}
