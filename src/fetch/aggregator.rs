use std::sync::{Arc, Mutex};

use anyhow::Context;
use chrono::{DateTime, Utc};
use tokio::runtime::{Builder, Runtime};
use tokio::sync::watch;

use crate::config::DataConfig;
use crate::data::cache::HttpCache;
use crate::data::models::{BenchmarkScore, ModelRecord};
use crate::fetch::sources::{configured_sources, DataSource, STATIC_FALLBACK};
use crate::utils::log_error;

pub struct BackgroundFetch {
    pub receiver: watch::Receiver<Vec<ModelRecord>>,
    pub health: Arc<Mutex<Vec<SourceHealth>>>,
    pub release: Arc<Mutex<ReleaseHealth>>,
    _runtime: Runtime,
}

#[derive(Debug, Clone)]
pub struct SourceHealth {
    pub name: String,
    pub url: String,
    pub status: SourceStatus,
    pub last_checked: Option<DateTime<Utc>>,
    pub model_count: usize,
    pub message: String,
}

#[derive(Debug, Clone)]
pub enum SourceStatus {
    Pending,
    Cached,
    Ok(u16),
    Error,
}

#[derive(Debug, Clone)]
pub struct ReleaseHealth {
    pub status: SourceStatus,
    pub latest_version: Option<String>,
    pub changelog: Option<String>,
    pub checked_at: Option<DateTime<Utc>>,
    pub message: String,
}

pub fn merge_models(base: &mut Vec<ModelRecord>, live: Vec<ModelRecord>) {
    for mut incoming in live {
        if incoming.tags.is_empty() {
            incoming.tags.push("live".to_string());
        }
        if let Some(existing) = find_existing(base, &incoming) {
            merge_model(existing, incoming);
        } else {
            base.push(incoming);
        }
    }
}

pub fn start_background_fetch(
    initial_models: Vec<ModelRecord>,
    config: DataConfig,
) -> anyhow::Result<BackgroundFetch> {
    let sources = configured_sources(&config.sources);
    let static_count = (STATIC_FALLBACK.parser)("")
        .map(|models| models.len())
        .unwrap_or(initial_models.len());
    let mut initial_health = sources
        .iter()
        .map(|source| SourceHealth {
                name: source.name.to_string(),
                url: source.url.to_string(),
                status: SourceStatus::Pending,
                last_checked: None,
                model_count: 0,
                message: "pending".to_string(),
            })
        .collect::<Vec<_>>();
    initial_health.push(SourceHealth {
        name: STATIC_FALLBACK.name.to_string(),
        url: STATIC_FALLBACK.url.to_string(),
        status: SourceStatus::Cached,
        last_checked: Some(Utc::now()),
        model_count: static_count,
        message: "embedded fallback loaded".to_string(),
    });
    let health = Arc::new(Mutex::new(initial_health));
    let release = Arc::new(Mutex::new(ReleaseHealth {
        status: SourceStatus::Pending,
        latest_version: None,
        changelog: None,
        checked_at: None,
        message: "pending".to_string(),
    }));
    let cache = HttpCache::open(&config.cache_dir);
    let (sender, receiver) = watch::channel(initial_models.clone());
    let runtime = Builder::new_multi_thread()
        .enable_all()
        .thread_name("nyx-fetch")
        .build()
        .context("failed to build fetch runtime")?;

    for source in sources {
        let sender = sender.clone();
        let cache = cache.clone();
        let health = Arc::clone(&health);
        let mut base = initial_models.clone();
        runtime.spawn(async move {
            fetch_source(source, cache, health, &mut base).await;
            let _send_result = sender.send(base);
        });
    }

    {
        let release = Arc::clone(&release);
        runtime.spawn(async move {
            check_latest_release(release).await;
        });
    }

    Ok(BackgroundFetch {
        receiver,
        health,
        release,
        _runtime: runtime,
    })
}

async fn fetch_source(
    source: &'static DataSource,
    cache: HttpCache,
    health: Arc<Mutex<Vec<SourceHealth>>>,
    base: &mut Vec<ModelRecord>,
) {
    if let Ok(Some(body)) = cache.get_fresh(source.name, source.ttl_seconds) {
        match (source.parser)(&body) {
            Ok(models) => {
                let count = models.len();
                merge_models(base, models);
                set_health(&health, source, SourceStatus::Cached, count, "fresh cache");
                return;
            }
            Err(error) => {
                log_error(&format!("{} cache parse error: {error:#}", source.name));
                set_health(&health, source, SourceStatus::Error, 0, &error.to_string());
            }
        }
    }

    let client = reqwest::Client::new();
    match source_request(&client, source).send().await {
        Ok(response) => {
            let status = response.status().as_u16();
            match response.text().await {
                Ok(body) => match (source.parser)(&body) {
                    Ok(models) => {
                        let count = models.len();
                        merge_models(base, models);
                        if let Err(error) = cache.store(source.name, &body) {
                            log_error(&format!("{} cache store error: {error:#}", source.name));
                            set_health(&health, source, SourceStatus::Error, count, &error.to_string());
                        } else {
                            set_health(&health, source, SourceStatus::Ok(status), count, "ok");
                        }
                    }
                    Err(error) => {
                        log_error(&format!("{} parse error: {error:#}", source.name));
                        set_health(&health, source, SourceStatus::Error, 0, &error.to_string());
                    }
                },
                Err(error) => {
                    log_error(&format!("{} body read error: {error:#}", source.name));
                    set_health(&health, source, SourceStatus::Error, 0, &error.to_string());
                }
            }
        }
        Err(error) => {
            log_error(&format!("{} fetch error: {error:#}", source.name));
            set_health(&health, source, SourceStatus::Error, 0, &error.to_string());
        }
    }
}

fn source_request(client: &reqwest::Client, source: &DataSource) -> reqwest::RequestBuilder {
    let request = client.get(source.url);
    if source.name == "artificial_analysis" {
        if let Ok(key) = std::env::var("ARTIFICIAL_ANALYSIS_API_KEY") {
            return request.header("x-api-key", key);
        }
    }
    request
}

fn set_health(
    health: &Arc<Mutex<Vec<SourceHealth>>>,
    source: &DataSource,
    status: SourceStatus,
    model_count: usize,
    message: &str,
) {
    let Ok(mut health) = health.lock() else {
        return;
    };
    if let Some(entry) = health.iter_mut().find(|entry| entry.name == source.name) {
        entry.status = status;
        entry.last_checked = Some(Utc::now());
        entry.model_count = model_count;
        entry.message = message.to_string();
    }
}

async fn check_latest_release(release: Arc<Mutex<ReleaseHealth>>) {
    let client = reqwest::Client::new();
    let result = client
        .get("https://api.github.com/repos/your-org/nyx/releases/latest")
        .header(reqwest::header::USER_AGENT, "nyx")
        .send()
        .await;
    match result {
        Ok(response) => {
            let status = response.status().as_u16();
            match response.json::<serde_json::Value>().await {
                Ok(value) => {
                    let latest_version = value
                        .get("tag_name")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string);
                    let changelog = value
                        .get("body")
                        .and_then(serde_json::Value::as_str)
                        .map(|body| body.lines().take(6).collect::<Vec<_>>().join("\n"));
                    set_release(
                        &release,
                        SourceStatus::Ok(status),
                        latest_version,
                        changelog,
                        "ok",
                    );
                }
                Err(error) => {
                    log_error(&format!("release parse error: {error:#}"));
                    set_release(&release, SourceStatus::Error, None, None, &error.to_string());
                }
            }
        }
        Err(error) => {
            log_error(&format!("release fetch error: {error:#}"));
            set_release(&release, SourceStatus::Error, None, None, &error.to_string());
        }
    }
}

fn set_release(
    release: &Arc<Mutex<ReleaseHealth>>,
    status: SourceStatus,
    latest_version: Option<String>,
    changelog: Option<String>,
    message: &str,
) {
    let Ok(mut release) = release.lock() else {
        return;
    };
    release.status = status;
    release.latest_version = latest_version;
    release.changelog = changelog;
    release.checked_at = Some(Utc::now());
    release.message = message.to_string();
}

fn find_existing<'a>(base: &'a mut [ModelRecord], incoming: &ModelRecord) -> Option<&'a mut ModelRecord> {
    if let Some(position) = base.iter().position(|model| model.id == incoming.id) {
        return base.get_mut(position);
    }
    let incoming_provider = incoming.provider.to_ascii_lowercase();
    let incoming_name = incoming.name.to_ascii_lowercase();
    let position = base.iter().position(|model| {
        model.provider.to_ascii_lowercase() == incoming_provider
            && model.name.to_ascii_lowercase() == incoming_name
    })?;
    base.get_mut(position)
}

fn merge_model(existing: &mut ModelRecord, incoming: ModelRecord) {
    overwrite_option(&mut existing.input_price_per_1m, incoming.input_price_per_1m);
    overwrite_option(&mut existing.output_price_per_1m, incoming.output_price_per_1m);
    overwrite_option(&mut existing.cached_input_price, incoming.cached_input_price);
    overwrite_option(&mut existing.batch_input_price, incoming.batch_input_price);
    overwrite_option(&mut existing.batch_output_price, incoming.batch_output_price);
    if incoming.context_window > existing.context_window {
        existing.context_window = incoming.context_window;
    }
    if existing.max_output_tokens.is_none() {
        existing.max_output_tokens = incoming.max_output_tokens;
    }
    if existing.modalities.is_empty() {
        existing.modalities = incoming.modalities;
    }
    append_benchmarks(&mut existing.benchmarks, incoming.benchmarks);
}

fn overwrite_option<T>(target: &mut Option<T>, incoming: Option<T>) {
    if incoming.is_some() {
        *target = incoming;
    }
}

fn append_benchmarks(existing: &mut Vec<BenchmarkScore>, incoming: Vec<BenchmarkScore>) {
    for benchmark in incoming {
        if !existing.iter().any(|score| score.name == benchmark.name) {
            existing.push(benchmark);
        }
    }
}
