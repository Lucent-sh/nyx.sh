use chrono::Utc;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Tabs};
use ratatui::Frame;

use crate::ui::theme::{accent_style, base_style, dim_style, Palette};

#[derive(Debug, Clone, Copy)]
pub struct ShellAreas {
    pub header: Rect,
    pub tabs: Rect,
    pub body: Rect,
    pub footer: Rect,
}

pub const TAB_TITLES: [&str; 6] = ["Models", "Benchmarks", "Costs", "Compare", "Providers", "Updates"];

pub fn shell_areas(area: Rect) -> ShellAreas {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(area);

    ShellAreas {
        header: chunks[0],
        tabs: chunks[1],
        body: chunks[2],
        footer: chunks[3],
    }
}

pub fn render_shell(
    frame: &mut Frame,
    palette: Palette,
    active_tab: usize,
    footer_hint: &str,
    body_title: &str,
) -> Rect {
    let area = frame.area();
    frame.render_widget(Clear, area);
    let shell = shell_areas(area);
    render_header(frame, shell.header, palette, body_title);
    render_tabs(frame, shell.tabs, palette, active_tab);
    render_footer(frame, shell.footer, palette, footer_hint);
    shell.body
}

pub fn render_header(frame: &mut Frame, area: Rect, palette: Palette, active_title: &str) {
    let version = env!("CARGO_PKG_VERSION");
    let clock = Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string();
    let thirds = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(33), Constraint::Percentage(34), Constraint::Percentage(33)])
        .split(area);

    let left = Line::from(vec![
        Span::styled("nyx", accent_style(palette)),
        Span::raw(" "),
        Span::styled(format!("v{version}"), dim_style(palette)),
    ]);
    frame.render_widget(Paragraph::new(left).style(base_style(palette)), thirds[0]);
    frame.render_widget(
        Paragraph::new(active_title.to_string())
            .alignment(Alignment::Center)
            .style(Style::default().fg(palette.text_primary).add_modifier(Modifier::BOLD)),
        thirds[1],
    );
    frame.render_widget(
        Paragraph::new(clock)
            .alignment(Alignment::Right)
            .style(Style::default().fg(palette.text_secondary)),
        thirds[2],
    );
}

pub fn render_tabs(frame: &mut Frame, area: Rect, palette: Palette, active_tab: usize) {
    let titles = TAB_TITLES
        .iter()
        .enumerate()
        .map(|(index, title)| Line::from(format!("[{}] {}", index + 1, title)))
        .collect::<Vec<_>>();

    let tabs = Tabs::new(titles)
        .select(active_tab.min(TAB_TITLES.len().saturating_sub(1)))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(palette.border)),
        )
        .style(Style::default().fg(palette.accent_dim).bg(palette.bg_panel))
        .highlight_style(
            Style::default()
                .fg(palette.accent)
                .bg(palette.bg_panel)
                .add_modifier(Modifier::UNDERLINED | Modifier::BOLD),
        );
    frame.render_widget(tabs, area);
}

pub fn render_footer(frame: &mut Frame, area: Rect, palette: Palette, hint: &str) {
    frame.render_widget(
        Paragraph::new(hint.to_string()).style(Style::default().fg(palette.text_secondary).bg(palette.bg)),
        area,
    );
}

pub fn panel_block(title: &str, palette: Palette) -> Block<'_> {
    Block::default()
        .title(title.to_string())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(palette.border))
        .style(Style::default().bg(palette.bg_panel))
}

pub fn highlighted_panel_block(title: &str, palette: Palette) -> Block<'_> {
    panel_block(title, palette).border_style(Style::default().fg(palette.border_highlight))
}
