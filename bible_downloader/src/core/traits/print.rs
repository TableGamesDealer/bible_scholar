use anyhow::Result;
use std::{
    fmt::Display,
    fs::{create_dir_all, write},
    path::PathBuf,
};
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
                create_dir_all(parent)?;
            }
            write(&path, self.to_string())?;
        }
        Ok(self)
    }
}
impl Print for String {}
