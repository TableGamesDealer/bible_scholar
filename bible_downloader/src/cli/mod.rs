pub mod args;
pub mod commands;

use crate::{
    cli::{args::Choose, commands::*},
    core::{
        models::{MasterCompleteTranslation, NormalizedList},
        provider::BibleSource,
        registry::{Source, SourceRegistry},
        traits::{TextFormat, WriteArgs},
    },
};
use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use serde_json::Value;
use std::path::PathBuf;
