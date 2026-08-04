use clap::Parser;
use source_of_truth_linter::ScanOptions;

#[derive(Debug, Parser)]
#[command(author, version, about)]
struct Cli {
    /// Scan Markdown files in nested directories.
    #[arg(short, long)]
    recursive: bool,
}

fn main() {
    let cli = Cli::parse();
    let options = ScanOptions {
        recursive: cli.recursive,
        ..ScanOptions::default()
    };

    println!("recursive: {}", options.recursive);
    println!("rules: all");
}
