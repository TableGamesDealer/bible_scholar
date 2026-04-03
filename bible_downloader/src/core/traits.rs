use std::{
    fmt::Display,
    fs::{self, File},
    io::Write,
    path::PathBuf,
};

use anyhow::{Error, Result, anyhow};
use chrono::Duration;
use directories::BaseDirs;
use serde::{Serialize, de::DeserializeOwned};

use crate::{
    cli::commands::{ImportArgs, ListArgs},
    core::cache::ApiCache,
};
pub trait ApiResponse:
    Sized + Serialize + DeserializeOwned + Send + Sync + Clone + 'static
{
    #[allow(async_fn_in_trait)]
    async fn get(cache_key: &str, url: &str, ttl: Option<Duration>) -> Result<Self, Error> {
        let data = ApiCache::new()?
            .get_or_fetch(cache_key, url, ttl)
            .await
            .map_err(|e| anyhow::anyhow!("Cache fetch failed: {}", e))?;
        Ok(data)
    }
}
pub trait GetEnglishName {
    fn get_english_name(&self) -> String;
    fn get_language_english_name(&self) -> String;
    fn get_id(&self) -> String;
    fn get_url(&self) -> String;
}
pub trait FormatResponse: Sized + Serialize {
    type Doot: 'static + GetEnglishName;
    fn get_vec(&mut self) -> &mut Vec<Self::Doot>;
    fn what_am_i() -> &'static str;
    fn resolve(&mut self, list_args: &ListArgs) -> Result<()> {
        let str = if list_args.list_available_languages {
            self.get_vec().dedup_by_key(|x| x.get_english_name());
            self.get_vec()
                .iter()
                .map(|x| x.get_language_english_name().clone())
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            if let Some(string) = &list_args.filter_by_languages {
                self.get_vec().retain(|translation| {
                    let lang = translation.get_language_english_name().to_lowercase();
                    string.to_lowercase().contains(&lang)
                });
            }
            if list_args.keep_format {
                serde_json::to_string(&self).map_err(|x| anyhow!("{x}"))?
            } else {
                self.get_vec()
                    .iter()
                    .map(|x| {
                        let mut s = String::new();
                        if list_args.show_book_language {
                            s = format!("Language: {}", &x.get_language_english_name());
                        }
                        if list_args.show_book_id && s.is_empty() {
                            s = format!("id: {}", &x.get_id());
                        } else if list_args.show_book_id {
                            s = format!("{} | id: {}", s, &x.get_id());
                        }
                        if s.is_empty() {
                            s = format!("{}: {}", Self::what_am_i(), &x.get_english_name());
                        } else {
                            s = format!("{} | bible_name: {}", s, &x.get_english_name());
                        }
                        if list_args.show_book_url {
                            s = format!(
                                "{} | book_url: https://bible.helloao.org{}",
                                s,
                                &x.get_url()
                            );
                        }
                        s
                    })
                    .collect::<Vec<String>>()
                    .join("\n")
            }
        };
        list_args.print_if(&str).write_to(str)
    }
}
pub trait Print: Sized + Display {
    fn print(self) -> Self {
        println!("{}", &self);
        self
    }
    fn print_if(self, boolean: &bool) -> Self {
        if *boolean {
            println!("{}", &self);
        }
        self
    }
    fn write_if(self, output_path: Option<PathBuf>) -> Result<Self> {
        if let Some(path) = output_path {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, self.to_string())?;
        }
        Ok(self)
    }
}
impl Print for String {}
pub trait WriteArgs: Sized {
    fn try_get_path(&self) -> Option<PathBuf>;
    fn get_force_overwrite(&self) -> bool;
    fn get_format(&self) -> bool;
    fn get_print(&self) -> bool;
    fn print_if(&self, to_print: &String) -> &Self {
        if self.get_print() {
            println!("{}", &to_print);
        }
        self
    }
    fn write_to<B: Serialize + TextFormat + ToString>(&self, b: B) -> Result<(), anyhow::Error> {
        let mut path = match self.try_get_path() {
            Some(p) => p,
            None => Err(anyhow!("Failed to find an output path to write to!"))?,
        };
        if let Some(path_str) = path.to_str()
            && path_str.starts_with('~')
            && let Some(base_dirs) = BaseDirs::new()
        {
            let home = base_dirs.home_dir();
            let expanded = path_str.replacen('~', &home.to_string_lossy(), 1);
            path = PathBuf::from(expanded);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = if self.get_force_overwrite() {
            println!(
                "File already exists! Forcing overwrite of {}",
                path.canonicalize()?.display()
            );
            File::create(&path)?
        } else {
            File::create_new(&path).map_err(|x| {
                anyhow!(
                    "File already exists at: {}\nUse -F/--force to overwrite.\n{}",
                    path.display(),
                    x
                )
            })?
        };
        match self.get_format() {
            true => file.write_all(
                serde_json::from_str::<serde_json::Value>(b.to_string().as_str())?
                    .to_string()
                    .as_bytes(),
            ),
            false => file.write_all(b.format_to_txt().as_bytes()),
        }?;
        file.flush()?;
        println!("✅ Saved to: {}", path.display());
        Ok(())
    }
}
pub trait TextFormat {
    fn format_to_txt(&self) -> String;
}
impl TextFormat for String {
    fn format_to_txt(&self) -> String {
        self.clone()
    }
}
#[allow(async_fn_in_trait)]
pub trait GetFromAPI: 'static + Sized + Send + Sync + Clone + Serialize + DeserializeOwned {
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
    async fn get_or_fetch_list(import_args: &ListArgs) -> Result<Self> {
        let cache = ApiCache::new()?;
        cache
            .get_or_fetch(&Self::make_cache_key("Foo"), &Self::make_url("Bar"), None)
            .await
            .map_err(|x| anyhow!("Could not fetch {}\n{}", "Baz", x))
    }
    fn make_cache_key(translation_id: &str) -> String;
    fn make_url(translation_id: &str) -> String;
}
