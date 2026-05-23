# Data Sources

`nyx` uses a seed dataset plus live sources.

## Static Seed

`data/models.json` is embedded at compile time and is always available. It should contain stable, conservative values and `null` for unknown data.

## Live Sources

| Source | Auth | Use |
|---|---|---|
| Artificial Analysis | `ARTIFICIAL_ANALYSIS_API_KEY` | Benchmarks, pricing, speed metrics |
| OpenRouter | none | Model listing, context, pricing |
| LiteLLM | none | Pricing and context windows |

## Merge Rules

- Match by model `id` first.
- Fall back to provider/name.
- Live pricing overwrites seed pricing.
- New live models are tagged with `live`.
- Benchmark scores are appended only when the benchmark name is not already present.

## Cache

Raw source JSON is cached in `~/.cache/nyx/db` by default. Cache failures fall back to memory and are logged to `~/.cache/nyx/nyx.log`.
