use coderadar_core::Language;
use std::path::Path;

/// Check if a file path appears to be a test file.
pub fn is_test_file(path: &Path) -> bool {
    let path_str = path.to_string_lossy().to_lowercase();
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_lowercase();

    path_str.contains("/test/")
        || path_str.contains("/tests/")
        || path_str.starts_with("tests/")
        || path_str.starts_with("test/")
        || path_str.contains("/__tests__/")
        || path_str.contains("/spec/")
        || file_name.starts_with("test_")
        || file_name.ends_with("_test.rs")
        || file_name.ends_with("_test.go")
        || file_name.ends_with("_test.dart")
        || file_name.ends_with(".test.ts")
        || file_name.ends_with(".test.js")
        || file_name.ends_with(".spec.ts")
        || file_name.ends_with(".spec.js")
        || file_name.ends_with("Test.java")
        || file_name.ends_with("Tests.java")
}

/// Check if a file appears to be auto-generated.
pub fn is_generated_file(path: &Path) -> bool {
    let path_str = path.to_string_lossy().to_lowercase();
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_lowercase();

    path_str.contains("/.generated/")
        || path_str.contains("/generated/")
        || file_name.ends_with(".generated.dart")
        || file_name.ends_with(".g.dart")
        || file_name.ends_with(".freezed.dart")
        || file_name.ends_with(".pb.go")
        || file_name.ends_with(".pb.dart")
        || file_name.contains(".gen.")
        || file_name.ends_with("_generated.rs")
}

/// Check if language is enabled in config.
pub fn is_language_enabled(language: Language, enabled: &[Language]) -> bool {
    enabled.contains(&language)
}

/// Count lines in source content.
pub fn count_lines(content: &str) -> u32 {
    if content.is_empty() {
        0
    } else {
        content.lines().count() as u32
    }
}

/// Hash file content with BLAKE3.
pub fn hash_content(content: &[u8]) -> String {
    blake3::hash(content).to_hex().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn detects_test_files() {
        assert!(is_test_file(&PathBuf::from("tests/foo.rs")));
        assert!(is_test_file(&PathBuf::from("src/foo_test.rs")));
        assert!(is_test_file(&PathBuf::from("lib/utils.test.ts")));
        assert!(!is_test_file(&PathBuf::from("src/main.rs")));
    }

    #[test]
    fn detects_generated_files() {
        assert!(is_generated_file(&PathBuf::from("lib/model.g.dart")));
        assert!(is_generated_file(&PathBuf::from("lib/user.freezed.dart")));
        assert!(!is_generated_file(&PathBuf::from("lib/main.dart")));
    }

    #[test]
    fn counts_lines() {
        assert_eq!(count_lines(""), 0);
        assert_eq!(count_lines("a\nb\nc"), 3);
    }
}
