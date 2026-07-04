use coderadar_config::CodeRadarConfig;
use std::path::Path;
use std::time::Instant;

pub async fn run_benchmark(path: &Path, config: &CodeRadarConfig) -> anyhow::Result<()> {
    println!("CodeRadar Benchmark");
    println!("===================");
    println!("Target: {}", path.display());
    println!();

    let scan_start = Instant::now();
    let scanner = coderadar_scanner::RepositoryScanner::from_config(path, config);
    let scan = scanner.scan()?;
    let scan_time = scan_start.elapsed();

    let parse_start = Instant::now();
    let mut parser = coderadar_parser::ParseEngine::new();
    let parsed = parser.parse_scan_result(&scan);
    let parse_time = parse_start.elapsed();

    let analyze_start = Instant::now();
    let mut engine = coderadar_analyzers::AnalysisEngine::new();
    let result = engine.analyze(&scan, &parsed);
    let analyze_time = analyze_start.elapsed();

    let total_time = scan_time + parse_time + analyze_time;
    let files_per_sec = scan.total_files as f64 / total_time.as_secs_f64();
    let lines_per_sec = scan.total_lines as f64 / total_time.as_secs_f64();

    println!("Results:");
    println!("  Files:          {}", scan.total_files);
    println!("  Lines:          {}", scan.total_lines);
    println!("  Issues:         {}", result.issues.len());
    println!();
    println!("Timing:");
    println!(
        "  Scan:           {:.2}ms",
        scan_time.as_secs_f64() * 1000.0
    );
    println!(
        "  Parse:          {:.2}ms",
        parse_time.as_secs_f64() * 1000.0
    );
    println!(
        "  Analyze:        {:.2}ms",
        analyze_time.as_secs_f64() * 1000.0
    );
    println!(
        "  Total:          {:.2}ms",
        total_time.as_secs_f64() * 1000.0
    );
    println!();
    println!("Throughput:");
    println!("  Files/sec:      {files_per_sec:.1}");
    println!("  Lines/sec:      {lines_per_sec:.0}");

    Ok(())
}
