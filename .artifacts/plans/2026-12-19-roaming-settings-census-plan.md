# [Plan] Roaming settings consumption — chunk 3: census slice + round DoD — Stage-1 Plan

- **Date**: 2026-12-19
- **Kind**: stage-1 plan for dispatch chunk 3 of the roaming-settings
  consumption round (issue #701) — the docs-only census/DoD record
  that closes the round. Zero code diff.
- **Naming note (recorded deviation)**: the dispatch plan's Prompt 3.1
  names plan file `2026-12-17-roaming-settings-census-chunk3-plan.md`;
  the dispatcher's stage-1 message directs this file's name (dated by
  its authoring date). The dispatcher's name is authoritative; same
  precedent as the chunk-2 plan's naming note.
- **Origin** (normative): the ACCEPTED UX journey plan
  `.artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md`
  §2 (matrix + rulings R-1..R-6) and §9 (DoD); the dispatch plan
  `.artifacts/plans/2026-12-17-roaming-settings-consumption-dispatch-plan.md`
  §0/§1/§4/§6/§8; the chunk-2 plan's D-c13 (the census rows chunk 3
  records); the rulings report
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  (Decisions 32–35, 37–42; Decisions 23/24 recorded on issue #701).
- **Status**: DRAFT — committed on `docs/roaming-settings-census` for
  the dispatcher; stage 2 implements it, stage 3 reviews.
- **Worktree**: `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-roaming-settings-census`
  (branch `docs/roaming-settings-census`, created off fetched
  `origin/main` = `52efe58de`; worktree-doctor green at creation:
  34.2G target dirs / 200G budget, 216.8G free, floors OK).

## 0. Landed state (verified in this worktree at `52efe58de`)

Chunks 1–2 are MERGED: PR #1999 (merged 2026-12-17; tip
`8c7e783bf`) and PR #2009 (merged 2026-12-19; tip `52efe58de`).
Verified deliverables, with anchors:

- **Chunk 1 (merge/publish/adopt/facts)**: the pure fold
  `crates/taskboard-domain/src/settings.rs::merge_roaming_settings`
  (:1070), `RoamingPosture` (`settings.rs::RoamingPosture`, :1002),
  the snapshot's `roaming_postures` map (`settings.rs` :747);
  `StateCommand::PublishRoamingSetting`
  (`crates/taskboard-domain/src/messages.rs` :996); CLI
  `config adopt <key>` (`cli.rs` :2153 →
  `commands/config.rs::adopt` :957); the `config facts` posture
  column (`crates/taskboard-app/src/ui.rs::settings_roaming_facts`
  :743); Decision 34's field-level-unset = whole-setting-unset
  (`commands/config.rs` :845–846).
- **Chunk 2 (divergence UI)**: the per-row furniture
  (`settings-view.slint::RoamingFactsLine` :556 — badge :563, the
  `fleet:` caption :567, the Adopt pick :581 with `adopt-enabled` =
  Decision 39's env-locked-disabled rule), the pinned banner with
  "Next differing ›" (:1013, Decision 38), the callbacks
  `roaming-adopt-picked`/`roaming-differs-next-picked` (:863/:869)
  mounted window-level (`app-window.slint` :391/:396), the adapter
  seams (`adapter/settings.rs::settings_roaming_adopt_picked` :2584,
  `roaming_row_facts` :3260, kiosk suppression at :1017), the
  seam-inventory rows (`tests/inventory/seam_inventory.rs` :186/:189),
  Decision 41's focus-timing summary line (:1857–1869), Decision 42's
  four-duration fleet form (`ui.rs::roam_value_display` :694, the
  FocusTiming arm), the guard test
  `every_roaming_setting_has_an_editor_seam` (`ui.rs` :1669), the
  journey tests (`tests/journeys/roaming_settings_journeys.rs`:
  us5_s1 :143, us5_s2 :188, us5_s3 :225, us5_s4 :263,
  us4_s1 summary-line :321, us4_s3 :384, us4_s4 :422, us4_s4 ring
  target :502, us4_s1 posture fold :546, us6_s2 :621), the new
  `settings-0.5-1000.png` golden, and the app-lane journey tests
  (`us1_s1` `ui.rs` :1720 … `us6_s1_kiosk_merge_is_platform_invariant`
  `ui.rs` :1911, `us5_s3` CLI `commands/config.rs` :3259).
- **DoD oracle baseline**: `scripts/ux-coverage.sh
  .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md
  --gate --root .` → `checks: 42, FOUND: 42, MISSING: 0, …`, exit 0
  (run on this branch, 2026-12-19). This is the round's final gate;
  re-run after the census edit and recorded in the report.

## 1. Issue #701 acceptance check (all met — closure may be claimed)

| #701 criterion (body + accepted plan DoD) | Where met |
|---|---|
| Merge the roaming home into the effective settings projection (config device-authoritative; roaming fills unset keys) | chunk 1: `merge_roaming_settings` + the app-lane mints; tests `us1_s1`, `us2_s2`, `us3_s1`, `us3_s2`, `us6_s1` |
| Surface roaming-vs-local divergence in the settings UI (see/adopt/override) | chunk 2: the badge/caption/Adopt furniture + banner + ring; CLI twin `config adopt`; `config facts` posture column |
| Publish-back (ruled YES, Decision 23) | chunk 1: `PublishRoamingSetting` + the write-port stamp; tests `us7_s1..s4`; Decision 35 bounds the boot-read case |
| UX plan §9: gate exits 0 | verified above (42/42, exit 0) |
| UX plan §9: every P1 journey completes incl. escapes | all 18 gate journey rows FOUND; US-6's tests exist (`us6_s1`, `us6_s2`) — the gate's non-emission of US-6 rows is the recorded script gap #2002, not a journey gap |
| UX plan §9: walkthrough executed; findings homed | chunk-2 stage-3 review outcome recorded on PR #2009 (its one finding — the label-rename regression — was fixed on the branch; no MINOR findings left unhomed); #2003 closed at merge (Decision 42); the surviving recorded debt is #2002, cited in the census |
| UX plan §9: matrix absences ruled; census updated | R-1..R-6 closed (Decisions 23/24) + Decisions 33/35/37–42 recorded; the census slice lands with this chunk |
| UX plan §9: non-goals filed | all six rulings closed; no new non-goal homes this round |

Conclusion: **`Closes #701` in the census commit body** (it fires at
the PR's merge; the dispatcher owns the merge and the at-merge
bookkeeping per dispatch §8).

## 2. The census edit (exact content)

One appended round section in `docs/ux-surface-census.org`, inserted
immediately before `* Appendix: diff against the phase-2 seed`
(mirroring the recorded-round shape of Medium Batch M1b et al.):
section heading `* Roaming settings consumption (2026-12-19) —
fleet-synced settings: merge, divergence surfacing, publish-back`,
an Origin paragraph (the UX plan; Decisions 23/24 on #701; Decisions
32–35 and 37–42 in the rulings report; PRs #1999/#2009; chunk 3 =
this branch), then:

**Capability × surface matrix** (six rows; every non-Settings
GUI cell = `— (R-5)`; the kiosk posture is R-5's ruled absence —
the merge itself is platform-invariant and pinned by `us6_s1`):

- `settings.roaming_merge` — Settings: D+ (US-1/US-2/US-3 — the merge
  is invisible except through the effective values the editors echo);
  evidence `settings.rs::merge_roaming_settings`,
  `settings.rs::RoamingPosture`, the snapshot's `roaming_postures`
  map; tests `us1_s1_merge_fills_unset_keys_from_roaming_home`,
  `us3_s1_explicit_toml_key_wins_and_marks_both_present`,
  `us6_s1_kiosk_merge_is_platform_invariant`. CLI: U (`config get`
  shows the effective values).
- `settings.roaming_divergence_display` — Settings: D (US-4 — the
  per-row badge + `fleet:` caption + the pinned differing-count
  banner); evidence `settings-view.slint::RoamingFactsLine`, the
  banner mount (`settings-view.slint:1013`), the fold
  `adapter/settings.rs::roaming_row_facts` gated on `self.kiosk`
  (:1017 — the kiosk mount is the ruled absence); journeys
  `us4_s1_posture_badge_folds_the_typed_enum`,
  `us4_s3_banner_mounts_iff_a_key_differs`. CLI: E (`config facts`
  posture column, `ui.rs::settings_roaming_facts`; test
  `us4_s2_facts_carry_the_roaming_posture`).
- `settings.divergence_ring_scroll` — Settings: D (US-4/S4 — the
  banner's one button, pure navigation, no command); evidence the
  callback `roaming-differs-next-picked` (`settings-view.slint:869`,
  mount `app-window.slint:396`), the inventory row
  (`seam_inventory.rs:189`); journeys `us4_s4_ring_button_scrolls_
  and_focuses_the_next_differing_row` and Decision 41's
  `us4_s4_ring_lands_on_the_focus_timing_summary_line`. CLI: — (R-5).
- `settings.roaming_adopt` — Settings: E (US-5 — the per-key Adopt
  pick, one click per setting; env-locked rows render it DISABLED,
  Decision 39); evidence `roaming-adopt-picked`
  (`settings-view.slint:863`, mount `app-window.slint:391`),
  `adapter/settings.rs::settings_roaming_adopt_picked`,
  `UiRequest::AdoptRoamingSetting` (`requests.rs` :1173); journeys
  `us5_s1..us5_s4`. CLI: E (`config adopt <key>`, `cli.rs` :2153 →
  `commands/config.rs::adopt`; test
  `us5_s3_cli_adopt_removes_the_local_override`).
- `settings.roaming_publish` — Settings: E (US-7 — every roam-set
  editor commit publishes, Decision 23/24); evidence
  `StateCommand::PublishRoamingSetting` (`messages.rs` :996); tests
  `us7_s1_local_roam_set_write_stamps_and_publishes`,
  `us7_s4_equal_value_publish_is_a_silent_no_op`; Decision 35's
  bound (a boot-read edit applies locally, no publish). CLI: E
  (`config set` / external config-file edits publish via the
  live-reload observation; `config get` shows the effective value).
- `settings.editor_publish` (guard) — Settings: E (the pre-existing
  editors, Decision 24 — every roam-set key editable); evidence the
  invariant test `every_roaming_setting_has_an_editor_seam`
  (`ui.rs` :1669). CLI: — (R-5).

**Rulings (Roaming settings consumption)** — one table, the
ID/Ruling/Authority/Home shape: R-1 (publish-back, Decision 23),
R-2 (badge+banner+ring together, Decision 23), R-3 (no adopt-all,
Decision 23), R-4 (the 15-key roam-set pin stands, Decision 23),
R-5 (kiosk: silent apply/publish, no divergence UI — the
`us6_s2_kiosk_mounts_no_settings_affordance` pin, Decision 23),
R-6 (Q6 moot — every roamer has an editor; the guard test,
Decision 24), D-33 (the device's explicit config value runs; the
differs badge + Adopt), D-34 (a field-level unset unsets the whole
roam setting; #1997), D-35 (a boot-read edit does not publish),
D-38 (the banner stays pinned), D-39 (Adopt disabled on env-locked
rows), D-40 (converged rows stay unmarked), D-41 (the focus-timing
furniture mounts on a summary line under the Focus header), D-42
(the fleet value's four-duration form; #2003 closed).

**Known debt note** (a short paragraph after the rulings table):
#2002 — the ux-coverage gate emits no US-6 rows, so the kiosk-gate
tests can never resolve FOUND; the round's exit-0 is measured over
the 42 emitted rows and the kiosk pins themselves pass
(`us6_s1`, `us6_s2`).

No other census slice changes: the Settings slice's standing rows are
unaffected (the knob/facts/env rows keep their evidence); the round
section is the self-contained record, per the M1b precedent.

## 3. Bookkeeping decisions

- **CHANGELOG**: no change. The #701 entry landed with chunk 2
  (`CHANGELOG.md` "### Added", the "Roaming settings consumption
  (#701)" bullet) and accurately covers chunks 1–2 (merge, publish,
  adopt CLI, facts column, badge/banner/ring/Adopt, kiosk silence,
  env-locked disabled, Decision 41's summary line implied by the
  landed renders). Verified 2026-12-19.
- **Outcome notes**: not appended to the UX/dispatch plans. Neither
  the ux-journey-plan template nor `docs/ux_planning.org` requires an
  outcome section (the §9 DoD checklist lives in the plan; the census
  records the round; the render rulings are recorded in the rulings
  report, commit `25a9b2c27`). Appending one would rewrite accepted
  history for no framework requirement — skipped deliberately.
- **#701 closure**: `Closes #701` in the census commit body only
  (fires at merge); no issue edit by this stage.
- **Walkthrough findings**: none new in this docs-only chunk; the
  chunks' recorded homes are cited in the census section (the debt
  note). New out-of-scope discoveries, if any occur during stage 2,
  become `backlog:` issues per the standing authorization.

## 4. Stage-2 execution order

1. Commit this plan (`docs(plan): chunk 3 — roaming settings census +
   DoD`).
2. Append the census section per §2 (docs-only diff).
3. Re-run the gate: `scripts/ux-coverage.sh
   .artifacts/plans/2026-12-16-roaming-settings-consumption-ux-plan.md
   --gate --root .` — must stay exit 0 (42/42).
4. Commit the census edit: `docs(census): the roaming settings
   consumption slice` with a body stating the round's close and
   `Closes #701`.
5. Report: plan path, the AC check, the census anchors, the
   docs-only `git diff --stat origin/main...HEAD`, gate numbers.

Never `cargo mutants`; every cargo invocation (hooks may run one on
these docs commits) routes through `scripts/memory-gate.sh`; never
`--no-verify`; no push, no PR from this stage.
