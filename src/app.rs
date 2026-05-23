use std::time::{Duration, Instant};

use anyhow::Context;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::widgets::Paragraph;
use ratatui::Terminal;

use crate::data::models::{load_static_models, ModelRecord};
use crate::config::{Config, DataConfig};
use crate::ui::benchmarks::{
    default_benchmark_models, render_benchmark_matrix, selected_score, BenchmarkMatrixView,
};
use crate::data::benchmarks::BENCHMARKS;
use crate::ui::compare::{default_compare_models, render_compare};
use crate::ui::layout::{render_shell, TAB_TITLES};
use crate::ui::model_detail::render_model_detail;
use crate::ui::models_list::{render_models_list, sorted_indices, ModelsListView, SortColumn};
use crate::ui::costs::{
    price_sorted_indices, render_calculator, render_price_table, CalculatorField, CalculatorInput,
    CostsSubView,
};
use crate::ui::providers::{provider_summaries, render_providers, ProviderSummary};
use crate::ui::search::{render_search_overlay, SearchState};
use crate::ui::theme::{base_style, palette, ThemeName};
use crate::ui::updates::render_updates;
use crate::ui::help::render_help;
use crate::fetch::aggregator::BackgroundFetch;
use crate::TuiBackend;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Models,
    Benchmarks,
    Costs,
    Compare,
    Providers,
    Updates,
}

impl ActiveTab {
    pub fn index(self) -> usize {
        match self {
            Self::Models => 0,
            Self::Benchmarks => 1,
            Self::Costs => 2,
            Self::Compare => 3,
            Self::Providers => 4,
            Self::Updates => 5,
        }
    }

    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Benchmarks,
            2 => Self::Costs,
            3 => Self::Compare,
            4 => Self::Providers,
            5 => Self::Updates,
            _ => Self::Models,
        }
    }

    pub fn next(self) -> Self {
        Self::from_index((self.index() + 1) % TAB_TITLES.len())
    }

    pub fn previous(self) -> Self {
        Self::from_index((self.index() + TAB_TITLES.len() - 1) % TAB_TITLES.len())
    }
}

pub struct AppState {
    pub active_tab: ActiveTab,
    pub running: bool,
    pub last_tick: Instant,
    pub models: Vec<ModelRecord>,
    pub sorted_model_indices: Vec<usize>,
    pub selected_model: usize,
    pub model_scroll: usize,
    pub model_sort: SortColumn,
    pub model_sort_reverse: bool,
    pub detail_open: bool,
    pub search_open: bool,
    pub search: SearchState,
    pub price_indices: Vec<usize>,
    pub cost_selected: usize,
    pub cost_scroll: usize,
    pub costs_view: CostsSubView,
    pub calculator_field: CalculatorField,
    pub calculator_input_tokens: u64,
    pub calculator_output_tokens: u64,
    pub calculator_requests_per_day: u64,
    pub pinned_cost_models: Vec<usize>,
    pub search_mode: SearchMode,
    pub benchmark_models: Vec<usize>,
    pub benchmark_row: usize,
    pub benchmark_col: usize,
    pub benchmark_picker_index: usize,
    pub copied_benchmark_score: Option<String>,
    pub compare_models: Vec<usize>,
    pub compare_picker_index: usize,
    pub providers: Vec<ProviderSummary>,
    pub selected_provider: usize,
    pub provider_filter: Option<String>,
    pub theme_name: ThemeName,
    pub data_config: DataConfig,
    pub fetch: Option<BackgroundFetch>,
    pub last_data_refresh: Option<chrono::DateTime<chrono::Utc>>,
    pub help_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    Detail,
    CostSelect,
}

impl AppState {
    pub fn new(config: Config) -> anyhow::Result<Self> {
        let models = load_static_models().context("failed to load static model dataset")?;
        let model_sort = SortColumn::Provider;
        let sorted_model_indices = sorted_indices(&models, model_sort, false);
        let price_indices = price_sorted_indices(&models);
        let mut benchmark_models = default_benchmark_models(&models);
        if benchmark_models.is_empty() {
            benchmark_models = (0..models.len().min(8)).collect();
        }
        let compare_models = default_compare_models(&models);
        let providers = provider_summaries(&models);
        let search = SearchState::new(&models);
        let active_tab = ActiveTab::from_index(config.display.default_tab.saturating_sub(1).min(5));
        let theme_name = ThemeName::parse(&config.display.theme);
        Ok(Self {
            active_tab,
            running: true,
            last_tick: Instant::now(),
            models,
            sorted_model_indices,
            selected_model: 0,
            model_scroll: 0,
            model_sort,
            model_sort_reverse: false,
            detail_open: false,
            search_open: false,
            search,
            price_indices,
            cost_selected: 0,
            cost_scroll: 0,
            costs_view: CostsSubView::PriceTable,
            calculator_field: CalculatorField::InputTokens,
            calculator_input_tokens: config.calculator.default_input_tokens,
            calculator_output_tokens: config.calculator.default_output_tokens,
            calculator_requests_per_day: config.calculator.default_requests_per_day,
            pinned_cost_models: Vec::new(),
            search_mode: SearchMode::Detail,
            benchmark_models,
            benchmark_row: 0,
            benchmark_col: 0,
            benchmark_picker_index: 0,
            copied_benchmark_score: None,
            compare_models,
            compare_picker_index: 0,
            providers,
            selected_provider: 0,
            provider_filter: None,
            theme_name,
            data_config: config.data,
            fetch: None,
            last_data_refresh: None,
            help_open: false,
        })
    }

    pub fn run(&mut self, terminal: &mut Terminal<TuiBackend>) -> anyhow::Result<()> {
        while self.running {
            self.apply_fetch_updates();
            terminal.draw(|frame| self.render(frame)).context("failed to draw frame")?;
            self.handle_events().context("failed to handle terminal event")?;
        }
        Ok(())
    }

    pub fn data_config(&self) -> &DataConfig {
        &self.data_config
    }

    pub fn attach_fetch(&mut self, fetch: BackgroundFetch) {
        self.fetch = Some(fetch);
    }

    fn apply_fetch_updates(&mut self) {
        let Some(fetch) = &mut self.fetch else {
            return;
        };
        let Ok(true) = fetch.receiver.has_changed() else {
            return;
        };
        self.models = fetch.receiver.borrow_and_update().clone();
        self.last_data_refresh = Some(chrono::Utc::now());
        self.rebuild_all_indexes_after_data_change();
    }

    fn handle_events(&mut self) -> anyhow::Result<()> {
        if event::poll(Duration::from_millis(16)).context("failed to poll terminal events")? {
            match event::read().context("failed to read terminal event")? {
                Event::Key(key) if key.kind == KeyEventKind::Press => self.handle_key(key),
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
        self.last_tick = Instant::now();
        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if self.help_open {
            if matches!(key.code, KeyCode::Esc | KeyCode::Char('?')) {
                self.help_open = false;
            }
            return;
        }

        if self.search_open {
            self.handle_search_key(key);
            return;
        }

        if self.detail_open {
            if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
                self.detail_open = false;
            }
            return;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,
            KeyCode::Char('?') => self.help_open = true,
            KeyCode::Right if self.active_tab == ActiveTab::Benchmarks => self.select_next_benchmark_col(),
            KeyCode::Left if self.active_tab == ActiveTab::Benchmarks => self.select_previous_benchmark_col(),
            KeyCode::Right | KeyCode::Char(']') if self.active_tab == ActiveTab::Costs && self.costs_view == CostsSubView::Calculator => {
                self.calculator_field = self.calculator_field.next();
            }
            KeyCode::Left | KeyCode::Char('[') if self.active_tab == ActiveTab::Costs && self.costs_view == CostsSubView::Calculator => {
                self.calculator_field = self.calculator_field.previous();
            }
            KeyCode::Left => self.active_tab = self.active_tab.previous(),
            KeyCode::Right => self.active_tab = self.active_tab.next(),
            KeyCode::Char('1') => self.active_tab = ActiveTab::Models,
            KeyCode::Char('2') => self.active_tab = ActiveTab::Benchmarks,
            KeyCode::Char('3') => self.active_tab = ActiveTab::Costs,
            KeyCode::Char('4') => self.active_tab = ActiveTab::Compare,
            KeyCode::Char('5') => self.active_tab = ActiveTab::Providers,
            KeyCode::Char('6') => self.active_tab = ActiveTab::Updates,
            KeyCode::Tab if self.active_tab == ActiveTab::Costs => self.costs_view = self.costs_view.toggle(),
            KeyCode::Down | KeyCode::Char('j') if self.active_tab == ActiveTab::Benchmarks => self.select_next_benchmark_row(),
            KeyCode::Up | KeyCode::Char('k') if self.active_tab == ActiveTab::Benchmarks => self.select_previous_benchmark_row(),
            KeyCode::Char(']') if self.active_tab == ActiveTab::Benchmarks => self.select_next_benchmark_picker(),
            KeyCode::Char('[') if self.active_tab == ActiveTab::Benchmarks => self.select_previous_benchmark_picker(),
            KeyCode::Char('a') if self.active_tab == ActiveTab::Benchmarks => self.toggle_benchmark_model(),
            KeyCode::Char(']') if self.active_tab == ActiveTab::Compare => self.select_next_compare_picker(),
            KeyCode::Char('[') if self.active_tab == ActiveTab::Compare => self.select_previous_compare_picker(),
            KeyCode::Char('a') if self.active_tab == ActiveTab::Compare => self.toggle_compare_model(),
            KeyCode::Down | KeyCode::Char('j') if self.active_tab == ActiveTab::Providers => self.select_next_provider(),
            KeyCode::Up | KeyCode::Char('k') if self.active_tab == ActiveTab::Providers => self.select_previous_provider(),
            KeyCode::Enter if self.active_tab == ActiveTab::Providers => self.apply_provider_filter(),
            KeyCode::Char('c') if self.active_tab == ActiveTab::Benchmarks => {
                self.copied_benchmark_score = selected_score(
                    &self.models,
                    &self.benchmark_models,
                    self.benchmark_row,
                    self.benchmark_col,
                );
            }
            KeyCode::Down | KeyCode::Char('j') if self.active_tab == ActiveTab::Models => self.select_next_model(),
            KeyCode::Up | KeyCode::Char('k') if self.active_tab == ActiveTab::Models => self.select_previous_model(),
            KeyCode::Char('s') if self.active_tab == ActiveTab::Models => self.cycle_model_sort(),
            KeyCode::Char('r') if self.active_tab == ActiveTab::Models => self.reverse_model_sort(),
            KeyCode::Enter if self.active_tab == ActiveTab::Models => self.detail_open = !self.sorted_model_indices.is_empty(),
            KeyCode::Down | KeyCode::Char('j') if self.active_tab == ActiveTab::Costs => self.select_next_cost(),
            KeyCode::Up | KeyCode::Char('k') if self.active_tab == ActiveTab::Costs => self.select_previous_cost(),
            KeyCode::Char('+') | KeyCode::Char('=') if self.active_tab == ActiveTab::Costs && self.costs_view == CostsSubView::Calculator => {
                self.adjust_calculator(true);
            }
            KeyCode::Char('-') if self.active_tab == ActiveTab::Costs && self.costs_view == CostsSubView::Calculator => {
                self.adjust_calculator(false);
            }
            KeyCode::Char('a') if self.active_tab == ActiveTab::Costs && self.costs_view == CostsSubView::Calculator => {
                self.toggle_pin_selected_cost_model();
            }
            KeyCode::Char('f') => {
                self.search = SearchState::new(&self.models);
                self.search_mode = if self.active_tab == ActiveTab::Costs && self.costs_view == CostsSubView::Calculator {
                    SearchMode::CostSelect
                } else {
                    SearchMode::Detail
                };
                self.search_open = true;
            }
            _ => {}
        }
    }

    fn handle_search_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.search_open = false,
            KeyCode::Enter => {
                if let Some(model_index) = self.search.selected_model_index() {
                    match self.search_mode {
                        SearchMode::Detail => {
                            self.selected_model = self
                                .sorted_model_indices
                                .iter()
                                .position(|index| *index == model_index)
                                .unwrap_or(0);
                            self.keep_model_selection_visible();
                            self.detail_open = true;
                        }
                        SearchMode::CostSelect => {
                            self.cost_selected = self
                                .price_indices
                                .iter()
                                .position(|index| *index == model_index)
                                .unwrap_or(0);
                            self.keep_cost_selection_visible();
                        }
                    }
                    self.search_open = false;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => self.search.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.search.select_previous(),
            KeyCode::Backspace => self.search.backspace(&self.models),
            KeyCode::Char(value) => self.search.append(value, &self.models),
            _ => {}
        }
    }

    fn select_next_model(&mut self) {
        if self.sorted_model_indices.is_empty() {
            return;
        }
        self.selected_model = (self.selected_model + 1).min(self.sorted_model_indices.len() - 1);
        self.keep_model_selection_visible();
    }

    fn select_previous_model(&mut self) {
        self.selected_model = self.selected_model.saturating_sub(1);
        self.keep_model_selection_visible();
    }

    fn cycle_model_sort(&mut self) {
        self.model_sort = self.model_sort.next();
        self.rebuild_model_indices();
        self.selected_model = self.selected_model.min(self.sorted_model_indices.len().saturating_sub(1));
        self.keep_model_selection_visible();
    }

    fn reverse_model_sort(&mut self) {
        self.model_sort_reverse = !self.model_sort_reverse;
        self.rebuild_model_indices();
        self.selected_model = self.selected_model.min(self.sorted_model_indices.len().saturating_sub(1));
        self.keep_model_selection_visible();
    }

    fn rebuild_model_indices(&mut self) {
        self.sorted_model_indices = sorted_indices(&self.models, self.model_sort, self.model_sort_reverse);
        if let Some(provider) = &self.provider_filter {
            self.sorted_model_indices
                .retain(|index| self.models.get(*index).is_some_and(|model| &model.provider == provider));
        }
    }

    fn rebuild_all_indexes_after_data_change(&mut self) {
        self.rebuild_model_indices();
        self.price_indices = price_sorted_indices(&self.models);
        self.providers = provider_summaries(&self.models);
        self.search = SearchState::new(&self.models);
        self.selected_model = self.selected_model.min(self.sorted_model_indices.len().saturating_sub(1));
        self.cost_selected = self.cost_selected.min(self.price_indices.len().saturating_sub(1));
        self.compare_picker_index = self.compare_picker_index.min(self.models.len().saturating_sub(1));
        self.benchmark_picker_index = self.benchmark_picker_index.min(self.models.len().saturating_sub(1));
    }

    fn keep_model_selection_visible(&mut self) {
        if self.selected_model < self.model_scroll {
            self.model_scroll = self.selected_model;
        }
        let visible_rows = 20usize;
        if self.selected_model >= self.model_scroll + visible_rows {
            self.model_scroll = self.selected_model.saturating_sub(visible_rows - 1);
        }
    }

    fn select_next_cost(&mut self) {
        if self.price_indices.is_empty() {
            return;
        }
        self.cost_selected = (self.cost_selected + 1).min(self.price_indices.len() - 1);
        self.keep_cost_selection_visible();
    }

    fn select_previous_cost(&mut self) {
        self.cost_selected = self.cost_selected.saturating_sub(1);
        self.keep_cost_selection_visible();
    }

    fn keep_cost_selection_visible(&mut self) {
        if self.cost_selected < self.cost_scroll {
            self.cost_scroll = self.cost_selected;
        }
        let visible_rows = 20usize;
        if self.cost_selected >= self.cost_scroll + visible_rows {
            self.cost_scroll = self.cost_selected.saturating_sub(visible_rows - 1);
        }
    }

    fn adjust_calculator(&mut self, increase: bool) {
        let step = match self.calculator_field {
            CalculatorField::InputTokens | CalculatorField::OutputTokens => 500,
            CalculatorField::RequestsPerDay => 100,
        };
        let value = match self.calculator_field {
            CalculatorField::InputTokens => &mut self.calculator_input_tokens,
            CalculatorField::OutputTokens => &mut self.calculator_output_tokens,
            CalculatorField::RequestsPerDay => &mut self.calculator_requests_per_day,
        };
        if increase {
            *value = value.saturating_add(step);
        } else {
            *value = value.saturating_sub(step).max(1);
        }
    }

    fn toggle_pin_selected_cost_model(&mut self) {
        let Some(model_index) = self.selected_cost_model_index() else {
            return;
        };
        if let Some(position) = self.pinned_cost_models.iter().position(|index| *index == model_index) {
            self.pinned_cost_models.remove(position);
        } else if self.pinned_cost_models.len() < 4 {
            self.pinned_cost_models.push(model_index);
        }
    }

    fn select_next_benchmark_row(&mut self) {
        self.benchmark_row = (self.benchmark_row + 1).min(BENCHMARKS.len().saturating_sub(1));
    }

    fn select_previous_benchmark_row(&mut self) {
        self.benchmark_row = self.benchmark_row.saturating_sub(1);
    }

    fn select_next_benchmark_col(&mut self) {
        if !self.benchmark_models.is_empty() {
            self.benchmark_col = (self.benchmark_col + 1).min(self.benchmark_models.len() - 1);
        }
    }

    fn select_previous_benchmark_col(&mut self) {
        self.benchmark_col = self.benchmark_col.saturating_sub(1);
    }

    fn select_next_benchmark_picker(&mut self) {
        if !self.models.is_empty() {
            self.benchmark_picker_index = (self.benchmark_picker_index + 1).min(self.models.len() - 1);
        }
    }

    fn select_previous_benchmark_picker(&mut self) {
        self.benchmark_picker_index = self.benchmark_picker_index.saturating_sub(1);
    }

    fn toggle_benchmark_model(&mut self) {
        if let Some(position) = self
            .benchmark_models
            .iter()
            .position(|index| *index == self.benchmark_picker_index)
        {
            self.benchmark_models.remove(position);
            self.benchmark_col = self.benchmark_col.min(self.benchmark_models.len().saturating_sub(1));
        } else if self.benchmark_models.len() < 8 {
            self.benchmark_models.push(self.benchmark_picker_index);
        }
    }

    fn select_next_compare_picker(&mut self) {
        if !self.models.is_empty() {
            self.compare_picker_index = (self.compare_picker_index + 1).min(self.models.len() - 1);
        }
    }

    fn select_previous_compare_picker(&mut self) {
        self.compare_picker_index = self.compare_picker_index.saturating_sub(1);
    }

    fn toggle_compare_model(&mut self) {
        if let Some(position) = self
            .compare_models
            .iter()
            .position(|index| *index == self.compare_picker_index)
        {
            if self.compare_models.len() > 2 {
                self.compare_models.remove(position);
            }
        } else if self.compare_models.len() < 4 {
            self.compare_models.push(self.compare_picker_index);
        }
    }

    fn select_next_provider(&mut self) {
        if !self.providers.is_empty() {
            self.selected_provider = (self.selected_provider + 1).min(self.providers.len() - 1);
        }
    }

    fn select_previous_provider(&mut self) {
        self.selected_provider = self.selected_provider.saturating_sub(1);
    }

    fn apply_provider_filter(&mut self) {
        self.provider_filter = self.providers.get(self.selected_provider).map(|provider| provider.name.clone());
        self.rebuild_model_indices();
        self.selected_model = 0;
        self.model_scroll = 0;
        self.active_tab = ActiveTab::Models;
    }

    fn render(&self, frame: &mut ratatui::Frame) {
        let theme = palette(self.theme_name);
        if frame.area().width < 80 || frame.area().height < 24 {
            frame.render_widget(
                Paragraph::new("Terminal too small. Please resize to at least 80x24.")
                    .centered()
                    .style(base_style(theme)),
                frame.area(),
            );
            return;
        }

        let title = TAB_TITLES[self.active_tab.index()];
        let body = render_shell(
            frame,
            theme,
            self.active_tab.index(),
            "left/right tabs   1-6 tabs   q quit",
            title,
        );
        match self.active_tab {
            ActiveTab::Models => render_models_list(
                frame,
                body,
                theme,
                ModelsListView {
                    models: &self.models,
                    indices: &self.sorted_model_indices,
                    selected: self.selected_model,
                    scroll: self.model_scroll,
                    sort_column: self.model_sort,
                    reverse: self.model_sort_reverse,
                },
            ),
            ActiveTab::Benchmarks => render_benchmark_matrix(
                frame,
                body,
                theme,
                BenchmarkMatrixView {
                    models: &self.models,
                    selected_models: &self.benchmark_models,
                    selected_row: self.benchmark_row,
                    selected_col: self.benchmark_col,
                    picker_index: self.benchmark_picker_index,
                    copied_score: self.copied_benchmark_score.as_deref(),
                },
            ),
            ActiveTab::Costs => match self.costs_view {
                CostsSubView::PriceTable => render_price_table(
                    frame,
                    body,
                    theme,
                    &self.models,
                    &self.price_indices,
                    self.cost_selected,
                    self.cost_scroll,
                ),
                CostsSubView::Calculator => render_calculator(
                    frame,
                    body,
                    theme,
                    &self.models,
                    self.selected_cost_model_index(),
                    &self.pinned_cost_models,
                    CalculatorInput {
                        input_tokens: self.calculator_input_tokens,
                        output_tokens: self.calculator_output_tokens,
                        requests_per_day: self.calculator_requests_per_day,
                        active_field: self.calculator_field,
                    },
                ),
            },
            ActiveTab::Compare => render_compare(
                frame,
                body,
                theme,
                &self.models,
                &self.compare_models,
                self.compare_picker_index,
            ),
            ActiveTab::Providers => render_providers(
                frame,
                body,
                theme,
                &self.providers,
                self.selected_provider,
            ),
            ActiveTab::Updates => {
                let (sources, release) = self.fetch_snapshot();
                render_updates(
                    frame,
                    body,
                    theme,
                    self.last_data_refresh,
                    &sources,
                    release.as_ref(),
                );
            }
        }

        if self.detail_open {
            if let Some(model) = self.selected_model_record() {
                render_model_detail(frame, frame.area(), theme, model);
            }
        }

        if self.search_open {
            render_search_overlay(frame, frame.area(), theme, &self.models, &self.search);
        }

        if self.help_open {
            render_help(frame, frame.area(), theme);
        }
    }

    fn selected_model_record(&self) -> Option<&ModelRecord> {
        let index = self.sorted_model_indices.get(self.selected_model)?;
        self.models.get(*index)
    }

    fn selected_cost_model_index(&self) -> Option<usize> {
        self.price_indices.get(self.cost_selected).copied()
    }

    fn fetch_snapshot(
        &self,
    ) -> (
        Vec<crate::fetch::aggregator::SourceHealth>,
        Option<crate::fetch::aggregator::ReleaseHealth>,
    ) {
        let Some(fetch) = &self.fetch else {
            return (Vec::new(), None);
        };
        let sources = fetch.health.lock().map_or_else(|_| Vec::new(), |health| health.clone());
        let release = fetch.release.lock().ok().map(|release| release.clone());
        (sources, release)
    }
}

#[cfg(test)]
mod tests {
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use crate::config::Config;

    use super::{ActiveTab, AppState};

    #[test]
    fn all_tabs_render_without_panicking() {
        let mut app = AppState::new(Config::default()).expect("app should initialize");
        for tab in [
            ActiveTab::Models,
            ActiveTab::Benchmarks,
            ActiveTab::Costs,
            ActiveTab::Compare,
            ActiveTab::Providers,
            ActiveTab::Updates,
        ] {
            app.active_tab = tab;
            let backend = TestBackend::new(120, 40);
            let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
            terminal.draw(|frame| app.render(frame)).expect("tab should render");
        }
    }

    #[test]
    fn small_terminal_render_path_does_not_panic() {
        let app = AppState::new(Config::default()).expect("app should initialize");
        let backend = TestBackend::new(40, 20);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        terminal.draw(|frame| app.render(frame)).expect("small terminal should render");
    }
}
