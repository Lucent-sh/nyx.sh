use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Cell, Row, Table};
use ratatui::Frame;

use crate::data::benchmarks::BENCHMARKS;
use crate::data::models::ModelRecord;
use crate::ui::layout::panel_block;
use crate::ui::theme::Palette;

pub fn default_benchmark_models(models: &[ModelRecord]) -> Vec<usize> {
    models
        .iter()
        .enumerate()
        .filter(|(_, model)| !model.benchmarks.is_empty())
        .map(|(index, _)| index)
        .take(8)
        .collect()
}

pub struct BenchmarkMatrixView<'a> {
    pub models: &'a [ModelRecord],
    pub selected_models: &'a [usize],
    pub selected_row: usize,
    pub selected_col: usize,
    pub picker_index: usize,
    pub copied_score: Option<&'a str>,
}

pub fn render_benchmark_matrix(
    frame: &mut Frame,
    area: Rect,
    palette: Palette,
    view: BenchmarkMatrixView<'_>,
) {
    let mut widths = vec![Constraint::Length(20)];
    widths.extend(view.selected_models.iter().map(|_| Constraint::Length(14)));

    let mut header = vec![Cell::from("Benchmark")];
    header.extend(view.selected_models.iter().filter_map(|index| {
        view.models.get(*index).map(|model| Cell::from(short_name(&model.name)))
    }));

    let rows = BENCHMARKS
        .iter()
        .enumerate()
        .map(|(row_index, benchmark)| {
            let mut cells = vec![Cell::from(benchmark.name).style(Style::default().fg(palette.text_secondary))];
            for (col_index, model_index) in view.selected_models.iter().enumerate() {
                let value = view
                    .models
                    .get(*model_index)
                    .and_then(|model| model.benchmarks.iter().find(|score| score.name == benchmark.name))
                    .map(|score| score.score);
                let selected = row_index == view.selected_row && col_index == view.selected_col;
                cells.push(score_cell(value, selected, palette));
            }
            Row::new(cells)
        })
        .collect::<Vec<_>>();

    let picker = view.models
        .get(view.picker_index)
        .map_or("---".to_string(), |model| format!("picker: {} / {}  a toggle", model.provider, model.name));
    let copied = view.copied_score.map_or(String::new(), |score| format!("  copied: {score}"));
    let measure = BENCHMARKS
        .get(view.selected_row)
        .map_or("---", |benchmark| benchmark.measures);
    let title = format!("Benchmarks - {picker}  measure: {measure}{copied}");
    let table = Table::new(rows, widths)
        .header(Row::new(header).style(Style::default().fg(palette.cyan).bg(palette.bg_panel)))
        .block(panel_block(&title, palette))
        .column_spacing(1);
    frame.render_widget(table, area);
}

pub fn selected_score(
    models: &[ModelRecord],
    selected_models: &[usize],
    selected_row: usize,
    selected_col: usize,
) -> Option<String> {
    let benchmark = BENCHMARKS.get(selected_row)?;
    let model_index = selected_models.get(selected_col)?;
    let model = models.get(*model_index)?;
    let score = model.benchmarks.iter().find(|score| score.name == benchmark.name)?;
    Some(format!("{} {} {:.1} {}", model.id, score.name, score.score, score.unit))
}

fn score_cell(value: Option<f64>, selected: bool, palette: Palette) -> Cell<'static> {
    let label = value.map_or_else(|| "·".to_string(), |score| format!("{score:.1}"));
    let mut style = Style::default().fg(score_color(value, palette)).bg(palette.bg_panel);
    if selected {
        style = style.bg(palette.bg_selected).add_modifier(Modifier::BOLD);
    }
    Cell::from(label).style(style)
}

fn score_color(value: Option<f64>, palette: Palette) -> Color {
    match value {
        Some(score) if score >= 90.0 => palette.green,
        Some(score) if score >= 70.0 => palette.amber,
        Some(_) => palette.red,
        None => palette.text_dim,
    }
}

fn short_name(name: &str) -> String {
    if name.chars().count() <= 13 {
        return name.to_string();
    }
    let mut short = name.chars().take(12).collect::<String>();
    short.push('…');
    short
}
