use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::data::models::ModelRecord;
use crate::ui::layout::panel_block;
use crate::ui::theme::{base_style, Palette};

pub fn default_compare_models(models: &[ModelRecord]) -> Vec<usize> {
    (0..models.len().min(2)).collect()
}

pub fn render_compare(
    frame: &mut Frame,
    area: Rect,
    palette: Palette,
    models: &[ModelRecord],
    compared: &[usize],
    picker_index: usize,
) {
    let picker = models
        .get(picker_index)
        .map_or("---".to_string(), |model| format!("picker: {} / {}   a add/remove   [/] choose", model.provider, model.name));
    let title = format!("Compare - {picker}");
    let outer = panel_block(&title, palette);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    if compared.is_empty() {
        frame.render_widget(
            Paragraph::new("Add 2 to 4 models with a").centered().style(base_style(palette)),
            inner,
        );
        return;
    }

    let constraints = compared
        .iter()
        .map(|_| Constraint::Ratio(1, compared.len() as u32))
        .collect::<Vec<_>>();
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(inner);

    let best_context = compared
        .iter()
        .filter_map(|index| models.get(*index).map(|model| model.context_window))
        .max()
        .unwrap_or(0);
    let best_cost = compared
        .iter()
        .filter_map(|index| models.get(*index).and_then(total_price))
        .min_by(f64::total_cmp);
    let best_bench = compared
        .iter()
        .filter_map(|index| models.get(*index).map(benchmark_total))
        .max_by(f64::total_cmp)
        .unwrap_or(0.0);

    for (column, model_index) in columns.iter().zip(compared.iter()) {
        if let Some(model) = models.get(*model_index) {
            let lines = model_lines(model, palette, best_context, best_cost, best_bench);
            frame.render_widget(
                Paragraph::new(lines)
                    .block(panel_block(&model.name, palette))
                    .style(base_style(palette))
                    .wrap(ratatui::widgets::Wrap { trim: true }),
                *column,
            );
        }
    }
}

fn model_lines(
    model: &ModelRecord,
    palette: Palette,
    best_context: u64,
    best_cost: Option<f64>,
    best_bench: f64,
) -> Vec<Line<'static>> {
    let context_win = model.context_window == best_context && best_context > 0;
    let cost = total_price(model);
    let cost_win = cost.zip(best_cost).is_some_and(|(model_cost, best)| (model_cost - best).abs() < f64::EPSILON);
    let bench = benchmark_total(model);
    let bench_win = best_bench > 0.0 && (bench - best_bench).abs() < f64::EPSILON;

    vec![
        Line::from(vec![Span::styled(model.provider.clone(), Style::default().fg(palette.cyan).add_modifier(Modifier::BOLD))]),
        Line::from(format!("ID: {}", model.id)),
        Line::from(""),
        winner_line("Context", format!("{} tokens", model.context_window), context_win, palette),
        winner_line("Cost", cost.map_or("---".to_string(), |value| format!("${value:.4}/1M")), cost_win, palette),
        winner_line("Benchmarks", format!("{bench:.1} total"), bench_win, palette),
        Line::from(""),
        Line::from(format!("Modalities: {}", model.modalities.join(","))),
        Line::from(format!(
            "Capabilities: f={} s={} stream={}",
            yes_no(model.supports_function_calling),
            yes_no(model.supports_structured_output),
            yes_no(model.supports_streaming)
        )),
        Line::from(format!("Open weights: {}", yes_no(model.open_weights))),
        Line::from(format!(
            "Params: {}",
            model
                .parameters_billions
                .map_or_else(|| "---".to_string(), |value| format!("{value:.1}B"))
        )),
        Line::from(format!("Tags: {}", model.tags.join(","))),
    ]
}

fn winner_line(label: &str, value: String, winner: bool, palette: Palette) -> Line<'static> {
    let indicator = if winner { "▲" } else { " " };
    let indicator_style = if winner {
        Style::default().fg(palette.green).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(palette.text_dim)
    };
    Line::from(vec![
        Span::styled(indicator.to_string(), indicator_style),
        Span::raw(format!(" {label}: {value}")),
    ])
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

fn total_price(model: &ModelRecord) -> Option<f64> {
    Some(model.input_price_per_1m? + model.output_price_per_1m?)
}

fn benchmark_total(model: &ModelRecord) -> f64 {
    model.benchmarks.iter().map(|score| score.score).sum()
}
