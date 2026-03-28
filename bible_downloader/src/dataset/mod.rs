use clap::Subcommand;
use serde::{Deserialize, Serialize};

use crate::cache::ApiCache;

#[derive(Subcommand, Debug)]
pub enum DatasetAction {
    List,
    Books {/* ... */},
    Chapter {/* ... */},
}
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BibleApiResponseAvailableDatasets {
    datasets: Vec<Dataset>,
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case, unused)]
struct Dataset {
    id: String,
    name: String,
    website: String,
    licenseUrl: String,
    licenseNotes: String,
    englishName: String,
    language: String,
    textDirection: String,
    sha256: String,
    availableFormats: Vec<String>,
    listOfBooksApiLink: String,
    numberOfBooks: u32,
    totalNumberOfChapters: u32,
    totalNumberOfVerses: u32,
    totalNumberOfReferences: u32,
    languageName: String,
    languageEnglishName: String,
}

#[allow(unused)]
pub async fn resolve_dataset_action(dataset_action: DatasetAction) {
    match dataset_action {
        DatasetAction::List => {
            let cache = ApiCache::new().unwrap();

            let mut available_datasets: BibleApiResponseAvailableDatasets = cache
                .get_or_fetch(
                    "available_datasets",
                    "https://bible.helloao.org/api/available_datasets.json",
                    None,
                )
                .await
                .unwrap();
            println!("{:?}", available_datasets);
        }
        DatasetAction::Books {} => todo!(),
        DatasetAction::Chapter {} => todo!(),
    }
}
