use std::collections::BTreeMap;

use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Cell, Row, Table};
use ratatui::Frame;

use crate::data::models::ModelRecord;
use crate::data::providers::provider_info;
use crate::ui::layout::panel_block;
use crate::ui::theme::{selected_style, Palette};

#[derive(Debug, Clone)]
pub struct ProviderSummary {
    pub name: String,
    pub model_count: usize,
    pub min_price: Option<f64>,
    pub max_price: Option<f64>,
    pub latest_release: Option<String>,
    pub has_open_weights: bool,
    pub headquarters: String,
    pub entity_type: String,
}

pub fn provider_summaries(models: &[ModelRecord]) -> Vec<ProviderSummary> {
    let mut grouped: BTreeMap<String, Vec<&ModelRecord>> = BTreeMap::new();
    for model in models {
        grouped.entry(model.provider.clone()).or_default().push(model);
    }

    grouped
        .into_iter()
        .map(|(name, models)| {
            let prices = models
                .iter()
                .filter_map(|model| model.input_price_per_1m.zip(model.output_price_per_1m))
                .map(|(input, output)| input + output)
                .collect::<Vec<_>>();
            let min_price = prices.iter().copied().min_by(f64::total_cmp);
            let max_price = prices.iter().copied().max_by(f64::total_cmp);
            let latest_release = models.iter().filter_map(|model| model.release_date.clone()).max();
            let has_open_weights = models.iter().any(|model| model.open_weights);
            let info = provider_info(&name);
            ProviderSummary {
                name,
                model_count: models.len(),
                min_price,
                max_price,
                latest_release,
                has_open_weights,
                headquarters: info.headquarters.to_string(),
                entity_type: info.entity_type.to_string(),
            }
        })
        .collect()
}

pub fn render_providers(
    frame: &mut Frame,
    area: Rect,
    palette: Palette,
    providers: &[ProviderSummary],
    selected: usize,
) {
    let rows = providers
        .iter()
        .enumerate()
        .map(|(index, provider)| {
            let style = if index == selected {
                selected_style(palette)
            } else {
                Style::default().fg(palette.text_primary).bg(palette.bg_panel)
            };
            Row::new(vec![
                Cell::from(provider.name.clone()),
                Cell::from(provider.model_count.to_string()),
                Cell::from(price_range(provider.min_price, provider.max_price)),
                Cell::from(provider.latest_release.clone().unwrap_or_else(|| "---".to_string())),
                Cell::from(if provider.has_open_weights { "yes" } else { "no" }),
                Cell::from(provider.headquarters.clone()),
                Cell::from(provider.entity_type.clone()),
            ])
            .style(style)
        })
        .collect::<Vec<_>>();

    let table = Table::new(
        rows,
        [
            Constraint::Length(14),
            Constraint::Length(8),
            Constraint::Length(18),
            Constraint::Length(12),
            Constraint::Length(8),
            Constraint::Length(22),
            Constraint::Min(16),
        ],
    )
    .header(
        Row::new(vec![
            "Provider",
            "Models",
            "Price range",
            "Latest",
            "Open?",
            "Headquarters",
            "Entity",
        ])
        .style(Style::default().fg(palette.cyan).bg(palette.bg_panel)),
    )
    .block(panel_block("Providers - Enter filters Models", palette))
    .column_spacing(1);
    frame.render_widget(table, area);
}

fn price_range(min: Option<f64>, max: Option<f64>) -> String {
    match (min, max) {
        (Some(min), Some(max)) => format!("${min:.3}-${max:.3}"),
        _ => "---".to_string(),
    }
}
