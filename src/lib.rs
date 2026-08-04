use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    EnvInMarkdown,
    NpmScriptsInMarkdown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSelection {
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanOptions {
    pub recursive: bool,
    pub rules: RuleSelection,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            recursive: false,
            rules: RuleSelection::All,
        }
    }
}

pub const DEFAULT_RULES: &[Rule] = &[Rule::EnvInMarkdown, Rule::NpmScriptsInMarkdown];

pub fn markdown_files(root: &Path, recursive: bool) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_markdown_files(root, recursive, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_markdown_files(
    directory: &Path,
    recursive: bool,
    files: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() && recursive {
            collect_markdown_files(&path, true, files)?;
        } else if path.is_file() && is_markdown(&path) {
            files.push(path);
        }
    }
    Ok(())
}

fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "md")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_options_apply_all_rules_by_default() {
        let options = ScanOptions::default();

        assert!(!options.recursive);
        assert_eq!(options.rules, RuleSelection::All);
        assert_eq!(DEFAULT_RULES.len(), 2);
    }

    #[test]
    fn recursive_scan_finds_markdown_files_in_nested_directories() {
        let root =
            std::env::temp_dir().join(format!("source-of-truth-linter-{}", std::process::id()));
        let nested = root.join("nested");
        std::fs::create_dir_all(&nested).expect("create test directories");
        std::fs::write(root.join("README.md"), "# root").expect("write root markdown");
        std::fs::write(nested.join("guide.md"), "# nested").expect("write nested markdown");

        let files = markdown_files(&root, true).expect("scan markdown files");

        assert_eq!(files.len(), 2);
        assert!(files.iter().any(|path| path.ends_with("README.md")));
        assert!(files.iter().any(|path| path.ends_with("guide.md")));
        std::fs::remove_dir_all(root).expect("remove test directories");
    }
}
