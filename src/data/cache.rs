use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Context};
use chrono::Utc;

use crate::utils::log_error;

#[derive(Clone)]
pub struct HttpCache {
    backend: CacheBackend,
}

#[derive(Clone)]
enum CacheBackend {
    Sled(Arc<sled::Db>),
    Memory(Arc<Mutex<HashMap<String, Vec<u8>>>>),
}

#[derive(Debug, Clone)]
pub struct CachedEntry {
    pub body: String,
    pub timestamp: i64,
}

impl HttpCache {
    pub fn open(configured_dir: &str) -> Self {
        let path = cache_path(configured_dir);
        match path.and_then(|path| {
            sled::open(&path)
                .map(Arc::new)
                .map(CacheBackend::Sled)
                .with_context(|| format!("failed to open sled cache at {}", path.display()))
        }) {
            Ok(backend) => Self { backend },
            Err(error) => {
                log_error(&format!("{error:#}"));
                Self {
                    backend: CacheBackend::Memory(Arc::new(Mutex::new(HashMap::new()))),
                }
            }
        }
    }

    pub fn get(&self, source_name: &str) -> anyhow::Result<Option<CachedEntry>> {
        let data_key = data_key(source_name);
        let ts_key = timestamp_key(source_name);
        match &self.backend {
            CacheBackend::Sled(db) => {
                let Some(body) = db.get(data_key.as_bytes()).context("failed to read cache body")? else {
                    return Ok(None);
                };
                let Some(ts) = db.get(ts_key.as_bytes()).context("failed to read cache timestamp")? else {
                    return Ok(None);
                };
                Ok(Some(CachedEntry {
                    body: String::from_utf8(body.to_vec()).context("cached body was not UTF-8")?,
                    timestamp: parse_timestamp(&ts)?,
                }))
            }
            CacheBackend::Memory(map) => {
                let map = map.lock().map_err(|_| anyhow!("memory cache lock poisoned"))?;
                let Some(body) = map.get(&data_key) else {
                    return Ok(None);
                };
                let Some(ts) = map.get(&ts_key) else {
                    return Ok(None);
                };
                Ok(Some(CachedEntry {
                    body: String::from_utf8(body.clone()).context("cached body was not UTF-8")?,
                    timestamp: parse_timestamp(ts)?,
                }))
            }
        }
    }

    pub fn get_fresh(&self, source_name: &str, ttl_seconds: u64) -> anyhow::Result<Option<String>> {
        let Some(entry) = self.get(source_name)? else {
            return Ok(None);
        };
        let age = Utc::now().timestamp().saturating_sub(entry.timestamp);
        if age <= ttl_seconds as i64 {
            Ok(Some(entry.body))
        } else {
            Ok(None)
        }
    }

    pub fn store(&self, source_name: &str, body: &str) -> anyhow::Result<()> {
        let timestamp = Utc::now().timestamp().to_string();
        let data_key = data_key(source_name);
        let ts_key = timestamp_key(source_name);
        match &self.backend {
            CacheBackend::Sled(db) => {
                db.insert(data_key.as_bytes(), body.as_bytes()).context("failed to write cache body")?;
                db.insert(ts_key.as_bytes(), timestamp.as_bytes())
                    .context("failed to write cache timestamp")?;
                db.flush().context("failed to flush sled cache")?;
            }
            CacheBackend::Memory(map) => {
                let mut map = map.lock().map_err(|_| anyhow!("memory cache lock poisoned"))?;
                map.insert(data_key, body.as_bytes().to_vec());
                map.insert(ts_key, timestamp.into_bytes());
            }
        }
        Ok(())
    }
}

fn cache_path(configured_dir: &str) -> anyhow::Result<PathBuf> {
    if configured_dir.trim().is_empty() {
        let base = dirs::cache_dir().ok_or_else(|| anyhow!("could not resolve user cache directory"))?;
        Ok(base.join("nyx").join("db"))
    } else {
        Ok(PathBuf::from(configured_dir))
    }
}

fn data_key(source_name: &str) -> String {
    format!("source:{source_name}:data")
}

fn timestamp_key(source_name: &str) -> String {
    format!("source:{source_name}:ts")
}

fn parse_timestamp(bytes: &[u8]) -> anyhow::Result<i64> {
    let text = std::str::from_utf8(bytes).context("cache timestamp was not UTF-8")?;
    text.parse::<i64>().context("cache timestamp was not an integer")
}
