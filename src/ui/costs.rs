use std::cmp::Ordering;

use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Cell, Row, Table};
use ratatui::Frame;

use crate::data::models::ModelRecord;
use crate::ui::layout::panel_block;
use crate::ui::theme::{selected_style, Palette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostsSubView {
    PriceTable,
    Calculator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalculatorField {
    InputTokens,
    OutputTokens,
    RequestsPerDay,
}

impl CostsSubView {
    pub fn toggle(self) -> Self {
        match self {
            Self::PriceTable => Self::Calculator,
            Self::Calculator => Self::PriceTable,
        }
    }
}

impl CalculatorField {
    pub fn next(self) -> Self {
        match self {
            Self::InputTokens => Self::OutputTokens,
            Self::OutputTokens => Self::RequestsPerDay,
            Self::RequestsPerDay => Self::InputTokens,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            Self::InputTokens => Self::RequestsPerDay,
            Self::OutputTokens => Self::InputTokens,
            Self::RequestsPerDay => Self::OutputTokens,
        }
    }
}

pub fn price_sorted_indices(models: &[ModelRecord]) -> Vec<usize> {
    let mut indices = (0..models.len()).collect::<Vec<_>>();
    indices.sort_by(|left, right| compare_price(&models[*left], &models[*right]));
    indices
}

pub fn render_price_table(
    frame: &mut Frame,
    area: Rect,
    palette: Palette,
    models: &[ModelRecord],
    indices: &[usize],
    selected: usize,
    scroll: usize,
) {
    let visible_height = area.height.saturating_sub(3) as usize;
    let rows = indices
        .iter()
        .skip(scroll)
        .take(visible_height)
        .enumerate()
        .filter_map(|(visible_index, model_index)| {
            let model = models.get(*model_index)?;
            let absolute = scroll + visible_index;
            let style = if absolute == selected {
                selected_style(palette)
            } else {
                Style::default().fg(palette.text_primary).bg(palette.bg_panel)
            };
            Some(Row::new(vec![
                Cell::from(model.provider.clone()),
                Cell::from(model.name.clone()),
                Cell::from(price(model.input_price_per_1m)),
                Cell::from(price(model.output_price_per_1m)),
                Cell::from(price(model.cached_input_price)),
                Cell::from(price(model.batch_input_price)),
                Cell::from(price(model.batch_output_price)),
                Cell::from(ratio_sparkline(model.input_price_per_1m, model.output_price_per_1m)),
            ])
            .style(style))
        })
        .collect::<Vec<_>>();

    let table = Table::new(
        rows,
        [
            Constraint::Length(14),
            Constraint::Percentage(24),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(13),
            Constraint::Length(12),
            Constraint::Length(13),
            Constraint::Min(8),
        ],
    )
    .header(
        Row::new(vec![
            "Provider",
            "Model",
            "Input",
            "Output",
            "Cached In",
            "Batch In",
            "Batch Out",
            "Ratio",
        ])
        .style(Style::default().fg(palette.cyan).bg(palette.bg_panel)),
    )
    .block(panel_block("Costs - price table", palette))
    .column_spacing(1);

    frame.render_widget(table, area);
}

pub struct CalculatorInput {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub requests_per_day: u64,
    pub active_field: CalculatorField,
}

pub fn render_calculator(
    frame: &mut Frame,
    area: Rect,
    palette: Palette,
    models: &[ModelRecord],
    selected_model_index: Option<usize>,
    pinned_model_indices: &[usize],
    input: CalculatorInput,
) {
    let columns = ratatui::layout::Layout::default()
        .direction(ratatui::layout::Direction::Horizontal)
        .constraints([Constraint::Percentage(38), Constraint::Percentage(62)])
        .split(area);

    let selected = selected_model_index.and_then(|index| models.get(index));
    let selected_name = selected.map_or("---", |model| model.name.as_str());
    let monthly = selected.and_then(|model| {
        model.monthly_cost(input.input_tokens, input.output_tokens, input.requests_per_day)
    });
    let per_request = selected.and_then(|model| cost_per_request(model, input.input_tokens, input.output_tokens));
    let per_1k = per_request.map(|cost| cost * 1000.0);

    let fields = vec![
        field_line(
            "Input tokens",
            input.input_tokens,
            input.active_field == CalculatorField::InputTokens,
            palette,
        ),
        field_line(
            "Output tokens",
            input.output_tokens,
            input.active_field == CalculatorField::OutputTokens,
            palette,
        ),
        field_line(
            "Requests/day",
            input.requests_per_day,
            input.active_field == CalculatorField::RequestsPerDay,
            palette,
        ),
        ratatui::text::Line::from(""),
        ratatui::text::Line::from(format!("Model: {selected_name}")),
        ratatui::text::Line::from(format!("Monthly: {}", money(monthly))),
        ratatui::text::Line::from(format!("Per request: {}", money(per_request))),
        ratatui::text::Line::from(format!("Per 1K requests: {}", money(per_1k))),
        ratatui::text::Line::from(""),
        ratatui::text::Line::from("[/]/arrows field   +/- adjust   j/k model   a pin"),
    ];
    frame.render_widget(
        ratatui::widgets::Paragraph::new(fields)
            .block(panel_block("Costs - calculator", palette))
            .style(Style::default().fg(palette.text_primary).bg(palette.bg_panel)),
        columns[0],
    );

    let comparison_rows = pinned_model_indices
        .iter()
        .filter_map(|index| models.get(*index))
        .map(|model| {
            Row::new(vec![
                Cell::from(model.provider.clone()),
                Cell::from(model.name.clone()),
                Cell::from(money(cost_per_request(model, input.input_tokens, input.output_tokens))),
                Cell::from(money(model.monthly_cost(
                    input.input_tokens,
                    input.output_tokens,
                    input.requests_per_day,
                ))),
            ])
        })
        .collect::<Vec<_>>();

    let comparison = Table::new(
        comparison_rows,
        [
            Constraint::Length(14),
            Constraint::Percentage(42),
            Constraint::Length(14),
            Constraint::Length(14),
        ],
    )
    .header(Row::new(vec!["Provider", "Pinned model", "Request", "Monthly"]).style(Style::default().fg(palette.cyan)))
    .block(panel_block("Pinned comparison", palette))
    .column_spacing(1);
    frame.render_widget(comparison, columns[1]);
}

fn compare_price(left: &ModelRecord, right: &ModelRecord) -> Ordering {
    price_key(left)
        .total_cmp(&price_key(right))
        .then_with(|| left.provider.cmp(&right.provider))
        .then_with(|| left.name.cmp(&right.name))
}

fn price_key(model: &ModelRecord) -> f64 {
    if model.has_price() {
        model.input_price_per_1m.unwrap_or(f64::MAX / 2.0)
    } else {
        f64::MAX
    }
}

fn price(value: Option<f64>) -> String {
    value.map_or_else(|| "---".to_string(), |price| format!("{price:.4}"))
}

fn ratio_sparkline(input: Option<f64>, output: Option<f64>) -> String {
    let Some(input) = input else {
        return "---".to_string();
    };
    let Some(output) = output else {
        return "---".to_string();
    };
    if input <= 0.0 || output <= 0.0 {
        return "---".to_string();
    }
    let ratio = (output / input).clamp(1.0, 16.0);
    let filled = ((ratio / 16.0) * 8.0).round() as usize;
    format!("{}{} {:.1}x", "▰".repeat(filled.max(1)), "▱".repeat(8usize.saturating_sub(filled.max(1))), ratio)
}

fn field_line(
    label: &str,
    value: u64,
    active: bool,
    palette: Palette,
) -> ratatui::text::Line<'static> {
    let style = if active {
        Style::default().fg(palette.accent).add_modifier(ratatui::style::Modifier::BOLD)
    } else {
        Style::default().fg(palette.text_primary)
    };
    ratatui::text::Line::from(vec![
        ratatui::text::Span::styled(format!("{label:<15}"), style),
        ratatui::text::Span::raw(value.to_string()),
    ])
}

fn cost_per_request(model: &ModelRecord, input_tokens: u64, output_tokens: u64) -> Option<f64> {
    let input_price = model.input_price_per_1m?;
    let output_price = model.output_price_per_1m?;
    Some((input_tokens as f64 / 1_000_000.0 * input_price) + (output_tokens as f64 / 1_000_000.0 * output_price))
}

fn money(value: Option<f64>) -> String {
    value.map_or_else(|| "---".to_string(), |cost| format!("${cost:.6}"))
}
