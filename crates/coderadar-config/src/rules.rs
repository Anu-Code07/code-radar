use crate::loader::ConfigError;
use std::path::{Path, PathBuf};

/// Default location for user-defined AI review rules.
pub const DEFAULT_RULES_PATH: &str = ".coderadar/rules.md";

/// User-authored rules loaded from `.coderadar/rules.md`.
#[derive(Debug, Clone)]
pub struct ProjectRules {
    pub path: PathBuf,
    pub content: String,
}

/// Example rules template created by `coderadar init`.
pub const EXAMPLE_RULES: &str = r#"# CodeRadar Custom Rules

These rules are enforced by AI-powered reviews (`coderadar ai rules`, MCP `custom_rules_review`).
Edit this file to match your team's standards.

## Design System

- Use shared design tokens from `lib/core/theme/` (colors, spacing, typography).
- Do not hardcode `Color(0x...)` or raw hex in widgets — use `Theme.of(context)` or `AppColors`.
- Buttons must use `AppButton` / `PrimaryButton`, not raw `ElevatedButton` with inline styles.
- Text must use `AppText` styles, not inline `TextStyle(fontSize: ...)`.

## Flutter Widgets

- Widget `build()` methods must stay under 80 lines; extract sub-widgets.
- No business logic in widgets — use BLoC/Riverpod/use cases.
- Prefer `const` constructors where possible.

## React Components

- Use components from `src/components/ui/` instead of one-off styled elements.
- No inline `style={{}}` for colors/spacing — use Tailwind tokens or CSS variables.
- Interactive elements need accessible labels (`aria-label` or visible text).

## Architecture

- Presentation must not import from `data/` or API clients directly.
- Domain layer must stay framework-agnostic (no Flutter/React imports).

## Naming

- Flutter widgets: `PascalCase` ending in descriptive suffix (`LoginPage`, `UserCard`).
- React components: `PascalCase` file names matching the default export.

## i18n / Localization

- No hardcoded user-visible strings — use `AppLocalizations`, `intl`, or `t()`.
- Dates and currency must use locale formatters.

## Performance

- No heavy work inside `build()` or render.
- Lists with 20+ items must use `ListView.builder` or virtualization.

## Error States

- Every async UI flow must show loading, error (with retry), and empty states.
"#;

/// Resolve and load project rules from disk.
pub fn load_project_rules(root: &Path, configured_path: &str) -> Option<ProjectRules> {
    let candidates = if configured_path.is_empty() {
        vec![
            root.join(DEFAULT_RULES_PATH),
            root.join("coderadar/rules.md"),
        ]
    } else {
        vec![root.join(configured_path)]
    };

    for path in candidates {
        if path.is_file() {
            let content = std::fs::read_to_string(&path).ok()?;
            if content.trim().is_empty() {
                continue;
            }
            return Some(ProjectRules { path, content });
        }
    }

    None
}

/// Create `.coderadar/rules.md` if it does not exist.
pub fn init_rules(root: &Path) -> Result<PathBuf, ConfigError> {
    let dir = root.join(".coderadar");
    let rules_path = dir.join("rules.md");

    if rules_path.exists() {
        return Ok(rules_path);
    }

    std::fs::create_dir_all(&dir).map_err(|source| ConfigError::Write {
        path: dir.clone(),
        source,
    })?;

    std::fs::write(&rules_path, EXAMPLE_RULES).map_err(|source| ConfigError::Write {
        path: rules_path.clone(),
        source,
    })?;

    Ok(rules_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn loads_rules_from_dot_coderadar() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join(".coderadar/rules.md");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "# My Rules\n- No magic numbers").unwrap();

        let rules = load_project_rules(dir.path(), DEFAULT_RULES_PATH).unwrap();
        assert!(rules.content.contains("No magic numbers"));
    }

    #[test]
    fn init_creates_example_rules() {
        let dir = TempDir::new().unwrap();
        let path = init_rules(dir.path()).unwrap();
        assert!(path.exists());
        let content = std::fs::read_to_string(path).unwrap();
        assert!(content.contains("Design System"));
    }
}
