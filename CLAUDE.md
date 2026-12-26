# CLAUDE.md

Read `AGENTS.md` first. It is the source of truth for how to work here. This file adds Claude Code specifics only.

## Orientation

- Product: Bellcheck, a Rust CLI for Protocol 28 and 30 Soroban migration checks.
- POC scope: `bellcheck scan` with BELL001, BELL002 and BELL005; text, JSON and SARIF output; fixtures and evidence in this repository. Chain mode and the other rules come after the POC.
- Start every session by reading `ARCHITECTURE_ESSENTIALS.md`. Open `ARCHITECTURE.md` only for the section you need.
- Check `project_structure.md` before creating files.

## Commands

```text
make build        cargo build --workspace
make test         cargo test --workspace
make lint         cargo fmt --check && cargo clippy --all-targets -- -D warnings
make check        lint and test
make demo         offline: scan fixtures for BELL001, BELL002 and BELL005, then print recorded evidence
make demo-live    redeploy fixtures to testnet (needs stellar CLI 30.0.1 and a funded testnet identity)
```

## How to work

- Use plan mode for anything that touches more than one crate or adds a rule. Keep the plan short.
- Prefer small diffs. Do not reformat files you are not changing.
- Run `make check` before saying a task is done, and report the result honestly.
- If a test fails and you cannot fix it quickly, say so. Do not weaken or delete the test.
- Do not run `deploy-fixtures.sh` or any command that spends testnet resources unless asked.
- Never read, write or print secret keys. Use the stellar CLI keystore only.
- When you need a Soroban SDK fact, look at the SDK source or official docs. Do not rely on memory.

## Verification habit

After each rule change, run the rule against its broken and fixed fixture and report which was flagged. After each report-format change, validate SARIF output against the 2.1.0 structure.

## Style reminders

- No em dashes in any written output. No filler.
- Doc comments on public items.
- Mark guesses as guesses.
