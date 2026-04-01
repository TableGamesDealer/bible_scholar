use crate::{
    cli::args::Choose,
    core::{
        master_models::MasterCompleteTranslation,
        traits::{GetFromAPI, WriteArgs},
    },
    sources::helloao::models::HelloaoCompleteTranslation,
};
use clap::Parser;
use std::path::PathBuf;
#[derive(Parser, Debug)]
/// Arguments for the list command
pub struct ImportArgs {
    /// Choose which to get
    #[arg(short, long, required = false)]
    pub choose: Choose,
    /// Choose which source to get from [TODO: does nothing]
    #[arg(short, long, required = false)]
    pub source: bool,
    /// ID to get specific translation
    #[arg(short, long, required = true)]
    pub translation_id: String,
    /// Where to save the file to
    #[arg(short, long, required = false)]
    pub output_path: PathBuf,
    /// Choose what to format as
    #[arg(short, long, required = false)]
    pub format: bool,
    /// Overwrite destination file
    #[arg(short = 'F', long, required = false)]
    pub force_overwrite: bool,
    /// also print to stdout
    #[arg(
            short = 'p',
            long,
            required = false,
            // conflicts_with = "list_available_languages"
        )]
    pub print_to_stdout: bool,
}
impl WriteArgs for ImportArgs {
    fn try_get_path(&self) -> Option<PathBuf> {
        Some(self.output_path.clone())
    }
    fn get_force_overwrite(&self) -> bool {
        self.force_overwrite
    }
    fn get_format(&self) -> bool {
        self.format
    }
    fn get_print(&self) -> bool {
        self.print_to_stdout
    }
}
pub async fn get_bible(import_args: ImportArgs) -> anyhow::Result<()> {
    let complete_translations = HelloaoCompleteTranslation::get_or_fetch(&import_args).await?;
    let x: MasterCompleteTranslation = complete_translations.into();
    // println!("{:?}", x);
    import_args.write_to(x)
}
