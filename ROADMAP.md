# Roadmap

This file tracks production work that is not fully implemented yet. The current app builds and runs, but these items should remain visible instead of being implied complete.

## Data Accuracy

- Expand benchmark coverage in `data/models.json`; many models currently use `null` or empty benchmark arrays where reliable public scores were not encoded.
- Add richer Artificial Analysis parsing for the documented `evaluations` object after testing with a real `ARTIFICIAL_ANALYSIS_API_KEY`.
- Add source attribution per live field after merge, not only per benchmark score.
- Add automated validation that seed model IDs match provider API IDs where providers publish canonical IDs.

## Live APIs

- Support authenticated provider-specific APIs beyond Artificial Analysis, OpenRouter, and LiteLLM.
- Add per-source retry/backoff and rate-limit handling.
- Add a manual source health JSON command for scripts.
- Cache normalized parsed records in addition to raw source JSON.

## Terminal UX

- Implement actual clipboard copy for benchmark scores and model IDs.
- Add editable numeric input fields in the Costs calculator instead of step-only `+`/`-` changes.
- Add provider filter clearing from the Models tab.
- Add real multi-select overlay for benchmark models instead of the compact picker.
- Add terminal snapshot tests for every overlay, not only tab render smoke tests.

## Performance

- Measure binary size and RSS in CI.
- Add startup benchmark automation for the first TUI frame, not only `--version`.
- Add parse/merge timing metrics for live refreshes.
- Add a large-dataset virtual scrolling benchmark.

## Packaging

- Replace `your-org/nyx` with the real GitHub repository slug before first public release.
- Add signed release artifacts.
- Add Homebrew, Scoop, and Arch package recipes.
- Add shell completions for Bash, Zsh, Fish, and PowerShell.

## GitHub/Wiki

- Publish `docs/wiki/` into the separate GitHub wiki repository after the remote repo exists.
- Add real screenshots or terminal recordings to the README.
- Add labels and milestones through the GitHub UI or API after the repository is created remotely.

## Testing

- Add parser fixture tests for OpenRouter, LiteLLM, and Artificial Analysis responses.
- Add integration tests for `nyx refresh` using a local HTTP test server.
- Add golden tests for CLI JSON output shape.
- Add end-to-end TUI interaction tests with a pseudo-terminal harness.
