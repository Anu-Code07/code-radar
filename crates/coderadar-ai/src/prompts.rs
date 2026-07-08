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
