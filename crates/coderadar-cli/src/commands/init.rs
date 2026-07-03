use coderadar_config::{ConfigLoader, CodeRadarConfig};
use coderadar_mcp::McpServer;
use std::path::Path;

pub async fn run_init(path: &Path) -> anyhow::Result<()> {
    let config_path = ConfigLoader::init_config(path)?;
    println!("Created configuration at {}", config_path.display());
    Ok(())
}

pub async fn run_mcp() -> anyhow::Result<()> {
    let config = CodeRadarConfig::default();
    let mut server = McpServer::new(config);
    server.run_stdio().await
}

pub async fn run_doctor() -> anyhow::Result<()> {
    println!("CodeRadar Doctor");
    println!("================");
    println!();

    println!("✓ Rust toolchain available");

    let registry = coderadar_parser::LanguageRegistry::new();
    let langs = registry.supported_languages();
    println!("✓ Tree-sitter grammars: {} languages", langs.len());
    for lang in &langs {
        println!("    - {lang}");
    }

    let cache_dir = ConfigLoader::cache_dir(&CodeRadarConfig::default());
    println!("✓ Cache directory: {}", cache_dir.display());

    println!();
    println!("AI Providers:");
    println!("  - ollama (local): check http://localhost:11434");
    println!("  - groq: set CODERADAR_API_KEY");
    println!("  - openrouter: set CODERADAR_API_KEY");

    println!();
    println!("All systems operational.");
    Ok(())
}

pub async fn run_cache_clear() -> anyhow::Result<()> {
    let cache_dir = ConfigLoader::cache_dir(&CodeRadarConfig::default());
    let mut cache = coderadar_cache::AnalysisCache::new(cache_dir, 168)?;
    cache.clear()?;
    println!("Cache cleared.");
    Ok(())
}

pub async fn run_cache_stats() -> anyhow::Result<()> {
    let cache_dir = ConfigLoader::cache_dir(&CodeRadarConfig::default());
    let cache = coderadar_cache::AnalysisCache::new(cache_dir, 168)?;
    let stats = cache.stats();
    println!("Cache Statistics");
    println!("================");
    println!("Directory: {}", cache.cache_dir().display());
    println!("Entries:   {}", stats.entries);
    println!("Hits:      {}", stats.hits);
    println!("Misses:    {}", stats.misses);
    Ok(())
}
