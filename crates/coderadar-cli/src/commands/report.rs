use crate::commands::ReportFormatArg;
use crate::commands::analyze::run_full_analysis;
use coderadar_config::CodeRadarConfig;
use coderadar_reports::{ReportFormat, ReportGenerator};
use std::path::Path;

pub async fn run_report(
    path: &Path,
    format: ReportFormatArg,
    output: Option<&Path>,
    config: &CodeRadarConfig,
) -> anyhow::Result<()> {
    let result = run_full_analysis(path, config).await?;
    let report_format: ReportFormat = format.into();
    let report_text = ReportGenerator::generate(&result.report, report_format)?;

    if let Some(output_path) = output {
        std::fs::write(output_path, &report_text)?;
        println!("Report written to {}", output_path.display());
    } else {
        print!("{report_text}");
    }

    Ok(())
}
