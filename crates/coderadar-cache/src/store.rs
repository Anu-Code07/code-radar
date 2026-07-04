use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use thiserror::Error;
use tracing::{debug, info};

#[derive(Debug, Error)]
pub enum CacheError {
    #[error("failed to read cache: {0}")]
    Read(String),
    #[error("failed to write cache: {0}")]
    Write(String),
    #[error("cache entry expired")]
    Expired,
}

/// Statistics about cache usage.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CacheStats {
    pub hits: u64,
    pub misses: u64,
    pub entries: u64,
}

/// A single cache entry for a parsed file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    pub file_path: String,
    pub content_hash: String,
    pub cached_at: DateTime<Utc>,
    pub ast_hash: Option<String>,
    pub embedding_hash: Option<String>,
    pub issues_hash: Option<String>,
    pub data: serde_json::Value,
}

/// File-based incremental analysis cache.
pub struct AnalysisCache {
    cache_dir: PathBuf,
    ttl_hours: u64,
    index: HashMap<String, CacheEntry>,
    stats: CacheStats,
    dirty: bool,
}

impl AnalysisCache {
    pub fn new(cache_dir: PathBuf, ttl_hours: u64) -> Result<Self, CacheError> {
        std::fs::create_dir_all(&cache_dir).map_err(|e| CacheError::Write(e.to_string()))?;

        let index_path = cache_dir.join("index.json");
        let index = if index_path.exists() {
            let content = std::fs::read_to_string(&index_path)
                .map_err(|e| CacheError::Read(e.to_string()))?;
            serde_json::from_str(&content).unwrap_or_default()
        } else {
            HashMap::new()
        };

        Ok(Self {
            cache_dir,
            ttl_hours,
            index,
            stats: CacheStats::default(),
            dirty: false,
        })
    }

    pub fn get(&mut self, file_path: &str, content_hash: &str) -> Option<&CacheEntry> {
        if let Some(entry) = self.index.get(file_path) {
            if entry.content_hash == content_hash && !self.is_expired(entry) {
                self.stats.hits += 1;
                debug!(file = file_path, "cache hit");
                return Some(entry);
            }
        }
        self.stats.misses += 1;
        debug!(file = file_path, "cache miss");
        None
    }

    pub fn put(&mut self, entry: CacheEntry) {
        self.index.insert(entry.file_path.clone(), entry);
        self.dirty = true;
    }

    pub fn is_valid(&self, file_path: &str, content_hash: &str) -> bool {
        self.index
            .get(file_path)
            .is_some_and(|e| e.content_hash == content_hash && !self.is_expired(e))
    }

    pub fn clear(&mut self) -> Result<(), CacheError> {
        self.index.clear();
        self.dirty = true;
        self.flush()?;
        info!("cache cleared");
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), CacheError> {
        if !self.dirty {
            return Ok(());
        }

        let index_path = self.cache_dir.join("index.json");
        let content = serde_json::to_string_pretty(&self.index)
            .map_err(|e| CacheError::Write(e.to_string()))?;
        std::fs::write(&index_path, content).map_err(|e| CacheError::Write(e.to_string()))?;
        self.dirty = false;
        self.stats.entries = self.index.len() as u64;
        Ok(())
    }

    pub fn stats(&self) -> &CacheStats {
        &self.stats
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    fn is_expired(&self, entry: &CacheEntry) -> bool {
        if self.ttl_hours == 0 {
            return false;
        }
        let age = Utc::now().signed_duration_since(entry.cached_at);
        age.num_hours() as u64 > self.ttl_hours
    }
}

impl Drop for AnalysisCache {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn cache_hit_and_miss() {
        let dir = TempDir::new().unwrap();
        let mut cache = AnalysisCache::new(dir.path().to_path_buf(), 24).unwrap();

        assert!(cache.get("file.rs", "hash1").is_none());

        cache.put(CacheEntry {
            file_path: "file.rs".to_string(),
            content_hash: "hash1".to_string(),
            cached_at: Utc::now(),
            ast_hash: None,
            embedding_hash: None,
            issues_hash: None,
            data: serde_json::Value::Null,
        });

        assert!(cache.get("file.rs", "hash1").is_some());
        assert!(cache.get("file.rs", "hash2").is_none());
        assert_eq!(cache.stats().hits, 1);
        assert_eq!(cache.stats().misses, 2);
    }

    #[test]
    fn cache_persists() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().to_path_buf();

        {
            let mut cache = AnalysisCache::new(path.clone(), 24).unwrap();
            cache.put(CacheEntry {
                file_path: "test.rs".to_string(),
                content_hash: "abc".to_string(),
                cached_at: Utc::now(),
                ast_hash: None,
                embedding_hash: None,
                issues_hash: None,
                data: serde_json::json!({"parsed": true}),
            });
            cache.flush().unwrap();
        }

        let mut cache = AnalysisCache::new(path, 24).unwrap();
        assert!(cache.get("test.rs", "abc").is_some());
    }
}
