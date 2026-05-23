use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Cell, Clear, Row, Table};
use ratatui::Frame;

use crate::ui::layout::highlighted_panel_block;
use crate::ui::theme::Palette;

pub fn render_help(frame: &mut Frame, area: Rect, palette: Palette) {
    frame.render_widget(Clear, area);
    let outer = highlighted_panel_block("Help - Esc or ? close", palette);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner);

    render_table(frame, columns[0], palette, left_bindings());
    render_table(frame, columns[1], palette, right_bindings());
}

fn render_table(frame: &mut Frame, area: Rect, palette: Palette, bindings: Vec<(&'static str, &'static str)>) {
    let rows = bindings
        .into_iter()
        .map(|(key, action)| {
            Row::new(vec![Cell::from(key), Cell::from(action)])
                .style(Style::default().fg(palette.text_primary).bg(palette.bg_panel))
        })
        .collect::<Vec<_>>();
    let table = Table::new(rows, [Constraint::Length(18), Constraint::Min(24)])
        .header(
            Row::new(vec!["Key", "Action"])
                .style(Style::default().fg(palette.cyan).add_modifier(Modifier::BOLD)),
        )
        .column_spacing(1);
    frame.render_widget(table, area);
}

fn left_bindings() -> Vec<(&'static str, &'static str)> {
    vec![
        ("q", "quit app or close model detail"),
        ("Esc", "close overlay or quit app"),
        ("?", "toggle help"),
        ("1-6", "switch tabs"),
        ("Left/Right", "tabs or benchmark cells"),
        ("j/k, Up/Down", "move selection"),
        ("Enter", "open detail or apply selection"),
        ("f", "open fuzzy search"),
        ("s", "cycle Models sort"),
        ("r", "reverse Models sort"),
    ]
}

fn right_bindings() -> Vec<(&'static str, &'static str)> {
    vec![
        ("Tab", "toggle Costs table/calculator"),
        ("[/]", "calculator field or picker"),
        ("+/-", "adjust calculator value"),
        ("a", "pin/toggle selected model"),
        ("c", "capture benchmark score"),
        ("Search typing", "filter models live"),
        ("Search Enter", "open detail or select cost model"),
        ("Providers Enter", "filter Models by provider"),
        ("Detail q", "close model detail"),
        ("Resize <80x24", "show size warning"),
    ]
}
