# Small follow-ups: erratum, error_detail, reap race — plan

Date: 2026-11-29. Branch: `fix/small-followups-erratum-detail-reap`.
One PR, three independent issues, one commit each.

## 1. #1639 — labels-palette design report SV-height token erratum (docs)

`.artifacts/reports/2026-11-28-labels-palette-design-report.md` §3.2
spells the SV band height as `space-7 + space-2` (56 px) against its
own normative 64 px. The widget binds `Theme.space-8`
(`ui/widgets/colour-pickers.slint` min/max-height). Fix: correct the
token spelling to `space-8` with an erratum note. Sweep of
labels-palette plans found no other occurrence of the mis-spelling;
the colour-picker-assembly plan's §9 addendum quotes the old spelling
verbatim as the deviation record and stays as-is (historical record,
correctly attributed).

## 2. #1597 — `error_detail` for `AmbiguousHabit` / `AmbiguousJournalTarget`

Precedent #225/#198: every sibling `Ambiguous*` variant joins its
candidates into `CommandError::error_detail()` as `title: id` pairs;
these two variants were left out. Steps:

1. Inspect what `resolve_habit` / journal-target resolution yields
   (do candidates carry ids?).
2. Extend the `error_detail` join with one arm per variant, additively
   (the #993 pin family: any outcome/error-count pins extended, never
   weakened).
3. Red→green tests at the lowest layer (parsed payload assertions, no
   text assertions, no sleeps) + O3 sample rows if applicable.

If a candidate carries no id, carry the identifying fields it does
have and record the decision here.

## 3. #1613 — stale-`Completed` reap race

The #1558 reap (`actor.rs` ~596–609) drops a `lost_connectors` entry
on any `SyncReport::Completed`, but a cycle whose `read_at` predates
the outage can land its `Completed` after the engine processed
`ConnectorLost` (mpsc vs broadcast), defeating the hold for the rest
of the episode. Fix: record an episode-start stamp (the report's
`read_at` floor at `ConnectorLost`) when inserting the entry; reap on
`Completed` only when the report's `read_at` postdates the stamp.
No persisted- or wire-format change (`read_at` is already a
`Completed` field; the stamp is in-memory engine state only).

Test-first: failing race test in
`crates/taskboard-state/tests/suite/engine.rs` (k8 neighbourhood) with
deterministic ordering through the engine harness — no sleeps; if the
harness cannot express the interleaving, extend the harness.

## Gates

Per-issue targeted runs through `scripts/memory-gate.sh`; workspace
`cargo nextest run --workspace` via `scripts/run-quality-gates.sh`
before push. No full §10 suite, no llvm-cov (dispatcher-owned).
