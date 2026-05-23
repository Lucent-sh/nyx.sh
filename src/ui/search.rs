use nucleo::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo::{Config, Matcher, Utf32String};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph};
use ratatui::Frame;

use crate::data::models::ModelRecord;
use crate::ui::theme::{base_style, selected_style, Palette};

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub model_index: usize,
    pub score: u32,
    pub indices: Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct SearchState {
    pub query: String,
    pub selected: usize,
    pub results: Vec<SearchResult>,
}

impl SearchState {
    pub fn new(models: &[ModelRecord]) -> Self {
        let mut state = Self {
            query: String::new(),
            selected: 0,
            results: Vec::new(),
        };
        state.rescore(models);
        state
    }

    pub fn append(&mut self, value: char, models: &[ModelRecord]) {
        self.query.push(value);
        self.rescore(models);
    }

    pub fn backspace(&mut self, models: &[ModelRecord]) {
        self.query.pop();
        self.rescore(models);
    }

    pub fn select_next(&mut self) {
        if !self.results.is_empty() {
            self.selected = (self.selected + 1).min(self.results.len() - 1);
        }
    }

    pub fn select_previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    pub fn selected_model_index(&self) -> Option<usize> {
        self.results.get(self.selected).map(|result| result.model_index)
    }

    pub fn rescore(&mut self, models: &[ModelRecord]) {
        self.results.clear();
        self.selected = 0;
        if self.query.trim().is_empty() {
            self.results = models
                .iter()
                .enumerate()
                .map(|(model_index, _)| SearchResult {
                    model_index,
                    score: 0,
                    indices: Vec::new(),
                })
                .collect();
            return;
        }

        let pattern = Pattern::new(
            &self.query,
            CaseMatching::Ignore,
            Normalization::Smart,
            AtomKind::Fuzzy,
        );
        let mut matcher = Matcher::new(Config::DEFAULT);
        for (model_index, model) in models.iter().enumerate() {
            let search_text = model.search_text();
            let haystack = Utf32String::from(search_text.as_str());
            let mut indices = Vec::new();
            if let Some(score) = pattern.indices(haystack.slice(..), &mut matcher, &mut indices) {
                self.results.push(SearchResult {
                    model_index,
                    score,
                    indices,
                });
            }
        }
        self.results
            .sort_by(|left, right| right.score.cmp(&left.score).then_with(|| left.model_index.cmp(&right.model_index)));
    }
}

pub fn render_search_overlay(
    frame: &mut Frame,
    area: Rect,
    palette: Palette,
    models: &[ModelRecord],
    search: &SearchState,
) {
    let overlay = centered_rect(70, 60, area);
    frame.render_widget(Clear, overlay);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(3)])
        .split(overlay);

    let input = Paragraph::new(format!("fuzzy search: {}", search.query))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(palette.border_highlight)),
        )
        .style(base_style(palette));
    frame.render_widget(input, chunks[0]);

    let visible = chunks[1].height.saturating_sub(2) as usize;
    let rows = search
        .results
        .iter()
        .take(visible)
        .enumerate()
        .filter_map(|(index, result)| {
            let model = models.get(result.model_index)?;
            let style = if index == search.selected {
                selected_style(palette)
            } else {
                Style::default().fg(palette.text_primary).bg(palette.bg_panel)
            };
            let text = model.search_text();
            Some(highlighted_line(&text, &result.indices, palette).style(style))
        })
        .collect::<Vec<_>>();

    let panel = Paragraph::new(rows)
        .block(
            Block::default()
                .title(format!("{} matches - Enter detail - Esc close", search.results.len()))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(palette.border)),
        )
        .style(base_style(palette))
        .alignment(Alignment::Left);
    frame.render_widget(panel, chunks[1]);
}

fn highlighted_line(text: &str, indices: &[u32], palette: Palette) -> Line<'static> {
    if indices.is_empty() {
        return Line::from(text.to_string());
    }
    let mut spans = Vec::new();
    for (index, character) in text.chars().enumerate() {
        if indices.contains(&(index as u32)) {
            spans.push(Span::styled(
                character.to_string(),
                Style::default().fg(palette.accent).add_modifier(Modifier::BOLD),
            ));
        } else {
            spans.push(Span::raw(character.to_string()));
        }
    }
    Line::from(spans)
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1]);
    horizontal[1]
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use crate::data::models::load_static_models;

    use super::SearchState;

    #[test]
    fn fuzzy_search_scores_200_models_quickly() {
        let seed = load_static_models().expect("static dataset should parse");
        let mut models = Vec::new();
        while models.len() < 216 {
            models.extend(seed.iter().cloned());
        }
        models.truncate(216);

        let mut search = SearchState::new(&models);
        search.query = "gpt reasoning".to_string();
        let started = Instant::now();
        search.rescore(&models);
        let elapsed = started.elapsed();

        assert!(!search.results.is_empty());
        if cfg!(debug_assertions) {
            assert!(elapsed.as_millis() < 25, "debug search took {elapsed:?}");
        } else {
            assert!(elapsed.as_millis() < 5, "release search took {elapsed:?}");
        }
    }
}
