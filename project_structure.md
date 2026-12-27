# Project structure

## The organization: three repositories

| Repository | Role | POC status |
|---|---|---|
| `bellcheck` | The CLI, its fixtures, scripts and recorded evidence. A judge who clones this repository can run the whole demo offline. | Active, source of truth |
| `bellcheck-fixtures` | Standalone copy of the fixture contracts, the deploy script and `docs/EVIDENCE.md`, for readers who want the "runs on Stellar" proof without the tool. | Mirror of files in `bellcheck` |
| `bellcheck-action` | Reusable GitHub Action that runs Bellcheck in CI and uploads SARIF. | Planned, post-POC. README only. |

No repository depends on another at run time. `make demo` in `bellcheck` works with no network and no second clone. When a fixture or the evidence changes, `bellcheck` changes first, then `bellcheck-fixtures` is updated to the same content.

## bellcheck

```text
bellcheck/
├── README.md                    What it does, who it is for, how to run, status, limits, provenance
├── LICENSE                      Apache-2.0
├── AGENTS.md                    Rules for any coding agent
├── CLAUDE.md                    Claude Code specifics (points to AGENTS.md)
├── PRD.md                       What and why, frozen POC scope, verified version facts
├── ARCHITECTURE.md              Full design
├── ARCHITECTURE_ESSENTIALS.md   One-page decisions
├── project_structure.md         This file
├── Cargo.toml                   Workspace manifest
├── Cargo.lock
├── rust-toolchain.toml          Pinned toolchain
├── Makefile                     build, test, lint, check, demo, demo-live
├── .gitignore
├── .github/
│   └── workflows/
│       ├── ci.yml               fmt, clippy -D warnings, test
│       └── action-on-fixtures.yml  runs bellcheck-action@v1 on fixtures/
├── crates/
│   ├── bellcheck-core/
│   │   ├── Cargo.toml
│   │   ├── testdata/
│   │   │   └── bell005/         Cargo.lock samples for the version rule tests
│   │   │       ├── one_major/Cargo.lock
│   │   │       └── two_majors/Cargo.lock
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── model.rs         Finding, ScanReport, RuleMeta, Severity, Confidence
│   │       ├── project.rs       Workspace and file loading, Cargo.lock reading
│   │       ├── scan.rs          Scan engine: runs rules, sorts findings, builds the report
│   │       ├── syn_util.rs      Shared AST helpers
│   │       └── rules/
│   │           ├── mod.rs       Rule traits and registry
│   │           ├── bell001_muxed_storage_key.rs
│   │           ├── bell002_plain_address_destination.rs
│   │           ├── bell002c_chain_plain_address_destination.rs
│   │           ├── bell003_muxed_id_assumes_account.rs
│   │           ├── bell004_custom_account_external_ref.rs
│   │           └── bell005_sdk_cli_mismatch.rs
│   ├── bellcheck-chain/          RPC and local Wasm spec reading (BELL002C)
│   │   ├── Cargo.toml
│   │   └── src/lib.rs
│   ├── bellcheck-report/
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── text.rs
│   │   │   ├── json.rs
│   │   │   └── sarif.rs
│   │   └── tests/
│   │       ├── reports.rs       Snapshot tests for text, JSON and SARIF
│   │       └── snapshots/       insta golden files
│   └── bellcheck-cli/
│       ├── Cargo.toml
│       ├── src/
│       │   └── main.rs          Arguments, stellar-cli detection, exit codes
│       └── tests/
│           └── cli.rs           assert_cmd tests
├── fixtures/                    Separate Cargo workspace (soroban-sdk 30)
│   ├── README.md
│   ├── Cargo.toml
│   └── contracts/
│       ├── bell001_broken/
│       ├── bell001_fixed/
│       ├── bell002_broken/
│       ├── bell002_fixed/
│       └── external_ref_owner/   CAP-85 external executable reference owner
├── scripts/
│   ├── demo.sh                  Offline one-repo demo
│   └── deploy-fixtures.sh       Deploy to testnet, print IDs and hashes
└── docs/
    ├── EVIDENCE.md              Real testnet contract IDs and tx hashes only
    ├── LIMITS.md                Known blind spots and false-positive notes
    └── RULES.md                 One section per rule: rationale, example, fix, sources
```

Rules for the layout:

- A new rule needs its own file under `rules/`, an entry in `docs/RULES.md`, a fixture or test data, and tests.
- Do not add top-level folders without asking.
- Generated files (`target/`, `out/`) are gitignored.
- `fixtures/` is its own Cargo workspace so soroban-sdk 30 cannot collide with the tool's dependencies.
- Chain mode, when built after the POC, adds `crates/bellcheck-chain/` and a `chain` subcommand. Not before.

## bellcheck-fixtures

Same files as in `bellcheck`, at the same paths, so a reader can move between the two without surprises.

```text
bellcheck-fixtures/
├── README.md                    Status, what runs on Stellar, link to bellcheck
├── LICENSE                      Apache-2.0
├── fixtures/                    Copy of bellcheck/fixtures/
├── scripts/deploy-fixtures.sh   Copy of bellcheck/scripts/deploy-fixtures.sh
└── docs/EVIDENCE.md             Copy of bellcheck/docs/EVIDENCE.md
```

## bellcheck-action (planned, post-POC)

```text
bellcheck-action/
├── README.md                    Status: planned. Planned inputs, outputs, example workflow.
└── LICENSE                      Apache-2.0
```

The `action.yml`, version tags and the example SARIF upload workflow are added when the action is implemented. Publishing an `action.yml` before it works would break the "only claim what runs" rule.
