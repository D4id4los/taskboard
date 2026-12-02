# Plan: Accept the seven Q32-ruled second-sweep domain survivors (#1738)

**Date:** 2026-12-02
**Issue:** #1738 (PR includes `Closes #1738`; family issues #1603, #1606, #1607, #1609, #1612 are already closed)
**Branch:** `test/mutation-accepted-sweep2-equivalents`
**Origin:** `.artifacts/reports/2026-12-01-second-complete-mutation-sweep-report.md` §6–§7; operator ruling Q32 (2026-12-02)

## 1. Context & Verification Findings

The second complete mutation sweep (GitHub Actions run `46679934700`, `origin/main` @ `32fbb5b4`) left 23 new domain survivors and 7 new UI survivors. PR #1736 + ruling Q31 resolved all 7 UI survivors, and PR #1740 killed 16 of the 23 domain survivors while proposing the remaining 7 equivalent/log-only survivors for operator ruling. Under **operator ruling Q32 (2026-12-02)**, all 7 proposed domain entries are accepted into `scripts/mutation-accepted.txt`, resolving `#1738` (`roster.rs:182:13`) and leaving zero unkilled, unaccepted second-sweep survivors.

### Verified coordinates on `HEAD` (`386cbdbc`)

Every coordinate was verified against BOTH the live source at `HEAD` and `/var/tmp/sweep2/all-missed.txt` (byte-exact match, **zero line/column drift** since `32fbb5b4`), and checked absent from `scripts/mutation-accepted.txt`:

| # | Byte-exact mutant name (sweep 2 & `HEAD`) | `HEAD` source at `line:col` | Drift | Class | Ref |
|---|---|---|---|---|---|
| 1 | `crates/taskboard-domain/src/merge.rs:196:10: replace > with >= in max_ts` | `    if a > b { a } else { b }` (`>` at col 10) | 0 | equivalent (c) | `#1607` |
| 2 | `crates/taskboard-domain/src/pipeline.rs:1792:5: replace log_report_applied with ()` | `    tracing::debug!(` (`tracing::debug!` at col 5) | 0 | log-only (b) | `#1603` |
| 3 | `crates/taskboard-domain/src/pipeline.rs:2446:47: replace += with *= in apply_push_outcomes` | `                                cancelled_ops += 1;` (`+=` at col 47; debug field at `:2453`) | 0 | log-only (b) | `#1603` |
| 4 | `crates/taskboard-domain/src/pipeline.rs:2446:47: replace += with -= in apply_push_outcomes` | `                                cancelled_ops += 1;` (`+=` at col 47; debug field at `:2453`) | 0 | log-only (b) | `#1603` |
| 5 | `crates/taskboard-domain/src/roster.rs:182:13: delete field deleted_entries from struct Self expression in RestoreRoster::derive_tombstones` | `            deleted_entries: Vec::new(),` (`deleted_entries` at col 13) | 0 | equivalent (c) | `#1612`, `#1738` |
| 6 | `crates/taskboard-domain/src/recur.rs:1079:43: replace - with + in prev_on_or_before` | `            let mut wi = base + (wi_today - base).div_euclid(step) * step;` (`-` at col 43) | 0 | equivalent (c) | `#1609` |
| 7 | `crates/taskboard-domain/src/appdata.rs:2042:37: replace > with >= in union_habit_events` | `                        if *deleted > *base_deleted {` (`>` at col 37) | 0 | equivalent (c) | `#1606` |

Notes on history since `32fbb5b4`: only `e87544ee` (`merge.rs`) and `be5730d7` (`pipeline.rs`) touched any of the five files, adding tests strictly below the production sites. `roster.rs`, `recur.rs`, and `appdata.rs` were untouched.

### Checker baseline (`scripts/mutation-accepted-check.sh`)

- `--self-test`: exits `0` (`self-test: all cases passed`).
- Against static `/var/tmp/sweep2/all-missed.txt` (`32fbb5b4`):
  - **Before** adding the 7 lines: exits `1` with **98** `NEW-SURVIVOR` entries (70 `presentation.rs` whose accepted lines were intentionally shifted to `HEAD` in PR #1749 / `#1718`, 5 killed `view_state.rs` from PR #1736, 16 killed domain entries from PR #1740, and the **7** unaccepted Q32 domain entries).
  - **After** adding the 7 lines (verified on a temp copy): exits `1` with **91** `NEW-SURVIVOR` entries — the exact 7 Q32 lines drop out, 0 duplicates (exit `2` check clean), and 0 new stale entries. Every remaining `NEW-SURVIVOR` against the static sweep file is either already killed (21: 16 domain + 5 UI) or intentionally shifted to `HEAD` (70 `presentation.rs` from `#1718`).

## 2. Exact Files & Changes (Stage 2)

### File 1: `scripts/mutation-accepted.txt`

Follow the exact post-wave-5 second-sweep ruling convention established at line 211 (Q31). Append a `#` separator and a new `ruling Q32` block immediately after line 213:

```text
#
# --- 2026-12-02 second complete mutation sweep: ruling Q32 — seven domain-crate equivalents/log-only survivors (operator ruling 2026-12-02; names byte-exact from sweep 2's all-missed.txt, run 46679934700, main @ 32fbb5b4, zero drift on HEAD; the other 16 domain survivors were killed by PR #1740; see .artifacts/reports/2026-12-01-second-complete-mutation-sweep-report.md §6) ---
crates/taskboard-domain/src/merge.rs:196:10: replace > with >= in max_ts # equivalent (class c): operator ruling Q32 2026-12-02 — `if a > b { a } else { b }`: at a == b both branches return equal values, no input distinguishes them; CI missed the >= spelling in both sweeps while == and < were caught (PR #1651's "killed empirically" conflated the caught siblings) — issue #1607
crates/taskboard-domain/src/pipeline.rs:1792:5: replace log_report_applied with () # log-only (class b): operator ruling Q32 2026-12-02 — the body is a single tracing::debug! closing-summary event; no test-observable behaviour — issue #1603
crates/taskboard-domain/src/pipeline.rs:2446:47: replace += with *= in apply_push_outcomes # log-only (class b): operator ruling Q32 2026-12-02 — the cancelled-sibling counter feeds only a tracing::debug! field (pipeline.rs:2453); no test-observable behaviour — issue #1603
crates/taskboard-domain/src/pipeline.rs:2446:47: replace += with -= in apply_push_outcomes # log-only (class b): operator ruling Q32 2026-12-02 — i32 counter, 0 - 1 = -1 never panics (overflow checks untriggered) and the counter feeds only a tracing::debug! field (pipeline.rs:2453); CI ground truth: all 1710 domain tests pass under the mutant (shard domain-data-14of18) — issue #1603
crates/taskboard-domain/src/roster.rs:182:13: delete field deleted_entries from struct Self expression in RestoreRoster::derive_tombstones # equivalent (class c): operator ruling Q32 2026-12-02 — derive_parts over JournalState::default() derives an empty deleted_entries (the section scans only journal DeleteTimeEntry pre-images), so the explicit Vec::new() write is redundant and `Self { ..whole }` is value-identical for every input — issue #1612, #1738
crates/taskboard-domain/src/recur.rs:1079:43: replace - with + in prev_on_or_before # equivalent (class c): operator ruling Q32 2026-12-02 — the Weekly loop descends by `step` from the too-high start; every week above `wi_today` yields only days strictly after `today` (the filter drops them), and the descent lands exactly on the original start (same residue class mod `step`), so the returned Option is identical for every input — issue #1609
crates/taskboard-domain/src/appdata.rs:2042:37: replace > with >= in union_habit_events # equivalent (class c): operator ruling Q32 2026-12-02 — the branch is gated by rows_equal_ignoring_deleted (habit/kind/at/by equal); at equal `deleted` stamps the overlay row equals the base row in every field, so the mutant's insert is a no-op on the map value — issue #1606
```

### File 2: `.artifacts/reports/2026-12-01-second-complete-mutation-sweep-report.md`

Mirror commit `2a13a2d2` (how Q31 was recorded):

1. **§2 (line 55):** update the "23 genuinely new domain survivors" bullet to record that all 23 are now resolved — 16 killed by PR #1740 and 7 accepted under operator ruling Q32 (2026-12-02).
2. **§4 (table rows 10, 13–15, 19, 22, 23 and summary lines 121–123):** mark the 7 rows as accepted under ruling Q32 (2026-12-02) rather than "proposed accepted line, not added", noting `#1738` on row 19 (`roster.rs:182:13`).
3. **§6 (lines 175–185):** update the heading to record acceptance under operator ruling Q32 (2026-12-02), add a short note on zero coordinate drift at `HEAD` and `#1738` closure, and cite `#1612, #1738` on the `roster.rs` line.
4. **§7 (lines 187–205):** update the "7 of the 23" bullet to record Q32 acceptance and state the final resolution — zero unkilled, unaccepted second-sweep survivors remain (`#1738` closes with the Q32 PR), and against static `/var/tmp/sweep2/all-missed.txt` the checker's `NEW-SURVIVOR` list drops from 98 to 91 (21 already-killed entries + 70 `presentation.rs` lines intentionally refreshed to `HEAD` in PR #1749 / `#1718`).
5. **§8 (lines 251–255):** clarify that the "30 NEW survivors" line was the pre-Q31/Q32/PR-#1749 snapshot at PR #1740 time, pointing to §7 for the post-Q32 checker count.

### Explicitly out of scope

- No production `.rs` edits, no new tests, no CI workflow edits, no `cargo llvm-cov`.
- Do not modify existing entries in `scripts/mutation-accepted.txt` (lines 1–213 remain untouched).

## 3. Commit Structure & Verification (Stage 2)

Mirror the Q31 two-commit split:

1. `chore(mutation): accept the seven Q32-ruled second-sweep domain survivors (#1738)` — `scripts/mutation-accepted.txt`
2. `docs(reports): record ruling Q32's domain acceptances in the second-sweep report` — `.artifacts/reports/2026-12-01-second-complete-mutation-sweep-report.md`

The PR description (Stage 3) includes `Closes #1738`.

### Stage 2 verification commands

- `scripts/mutation-accepted-check.sh --self-test` — must exit `0`.
- Against `/var/tmp/sweep2/all-missed.txt` (if present): `scripts/mutation-accepted-check.sh /var/tmp/sweep2/all-missed.txt scripts/mutation-accepted.txt` — exits `1` (not `2`, confirming zero duplicates), `NEW-SURVIVOR` count drops from 98 to 91, and none of the 7 Q32 lines appear under `NEW-SURVIVOR`.
- Against a 7-line synthetic missed list containing the 7 Q32 lines: `scripts/mutation-accepted-check.sh <tmp> scripts/mutation-accepted.txt` — exits `0`.
- `git diff --check` — clean.
- Pre-commit hooks pass on both commits (no `--no-verify`; docs/non-Rust commits automatically run `memory-gate.sh --preflight`).
