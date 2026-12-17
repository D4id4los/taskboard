# [Plan] Warning-class lint for bare `Text` in probe `.slint` files (Decision 26.3, #1880)

- **Date**: 2026-12-17
- **Kind**: per-chunk stage-1 plan — dispatch-plan chunk 4 of the
  2026-12-17 ruling wave (`chore/slint-probe-text-lint`). Tooling only:
  one Python lint rule + its self-test rows + one doc line. No Rust, no
  goldens, no journeys.
- **Origin**: operator ruling 2026-12-16 (Decision 26.3, comment on
  issue #1880 — FINAL): "a warning-class lint rule in
  `scripts/check_slint_tokens.py` for a bare `Text` in probe `.slint`
  files, with the doc note folded into the lint's message."
  Ruling material:
  `.artifacts/reports/2026-12-16-design-batch-needs-design-rulings-report.md`
  §Q-1880 (recommendation B accepted); dispatch plan
  `.artifacts/plans/2026-12-17-rulings-wave-1-dispatch-plan.md` §5
  (chunk 4, prompts 4.1–4.3).
- **Status**: READY — stage 2 implements exactly this.

## 1. Scope & goals

A probe that stages `Theme.base-scale` still renders a mixed-scale
frame when any of its demo content is a bare `Text`: the theme scales
every size by token arithmetic (`Theme.space-*` × `base-scale`,
`ui/theme.slint:35`, typography roles × `base-scale`,
`ui/theme.slint:23`), while a bare `Text` element's font-size comes
from the platform default and never multiplies. The layout atlas
pixel-compares whatever was recorded, so nothing fails — the garbage
frame is blessed silently (issue #1880, verified in #1411 chunk 3).
Rule 2 already forces the *fix* (no `font-size` writes outside the
theme, `scripts/check_slint_tokens.py:56`), but nothing flags the
*hazard* (a bare `Text` instantiation in probe scope). This chunk adds
rule 4: warning-class, probe-scoped, rationale folded into the
per-hit message.

## 2. Files touched

| File | Change |
|---|---|
| `scripts/check_slint_tokens.py` | rule 4 (scan function + regex + message constant), warning plumbing in `scan_tree`/`main`, self-test rows for rule 4 |
| `docs/testing_strategy.org` | one line in §7 (UI Testing: Tiers & Pins) — the probe-authoring note with a pointer to the lint |

Nothing else. Explicitly NOT touched: any `*.rs` (no production Rust,
no `scripts/mutation-accepted.txt`), any `.slint` (the corpus is
already compliant — verified §4), any golden PNG, any other doc
(non-goals of the dispatch plan §5: "no golden/doc changes beyond the
one `docs/testing_strategy.org` line").

## 3. The rule (rule 4)

### 3.1 Scope

Probe files only: a scanned file whose path relative to
`SCAN_ROOT` (`crates/taskboard-ui-slint/`) starts with `tests/`.
This covers all probe `.slint` files today (all 50 live directly under
`tests/`; §4) and any future probe joins by construction — the same
walk-the-whole-tree policy the script states for rules 1–3
(`scripts/check_slint_tokens.py:4-6`). Everything under `ui/` is out
of scope; the theme-file exemption (`scan_text`'s early return) is
unchanged and does not interact (rule 4's scope test runs first and
`ui/theme.slint` is not under `tests/`).

### 3.2 Match predicate

On comment-stripped, whitespace-normalised text (the same pipeline as
rules 1–3, `strip_comments` + `normalise`), flag every match of:

```python
BARE_TEXT = re.compile(r"(?<![A-Za-z0-9_-])Text\s*\{")
```

i.e. the exact identifier `Text` (capital T), not preceded by an
identifier character (letter, digit, underscore, dash — Slint ids and
component names use dashes), followed by optional whitespace then `{`:
an element *instantiation*.

False-positive risks, enumerated and closed:

1. **Role-carrying widgets** — `RoleText {`, `CaptionText {`,
   `KbdHintText {` …: the lookbehind `(?<![A-Za-z0-9_-])` refuses any
   match where `Text` is the tail of a longer identifier. This is the
   ruling's explicit must-not-fire class.
2. **A property named `text`** — `text: "…";`, `text <=> other;`:
   lowercase, no match (the pattern requires capital-T `Text` and a
   `{`).
3. **Comments** — `// Text {` and `/* Text { */`: stripped before
   matching (`strip_comments`), same as rules 1–3.
4. **Hyphenated custom element ids ending in `-Text`** — `my-Text {`:
   refused by the lookbehind (conservative bias: prefer a miss over a
   false hit; the script's stated policy, `check_slint_tokens.py:23-25`).
5. **`component Foo inherits Text {`** (inheritance, not
   instantiation): fires. Deliberate — a component extending bare
   `Text` carries the identical mixed-scale hazard, and the probe
   corpus contains zero such sites today (§4), so the broader net is
   noise-free now.
6. **A string literal containing `Text {`** — not stripped; accepted
   residual risk (a probe would have to embed that exact glyph run in
   demo text; a false hit is a warning, not a commit blocker).

### 3.3 Severity: warning, not error

`scan_text` keeps returning errors-only `(line, description)` pairs —
its semantics and every existing self-test row stay byte-identical
(no test weakened). Rule 4 lives in a sibling
`scan_text_warnings(rel_path, text) -> list[tuple[int, str]]`.
`scan_tree` returns `(errors, warnings)` formatted lists;
`main` prints warnings to stderr **and still exits 0**; errors keep
the existing exit-1 path. Commit-time visibility (the ruling's soft
rollout):

- pre-commit hook (`.githooks/pre-commit:15`,
  `python3 scripts/check_slint_tokens.py`): a warning prints into the
  committer's terminal, the commit proceeds;
- CI (`.github/workflows/ci.yml:48-49`): the plain lint stays green
  under warnings; `--self-test` still fails on any fixture regression.

An error-class rule would hard-block every commit touching such a
probe — explicitly rejected by the ruling.

### 3.4 Message (the doc note folded in)

One constant, reported per hit as `tests/<file>.slint:<line>:` + the
message:

```
bare Text in a probe: a bare Text's font-size comes from the platform
default and ignores Theme.base-scale, silently pinning a mixed-scale
frame into the layout atlas — use RoleText (or another role-carrying
widget) with a Typography.* role instead (ruling 2026-12-16, #1880)
```

The message is the doc note's primary home per the ruling; the
`docs/testing_strategy.org` line (§6) is the pointer the dispatch plan
adds. The self-test asserts hit *counts* and *line numbers*, never the
message text (no text assertions).

## 4. The scanned corpus — verified, zero hits today

`find crates/taskboard-ui-slint/tests -name '*.slint'` → exactly 50
files, all directly under `tests/`, none in subdirectories
(`tests/{atlas,goldens,inventory,journeys,probes,support}/` carry none).
All 50 are in rule-4 scope; **none of them instantiates a bare
`Text`** — the word-boundary grep
`grep -rnE '(^|[^A-Za-z-])Text *\{' crates/taskboard-ui-slint/tests/`
returns nothing (exit 1), and the five raw `Text {` substring hits are
all `RoleText {` tail-matches:

- `tests/task_detail_fit_probe.slint:40` (`caption-reference := RoleText {`)
- `tests/widget_catalogue_probe.slint:336`, `:381` (`RoleText {`)
- `tests/tooltip_layout_probe.slint:34` (`caption-ref := RoleText {`)
- `tests/stat_bars_severing_probe.slint:51` (`caption := RoleText {`)
- `tests/labeled_value_row_probe.slint:117` (`hand-dash := RoleText {`)

**Gate consequence**: the plain lint must report ZERO warnings on the
current tree. If it ever reported one, stage 2 would STOP and report
the `file:line` — fixing a non-compliant committed probe is a separate
decision (warning-class exists precisely so such a finding cannot
block work).

The 50 in-scope files (rule scans by `tests/` prefix, so this list is
the corpus, not a hard-coded roster):
action_menu_bar_probe.slint, alarm_window_max_probe.slint,
app_window_max_probe.slint, armed_ring_probe.slint,
board_bar_probe.slint, board_click_out_probe.slint,
board_demo_probe.slint, board_empty_stub_probe.slint,
board_window_max_probe.slint, cascade_confirm_probe.slint,
child_panel_probe.slint, colour_picker_assembly_probe.slint,
columns_seek_probe.slint, dropdown_probe.slint,
editor_inset_probe.slint, editor_viewport_probe.slint,
focus_coverage_probe.slint, focus_overlay_host_probe.slint,
focus_seam_probe.slint, gating_mount_probe.slint,
habit_entry_height_probe.slint, habit_history_window_max_probe.slint,
icon_probe.slint, labeled_value_row_probe.slint,
menu_shell_probe.slint, overlay_migration_probe.slint,
plan_next_day_window_max_probe.slint, plan_seek_probe.slint,
quick_bar_gate_probe.slint, review_window_max_probe.slint,
settings_demo_probe.slint, settings_window_max_probe.slint,
slider_grab_probe.slint, small_widget_probe.slint,
stack_demo_probe.slint, stack_window_max_probe.slint,
stale_remount_probe.slint, stat_bars_severing_probe.slint,
task_card_hover_probe.slint, task_card_title_probe.slint,
task_detail_fit_probe.slint, task_window_max_probe.slint,
timers_row_probe.slint, today_demo_probe.slint,
today_window_max_probe.slint, tooltip_layout_probe.slint,
virtualisation_probe.slint, walk_probe.slint,
widget_catalogue_probe.slint, widget_framework_probe.slint.

Must-NOT-flag classes (all covered by self-test rows, §5): `RoleText`
and any `XxxText` instantiation; lowercase `text` properties;
commented-out `Text`; any bare `Text` under `ui/` (out of scope — the
production tree instantiates bare `Text` inside widget internals
legitimately? No — the point is scope discipline: rule 4 must stay
probe-scoped per the ruling's non-goal "no rule outside
`tests/*.slint` scope", regardless of what `ui/` contains).

## 5. TDD — self-test rows (written FIRST, red before the rule exists)

Added to `_self_test()` with a warnings-aware helper pair mirroring
the existing `expect_violations`/`expect_clean` style:

- `expect_warnings(name, rel, text, count)` — `scan_text_warnings`
  must return exactly `count` hits;
- `expect_warning_clean(name, rel, text)` — `scan_text_warnings` must
  return none.

Rows (all fixture snippets are inline strings, matching the existing
fixture style — the script's self-test has no fixture files):

1. `rule4-bare-text-probe` — a probe file (`tests/widget_probe.slint`)
   instantiating `Text { text: "hi"; }` inside a component → exactly
   1 warning.
2. `rule4-two-bare-texts` — two instantiations in one probe → 2
   warnings (the count path, not just the boolean).
3. `rule4-role-text-probe` — `RoleText { role: Typography.body; }` in
   a probe → clean (the ruling's explicit must-not-fire).
4. `rule4-tail-identifier-probe` — `CaptionText { }` in a probe →
   clean (lookbehind).
5. `rule4-property-name-probe` — `text: "x"; text <=> other;` in a
   probe → clean.
6. `rule4-comment-probe` — `// Text {` in a probe → clean.
7. `rule4-ui-out-of-scope` — a bare `Text {` in `ui/other.slint` →
   clean for warnings (scope discipline), and the existing error rules
   must be untouched by it.
8. `rule4-not-an-error` — `scan_text("tests/widget_probe.slint", …)`
   on the bare-`Text` snippet returns `[]` (severity separation: a
   warning must never leak into the error channel and fail CI).
9. `rule4-line-report` — the hit cites the *source* line of the
   instantiation across wrapped/indented fixture text (mirrors
   `rule3-line-report`'s line-number discipline; asserts the line
   number, not the message text).

TDD order: commit the fixtures + helper first, run
`python3 scripts/check_slint_tokens.py --self-test`, capture the red
(output: every rule4 row failing with "expected 1 violation(s), got 0"
— `scan_text_warnings` does not exist yet, so the failure is an
AttributeError, recorded verbatim in the commit body), then implement
`scan_text_warnings` + plumbing and go green.

## 6. The `docs/testing_strategy.org` line (§7, after the tier house rules)

One sentence appended to §7's house-rules block (after the
"House rules carried into this tier" paragraph, before "Pin
discipline"):

```
Probe authoring (#1880, Decision 26.3): a =tests/*.slint= probe never
instantiates a bare =Text= — its font-size ignores =Theme.base-scale=
and silently pins a mixed-scale frame into the layout atlas; use
=RoleText= or another role-carrying widget (the token lint warns on a
bare =Text= in probe scope, with this note in its message).
```

The message carries the note (§3.4); the doc line points at it — per
the ruling's "doc note folded into the lint's message", the dispatch
plan's acceptance ("the testing_strategy line lands"), and the stage-3
trap list ("only a pointer line in testing_strategy.org").

## 7. Verification (stage 2's gate sequence)

1. `python3 scripts/check_slint_tokens.py --self-test` — green (exit
   0) after the rule lands; red before (TDD evidence).
2. `python3 scripts/check_slint_tokens.py` — the plain run on the
   tree: `slint token lint: clean`, zero warnings, exit 0 (§4).
3. Warning-vs-error exit behaviour verified directly: a probe snippet
   with a bare `Text` fed through `scan_tree`'s warning channel exits
   0 (fixture-level proof lives in self-test row 8; the CLI-level
   check is a throwaway temp-tree invocation, not a committed
   fixture).
4. `scripts/memory-gate.sh cargo fmt --all -- --check`,
   `scripts/memory-gate.sh cargo clippy --workspace --all-targets --
   -D warnings`, the full suite ONLY as
   `scripts/run-quality-gates.sh cargo nextest run --workspace`,
   `scripts/memory-gate.sh cargo test --doc --workspace`,
   `scripts/memory-gate.sh cargo deny check`.
5. `git diff origin/main...HEAD -- crates/taskboard-ui-slint/tests/goldens`
   empty; `scripts/mutation-accepted.txt` untouched; no `*.rs` in the
   diff.
