# [Plan] The settings form's fields ride the initial-text mirror channel (#2152)

**Verdict: PLANNED — a four-file, one-idiom channel flip with a RED-first
structural census and a behavioural-equivalence proof.** The settings
view's model-backed text fields are NOT two fields: the measured
population is **22 call-site `text <=> SettingsModel.*` two-way
bindings** (the issue named one call site and one wrapper-internal
alias; §1). Flipping all 22 onto `initial-text:` (+ the two wrapper
pass-throughs, the shipped TippedField idiom) retires the D20a clobber
hazard structurally — after the flip **zero model-backed two-way text
bindings remain anywhere in the app**. The premise correction the plan
owns: the mount pass's `push_settings` call **cannot retire** — it
carries the surface-lifetime draft reset, the freshness render for the
init-before-push ordering window, the disarm render, and the
auto-listings companion (§2d) — what retires is the re-push's ROLE AS
CLOBBER COMPENSATION, recorded in the rewritten D20a law comment.
Nothing user-visible distinguishes the two shapes today (the mount pass
fires synchronously inside `init`, before any paint; §2c), so the
chunk's proof is the dispatcher's sanctioned equivalence shape: a
RED-first structural census (the deliverable, made a law), the settings
golden corpus byte-identical, the whole settings journey families green,
and one new GREEN-by-design revisit pin guarding the retained mount
duty. One chunk, one green commit, one PR closing #2152. Merge class:
**merge-on-green** (behaviour-only; zero committed golden bytes
expected, §7).

Origin: issue #2152 with its dispatcher comment (the line-drift record
at `836b80743`); the landed #2114 family (PR #2196, main `836b80743`)
and its plan
`.artifacts/plans/2026-12-21-text-field-paint-sites-plan.md` (§2d
recorded this deferral); the #2118 widget re-seed
(`ui/widgets/text-field.slint:146-160`, on this tree). Branch
`refactor/settings-form-initial-text-2026-12-22` at `836b80743` =
`origin/main` (no commits yet; this plan is its first).

**Evidence discipline**: this plan ran NO cargo command (read-only
stage — the only exception is the pre-commit hook's gated clippy at the
plan commit). Every `file:line` below was read on this worktree at
`836b80743`. The census's RED expectation is PREDICTED from the grep
population (24 `text <=>` occurrences in settings-view.slint, counted
this pass); stage 2 quotes the actual RED and STOPs if it does not
fail (§4).

---

## 1. Premise check — every model-backed text field in the settings view, verified on this tree

The issue's claim ("the two alias-chain fields: `text <=> root.text` at
:520/:733 and `SettingsModel.scale-echo` at :1727") under-counts and
mis-locates by one class. The verified census of settings-view.slint
(`crates/taskboard-ui-slint/ui/views/settings-view.slint`, 2800 lines):

**1a. The 22 model-backed call-site two-way bindings (the flip
population).** Two wrapper components alias the inner `TextField`'s
buffer upward — `LabeledField` (declared :464-537; its own
`in-out property <string> text` :470, aliased to the field at
`text <=> root.text` :520) and `GeneralField` (declared :714-765; its
own `text` :719, aliased at :733) — and the call sites bind those
wrappers' `text` two-way to `SettingsModel` globals. Every binding
below is a one-line flip site (`text <=> X;` → `initial-text: X;`), X
unchanged:

| # | line | binding target | component | field-edited index |
|---|---|---|---|---|
| 1 | :1179 | `SettingsModel.draft-server` | LabeledField "Server" | 1 |
| 2 | :1191 | `SettingsModel.draft-username` | LabeledField "Username" | 2 |
| 3 | :1364 | `SettingsModel.files-poll-echo` | GeneralField | 16 |
| 4 | :1727 | `SettingsModel.scale-echo` | direct `TextField` (:1708-1737) | 4 |
| 5 | :1824 | `SettingsModel.day-start-echo` | GeneralField | 5 |
| 6-9 | :1945/:1965/:2039/:2059 | `focus-work/-break/-long-break/-every-echo` | GeneralField | 12-15 |
| 10-11 | :2196/:2229 | `tick-echo` / `before-echo` | GeneralField | 6/7 |
| 12-14 | :2317/:2337/:2357 | `poll-echo` / `backoff-initial-echo` / `backoff-max-echo` | GeneralField | 8/9/10 |
| 15-16 | :2396/:2440 | `due-soon-echo` / `upcoming-days-echo` | GeneralField | 11/17 |
| 17-18 | :2481/:2522 | `review-short-echo` / `review-long-echo` | GeneralField | 18/19 |
| 19-20 | :2563/:2604 | `snooze-postpone-echo` / `snooze-spans-echo` | GeneralField | 20/21 |
| 21-22 | :2645/:2686 | `alarm-snooze-echo` / `timer-presets-echo` | GeneralField | 22/23 |

What feeds each target: the adapter's per-pass VM push —
`push_settings` (`src/adapter/settings.rs:725-825`) writes the
connection drafts at :821-822 and the scale echo at :413-418 (via
`push_settings_validity`, the "draft-when-present, live-scale-otherwise"
grammar), and `push_general_settings`
(`src/adapter/settings.rs:1010-1238`) writes every `*-echo` from
`draft.clone().unwrap_or_else(|| gf.echo_of(&vm.snapshot))` (:1090-1093)
plus the validity/error/env-lock/on-restart facts (:1094-1099). The
per-keystroke refresh: EVERY `settings_field_edited` arm stages the
draft then calls `push_settings(window)` in-seam
(`settings.rs:1293-1417`), so the echo tracks typing verbatim while a
draft is staged.

**1b. The two wrapper-internal aliases that STAY.** `:520` (inside
`LabeledField`) and `:733` (inside `GeneralField`) are composition-local
buffer aliases — the TippedField precedent
(`ui/widgets/tipped-field.slint:51`, `text <=> field.text`). They never
touch a model global; the issue's :520 coordinate is one of THESE, not
a flip site. After the chunk they are the only two `text <=>`
occurrences in the file.

**1c. The secret field has NO text binding (premise correction).**
`password-field := LabeledField` (:1198-1211) binds neither `text` nor
anything else model-backed — the view's own comment (:1212-1216): "The
password rides the callback args only — it never lands on any pushed
model property (D26b)", read at the Sign-in click as
`password-field.text` (:1225) through the wrapper-internal buffer alias.
The D20a flip therefore cannot re-own the echo-off contract: the field
mounts empty via the widget's `init` write of the default-empty
`initial-text` (`text-field.slint:183`), and its echo-off surface —
`input-type: password` (:228-230) and `accessible-value: root.secret ?
"" : root.text` (:175) — is untouched by every edit in §3. The existing
pin `the_eye_toggles_locally_without_leaking_the_secret`
(`tests/journeys/settings_surface_journeys.rs:1113`) stays green
untouched.

**1d. Composition-local two-way bindings elsewhere (classified out).**
`ui/compositions/timers.slint:346` and `:381`
(`label-text <=> stacked-label-field.text` / `label-field.text`) are
field-to-field bridges inside the timer-setter composition — no model
global in the chain, no instantiation write-through into any model
property (the #2114 plan §9.1 already classified the TimerWhenField
bridge "a different mechanism by design"). `tipped-field.slint:51` is
the wrapper-internal alias again. Neither is #2152 scope; no issue
filed (no hazard, no debt — the idiom is legal composition-local
state).

**1e. App-wide closure.** The other former `text:`-bound sites are
already on the mirror channel: the recur editor binds
`initial-text: root.model.*` six times
(`ui/compositions/recur-editor.slint:152/:166/:208/:220/:246/:256`) and
the due editor forwards `initial-text` through TippedField
(`ui/compositions/due-editor.slint:28/:115`). After §3's flips the
greppable fact holds: **zero `text <=> SettingsModel`-shaped bindings
anywhere under `ui/`** — the D20a imperative-compensation site class is
retired app-wide, which is exactly what the census (§4 leg 1) turns into
a law for the settings view.

---

## 2. Measured reality — the mechanism, with file:line

**2a. The clobber write-through.** The settings view is if-mounted:
`if (root.current-view == View.settings): SettingsView`
(`ui/app-window.slint:982`) — children instantiate at every navigation
onto the surface. At instantiation each `TextField` runs
`init => { input.text = root.initial-text; ... }`
(`ui/widgets/text-field.slint:182-183`, the write at :183) with
`initial-text` at its default `""` (no settings call site passes it
today). Through the alias chain `input.text <=> text`
(`text-field.slint:51`) → `text <=> root.text`
(settings-view.slint:520/:733) → the call-site `text <=> SettingsModel.*`
(§1a's 22 rows), that write lands IN the model global: **every
model-backed field clobbers its `SettingsModel` echo/draft string to
`""` at instantiation**. This is the recorded r3 D20a hazard
(settings-view.slint:776-782, the mount-seam comment; the widget's
read-only comment `text-field.slint:40-44` records the remount face:
"a conditional input would re-run the two-way text binding's
instantiation write AFTER the mount re-push").

**2b. The mount-pass restore.** The view's
`init => { root.view-mounted(); self.focus(); }`
(settings-view.slint:918-921) fires `view-mounted` synchronously during
instantiation, forwarded at `app-window.slint:985` to the
`on_settings_view_mounted` seam (`settings.rs:3440-3443`) →
`settings_view_mounted` (`settings.rs:3109-3141`), which (1) disarms the
armed strip (:3114), (2) clears `scale_draft` and all 18 general staged
drafts — the surface-bound lifetime (:3115-3135; the docstring
:3103-3108), (3) fires the mount auto-listings — the ONLY call site
(:3139, `replies.rs:178-190` "deferred to the first settings visit"),
and (4) calls `push_settings(window)` (:3140) — the re-push that
restores everything §2a clobbered. `push_settings` is also the cheap
half of EVERY refresh pass app-wide (`refresh.rs:503-515`, the settings
push at :511 runs even when state is unchanged), so the globals are
continuously re-pushed whenever any pass runs.

**2c. Why nothing user-visible distinguishes the two shapes (the honest
equivalence verdict).** The clobber window (instantiation → mount pass)
is inside ONE synchronous dispatch: `init` fires the seam handler
inline (the `install_seam!` body runs on the UI thread;
`mod.rs:1071-1075` records `view-mounted` even firing re-entrantly from
`ensure_tree_instantiated`), and Slint paints only after the event
completes. Nothing can read or paint the clobbered globals in that
window: the journeys drive the window after the dispatch settles, and
the view's own Sign-in read (:1223-1225) is a click, long after. The
#2114 plan already recorded the sibling verdict ("the settings fields
paint correctly today via the mount-pass re-push"). **There is no
honest RED-first behavioural leg, and this plan does not invent one**
(dispatch §(b) fallback). One consequence to keep explicit: the
adapter's own push order means the view can even instantiate BEFORE the
opening pass pushes the echoes (`refresh_forced` writes the view
context at `refresh.rs:588` before its settings push lands later in the
same pass) — so the mount re-push is the freshness guarantee in BOTH
channel shapes, and the flipped shape's paint path (init seed + the
`changed initial-text` re-seed, `text-field.slint:156-160`) corrects a
stale/empty init read exactly the way #2114's §2c table recorded for
the reflection editor ("a mount during set_open reads a stale echo and
the subsequent changed corrects it").

**2d. What "retire the D20a mount re-push" can honestly mean.** The
`push_settings` call at `settings.rs:3140` cannot be deleted: minus the
clobber, it still (i) re-renders the canonical echoes after the mount
clears the staged drafts (a Return-less edit from a previous visit
survives in the VM while unmounted — intermediate refreshes keep
pushing its echo — and the mount clear + re-push is the mechanism that
makes "never survives the surface" true; pinned model-side for the
scale field by `the_scale_echo_renders_the_committed_scale`'s closing
leg, `tests/journeys/settings_surface_journeys.rs:563-644`), (ii) is
the auto-listings' render companion, (iii) renders the disarm, and (iv)
covers §2c's init-before-push window. What retires is the
**compensation**: the write-through that made the re-push load-bearing
for correctness. The plan's deliverable is therefore the idiom
unification + the structural hazard retirement, with the D20a law
comment rewritten to state the new role (§3) — and this correction is
commented on #2152 (done this stage).

**2e. The flip's equivalence, seam by seam (why every contract survives
unchanged).** The adapter seams read callback ARGS and the VM, never
the field buffers:

- Typing: `edited` → `settings_field_edited` stages the draft and
  pushes the echo verbatim (:1293-1417). Two-way shape: the binding
  already mirrors the buffer (the push is a same-value write). Flipped
  shape: the push moves `initial-text`; the re-seed guard
  (`text-field.slint:157-159`, equal value = no-op) leaves the buffer
  alone. Identical painted and stored state. This is the shipped
  DueEditor/TimeField law (the #2118 comment :149-155).
- General commit: `GeneralField.committed` reads `root.text`
  (settings-view.slint:740-744) — the WRAPPER-INTERNAL alias chain
  (:733 → :520 → the field), which stays after the flip; the call-site
  channel is irrelevant to it. The commit seam
  (`settings.rs:2351-2527`) never touches the global directly.
- Refusal keeps the draft (:2399-2403 — "the typo stays visible"): the
  staged draft re-pushes its own value; the guard no-ops. Same face
  both shapes.
- Focus-loss discard (`settings.rs:3041-3077`) and scale focus-loss
  (:2330-2335): clear + push → canonical echo repaints. Both shapes.
- Sign-in: `save-clicked` reads `SettingsModel.draft-server` /
  `draft-username` (:1223-1224) — fed by the adapter's per-keystroke
  verbatim echo pushes (arms 1-2 → `settings.rs:1414-1416`), identical
  values in both shapes; the password rides the field read (:1225),
  untouched (§1c).
- Validity flavours: `validity:` is a ONE-WAY in-binding at every call
  site (:1180-1181, :1206, :1712, :1825, ...); the mount pass and
  per-keystroke pushes re-render them exactly as today. The flip moves
  no validity byte.
- Env-locked rows: the lock facts ride their own properties
  (`env-locked:` → `editable: !root.env-locked`
  settings-view.slint:736 → `read-only:` at the widget :519/:231), and
  the defence-in-depth typed refusal at the seam stays
  (`settings.rs:2371-2387`). The flipped row still paints its value via
  the `initial-text:` seed and re-seed; the widget's read-only grammar
  is unchanged and the element stays unconditional (the :40-44 hazard
  is about conditional elements, which this chunk does not introduce).
  The #2147 sibling (env-lock presence) changes the app-side
  computation of the `env_overridden` SET in `taskboard-app`
  (`config.rs` + `tests/cli/cli_config_facts.rs` per its plan) — zero
  file overlap here, and the UI's consumption
  (`settings.rs:1094`, hand-over-seeded, `settings_vm.rs:134-139`) is
  upstream of and unaffected by both chunks.

**2f. The mount seam's consumers (grep-verified complete).**
`view-mounted` exists on SettingsView only
(`settings-view.slint:782/:919`, `app-window.slint:360/:985`) — no
other view mounts through it. Its Rust-side consumer is
`settings_view_mounted` alone (`settings.rs:3440-3443`; the install is
pinned by `SEAM_INVENTORY`, `tests/inventory/seam_inventory.rs:476`).
§3 therefore retires NO line of Rust: the seam inventory, the
`settings_view_mounted` body, and every push site stay byte-identical.

---

## 3. The whole allowed diff (four files, nothing else)

1. `crates/taskboard-ui-slint/ui/views/settings-view.slint` —
   - `LabeledField`: add `in property <string> initial-text;` beside
     `text` (:470, doc comment: the mirror channel; no two-way model
     text binding — the D20a write-through class retired, #2152) and
     forward one-way at the inner field block (:511-519):
     `initial-text: root.initial-text;`. The `text` property and the
     :520 alias STAY (the buffer read for the password site :1225 and
     the commit path §2e).
   - `GeneralField`: the same addition beside :719, forwarded at the
     `field := LabeledField` block (:728-736).
   - The 22 §1a flips: `text <=> X;` → `initial-text: X;` — binding
     expression otherwise unchanged, one line each.
   - Law-comment rewrites riding the same edit (comments state
     constraints; a stale law comment is a review finding):
     - :776-782 (the mount-seam comment): the D20a clobber rationale is
       rewritten to the retained role — the mount pass is the
       surface-lifetime reset (the staged drafts die here) + freshness
       pass; since #2152 the fields carry no two-way model text
       binding, the init write cannot clobber the model, and the paint
       path is the mirror channel (`initial-text:` + the widget's
       `changed` re-seed).
     - :740-744 (GeneralField's commit comment): "the two-way text
       binding" wording → the wrapper-internal buffer alias (the
       call-site chain is gone; the read stays live).
     - :478-482 (the `editable` doc — "a plain value replaces the
       field … the value row wires nothing at all"): stale against the
       shipped grammar — the env-locked row renders the FIELD read-only
       (`:736` → widget :519/:231), with the value painted and the
       seams wired (the typed refusal, `settings.rs:2371-2387`);
       rewritten to state that.
2. `crates/taskboard-ui-slint/tests/structural.rs` — the census
   member's `#[path]` declaration (the member list is the binary's
   table, one line).
3. `crates/taskboard-ui-slint/tests/inventory/settings_mirror_channel_census.rs` — NEW (§4 leg 1), built on the shared
   `source_scan::{Blanked, declared_components}` helpers
   (`tests/inventory/source_scan.rs:26/:171`; the
   `severing_census.rs:58` import idiom) — no copied scanner code (the
   SonarCloud gate counts new-code twins; reuse is the whole point).
4. `crates/taskboard-ui-slint/tests/journeys/settings_surface_journeys.rs` — the revisit pin leg (§4 leg 2), beside
   the scale echo journey it twins.

Nothing else. NO Rust under `src/` (the seams, the VM, the pushes are
byte-identical — §2f); NO widget change (`ui/widgets/text-field.slint`
untouched — the #2118 re-seed is the whole widget story; any hunk there
is a finding); no `models.rs`; no golden/sidecar/manifest file (§7).

**Commit shape**: stage 2 lands exactly ONE green commit

```
refactor(ui): the settings form's fields ride the initial-text mirror channel (#2152)
```

body: the 22 flips + the two wrapper pass-throughs (the TippedField
idiom); the D20a clobber write-through retired structurally (zero
model-backed two-way text bindings remain app-wide); the mount pass's
retained role stated (the reset + freshness pass — the re-push stays,
its compensation rationale is gone); the census RED→GREEN quote; the
revisit pin; zero committed golden bytes (measured). Rebase-merge
hygiene: the census lands and is quoted RED in the SAME commit as the
flips — a RED intermediate commit would be a failing commit in the
merged history (the #2114 discipline).

---

## 4. Proof protocol

**Leg 1 — the census (RED-first; the chunk's own bite).**
`settings_mirror_channel_census::the_settings_view_binds_no_model_text_two_way` over the Blanked source of settings-view.slint:
(a) zero `text <=>` occurrences whose statement names `SettingsModel` —
RED today (22), GREEN after; (b) total `text <=>` == 2 — RED today
(24), GREEN after — with the member doc naming the two survivors (the
wrapper-internal buffer aliases, the TippedField `:51` precedent) and
the on-purpose-update discipline (a future composition-local two-way
edits the census deliberately, the seam-inventory rule); (c) both
`LabeledField` and `GeneralField` bodies carry the `initial-text`
forward (via `declared_components` + body ranges) — RED today (0
forwards), GREEN after. Run:

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test structural the_settings_view_binds_no_model_text_two_way
```

Order: the census lands first, the run is QUOTED RED (all three
asserts), then §3's flips land and the same run goes GREEN — one
commit. Bite-proofs after GREEN (tree restored byte-identical after
each, `git status --short` clean): revert any ONE call-site flip →
census RED at (a)+(b); restore. Revert a wrapper's `initial-text`
forward → the census stays green (it counts aliases, not forwards) and
leg 2 REDs at the paint assert (the complementary bite) AND the
settings golden run drifts (§7) — restore.

**Leg 2 — the revisit mount-paint pin (GREEN by design; declared a
pin, not RED-first).** In settings_surface_journeys.rs, twinning the
scale echo journey's staging (:563-644):

```rust
/// (#2152): a Return-less general-field edit never resurfaces on
/// revisit — the mount pass clears the staged draft and the field
/// paints the canonical echo through the mirror channel (the mount
/// seed + the changed re-seed). Guards the D20a mount pass's RETAINED
/// duty while the text channel flips: a chunk that breaks the
/// forwarding or the mount re-render reddens here and drifts the
/// settings goldens.
#[test]
fn the_day_start_field_paints_its_model_echo_on_revisit() {
```

Staging: `fixture::golden_state()` + `run_journey`; open settings
(`press(ActionId::AppSettings)` + `settle_auto_lists`, the file's own
idiom); `invoke_settings_field_edited(5, "06:66")` (the refusal-shaped
garbage — the draft STAGES per keystroke at `settings.rs:1317-1321`,
no commit, so the VM holds a stale draft); model echo assert
`get_day_start_echo() == "06:66"` (the staged echo, the scale
journey's idiom); leave and return (`press(AppSettings)` twice, the
`us3_ac1` idiom, `task_detail_card_and_overlay_journeys.rs:1250-1284`)
+ settle; then THE FACE: the field's painted buffer reads the
canonical echo —
`find_by_label("Day starts at").filter(Element::is_text_input)` (the
InfoTip shares the label; the filter disambiguates, the #2114 legs'
idiom) `.value() == Some("<golden_state's committed day-start echo>")`
— stage 2 reads the fixture's committed `day_start_time` and formats
"%H:%M" the way `GeneralField::echo_of` does
(`settings_vm.rs:427`), never hand-copies it; plus the model echo
assert `get_day_start_echo()` == the same canonical string. Typed
outcomes and the a11y value seam only — no label/pixel/text-message
asserts, no sleeps, `advance_time(0)` ticks. Stage 2 verifies the name
is unique in the `journey_suites` binary before landing (grep).

Run:

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites the_day_start_field_paints_its_model_echo_on_revisit
```

**Leg 3 — the behavioural-equivalence suite (the chunk's real
oracle).** All GREEN, quoted per family:

- The settings golden family: `the_settings_golden_holds`,
  `the_settings_golden_holds_at_half_scale`,
  `the_settings_goldens_hold_across_the_breakpoints`,
  `the_settings_light_golden_holds`,
  `the_settings_account_cascade_overlay_golden_holds`,
  `the_settings_cell_renders_deterministically`
  (`tests/journeys/golden_visuals.rs:2533-2600`) — the mount paint's
  pixel oracle.
- The corpus contract: `the_committed_corpus_reencodes_byte_identical`
  (`golden_visuals.rs:234`) and the atlas settings cells
  (`tests/atlas/surfaces.rs:625-626`).
- The settings journey families: settings_surface_journeys (J1-J8, the
  scale echo journey incl. its revisit leg, the theme journeys, the
  secret/eye pin), settings_time_constants_journeys (the general-fields
  commit/refusal/echo grammar, `us2_s1`'s idiom :87-93),
  m1b_audio_posture_and_live_settings_journeys,
  kiosk_and_account_cards_journeys, files_roster_and_sync_journeys,
  small_gated_journeys (`us5_s1`), task_detail_card_and_overlay_journeys
  (`us3_ac1`), labels_and_keymap_parity_journeys (`us1_ac2` walk),
  focus_coverage settings walks (:1261/:1279).
- The seam census: `--test structural` in full (the seam inventory and
  every sibling member must stay green — the chunk adds a member and
  touches no seam).

```sh
scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites --test atlas_suites --test structural
```

**RED-honesty clause**: the census RED is PREDICTED (grep-counted,
this stage ran no cargo). Stage 2 quotes the actual RED; if leg 1
PASSES on the unfixed tree or leg 2 FAILS on it, STOP and report (the
premise may be stale upstream) — never a silently-dropped leg, never a
weakened test.

---

## 5. Local gate

Stage 2 AND stage 3 each run, in this order, all through the wrappers
(never bare cargo, never `--no-verify`; the pre-commit hooks run gated
clippy automatically):

1. `grep MemAvailable /proc/meminfo` ≥ 16000000 kB before committing.
2. The leg runs (§4's exact commands).
3. `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` — the WHOLE UI crate, never a subset
   (AGENT-RULES UI-crate specifics; background + short polls, commit
   landed work first, flock deferral per #879).
4. `scripts/run-quality-gates.sh cargo nextest run --workspace` — the
   full suite (~4-6 min warm; the branch target dir
   `/var/tmp/taskboard-target/refactor-settings-form-initial-text-2026-12-22` may be warm).
5. No coverage trio locally (CI's Code Coverage job is the oracle);
   never `cargo mutants` (stage 2/3 ban, 2026-12-16 ruling; §6 is a
   hand-off note only).

Stage 3 additionally re-runs legs 1-3 itself (the reviewer re-runs
every gate independently) and the corpus oracle:

```sh
python3 -B scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry
```

quoting totals with the commit measured at, plus the duplication
stand-in before the PR opens:

```sh
python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
```

pass iff exit 0 AND no `counted:` lines.

---

## 6. Accept-list inventory (measured)

`grep -c 'taskboard-ui-slint/src' scripts/mutation-accepted.txt` →
**78**; the file set is exactly `crates/taskboard-ui-slint/src/presentation.rs`
and `crates/taskboard-ui-slint/src/view_state.rs` (sort -u). This
chunk's diff touches NO file under `crates/taskboard-ui-slint/src/`
(§3: the only Rust is two test files) — impact: **0 shifts, 0
additions, 0 removals**. `scripts/mutation-accepted.txt` is never
edited by a stage agent (the dispatcher renumbers via
`scripts/mutation-accepted-carry.py` after PR-open); per the
2026-12-16 operator ruling stages 2/3 never run `cargo mutants` — a
`--list` listing stays allowed and is not needed here (no src/ diff to
inventory).

---

## 7. Golden ledger — MEASURED (zero committed bytes expected)

The settings surface's committed corpus, enumerated:

- `tests/goldens/settings-1.0-1000.png` + `.geometry.toml`
- `tests/goldens/settings-1.0-600.png` + `.geometry.toml`
- `tests/goldens/settings-1.0-1500.png` + `.geometry.toml`
- `tests/goldens/settings-0.5-1000.png`
- `tests/goldens/settings-light-1.0-1000.png`
- `tests/goldens/settings-account-cascade-overlay-1.0-1000.png`

Recipes read this pass (`golden_visuals.rs:2448-2509`): the enriched
bound-Deck fixture + the divergence `UiSettings`
(`support/legacy_walks.rs:168-236`), the mount dance, the settled
snapshot — the fields paint their pushed echoes, which §2e shows are
value-identical under the flip. **Zero golden PNG, sidecar, or
manifest bytes are expected to change**: no painted value moves, no
named/accessibility element is added, removed, or renamed (the
wrappers gain an in-property, not an element — the three
`.geometry.toml` sidecars are untouched by construction), and no
layout-affecting markup changes. If ANY golden or sidecar byte drifts,
the PR is **HELD for the operator's render review** — the class would
be "a settings-view mount face moved under a channel-only flip", which
would falsify §2e and need the operator's eyes, not a re-baseline.
"Regenerate goldens ONLY through the documented capture path" is
accordingly moot: no regeneration is expected at all, and any drift is
a STOP-and-report. Stage 2 re-verifies with leg 3's run + `git status
--short crates/taskboard-ui-slint/tests/goldens/` EMPTY.

---

## 8. UX-gate statement

A feed-idiom refactor adds no verb, badge, view, or setting — the
painted faces are byte-identical per §7 — so this is not user-visible
work and no new UX journey plan is needed (AGENTS §7's activation rule;
`scope:existing` refactor). The settings form's stories live in the
accepted `.artifacts/plans/2026-11-14-settings-connections-ux-plan.md`
(exists on this tree; the env-lock display row and the settings
editor's steps are inventory rows there) and are NOT amended — no step,
verb, or face changes. Stage 2 runs no `scripts/ux-coverage.sh` gate
for this plan (it is not a UX journey plan) and stage 3 runs no
walkthrough protocol; stage 2's self-check statement in the PR body
cites the covering plan for the touched surface. **Needs a ruling: no**
(§12).

---

## Out-of-scope traps (stage 2 and stage 3 verify each)

1. **Flip exactly the 22 §1a rows — no 23rd.** The password field
   (:1198-1211) gains nothing (§1c); the timers' composition-local
   bridges stay (§1d); the wrapper `text` properties and the :520/:733
   aliases STAY.
2. **The widget and all of `src/` are untouched.** Any hunk in
   `ui/widgets/*.slint` or under `crates/taskboard-ui-slint/src/` is a
   finding (§2f, §6) — including the tempting deletion of
   `push_settings` at `settings.rs:3140` (§2d: load-bearing) and the
   due-editor's redundant-looking `changed initial-text` twin
   (`ui/compositions/due-editor.slint:89-92`; filed as its own backlog
   issue this stage — not this chunk's diff).
3. **The comment rewrites are comment-only** — no markup semantics
   ride them; the flipped lines change exactly one token each
   (`text` → `initial-text:`) plus the required one-way syntax (` <=>`
   → `: `).
4. **The census never weakens**: the count == 2 assertion is the law;
   a new legitimate two-way in settings-view is an ON-PURPOSE census
   edit with its reason in the commit body, never a relaxation to
   ">= 2" or a deletion.
5. **No sleeps, no text assertions, no pixel oracles** in the new
   tests; the value seam + typed model properties only (§4 leg 2's
   staging is `advance_time(0)`-clean).
6. **Known flake rule**: comment-and-re-run, never change the test
   (the flaky-test label family owns triage).
7. **Never `--no-verify`; never the coverage trio; never bare cargo;
   never `cargo mutants`; never edit `scripts/mutation-accepted.txt`**
   (the dispatcher owns carries).
8. **RED-first honesty** (§4): quote the actual census RED; a green
   census on the unfixed tree is a STOP-and-report.

---

## 9. ## Stage 2 prompt

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #2152 "backlog:
retire the settings form's D20a imperative mount re-push — flip the two
alias-chain fields onto the initial-text mirror channel". Plan first:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-settings-form-initial-text-2026-12-22/.artifacts/plans/2026-12-22-settings-form-initial-text-plan.md`
— read it, the issue WITH its comment (`gh api
repos/D4id4los/taskboard/issues/2152` and `.../issues/2152/comments`;
`gh issue view` may print empty for subagents), the sibling plan it
derives from
(`.artifacts/plans/2026-12-21-text-field-paint-sites-plan.md` §2d),
and `AGENTS.md` before writing code. The plan is normative; deviate
only with a reason recorded in your final report.

Worktree (created for you — never create, move, lock or delete it):
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-settings-form-initial-text-2026-12-22`,
branch `refactor/settings-form-initial-text-2026-12-22` (cut from
`origin/main` @ `836b80743`; the plan commit is already on it). FIRST:
`git fetch origin --prune` and rebase the branch onto the fetched
`origin/main` (held PRs #2177/#2180/#2188/#2192 and #2147's PR may
land during your stage; drop any already-merged duplicate commits per
the AGENTS §8 rebase dance, `--force-with-lease` only if you have a
PR head — at stage 2 you have none, so a rebase here is local-only).
The scheme-D branch target dir may be warm; every cargo invocation
below routes through the memory gate, which exports
`CARGO_TARGET_DIR` for you.

Implement exactly the plan, TDD order:
1. Leg 1 first (plan §4): the census member
   `tests/inventory/settings_mirror_channel_census.rs` + its
   `structural.rs` declaration, built on `source_scan` helpers — no
   copied scanner code. Verify the census name is unique, run it
   through the memory gate, QUOTE the RED (all three asserts; plan §4
   predicts counts 24/22/0).
2. The fix (plan §3): the 22 flips, the two wrapper `initial-text`
   additions + forwards, the three law-comment rewrites. Nothing
   else — the plan's §3 is the entire allowed diff: four files, and
   `src/` + `ui/widgets/` must be ABSENT from `git diff`.
3. Leg 2 (plan §4): the revisit pin
   `the_day_start_field_paints_its_model_echo_on_revisit` in
   `tests/journeys/settings_surface_journeys.rs` — mirror the file's
   own scale-echo staging; the expected canonical echo is READ from
   the fixture's committed day-start (formatted "%H:%M"), never
   hand-copied. Verify the test name is unique in the
   `journey_suites` binary first (grep).
4. GREEN: the census run and the pin run pass (quote both). The pin
   is GREEN-by-design — if it FAILS on the unfixed tree or after the
   flips, STOP and report (plan §4's honesty clause).
5. Bite-proofs (plan §4, tree byte-identical after each — verify
   with `git status --short` before committing): revert one call-site
   flip → census RED; restore. Revert a wrapper forward → pin RED at
   the paint assert; restore.
6. Golden ledger (plan §7):
   `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint
   --test journey_suites --test atlas_suites --test structural` —
   expect exit 0 and `git status --short
   crates/taskboard-ui-slint/tests/goldens/` EMPTY. If ANY golden or
   sidecar byte changes, STOP and report — the PR is HELD for the
   operator's render review; no regeneration is expected or sanctioned
   here.
7. Full gate (plan §5): `scripts/run-quality-gates.sh cargo nextest
   run -p taskboard-ui-slint --no-fail-fast`, then
   `scripts/run-quality-gates.sh cargo nextest run --workspace`.
8. Commit exactly ONE green commit (plan §3 subject + body carrying
   the census RED quote, the pin, and the zero-byte golden account).
   Snapshot any throwaway edit before reverting it.

Traps (plan §Out-of-scope traps — all binding): exactly 22 flips; the
password field untouched; the widget and all of `src/` untouched (the
`settings.rs:3140` push STAYS); comment rewrites are comment-only; the
census is never weakened; no sleeps/text/pixel asserts; the known
flake rule is comment-and-re-run.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3
  minutes runs with the Bash tool's `run_in_background`, polled with
  short checks and useful work between polls; no sleep-loop pollers.
  Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh
  <command>` (full suites only through `scripts/run-quality-gates.sh
  cargo nextest run ...`, the argument form — never the wrapper
  bare); never a bare cargo command, never `--no-verify`.
- Gate: the pre-commit hooks (automatic; `grep MemAvailable
  /proc/meminfo` ≥ 16000000 kB first) plus the two run-quality-gates
  runs above. No coverage trio locally (`cargo llvm-cov …` is CI's
  oracle). Never run `cargo mutants` (a `--list` listing is allowed;
  no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch. Never run
  `scripts/worktree-doctor.sh`; never recreate the worktree.
- Out-of-scope findings become `backlog:` GitHub issues in
  `D4id4los/taskboard` the moment they are found (search first: `gh
  issue list --repo D4id4los/taskboard --state open --search "<terms>"`;
  comment on the existing issue instead of duplicating). Every NEW
  issue gets, AT FILING TIME, the complete uniform label set
  (AGENTS.md §7): `backlog` + one or more category labels + exactly
  one of `p1`/`p2`/`p3` + exactly one of
  `effort:low`/`effort:medium`/`effort:high` + exactly one of
  `scope:existing`/`scope:new`; title prefixed `backlog:`; body a
  summary plus a permalink to the originating plan/report under
  `.artifacts/`. Use existing labels only; never act on another
  repository. Report the issue numbers.

Self-checks before handoff: both run-quality-gates runs; the census
RED + GREEN quotes; the pin GREEN quote; the bite-proof restores
(`git status --short` clean); the corpus run + the empty `git status`
on `tests/goldens/`. Report: commit sha, the RED/GREEN output quotes,
per-gate results, any deviation and why. Do NOT push, do NOT open a
PR, do NOT remove the worktree.

## 10. ## Stage 3 prompt

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): issue #2152. Review the landed
work on branch `refactor/settings-form-initial-text-2026-12-22` in
worktree
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-settings-form-initial-text-2026-12-22`
against the plan
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-settings-form-initial-text-2026-12-22/.artifacts/plans/2026-12-22-settings-form-initial-text-plan.md`
(read the plan, the issue with its comment via `gh api`, the sibling
plan §2d, and `AGENTS.md` first). FIRST: `git fetch origin --prune`
and rebase the branch onto the fetched `origin/main` — held sibling
PRs may have landed during the stage; drop already-merged duplicate
commits per the AGENTS §8 rebase dance; this stage OWNS the potential
`--force-with-lease` push ONLY after its own review fixes (never plain
`--force`). Then review the full diff `git diff origin/main...HEAD`.

Chunk-specific traps to verify explicitly (plan §Out-of-scope traps):
- The diff is EXACTLY four files (plan §3): settings-view.slint (22
  one-token flips + two wrapper additions/forwards + three comment
  rewrites, comment-only), structural.rs (one mod line), the new
  census member, the new journey pin. `crates/taskboard-ui-slint/src/`
  and `ui/widgets/` must be ABSENT from the diff — especially
  `settings.rs:3140` (the mount re-push STAYS; its deletion is the
  chunk's headline hazard) and `text-field.slint` (the #2118 re-seed
  is the whole widget story).
- The census asserts the LAW (plan §4): zero `text <=> SettingsModel`
  + total `text <=>` == 2 + both wrappers forward `initial-text`; it
  must be present, unweakened, and its stage-2 RED quote must match
  the predicted counts (24/22/0) in shape.
- The pin leg asserts paint through the a11y value seam against
  fixture facts (no label/pixel/text-message oracle, no sleep); the
  expected canonical echo is derived from the fixture, not hand-copied.
- Accept-list (plan §6): zero coordinates for any file this chunk
  touches (its only Rust is two test files; the list's only
  `taskboard-ui-slint/src` entries are `presentation.rs` and
  `view_state.rs`) — verify and NEVER edit the list.
- No UX gate applies (plan §8; cite the covering settings-connections
  UX plan in the PR body); no golden regeneration happened — re-run
  leg 3's corpora and the empty `git status --short
  crates/taskboard-ui-slint/tests/goldens/` yourself; ANY drift is a
  BLOCKER finding against plan §7's zero-byte ledger and HELDS the PR
  for the operator's render review.

Re-run every gate independently (plan §5): the census run, the pin
run, the UI-crate suite
(`scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint
--no-fail-fast`), the workspace suite
(`scripts/run-quality-gates.sh cargo nextest run --workspace`), the
corpus oracle `python3 -B scripts/layout_review.py
crates/taskboard-ui-slint/tests/goldens --geometry` (quote totals
with the commit), and the duplication stand-in
`python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main
10; echo "exit=$?"` (pass iff exit 0 AND no `counted:` lines) before
the PR opens. The stage-2 evidence block the dispatcher hands you is
a claim, not proof — re-run what you doubt and name the doubt.

DISCIPLINE (binding — `docs/agent_dispatch.org` §2 is the law):
- A subagent is killed after ~600s without observable activity: no
  command may run silently for long. Anything expected over ~3
  minutes runs with the Bash tool's `run_in_background`, polled with
  short checks and useful work between polls; no sleep-loop pollers.
  Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh
  <command>` (full suites only through `scripts/run-quality-gates.sh
  cargo nextest run ...`, the argument form — never the wrapper
  bare); never a bare cargo command, never `--no-verify`.
- No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never
  run `cargo mutants` — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other
  useful work remains, never block — commit all landed work, report
  "gate deferred: lock held by <holder>", and end the stage; the
  dispatcher runs the gate.
- Work only inside the worktree named above, on its branch. Never run
  `scripts/worktree-doctor.sh`; never recreate the worktree.
- Out-of-scope findings become `backlog:` GitHub issues in
  `D4id4los/taskboard` the moment they are found (search first; the
  complete uniform label set at filing time, existing labels only;
  never act on another repository). Report the issue numbers.

Fix anything you find with its own commit (`refactor(ui): …` /
`test(ui): …`) folded per the rebase hygiene (amend / fixup +
autosquash into the chunk's commit where the fix is not a distinct
finding; a plan correction is its own `docs(plan): ...` commit); a
correct test that found a real bug is never weakened. Then hand off
at PR-open: push with `git push -u origin
refactor/settings-form-initial-text-2026-12-22` (or
`--force-with-lease` after your own rebase), open the PR to `main`
with `gh` (title per plan §11, body = summary + the mechanism (the
D20a write-through retired; the mount pass's retained role; the
TippedField idiom) + test evidence (the census RED→GREEN, the pin,
the equivalence families, the corpus byte-identical) + the UX-gate
citation + `Closes #2152`), then STOP — do not watch checks, do not
merge, do not comment on or close issues, do not remove the worktree;
the dispatcher owns the CI watch, the merge-state verification, the
teardown, and the at-merge issue closures.

This is a behaviour-only PR whose golden ledger is measured EMPTY
(plan §7): the PR body states that and carries no render review — the
PR merges on green.

## 11. PR title + merge class + closes

- Title: `refactor(ui): the settings form's fields ride the initial-text mirror channel (#2152)`
- Merge class: **merge-on-green** (behaviour-only refactor; the golden
  ledger is measured EMPTY at §7 — if any golden/sidecar byte drifts,
  the class flips to HELD for the operator's render review per §7).
- Closes line (PR body, exact): `Closes #2152`
  (the chunk's own issue only; #2114 is related, already closed, and
  is NOT named with any close keyword; #2147 is related, untouched by
  this PR).

## 12. ## Needs a ruling

Nothing needs a ruling. The flip lands the already-shipped house idiom
(#2118's re-seed + the recur/due editors' `initial-text:` precedent);
the secret field, the env-locked rows, the validity flavours, and the
VM ordering are untouched by construction with cited pins (§2e-§2f);
and the one apparent design question — can the mount re-push retire? —
is settled by measurement, not preference: it cannot (§2d's four
retained duties), so the chunk retires the compensation, not the pass.
The premise corrections (22 sites not two; the secret field has no
binding; the re-push's retirement is role-level) are recorded here,
in the commit body, and commented on #2152 this stage.
