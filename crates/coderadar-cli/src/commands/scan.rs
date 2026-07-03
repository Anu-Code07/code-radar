use coderadar_config::{CodeRadarConfig};
use coderadar_scanner::RepositoryScanner;
use std::path::Path;
use tracing::info;

pub async fn run_scan(path: &Path, config: &CodeRadarConfig) -> anyhow::Result<()> {
    let scanner = RepositoryScanner::from_config(path, config);
    let result = scanner.scan()?;

    println!("CodeRadar Scan Results");
    println!("======================");
    println!("Root:           {}", result.root.display());
    println!("Files found:    {}", result.total_files);
    println!("Lines of code:  {}", result.total_lines);
    println!("Total size:     {} bytes", result.total_bytes);
    println!("Skipped:        {}", result.skipped_files);
    println!("Duration:       {}ms", result.duration_ms);
    println!();

    if !result.files.is_empty() {
        println!("Files by language:");
        let mut lang_counts: std::collections::HashMap<String, u64> =
            std::collections::HashMap::new();
        for file in &result.files {
            if let Some(lang) = file.language {
                *lang_counts.entry(lang.to_string()).or_insert(0) += 1;
            }
        }
        let mut langs: Vec<_> = lang_counts.iter().collect();
        langs.sort_by(|a, b| b.1.cmp(a.1));
        for (lang, count) in langs {
            println!("  {lang}: {count}");
        }
    }

    info!(files = result.total_files, "scan complete");
    Ok(())
}
