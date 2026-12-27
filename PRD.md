# PRD: Bellcheck

A Protocol 28 and 30 migration checker for Soroban contracts. Built for Stellar Hacks: Full Orbit.

Status: POC scope frozen on 26 December 2026; add-on items completed on 27 December 2026. Submission deadline: 29 December 2026. The DoraHacks countdown is the official clock.

## 1. One-line pitch

Bellcheck finds the places where a Soroban contract will break, or silently refuse customers, under Stellar's new muxed contract addresses (CAP-84), external contract executables (CAP-85) and the matching SDK and CLI version rules, before the contract ships.

## 2. Why this exists

- Protocol 28 "Adapter" went live on mainnet on 16 September 2026 (CAP-83, CAP-85 external executable references, CAP-86 sparse map).
- Protocol 30 "Bell" went live on mainnet on 23 November 2026 at 17:00 UTC, ledger 65,633,432 (CAP-84 muxed contract addresses with `W` prefix, CAP-87 ML-DSA host functions, CAP-88 millisecond close times).
- Existing contracts keep working. The new behavior is opt-in when a contract is rebuilt against SDK 30. Every team has to find out for itself where its code is affected.

Evidence that builders meet the new rules:

- The Protocol 30 upgrade guide: a function declared with a plain `Address` rejects a `W` address. A function declared with `MuxedAddress` accepts both. A muxed contract address cannot be used as a contract storage key.
- The Soroban Rust SDK v30 release notes: `MuxedAddress::id()` may now belong to a contract, so code must not assume the address is an account. Use `MuxedAddress::address()` for the address that holds a balance or authorizes.
- The Protocol 28 upgrade guide: custom account contracts that parse the authorization context and are not updated for the new external executable type cannot authorize contract creation that uses an external executable reference. This is narrow: it applies only to that case.
- soroban-sdk v30 must be built with `stellar contract build` from stellar-cli v30.0.0 or newer. The Protocol 30 guide and the hackathon resources recommend stellar-cli v30.0.1. soroban-sdk v28 requires stellar-cli v25.2.0 or newer.
- One hackathon entry reported that an older Blend SDK pins soroban-sdk v22 and conflicts with v30. Re-check before quoting.
- Our own look at the DoraHacks gallery showed several entries using `W` addresses. This was not independently verified; re-check before quoting.

## 3. Who it is for

Primary user: a Soroban contract developer or small team adopting CAP-84, CAP-85 or CAP-87, or upgrading to Soroban Rust SDK 30 or 28, who wants a fast answer to "what will this change break in my code?".

Secondary users: auditors reviewing Protocol 30 changes, and CI maintainers who want a SARIF check in pull requests (after the POC).

Not for: end users, merchants, or anyone who wants a general security audit.

## 4. POC scope (frozen)

### In scope

A Rust command line tool with two commands (`scan` and `chain`) and a small rule set.

1. `bellcheck scan <path>`: reads a Soroban crate or workspace and reports findings. Static analysis with `syn` plus `Cargo.lock` parsing. No network, no build of scanned code.
2. Rules: BELL001, BELL002, BELL003, BELL004, BELL005 (table below). Add-on: BELL002C on a deployed contract spec through `bellcheck chain <contract-id>` (read-only `getLedgerEntries` calls to Stellar RPC), or on a local Wasm file with `--wasm <FILE>` (no network), with optional `--source <PATH>` for source lines.
3. Reports: text for humans, JSON for tools, SARIF 2.1.0 for GitHub code scanning.
4. Fixture contracts in `fixtures/` inside this repository: one broken and one fixed contract for BELL001 and for BELL002, plus `external_ref_owner` for BELL002C over a CAP-85 external reference, deployed to Stellar testnet. The failing and passing transactions are the proof that each rule describes real behavior.
5. `make demo`: offline, from this one repository. Shows each broken fixture flagged, each fixed fixture clean, and prints the recorded evidence.
6. `make demo-live`: redeploys the fixtures to testnet (needs stellar-cli and a funded testnet identity).
7. CI: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`.
8. Add-on after the first POC cut: BELL003, BELL004, chain mode with BELL002C (including external executable references, offline Wasm files and source lines), and a published GitHub Action (`bellcheck-action`) that uploads SARIF.

### Rule set (POC)

| ID | Name | Kind | Default severity | Confidence | What it flags |
|---|---|---|---|---|---|
| BELL001 | muxed-storage-key | per-file | error | high | A `MuxedAddress` value (or a tuple or struct built from one) used as a storage key. The host traps. |
| BELL002 | plain-address-destination | per-file | warn | medium | A transfer-like public contract function whose destination parameter is a plain `Address`. The host rejects `W` and `M` addresses. A review prompt, not a bug. |
| BELL003 | muxed-id-assumes-account | per-file | warn | low | A read of `MuxedAddress::id()` on a tracked muxed value, except a direct struct field value such as a `to_muxed_id: to.id()` event field. In v30 the base address may be a contract, not an account. A review prompt. |
| BELL004 | custom-account-external-ref | per-file | warn | medium | A custom account `__check_auth` that handles contract creation but has no `ContractExecutable::ExternalRef` arm (CAP-85). |
| BELL005 | sdk-cli-mismatch | whole project | error | high | More than one soroban-sdk major version in `Cargo.lock`, or a detected or given stellar-cli that is older than the soroban-sdk needs. |
| BELL002C | chain-plain-address-destination | deployed or local spec | warn | medium | BELL002 run on the function spec of a deployed contract over Stellar RPC (`bellcheck chain`) or a local Wasm file (`bellcheck chain --wasm`). |

### Deferred (after the POC, in this order)

- HTML single-file report.
- `bellcheck.toml` config, rule documentation generation, demo video.
- Chain mode for Stellar Asset Contracts (they have no Wasm spec; the command stops with a clear error today).

Done during the POC: BELL003, BELL004, chain mode with BELL002C (external executable references, `--wasm` offline mode, `--source` line mapping), the published GitHub Action (`bellcheck-action`) with SARIF upload, and a scan of three public Soroban repositories, published as named counts in `docs/LIMITS.md`. No other hackathon entries were scanned.

### Out of scope (always)

- Generic vulnerability scanning, cost analysis, authorization-tree review, upgrade gating.
- Auto-fix, AI analysis, formal verification, any audit claim.

## 5. Requirements

Must have:

- Install and run with three commands or fewer from a clean clone.
- BELL001, BELL002, BELL005 with positive and negative unit tests.
- Text, JSON and SARIF output.
- Fixture pairs for BELL001 and BELL002, deployed on testnet, with contract IDs and transaction hashes in `docs/EVIDENCE.md`.
- `make demo` runs offline from one clone. No second repository is needed.
- README with run instructions, an honest status and limits section, and a provenance statement.
- CI running fmt, clippy and tests.

Should have:

- Snapshot tests for text, JSON and SARIF.
- An `assert_cmd` CLI test for exit codes.
- A short review of real findings on public code to estimate false alarms (results go in `docs/LIMITS.md`).

## 6. Judging criteria and how we answer them

From the Full Orbit details:

- Working product (30 points): does it build, run and do what the README says? One command demo, fixtures on testnet, deterministic tests, honest scope.
- Innovation (25 points): a check specific to Protocol 28 and 30 rules, proven with real testnet traps. No claim of "first" or "only".
- Market fit (25 points): every team adopting `W` addresses or SDK 30 is a user.
- Code quality (20 points): small crates, one rule per module, rule metadata separate from detection, a test for every rule, clippy clean, no `unsafe`.
- Claims judges cannot confirm count as not done. Only the repository as it stood at the deadline is scored. Ties go to the higher Working product score.

## 7. Related work

| Project | What it does | How Bellcheck differs |
|---|---|---|
| Scout (CoinFabrik) | Open-source Soroban static analyzer for common vulnerability patterns. SDK 28 support in Scout 0.3.17 (25 Sep 2026). | No generic security rules. Protocol 28 and 30 migration rules only. |
| Certora Sunbeam | Formal verification of deployed Wasm. | Different job. |
| Soroban Security Scanner (StellarFoundry) | Early-stage scanner with 39 detectors. | Different job: general security. |
| Sanctifier | Security and formal verification suite. | Different job. |
| soroban-devkit (SaboLabs) | Release assurance: inspect, verify, audit, upgrade diffs. | Different job: not the Protocol 28/30 migration rules. |
| Almanax | AI security engineer. | Different job. |
| Proofgate, Soroban Auth Sentinel, soroban-gauge | Upgrade gating, signing safety, cost measurement. | Different problems. |

Our searches were limited. Do not claim "first" or "only" in public text.

## 8. Constraints and risks

- Provenance: only work in the hackathon window counts. All code written fresh in these repositories. Do not import code from Tollcraft, Airlock or Gauge.
- False alarms: BELL002, BELL002C and BELL003 work from syntax, names and types. Mitigation: confidence levels, wording that says "compatibility warning" or "review prompt", a limits section.
- Rule drift: CAP text and SDK may differ from our notes. Mitigation: a testnet experiment per rule before the rule is called done.
- Audience size: developer tooling has a smaller audience than payments. Mitigation: lead with the testnet proof and the real migration risk.
- Ethics: scan only public code. Never name or contact other hackathon entries.

## 9. Work order

Each step is one or more commits in `bellcheck`:

1. Docs: scope, version facts, repository layout.
2. Workspace scaffold: crates, CLI, CI, Makefile.
3. Core: model, project loading, BELL001, BELL002, BELL005, tests.
4. Reports: text, JSON, SARIF, snapshots.
5. Fixtures: contracts, deploy script, testnet run, `docs/EVIDENCE.md`.
6. Demo: `make demo` offline from this repository.
7. README status, clean-clone test, submission.

## 10. Facts to use in code and docs (checked 26 December 2026)

| Item | Fact | Source |
|---|---|---|
| Protocol 30 "Bell" | Mainnet activated 23 Nov 2026, 17:00 UTC, ledger 65,633,432. CAP-84 (muxed contract addresses, `W` prefix), CAP-87 (ML-DSA host functions), CAP-88 (millisecond close times). | Bell upgrade guide; software versions page |
| Protocol 28 "Adapter" | Mainnet upgrade 16 Sep 2026. CAP-83, CAP-85 (external executables), CAP-86 (sparse map). | Adapter upgrade guide |
| Current network versions | Soroban Rust SDK 30.0.0, Stellar CLI 30.0.1, Stellar RPC 30.0.1, JS SDK 17.4.0 (Node 22.12 or later). | Software versions page; hackathon pins |
| SDK v30 releases | v30.0.0 stable 24 Nov 2026. v30.1.0 on 18 Dec 2026 (bug fixes and docs only). | SDK releases page |
| SDK v30 and CLI | Needs stellar-cli v30.0.0 or newer. The wasm build fails with `error: soroban-sdk requires stellar-cli v30.0.0+ to build a contract`. The Bell guide recommends Stellar CLI v30.0.1. | SDK v30 release notes; Bell guide |
| CLI/SDK rule | From soroban-sdk 30 on, a contract must be built by a stellar-cli whose major version is equal to or greater than the soroban-sdk major version. | SDK v30 migration guide |
| Pre-v30 floor | soroban-sdk v28 requires stellar-cli v25.2.0 or newer (spec shaking v2). The SDK v30 post repeats that the previous minimum was v25.2.0. | SDK v28 release notes; SDK v30 post |
| `MuxedAddress` | `address()` returns the `Address` part (`G...`, `C...`). `id()` returns `Option<u64>`. In v30 a muxed address with an id may be a muxed contract (`W...`). | SDK v30 post; docs.rs 30.0.0 |
| Plain `Address` vs `W` | A function declared with a plain `Address` rejects a `W` address. `MuxedAddress` accepts both. | Bell upgrade guide |
| Muxed storage key | A muxed contract address cannot be used in a contract storage key. | Bell upgrade guide |
| CAP-85 auth | Custom account contracts that parse the authorization context and are not updated for the new executable type cannot authorize contract creation that uses an external executable reference. | Adapter upgrade guide |
| Hackathon rules | Public repo with README (what it does, who it is for, how to run). Something that runs on Stellar testnet or mainnet with contract IDs or transaction hashes. Clear run instructions. Unfinished or mocked parts must be stated. | Full Orbit details |

## 11. Open questions to resolve by experiment

Resolved on Stellar testnet on 27 December 2026. Details and hashes are in `docs/EVIDENCE.md`.

1. Error when a `MuxedAddress` is used as a storage key on testnet: `error: transaction simulation failed: HostError: Error(Storage, InvalidInput)`. The call stops at simulation, so no transaction is submitted (EV-001, `bell001_broken`). The fixed contract stores under `to.address()` and succeeds (EV-001, `bell001_fixed`).
2. Error when a plain `Address` parameter receives a `W` address: `error: transaction simulation failed: HostError: Error(WasmVm, InvalidAction)`. The same call with the contract that takes `MuxedAddress` succeeds. A control call with a plain `G` address on the broken contract succeeds (EV-002).
3. `W` testnet address with Stellar CLI 30.0.1: the CLI has no command that prints a `W` address. `scripts/deploy-fixtures.sh` builds it from a `C` contract address plus a u64 id (SEP-23: version byte `0xb0`, 32-byte contract id, 8-byte big-endian id, 2-byte little-endian CRC16-XModem, base32 upper-case, no padding). The CLI accepts the upper-case `W...` string as an address. A lower-case `w...` string is read as a key alias and fails with `address alias 'w...' not found`. The CLI prints the transaction hash on success (64 hex characters), and none when simulation fails.
4. Resolved: pinned `syn` 3.0, `clap` 4.6, `serde` 1.0.230, `serde_json` 1.0.157, `cargo-lock` 11.1, `semver` 1.0.28, `thiserror` 2.0.24, `time` 0.3, with rustc 1.101.0 in `rust-toolchain.toml`.

Resolved for the add-on rules on 27 December 2026: the external executable variant is `ContractExecutable::ExternalRef`, passed in `Context::CreateContractHostFn` and `Context::CreateContractWithCtorHostFn` (BELL004 reads these names). The RPC call that reads a contract spec is `getLedgerEntries` for the instance entry, then the code entry (`LedgerKey::ContractCode`), then the `contractspecv0` custom section (BELL002C). It was run against the two BELL002 fixtures on testnet: 1 warning on `bell002_broken`, 0 on `bell002_fixed` (see `docs/EVIDENCE.md`). BELL003 is a low-confidence review prompt on `.id()` reads, based on the SDK v30 migration note; all 3 findings on the public review repos were benign. Chain mode also resolves `ContractExecutable::ExternalRef` through the owner contract's persistent `ExecutableTag` entry and accepts `--wasm <FILE>` and `--source <PATH>`. The external reference path was live-checked on testnet on 27 December 2026: `bellcheck chain` resolved the child contract to its owner and Wasm hash and reported BELL002C at source line 18 (EV-003 in `docs/EVIDENCE.md`).

## 12. Sources

- Bell, Protocol 30 upgrade guide: <https://stellar.org/blog/developers/bell-protocol-30-upgrade-guide>
- Soroban Rust SDK v30 post: <https://stellar.org/blog/developers/soroban-rust-sdk-v30>
- Soroban Rust SDK v30 release: <https://github.com/stellar/rs-soroban-sdk/releases/tag/v30.0.0>
- Soroban Rust SDK v30 migration guide: <https://docs.rs/soroban-sdk/30.0.0/soroban_sdk/_migrating/index.html>
- Soroban Rust SDK v28 release: <https://github.com/stellar/rs-soroban-sdk/releases/tag/v28.0.0>
- Soroban Rust SDK v28 post: <https://stellar.org/blog/developers/soroban-rust-sdk-v28>
- Adapter, Protocol 28 upgrade guide: <https://stellar.org/blog/developers/adapter-protocol-28-upgrade-guide>
- CAP-84: <https://github.com/stellar/stellar-protocol/blob/master/core/cap-0084.md>
- Software versions: <https://developers.stellar.org/docs/networks/software-versions>
- Contract setup (CLI vs SDK rule): <https://developers.stellar.org/docs/build/smart-contracts/getting-started/setup>
- DoraHacks Stellar Hacks: Full Orbit page (deadline and countdown)
