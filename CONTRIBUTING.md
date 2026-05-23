# Contributing

Thanks for improving `nyx`. Keep changes small, tested, and tied to a real user-facing improvement.

## Development

```sh
cargo test
cargo clippy -- -D warnings
cargo build --release
```

## Data Contributions

Static model data lives in `data/models.json`.

Requirements:

- Match the `ModelRecord` schema in `src/data/models.rs`.
- Use `null` when public data is unknown.
- Do not invent benchmark scores.
- Include benchmark source URLs when adding benchmark entries.
- Prefer canonical provider API IDs.

## Pull Requests

Good pull requests include:

- A focused description of the change.
- Screenshots or terminal output for UI changes.
- Tests for parser, search, cost, or rendering changes.
- A note when a live API cannot be exercised without credentials.

## Scope

Use `ROADMAP.md` for known follow-up work. Avoid expanding a pull request into adjacent cleanup unless it is required for the change.
