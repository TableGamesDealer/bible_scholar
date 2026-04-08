use crate::core::traits::format::TextFormat;
use anyhow::anyhow;
use directories::BaseDirs;
use serde::Serialize;
use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
};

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
