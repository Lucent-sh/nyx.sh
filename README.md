# nyx

<p align="center">
  <strong>A terminal command center for live AI model discovery, pricing, benchmarks, and comparison.</strong>
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-7c3cff"></a>
  <a href="https://github.com/your-org/nyx/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/badge/ci-ready-00c8dc"></a>
  <a href="https://github.com/your-org/nyx/releases"><img alt="Release" src="https://img.shields.io/badge/release-tagged-32dc78"></a>
  <img alt="Rust" src="https://img.shields.io/badge/rust-stable-f5a623">
  <img alt="TUI" src="https://img.shields.io/badge/tui-ratatui-783cf0">
</p>

`nyx` is a fast Rust CLI and terminal UI for answering the questions AI builders ask every day:

- Which model is cheapest for this workload?
- Which model has the largest context window?
- Which providers have open-weight options?
- What changed in live model listings since the last refresh?
- How do benchmark, pricing, modality, and capability tradeoffs compare side by side?

The app starts immediately from an embedded seed dataset, then refreshes live model data from configured APIs in the background.

## Preview

```text
╭────────────────────────────────────────────────────────────────────────────────────────────╮
│ nyx v0.1.0                              Models                         2026-05-23 UTC     │
╰────────────────────────────────────────────────────────────────────────────────────────────╯
╭────────────────────────────────────────────────────────────────────────────────────────────╮
│ [1] Models   [2] Benchmarks   [3] Costs   [4] Compare   [5] Providers   [6] Updates       │
╰────────────────────────────────────────────────────────────────────────────────────────────╯
╭─ Models - sorted by provider (asc) ────────────────────────────────────────────────────────╮
│ Provider       Model Name                 Context          In $/1M  Out $/1M  Released     │
│ OpenAI         GPT-4.1                    ███████ 1.0M     2.000    8.000     2025-04-14   │
│ Anthropic      Claude Sonnet 4            ██░░░░░ 200K     3.000    15.000    2025-05-14   │
│ Google         Gemini 2.5 Pro             ███████ 1.0M     1.250    10.000    2025-03-25   │
│ Meta           Llama 4 Scout              ███████ 10.0M    ---      ---       2025-04-05   │
│ DeepSeek       DeepSeek-R1                ░░░░░░░ 64K      0.550    2.190     2025-01-20   │
╰────────────────────────────────────────────────────────────────────────────────────────────╯
 j/k scroll   Enter detail   f search   s sort   r reverse   1-6 tabs   ? help   q quit
```

## Install

Install the latest release:

```sh
curl -fsSL https://raw.githubusercontent.com/your-org/nyx/main/install.sh | sh
```

Build from source:

```sh
git clone https://github.com/your-org/nyx
cd nyx
cargo build --release
cp target/release/nyx ~/.local/bin/nyx
```

## Usage

Launch the full TUI:

```sh
nyx
```

Machine-readable commands:

```sh
nyx models
nyx models --provider OpenAI
nyx model claude-sonnet-4-20250514
nyx cost claude-sonnet-4-20250514 --in 1000 --out 500
nyx search "cheap reasoning"
nyx refresh
nyx version
nyx --config ./config.toml
```

All non-TUI commands emit JSON.

## Keyboard

| Key | Action |
|---|---|
| `1`-`6` | Switch tabs |
| `Left` / `Right` | Move across tabs or benchmark cells |
| `j` / `k` | Move selection |
| `Enter` | Open model detail or apply selected provider |
| `f` | Open fuzzy search |
| `s` | Cycle Models sort column |
| `r` | Reverse Models sort |
| `Tab` | Toggle Costs price table/calculator |
| `+` / `-` | Adjust calculator values |
| `a` | Pin or toggle model in Compare/Costs/Benchmarks |
| `?` | Help overlay |
| `q` / `Esc` | Close overlay or quit |

## Data Sources

`nyx` starts from `data/models.json`, then refreshes live data through:

| Source | URL | Notes |
|---|---|---|
| Artificial Analysis | `https://artificialanalysis.ai/api/v2/data/llms/models` | Requires `ARTIFICIAL_ANALYSIS_API_KEY` for live access |
| OpenRouter | `https://openrouter.ai/api/v1/models` | Public model list |
| LiteLLM | `https://raw.githubusercontent.com/BerriAI/litellm/main/model_prices_and_context_window.json` | Public pricing/context registry |

Live pricing overwrites seed pricing when a model matches by `id` or provider/name.

## Configuration

On first TUI run, `nyx` creates:

```text
~/.config/nyx/config.toml
```

Default config:

```toml
[display]
theme = "dark"
date_format = "%Y-%m-%d"
show_open_weights = true
default_tab = 1
compact_mode = false

[data]
refresh_interval_seconds = 3600
sources = ["artificial_analysis", "openrouter", "litellm"]
cache_dir = ""

[calculator]
default_input_tokens = 1000
default_output_tokens = 500
default_requests_per_day = 1000
```

Available themes: `dark`, `light`, `nord`, `gruvbox`.

## Repository Guide

| File | Purpose |
|---|---|
| `src/app.rs` | App state and event loop |
| `src/ui/` | Ratatui views and overlays |
| `src/data/` | model schema, cache, provider and benchmark metadata |
| `src/fetch/` | live source parsers, fetch tasks, merge logic |
| `data/models.json` | embedded seed/fallback dataset |
| `ROADMAP.md` | known gaps and planned production hardening |
| `docs/wiki/` | wiki-ready documentation pages |

## Contributing

Add a static model by editing `data/models.json` to match the `ModelRecord` schema in `src/data/models.rs`.

Rules for data changes:

- Prefer live source data where available.
- Use `null` for genuinely unknown public values.
- Do not guess benchmark scores.
- Include source URLs in benchmark entries.

Before opening a pull request:

```sh
cargo test
cargo clippy -- -D warnings
cargo build --release
```

## Current Status

The CLI builds, tests, lints, renders all six tabs in tests, and verifies live refresh through OpenRouter and LiteLLM. Artificial Analysis support is wired to the current API endpoint and requires an API key.

See [ROADMAP.md](ROADMAP.md) for everything intentionally tracked beyond the current implementation.

## License

MIT. See [LICENSE](LICENSE).
