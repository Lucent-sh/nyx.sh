use serde_json::Value;

use crate::data::models::{load_static_models, ModelRecord};

pub fn parse_static_models(_body: &str) -> anyhow::Result<Vec<ModelRecord>> {
    load_static_models()
}

pub fn parse_openrouter(body: &str) -> anyhow::Result<Vec<ModelRecord>> {
    let value: Value = serde_json::from_str(body)?;
    let items = value
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(items.iter().filter_map(openrouter_model).collect())
}

pub fn parse_litellm(body: &str) -> anyhow::Result<Vec<ModelRecord>> {
    let value: Value = serde_json::from_str(body)?;
    let Some(object) = value.as_object() else {
        return Ok(Vec::new());
    };
    Ok(object
        .iter()
        .filter_map(|(id, data)| litellm_model(id, data))
        .collect())
}

pub fn parse_artificial_analysis(body: &str) -> anyhow::Result<Vec<ModelRecord>> {
    let value: Value = serde_json::from_str(body)?;
    let candidates = value
        .get("data")
        .or_else(|| value.get("models"))
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| value.as_array().cloned())
        .unwrap_or_default();
    Ok(candidates.iter().filter_map(generic_model).collect())
}

fn openrouter_model(value: &Value) -> Option<ModelRecord> {
    let id = string(value, &["id"])?;
    let name = string(value, &["name"]).unwrap_or_else(|| id.clone());
    let provider = id.split('/').next().map(provider_from_slug).unwrap_or_else(|| "OpenRouter".to_string());
    let context = number(value, &["context_length", "top_provider.context_length"])
        .unwrap_or(0.0)
        .max(0.0) as u64;
    let input = decimal_per_token_to_1m(string(value, &["pricing.prompt"]).as_deref());
    let output = decimal_per_token_to_1m(string(value, &["pricing.completion"]).as_deref());
    Some(live_model(id, name, provider, context, input, output))
}

fn litellm_model(id: &str, value: &Value) -> Option<ModelRecord> {
    let provider = string(value, &["litellm_provider", "mode"])
        .map(|name| provider_from_slug(&name))
        .unwrap_or_else(|| "LiteLLM".to_string());
    let name = string(value, &["model_name"]).unwrap_or_else(|| id.to_string());
    let context = number(value, &["max_input_tokens", "max_tokens"])
        .unwrap_or(0.0)
        .max(0.0) as u64;
    let input = number(value, &["input_cost_per_token"]).map(|cost| cost * 1_000_000.0);
    let output = number(value, &["output_cost_per_token"]).map(|cost| cost * 1_000_000.0);
    Some(live_model(id.to_string(), name, provider, context, input, output))
}

fn generic_model(value: &Value) -> Option<ModelRecord> {
    let id = string(value, &["id", "slug", "model", "model_id", "name"])?;
    let name = string(value, &["name", "display_name", "model"]).unwrap_or_else(|| id.clone());
    let provider = string(value, &["provider", "creator", "organization"])
        .map(|name| provider_from_slug(&name))
        .unwrap_or_else(|| "Artificial Analysis".to_string());
    let context = number(value, &["context_window", "context_length", "max_context", "max_tokens"])
        .unwrap_or(0.0)
        .max(0.0) as u64;
    let input = number(value, &["input_price_per_1m", "pricing.input", "price.input"])
        .or_else(|| decimal_per_token_to_1m(string(value, &["pricing.prompt"]).as_deref()));
    let output = number(value, &["output_price_per_1m", "pricing.output", "price.output"])
        .or_else(|| decimal_per_token_to_1m(string(value, &["pricing.completion"]).as_deref()));
    Some(live_model(id, name, provider, context, input, output))
}

fn live_model(
    id: String,
    name: String,
    provider: String,
    context_window: u64,
    input_price_per_1m: Option<f64>,
    output_price_per_1m: Option<f64>,
) -> ModelRecord {
    ModelRecord {
        family: name.clone(),
        id,
        name,
        provider,
        release_date: None,
        context_window,
        max_output_tokens: None,
        modalities: vec!["text".to_string()],
        input_price_per_1m,
        output_price_per_1m,
        cached_input_price: None,
        batch_input_price: None,
        batch_output_price: None,
        supports_function_calling: false,
        supports_structured_output: false,
        supports_streaming: true,
        knowledge_cutoff: None,
        license: None,
        open_weights: false,
        parameters_billions: None,
        notes: Some("Live model from configured API source.".to_string()),
        benchmarks: Vec::new(),
        tags: vec!["live".to_string()],
    }
}

fn string(value: &Value, paths: &[&str]) -> Option<String> {
    paths.iter().find_map(|path| {
        path_value(value, path).and_then(|candidate| {
            candidate
                .as_str()
                .map(str::to_string)
                .or_else(|| candidate.as_f64().map(|number| number.to_string()))
        })
    })
}

fn number(value: &Value, paths: &[&str]) -> Option<f64> {
    paths.iter().find_map(|path| {
        path_value(value, path).and_then(|candidate| {
            candidate
                .as_f64()
                .or_else(|| candidate.as_str().and_then(|text| text.parse::<f64>().ok()))
        })
    })
}

fn path_value<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    let mut current = value;
    for segment in path.split('.') {
        current = current.get(segment)?;
    }
    Some(current)
}

fn decimal_per_token_to_1m(value: Option<&str>) -> Option<f64> {
    value?.parse::<f64>().ok().map(|price| price * 1_000_000.0)
}

fn provider_from_slug(value: &str) -> String {
    match value.to_ascii_lowercase().as_str() {
        "openai" => "OpenAI".to_string(),
        "anthropic" => "Anthropic".to_string(),
        "google" | "gemini" | "vertex_ai" => "Google".to_string(),
        "meta" | "meta-llama" => "Meta".to_string(),
        "mistral" | "mistralai" => "Mistral".to_string(),
        "cohere" => "Cohere".to_string(),
        "xai" => "xAI".to_string(),
        "deepseek" => "DeepSeek".to_string(),
        "amazon" | "bedrock" => "Amazon".to_string(),
        "microsoft" | "azure" => "Microsoft".to_string(),
        "qwen" | "alibaba" => "Qwen".to_string(),
        other => other
            .split(['-', '_', '/'])
            .filter(|part| !part.is_empty())
            .map(capitalize)
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    format!("{}{}", first.to_uppercase(), chars.as_str())
}
