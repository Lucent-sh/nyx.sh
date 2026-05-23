use chrono::{DateTime, Utc};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::fetch::aggregator::{ReleaseHealth, SourceHealth, SourceStatus};
use crate::ui::layout::panel_block;
use crate::ui::theme::{base_style, Palette};

pub fn render_updates(
    frame: &mut Frame,
    area: Rect,
    palette: Palette,
    last_refresh: Option<DateTime<Utc>>,
    sources: &[SourceHealth],
    release: Option<&ReleaseHealth>,
) {
    let rows = sources
        .iter()
        .map(|source| {
            Row::new(vec![
                Cell::from(source.name.clone()),
                Cell::from(status_label(&source.status)),
                Cell::from(source.model_count.to_string()),
                Cell::from(source.last_checked.map_or_else(|| "---".to_string(), format_time)),
                Cell::from(source.url.clone()),
                Cell::from(source.message.clone()),
            ])
        })
        .collect::<Vec<_>>();

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(4), Constraint::Min(8), Constraint::Length(9)])
        .split(area);

    let latest = release.and_then(|release| release.latest_version.as_deref()).unwrap_or("---");
    let release_status = release.map_or("pending".to_string(), |release| status_label(&release.status));
    let header = vec![
        Line::from(vec![
            Span::styled("Last data refresh: ", Style::default().fg(palette.text_secondary)),
            Span::raw(last_refresh.map_or_else(|| "---".to_string(), format_time)),
        ]),
        Line::from(format!("nyx binary: v{}   latest GitHub release: {latest}   status: {release_status}", env!("CARGO_PKG_VERSION"))),
    ];
    frame.render_widget(
        Paragraph::new(header)
            .block(panel_block("Updates", palette))
            .style(base_style(palette)),
        vertical[0],
    );

    let table = Table::new(
        rows,
        [
            Constraint::Length(20),
            Constraint::Length(12),
            Constraint::Length(8),
            Constraint::Length(22),
            Constraint::Percentage(30),
            Constraint::Min(16),
        ],
    )
    .header(
        Row::new(vec!["Source", "Status", "Models", "Checked", "URL", "Message"])
            .style(Style::default().fg(palette.cyan).add_modifier(Modifier::BOLD)),
    )
    .block(panel_block("Data source health", palette))
    .column_spacing(1);
    frame.render_widget(table, vertical[1]);

    let changelog = release
        .and_then(|release| release.changelog.as_deref())
        .unwrap_or("---");
    frame.render_widget(
        Paragraph::new(changelog.to_string())
            .block(panel_block("Changelog summary", palette))
            .style(base_style(palette))
            .wrap(Wrap { trim: true }),
        vertical[2],
    );
}

fn status_label(status: &SourceStatus) -> String {
    match status {
        SourceStatus::Pending => "pending".to_string(),
        SourceStatus::Cached => "cached".to_string(),
        SourceStatus::Ok(code) => format!("ok {code}"),
        SourceStatus::Error => "error".to_string(),
    }
}

fn format_time(value: DateTime<Utc>) -> String {
    value.format("%Y-%m-%d %H:%M:%S").to_string()
}
