pub mod adapter;
pub mod cache;
pub mod models;
pub mod provider;
pub mod registry;
pub mod traits;

use crate::{
    cli::commands::{ImportArgs, ListArgs},
    core::{
        cache::ApiCache,
        models::{MasterCompleteTranslation, NormalizedItem, *},
        registry::SourceFeature,
    },
    sources::{
        AmosamevorBible, AmosamevorSource, HelloaoBible, HelloaoCommentary, HelloaoDataset,
        HelloaoSource, HelloaoTranslation,
    },
};
use anyhow::{Error, Result, anyhow};
use chrono::{DateTime, Duration, Utc};
use clap::ValueEnum;
use directories::BaseDirs;
use directories::ProjectDirs;
use reqwest::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, from_str, to_string_pretty};
use std::{
    fmt::{Debug, Display},
    path::PathBuf,
    sync::LazyLock,
};
use tokio::fs::{create_dir_all, read_to_string, write};
use tokio::{fs::File, io::AsyncWriteExt};
