use serde::{Deserialize, Serialize};

pub const STATIC_MODELS_JSON: &str = include_str!("../../data/models.json");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModelRecord {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub family: String,
    pub release_date: Option<String>,
    pub context_window: u64,
    pub max_output_tokens: Option<u64>,
    pub modalities: Vec<String>,
    pub input_price_per_1m: Option<f64>,
    pub output_price_per_1m: Option<f64>,
    pub cached_input_price: Option<f64>,
    pub batch_input_price: Option<f64>,
    pub batch_output_price: Option<f64>,
    pub supports_function_calling: bool,
    pub supports_structured_output: bool,
    pub supports_streaming: bool,
    pub knowledge_cutoff: Option<String>,
    pub license: Option<String>,
    pub open_weights: bool,
    pub parameters_billions: Option<f64>,
    pub notes: Option<String>,
    pub benchmarks: Vec<BenchmarkScore>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BenchmarkScore {
    pub name: String,
    pub score: f64,
    pub unit: String,
    pub source: String,
}

impl ModelRecord {
    pub fn has_price(&self) -> bool {
        self.input_price_per_1m.is_some() || self.output_price_per_1m.is_some()
    }

    pub fn search_text(&self) -> String {
        format!(
            "{} {} {} {}",
            self.name,
            self.provider,
            self.family,
            self.tags.join(" ")
        )
    }

    pub fn monthly_cost(&self, input_tokens: u64, output_tokens: u64, requests_per_day: u64) -> Option<f64> {
        let input = self.input_price_per_1m?;
        let output = self.output_price_per_1m?;
        let per_request = (input_tokens as f64 / 1_000_000.0 * input)
            + (output_tokens as f64 / 1_000_000.0 * output);
        Some(per_request * requests_per_day as f64 * 30.0)
    }
}

pub fn load_static_models() -> anyhow::Result<Vec<ModelRecord>> {
    serde_json::from_str(STATIC_MODELS_JSON).map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::load_static_models;

    #[test]
    fn static_dataset_contains_required_seed_models() {
        let models = load_static_models().expect("static dataset should parse");
        assert_eq!(models.len(), 54);
        assert!(models.iter().any(|model| model.id == "claude-sonnet-4-20250514"));
        assert!(models.iter().any(|model| model.id == "gpt-4.1-2025-04-14"));
    }
}
