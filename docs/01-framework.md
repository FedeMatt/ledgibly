# 01. Framework

[Index](README.md) · [ledger](../implementation_ledger.md)

Ledgibly is a kit distributed as a Rust CLI on crates.io and GitHub Releases (cargo-binstall compatible), not a library product repos import (BP-001, DOC-006, BP-007, BP-036, BP-038). Four files, four jobs:

| File | Job |
|---|---|
| `plan.md` | Scope and architecture |
| `implementation_ledger.md` | Status and evidence (only status source) |
| `docs/` | How the system works; cite IDs inline |
| `README.md` | Install and run |

Per-repo facts live in `AGENTS.md` `## Agent profile`. Skills read only that section. Path, vocabulary, docs-map, and picking defaults live in the keep-implementation-ledger skill; the profile overrides only what differs (BP-037).

`ledgibly init` embeds `template/` into a target, overlays `modules/` when `--with` / `--harness` is passed, replaces placeholders only in copied files, and refuses to overwrite (DOC-001, BP-004, BP-008, BP-037). Seed rows use the first `--prefixes` token (default `ART`). Optional workflow modules: `figma`, `source-docs`, `python-uv`, `formatter`, `database-design`, `rtk`. Harness adapters: `claude`, `copilot` via `--harness` (also accepted in `--with` for compatibility) (BP-006, BP-021, BP-024, BP-037). Cursor is the default adapter: bare init writes `.cursor/rules/ponytail.mdc` and does not symlink `.cursor/skills` (BP-020, BP-030). The kit README is install/run (DOC-001, DOC-002, DOC-003, DOC-004, DOC-018, DOC-020). It states that init copies `template/`, not this repository's ledger (DOC-005), explains the name as ledger + legible (DOC-007), and leads with a claim, capabilities, and `cargo binstall` / `cargo install` then init (DOC-008, DOC-013, DOC-020). Motivations include the agent as product owner of the use case (DOC-009). Harness paths live in [02-harnesses.md](02-harnesses.md) (DOC-017, DOC-018, DOC-019). Architecture: hub-only user skills; Cursor does not get a second home or a `.cursor/skills` symlink (DOC-019). `ledgibly check` checks table shape, IDs, statuses, evidence, dependencies, and log order (QA-001, BP-005, QA-002, BP-036). Targets do not ship a Python checker (DOC-013, BP-036). `ledgibly install-skills` copies the canonical skills into `~/.agents/skills` only; `--claude` adds `~/.claude/skills` (BP-002, BP-009, BP-019, BP-028). CI runs `cargo test --locked` on Linux, macOS, and Windows plus `cargo run -- check` (QA-003, QA-006, QA-009); asserts `cargo package --list` includes `template/.cursor/rules/ponytail.mdc` (QA-005); tag builds upload GitHub Release archives and `cargo publish` to crates.io (BP-038); the release gate compares the `v*` tag to `Cargo.toml` version before build jobs (QA-007). Earlier releases shipped via maturin/PyPI (`uv tool install`) through v0.1.3 (BP-010, BP-011, BP-018, BP-025, BP-034, BP-035); README branding and badge work from that era remains cited (DOC-010, DOC-011, DOC-012, DOC-014, DOC-015, DOC-016). The kit is MIT-licensed; init does not copy `LICENSE` into a target (BP-003).

Ledger rules:

- Stable IDs: `PREFIX-NNN`. Statuses: `pending`, `in_progress`, `blocked`, `done`, `superseded`.
- `done` needs evidence (paths + commands that passed). Never flip `done` back; add a follow-up ID.
- Escape `|` in cells as `\|` (BP-005).
- Cell budgets: description 120, acceptance 200, evidence 300. Narrative goes in the log.
- Log is newest-first UTC. A heading may list several IDs: `(FE-097, FE-098)` (BP-033). Above 100 KB, propose archiving the oldest log entries verbatim.

Checker errors (nonzero exit): column count, duplicate/missing IDs, bad status, `done`/`blocked` without evidence, `superseded` without a replacement ID outside Dependencies, missing dependencies, log not newest-first.

Checker warnings: cell budgets, size over threshold, `done` IDs not cited in `docs/` (word-boundary match), `done` depends on a row that is not `done` (BP-032).
