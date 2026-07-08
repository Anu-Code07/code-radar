use crate::ui_files::UiFileSnippet;

pub fn custom_rules_prompt(rules: &str, snippets: &[UiFileSnippet]) -> String {
    let files = super::ui_files::format_snippets_for_prompt(snippets);
    format!(
        "You are a senior UI engineer enforcing a team's custom code standards.\n\
         Review the UI source files against EVERY rule in the custom rules document.\n\
         Flag components/widgets that violate any rule.\n\n\
         Return ONLY valid JSON with this schema:\n\
         {{\n\
           \"summary\": \"brief overview\",\n\
           \"confidence\": 0.0-1.0,\n\
           \"issues\": [{{\n\
             \"title\": \"short title\",\n\
             \"message\": \"what violated and why\",\n\
             \"severity\": \"low|medium|high|critical\",\n\
             \"rule_id\": \"coderadar/ai/custom-rules/<slug>\",\n\
             \"file_path\": \"path/to/file\",\n\
             \"line\": 1,\n\
             \"component_name\": \"WidgetOrComponentName\",\n\
             \"suggestion\": \"how to fix\"\n\
           }}]\n\
         }}\n\n\
         ## Custom Rules\n{rules}\n\n\
         ## Source Files\n{files}"
    )
}

pub fn design_system_prompt(snippets: &[UiFileSnippet], hints: Option<&str>) -> String {
    let files = super::ui_files::format_snippets_for_prompt(snippets);
    let hint_section = hints
        .map(|h| format!("\n## Known Design System Hints\n{h}\n"))
        .unwrap_or_default();

    format!(
        "You are a design-system auditor for Flutter and React codebases.\n\
         1. Identify the design system in use (Material, Cupertino, custom tokens, Tailwind, shadcn, etc.).\n\
         2. List theme/token sources you detect.\n\
         3. Find widgets/components NOT following the design system (inline styles, raw primitives, wrong tokens).\n\n\
         Return ONLY valid JSON:\n\
         {{\n\
           \"summary\": \"overview\",\n\
           \"confidence\": 0.0-1.0,\n\
           \"detected_design_system\": \"name of DS\",\n\
           \"theme_tokens\": [\"token sources found\"],\n\
           \"issues\": [{{\n\
             \"title\": \"short title\",\n\
             \"message\": \"violation detail\",\n\
             \"severity\": \"low|medium|high|critical\",\n\
             \"rule_id\": \"coderadar/ai/design-system/<slug>\",\n\
             \"file_path\": \"path\",\n\
             \"line\": 1,\n\
             \"component_name\": \"name\",\n\
             \"suggestion\": \"use AppButton instead of ElevatedButton\"\n\
           }}]\n\
         }}\n\
         {hint_section}\n\
         ## Source Files\n{files}"
    )
}

pub fn accessibility_prompt(snippets: &[UiFileSnippet]) -> String {
    let files = super::ui_files::format_snippets_for_prompt(snippets);
    format!(
        "You are an accessibility (a11y) specialist reviewing Flutter and React UI code.\n\
         Check: missing labels, tap targets, contrast risks, missing semantics, keyboard nav, ARIA.\n\n\
         Return ONLY valid JSON with issues (rule_id prefix: coderadar/ai/accessibility/):\n\
         {{ \"summary\": \"...\", \"confidence\": 0.8, \"issues\": [...] }}\n\n\
         ## Source Files\n{files}"
    )
}

pub fn ui_consistency_prompt(snippets: &[UiFileSnippet]) -> String {
    let files = super::ui_files::format_snippets_for_prompt(snippets);
    format!(
        "You are a UI consistency reviewer. Find inconsistent patterns across components:\n\
         - mixed button styles, spacing, typography, loading states, error handling UI\n\
         - duplicate one-off components that should be shared\n\
         - inconsistent naming (Btn vs Button, Card vs Tile)\n\n\
         Return ONLY valid JSON (rule_id prefix: coderadar/ai/ui-consistency/):\n\
         {{ \"summary\": \"...\", \"confidence\": 0.8, \"issues\": [...] }}\n\n\
         ## Source Files\n{files}"
    )
}

pub fn component_inventory_prompt(snippets: &[UiFileSnippet]) -> String {
    let files = super::ui_files::format_snippets_for_prompt(snippets);
    format!(
        "Inventory all UI components/widgets in these files. Categorize as:\n\
         design-system-compliant, needs-refactor, duplicate-of-existing, unknown.\n\n\
         Return ONLY valid JSON:\n\
         {{\n\
           \"summary\": \"component inventory overview\",\n\
           \"confidence\": 0.8,\n\
           \"detected_design_system\": \"optional\",\n\
           \"theme_tokens\": [],\n\
           \"issues\": [{{\n\
             \"title\": \"Component status\",\n\
             \"message\": \"details\",\n\
             \"severity\": \"info|low|medium|high\",\n\
             \"rule_id\": \"coderadar/ai/component-inventory/<slug>\",\n\
             \"file_path\": \"path\",\n\
             \"line\": 1,\n\
             \"component_name\": \"name\",\n\
             \"suggestion\": \"action\"\n\
           }}]\n\
         }}\n\n\
         ## Source Files\n{files}"
    )
}

fn json_issue_schema(rule_prefix: &str) -> String {
    format!(
        "{{\n\
           \"summary\": \"brief overview\",\n\
           \"confidence\": 0.0-1.0,\n\
           \"issues\": [{{\n\
             \"title\": \"short title\",\n\
             \"message\": \"what is wrong and why\",\n\
             \"severity\": \"info|low|medium|high|critical\",\n\
             \"rule_id\": \"{rule_prefix}/<slug>\",\n\
             \"file_path\": \"path/to/file\",\n\
             \"line\": 1,\n\
             \"component_name\": \"optional name\",\n\
             \"suggestion\": \"how to fix\"\n\
           }}]\n\
         }}"
    )
}

fn ui_task_prompt(title: &str, checks: &str, snippets: &[UiFileSnippet], rule_prefix: &str) -> String {
    let files = super::ui_files::format_snippets_for_prompt(snippets);
    format!(
        "You are {title}.\n{checks}\n\n\
         Return ONLY valid JSON:\n{}\n\n\
         ## Source Files\n{files}",
        json_issue_schema(rule_prefix)
    )
}

pub fn i18n_prompt(snippets: &[UiFileSnippet]) -> String {
    ui_task_prompt(
        "an i18n/localization specialist for Flutter and React",
        "Find:\n\
         - Hardcoded user-visible strings (not using AppLocalizations, intl, i18next, t())\n\
         - Missing localization keys or inconsistent key naming\n\
         - Concatenated strings that break translation\n\
         - Date/number/currency not using locale formatters\n\
         - RTL/layout issues for localized content",
        snippets,
        "coderadar/ai/i18n",
    )
}

pub fn performance_prompt(snippets: &[UiFileSnippet]) -> String {
    ui_task_prompt(
        "a UI performance engineer for Flutter and React",
        "Find performance anti-patterns:\n\
         - Missing const constructors (Flutter), unnecessary rebuilds\n\
         - Heavy logic inside build() / render\n\
         - Missing React.memo, useMemo, useCallback where needed\n\
         - Large lists without ListView.builder / virtualization\n\
         - Unoptimized images, missing cacheWidth/cacheHeight\n\
         - Expensive operations in widget tree (JSON parse, filtering)",
        snippets,
        "coderadar/ai/performance",
    )
}

pub fn responsive_prompt(snippets: &[UiFileSnippet]) -> String {
    ui_task_prompt(
        "a responsive layout specialist",
        "Find layout/responsive issues:\n\
         - Hardcoded widths/heights instead of flexible layouts\n\
         - Missing MediaQuery, LayoutBuilder, breakpoints (Flutter)\n\
         - Missing responsive classes / container queries (React/Tailwind)\n\
         - Overflow risks on small screens\n\
         - Fixed pixel spacing instead of design tokens",
        snippets,
        "coderadar/ai/responsive",
    )
}

pub fn error_states_prompt(snippets: &[UiFileSnippet]) -> String {
    ui_task_prompt(
        "a UX engineer reviewing loading/error/empty states",
        "Find missing or poor async UI states:\n\
         - API calls without loading indicators\n\
         - Missing error UI / retry actions\n\
         - Missing empty states for lists\n\
         - Silent failures (catch without user feedback)\n\
         - Skeleton/shimmer vs spinner consistency",
        snippets,
        "coderadar/ai/error-states",
    )
}

pub fn navigation_prompt(snippets: &[UiFileSnippet]) -> String {
    ui_task_prompt(
        "a navigation architecture reviewer for Flutter and React",
        "Find navigation anti-patterns:\n\
         - Navigator.push misuse, missing route guards\n\
         - Business logic tied to route strings\n\
         - React Router / go_router misuse, missing deep links\n\
         - Modal/dialog navigation leaks\n\
         - Back button / pop behavior issues",
        snippets,
        "coderadar/ai/navigation",
    )
}

pub fn state_management_prompt(snippets: &[UiFileSnippet]) -> String {
    ui_task_prompt(
        "a state management reviewer (BLoC, Riverpod, Redux, Zustand)",
        "Find state management issues:\n\
         - UI files with business logic that belongs in bloc/provider/store\n\
         - God blocs/providers doing too much\n\
         - State duplicated between widget and provider\n\
         - Side effects in build/render\n\
         - Missing separation of events/actions vs state",
        snippets,
        "coderadar/ai/state-management",
    )
}

pub fn security_ui_prompt(snippets: &[UiFileSnippet]) -> String {
    ui_task_prompt(
        "a security-focused UI reviewer",
        "Find UI security issues:\n\
         - PII displayed without masking\n\
         - Sensitive data in widget text/logs/debug prints\n\
         - Tokens/passwords in UI state or props\n\
         - Missing secure text entry for passwords\n\
         - Screenshots/logging of sensitive screens",
        snippets,
        "coderadar/ai/security-ui",
    )
}

pub fn test_gap_prompt(ui_snippets: &[UiFileSnippet], test_snippets: &[UiFileSnippet]) -> String {
    let ui_files = super::ui_files::format_snippets_for_prompt(ui_snippets);
    let test_files = super::ui_files::format_snippets_for_prompt(test_snippets);
    format!(
        "You are a test strategist for Flutter widget tests and React component tests.\n\
         Compare UI source files with existing test files. Find:\n\
         - Widgets/components with no corresponding test\n\
         - Critical flows untested (forms, auth, checkout)\n\
         - Shallow tests missing interaction/assertions\n\
         - Missing edge case coverage (error, empty, loading)\n\n\
         Return ONLY valid JSON:\n{}\n\n\
         ## UI Source Files\n{ui_files}\n\n\
         ## Test Files\n{test_files}",
        json_issue_schema("coderadar/ai/test-gaps")
    )
}

pub fn api_usage_prompt(snippets: &[UiFileSnippet]) -> String {
    ui_task_prompt(
        "an API integration reviewer for frontend code",
        "Find API usage issues in UI/presentation layer:\n\
         - Direct HTTP calls in widgets/components (should use repositories)\n\
         - Missing error handling on API responses\n\
         - Hardcoded API URLs/endpoints in UI\n\
         - Missing request cancellation on dispose/unmount\n\
         - Parsing DTOs inside widgets instead of data layer",
        snippets,
        "coderadar/ai/api-usage",
    )
}
