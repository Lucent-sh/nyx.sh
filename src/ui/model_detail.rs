use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Cell, Clear, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::data::models::{BenchmarkScore, ModelRecord};
use crate::ui::layout::{highlighted_panel_block, panel_block};
use crate::ui::theme::{accent_style, base_style, Palette};

pub fn render_model_detail(frame: &mut Frame, area: Rect, palette: Palette, model: &ModelRecord) {
    frame.render_widget(Clear, area);
    let outer = highlighted_panel_block("Model Detail - q close", palette);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(inner);

    render_identity(frame, columns[0], palette, model);
    render_metrics(frame, columns[1], palette, model);
}

fn render_identity(frame: &mut Frame, area: Rect, palette: Palette, model: &ModelRecord) {
    let license_color = if model.open_weights { palette.green } else { palette.amber };
    let capability_line = format!(
        "[{}] functions   [{}] structured   [{}] streaming",
        check(model.supports_function_calling),
        check(model.supports_structured_output),
        check(model.supports_streaming)
    );
    let modality_line = if model.modalities.is_empty() {
        "---".to_string()
    } else {
        model.modalities.join("  ")
    };

    let text = vec![
        Line::from(vec![Span::styled(model.name.clone(), accent_style(palette).add_modifier(Modifier::BOLD))]),
        Line::from(format!("{} / {}", model.provider, model.family)),
        Line::from(""),
        Line::from(format!("API ID: {}", model.id)),
        Line::from(format!("Released: {}", model.release_date.as_deref().unwrap_or("---"))),
        Line::from(format!(
            "Knowledge cutoff: {}",
            model.knowledge_cutoff.as_deref().unwrap_or("---")
        )),
        Line::from(vec![
            Span::raw("License: "),
            Span::styled(
                model.license.as_deref().unwrap_or("---").to_string(),
                Style::default().fg(license_color).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(format!(
            "Parameters: {}",
            model
                .parameters_billions
                .map_or_else(|| "---".to_string(), |value| format!("{value:.1}B"))
        )),
        Line::from(""),
        Line::from(vec![Span::styled("Modalities", Style::default().fg(palette.cyan).add_modifier(Modifier::BOLD))]),
        Line::from(modality_line),
        Line::from(""),
        Line::from(vec![Span::styled("Capabilities", Style::default().fg(palette.cyan).add_modifier(Modifier::BOLD))]),
        Line::from(capability_line),
        Line::from(""),
        Line::from(vec![Span::styled("Context", Style::default().fg(palette.cyan).add_modifier(Modifier::BOLD))]),
        Line::from(context_bar(model.context_window)),
        Line::from(format!(
            "Max output: {}",
            model
                .max_output_tokens
                .map_or_else(|| "---".to_string(), |value| format!("{value} tokens"))
        )),
        Line::from(""),
        Line::from(vec![Span::styled("Notes", Style::default().fg(palette.cyan).add_modifier(Modifier::BOLD))]),
        Line::from(model.notes.as_deref().unwrap_or("---").to_string()),
    ];

    frame.render_widget(
        Paragraph::new(text)
            .block(panel_block("Overview", palette))
            .style(base_style(palette))
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn render_metrics(frame: &mut Frame, area: Rect, palette: Palette, model: &ModelRecord) {
    let rows = vec![
        Row::new(vec![Cell::from("Input"), Cell::from(price(model.input_price_per_1m))]),
        Row::new(vec![Cell::from("Output"), Cell::from(price(model.output_price_per_1m))]),
        Row::new(vec![Cell::from("Cached input"), Cell::from(price(model.cached_input_price))]),
        Row::new(vec![Cell::from("Batch input"), Cell::from(price(model.batch_input_price))]),
        Row::new(vec![Cell::from("Batch output"), Cell::from(price(model.batch_output_price))]),
    ];
    let pricing = Table::new(rows, [Constraint::Percentage(55), Constraint::Percentage(45)])
        .header(Row::new(vec!["Tier", "USD / 1M"]).style(Style::default().fg(palette.cyan)))
        .block(panel_block("Pricing", palette));

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(9), Constraint::Min(8), Constraint::Length(3)])
        .split(area);

    frame.render_widget(pricing, vertical[0]);

    let benchmark_lines = if model.benchmarks.is_empty() {
        vec![Line::from("---")]
    } else {
        model
            .benchmarks
            .iter()
            .map(|score| benchmark_line(score, palette))
            .collect()
    };
    frame.render_widget(
        Paragraph::new(benchmark_lines)
            .block(panel_block("Benchmarks", palette))
            .style(base_style(palette)),
        vertical[1],
    );
    frame.render_widget(
        Paragraph::new(format!("Copy ID hint: {}", model.id))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(palette.border)),
            )
            .style(Style::default().fg(palette.text_secondary).bg(palette.bg_panel)),
        vertical[2],
    );
}

fn check(value: bool) -> &'static str {
    if value { "x" } else { " " }
}

fn price(value: Option<f64>) -> String {
    value.map_or_else(|| "---".to_string(), |price| format!("{price:.4}"))
}

fn context_bar(value: u64) -> String {
    let width = 24usize;
    let scaled = ((value as f64).log10() / 7.0 * width as f64).round() as usize;
    let filled = scaled.clamp(1, width);
    format!("{}{} {value} tokens", "█".repeat(filled), "░".repeat(width - filled))
}

fn benchmark_line(score: &BenchmarkScore, palette: Palette) -> Line<'static> {
    let width = 20usize;
    let normalized = score.score.clamp(0.0, 100.0);
    let filled = ((normalized / 100.0) * width as f64).round() as usize;
    let color = if normalized >= 80.0 {
        palette.green
    } else if normalized >= 60.0 {
        palette.amber
    } else {
        palette.red
    };
    Line::from(vec![
        Span::styled(format!("{:<18}", score.name), Style::default().fg(palette.text_primary)),
        Span::styled("█".repeat(filled), Style::default().fg(color)),
        Span::styled("░".repeat(width.saturating_sub(filled)), Style::default().fg(palette.text_dim)),
        Span::raw(format!(" {:>5.1} {}", score.score, score.unit)),
    ])
}
