# {{PROJECT}} Implementation Ledger

Living task list. Scope: [plan.md](plan.md). Statuses: `pending`, `in_progress`, `blocked`, `done`, `superseded`. Older log entries and trimmed evidence: [archive](implementation_ledger_archive.md).

## Tasks

| ID | Description | Dependencies | Status | Acceptance condition | Evidence |
|---|---|---|---|---|---|
| {{PREFIX}}-001 | Approve product and architecture baseline | | pending | plan.md and AGENTS.md have no `<fill me>` | |
| {{PREFIX}}-002 | Operational implementation ledger | | done | Ledger has Tasks table, UTC log, and checker passes | implementation_ledger.md; `ledgibly check`; log {{DATE}} |

## Environment evidence

Multi-host or multi-OS notes live here as `### <ID>` subsections, not in the table cell.

## Milestones

| Gate | Tasks |
|---|---|
| 1. Approved plan | {{PREFIX}}-001 |
| 2. Operational ledger | {{PREFIX}}-002 |

## Chronological UTC Log

Newest first. Older entries: [archive](implementation_ledger_archive.md).

### {{DATE}} — Operational ledger bootstrapped ({{PREFIX}}-002)

- Seeded {{PREFIX}}-001 and {{PREFIX}}-002 from Ledgibly `ledgibly init`.
- Checker: `ledgibly check`.
- Next: fill `<fill me>` lines in `AGENTS.md` and `plan.md`, then add product rows.
