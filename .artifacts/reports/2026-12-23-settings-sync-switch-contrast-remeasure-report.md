# Re-measurement report: the settings "Switch to Sync via this Connection" label is NOT sub-floor (#2285)

- **Date**: 2026-12-23
- **Kind**: stage-1 planner facts report (dispatch chunk #2285) — the
  dispatch's STOP clause fired: the label is already at/above the
  project's contrast floor on today's `origin/main`, so no plan was
  written and no colour change is proposed. This report is the evidence
  the dispatcher closes the issue on.
- **Base**: `origin/main` @ `2d9cc285b` (2026-12-23), branch
  `fix/settings-sync-switch-contrast-2026-12-23` (unmerged planner
  branch — the dispatcher may repoint links at main if it lands this
  artefact).
- **Method**: reading + `python3` (PIL/numpy) on the committed goldens +
  `scripts/layout_review.py` over the committed corpus. **Zero cargo
  runs** (dispatcher ruling for this lane). The WCAG 2.x arithmetic is
  the project's own (`contrast_ratio`, defined once in
  `crates/taskboard-ui-slint/src/presentation.rs`, mirrored in
  `scripts/layout_review.py:598-625` "transcribed byte-for-byte").

## Verdict

The 3.91:1 figure in #2285 is a **scale-0.5 rasterization artifact**, not
a token pair. The label paints `Theme.text-secondary` (`#a6abbd` =
(166,171,189)) on `Theme.surface` (`#1d2028` = (29,32,40)) — the
designed **disabled TextButton** affordance — which measures **7.12:1**,
comfortably above the project's 4.5:1 Body floor, in both palettes, at
every surface the role is declared on. The analyzer itself measures
**7.12:1** for this exact label on the scale-1.0 goldens; only the
scale-0.5 golden yields 3.91:1, because at half resolution no pixel in
the line carries the raw ink (the brightest are 60–65% blends), exactly
the failure mode `layout_review.py`'s own calibration comment documents
(Q1_MIN_LINE_HEIGHT_PX, `scripts/layout_review.py:200-206`: "at scale
0.5 ... the measured ratio would report rasterization, not the token
pair").

## 1. The label's trace (file:line, all read on the base commit)

| hop | site | fact |
|---|---|---|
| copy home | `crates/taskboard-ui-slint/src/presentation.rs:7065-7072` | `files_board_action_label(FilesBoardAction::Switch)` → "Switch to Sync via this Connection" (the `:7068` the issue cites) |
| adapter | `crates/taskboard-ui-slint/src/adapter/settings.rs:579-583` | `action_label: row.action.map(files_board_action_label)` on the `ConnectionItem` |
| mount | `crates/taskboard-ui-slint/ui/views/settings-view.slint:1438-1444` | `if item.action-label != "": TextButton { label: item.action-label; enabled: item.action-enabled && !SettingsModel.busy; ... }` |
| ink | `crates/taskboard-ui-slint/ui/widgets/text-button.slint:129-131` | `label-color()` = `enabled ? Theme.text-primary : Theme.text-secondary`; the #1674 disabled-label law comment at `:124-128` |
| background | `crates/taskboard-ui-slint/ui/widgets/text-button.slint:95-104` | disabled normal+regular → `Theme.surface`; `:114-123` border thickness 0 when disabled+rest (the borderless look) |
| enable rule | `crates/taskboard-ui-slint/src/presentation.rs:7190-7194` | `action_enabled = files_on && !board.archived` for Switch (only Rebind is exempt from `files_on`) |
| tokens | `crates/taskboard-ui-slint/ui/theme.slint:59,73` + `crates/taskboard-ui-slint/src/palette.rs:93,99` | dark `surface` #1d2028, `text-secondary` #a6abbd (mirror-parity test pins .slint ≡ palette data) |

So the measured line is **one role at one posture**: the *disabled*
`TextButton` affordance (`text-secondary` on `surface`). It is not a
sub-floor role anywhere: `text-secondary` is a declared Body pair against
EVERY_SURFACE in both palettes (`crates/taskboard-ui-slint/src/token_tests.rs:173`)
and every declared pair passes (§3 below).

**Why the golden shows the disabled posture**: the settings fixture
(`golden_state_enriched_at + bound Deck connection + the divergence
general fixture`, `tests/goldens/manifest.toml` rows for
`settings-0.5-1000`/`settings-1.0-*`) has files sync **off**, so
`action_enabled` is false for the Switch row (`presentation.rs:7193`);
the default settings cells additionally render "the roam rows'
divergence furniture" (an op in flight → `SettingsModel.busy`), which
gates every roster button off (`settings-view.slint:1440`). The
dedicated rest-posture cell `settings-enabled-1.0-1000`
(`tests/atlas/legacy_remount.rs:143-158`, Decision 53 option a, #2032)
shows the enabled posture (bordered, primary ink) for the buttons whose
rule permits it — and the *same* 7.12:1 for the still-disabled Switch
row. A disabled affordance is additionally exempt under WCAG 1.4.3
(inactive components); the project holds it to AA Body anyway (#1674)
and passes.

## 2. Pixel facts (PIL/numpy on the committed PNGs)

- `settings-0.5-1000.png`, region (860,310)–(950,328) around the issue's
  (867,316): dominant colour (29,32,40) = `surface` (1216 px); **no
  pixel reaches the raw ink (166,171,189)**. The brightest text pixels
  are (112,116,130) (15 px) and (118,122,136) (9 px) — `text-secondary`
  blended ~60–65% over `surface` (166·0.66+29·0.34 ≈ 120). Blends at
  3.50–3.91:1. The green badge fill (45,68,59) is the Badge's success
  treatment, unrelated.
- `settings-1.0-1000.png` at scale 1.0 shows the same row
  (visually verified crop: "dev | [Synced via this Connection] | Switch
  to Sync via this Connection"); the analyzer's pipeline (§3) measures
  the Switch line's ink at **exactly (166,171,189)** — the raw token.
- `settings-light-1.0-1000.png` does **not** paint this label: it is the
  signed-out settings posture (sign-in form, Keymap, Interface scale,
  Theme, General, Focus — no connection cards/roster; visually verified).
  The light-side truth for this role is the token law (§3), not a
  golden.

## 3. The analyzer's own measurements (its exact pipeline, run per golden)

Harness: `layout_review.py` loaded as a module; `content_mask` →
`connected_components` → `detect_t1` → `_eval_q1_line` per line — the
identical code path the corpus run uses.

| golden | Switch line (phys px) | ink | bg | ratio | em | class | verdict |
|---|---|---|---|---|---|---|---|
| settings-0.5-1000 (scale 0.5) | x 869..943, y 318..325, h 8 | (119,124,139) | (29,32,40) | **3.91:1** | 22.9 | Large (3.0) | passes today; artifact ink |
| settings-1.0-1000 | x 740..966, y 628..641, h 14 | **(166,171,189)** | (29,32,40) | **7.12:1** | 20.0 | Large | passes |
| settings-1.0-1500 | x 1240..1466, y 628..641 | **(166,171,189)** | (29,32,40) | **7.12:1** | 20.0 | Large | passes |
| settings-1.0-600 | x 340..566, y 628..641 | (166,171,189) | (29,32,40) | 7.12:1 | 20.0 | Large | passes |
| settings-enabled-1.0-1000 | x 740..966, y 583..596 | (166,171,189) | (29,32,40) | **7.12:1** | 20.0 | Large | passes (still-disabled row) |

The 0.5 row **reproduces the issue's every number** (ink (119,124,139),
bg (29,32,40), 3.91:1, em 22.9, padded box 79×12) — the issue measured
this exact artifact. The sibling 0.5-scale labels ("Sync via this
Connection" h=6, "Restore" h=6) measure 3.96:1/3.91:1 blends too but are
skipped by the ≥8-px height gate (`layout_review.py:1122-1123`) — the
Switch line slips through only because its 8-phys-px height sits exactly
on the gate boundary.

Corpus oracle totals at base `2d9cc285b` (`python3 -B
scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens`,
exit 0): **117 goldens, 2578 findings; Q1: 1** — and that single Q1
finding is `habit-history-1.0-1000` ("ink (120,122,128) on (66,70,84) →
2.2:1, Large"), a different surface and not part of this chunk. Today's
analyzer emits **no** finding for the settings label; the issue's
"masked as Large" framing is correct only in the sense that the 0.5
artifact passes at the Large class.

## 4. The WCAG 2.x arithmetic (the project's own `contrast_ratio`)

Per-channel linearization c/255 → (c ≤ 0.04045 ? c/12.92 :
((c+0.055)/1.055)^2.4), L = 0.2126R+0.7152G+0.0722B, ratio =
(L_hi+0.05)/(L_lo+0.05):

| pair | ratio | floor | verdict |
|---|---|---|---|
| filed: (119,124,139) on (29,32,40) | 3.91:1 | — | the 0.5 blend artifact |
| **dark disabled: text-secondary × surface** | **7.12:1** | 4.5 Body | **pass** |
| text-secondary × background | 7.91:1 | 4.5 | pass |
| text-secondary × surface-raised | 6.27:1 | 4.5 | pass |
| text-secondary × surface-hover | 5.34:1 | 4.5 | pass |
| dark enabled: text-primary × surface-raised | 11.92:1 | 4.5 | pass |
| **light disabled: text-secondary × surface** | **5.69:1** | 4.5 Body | **pass** |
| light: text-secondary × background | 6.05:1 | 4.5 | pass |
| light: text-secondary × surface-hover (declared worst) | 4.82:1 | 4.5 | pass (matches palette.rs's "≥ 4.8:1" tuning note) |
| light enabled: text-primary × surface-raised | 11.06:1 | 4.5 | pass |

## 5. The project's contrast law (cited, not invented)

- Floors: `crates/taskboard-ui-slint/src/token_tests.rs:99-128` — Body
  ≥ 4.5:1, Large ≥ 3.0:1, NonText ≥ 3.0:1; "a failing pair is fixed in
  the tokens, never waived" (#1450 remediation note).
- The role's duty: `token_tests.rs:164-204` — `text-secondary` ×
  EVERY_SURFACE at `MinRatio::Body`, both palettes; the dedicated
  disabled-label test at `token_tests.rs:844-856` ("disabled label ink
  Theme.text-secondary on {surface} ... below AA Body 4.5:1" would fail
  the suite if the pair regressed) — the #1674 disabled-label contrast
  contract, enforced as a cargo test that is green on the base.
- Light tuning note: `crates/taskboard-ui-slint/src/palette.rs:110-117`
  (every declared pair meets its class floor on the worst light
  surface).
- Analyzer floors: `scripts/layout_review.py:175-176` (BODY_MIN_RATIO
  4.5 / LARGE_MIN_RATIO 3.0), method "per token_tests.rs".
- The 0.5-scale rasterization caveat is the analyzer's OWN law:
  `scripts/layout_review.py:200-206` (Q1_MIN_LINE_HEIGHT_PX calibration:
  "at scale 0.5 ... every pixel is a blend ... the measured ratio would
  report rasterization, not the token pair") and `:188-198`
  (Q1_INK_EXTREME_PERCENTILE: the 25%-tail version sagged
  known-compliant text-secondary "7.1:1 declared" to 2.6:1 measured).
- The base-scale legibility question (is 0.5-scale text *legible*, as
  opposed to contrast-compliant) is already a tracked work item:
  #1894 (text-size-floor audit over the atlas base-scale cells).

## 6. Golden-facts answers the dispatch asked for

- **Goldens that paint this label** (dark): `settings-0.5-1000.png`,
  `settings-1.0-600.png`, `settings-1.0-1000.png`,
  `settings-1.0-1500.png`, `settings-enabled-1.0-1000.png` (all verified
  by the §3 measurements). No light golden paints it (§2). The cascade
  overlay golden was not measured (its roster sits under the scrim;
  immaterial here).
- **PNG bytes vs sidecar**: a colour-only change would move PNG bytes
  only — the `.geometry.toml` sidecars carry geometry/labels, no colour.
  Moot in this chunk: **no golden moves**; nothing re-baselines.
- **`scripts/regen-atlas-goldens.sh`**: **absent** on this base
  (`ls scripts/` today; PR #2273 queued to add it). Any future chunk
  that does move goldens must use the spelling that exists when it runs.
- **Sidecar completeness note** (context, no action): the roster
  TextButtons appear in **no** settings sidecar (only
  `TextField::eye-button` "Reveal" and `Toolbar::pill-stop` "Stop
  tracking" carry Button rows). This was #2032's concern, closed with
  the `settings-enabled-1.0-1000` cell as the visible-TextButton
  evidence; the sidecar rows themselves remain absent — noted here so
  nobody reads the sidecar as proof the buttons are unmounted.

## 7. Consequence for #2265 (the em-estimator chunk) — filed as a new backlog issue

Once #2265's honest estimator reclassifies this line as Body (em ≈ 16
logical px), Q1 will emit a **false fix-now finding** on
`settings-0.5-1000` (3.91:1 < 4.5) unless Q1's sub-scale handling
changes first (or simultaneously): at scale < 1.0 the ink sampler cannot
isolate core glyph pixels — its own calibration law says so — so any
Body-class judgment there measures rasterization. Sibling analyzer
accuracy issues: #1912 (modal-panel blindness), #2281 (chip-as-line).
Filed: see the issue this report's dispatch comment links (backlog,
`testing`, p3, `effort:medium`, `scope:existing`).

## 8. What this chunk did NOT do

No plan (STOP clause), no colour change, no mockup sheet (there is no
operator choice to offer: the tokens pass the enforced law; re-litigating
#1674's disabled-label ruling would be a design-round matter, not a
mockup), no goldens touched, no cargo run, no push, no PR. Worktree:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-settings-sync-switch-contrast-2026-12-23`
(branch `fix/settings-sync-switch-contrast-2026-12-23`), commits: this
report only.
