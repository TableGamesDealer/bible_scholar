use chrono::{DateTime, Duration, Utc};
use directories::ProjectDirs;
use reqwest::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{fmt::Debug, path::PathBuf, sync::LazyLock};
use tokio::fs;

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
    pub fn new() -> anyhow::Result<Self> {
        let project_dirs = ProjectDirs::from("org", "helloao", "bible-app").ok_or(
            anyhow::Error::msg("Failed to determine project directories"),
        )?;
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
    ) -> Result<T, Box<dyn std::error::Error>> {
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
        let fresh_data = match HTTP_CLIENT.get(url).send().await {
            Ok(a) => a,
            Err(e) => panic!("error: {}", e,),
        };
        let fooo = match fresh_data.error_for_status() {
            Ok(a) => a,
            Err(e) => panic!("error: {}", e,),
        };
        let bar = match fooo.json().await {
            Ok(a) => a,
            Err(e) => panic!(
                "error: {}\n{}",
                e,
                HTTP_CLIENT
                    .get(url)
                    .send()
                    .await?
                    .error_for_status()?
                    .text()
                    .await
                    .unwrap()
            ),
        };

        println!("Fetched successful");
        self.save_to_disk(&cache_path, &bar).await?;
        Ok(bar)
    }
    /// Fetch raw JSON text (bypasses typed deserialization to preserve top-level key order)
    pub async fn get_or_fetch_raw_text(
        &self,
        cache_key: &str,
        url: &str,
        ttl: Option<Duration>,
    ) -> anyhow::Result<String> {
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
        let response = HTTP_CLIENT
            .get(url)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("Failed to fetch {}: {}", url, e))?;

        let text = response
            .text()
            .await
            .map_err(|e| anyhow::anyhow!("Failed to read response text from {}: {}", url, e))?;

        // Save with timestamp wrapper
        self.save_raw_cached_to_disk(&cache_path, &text).await?;

        Ok(text)
    }
    async fn load_raw_cached_from_disk(
        &self,
        path: &PathBuf,
    ) -> anyhow::Result<Option<Cached<String>>> {
        if !path.exists() {
            return Ok(None);
        }
        let content = tokio::fs::read_to_string(path).await?;
        let cached: Cached<String> = serde_json::from_str(&content)
            .map_err(|e| anyhow::anyhow!("Failed to deserialize cached raw text: {}", e))?;
        Ok(Some(cached))
    }
    async fn save_raw_cached_to_disk(&self, path: &PathBuf, text: &str) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let cached = Cached {
            data: text.to_string(),
            timestamp: Utc::now(),
        };

        let json = serde_json::to_string_pretty(&cached)?;
        tokio::fs::write(path, json).await?;
        Ok(())
    }
    pub fn get_cache_path(&self, key: &str) -> PathBuf {
        let cache_dir = self.project_dirs.cache_dir();
        cache_dir.join(format!("{key}.json"))
    }
    pub async fn load_from_disk<T: DeserializeOwned>(
        &self,
        path: &PathBuf,
    ) -> Result<Option<Cached<T>>, Box<dyn std::error::Error>> {
        if !path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(path).await?;
        let cached: Cached<T> = serde_json::from_str(&content)?;
        Ok(Some(cached))
    }
    fn is_valid<T>(&self, cached: &Cached<T>, ttl: Duration) -> bool {
        Utc::now() - cached.timestamp < ttl
    }
    pub async fn save_to_disk<T: Serialize>(
        &self,
        path: &PathBuf,
        data: &T,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).await?;
        }
        let cached = Cached {
            data,
            timestamp: Utc::now(),
        };
        let json = serde_json::to_string_pretty(&cached)?;
        fs::write(path, json).await?;
        Ok(())
    }
}
