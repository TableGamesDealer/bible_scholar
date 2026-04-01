use bible_downloader::cli::args::Args;
use clap::Parser;
#[tokio::main]
#[allow(unused)]
async fn main() {
    println!("Start bible_downloader");
    let resolve_args = Args::parse().resolve_args().await;
    if let Err(e) = resolve_args {
        eprintln!("\nError: {}\n", e);
    }
    println!("Finish bible_downloader");
}
