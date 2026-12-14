<p align="center">
  <img src="https://raw.githubusercontent.com/FedeMatt/ledgibly/main/brand/ledgibly.png" alt="Ledgibly" width="160" />
</p>

<p align="center">
  <em>A ledger kit for coding agents.</em>
</p>

<p align="center">
  <a href="docs/README.md">Docs</a>
  ·
  <a href="template/">Template</a>
  ·
  <a href="skills/">Skills</a>
  ·
  <a href="modules/">Modules</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/ledgibly"><img src="https://img.shields.io/crates/v/ledgibly.svg?logo=rust" alt="crates.io version" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT license" /></a>
</p>

# Ledgibly

**Ledgibly** aims to keep coding agents more reliable and makes them a better partner to tackle complex projects. The name comes from ledger + legible: one task table (`implementation_ledger.md`) is the only place status is asserted, with evidence and a newest-first UTC log. `plan.md` is the scope. `docs/` is how the system works. The README is install and run. Per-repo facts live in one `AGENTS.md` section so the skills stay generic. Cursor is the default adapter; OpenCode, Codex, Claude Code, and GitHub Copilot use the same hub. Paths: [docs/02-harnesses.md](docs/02-harnesses.md).

# So, what can I do with this software?

* Start a new repo that already has a plan, a ledger, docs, an agent profile, and a checker.
* Give work a stable ID **before** anyone writes code. Plan todos (including harness plan files) become rows first.
* Require evidence for `done`: paths plus commands that passed. Status is not restated in docs or the README.
* Install the same three skills (`keep-implementation-ledger`, `code-review`, `figma-ui`) into every machine you use for this work.

## Motivations

* Status copied into several files drifts. One table does not.
* A row plus a command that passed is easier to trust than a paragraph that says "done".
* Agents read one row and the recent log, not the whole history. That is how they keep track of work so far, spend fewer tokens, and stop reviewing the full codebase to understand what to do.
* The coding assistant becomes then also the product owner of the use case: the ledger is the development diary of the work.
* The next project should start from [`template/`](template/), not from this repository's BP / DOC / QA rows.

# How to use this project?

Default case: Cursor, one ledger, a few skills. Other harnesses use the same hub; see [docs/02-harnesses.md](docs/02-harnesses.md). If you have a coding agent, use it as the interface: the skills say when to add a row; `ledgibly check` says when the table is wrong. Optional modules (`figma`, `source-docs`, `python-uv`, `formatter`, `database-design`, `rtk`) and harness adapters (`claude`, `copilot`) are overlays, not the default.

## Start here

Install without cloning (pick one):

```sh
cargo binstall ledgibly
# cargo install ledgibly
# or download a binary from GitHub Releases
```

Then:

```sh
ledgibly install-skills
```

Copies canonical skills into `~/.agents/skills` (hub). Claude Code does not read the hub; add it with `ledgibly install-skills --claude` (`~/.claude/skills`). After a kit upgrade, re-run `ledgibly install-skills` so copied skills pick up changes.

Then bootstrap a new repo:

```sh
ledgibly init /path/to/new-repo \
  --name MyApp \
  --prefixes "ART FE BE DOC QA" \
  --verify "ledgibly check" \
  --with figma,source-docs,python-uv,formatter,database-design,rtk \
  --harness claude,copilot
```

`--with` and `--harness` are optional. `--with` is workflow modules; `--harness` is adapters (`claude`, `copilot`). For compatibility, harness names are also accepted in `--with`. `ledgibly init` refuses to overwrite existing files. It copies `template/`, overlays modules, and replaces `{{PROJECT}}` / `{{PREFIXES}}` / `{{PREFIX}}` / `{{VERIFY}}` / `{{DATE}}` only in those copied files. Bare init is the Cursor adapter: `.cursor/rules/ponytail.mdc` and `.agents/skills`. `--harness claude` adds `CLAUDE.md` and `.claude/skills` → `.agents/skills`. `--harness copilot` adds `.github/copilot-instructions.md`. Init prints remaining `<fill me>` lines. Seed rows use the first ID prefix (default `ART`).

Fill the Agent profile (verify, review, any module blocks), then start from the first `pending` row.

### From source (kit development)

```sh
git clone https://github.com/FedeMatt/ledgibly.git
cd ledgibly
cargo run -- install-skills
cargo run -- init /path/to/new-repo --name MyApp
```

## Document roles

Four files, four jobs. The ledger is the only status source.

| File | Job | Change when |
|---|---|---|
| `plan.md` | Scope and architecture | Scope or architecture changes, with user agreement |
| `implementation_ledger.md` | Task table + UTC log | Every task start/finish |
| `docs/` | How the system works. Cite task IDs; never restate status | Behavior or structure changes |
| `README.md` | Install and run | Those steps change |

Skills read **only** the `## Agent profile` section of `AGENTS.md` for per-repo facts. Path/vocabulary defaults live in the keep-implementation-ledger skill; the profile overrides only what differs.

| Skill | When |
|---|---|
| `keep-implementation-ledger` | Starting or finishing a task, choosing the next task, recording evidence |
| `code-review` | Auditing a change; driven by the profile `Review` block |
| `figma-ui` | Implementing a named Figma frame; driven by the profile `Figma` block |

Repo-local skills (python-uv, source-docs, database-design) land in the target's `.agents/skills/` when you pass `--with`.

## What a new repo gets

```
AGENTS.md                         Agent profile (Ledger + Review; overrides only)
plan.md                           Product, architecture, policy, out of scope
implementation_ledger.md          Tasks table, environment evidence, milestones, UTC log
README.md                         Install and run
docs/README.md                    Chapter index
docs/01-architecture.md           First chapter
.cursor/rules/ponytail.mdc        Lazy-senior-dev ladder (Cursor adapter)
.agents/skills/                   Project skills (modules add more)
CLAUDE.md                         Claude adapter (`--harness claude`)
.claude/skills -> ../.agents/skills
.github/copilot-instructions.md   Copilot adapter (`--harness copilot`)
```

Numbered docs chapters use `[Index](README.md) · [ledger](...)`. Cite IDs inline. Do **not** keep a `Tasks:` header list or a coverage table; `rg -l '<ID>' docs/` and the checker cover that.

Statuses, cell budgets, and `ledgibly check` errors and warnings: [docs/01-framework.md](docs/01-framework.md).

```sh
ledgibly check
```

## Development of this kit

```sh
cargo test --locked
cargo run -- check
```

Status: [`implementation_ledger.md`](implementation_ledger.md). Scope: [`plan.md`](plan.md).
