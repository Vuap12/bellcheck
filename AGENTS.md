# AGENTS.md: how to work in this repository

Project: Bellcheck, a Rust CLI that finds Protocol 28 and 30 migration pitfalls in Soroban contracts. Built for Stellar Hacks: Full Orbit. Deadline: 29 December 2026. The DoraHacks countdown is the official clock.

## Read first, in this order

1. `ARCHITECTURE_ESSENTIALS.md` (one page)
2. `PRD.md` sections 4 to 6 (what to build, what not to build, verified facts)
3. `ARCHITECTURE.md` only for the part you are touching
4. `project_structure.md` before creating any file

## The human and the context

- The human is a solo developer in Lagos with Soroban experience in Rust. Keep steps small and finished. Say what you did and what is left.
- The goal is a judge-runnable product: a clean clone, three commands, working output.
- Judges score working product (30), innovation (25), market fit (25) and code quality (20). Boring and correct beats clever and broken. Only the repository as it stood at the deadline is scored. Claims judges cannot confirm count as not done.

## Provenance (hackathon rule)

- Only work done during the hackathon window counts. Write everything fresh here.
- Do not copy code from the human's older projects (Tollcraft, Airlock, Gauge) or from other hackathon entries.
- Commit small and often with clear messages. The commit history is evidence. Use a type prefix: `docs:`, `chore:`, `feat:`, `test:`, `fix:`.
- The README must contain a provenance statement. Do not weaken it.

## Honesty rules

- Never invent a contract ID, transaction hash, test result, benchmark or screenshot. If you did not see it, say so.
- Never claim "first", "only" or "no one else" in public text. Our searches were limited.
- Every rule needs a source link and either a testnet fixture, unit tests, or a documented build error (BELL005) before it is called done.
- If official docs and these files disagree, stop and ask.
- Mark guesses as guesses in code comments and docs.
- The README status must match what works today. If a feature is stubbed, say so.

## Scope guard (POC)

Built: BELL001, BELL002, BELL003, BELL004, BELL005 and BELL002C (chain); text, JSON and SARIF reports; fixtures and evidence in this repository; one-repo offline demo; the published GitHub Action; the public repository review.

Do not build: HTML report, config file, payments, AI features, auto-fix. If a task seems to need one, ask first.

## Working method

1. State a short plan for the task (three to six lines).
2. Write the failing test first when adding or changing a rule.
3. Implement the smallest change that passes.
4. Run `make check` (fmt, clippy with warnings denied, tests).
5. Update `docs/RULES.md` or other docs in the same change.
6. Commit. One logical change per commit.

## Code standards

- Rust stable, edition 2021, no `unsafe`.
- `cargo fmt` clean. `cargo clippy --all-targets -- -D warnings` clean.
- No `unwrap()` or `expect()` outside tests. Return typed errors with `thiserror`.
- Rules never read the clock, the environment, the network or run processes. They are pure functions over input. The CLI layer detects `stellar --version` and passes it in.
- Keep rule metadata (id, severity, text, sources) in data structures, not scattered through detection code.
- Output must be deterministic: sort findings by file, line, column, rule id.
- Public items get doc comments. Functions stay short and named for what they do.
- Detection of Rust source uses `syn`. No regex over source code.
- `Cargo.lock` is read with a lockfile parser, not string matching.

## Testing standards

- Each rule: at least two positive and two negative unit tests using inline source strings or testdata.
- Snapshot tests for text, JSON and SARIF. Review snapshot diffs by eye before accepting.
- When a rule gives a false positive on real code, add that code shape as a negative test.
- Tests never touch the network.

## Fixtures and evidence

- Fixtures live in `fixtures/` inside this repository (separate workspace). BELL001 and BELL002 each have a broken and fixed pair. `external_ref_owner` proves BELL002C over a CAP-85 external reference.
- Use a throwaway testnet identity. Never commit keys, seeds or `.env` files.
- Paste only real command output into `docs/EVIDENCE.md`, with the date and explorer link.
- `bellcheck-fixtures` mirrors the fixtures, the deploy script and `docs/EVIDENCE.md`. Update it after `bellcheck` changes.

## Ethics

- Scan only public code. Never name or contact other teams or other hackathon entries.
- Do not put private data in this repository. The agent environment may log prompts.

## Writing style for docs and messages

- Plain, direct sentences. No em dashes. Avoid padding and rule-of-three lists.
- State confidence for factual claims in docs that make claims about the ecosystem.
- No jargon without a plain word next to it.

## When to stop and ask

- A rule's behavior cannot be reproduced on testnet.
- An SDK name or API differs from `ARCHITECTURE.md`.
- A change would add a dependency, a crate or a top-level folder.
- A feature in the scope guard seems to be needed.

## Definition of done (project)

- `make check` passes on a clean clone.
- `make demo` runs offline from one clone and shows broken fixtures flagged and fixed ones clean.
- `docs/EVIDENCE.md` has real testnet entries for BELL001, BELL002 and the BELL002C external reference check (EV-003).
- README covers install, usage, status, limits, related work and provenance.
- Submission text matches what the tool actually does.
