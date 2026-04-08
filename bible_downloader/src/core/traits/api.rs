use std::fmt::Debug;

use anyhow::{Error, Result, anyhow};
use chrono::Duration;
use serde::{Serialize, de::DeserializeOwned};

use crate::{cli::commands::ImportArgs, core::cache::ApiCache};
#[allow(async_fn_in_trait)]
pub trait ApiResponse:
    Sized + Serialize + DeserializeOwned + Debug + Send + Sync + Clone + 'static
{
    async fn get(cache_key: &str, url: &str, ttl: Option<Duration>) -> Result<Self, Error> {
        let data = ApiCache::new()?
            .get_or_fetch(cache_key, url, ttl)
            .await
            .map_err(|e| anyhow::anyhow!("Cache fetch failed: {}", e))?;
        Ok(data)
    }
}
#[allow(async_fn_in_trait)]
pub trait GetFromAPI:
    'static + Sized + Send + Sync + Debug + Clone + Serialize + DeserializeOwned
{
    async fn get_or_fetch(import_args: &ImportArgs) -> Result<Self> {
        let cache = ApiCache::new()?;
        cache
            .get_or_fetch(
                &Self::make_cache_key(&import_args.translation_id),
                &Self::make_url(&import_args.translation_id),
                None,
            )
            .await
            .map_err(|x| anyhow!("Could not fetch {}\n{}", import_args.translation_id, x))
    }
    fn make_cache_key(translation_id: &str) -> String;
    fn make_url(translation_id: &str) -> String;
}
