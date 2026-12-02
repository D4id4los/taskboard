# Plan: Document cargo-mutants 27.1.0 scoped-filter caveats (#1739)

**Date:** 2026-12-02
**Issue:** #1739
**Branch:** `docs/testing-mutants-scoped-filter-note`
**Origin:** `.artifacts/reports/2026-12-01-second-complete-mutation-sweep-report.md` §8

## 1. Context & Findings

During the second complete mutation sweep's scoped verification on `cargo-mutants` 27.1.0 (pinned in `.github/workflows/mutation-testing.yml` and installed locally), two filter gotchas were observed:

1. **Bare `--re`/`-F` cannot exclude `StructField`-genre mutants:** 12 `delete field … from struct …` mutants across `days.rs`/`pipeline.rs`/`roster.rs`/`undo.rs` matched every probe pattern tried (including file-path-anchored patterns). A bare `--re` scoped run silently widens its scope and can burn hours on unrelated mutants. **Workaround:** pair `--file <path>` with `--re '<pattern>'` (the CI shards' own spelling; `--file` is not bypassed).
2. **`$`-anchored `--re` patterns miss `FnValue`-genre mutants:** `replace fn_name with ()` does not end with the function name. **Workaround:** use unanchored function-name patterns.

**Upstream status (read-only check, 2026-12-02):** `cargo-mutants` 27.1.0 (2026-06-02) remains the latest release. The official changelog (`https://mutants.rs/changelog.html`) lists *"Fixed: Apply `--re` and `--exclude-re` name filters to struct-field deletion mutants"* under **Unreleased** — not yet shipped in a released version.

## 2. Design: One Canonical Home + Concise Pointers

Avoid duplicating prose across unrelated dispatch/CI files:

- **Canonical home — `docs/testing_strategy.org` (§13, Coverage & Mutation Testing):**
  Add a concise *Scoped local runs* note under the Mutation Testing bullet documenting:
  - Sanctioned wrapper (`scripts/mutants-gate.sh`),
  - Required `--file <path> --re '<unanchored pattern>'` pairing on `cargo-mutants` 27.1.0 (with the `StructField` bypass + upstream Unreleased fix status),
  - Unanchored-pattern rule for `FnValue`-genre mutants,
  - Pointer to `#1739` and `.artifacts/reports/2026-12-01-second-complete-mutation-sweep-report.md` §8.
- **Point-of-use pointer — `scripts/mutants-gate.sh`:**
  Add a scoped-run example and a brief 3-line comment in the header noting `--file <path> --re '<unanchored pattern>'` (pointing to `docs/testing_strategy.org` §13 and `#1739`). Do not change runtime behavior or exit codes.
- **Agent-facing pointer — `AGENTS.md` (§10, mutants paragraph):**
  Add one concise sentence at the end of the `scripts/mutants-gate.sh` paragraph stating the `--file <path>` + unanchored `--re` rule and pointing to `docs/testing_strategy.org` §13 (`#1739`).

### Explicitly out of scope (checked, no edit needed)
- `docs/agent_dispatch.org` §2 and `.artifacts/templates/dispatch-plan.md`: cover resource/two-mode gate routing, not `cargo-mutants` filter flags.
- `scripts/mutation-accepted-check.sh`: compares `missed.txt` against `scripts/mutation-accepted.txt`, independent of mutant selection.
- `.github/workflows/mutation-testing.yml`: already pairs `--file` with `--re` in CI shards and pins `cargo-mutants@27.1.0`.

## 3. Exact Files to Edit (Stage 2)

1. `docs/testing_strategy.org` — §13 (around line 711)
2. `scripts/mutants-gate.sh` — header comments (around lines 21–24)
3. `AGENTS.md` — §10 mutants paragraph (around lines 446–454)

## 4. Verification (Stage 2)

- `bash -n scripts/mutants-gate.sh` passes; `scripts/mutants-gate.sh --help` exits 0 with unchanged CLI contract.
- `git diff --check` clean (no trailing whitespace or conflict markers).
- Pre-commit hooks pass on commit (no `--no-verify`).
