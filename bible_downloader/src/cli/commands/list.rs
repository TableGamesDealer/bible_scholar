use super::*;
#[derive(Parser, Debug, Clone)]
/// Arguments for the list command
pub struct ListArgs {
    #[arg(short, long, required = false)]
    pub choose: Choose,
    #[arg(short, long)]
    pub source: Option<Source>,
    #[arg(
        short = 'a',
        long,
        required = false,
        conflicts_with = "filter_by_languages"
    )]
    /// Filter output with desired languages <english/Russian/GREEK>
    pub list_available_languages: bool,
    #[arg(
        short = 'f',
        long,
        required = false,
        conflicts_with = "list_available_languages",
        help = "list desired languages ex: english/russian/spanish"
    )]
    pub filter_by_languages: Option<String>,
    #[arg(
        short = 'l',
        long,
        required = false,
        conflicts_with = "list_available_languages"
    )]
    pub show_book_language: bool,
    #[arg(
        short = 'u',
        long,
        required = false,
        conflicts_with = "list_available_languages"
    )]
    pub show_book_url: bool,
    #[arg(
        short = 'i',
        long,
        required = false,
        conflicts_with = "list_available_languages"
    )]
    pub show_book_id: bool,
    #[arg(
            short = 'p',
            long,
            required = false,
            // conflicts_with = "list_available_languages"
        )]
    pub print_to_stdout: bool,
    #[arg(
        short = 'k',
        long,
        required = false,
        conflicts_with = "list_available_languages",
        default_value_t = false
    )]
    pub keep_format: bool,
    #[arg(
        short = 'o',
        long,
        required = false,
        conflicts_with = "list_available_languages"
    )]
    pub output_path: Option<PathBuf>,
    /// Overwrite destination file
    #[arg(short = 'F', long, required = false)]
    pub force_overwrite: bool,
}
impl WriteArgs for ListArgs {
    fn try_get_path(&self) -> Option<PathBuf> {
        self.output_path.clone()
    }
    fn get_force_overwrite(&self) -> bool {
        self.force_overwrite
    }
    fn get_format(&self) -> bool {
        self.keep_format
    }
    fn get_print(&self) -> bool {
        self.print_to_stdout
    }
}
/// Returns a list of desired items
pub async fn get_list(list_args: &ListArgs, registry: &SourceRegistry) -> Result<()> {
    let output = match (list_args.clone().choose, list_args.clone().source) {
        (Choose::Translation, Some(Source::Helloao)) => registry.hello.list_translations().await,
        (Choose::Translation, Some(Source::Amosamevor)) => {
            registry.amosamevor.list_translations().await
        }
        (Choose::Translation, None) => Ok([
            registry.hello.list_translations().await?,
            registry.amosamevor.list_translations().await?,
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()),
        (Choose::Dataset, Some(Source::Helloao)) => registry.hello.list_datasets().await,
        (Choose::Dataset, Some(Source::Amosamevor)) => {
            todo!();
        }
        (Choose::Dataset, None) => Ok([registry.hello.list_datasets().await?]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()),
        (Choose::Commentary, Some(Source::Helloao)) => registry.hello.list_commentaries().await,
        (Choose::Commentary, Some(Source::Amosamevor)) => {
            todo!()
        }
        (Choose::Commentary, None) => Ok([registry.hello.list_commentaries().await?]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()),
    }?
    .format_list(list_args);
    list_args.write_to(output).await
}
