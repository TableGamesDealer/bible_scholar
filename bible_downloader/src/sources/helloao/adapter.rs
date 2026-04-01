use crate::{core::master_models::*, sources::helloao::models::HelloaoCompleteTranslation};

impl From<HelloaoCompleteTranslation> for MasterCompleteTranslation {
    fn from(hello: HelloaoCompleteTranslation) -> MasterCompleteTranslation {
        MasterCompleteTranslation {
            translation: MasterTranslation {
                id: hello.translation.id,
                name: hello.translation.name,
                website: hello.translation.website,
                license_url: hello.translation.license_url,
                short_name: hello.translation.short_name,
                english_name: hello.translation.english_name,
                language: hello.translation.language,
                text_direction: hello.translation.text_direction,
                sha256: hello.translation.sha256,
                available_formats: hello.translation.available_formats,
                list_of_books_api_link: hello.translation.list_of_books_api_link,
                complete_translation_api_link: hello.translation.complete_translation_api_link,
                number_of_books: hello.translation.number_of_books,
                total_number_of_chapters: hello.translation.total_number_of_chapters,
                total_number_of_verses: hello.translation.total_number_of_verses,
                language_name: hello.translation.language_name,
                language_english_name: hello.translation.language_english_name,
            },
            books: hello
                .books
                .into_iter()
                .map(|x| MasterBook {
                    id: x.id,
                    name: x.name,
                    common_name: x.common_name,
                    title: x.title,
                    order: x.order,
                    number_of_chapters: x.number_of_chapters,
                    total_number_of_verses: x.total_number_of_verses,
                    chapters: x
                        .chapters
                        .into_iter()
                        .map(|y| MasterChapter {
                            number_of_verses: y.number_of_verses,
                            this_chapter_audio_links: MasterThisChapterAudioLinks {/*y.this_chapter_audio_links,*/},
                            chapter: MasterChapter2 {
                                number: y.chapter.number,
                                content: y.chapter.content.iter().map(|z| MasterContent {
                                    type_field: z.type_field.clone(),
                                    number: z.number,
                                    content: z.content.clone()
                                }).collect::<Vec<MasterContent>>(),
                                footnotes: y.chapter.footnotes.iter().map(|a| MasterFootnote {
                                    note_id: a.note_id,
                                    caller: a.caller.clone(),
                                    text: a.text.clone(),
                                    reference: MasterReference {
                                        chapter: a.reference.chapter,
                                        verse: a.reference.verse
                                    }
                                }).collect::<Vec<MasterFootnote>>()
                            },
                        })
                        .collect::<Vec<MasterChapter>>(),
                })
                .collect::<Vec<MasterBook>>(),
        }
    }
}
