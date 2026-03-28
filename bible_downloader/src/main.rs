use bible_downloader::command::{Args, resolve_args};
use clap::Parser;
#[tokio::main]
#[allow(unused)]
async fn main() {
    println!("Start bible_downloader");
    let args = Args::parse();
    // println!("args: {:?}", args);
    resolve_args(args).await;
    println!("Finish bible_downloader");
}
