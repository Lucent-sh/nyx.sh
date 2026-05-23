# Architecture

`nyx` is split into small Rust modules:

```text
main.rs
  -> config.rs
  -> app.rs
      -> ui/*
      -> data/*
      -> fetch/*
```

## Runtime Model

- The TUI thread handles terminal input and Ratatui rendering.
- A Tokio runtime handles live HTTP fetches.
- Fetch tasks publish merged model lists through a `watch` channel.
- The UI polls the channel between render frames.

## Data Flow

1. Load embedded `data/models.json`.
2. Render the UI immediately.
3. Fetch configured live sources.
4. Cache raw source JSON.
5. Parse untrusted responses.
6. Merge live records into the in-memory model list.
7. Rebuild indexes for views.

## Boundaries

- `src/data/` owns local schemas and cache.
- `src/fetch/` owns source-specific parsing and live merge behavior.
- `src/ui/` owns rendering only.
- `src/app.rs` owns state transitions and keyboard handling.
