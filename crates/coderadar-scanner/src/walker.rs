use crate::filters::{
    count_lines, hash_content, is_generated_file, is_language_enabled, is_test_file,
};
use coderadar_config::CodeRadarConfig;
use coderadar_core::{CodeRadarError, Language, ScanResult, ScannedFile};
use ignore::WalkBuilder;
use std::path::{Path, PathBuf};
use std::time::Instant;
use thiserror::Error;
use tracing::{debug, info, warn};

#[derive(Debug, Error)]
pub enum ScanError {
    #[error("scan root does not exist: {0}")]
    RootNotFound(PathBuf),
    #[error("scan root is not a directory: {0}")]
    NotADirectory(PathBuf),
    #[error("failed to read file {path}: {source}")]
    ReadFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// Options for repository scanning.
#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub include_tests: bool,
    pub include_generated: bool,
    pub max_file_size: u64,
    pub enabled_languages: Vec<Language>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            include_tests: true,
            include_generated: false,
            max_file_size: 10 * 1024 * 1024, // 10 MB
            enabled_languages: Language::all().to_vec(),
        }
    }
}

impl ScanOptions {
    pub fn from_config(config: &CodeRadarConfig) -> Self {
        Self {
            include_tests: true,
            include_generated: false,
            max_file_size: 10 * 1024 * 1024,
            enabled_languages: config.languages.enabled_languages(),
        }
    }
}

/// Walks a repository and collects analyzable source files.
pub struct RepositoryScanner {
    root: PathBuf,
    options: ScanOptions,
    extra_ignore: Vec<String>,
}

impl RepositoryScanner {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            options: ScanOptions::default(),
            extra_ignore: Vec::new(),
        }
    }

    pub fn with_options(mut self, options: ScanOptions) -> Self {
        self.options = options;
        self
    }

    pub fn with_extra_ignore(mut self, patterns: Vec<String>) -> Self {
        self.extra_ignore = patterns;
        self
    }

    pub fn from_config(root: impl Into<PathBuf>, config: &CodeRadarConfig) -> Self {
        Self {
            root: root.into(),
            options: ScanOptions::from_config(config),
            extra_ignore: config.ignore.paths.clone(),
        }
    }

    /// Scan the repository and return file metadata.
    pub fn scan(&self) -> Result<ScanResult, ScanError> {
        let start = Instant::now();

        if !self.root.exists() {
            return Err(ScanError::RootNotFound(self.root.clone()));
        }
        if !self.root.is_dir() {
            return Err(ScanError::NotADirectory(self.root.clone()));
        }

        let mut files = Vec::new();
        let mut skipped = 0u64;
        let mut total_lines = 0u64;
        let mut total_bytes = 0u64;

        let mut walker = WalkBuilder::new(&self.root);
        walker
            .hidden(true)
            .git_ignore(true)
            .git_global(true)
            .git_exclude(true)
            .ignore(true)
            .parents(true);

        for pattern in &self.extra_ignore {
            walker.add_custom_ignore_filename(pattern);
        }

        let walker = walker.build();

        for entry in walker {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    warn!(error = %e, "walker error, skipping entry");
                    skipped += 1;
                    continue;
                }
            };

            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            let metadata = match std::fs::metadata(path) {
                Ok(m) => m,
                Err(e) => {
                    warn!(path = %path.display(), error = %e, "failed to stat file");
                    skipped += 1;
                    continue;
                }
            };

            if metadata.len() > self.options.max_file_size {
                debug!(path = %path.display(), size = metadata.len(), "skipping large file");
                skipped += 1;
                continue;
            }

            let language = Language::from_path(path);
            let language = match language {
                Some(lang) if is_language_enabled(lang, &self.options.enabled_languages) => lang,
                _ => {
                    skipped += 1;
                    continue;
                }
            };

            let is_test = is_test_file(path);
            if is_test && !self.options.include_tests {
                skipped += 1;
                continue;
            }

            let is_generated = is_generated_file(path);
            if is_generated && !self.options.include_generated {
                skipped += 1;
                continue;
            }

            let content = match std::fs::read(path) {
                Ok(c) => c,
                Err(e) => {
                    warn!(path = %path.display(), error = %e, "failed to read file");
                    skipped += 1;
                    continue;
                }
            };

            let content_str = match std::str::from_utf8(&content) {
                Ok(s) => s,
                Err(_) => {
                    debug!(path = %path.display(), "skipping binary file");
                    skipped += 1;
                    continue;
                }
            };

            let relative_path = path
                .strip_prefix(&self.root)
                .unwrap_or(path)
                .to_string_lossy()
                .to_string();

            let line_count = count_lines(content_str);
            let content_hash = hash_content(&content);
            let byte_size = metadata.len();

            total_lines += u64::from(line_count);
            total_bytes += byte_size;

            files.push(ScannedFile {
                path: path.to_path_buf(),
                relative_path,
                language: Some(language),
                content_hash,
                line_count,
                byte_size,
                is_test,
                is_generated,
            });
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        let total_files = files.len() as u64;

        info!(
            root = %self.root.display(),
            files = total_files,
            lines = total_lines,
            skipped = skipped,
            duration_ms = duration_ms,
            "repository scan complete"
        );

        Ok(ScanResult {
            root: self.root.clone(),
            files,
            total_files,
            total_lines,
            total_bytes,
            duration_ms,
            skipped_files: skipped,
        })
    }

    /// Read file content for a scanned file.
    pub fn read_file(path: &Path) -> Result<String, ScanError> {
        std::fs::read_to_string(path).map_err(|source| ScanError::ReadFile {
            path: path.to_path_buf(),
            source,
        })
    }
}

impl From<ScanError> for CodeRadarError {
    fn from(err: ScanError) -> Self {
        CodeRadarError::Other(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn setup_test_repo() -> TempDir {
        let dir = TempDir::new().unwrap();
        let root = dir.path();

        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("node_modules/pkg")).unwrap();
        fs::create_dir_all(root.join("target/debug")).unwrap();

        fs::write(
            root.join("src/main.rs"),
            "fn main() {\n    println!(\"hello\");\n}\n",
        )
        .unwrap();
        fs::write(
            root.join("src/lib.dart"),
            "void main() {\n  print('hello');\n}\n",
        )
        .unwrap();
        fs::write(
            root.join("node_modules/pkg/index.js"),
            "module.exports = {}",
        )
        .unwrap();
        fs::write(root.join("README.md"), "# Test").unwrap();
        fs::write(root.join(".gitignore"), "target/\nnode_modules/\n").unwrap();
        // Initialize git so ignore rules apply
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(root)
            .output()
            .ok();

        dir
    }

    #[test]
    fn scans_source_files_only() {
        let dir = setup_test_repo();
        let scanner = RepositoryScanner::new(dir.path());
        let result = scanner.scan().unwrap();

        assert!(result.total_files >= 2);
        let extensions: Vec<_> = result
            .files
            .iter()
            .filter_map(|f| f.path.extension().and_then(|e| e.to_str()))
            .collect();
        assert!(extensions.contains(&"rs"));
        assert!(extensions.contains(&"dart"));
        assert!(!extensions.contains(&"js"));
        assert!(!extensions.contains(&"md"));
    }

    #[test]
    fn respects_language_filter() {
        let dir = setup_test_repo();
        let options = ScanOptions {
            enabled_languages: vec![Language::Rust],
            ..Default::default()
        };
        let scanner = RepositoryScanner::new(dir.path()).with_options(options);
        let result = scanner.scan().unwrap();

        assert_eq!(result.total_files, 1);
        assert_eq!(result.files[0].language, Some(Language::Rust));
    }

    #[test]
    fn computes_content_hash() {
        let dir = setup_test_repo();
        let scanner = RepositoryScanner::new(dir.path());
        let result = scanner.scan().unwrap();
        assert!(!result.files[0].content_hash.is_empty());
    }
}
