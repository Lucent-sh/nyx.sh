use std::io::{self, Stdout};
use std::path::PathBuf;

use anyhow::{anyhow, Context};
use clap::{Parser, Subcommand};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

mod app;
mod config;
mod data;
mod fetch;
mod ui;
mod utils;

pub type TuiBackend = CrosstermBackend<Stdout>;
type Tui = Terminal<TuiBackend>;
const EXIT_NOT_FOUND: i32 = 1;
const EXIT_NETWORK: i32 = 2;

#[derive(Debug, Parser)]
#[command(name = "nyx", version, about, long_about = None)]
struct Cli {
    #[arg(long, value_name = "PATH")]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    Models {
        #[arg(long)]
        provider: Option<String>,
    },
    Model {
        id: String,
    },
    Cost {
        id: String,
        #[arg(long = "in")]
        input_tokens: u64,
        #[arg(long = "out")]
        output_tokens: u64,
    },
    Search {
        query: String,
    },
    Refresh,
    Version,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Some(Command::Models { provider }) => {
            let models = data::models::load_static_models()?;
            let filtered = models
                .into_iter()
                .filter(|model| {
                    provider
                        .as_deref()
                        .is_none_or(|provider| model.provider.eq_ignore_ascii_case(provider))
                })
                .collect::<Vec<_>>();
            print_json(&filtered)
        }
        Some(Command::Model { id }) => {
            let models = data::models::load_static_models()?;
            let Some(model) = models.into_iter().find(|model| model.id == id) else {
                exit_json(EXIT_NOT_FOUND, "model not found");
            };
            print_json(&model)
        }
        Some(Command::Cost {
            id,
            input_tokens,
            output_tokens,
        }) => {
            let models = data::models::load_static_models()?;
            let Some(model) = models.into_iter().find(|model| model.id == id) else {
                exit_json(EXIT_NOT_FOUND, "model not found");
            };
            let Some(per_request) = cost_per_request(&model, input_tokens, output_tokens) else {
                exit_json(EXIT_NOT_FOUND, "model has no pricing");
            };
            let output = serde_json::json!({
                "id": model.id,
                "model": model.name,
                "provider": model.provider,
                "input_tokens": input_tokens,
                "output_tokens": output_tokens,
                "cost_per_request": per_request,
                "cost_per_1k_requests": per_request * 1000.0
            });
            print_json(&output)
        }
        Some(Command::Search { query }) => {
            let models = data::models::load_static_models()?;
            let search = ui::search::SearchState::new(&models);
            let mut search = search;
            search.query = query;
            search.rescore(&models);
            let results = search
                .results
                .iter()
                .filter_map(|result| models.get(result.model_index))
                .collect::<Vec<_>>();
            print_json(&results)
        }
        Some(Command::Refresh) => {
            let loaded = config::load_config(cli.config.as_deref())?;
            match refresh_sources(&loaded.config) {
                Ok(value) => print_json(&value),
                Err(error) => {
                    eprintln!("{error:#}");
                    std::process::exit(EXIT_NETWORK);
                }
            }
        }
        Some(Command::Version) => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        None => run_tui(cli.config),
    }
}

fn print_json<T: serde::Serialize>(value: &T) -> anyhow::Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn exit_json(code: i32, message: &str) -> ! {
    eprintln!("{}", serde_json::json!({ "error": message }));
    std::process::exit(code);
}

fn cost_per_request(
    model: &data::models::ModelRecord,
    input_tokens: u64,
    output_tokens: u64,
) -> Option<f64> {
    let input = model.input_price_per_1m?;
    let output = model.output_price_per_1m?;
    Some((input_tokens as f64 / 1_000_000.0 * input) + (output_tokens as f64 / 1_000_000.0 * output))
}

fn refresh_sources(config: &config::Config) -> anyhow::Result<serde_json::Value> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("failed to build refresh runtime")?;
    runtime.block_on(refresh_sources_async(config))
}

async fn refresh_sources_async(config: &config::Config) -> anyhow::Result<serde_json::Value> {
    let mut models = data::models::load_static_models()?;
    let cache = data::cache::HttpCache::open(&config.data.cache_dir);
    let client = reqwest::Client::new();
    let mut refreshed = Vec::new();
    let mut errors = Vec::new();

    for source in fetch::sources::configured_sources(&config.data.sources) {
        let mut request = client.get(source.url);
        if source.name == "artificial_analysis" {
            if let Ok(key) = std::env::var("ARTIFICIAL_ANALYSIS_API_KEY") {
                request = request.header("x-api-key", key);
            }
        }
        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                errors.push(serde_json::json!({
                    "source": source.name,
                    "error": error.to_string()
                }));
                continue;
            }
        };
        let status = response.status().as_u16();
        if status >= 400 {
            errors.push(serde_json::json!({
                "source": source.name,
                "status": status,
                "error": "HTTP error"
            }));
            continue;
        }
        let body = response
            .text()
            .await
            .with_context(|| format!("failed to read {}", source.name))?;
        let parsed = (source.parser)(&body).with_context(|| format!("failed to parse {}", source.name))?;
        let count = parsed.len();
        fetch::aggregator::merge_models(&mut models, parsed);
        cache.store(source.name, &body)?;
        refreshed.push(serde_json::json!({
            "source": source.name,
            "status": status,
            "models": count
        }));
    }

    if refreshed.is_empty() {
        return Err(anyhow!("all configured refresh sources failed"));
    }

    Ok(serde_json::json!({
        "refreshed_sources": refreshed,
        "errors": errors,
        "model_count": models.len()
    }))
}

fn run_tui(_config_path: Option<PathBuf>) -> anyhow::Result<()> {
    let loaded = config::load_config(_config_path.as_deref())?;
    if loaded.created {
        println!("Config created at {}", loaded.path.display());
    }
    let mut app = app::AppState::new(loaded.config)?;
    let background_fetch = fetch::aggregator::start_background_fetch(
        app.models.clone(),
        app.data_config().clone(),
    )?;
    app.attach_fetch(background_fetch);
    let mut terminal = init_terminal().context("failed to initialize terminal")?;
    let result = app.run(&mut terminal);
    restore_terminal(&mut terminal).context("failed to restore terminal")?;
    result
}

fn init_terminal() -> anyhow::Result<Tui> {
    enable_raw_mode().context("failed to enable raw mode")?;
    let mut stdout = io::stdout();
    if let Err(error) = execute!(stdout, EnterAlternateScreen) {
        let _restore_result = disable_raw_mode();
        return Err(error).context("failed to enter alternate screen");
    }
    let backend = CrosstermBackend::new(stdout);
    match Terminal::new(backend) {
        Ok(terminal) => Ok(terminal),
        Err(error) => {
            let _restore_result = disable_raw_mode();
            Err(error).context("failed to create terminal")
        }
    }
}

fn restore_terminal(terminal: &mut Tui) -> anyhow::Result<()> {
    disable_raw_mode().context("failed to disable raw mode")?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen).context("failed to leave alternate screen")?;
    terminal.show_cursor().context("failed to show cursor")
}
