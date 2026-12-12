# Account-Removal Cascade — Confirmation-Form Mockups — Companion Report (#700 Q1)

- **Date**: 2026-12-12
- **Sheet**: `.artifacts/reports/2026-12-12-account-removal-cascade-confirm-mockups.html`
  (self-contained; open locally — repo-relative golden crops resolve from the checkout).
- **Branch**: `docs/account-cascade-confirm-mockups` (based on `origin/main`).
- **Question**: issue #700 ruling question **Q1** — the confirmation form for the ruled
  account-removal cascade (Q2–Q5 ruled 2026-12-12; this is the only open ruling).
- **Spec**: dispatch plan `2026-12-07-account-removal-cascade-dispatch-plan.md` §A.2/D1 and
  §A.3 (branch `docs/land-ruled-design-rounds`); AGENTS §7 mockup-first ruling (2026-12-04).

## Ruling (recorded on #700, 2026-12-12)

- **Q1 — confirmation form: option B**, the destructive-confirm overlay.
- **Q1a — titles: show ALL of them** — the overlay lists every affected board; the list
  scrolls when it is longer than the space the dialog allows. No cap, no elision of the
  count (long titles wrap).
- **Q1b — wording: approved as proposed** ("Removes this account and unbinds 3 boards (…);
  the boards stay on this device."; the zero-bound card keeps today's wording).
- **New rule from the same ruling — buttons must look like buttons.** The sheet's
  text-only confirm/cancel controls were rejected; dialog buttons get borders like the
  other buttons in the application. The project's one default button widget is the
  existing `TextButton`
  (`crates/taskboard-ui-slint/ui/widgets/text-button.slint` — no new widget); the rule
  lands in chunk 2 of the dispatch plan (overlay buttons via the ModalDialogHost
  `DialogButton`/cta treatment; `ConfirmStrip`'s text-style branch adopts the
  always-on-border treatment).

Consequence recorded in the dispatch plan: the "no overlay-list confirmation unless
Q1 = B" carve-out is lifted; chunk 2 is re-scoped for the overlay and the round is
READY. The HTML sheet above stays as landed — it is the record of what was asked; the
goldens were not re-baselined.

## Options and one-line trade-offs (as written on the sheet)

- **A — Adaptive armed strip (recommended)**: Today's arm-then-confirm strip on the account
  card, its message now naming the consequence — the number of boards that will be unbound and
  their titles (elided when long) — plus "the boards stay on this device". No new surface, no
  new callbacks.
- **B — Destructive-confirm overlay**: A dialog listing each affected board (title +
  connector) with Confirm / Cancel — most informative for many boards, but a new overlay
  surface, new callbacks, and a keyboard model: a substantially bigger chunk.
- **C — Count-only strip**: Same strip as A, but the message names only the count — "…unbinds
  3 boards; the boards stay locally" — simplest to build, but the user cannot see *which*
  boards before confirming.

## Ruling questions (as posted on the sheet; to be posted on #700)

- **Q1** — When you click Remove on an account that still has boards bound, what should the
  confirmation show? **A** one-line message on the card naming the count and the boards'
  titles (recommended) · **B** a pop-up dialog listing every affected board · **C** a
  one-line message naming only the count.
- **Q1a** — If A: when an account has many bound boards, how many titles should the message
  name before collapsing the rest into "…and 2 more"? **A** name all of them and elide long
  ones (mocked) · **B** cap at 3 · **C** cap at 5.
- **Q1b** — Do you approve the consequence copy "Removes this account and unbinds 3 boards
  (…); the boards stay on this device." (and the zero-board card keeping today's wording)?
  **A** approve as mocked · **B** reword.

Q2–Q5 of the plan are already ruled (2026-12-12) and are restated on the sheet's "Ruled so
far" banner, not re-asked.

## Root causes / current-state anchors (re-located by content at this branch's `origin/main` base)

The plan cited `src/adapter/settings.rs`; the file lives at
`crates/taskboard-ui-slint/src/adapter/settings.rs` — line ranges verified by content:

- **The armed strip on the account card** —
  `crates/taskboard-ui-slint/ui/views/settings-view.slint:1056-1067`: the
  `if item.armed: ConfirmStrip` (inline shape, text button style, `destructive: true`),
  static message `"Removes this connection and its remote bindings; local boards stay."` at
  `:1060`, confirm/cancel routing `:1063-1064`. The Remove `TextButton` arms at `:1045-1051`;
  callbacks declared at `:658-665`; the `armed` item flag at `:175-180`.
- **The adapter arm/confirm seam** —
  `crates/taskboard-ui-slint/src/adapter/settings.rs:1497-1534`: `settings_remove_item`
  (`:1498`) arms (`:1512`), disarms (`:1519`), confirm matches the armed `ItemAddr` against
  the addressed item (`:1527-1534`); the armed flag is mirrored per row on each push
  (`:751-766`).
- **The guarded refusal** — `crates/taskboard-app/src/ui_requests.rs`:
  `remove_connection` at `:1528-1572`, refusal
  `if any_live_board_bound_through(...) { return Err(SettingsError::BindRefused); }` at
  `:1549-1551`; the predicate at `:1588`; `BindRefused`'s status copy stays for the
  attach/publish/move paths (`:1643`, `:1847`, `:2153`, `:2191`, `:2306`).
- **The "form went stale" carrier (ruled Q5)** — `SettingsError::Gone`'s copy
  "The form went stale; reopen the settings and try again." in
  `crates/taskboard-ui-slint/src/settings_status.rs:66`.
- **The confirm-strip primitive** —
  `crates/taskboard-ui-slint/ui/widgets/confirm-strip.slint` (inline/framed shapes, icon/text
  button styles, destructive tint grammar per ruling 44b).

## Token changes per option

**None.** All three options reuse the existing tokens: the strip is caption-size danger-tinted
copy plus text buttons (ruling 44b grammar); the overlay (B) sizes from the existing
`--dialog-min-width` / `--dialog-max-width` / `--color-scrim` tokens. No token is minted,
re-pointed, or re-baselined.

## Goldens each option would touch

**None.** The committed settings goldens
(`crates/taskboard-ui-slint/tests/goldens/settings-1.0-600.png`, `settings-1.0-1000.png`,
`settings-1.0-1500.png`, `settings-light-1.0-1000.png`) show resting cards only — arming is a
transient state the golden journeys (`golden_visuals.rs:1370-1387`) do not capture. The
zero-bound state keeps today's copy byte-identical, so even resting renders are unchanged.
Any new coverage for the N-bound armed strip would be *new* snapshots, not re-baselines.

## Goldens cropped by the sheet

- `crates/taskboard-ui-slint/tests/goldens/settings-1.0-1000.png` — crop (16, 430) 968×44:
  the `alice @ https://nextcloud.example` account card header with its Remove button
  (measured current look).

## Mockup-sheet craft notes

- Built from `.artifacts/templates/mockup-sheet.html`; the embedded
  `<style id="mockup-tokens">` block is the template's generated block (kept verbatim;
  `python3 scripts/mockup-tokens.py --check` green). No colour value is hand-copied — every
  specimen references `var(--color-*)` / `var(--semantic-*)` / geometry tokens.
- The current armed strip is labelled "approximated from source" (transient state, no
  golden); every alternative is labelled an HTML approximation.
- Coverage: both palettes via the template's palette switch (option A re-skins entirely from
  tokens); 1.0 and 0.5 scales shown for the strip variants (the strip is the small-screen
  risk), plus a 1x-zoom elision cell for option A.
- Realistic case: three bound boards (Kitchen Renovation — Deck, dev — Files, and a long
  "Pantry inventory and seasonal restock — consolidated shopping lists, vendor contacts, and
  the shelving audit" — Deck) exercising the elision behaviour in the strip and in option B's
  dialog rows.

## Status

Mockups only — no implementation, no golden re-baselines. Q1 (with Q1a/Q1b) was asked with
this sheet per the 2026-12-04 operator ruling and RULED 2026-12-12 (see the Ruling section
above); chunk 2 of the dispatch plan is re-scoped for the ruled overlay and the round is
READY.
