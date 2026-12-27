# ARCHITECTURE ESSENTIALS: Bellcheck

Quick reference for agents. Full detail is in `ARCHITECTURE.md`. If this file and the full file disagree, ask the human.

## What it is

- Rust CLI that checks Soroban code for Protocol 28 and 30 migration pitfalls: CAP-84 muxed contract addresses, CAP-85 external executables, and the SDK and CLI version rules.
- Modes: `scan <path>` (static, offline) and `chain [<contract-id> | --wasm FILE] [--source PATH]` (read-only RPC or local Wasm spec check, BELL002C).

## Stack (POC)

- Rust stable, edition 2021. `syn` for parsing. `clap` for the CLI. `serde` and `serde_json` for data and JSON. `cargo-lock` for `Cargo.lock`. `semver` for versions. `thiserror` for errors.
- Chain mode only: `ureq` (rustls), `stellar-xdr` (base64), `stellar-strkey`.
- Dev: `insta` snapshots, `assert_cmd` and `predicates` for CLI tests, `tempfile` for BELL005 test projects.
- No async runtime. No database. No server. No AI. `scan` makes no network calls; `chain` makes read-only RPC calls.

## Workspace

- `bellcheck-core`: model, rule traits, project loading, rules.
- `bellcheck-report`: text, JSON, SARIF.
- `bellcheck-chain`: RPC spec reading and BELL002C.
- `bellcheck-cli`: wiring, CLI, exit codes.
- `fixtures/`: separate Cargo workspace on soroban-sdk 30, inside this repository.
- Published separately: `bellcheck-action` (GitHub Action with SARIF upload).
- Deferred: HTML report, config file.

## Rules (POC)

- BELL001 muxed-storage-key: `MuxedAddress` used as storage key (error, high).
- BELL002 plain-address-destination: transfer-like function takes its destination as a plain `Address` (warn, medium). Review prompt, not a bug. Reads trait impls; strong and weak destination name tiers; skips test code.
- BELL003 muxed-id-assumes-account: `.id()` read on a `MuxedAddress` (warn, low, CAP-84). Review prompt; skips test code and direct struct field values.
- BELL004 custom-account-external-ref: `__check_auth` handles contract creation but has no `ContractExecutable::ExternalRef` arm (warn, medium, CAP-85).
- BELL005 sdk-cli-mismatch: two soroban-sdk majors in `Cargo.lock`, or a stellar-cli older than the SDK needs (error, high). Per-crate lockfile fallback when there is no nearest lockfile.
- BELL002C chain-plain-address-destination: BELL002 on a deployed or local Wasm contract spec (`bellcheck chain [<id> | --wasm FILE] [--source PATH]`) (warn, medium). Resolves external executable references; stops on Stellar Asset Contracts.
- Not built: HTML report, config file.

## Version facts (checked 26 December 2026)

- Protocol 30 "Bell" mainnet: 23 Nov 2026, 17:00 UTC, ledger 65,633,432. CAP-84 (`W` addresses), CAP-87 (ML-DSA), CAP-88 (millisecond close times).
- Protocol 28 "Adapter" mainnet: 16 Sep 2026. CAP-83, CAP-85 (external executables), CAP-86 (sparse map).
- Network baseline: Soroban Rust SDK 30.0.0, Stellar CLI 30.0.1, JS SDK 17.4.0 (Node 22.12 or later).
- SDK v30 releases: 30.0.0 (24 Nov 2026) and 30.1.0 (18 Dec 2026, fixes only).
- soroban-sdk v30 needs stellar-cli v30.0.0 or newer for `stellar contract build`. The Bell guide recommends v30.0.1. From SDK 30 on, the CLI major version must be equal to or greater than the SDK major version.
- soroban-sdk v28 needs stellar-cli v25.2.0 or newer.
- `MuxedAddress::address() -> Address` (`G...` or `C...`). `MuxedAddress::id() -> Option<u64>`.
- A plain `Address` parameter rejects a `W` address. `MuxedAddress` accepts both.
- A muxed contract address cannot be a storage key.

## Non-negotiables

- Every finding has: rule id, severity, confidence, location (file and line when it applies), message, fix hint, source links.
- Rule metadata is data. Detection is code. Keep them separate.
- Output is deterministic. Timestamps are passed in, never read inside rules. Findings are sorted by file, line, column, rule id.
- Never parse by regex what `syn` can parse.
- The tool never builds, runs, signs or fetches anything from scanned code.
- Rules ship with at least two positive and two negative tests.
- BELL001, BELL002 and BELL002C are proven by fixtures on testnet. BELL005 is proven by lockfile samples and the documented CLI build error.
- `docs/EVIDENCE.md` holds only real contract IDs and transaction hashes. Never invent one.
- Exit codes: 0 clean, 1 findings at or above `--fail-on`, 2 usage error, 3 internal error.

## Scope guard

- In: BELL001, BELL002, BELL003, BELL004, BELL005, BELL002C (chain); text, JSON, SARIF; fixtures and evidence in this repository; one-repo offline demo; published GitHub Action.
- Not in: HTML report, config file, ecosystem scan, AI, auto-fix.
- Do not import code from older projects (Tollcraft, Airlock, Gauge). Hackathon provenance rule.
