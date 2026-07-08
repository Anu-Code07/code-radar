use crate::console;
use crate::formats::ReportFormat;
use coderadar_core::AnalysisReport;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ReportError {
    #[error("serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("unsupported format: {0}")]
    UnsupportedFormat(String),
}

/// Generates analysis reports in various formats.
pub struct ReportGenerator;

impl ReportGenerator {
    pub fn generate(report: &AnalysisReport, format: ReportFormat) -> Result<String, ReportError> {
        match format {
            ReportFormat::Console => Ok(console::render(report)),
            ReportFormat::Json => Ok(serde_json::to_string_pretty(report)?),
            ReportFormat::Html => Ok(Self::render_html(report)),
            ReportFormat::Markdown => Ok(Self::render_markdown(report)),
            ReportFormat::Sarif => Ok(Self::render_sarif(report)?),
            ReportFormat::Junit => Ok(Self::render_junit(report)),
            ReportFormat::Github => Ok(Self::render_github_annotations(report)?),
            ReportFormat::Gitlab => Ok(Self::render_gitlab_annotations(report)?),
            ReportFormat::Azure => Ok(Self::render_azure_annotations(report)?),
        }
    }

    fn render_html(report: &AnalysisReport) -> String {
        let severity_counts = report.issue_count_by_severity();
        let mut issues_html = String::new();

        for issue in &report.issues {
            issues_html.push_str(&format!(
                r#"<div class="issue severity-{}">
  <h3>{}</h3>
  <p class="location">{}:{}</p>
  <p class="message">{}</p>
  <p class="rule">{}</p>
</div>"#,
                issue.severity,
                html_escape(&issue.title),
                html_escape(&issue.location.file_path),
                issue.location.range.start.line + 1,
                html_escape(&issue.message),
                html_escape(&issue.rule_id),
            ));
        }

        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <title>CodeRadar Report</title>
  <style>
    body {{ font-family: system-ui, sans-serif; margin: 2rem; background: #0d1117; color: #c9d1d9; }}
    h1 {{ color: #58a6ff; }}
    .summary {{ background: #161b22; padding: 1rem; border-radius: 8px; margin-bottom: 2rem; }}
    .issue {{ background: #161b22; padding: 1rem; border-radius: 8px; margin-bottom: 1rem; border-left: 4px solid #30363d; }}
    .severity-critical {{ border-left-color: #f85149; }}
    .severity-high {{ border-left-color: #f0883e; }}
    .severity-medium {{ border-left-color: #d29922; }}
    .severity-low {{ border-left-color: #58a6ff; }}
    .severity-info {{ border-left-color: #8b949e; }}
    .location {{ color: #8b949e; font-family: monospace; }}
    .rule {{ color: #8b949e; font-size: 0.85rem; }}
  </style>
</head>
<body>
  <h1>CodeRadar Analysis Report</h1>
  <div class="summary">
    <p><strong>Root:</strong> {}</p>
    <p><strong>Files analyzed:</strong> {}</p>
    <p><strong>Lines analyzed:</strong> {}</p>
    <p><strong>Total issues:</strong> {}</p>
    <p><strong>Critical:</strong> {} | <strong>High:</strong> {} | <strong>Medium:</strong> {} | <strong>Low:</strong> {}</p>
    <p><strong>Duration:</strong> {}ms</p>
  </div>
  <h2>Issues</h2>
  {}
</body>
</html>"#,
            html_escape(&report.root_path),
            report.files_analyzed,
            report.lines_analyzed,
            report.issues.len(),
            severity_counts.get("critical").unwrap_or(&0),
            severity_counts.get("high").unwrap_or(&0),
            severity_counts.get("medium").unwrap_or(&0),
            severity_counts.get("low").unwrap_or(&0),
            report.duration_ms,
            issues_html,
        )
    }

    fn render_markdown(report: &AnalysisReport) -> String {
        let mut md = format!(
            "# CodeRadar Analysis Report\n\n\
             - **Root:** {}\n\
             - **Files analyzed:** {}\n\
             - **Lines analyzed:** {}\n\
             - **Total issues:** {}\n\
             - **Duration:** {}ms\n\n\
             ## Issues\n\n",
            report.root_path,
            report.files_analyzed,
            report.lines_analyzed,
            report.issues.len(),
            report.duration_ms,
        );

        for issue in &report.issues {
            md.push_str(&format!(
                "### [{}] {}\n\n\
                 - **File:** `{}:{}`\n\
                 - **Severity:** {}\n\
                 - **Rule:** `{}`\n\
                 - **Message:** {}\n\n",
                issue.severity,
                issue.title,
                issue.location.file_path,
                issue.location.range.start.line + 1,
                issue.severity,
                issue.rule_id,
                issue.message,
            ));
        }

        md
    }

    fn render_sarif(report: &AnalysisReport) -> Result<String, ReportError> {
        let rules: Vec<serde_json::Value> = report
            .issues
            .iter()
            .map(|i| {
                serde_json::json!({
                    "id": i.rule_id,
                    "name": i.title,
                    "shortDescription": { "text": i.title },
                    "fullDescription": { "text": i.message },
                    "defaultConfiguration": {
                        "level": sarif_level(&i.severity)
                    }
                })
            })
            .collect();

        let results: Vec<serde_json::Value> = report
            .issues
            .iter()
            .map(|i| {
                serde_json::json!({
                    "ruleId": i.rule_id,
                    "level": sarif_level(&i.severity),
                    "message": { "text": i.message },
                    "locations": [{
                        "physicalLocation": {
                            "artifactLocation": { "uri": i.location.file_path },
                            "region": {
                                "startLine": i.location.range.start.line + 1,
                                "startColumn": i.location.range.start.column + 1,
                                "endLine": i.location.range.end.line + 1,
                                "endColumn": i.location.range.end.column + 1
                            }
                        }
                    }]
                })
            })
            .collect();

        let sarif = serde_json::json!({
            "$schema": "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/master/Schemata/sarif-schema-2.1.0.json",
            "version": "2.1.0",
            "runs": [{
                "tool": {
                    "driver": {
                        "name": "CodeRadar",
                        "version": env!("CARGO_PKG_VERSION"),
                        "informationUri": "https://github.com/coderadar/coderadar",
                        "rules": rules
                    }
                },
                "results": results
            }]
        });

        Ok(serde_json::to_string_pretty(&sarif)?)
    }

    fn render_junit(report: &AnalysisReport) -> String {
        let mut xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuites name="CodeRadar" tests="{}" failures="{}" time="{}">
  <testsuite name="analysis" tests="{}" failures="{}">
"#,
            report.issues.len().max(1),
            report.issues.len(),
            report.duration_ms as f64 / 1000.0,
            report.issues.len().max(1),
            report.issues.len(),
        );

        if report.issues.is_empty() {
            xml.push_str(r#"    <testcase name="analysis" classname="coderadar"/>"#);
            xml.push('\n');
        } else {
            for issue in &report.issues {
                xml.push_str(&format!(
                    r#"    <testcase name="{}" classname="{}">
      <failure message="{}" type="{}">{}</failure>
    </testcase>
"#,
                    xml_escape(&issue.title),
                    xml_escape(&issue.rule_id),
                    xml_escape(&issue.message),
                    xml_escape(&issue.severity.to_string()),
                    xml_escape(&format!(
                        "{}:{}",
                        issue.location.file_path,
                        issue.location.range.start.line + 1
                    )),
                ));
            }
        }

        xml.push_str("  </testsuite>\n</testsuites>\n");
        xml
    }

    fn render_github_annotations(report: &AnalysisReport) -> Result<String, ReportError> {
        let annotations: Vec<serde_json::Value> = report
            .issues
            .iter()
            .map(|i| {
                serde_json::json!({
                    "path": i.location.file_path,
                    "start_line": i.location.range.start.line + 1,
                    "end_line": i.location.range.end.line + 1,
                    "annotation_level": github_level(&i.severity),
                    "message": i.message,
                    "title": i.title
                })
            })
            .collect();
        Ok(serde_json::to_string_pretty(&annotations)?)
    }

    fn render_gitlab_annotations(report: &AnalysisReport) -> Result<String, ReportError> {
        let annotations: Vec<serde_json::Value> = report
            .issues
            .iter()
            .map(|i| {
                serde_json::json!({
                    "description": i.message,
                    "check_name": i.rule_id,
                    "fingerprint": i.id.0,
                    "severity": gitlab_severity(&i.severity),
                    "location": {
                        "path": i.location.file_path,
                        "lines": {
                            "begin": i.location.range.start.line + 1,
                            "end": i.location.range.end.line + 1
                        }
                    }
                })
            })
            .collect();
        Ok(serde_json::to_string_pretty(&annotations)?)
    }

    fn render_azure_annotations(report: &AnalysisReport) -> Result<String, ReportError> {
        let annotations: Vec<serde_json::Value> = report
            .issues
            .iter()
            .map(|i| {
                serde_json::json!({
                    "type": azure_type(&i.severity),
                    "message": format!("{}: {}", i.title, i.message),
                    "location": {
                        "file": i.location.file_path,
                        "line": i.location.range.start.line + 1
                    }
                })
            })
            .collect();
        Ok(serde_json::to_string_pretty(&annotations)?)
    }
}

fn sarif_level(severity: &coderadar_core::Severity) -> &'static str {
    match severity {
        coderadar_core::Severity::Critical | coderadar_core::Severity::High => "error",
        coderadar_core::Severity::Medium => "warning",
        coderadar_core::Severity::Low | coderadar_core::Severity::Info => "note",
    }
}

fn github_level(severity: &coderadar_core::Severity) -> &'static str {
    match severity {
        coderadar_core::Severity::Critical | coderadar_core::Severity::High => "failure",
        coderadar_core::Severity::Medium => "warning",
        coderadar_core::Severity::Low | coderadar_core::Severity::Info => "notice",
    }
}

fn gitlab_severity(severity: &coderadar_core::Severity) -> &'static str {
    match severity {
        coderadar_core::Severity::Critical => "blocker",
        coderadar_core::Severity::High => "critical",
        coderadar_core::Severity::Medium => "major",
        coderadar_core::Severity::Low => "minor",
        coderadar_core::Severity::Info => "info",
    }
}

fn azure_type(severity: &coderadar_core::Severity) -> &'static str {
    match severity {
        coderadar_core::Severity::Critical | coderadar_core::Severity::High => "error",
        coderadar_core::Severity::Medium => "warning",
        _ => "note",
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use coderadar_core::{Issue, IssueCategory, IssueId, Location, Position, Range, Severity};

    fn sample_report() -> AnalysisReport {
        let mut report = AnalysisReport::new("/project");
        report.files_analyzed = 10;
        report.lines_analyzed = 1000;
        report.issues.push(Issue {
            id: IssueId::new(),
            category: IssueCategory::Security,
            severity: Severity::High,
            title: "Test issue".to_string(),
            message: "Test message".to_string(),
            location: Location::new(
                "src/main.rs",
                Range::new(Position::new(10, 0), Position::new(10, 20)),
            ),
            rule_id: "coderadar/test".to_string(),
            confidence: 1.0,
            suggestion: None,
            code_example: None,
            related_locations: Vec::new(),
            metadata: serde_json::Value::Null,
        });
        report
    }

    #[test]
    fn generates_json_report() {
        let report = sample_report();
        let output = ReportGenerator::generate(&report, ReportFormat::Json).unwrap();
        assert!(output.contains("Test issue"));
    }

    #[test]
    fn generates_sarif_report() {
        let report = sample_report();
        let output = ReportGenerator::generate(&report, ReportFormat::Sarif).unwrap();
        assert!(output.contains("sarif"));
        assert!(output.contains("CodeRadar"));
    }

    #[test]
    fn generates_html_report() {
        let report = sample_report();
        let output = ReportGenerator::generate(&report, ReportFormat::Html).unwrap();
        assert!(output.contains("<!DOCTYPE html>"));
    }
}
