use coderadar_analyzers::AnalysisEngine;
use coderadar_config::CodeRadarConfig;
use coderadar_parser::ParseEngine;
use coderadar_scanner::RepositoryScanner;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn bench_scan(c: &mut Criterion) {
    let root = workspace_root();
    let config = CodeRadarConfig::default();

    c.bench_function("scan_workspace", |b| {
        b.iter(|| {
            let scanner = RepositoryScanner::from_config(black_box(&root), &config);
            black_box(scanner.scan().unwrap())
        });
    });
}

fn bench_parse(c: &mut Criterion) {
    let root = workspace_root();
    let config = CodeRadarConfig::default();
    let scanner = RepositoryScanner::from_config(&root, &config);
    let scan = scanner.scan().unwrap();

    c.bench_function("parse_workspace", |b| {
        b.iter(|| {
            let mut parser = ParseEngine::new();
            black_box(parser.parse_scan_result(&scan))
        });
    });
}

fn bench_analyze(c: &mut Criterion) {
    let root = workspace_root();
    let config = CodeRadarConfig::default();
    let scanner = RepositoryScanner::from_config(&root, &config);
    let scan = scanner.scan().unwrap();
    let mut parser = ParseEngine::new();
    let parsed = parser.parse_scan_result(&scan);

    c.bench_function("analyze_workspace", |b| {
        b.iter(|| {
            let mut engine = AnalysisEngine::new();
            black_box(engine.analyze(&scan, &parsed))
        });
    });
}

fn bench_security_only(c: &mut Criterion) {
    let root = workspace_root();
    let config = CodeRadarConfig {
        analyzers: coderadar_config::AnalyzerConfig {
            duplicate: false,
            dead_code: false,
            security: true,
            architecture: false,
            complexity: false,
            performance: false,
            code_smells: false,
            flutter: false,
            naming: false,
        },
        ..Default::default()
    };
    let scanner = RepositoryScanner::from_config(&root, &config);
    let scan = scanner.scan().unwrap();
    let mut parser = ParseEngine::new();
    let parsed = parser.parse_scan_result(&scan);

    c.bench_function("analyze_security", |b| {
        b.iter(|| {
            let mut engine = AnalysisEngine::with_options(coderadar_analyzers::AnalysisOptions {
                analyzers: config.analyzers.clone(),
                embedding: config.embedding.clone(),
            });
            black_box(engine.analyze(&scan, &parsed))
        });
    });
}

criterion_group!(
    benches,
    bench_scan,
    bench_parse,
    bench_analyze,
    bench_security_only
);
criterion_main!(benches);
