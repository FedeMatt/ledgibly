# Ledgibly agent notes

Product architecture: [`plan.md`](plan.md). Tasks, status, and evidence: [`implementation_ledger.md`](implementation_ledger.md) (the only status source). How the software is structured: [`docs/README.md`](docs/README.md). Install and run: [`README.md`](README.md).

## Agent profile

Ledger
- ID prefixes: BP DOC QA
- verify: `cargo test --locked`; `cargo run -- check`. Not required: none

Review
- exclude: `.git/`, `target/`, backups under `~/.ledgibly/backups/`, generated temp dirs from `tests/cli.rs`
- trace: `ledgibly init` embeds `template/` + `modules/` → placeholders → `.agents/skills` (optional `.claude/skills` link) → `ledgibly check` reads the ledger
- extra priorities: no overwrite; skills stay generic (per-repo facts only in Agent profile)

<!-- end:agent-profile -->

Canonical skills live in [`skills/`](skills/). Install with `ledgibly install-skills` (or `cargo run -- install-skills` from this repo).

Do not commit or push unless the user asks.
