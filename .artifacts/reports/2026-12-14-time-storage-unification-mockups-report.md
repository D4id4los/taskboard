# Mockup-sheet companion note — time-storage unification (reopen verb + pause span; amended 2026-12-14)

- **Date**: 2026-12-14 (amended the same day after the operator's
  rulings)
- **Kind**: mockup-sheet companion note (AGENTS.md §7, 2026-12-04
  operator ruling) for
  `.artifacts/reports/2026-12-14-time-storage-unification-mockups.html`.
  Root causes with `file:line`, token changes per option, the goldens
  each option would touch, and the ruled record. No code change.

## 1. Root causes

1. **A closed time entry cannot run again.** `AdjustTimeEntry` carries
   no payload that clears a stamped end — the change mask is
   `end: Option<DateTime<Utc>>` and "`None` never *clears* an end"
   (`crates/taskboard-domain/src/messages.rs:504-519`, the planner arm
   at `command.rs:3298-3302`). Undo of a stop is refused
   (`NotUndoableReason::TrackingSurface`, `undo.rs:817-821`; ADR 0017
   D23) — no command expresses reopen. Surface: the entries overlay's
   closed rows are `PressableRow` walk stops exposing only
   activate-to-edit and the armed delete — there is no per-row context
   menu on this surface (`crates/taskboard-ui-slint/ui/compositions/track-entries.slint`,
   `row-activated` / `delete-clicked`), which is why the ruled option
   is the row's own inline control (the delete control's sibling).
2. **A pause stores one date, no start.** `Habit.paused_until:
   Option<NaiveDate>` (`crates/taskboard-domain/src/habit.rs:563`) and
   `RecurRule.paused_until: Option<NaiveDate>` (`recur.rs:679`) are
   scalar inclusive through-dates; the pause's start instant is stored
   nowhere, the badge (`models.rs:1006-1016`, `presentation.rs:2327-2338`)
   cannot show it, and a pause cannot be scheduled for later.

## 2. The ruled record (operator, 2026-12-14)

- **Q1 = A** — the reopen control on the closed row itself.
- **Q2 = A** — the span badge wording ("paused since … · through …").
- **Q3 AMENDED** — the start is **user-settable**, the **default
  always now**; a future start is a **scheduled pause** ("not for
  backdating … 'next week I am going on vacation'"). A start before
  today refuses, typed. The scheduled pause's semantics/commands/
  folds/fold-clock law: the implementation plan D18–D24.
- **Q4 = A** — the runner closes at the same instant, then the reopen
  applies.
- The reflection drops: yes. The UX journey plan: **ACCEPTED as
  amended** (the amendment added US-5/US-6 and the scheduled-posture
  journeys).

## 3. What the amended sheet shows

- §1 unchanged (the current looks: golden crops + the approximated
  populated overlay and paused badge).
- §2.1/§2.2 keep the original option cards unchanged (the template's
  law); §2.3 is new: the **current pause editor** (approximated from
  `habits.slint`'s pause grammar — one typed through-date field,
  commit, cancel; no committed golden captures it) beside **two
  labelled start-control layouts** — A "Starts" always visible beside
  "Through" (recommended: both dates one reading apart, no modes,
  today's default keeps pause-now at zero extra input) and B a
  collapsed "Schedule for later" toggle (the pause-now case stays a
  one-field form; the schedule hides behind a click) — plus the
  **scheduled badge** specimen beside the ruled active badge, at 1.0
  2x and kiosk 0.5 2x.
- §3 renamed **Ruled direction**: renders the winning combination
  (the row control, the active badge, the scheduled badge).
- §4: Q1/Q2/Q4 rows marked RULED with the picks, Q3 marked RULED AS
  AMENDED, and **Q5** RULED A (2026-12-14, #1524; the start-control
  layout is the always-visible "Starts" field).

## 4. Token changes per option

None — as before. Every surface reuses the existing tokens (menu/badge
roles, the danger tone for refusals); the start field is the existing
text-field anatomy; the scheduled badge differs from the active badge
in wording only, not in chrome. No `ui/theme.slint` change proposed.

## 5. Goldens each option would touch

- Q1-A (ruled): `track-entries-1.0-1000.png` is **unchanged** — the
  control renders only on *closed* rows and the golden captures the
  overlay's empty state.
- The pause picker and the scheduled badge: no committed golden
  captures any pause surface, so **no golden changes**; the census's
  golden notes get a dated line, not a re-baseline.

## 6. Q5 — RULED A (operator, 2026-12-14, recorded on #1524)

The start-control layout is **A**, the second always-visible date field
"Starts" beside "Through" (default "now"); **B**, the collapsed
"Schedule for later" toggle, is rejected. The sheet's §2.3 layout A
is the build target for the pause-picker journeys.
Everything else in the round is ruled; the dispatcher sends this sheet
to the operator for Q5 alone.

## 7. Honest-approximation ledger (summary)

Measured: the two golden crops named on the sheet (the overlay's
position/empty state; the habits rows section). Everything else — the
populated entries list, the current pause editor, the proposed pickers,
the badges, the ruled renders — is an HTML approximation from source at
token sizes. Browser rendering differs from Skia/Slint by up to half a
pixel on curves. No golden was re-baselined; the ruled combination is
recorded, and its real-pixel evidence lands with the UI chunk's own
goldens.
