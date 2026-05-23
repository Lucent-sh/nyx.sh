use std::cmp::Ordering;

use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Cell, Row, Table};
use ratatui::Frame;

use crate::data::models::ModelRecord;
use crate::ui::layout::panel_block;
use crate::ui::theme::{selected_style, Palette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Provider,
    Name,
    Context,
    Cost,
    Date,
}

pub struct ModelsListView<'a> {
    pub models: &'a [ModelRecord],
    pub indices: &'a [usize],
    pub selected: usize,
    pub scroll: usize,
    pub sort_column: SortColumn,
    pub reverse: bool,
}

impl SortColumn {
    pub fn next(self) -> Self {
        match self {
            Self::Provider => Self::Name,
            Self::Name => Self::Context,
            Self::Context => Self::Cost,
            Self::Cost => Self::Date,
            Self::Date => Self::Provider,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Provider => "provider",
            Self::Name => "name",
            Self::Context => "context",
            Self::Cost => "cost",
            Self::Date => "date",
        }
    }
}

pub fn sorted_indices(models: &[ModelRecord], sort_column: SortColumn, reverse: bool) -> Vec<usize> {
    let mut indices = (0..models.len()).collect::<Vec<_>>();
    indices.sort_by(|left, right| compare_models(&models[*left], &models[*right], sort_column));
    if reverse {
        indices.reverse();
    }
    indices
}

pub fn render_models_list(
    frame: &mut Frame,
    area: Rect,
    palette: Palette,
    view: ModelsListView<'_>,
) {
    let visible_height = area.height.saturating_sub(3) as usize;
    let max_context = view
        .indices
        .iter()
        .filter_map(|index| view.models.get(*index))
        .map(|model| model.context_window)
        .max()
        .unwrap_or(1);

    let rows = view
        .indices
        .iter()
        .skip(view.scroll)
        .take(visible_height)
        .enumerate()
        .filter_map(|(visible_index, model_index)| {
            let model = view.models.get(*model_index)?;
            let absolute = view.scroll + visible_index;
            let style = if absolute == view.selected {
                selected_style(palette)
            } else {
                Style::default().fg(provider_color(&model.provider)).bg(palette.bg_panel)
            };
            Some(Row::new(vec![
                Cell::from(model.provider.clone()),
                Cell::from(model.name.clone()),
                Cell::from(context_cell(model.context_window, max_context)),
                Cell::from(price_cell(model.input_price_per_1m)),
                Cell::from(price_cell(model.output_price_per_1m)),
                Cell::from(model.release_date.clone().unwrap_or_else(|| "---".to_string())),
                Cell::from(model.tags.join(",")),
            ])
            .style(style))
        })
        .collect::<Vec<_>>();

    let direction = if view.reverse { "desc" } else { "asc" };
    let title = format!("Models - sorted by {} ({direction})", view.sort_column.label());
    let table = Table::new(
        rows,
        [
            Constraint::Length(14),
            Constraint::Percentage(26),
            Constraint::Length(18),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(12),
            Constraint::Min(16),
        ],
    )
    .header(
        Row::new(vec![
            "Provider",
            "Model Name",
            "Context",
            "In $/1M",
            "Out $/1M",
            "Released",
            "Tags",
        ])
        .style(Style::default().fg(palette.cyan).bg(palette.bg_panel)),
    )
    .block(panel_block(&title, palette))
    .column_spacing(1);

    frame.render_widget(table, area);
}

fn compare_models(left: &ModelRecord, right: &ModelRecord, sort_column: SortColumn) -> Ordering {
    let primary = match sort_column {
        SortColumn::Provider => left.provider.cmp(&right.provider),
        SortColumn::Name => left.name.cmp(&right.name),
        SortColumn::Context => left.context_window.cmp(&right.context_window),
        SortColumn::Cost => price_sort_key(left).total_cmp(&price_sort_key(right)),
        SortColumn::Date => left.release_date.cmp(&right.release_date),
    };

    primary
        .then_with(|| left.provider.cmp(&right.provider))
        .then_with(|| left.name.cmp(&right.name))
        .then_with(|| left.id.cmp(&right.id))
}

fn price_sort_key(model: &ModelRecord) -> f64 {
    model.input_price_per_1m.unwrap_or(f64::MAX / 4.0)
        + model.output_price_per_1m.unwrap_or(f64::MAX / 4.0)
}

fn price_cell(value: Option<f64>) -> String {
    value.map_or_else(|| "---".to_string(), |price| format!("{price:.3}"))
}

fn context_cell(context_window: u64, max_context: u64) -> String {
    let bar_width = 7usize;
    let filled = ((context_window as f64 / max_context as f64) * bar_width as f64).round() as usize;
    let filled = filled.clamp(1, bar_width);
    let empty = bar_width.saturating_sub(filled);
    format!("{}{} {}", "█".repeat(filled), "░".repeat(empty), format_tokens(context_window))
}

fn format_tokens(value: u64) -> String {
    if value >= 1_000_000 {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    } else if value >= 1_000 {
        format!("{}K", value / 1_000)
    } else {
        value.to_string()
    }
}

fn provider_color(provider: &str) -> Color {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in provider.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let hue = hash % 6;
    match hue {
        0 => Color::Rgb(150, 120, 255),
        1 => Color::Rgb(0, 200, 220),
        2 => Color::Rgb(50, 220, 120),
        3 => Color::Rgb(255, 185, 0),
        4 => Color::Rgb(230, 140, 220),
        _ => Color::Rgb(120, 170, 255),
    }
}
