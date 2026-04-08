use anyhow::{Error, Result, anyhow};
use chrono::{DateTime, Duration, Utc};
use directories::ProjectDirs;
use reqwest::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{from_str, to_string_pretty};
use std::{fmt::Debug, path::PathBuf, sync::LazyLock};
use tokio::fs::{create_dir_all, read_to_string, write};
static HTTP_CLIENT: LazyLock<Client> = LazyLock::new(|| {
    let version = env!("CARGO_PKG_VERSION");
    let ua =
        format!("bible-downloader/{version} (+https://github.com/TableGamesDealer/bible_scholar)");
    Client::builder()
        .user_agent(ua)
        .build()
        .expect("Failed to build HTTP client")
});
const DEFAULT_TTL: Duration = Duration::hours(24);
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Cached<T> {
    data: T,
    timestamp: DateTime<Utc>,
}
impl<T> Cached<T> {
    pub fn get_data(&self) -> &T {
        &self.data
    }
}
pub struct ApiCache {
    project_dirs: ProjectDirs,
    default_ttl: Duration,
}
impl ApiCache {
    pub fn new() -> Result<Self> {
        let project_dirs = ProjectDirs::from("org", "helloao", "bible-app")
            .ok_or(Error::msg("Failed to determine project directories"))?;
        Ok(Self {
            project_dirs,
            default_ttl: DEFAULT_TTL,
        })
    }
    pub async fn get_or_fetch<
        T: Serialize + DeserializeOwned + Debug + Clone + Send + Sync + 'static,
    >(
        &self,
        cache_key: &str,
        url: &str,
        ttl: Option<Duration>,
    ) -> Result<T> {
        let ttl = ttl.unwrap_or(self.default_ttl);
        let cache_path = self.get_cache_path(cache_key);
        if let Some(cached) = self.load_from_disk::<T>(&cache_path).await? {
            if self.is_valid(&cached, ttl) {
                println!("Cache hit for '{cache_key}' {} ...", cache_path.display());
                return Ok(cached.data);
            }
            println!("Cache for '{cache_key}' expired, refetching...");
        }
        println!("Fetching from API: {url}");
        let fetched_data = HTTP_CLIENT
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        println!("Fetched successful");
        self.save_to_disk(&cache_path, &fetched_data).await?;
        Ok(fetched_data)
    }
    /// Fetch raw JSON text (bypasses typed deserialization to preserve top-level key order)
    pub async fn get_or_fetch_raw_text(
        &self,
        cache_key: &str,
        url: &str,
        ttl: Option<Duration>,
    ) -> Result<String> {
        let ttl = ttl.unwrap_or(self.default_ttl);
        let cache_path = self.get_cache_path(cache_key);
        // Try cache first with TTL check
        if let Some(cached) = self.load_raw_cached_from_disk(&cache_path).await? {
            if self.is_valid(&cached, ttl) {
                println!("Cache hit for raw text '{cache_key}'");
                return Ok(cached.data);
            }
            println!("Cache for raw text '{cache_key}' expired, refetching...");
        }
        println!("Fetching raw JSON from: {url}");
        let text = HTTP_CLIENT
            .get(url)
            .send()
            .await
            .map_err(|e| anyhow!("Failed to fetch {}: {}", url, e))?
            .text()
            .await
            .map_err(|e| anyhow!("Failed to read response text from {}: {}", url, e))?;
        // Save with timestamp wrapper
        self.save_raw_cached_to_disk(&cache_path, &text).await?;
        Ok(text)
    }
    async fn load_raw_cached_from_disk(&self, path: &PathBuf) -> Result<Option<Cached<String>>> {
        if !path.exists() {
            return Ok(None);
        }
        Ok(Some(from_str(&read_to_string(path).await?).map_err(
            |e| anyhow!("Failed to deserialize cached raw text: {}", e),
        )?))
    }
    async fn save_raw_cached_to_disk(&self, path: &PathBuf, text: &str) -> Result<()> {
        if let Some(parent) = path.parent() {
            create_dir_all(parent).await?;
        }
        let json = to_string_pretty(&Cached {
            data: text.to_string(),
            timestamp: Utc::now(),
        })?;
        write(path, json).await?;
        Ok(())
    }
    pub fn get_cache_path(&self, key: &str) -> PathBuf {
        self.project_dirs.cache_dir().join(format!("{key}.json"))
    }
    pub async fn load_from_disk<T: DeserializeOwned>(
        &self,
        path: &PathBuf,
    ) -> Result<Option<Cached<T>>> {
        if !path.exists() {
            return Ok(None);
        }
        Ok(Some(from_str(&read_to_string(path).await?)?))
    }
    fn is_valid<T>(&self, cached: &Cached<T>, ttl: Duration) -> bool {
        Utc::now() - cached.timestamp < ttl
    }
    pub async fn save_to_disk<T: Serialize>(&self, path: &PathBuf, data: &T) -> Result<()> {
        if let Some(parent) = path.parent() {
            create_dir_all(parent).await?;
        }
        write(
            path,
            to_string_pretty(&Cached {
                data,
                timestamp: Utc::now(),
            })?,
        )
        .await?;
        Ok(())
    }
}
