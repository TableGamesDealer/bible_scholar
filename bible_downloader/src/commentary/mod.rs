use clap::Subcommand;
use serde::{Deserialize, Serialize};

use crate::cache::ApiCache;

#[derive(Subcommand, Debug)]
pub enum CommentaryAction {
    List,
    Books {/* ... */},
    Chapter {/* ... */},
    Profiles {/* list profiles */},
    Profile {/* get specific profile */},
}
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableCommentaries {
    commentaries: Vec<Commentary>,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
struct Commentary {
    id: String,
    name: String,
    website: String,
    licenseUrl: String,
    licenseNotes: Option<String>,
    licenseNotice: Option<String>,
    englishName: String,
    language: String,
    textDirection: String,
    sha256: String,
    availableFormats: Vec<String>,
    listOfBooksApiLink: String,
    listOfProfilesApiLink: String,
    numberOfBooks: u32,
    totalNumberOfChapters: u32,
    totalNumberOfVerses: u32,
    totalNumberOfProfiles: u32,
    languageName: String,
    languageEnglishName: String,
}

#[allow(unused)]
pub async fn resolve_commentary_action(commentary_action: CommentaryAction) {
    match commentary_action {
        CommentaryAction::List => {
            let cache = ApiCache::new().unwrap();

            let mut available_commentaries: BibleApiResponseAvailableCommentaries = cache
                .get_or_fetch(
                    "available_commentaries",
                    "https://bible.helloao.org/api/available_commentaries.json",
                    None,
                )
                .await
                .unwrap();
            println!("{:?}", available_commentaries);
        }
        CommentaryAction::Books {} => todo!(),
        CommentaryAction::Chapter {} => todo!(),
        CommentaryAction::Profiles {} => todo!(),
        CommentaryAction::Profile {} => todo!(),
    }
}
