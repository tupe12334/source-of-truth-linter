use std::path::PathBuf;

use clap::Parser;
use source_of_truth_linter::{ScanOptions, scan};

#[derive(Debug, Parser)]
#[command(author, version, about)]
struct Cli {
    /// Scan Markdown files in nested directories.
    #[arg(short, long)]
    recursive: bool,

    /// Directory or Markdown file to scan.
    #[arg(default_value = ".")]
    path: PathBuf,
}

fn main() {
    let cli = Cli::parse();
    let options = ScanOptions {
        recursive: cli.recursive,
        ..ScanOptions::default()
    };

    let findings = match scan(&cli.path, options) {
        Ok(findings) => findings,
        Err(error) => {
            eprintln!("source-of-truth-linter: {error}");
            std::process::exit(2);
        }
    };

    if findings.is_empty() {
        println!("No source-of-truth violations found.");
        return;
    }

    for finding in &findings {
        println!(
            "{}:{}: {}: {}",
            finding.path.display(),
            finding.line,
            finding.rule,
            finding.message
        );
    }
    eprintln!("Found {} violation(s).", findings.len());
    std::process::exit(1);
}
