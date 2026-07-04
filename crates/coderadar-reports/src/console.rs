use coderadar_core::AnalysisReport;

/// Render a human-readable console report.
pub fn render(report: &AnalysisReport) -> String {
    let mut output = String::new();
    let severity_counts = report.issue_count_by_severity();

    output.push_str("CodeRadar Analysis Report\n");
    output.push_str("=========================\n\n");
    output.push_str(&format!("Root:            {}\n", report.root_path));
    output.push_str(&format!("Files analyzed:  {}\n", report.files_analyzed));
    output.push_str(&format!("Lines analyzed:  {}\n", report.lines_analyzed));
    output.push_str(&format!("Total issues:    {}\n", report.issues.len()));
    output.push_str(&format!("Duration:        {}ms\n\n", report.duration_ms));

    output.push_str("Severity breakdown:\n");
    for sev in ["critical", "high", "medium", "low", "info"] {
        let count = severity_counts.get(sev).unwrap_or(&0);
        if *count > 0 {
            output.push_str(&format!("  {sev}: {count}\n"));
        }
    }

    if report.issues.is_empty() {
        output.push_str("\nNo issues found.\n");
        return output;
    }

    output.push_str("\nIssues:\n");
    output.push_str("-------\n");

    for (idx, issue) in report.issues.iter().enumerate() {
        output.push_str(&format!(
            "\n{}. [{}] {}\n   {}:{}:{}\n   {}\n   Rule: {}\n",
            idx + 1,
            issue.severity,
            issue.title,
            issue.location.file_path,
            issue.location.range.start.line + 1,
            issue.location.range.start.column + 1,
            issue.message,
            issue.rule_id,
        ));
        if let Some(ref suggestion) = issue.suggestion {
            output.push_str(&format!("   Suggestion: {suggestion}\n"));
        }
    }

    output
}
