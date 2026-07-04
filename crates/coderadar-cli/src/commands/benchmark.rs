use coderadar_config::CodeRadarConfig;
use coderadar_core::BenchmarkMetrics;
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
    let mut engine =
        coderadar_analyzers::AnalysisEngine::with_options(coderadar_analyzers::AnalysisOptions {
            analyzers: config.analyzers.clone(),
            embedding: config.embedding.clone(),
        });
    let result = engine.analyze(&scan, &parsed);
    let analyze_time = analyze_start.elapsed();

    let total_time = scan_time + parse_time + analyze_time;
    let metrics = BenchmarkMetrics {
        scan_time_ms: scan_time.as_millis() as u64,
        parse_time_ms: parse_time.as_millis() as u64,
        analyze_time_ms: analyze_time.as_millis() as u64,
        embedding_time_ms: 0,
        ai_time_ms: 0,
        cache_hits: 0,
        cache_misses: 0,
        files_per_second: scan.total_files as f64 / total_time.as_secs_f64().max(0.001),
        lines_per_second: scan.total_lines as f64 / total_time.as_secs_f64().max(0.001),
        memory_bytes: 0,
    };

    println!("Results:");
    println!("  Files:          {}", scan.total_files);
    println!("  Lines:          {}", scan.total_lines);
    println!("  Issues:         {}", result.issues.len());
    println!();
    println!("Timing:");
    println!("  Scan:           {}ms", metrics.scan_time_ms);
    println!("  Parse:          {}ms", metrics.parse_time_ms);
    println!("  Analyze:        {}ms", metrics.analyze_time_ms);
    println!(
        "  Total:          {:.2}ms",
        total_time.as_secs_f64() * 1000.0
    );
    println!();
    println!("Throughput:");
    println!("  Files/sec:      {:.1}", metrics.files_per_second);
    println!("  Lines/sec:      {:.0}", metrics.lines_per_second);
    println!();
    println!("Run `cargo bench -p coderadar-analyzers` for Criterion regression benchmarks.");

    Ok(())
}
