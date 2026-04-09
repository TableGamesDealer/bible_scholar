use super::*;
#[derive(Parser, Debug, Clone)]
/// Arguments for the list command
pub struct ImportArgs {
    /// Choose which to get
    #[arg(short, long, required = false)]
    pub choose: Choose,
    /// Choose which source to get from
    #[arg(short, long)]
    pub source: Source,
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
pub async fn get_bible(import_args: ImportArgs, registry: SourceRegistry) -> anyhow::Result<()> {
    let master = match (import_args.clone().choose, import_args.clone().source) {
        (Choose::Translation, Source::Helloao) => {
            registry
                .hello
                .fetch_complete_translation(&import_args)
                .await
        }
        (Choose::Translation, Source::Amosamevor) => {
            registry
                .amosamevor
                .fetch_complete_translation(&import_args)
                .await
        }
        (Choose::Dataset, Source::Helloao) => {
            registry
                .hello
                .fetch_complete_translation(&import_args)
                .await
        }
        (Choose::Dataset, Source::Amosamevor) => {
            todo!();
        }
        (Choose::Commentary, Source::Helloao) => {
            registry
                .hello
                .fetch_complete_translation(&import_args)
                .await
        }
        (Choose::Commentary, Source::Amosamevor) => {
            todo!()
        }
    }?;
    import_args.write_to(master).await
}
