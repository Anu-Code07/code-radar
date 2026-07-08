use coderadar_core::ParsedFile;

const MAX_SNIPPET_CHARS: usize = 2_500;
const MAX_FILES_PER_BATCH: usize = 6;

/// A source file snippet sent to the AI for review.
#[derive(Debug, Clone)]
pub struct UiFileSnippet {
    pub path: String,
    pub language: String,
    pub content: String,
    pub component_names: Vec<String>,
}

/// Collect Flutter/React UI files suitable for design-system and rules review.
pub fn collect_ui_snippets(files: &[ParsedFile]) -> Vec<UiFileSnippet> {
    collect_snippets(files, is_ui_file)
}

/// Collect state-management files (BLoC, Riverpod, Redux, Zustand).
pub fn collect_state_snippets(files: &[ParsedFile]) -> Vec<UiFileSnippet> {
    collect_snippets(files, is_state_file)
}

/// Collect test files for gap analysis.
pub fn collect_test_snippets(files: &[ParsedFile]) -> Vec<UiFileSnippet> {
    collect_snippets(files, is_test_file)
}

/// Collect route/navigation configuration files.
pub fn collect_navigation_snippets(files: &[ParsedFile]) -> Vec<UiFileSnippet> {
    collect_snippets(files, is_navigation_file)
}

fn collect_snippets(
    files: &[ParsedFile],
    filter: fn(&ParsedFile) -> bool,
) -> Vec<UiFileSnippet> {
    files
        .iter()
        .filter(|f| filter(f))
        .map(to_snippet)
        .collect()
}

fn to_snippet(f: &ParsedFile) -> UiFileSnippet {
    UiFileSnippet {
        path: f.path.clone(),
        language: format!("{:?}", f.language).to_lowercase(),
        content: truncate(&f.content, MAX_SNIPPET_CHARS),
        component_names: f
            .extracted_units
            .iter()
            .map(|u| u.name.clone())
            .collect(),
    }
}

pub fn batch_snippets(snippets: &[UiFileSnippet]) -> Vec<Vec<UiFileSnippet>> {
    snippets
        .chunks(MAX_FILES_PER_BATCH)
        .map(|chunk| chunk.to_vec())
        .collect()
}

pub fn format_snippets_for_prompt(snippets: &[UiFileSnippet]) -> String {
    snippets
        .iter()
        .map(|s| {
            let components = if s.component_names.is_empty() {
                String::new()
            } else {
                format!("\nComponents: {}", s.component_names.join(", "))
            };
            format!(
                "### File: {} ({})\n```{}\n{}\n```{}",
                s.path, s.language, s.language, s.content, components
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn is_ui_file(file: &ParsedFile) -> bool {
    let path_lower = file.path.to_lowercase();
    let content = &file.content;

    match file.language {
        coderadar_core::Language::Dart => {
            path_lower.contains("/presentation/")
                || path_lower.contains("/widgets/")
                || path_lower.contains("/pages/")
                || path_lower.contains("/screens/")
                || content.contains("extends StatelessWidget")
                || content.contains("extends StatefulWidget")
        }
        coderadar_core::Language::TypeScript | coderadar_core::Language::JavaScript => {
            path_lower.ends_with(".tsx")
                || path_lower.ends_with(".jsx")
                || path_lower.contains("/components/")
                || path_lower.contains("/pages/")
                || content.contains("export default function")
                || content.contains("export function")
        }
        _ => false,
    }
}

fn is_state_file(file: &ParsedFile) -> bool {
    let path_lower = file.path.to_lowercase();
    let content = &file.content;

    path_lower.contains("/bloc/")
        || path_lower.contains("/cubit/")
        || path_lower.contains("/riverpod/")
        || path_lower.contains("/providers/")
        || path_lower.contains("/store/")
        || path_lower.contains("/redux/")
        || content.contains("extends Bloc<")
        || content.contains("extends Cubit<")
        || content.contains("@riverpod")
        || content.contains("StateNotifier")
        || content.contains("createSlice")
        || content.contains("useStore")
}

fn is_navigation_file(file: &ParsedFile) -> bool {
    let path_lower = file.path.to_lowercase();
    path_lower.contains("route")
        || path_lower.contains("router")
        || path_lower.contains("navigation")
}

fn is_test_file(file: &ParsedFile) -> bool {
    let path_lower = file.path.to_lowercase();
    path_lower.contains("_test.")
        || path_lower.contains(".test.")
        || path_lower.contains(".spec.")
        || path_lower.contains("/test/")
        || path_lower.contains("/tests/")
        || path_lower.contains("/__tests__/")
}

fn truncate(content: &str, max: usize) -> String {
    if content.len() <= max {
        content.to_string()
    } else {
        format!("{}...\n[truncated]", &content[..max])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::Language;

    #[test]
    fn detects_dart_widget_files() {
        let file = ParsedFile {
            path: "lib/presentation/login_page.dart".into(),
            language: Language::Dart,
            content: "class LoginPage extends StatelessWidget {}".into(),
            content_hash: String::new(),
            line_count: 1,
            byte_size: 0,
            symbol_table: Default::default(),
            extracted_units: Vec::new(),
            call_graph: Default::default(),
            dependency_graph: Default::default(),
            parse_errors: Vec::new(),
        };
        assert!(is_ui_file(&file));
    }
}
