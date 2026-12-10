# {{PROJECT}} agent notes

Product architecture: [`plan.md`](plan.md). Tasks, status, and evidence: [`implementation_ledger.md`](implementation_ledger.md) (the only status source). How the software is structured: [`docs/README.md`](docs/README.md). Install and run: [`README.md`](README.md).

## Agent profile

Ledger
- ID prefixes: {{PREFIXES}}
- verify: `{{VERIFY}}`. Not required: <fill me>

Review
- exclude: <fill me: generated output, vendored deps, lockfiles, local databases>
- trace: <fill me: UI action -> service -> persistence -> returned state>

<!-- end:agent-profile -->

Defaults (paths, vocabulary, docs map, picking) live in the keep-implementation-ledger skill; override above only when this repo differs. Project skills live in [`.agents/skills/`](.agents/skills/). User-level skills (`keep-implementation-ledger`, `code-review`, `figma-ui`) come from the Ledgibly kit. Development policy is `.cursor/rules/*.mdc` (ponytail always; others from `--with`).

Do not commit or push unless the user asks.
