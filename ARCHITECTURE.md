# ARCHITECTURE: Bellcheck

Read `ARCHITECTURE_ESSENTIALS.md` first. This file is the detail behind it. Where a fact is marked VERIFY, prove it with an experiment or the official docs before coding against it.

## 1. Goals and non-goals

Goals: a fast, deterministic static checker for Protocol 28 and 30 migration behavior, with evidence from real testnet transactions, runnable from one clone. Chain mode adds an optional read-only RPC check.

Non-goals (POC): general vulnerability detection, runtime monitoring, auto-fix, AI analysis, a hosted service, HTML reports.

## 2. Tech stack (POC)

| Layer | Choice | Why |
|---|---|---|
| Language | Rust stable (edition 2021, toolchain pinned in `rust-toolchain.toml`) | The target code is Rust and the builder knows it. One toolchain for tool and fixtures. |
| Parsing | `syn` (features `full`, `visit`) and `proc-macro2` with `span-locations` | Gives an AST with line and column positions for findings. |
| CLI | `clap` (derive) | Standard and readable. |
| Serialization | `serde`, `serde_json` | JSON and SARIF output. |
| Cargo lock | `cargo-lock` | Reads `Cargo.lock` for BELL005. |
| Versions | `semver` | Compares stellar-cli and soroban-sdk versions. |
| Errors | `thiserror` | Typed errors. |
| Clock | `time` (only in the CLI layer) | RFC 3339 timestamp for the report. Rules never read it. |
| Chain mode | `ureq` (rustls), `stellar-xdr` (base64), `stellar-strkey` | Read a deployed contract or local Wasm spec for BELL002C. |
| Tests | `cargo test`, `insta` snapshots, `assert_cmd` + `predicates`, `tempfile` | Golden files for report output and CLI exit codes. |
| Fixtures | Soroban contracts on soroban-sdk 30.0.0, built with stellar-cli 30.0.1 | Real behavior on testnet. |
| Scripts | POSIX shell and `make` | One-command demo. |
| CI | GitHub Actions | fmt, clippy with warnings denied, test. |

Deferred, after the POC: `wasmparser` (the Wasm custom-section reader is hand-written for now); Remotion video.

No async runtime, no database, no web server, no AI service. `scan` makes no network calls. `chain` makes read-only RPC calls.

## 3. System overview

```text
                +---------------------------------------------------+
 crate path --->|  bellcheck scan <path>                            |
                |                                                   |
                |  Project::load                                    |
                |    walk *.rs -> syn::parse_file -> SourceFile     |
                |    nearest Cargo.lock, or each crate Cargo.lock  |
                |    when there is no root lockfile -> LockInfo    |
                |    stellar-cli version (CLI flag or PATH detect)  |
                |            |                                      |
                |            v                                      |
                |  file rules (BELL001 to BELL004) on each SourceFile |
                |  project rules (BELL005) on the Project           |
                |                                                   |
                | bellcheck chain [<contract-id> | --wasm FILE]     |
                |   RPC getLedgerEntries -> instance -> executable |
                |   ExternalRef tag entry or code entry -> Wasm    |
                |   contractspecv0 -> BELL002C on the spec         |
                |            |                                      |
                |            v                                      |
                |  sort findings, count summary, add limits/notes   |
                +----------------------------+----------------------+
                                             |
                                             v
                          report writers: text | json | sarif
```

Everything between "load" and "report writers" is a pure function over in-memory data. The CLI layer is the only place that reads the clock, the environment (PATH), runs a process (`stellar version`) or makes network calls (`chain` only).

## 4. Crates (Cargo workspace)

| Crate | Responsibility | Depends on |
|---|---|---|
| `bellcheck-core` | Data models, rule traits, rule registry, project loading, scan engine, the rules | `syn`, `proc-macro2`, `serde`, `cargo-lock`, `semver`, `thiserror` |
| `bellcheck-report` | Text, JSON and SARIF writers | `bellcheck-core`, `serde_json` |
| `bellcheck-chain` | Read a deployed contract or local Wasm spec and run BELL002C | `bellcheck-core`, `stellar-xdr`, `stellar-strkey`, `ureq`, `serde_json` |
| `bellcheck-cli` | Argument parsing, stellar-cli detection, wiring, exit codes | `bellcheck-core`, `bellcheck-report`, `bellcheck-chain`, `clap`, `semver`, `time` |

Fixture contracts live in their own workspace under `fixtures/` inside this repository so their soroban-sdk version cannot conflict with the tool's dependencies. `Cargo.toml` at the root excludes `fixtures`.

## 5. Core abstractions

```rust
pub trait Rule {
    fn meta(&self) -> RuleMeta;
    fn check_file(&self, file: &SourceFile, out: &mut Vec<Finding>);   // per-file rules
}

pub trait ProjectRule {
    fn meta(&self) -> RuleMeta;
    fn check_project(&self, project: &Project, out: &mut Vec<Finding>); // whole-project rules
}
```

Rule metadata is data, not code, so reports and docs can be generated from it. The registry is two functions in `rules/mod.rs`: `file_rules()` and `project_rules()`. A new rule is added there in the same commit that adds its file.

BELL002C lives in `bellcheck-core` and is called by `bellcheck-chain`. It is not in `file_rules()` because it runs on a contract spec, not on source.

## 6. Data models

```text
RuleMeta {
  id: &'static str,           // "BELL001"
  slug: &'static str,         // "muxed-storage-key"
  title: &'static str,
  severity: Severity,         // Error | Warn | Info   (Error is the highest)
  confidence: Confidence,     // Low | Medium | High
  caps: &'static [&'static str],        // ["CAP-84"]
  source_urls: &'static [&'static str], // official docs
  rationale: &'static str,
  fix_hint: &'static str,
}

Finding {
  rule_id: String,
  severity: Severity,
  confidence: Confidence,
  location: Option<Location>,   // None for whole-file or project findings
  message: String,
  fix_hint: String,
  source_urls: Vec<String>,
}

Location {
  file: PathBuf,                // relative to the scanned root
  line: u32,                    // 1-based
  column: u32,                  // 1-based
  end_line: u32,
  end_column: u32,
}

ScanReport {
  schema_version: u32,          // 1
  tool: ToolInfo { name, version },
  target: Target { kind: "path", value },
  started_at: String,           // RFC 3339, supplied by the caller so tests stay deterministic
  findings: Vec<Finding>,       // sorted by file, line, column, rule id
  summary: Summary {
    files_scanned: usize,
    findings_total: usize,
    findings_by_severity: { error, warn, info },
    findings_by_rule: BTreeMap<String, usize>,
  },
  notes: Vec<String>,           // what was skipped or not checked
  limits: Vec<String>,          // always lists known blind spots
}

Project {
  root: PathBuf,
  files: Vec<SourceFile { path, relative_path, text, ast }>,
  locks: Vec<LockInfo { path, soroban_sdk_versions: Vec<semver::Version> }>,
  per_crate_locks: bool,        // true when locks came from the per-crate fallback
  stellar_cli_version: Option<semver::Version>, // given by --stellar-cli or detected by the CLI
  skipped_files: Vec<String>,   // .rs files that failed to parse
}
```

Timestamps are strings in the report. `scan()` takes `started_at` from the caller. Tests pass a fixed value.

## 7. Rule detection design

Shared helpers in `bellcheck-core::syn_util`. They are written as the rules need them, not before:

- `contract_impls(file)`: finds `impl` blocks marked `#[contractimpl]`. `contract_functions(impl)` returns their public functions, including trait-impl methods (which have no `pub`).
- `type_last_segment(ty)`: returns the last path segment of a type, with simple `use` aliases resolved in one pass over the file.
- `expr_mentions_local(expr, tracked)`: lightweight, intra-function tracking: does this expression use a variable bound to a tracked value?

### BELL001 muxed-storage-key

Severity: error. Confidence: high. Applies to: each function body in a `.rs` file.

1. Collect locals that are `MuxedAddress`: parameters typed `MuxedAddress`, `let x: MuxedAddress = ...`, and `let x = y;` or `let x = y.clone();` where `y` is already tracked. Resolve simple `use` aliases in the same file.
2. Find storage calls of the form `env.storage().<tier>.<method>(KEY, ...)`, where tier is `persistent`, `instance` or `temporary` and method is `get`, `set`, `has`, `remove` or `extend_ttl`.
3. Flag when `KEY` mentions a tracked local directly, or inside a tuple, array, struct, or constructor call whose last path segment starts with an uppercase letter (tuple struct or enum constructor). Recurse through `&`, parentheses, `clone()`, `to_val()` and `as_val()`. Helper function calls such as `key_for(&to)` are not followed.
4. Do not flag `to.address()` results. The base address is allowed and is the recommended fix. Other method calls (except `clone()`, `to_val()` and `as_val()`) are not followed.

Why: Protocol 30 (CAP-84). A muxed contract address cannot be used in a contract storage key. The host traps.

Known blind spots to record in `docs/LIMITS.md`: values passed through helper functions, keys built in other modules, aliased storage handles (`let s = env.storage().persistent(); s.set(...)`), macros.

### BELL002 plain-address-destination

Severity: warn. Confidence: medium. Applies to: each `#[contractimpl]` block, inherent or trait impl.

1. Find public functions inside `#[contractimpl]` impl blocks. Trait-impl methods count as public even without `pub`. Test files and `#[cfg(test)]` impl blocks are skipped.
2. Flag when the function name is in the transfer-like list (default: `transfer`, `deposit`, `pay`, `mint`, `send`, `withdraw`, `credit`, `fund`) and a typed parameter is plain `Address` with a destination name. Strong names (`to`, `dest`, `destination`, `recipient`, `receiver`, `beneficiary`) are always checked. Weaker names (`from`, `user`, `account`) are checked only when the function has no strong destination name and takes no `MuxedAddress` parameter. The message starts with "Review prompt (compatibility, not a bug)" and notes when the signature comes from a trait.
3. Report at the parameter span.

The message must say this is a compatibility finding, not a bug: "`<fn>` takes `<param>` as a plain `Address`. The host rejects `W` (muxed contract) and `M` (muxed account) addresses. If customers should be able to deposit to a muxed address, take `MuxedAddress` and use `.address()` for the base address and `.id()` for events." The fix hint says no change is needed if the contract never wants muxed addresses.

Why: Protocol 30. A function declared with plain `Address` rejects a `W` address. `MuxedAddress` accepts both.

### BELL003 muxed-id-assumes-account

Severity: warn. Confidence: low. Applies to: each function body in a `.rs` file.

1. Track parameter names typed `MuxedAddress` (aliases resolved) and locals bound from them, including through `clone()`. Skip test files, `#[cfg(test)]` functions and `#[cfg(test)]` impl blocks.
2. Flag each `.id()` call whose receiver is a tracked name, except when the call is used directly as a struct field value (the event pattern `to_muxed_id: to.id()`). An `.id()` nested in a call inside a struct field is still flagged.

The message starts with "Review prompt" and says to use `address()` for balance or auth and keep `id()` for events. Known limit: it cannot tell a correct event use from an account assumption, so every `id()` read is reported for a human check.

### BELL004 custom-account-external-ref

Severity: warn. Confidence: medium. Applies to: each function body in a `.rs` file.

1. Find functions named `__check_auth` in `#[contractimpl]` blocks (inherent or trait impl). Skip test files and `#[cfg(test)]` impl blocks.
2. Collect identifiers in the body. Flag when it names a contract-creation context (`CreateContractHostFn`, `CreateContractWithCtorHostFn` or `CreateContract`), names `ContractExecutable` or `executable`, and never names `ExternalRef`.

Why: Protocol 28 (CAP-85). The host can pass `ContractExecutable::ExternalRef` in a creation context. Code with an older SDK panics when it unpacks that variant. An account that rejects all creation contexts is not flagged.

Known blind spot: helper functions called by `__check_auth` are not followed.

### BELL002C chain-plain-address-destination

Severity: warn. Confidence: medium. Applies to: a contract spec from `bellcheck chain <contract-id>` (RPC), `bellcheck chain --wasm <FILE>` (offline), or either with `--source <PATH>` for file and line.

The chain crate turns each `ScSpecEntry::FunctionV0` into a `SpecFunction` (name and inputs, each marked as plain `Address`, `MuxedAddress` or other). The core rule in `rules/bell002c_chain_plain_address_destination.rs` uses the same function-name, destination-name and `MuxedAddress` suppression rules as BELL002. Without `--source`, findings have no file location. With `--source`, the rule matches the function and parameter names in the local source and adds the parameter's file and line.

### BELL005 sdk-cli-mismatch

Severity: error. Confidence: high. Applies to: whole project.

1. Read the nearest `Cargo.lock` (in the scanned root or the closest parent that has one). If there is none and the scanned path is a directory, read every `Cargo.lock` under it instead (skipping `target`, `node_modules`, `out` and hidden directories) and report each lockfile by its path. Collect every `soroban-sdk` package version with `cargo-lock`.
2. If there is no `Cargo.lock`, or no `soroban-sdk` package, emit no finding. The scan engine adds a note (a fallback note when per-crate lockfiles were used, or a "no Cargo.lock" note when none exist).
3. Check A, lockfile conflict: more than one major version (for example 22.x and 30.0.0) is an error. Location: `Cargo.lock`, line 1. Fix: align all direct and transitive dependencies on one major and regenerate the lockfile.
4. Check B, CLI too old: pick the highest soroban-sdk major in the lockfile and look up the minimum stellar-cli:

   | soroban-sdk major | Minimum stellar-cli | Notes | Source |
   |---|---|---|---|
   | 30 and later | major.0.0 (30.0.0 for v30) | The Bell guide and the hackathon resources recommend 30.0.1. From SDK 30 on, CLI major must be >= SDK major. | SDK v30 release notes, SDK v30 migration guide, Bell guide |
   | 28 | 25.2.0 | Required for the wasm build (spec shaking v2). | SDK v28 release notes |
   | other | not checked | No verified minimum. The scan engine adds a note. | |

   The table lives in the rule as data so a correction is one line.
5. If `project.stellar_cli_version` is `Some(cli)` and `cli < minimum`, emit an error naming both versions and the wasm build error `error: soroban-sdk requires stellar-cli v30.0.0+ to build a contract`. If it is `None`, emit no finding; the scan engine adds a note "stellar-cli version not checked".
6. The CLI layer gets the stellar-cli version from `--stellar-cli <ver>` or from running `stellar version` and parsing the first version number. Rules never run processes.

## 8. Chain mode

`bellcheck chain [<contract-id> | --wasm FILE] [--source PATH] [--rpc-url URL]` with the same `--format`, `--output` and `--fail-on` options as `scan`. A contract ID and `--wasm` cannot be given together.

1. Call Stellar RPC `getLedgerEntries` with the persistent contract-data key `LedgerKeyContractInstance`. The returned entry `xdr` field is base64 `LedgerEntryData`.
2. Read the executable. For `ContractExecutable::Wasm(hash)`, fetch the code entry with `LedgerKey::ContractCode`. For `ExternalRef(reference)`, read the owner contract's persistent contract-data entry keyed by `ScVal::ExecutableTag(tag)`; its `ScVal::Bytes` value is the 32-byte Wasm hash. Then fetch the code entry. For `StellarAsset`, stop with an error message.
3. Find the `contractspecv0` custom section in the Wasm bytes with a small section reader, then decode the `ScSpecEntry` stream with `stellar-xdr`.
4. Convert each `FunctionV0` to a `SpecFunction` and run `check_spec` (BELL002C). With `--wasm`, steps 1 and 2 are skipped and the file is read directly. With `--source`, `Project::load` reads the local source and each finding gets the function parameter's file and line when the names match.
5. The report target kind is `contract` (or `wasm` for a local file), `files_scanned` is 0, and notes show the executable kind and the number of functions read. A remote check also shows the Wasm hash.
6. The default RPC URL is the public testnet endpoint. `--rpc-url` changes it. No keys are needed for reads.

## 9. Reports

- Text: one block per finding (rule id, severity, confidence, message), ends with a summary, notes and the limits list.
- JSON: `ScanReport` serialized as is. Stable field names, `schema_version` = 1.
- SARIF 2.1.0: one `run`. `tool.driver.rules` lists each rule that produced a finding, sorted by id (name, short description, help URI, default level, properties: confidence, CAP tags). `results` maps findings. Level mapping: Error to `error`, Warn to `warning`, Info to `note`. Confidence goes in `properties`. Artifact URIs are relative paths with forward slashes.
- HTML: deferred.

Exit codes: 0 no findings at or above `--fail-on`, 1 findings at or above `--fail-on` (default `error`), 2 usage error, 3 internal error.

## 10. Fixtures and evidence (one repository)

Each on-chain rule has a pair under `fixtures/contracts/`: `<rule>_broken` and `<rule>_fixed`. The broken one has the exact pattern. The fixed one is the recommended repair. `external_ref_owner` is a helper fixture for the CAP-85 external reference case.

- BELL001: `bell001_broken` stores by the `MuxedAddress` itself. `bell001_fixed` stores by `to.address()` and publishes `to.id()` in an event.
- BELL002: `bell002_broken` takes `to: Address`. `bell002_fixed` takes `to: MuxedAddress`. Both fixtures are also used to prove BELL002C with `bellcheck chain`.
- BELL002C: `external_ref_owner` stores a Wasm hash in an executable reference entry and deploys a child contract from it. `bellcheck chain` resolves that CAP-85 external reference and checks the child's spec (EV-003).
- BELL004 has no on-chain fixture. It is proven by unit tests. It returned 0 findings on the three public review repos (all on SDK 30).
- BELL005 has no on-chain fixture. It is proven by lockfile samples in `crates/bellcheck-core/testdata/bell005/` and by the documented CLI build error.

Process for `scripts/deploy-fixtures.sh` on testnet:

1. Build with `stellar contract build` (stellar-cli 30.0.1, soroban-sdk 30.0.0).
2. Deploy each fixture and print the contract ID.
3. Invoke each contract with a plain `G` or `C` address as the control, and with a `W` address.
4. Print the transaction hash and the observed result for each call.
5. A human or the agent pastes those real outputs into `docs/EVIDENCE.md`.

`make demo` runs offline: it scans each broken fixture (expects a finding at or above the default `--fail-on` for its rule), each fixed fixture (expects clean), and the `two_majors` lockfile sample (expects BELL005). It then prints the evidence summary from `docs/EVIDENCE.md`. The demo never needs `bellcheck-fixtures` or the network. The demo script exits non-zero if any expectation fails, so a missing rule cannot pass silently.

`bellcheck-fixtures` mirrors `fixtures/`, `scripts/deploy-fixtures.sh` and `docs/EVIDENCE.md` for readers who want the proof without the tool. This repository is the source of truth.

## 11. Public repository review

Run on 27 December 2026 on three named public repositories (`soroban-examples`, `stellar-contracts`, `blend-contracts`) at fixed commits. The counts and reviewed findings are in `docs/LIMITS.md`. Never scan or name other hackathon entries.

## 12. Testing strategy

- Unit tests per rule with inline Rust source strings: at least two positive and two negative cases each. BELL005 uses `testdata/bell005/` lockfile samples plus `tempfile` projects.
- Snapshot tests for text, JSON and SARIF output on a fixed synthetic report.
- CLI tests with `assert_cmd` for exit codes 0, 1 and 2.
- A manual review of real findings on public code to estimate false alarms. Results go in `docs/LIMITS.md`.
- No test touches the network.

## 13. Security and privacy

- Read-only: the tool never signs transactions, never needs a secret key, and never builds or runs the code it scans.
- Network calls happen in `scripts/deploy-fixtures.sh` (testnet deploy) and in `chain` mode (read-only RPC `getLedgerEntries`).
- Deploy scripts use a throwaway testnet identity from the stellar CLI keystore. No keys in the repository.
- Scan inputs are untrusted source. The tool parses but never executes them.

## 14. Decisions log

| Decision | Alternatives rejected | Reason |
|---|---|---|
| Rust with `syn` | Regex, tree-sitter, TypeScript | Real AST and spans, same language as the target. Regex gives too many false positives. |
| Blocking HTTP, no async runtime | `tokio`/`reqwest` | Chain mode uses blocking `ureq` for read-only RPC calls. Less code and faster builds. |
| Fixtures and evidence inside `bellcheck` | A required second repo or a submodule | A judge clones one repo and runs `make demo`. Submodules break offline clones. `bellcheck-fixtures` is a mirror. |
| Core POC rules: BELL001, BELL002, BELL005 | Including BELL003, BELL004 and chain mode | The add-ons were built after the core rules and demo were in place. BELL003 and BELL002C are review prompts with clear limits. |
| Confidence levels on every finding | A single severity | Honest handling of heuristic rules. |
| Evidence from real testnet transactions | Claims in the README only | Makes the rules checkable and satisfies the on-chain proof requirement. |
| Separate fixtures workspace | One workspace | Different soroban-sdk versions must not collide. |
| CLI version passed into rules | Rules running `stellar` | Rules stay pure and deterministic. Tests pass a fixed version. |
| No AI in v1 | LLM explanations | Determinism, speed, and fewer ways to be wrong. |
| No `action.yml` until the action works | Publishing a draft action | Only claim what runs. |
