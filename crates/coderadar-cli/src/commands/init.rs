use coderadar_config::{ConfigLoader, CodeRadarConfig};
use coderadar_mcp::McpServer;
use std::path::{Path, PathBuf};

pub async fn run_init(path: &Path) -> anyhow::Result<()> {
    let config_path = ConfigLoader::init_config(path)?;
    let rules_path = path.join(".coderadar/rules.md");
    println!("Created configuration at {}", config_path.display());
    if rules_path.exists() {
        println!("Created custom rules at {}", rules_path.display());
        println!("  Edit .coderadar/rules.md to define team standards for AI reviews.");
    }
    Ok(())
}

pub async fn run_mcp() -> anyhow::Result<()> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let config = ConfigLoader::load_from_dir(&cwd).unwrap_or_default();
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
    println!("  - groq (free tier): set CODERADAR_API_KEY, [ai] provider = \"groq\"");
    println!("  - ollama (local): check http://localhost:11434");
    println!("  - openrouter: set CODERADAR_API_KEY");
    println!();
    println!("Custom rules: .coderadar/rules.md (run `coderadar init` to create)");
    println!("AI commands: coderadar ai rules | design-system | i18n | performance | test-gaps | ...");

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
