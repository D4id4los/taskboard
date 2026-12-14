# Mockup-sheet companion note — time-storage unification (reopen verb + pause-span wording)

- **Date**: 2026-12-14
- **Kind**: mockup-sheet companion note (AGENTS.md §7, 2026-12-04 operator
  ruling) for
  `.artifacts/reports/2026-12-14-time-storage-unification-mockups.html`.
  Root causes with `file:line`, token changes per option, the goldens each
  option would touch. No code change; the sheet is the proposal, the
  operator's picks become rulings before the UX journey plan is finalised.

## 1. Root causes

1. **A closed time entry cannot run again.** `AdjustTimeEntry` carries no
   payload that clears a stamped end — the change mask is
   `end: Option<DateTime<Utc>>` and "`None` never *clears* an end"
   (`crates/taskboard-domain/src/messages.rs:504-519`, the planner arm at
   `command.rs:3298-3302`). Undo of a stop is refused
   (`NotUndoableReason::TrackingSurface`, `undo.rs:817-821`; ADR 0017 D23) —
   no command expresses reopen. Surface: the entries overlay's closed rows
   are `PressableRow` walk stops exposing only activate-to-edit and the
   armed delete — there is no per-row context menu on this surface
   (`crates/taskboard-ui-slint/ui/compositions/track-entries.slint`,
   `row-activated` / `delete-clicked`), which is why the sheet's option A is
   the row's own inline control (the delete control's sibling) and the
   menu option is framed as *new* grammar for this surface.
2. **A pause stores one date, no start.** `Habit.paused_until:
   Option<NaiveDate>` (`crates/taskboard-domain/src/habit.rs:563`) and
   `RecurRule.paused_until: Option<NaiveDate>` (`recur.rs:679`) are scalar
   inclusive through-dates; the pause's start instant is stored nowhere, so
   the badge (`models.rs` habit fold / recur chip derivation) cannot show it
   and later attribution cannot answer it (audit F-7).

## 2. What the storage round changes (context for the options)

The round (#1521/#1522/#1524 + the encoding unification) stores per-endpoint
stamps on time entries (making reopen expressible: `end = None` with a fresh
`end_stamp`) and a pause **span** — `from` (the pause instant) + `until`
(end of the picked through-day, resolved on the minting device's calendar at
pause time) alongside the kept through-date. The engine plan:
`.artifacts/plans/2026-12-14-time-storage-unification-plan.md`.

## 3. Token changes per option

None. Every option reuses the existing tokens verbatim (menu rows, badges,
disabled/hover postures); no new `--color-*` / `--semantic-*` value is minted,
no `ui/theme.slint` change is proposed. The "since" half of option 2-A
reuses the caption role (`--typography-caption-size`,
`--color-text-secondary`) inside the existing badge chrome.

## 4. Goldens each option would touch

- **Q1-A / Q1-C** (row control / form verb): `track-entries-1.0-1000.png` is
  **unchanged** — the new row control renders only on *closed* rows and the
  golden captures the overlay's empty state; the form button renders nothing
  until the form opens.
- **Q1-B** (row context menu): likewise unchanged at rest (a menu renders
  nothing until opened) — but it introduces a menu grammar to this surface,
  which later populated-overlay goldens would have to encode.
- **Q2-A / Q2-B** (badge wording): no committed golden captures a paused
  habit or series (the `today-habits` fixture is unpaused), so **no golden
  changes** either way. The census's golden notes get a dated line, not a
  re-baseline.

## 5. The numbered ruling questions (mirrored on the sheet and on #1521/#1524)

- **Q1** — where "Reopen" lives: A a small control on the closed row itself
  (recommended — the overlay's rows already carry their controls inline) /
  B a new per-row context menu with Reopen as an item / C inside the edit
  form.
- **Q2** — pause badge wording: A span-aware "paused since … · through …"
  (recommended) / B keep the through-date-only wording.
- **Q3** — pause start: A engine-minted "now", display-only (recommended) /
  B a user-settable start (backdating).
- **Q4** — reopen while another timer runs: A stop-the-running-timer-then-
  reopen (the StartTracking close-all law; recommended) / B refuse until the
  user stops it.

## 6. Honest-approximation ledger (summary)

Measured: the two golden crops named on the sheet. Everything else — the
populated entries list, the paused badges, the menu/form specimens — is an
HTML approximation from source at token sizes (no committed golden captures
those states). Browser rendering differs from Skia/Slint by up to half a
pixel on curves. No golden was re-baselined; nothing is accepted until the
operator rules.
