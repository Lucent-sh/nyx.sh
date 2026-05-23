#[derive(Debug, Clone, Copy)]
pub struct ProviderInfo {
    pub name: &'static str,
    pub headquarters: &'static str,
    pub entity_type: &'static str,
}

pub const PROVIDERS: &[ProviderInfo] = &[
    ProviderInfo { name: "Amazon", headquarters: "Seattle, US", entity_type: "public company" },
    ProviderInfo { name: "Anthropic", headquarters: "San Francisco, US", entity_type: "private company" },
    ProviderInfo { name: "Apple", headquarters: "Cupertino, US", entity_type: "public company" },
    ProviderInfo { name: "Cohere", headquarters: "Toronto, CA", entity_type: "private company" },
    ProviderInfo { name: "DeepSeek", headquarters: "Hangzhou, CN", entity_type: "private company" },
    ProviderInfo { name: "Google", headquarters: "Mountain View, US", entity_type: "public company" },
    ProviderInfo { name: "Meta", headquarters: "Menlo Park, US", entity_type: "public company" },
    ProviderInfo { name: "Microsoft", headquarters: "Redmond, US", entity_type: "public company" },
    ProviderInfo { name: "Mistral", headquarters: "Paris, FR", entity_type: "private company" },
    ProviderInfo { name: "OpenAI", headquarters: "San Francisco, US", entity_type: "private company" },
    ProviderInfo { name: "Qwen", headquarters: "Hangzhou, CN", entity_type: "public company lab" },
    ProviderInfo { name: "xAI", headquarters: "San Francisco Bay Area, US", entity_type: "private company" },
];

pub fn provider_info(name: &str) -> ProviderInfo {
    PROVIDERS
        .iter()
        .copied()
        .find(|provider| provider.name == name)
        .unwrap_or(ProviderInfo {
            name: "Unknown",
            headquarters: "---",
            entity_type: "---",
        })
}
