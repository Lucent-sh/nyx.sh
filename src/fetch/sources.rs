use crate::data::models::ModelRecord;
use crate::fetch::parser::{parse_artificial_analysis, parse_litellm, parse_openrouter, parse_static_models};

pub struct DataSource {
    pub name: &'static str,
    pub url: &'static str,
    pub ttl_seconds: u64,
    pub parser: fn(&str) -> anyhow::Result<Vec<ModelRecord>>,
}

pub const ARTIFICIAL_ANALYSIS: DataSource = DataSource {
    name: "artificial_analysis",
    url: "https://artificialanalysis.ai/api/v2/data/llms/models",
    ttl_seconds: 3600,
    parser: parse_artificial_analysis,
};

pub const OPENROUTER: DataSource = DataSource {
    name: "openrouter",
    url: "https://openrouter.ai/api/v1/models",
    ttl_seconds: 3600,
    parser: parse_openrouter,
};

pub const LITELLM: DataSource = DataSource {
    name: "litellm",
    url: "https://raw.githubusercontent.com/BerriAI/litellm/main/model_prices_and_context_window.json",
    ttl_seconds: 7200,
    parser: parse_litellm,
};

pub const STATIC_FALLBACK: DataSource = DataSource {
    name: "static",
    url: "embedded:data/models.json",
    ttl_seconds: u64::MAX,
    parser: parse_static_models,
};

pub const HTTP_SOURCES: &[DataSource] = &[ARTIFICIAL_ANALYSIS, OPENROUTER, LITELLM];

pub fn configured_sources(names: &[String]) -> Vec<&'static DataSource> {
    HTTP_SOURCES
        .iter()
        .filter(|source| names.iter().any(|name| name == source.name))
        .collect()
}
