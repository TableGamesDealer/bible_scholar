use chrono::{DateTime, Duration, Utc};
use directories::ProjectDirs;
use reqwest::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{fmt::Debug, path::PathBuf, sync::LazyLock};
use tokio::fs;

pub static HTTP_CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::builder()
        .user_agent("bible-downloader/0.1.0[](https://github.com/TableGamesDealer/bible_scholar)") // Change to your repo/username
        .build()
        .expect("Failed to build HTTP client")
});
const DEFAULT_TTL: Duration = Duration::hours(24);
#[derive(Serialize, Deserialize, Debug, Clone)]
struct Cached<T> {
    data: T,
    timestamp: DateTime<Utc>,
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
    pub async fn get_or_fetch<T>(
        &self,
        cache_key: &str,
        url: &str,
        ttl: Option<Duration>,
    ) -> Result<T, Box<dyn std::error::Error>>
    where
        T: Serialize + DeserializeOwned + Debug + Clone + Send + Sync + 'static,
    {
        let ttl = ttl.unwrap_or(self.default_ttl);
        let cache_path = self.get_cache_path(cache_key);

        if let Some(cached) = self.load_from_disk::<T>(&cache_path).await? {
            if self.is_valid(&cached, ttl) {
                println!("Cache hit for '{cache_key}' ...");
                return Ok(cached.data);
            }
            println!("Cache for '{cache_key}' expired, refetching...");
        }

        println!("Fetching from API: {url}");

        // Use the shared client instead of reqwest::get
        let fresh_data: T = HTTP_CLIENT
            .get(url)
            .send()
            .await?
            .error_for_status()? // Good practice
            .json()
            .await?;

        println!("Fetched successful");
        self.save_to_disk(&cache_path, &fresh_data).await?;
        Ok(fresh_data)
    }
    fn get_cache_path(&self, key: &str) -> PathBuf {
        let cache_dir = self.project_dirs.cache_dir();
        cache_dir.join(format!("{key}.json"))
    }
    async fn load_from_disk<T: DeserializeOwned>(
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
    async fn save_to_disk<T: Serialize>(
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
