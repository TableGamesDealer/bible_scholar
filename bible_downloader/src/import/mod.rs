use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
};

use crate::{
    cache::ApiCache,
    helloao_api::{CompleteTranslation, format_translation},
};
use anyhow::anyhow;
use directories::BaseDirs;

pub async fn get_bible(
    translation_id: String,
    output_path: String,
    format: bool,
    force_overwrite: bool,
) -> anyhow::Result<()> {
    let cache = ApiCache::new()?;
    let complete_translations: CompleteTranslation = cache
        .get_or_fetch(
            &format!("complete_{translation_id}"),
            &format!("https://bible.helloao.org/api/{translation_id}/complete.json"),
            None,
        )
        .await
        .map_err(|x| anyhow!("Could not fetch {translation_id}\n{}", x))?;
    let mut path = PathBuf::from(&output_path);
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
    let mut file = if force_overwrite {
        File::create(&path)?
    } else {
        match File::create_new(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                panic!(
                    "File already exists at: {}\nUse --force to overwrite.",
                    path.display()
                );
            }
            Err(e) => return Err(e.into()),
        }
    };
    if format {
        serde_json::to_writer_pretty(&mut file, &complete_translations)?;
    } else {
        file.write_all(format_translation(&complete_translations).as_bytes())?;
    }

    file.flush()?;

    println!("✅ Saved to: {}", path.display());
    Ok(())
}
