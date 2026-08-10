use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    EnvInMarkdown,
    NpmScriptsInMarkdown,
}

impl Rule {
    fn message(self) -> &'static str {
        match self {
            Self::EnvInMarkdown => "environment-variable definitions belong in .env.example",
            Self::NpmScriptsInMarkdown => "NPM script dictionaries belong in package.json",
        }
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::EnvInMarkdown => "env-in-markdown",
            Self::NpmScriptsInMarkdown => "npm-scripts-in-markdown",
        };
        formatter.write_str(name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSelection {
    All,
}

impl RuleSelection {
    fn includes(self, _rule: Rule) -> bool {
        matches!(self, Self::All)
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub path: PathBuf,
    pub line: usize,
    pub rule: Rule,
    pub message: &'static str,
}

pub const DEFAULT_RULES: &[Rule] = &[Rule::EnvInMarkdown, Rule::NpmScriptsInMarkdown];

pub fn scan(root: &Path, options: ScanOptions) -> io::Result<Vec<Finding>> {
    let files = if root.is_file() {
        vec![root.to_path_buf()]
    } else {
        markdown_files(root, options.recursive)?
    };

    let mut findings = Vec::new();
    for path in files {
        if path.extension().is_some_and(|extension| extension == "md") {
            let content = std::fs::read_to_string(&path)?;
            findings.extend(scan_markdown(&path, &content, options.rules));
        }
    }
    Ok(findings)
}

#[must_use]
pub fn scan_markdown(path: &Path, markdown: &str, rules: RuleSelection) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut fence: Option<String> = None;

    for (index, line) in markdown.lines().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim_start();
        if let Some(language) = trimmed.strip_prefix("```") {
            if fence.is_some() {
                fence = None;
            } else {
                fence = Some(language.trim().to_ascii_lowercase());
            }
            continue;
        }

        let Some(language) = fence.as_deref() else {
            continue;
        };

        if rules.includes(Rule::EnvInMarkdown) && is_env_code(language) && is_env_assignment(line) {
            findings.push(Finding {
                path: path.to_path_buf(),
                line: line_number,
                rule: Rule::EnvInMarkdown,
                message: Rule::EnvInMarkdown.message(),
            });
        }

        if rules.includes(Rule::NpmScriptsInMarkdown) && is_scripts_dictionary(line) {
            findings.push(Finding {
                path: path.to_path_buf(),
                line: line_number,
                rule: Rule::NpmScriptsInMarkdown,
                message: Rule::NpmScriptsInMarkdown.message(),
            });
        }
    }
    findings
}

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

fn is_env_code(language: &str) -> bool {
    language.is_empty()
        || matches!(
            language,
            "env" | "dotenv" | "shell" | "sh" | "bash" | "zsh" | "text"
        )
}

fn is_env_assignment(line: &str) -> bool {
    let trimmed = line.trim();
    let without_export = trimmed.strip_prefix("export ").unwrap_or(trimmed);
    let Some((key, _value)) = without_export.split_once('=') else {
        return false;
    };
    let key = key.trim();
    !key.is_empty()
        && key.chars().all(|character| {
            character.is_ascii_uppercase() || character.is_ascii_digit() || character == '_'
        })
        && key
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_uppercase() || character == '_')
}

fn is_scripts_dictionary(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.contains("\"scripts\"") && trimmed.contains('{')
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn env_rule_reports_assignments_inside_markdown_code_blocks() {
        let markdown = "# Setup\n\n```dotenv\nAPP_ENV=development\n```\n";

        let findings = scan_markdown(Path::new("README.md"), markdown, RuleSelection::All);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, Rule::EnvInMarkdown);
        assert_eq!(findings[0].line, 4);
    }

    #[test]
    fn npm_rule_reports_scripts_dictionaries_inside_markdown_code_blocks() {
        let markdown = "```json\n{\n  \"scripts\": {\n    \"test\": \"cargo test\"\n  }\n}\n```\n";

        let findings = scan_markdown(Path::new("README.md"), markdown, RuleSelection::All);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, Rule::NpmScriptsInMarkdown);
        assert_eq!(findings[0].line, 3);
    }

    #[test]
    fn prose_and_links_to_canonical_files_are_not_reported() {
        let markdown =
            "Use `APP_ENV` from [.env.example](.env.example).\nRun `npm test` from package.json.\n";

        let findings = scan_markdown(Path::new("README.md"), markdown, RuleSelection::All);

        assert!(findings.is_empty());
    }

    #[test]
    fn recursive_scan_finds_violations_in_nested_markdown_files() {
        let root = std::env::temp_dir().join(format!(
            "source-of-truth-linter-{}-{}",
            std::process::id(),
            unique_suffix()
        ));
        let nested = root.join("nested");
        std::fs::create_dir_all(&nested).expect("create test directories");
        std::fs::write(root.join("README.md"), "```dotenv\nROOT_VALUE=one\n```\n")
            .expect("write root markdown");
        std::fs::write(nested.join("guide.md"), "```json\n{\"scripts\": {}}\n```\n")
            .expect("write nested markdown");

        let findings = scan(
            &root,
            ScanOptions {
                recursive: true,
                ..ScanOptions::default()
            },
        )
        .expect("scan markdown files");

        assert_eq!(findings.len(), 2);
        std::fs::remove_dir_all(root).expect("remove test directories");
    }

    fn unique_suffix() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock is after Unix epoch")
            .as_nanos()
    }
}
