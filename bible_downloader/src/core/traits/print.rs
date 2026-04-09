use super::*;
#[allow(async_fn_in_trait)]
pub trait Print: Sized + Display {
    async fn print(self) -> Self {
        println!("{}", &self);
        self
    }
    async fn print_if(self, boolean: &bool) -> Self {
        if *boolean {
            println!("{}", &self);
        }
        self
    }
    async fn write_if(self, output_path: Option<PathBuf>) -> Result<Self> {
        if let Some(path) = output_path {
            if let Some(parent) = path.parent() {
                create_dir_all(parent).await?;
            }
            write(&path, self.to_string()).await?;
        }
        Ok(self)
    }
}
impl Print for String {}
