# The layout_review.py Script Batch (#1836, #1891, #1892, #1913) — Implementation Plan

- **Date:** 2026-12-21
- **Branch:** `fix/layout-review-script-batch-2026-12-21` (one branch, one
  PR, one commit per issue — four commits total, order-independent)
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-script-batch-2026-12-21`
- **Branch target dir (scheme D, pre-warmed by the dispatcher):**
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-layout-review-script-batch-2026-12-21`
- **Issues:** closes `#1836`, `#1891`, `#1892`, `#1913` at merge (all
  `backlog` / `p3` / `effort:low` / `scope:existing`).
- **Origin:** the four issues themselves, each read with its full body;
  the layout atlas geometry plan D3/D4
  (`.artifacts/plans/2026-12-13-atlas-analyzer-geometry-plan.md`), the
  #1462 scale-axis semantics (recorded in
  `crates/taskboard-ui-slint/tests/goldens/manifest.toml:8-30`), and the
  #1674 attribution report
  (`.artifacts/reports/2026-12-13-m3b-light-palette-contrast-attribution-report.md`).
- **Worktree HEAD at planning:** `af8a49b39` = `origin/main`. Every
  `file:line` anchor below is verified on THIS head by reading; every
  probe result below was run by this planning session on THIS tree (the
  fix probes ran on a throwaway copy under `/var/tmp/` — the worktree
  file was never edited; `git status` stayed clean throughout).
- **Classification:** all four issues are **class (A) plan-able** — see
  §1. No class-(B)/(C)/(D) verdicts; no stop-and-report finding.
- **UX journey law:** not triggered — this chunk changes an advisory
  developer tool's internals; it adds no verb, badge, view, or setting
  a human can perceive or act on in the product. No UX journey plan is
  written or cited; `scripts/ux-coverage.sh` does not apply.

---

## 1. Classification (binding on pick)

| Issue | Class | Reason |
|---|---|---|
| #1836 | **A** | Reproduced at `scripts/layout_review.py:1446-1459`: `design_logical_width` splits the filename with `rsplit("-", 2)` and reads part 1 as scale, part 2 as width. The `task-view` matrix names cells `<scale>-<height>` (`tests/journeys/golden_visuals.rs:928-938`: `task-view-{scale:.1}-{height}.png`, `TASK_VIEW_WIDTH = 1000` fixed) and the newer cells name `<scale>-<width>-<height>`. **19 of the 111 manifest goldens misparse** (§4.2). The proposed manifest-width fix is workable as probed. `effort:low` holds: one parameter threaded through three call sites plus pins. |
| #1891 | **A** | Reproduced: the `detect_c1` finding dict literal carries `"extent": run_len` twice (`scripts/layout_review.py:638` and `:640`, found by an AST walk — duplicate dict-literal keys are invisible to compile, runtime, and every gate). Both writes carry the identical value, so there is no behaviour difference today (proven: extent 21 == region-derived run length 21 on a constructed fixture). One-line deletion + a structural pin. |
| #1892 | **A** | Reproduced verbatim: seven structurally-malformed sidecar shapes crash `run(..., geometry=True)` today (§4.3 lists each with its exception type and the responsible line). `load_sidecar` (`:410-428`) handles only `TOMLDecodeError`. The fix (shape validation in `load_sidecar`, `(None, note)` honest-skip outcome) is exactly the issue's D3 contract, sized `effort:low`. |
| #1913 | **A** | Reproduced with a minimal 10-glyph word shape: `group_lines` (`:898-930`) returns **3 lines from one word** today; the pairwise line predicate is non-transitive (P(A,B) ∧ P(B,C) true, P(A,C) false — probed). The union-find replacement from the issue's proposed direction merges the word into one line, input-order independently, and **all existing `--self-test` pins pass unchanged** with the replacement probed in. `effort:low` holds: one function body replaced, constants untouched. |

## 2. How the tool is tested and used today (facts this plan builds on)

- **Test pattern (the house pattern for Python scripts):** every checked
  script under `scripts/` carries its own `--self-test` mode of
  constructed-fixture pins, run in CI followed by the script's real
  check (`ci.yml:44-69` for `check_slint_tokens.py` and
  `mockup-tokens.py`, `ci.yml:102-104` for `changelog.py`,
  `ci.yml:148-151` for `check-workflows.py`). There is **no pytest/unittest
  runner in the approved stack** and no Python test files anywhere — the
  in-script pins ARE the test module. `layout_review.py` already has
  this: `self_test()` (`scripts/layout_review.py:1969`) with
  `findings_of` (`:1979`), the sidecar/fixture helpers (`_canvas`
  `:1892`, `_rect` `:1896`, `_sidecar_text` `:1900`, `_geometry_fixture`
  `:1930`, `_el` `:1957`), wired to `--self-test` in `main()`
  (`:2760`, `:2772-2773`). **All four fixes' tests land as new pins in
  `self_test()`** — no new dependency, no new file.
- **CI wiring:** deliberately NONE for this script — the module
  docstring records the advisory-first posture (`:7-10`: "it never
  gates — no CI wiring, no nextest test, no pre-commit hook"), and no
  workflow references it (grep over `.github/workflows/`: zero hits).
  This plan keeps that posture: `--self-test` stays a local gate; the
  findings never gate anything. Wiring `--self-test` into CI would
  reopen a recorded decision and is an explicit non-goal (§7).
- **Callers:** none in code. The only Rust reference is a doc comment
  (`crates/taskboard-ui-slint/src/presentation.rs:952-958`, the WCAG
  "single definition" pointer — untouched by this chunk). No Rust test
  shells out to the script. Every other reference is prose in
  `.artifacts/plans|reports` (historical records).
- **Invocation in practice:** golden-chunk plans run
  `python3 scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
  --geometry` from a worktree root and hand-record the summary line in
  the plan's analyzer-oracle section (most recent exemplar:
  `.artifacts/plans/2026-12-20-fixture-bare-hex-label-colours-plan.md:170-181`).
- **The recorded findings lines — which tree each figure belongs to.**
  (Stage-2 correction, 2026-12-21, per the dispatcher: the original
  wording called the 115/3099 figure "STALE" — a misattribution.) Two
  figures circulate and both are real, of different trees:
  **`analyzed 111 goldens: 2931 findings`** is THIS plan's tree
  (main, `af8a49b39`) — verified here: the manifest bijects with the
  PNGs (111 entries, 111 PNGs, no orphans). The "115 goldens: 3099
  findings" figure is PR #2107's own post-change oracle on its stacked
  branch (main's 111 goldens plus the four that PR adds), recorded in
  that PR's body — it was never main's count. No committed artefact,
  CI job, threshold, or gate consumes the count (the `.artifacts`
  reports are point-in-time records; nothing re-derives them). The
  most recent committed record was 2939 (the 2026-12-20 bare-hex plan)
  — the count moves with corpus and code state, which is exactly why
  each golden chunk records a fresh line.
- **SonarCloud scope:** `sonar-project.properties` sets
  `sonar.sources=crates` — `scripts/layout_review.py` is **outside the
  scanner's analysis scope**. The no-copy/share-by-import discipline
  still applies as house law (self-test helpers are reused by call —
  the pins call `findings_of`/`_geometry_fixture`, never re-paste
  legs), but stage 3 should record the scope fact rather than expect a
  Sonar Python finding.

## 3. The output-delta account (binding)

Run from the worktree root on the committed corpus, `--geometry` (the
golden chunks' recorded convention; the run writes nothing without
`--out`):

- **BEFORE (today's tree, `af8a49b39`), verbatim:**

  ```
  analyzed 111 goldens: 2931 findings
    A1: 1116
    A2: 661
    T1: 520
    M1: 17
    C1: 22
    I1: 59
    G1: 24
    G2: 509
    G3: 3
  ```

  (Q1: zero findings, no Q1 row printed; skip rows: zero. Wall time
  22.2 s.)

- **AFTER (all four fixes applied as a throwaway copy), verbatim:**

  ```
  analyzed 111 goldens: 2921 findings
    A1: 1116
    A2: 661
    T1: 510
    M1: 17
    C1: 22
    I1: 59
    G1: 24
    G2: 509
    G3: 3
  ```

  (Q1: zero; skips: zero. Wall time 10.9 s — the union-find sweep is
  cheaper than the greedy line scan; an observation, not a goal.)

- **Findings-level diff** (set-diff on golden+invariant+region):
  exactly **53 T1 removed / 43 T1 added** (net −10), **zero grade
  flips anywhere**, no other invariant moves, no skip row appears or
  disappears. The T1 churn is #1913's designed effect: fragmented
  words merge (e.g. three fragments `w=23/73/73` at the same y merge
  into one `w=314` line in a dozen task-view-family goldens; the
  `settings-1.0-*` "Standalone" shape heals), and merged lines' em
  estimates re-land on rungs so those findings disappear, while a
  handful of previously-invisible fragment lines now surface.
- **Per-fix contribution:** #1913 is the entire delta. #1836: **zero
  corpus delta** — none of the 19 misparsed goldens carries any C1
  finding today (the only severing real-clips are `notification-3.0-1000`
  ×2 extent 258 and `labels-submenu-1.0-1000` extent 35, both on
  correctly-parsed names), so the grade flip the issue describes has no
  live victim; the fix is latent-correctness. #1891: zero delta (the
  duplicate values are identical). #1892: zero delta (all 63 committed
  sidecars are well-formed — the run is unchanged).
- **Binding statement:** no committed artefact changes in this chunk.
  The tool is advisory (`:7-10`); nobody re-baselines goldens for it;
  the next golden chunk simply records the new count
  (`analyzed 111 goldens: 2921 findings` — assuming no other change
  lands first, in which case it records whatever the tree then prints).
  No CI job or gate depends on the count (verified §2), so there is no
  stop-and-report trigger.

## 4. Per-issue fix design, named tests, and verbatim proofs

All tests are new `check(...)` pins in `self_test()`, in the house
pattern (constructed fixtures, typed/structural assertions, **no text
assertions** — never match note strings, rationale strings, or metric
strings; assert `is None`/`is not None`, grades, counts, regions).
Every fix commit's gate is `python3 scripts/layout_review.py --self-test`
(0.6 s, verified green on today's tree) plus the pre-commit hooks.

### 4.1 Commit 1 — #1891: the duplicate `"extent"` key

**Fix:** delete the FIRST `"extent": run_len,` line in `detect_c1`'s
finding literal (`:638`), keeping the one after `"region"` (`:640`) —
the issue's proposed cleanup verbatim.

**Test (new pin):** `check` label
`"C1 finding's extent equals the run length its region encodes (the #1891 single-key contract)"` —
on the existing `sliver_fixture()` (defined `:2406`): one C1 finding;
assert `fs[0]["extent"] == span[2] - span[1]` where
`span = _c1_run_span(fs[0], w, h)` (`:1337`). Structural: the
region-encoded run length is the only truth the extent can be checked
against.

**Proof on today's tree (verbatim, this planning session):**

```
today's tree (duplicate key, same value): extent=21 region-derived run length=21 pin(extent == run length) -> PASS
throwaway divergent edit (second extent: 999): extent=999 region-derived run length=21 pin(extent == run length) -> FAIL
after the #1891 fix (single key): extent=21 region-derived run length=21 pin(extent == run length) -> PASS
```

This is the latent-hazard shape the dispatch requires: the pin is GREEN
on today's tree (both writes carry `run_len`) and turns RED under the
throwaway edit that makes the two literal values diverge — demonstrating
that Python's last-write-wins silently discards the first value. The
fix makes the divergence impossible. No behaviour change before/after
(the fixture's extent is 21 in both).

### 4.2 Commit 2 — #1836: the manifest window width beats the filename parse

**Facts (verified against `manifest.toml` axes and the capture code on
this tree):** the harness names task-view cells two ways —
`task-view-{scale:.1}-{height}.png` with width fixed at 1000
(`tests/journeys/golden_visuals.rs:928-938`) and
`task-view-{scale}-{width}-{height}` for the width-sweep cells — while
`design_logical_width` (`:1446-1459`) assumes `<name>-<scale>-<width>`.
The 19 misparsed goldens:

- **Verdict-flipping (10):** `task-view-1.5-500` (parsed 333.3, actual
  666.7), `task-view-2.0-900` (450 → 500), `task-view-0.5-600-900`
  (1.5 → 1200), `task-view-0.5-1500-900` (0.6 → 3000),
  `task-view-1.0-600-900` (1.5 → 600), `task-view-1.0-1500-900`
  (0.6 → 1500), `task-view-1.5-1500-900` (0.6 → 1000),
  `task-view-2.0-1500-900` (0.6 → 750), `task-view-0.5-600-700`
  (1.2 → 1200), `task-view-1.0-600-700` (1.2 → 600) — the last eight
  read the *width* as scale and the *height* as width.
- **Value-only (9):** `task-view-focus-cell-1.0-900` (900 → 1000),
  `task-view-{0.5,1.5,3.0}-{500,900}` and `task-view-{0.5,1.0}-700`
  (height-as-width; verdict unchanged because both sides sit on the
  same side of 480).

**Fix (the issue's proposed direction, confirmed workable):**

1. `run()` computes `design_width = float(entry["axes"]["width"]) / scale`
   per manifest entry (beside the `scale` read at `:1555`) and passes it
   into `analyze_golden(...)` (`:1560`) and
   `apply_host_edge_regrades(...)` (`:1568`).
2. `analyze_golden` (`:1527`) and `apply_host_edge_regrades` (`:1400`)
   gain a trailing `design_width: float | None = None` parameter and
   forward it to `grade_for`.
3. `grade_for` (`:1462`) gains the same trailing parameter; its C1
   branch (`:1499`) uses `design_width` when not None and falls back to
   `design_logical_width(golden)` otherwise.
4. `design_logical_width` keeps its filename parse **as the documented
   fallback for the self-test helpers without a manifest entry** (the
   helpers' names — `board-0.5-600`, `board-3.0-600`, `icon-probe-*` —
   parse correctly; the existing fixture-noise pins at `:2440-2453`
   keep passing untouched). Update its docstring to record the
   task-view naming shapes and the manifest-authoritative fix.

**Tests (new pins; RED-first):**

- Pin A (run-level, RED today): a constructed one-golden corpus via
  `_geometry_fixture` (shared by call; extend it with an optional
  `axes` override keyword defaulting to the canvas size — the canvas
  stays a fast 200×300 `panel` fixture, the manifest entry records
  `axes = { scale = 1.5, width = 1000, height = 500 }`) named
  `task-view-pin-1.5-500`, carrying the severing flush-panel block.
  `run(tmp, out, geometry=False)`; parse the findings; assert the C1
  real-clip finding's `grade == "fix-now"`. Today it grades
  `accept-as-legacy` (proven below).
- Pin B (unit, documents the seam): with a severing real-clip finding
  dict, `grade_for(f, "task-view-pin-1.5-500", 1000 / 1.5) == "fix-now"`
  and `grade_for(f, "task-view-pin-1.5-500") == "accept-as-legacy"` —
  the parameter is the fix; the fallback alone still misparses, on
  purpose, and the pin says so.
- Pin C (run-level, the width-height family): the same corpus shape
  with entry `task-view-pin-1.0-1500-900`, axes width 1500 scale 1.0 →
  the severing real-clip grades `fix-now` (today: `accept-as-legacy`
  from the 0.6 garbage parse).

**Proof on today's tree (verbatim):**

```
task-view-1.5-500: parsed=333.33 actual=666.67 verdict(parsed)=<480 verdict(actual)>=480
task-view-2.0-900: parsed=450.00 actual=500.00 verdict(parsed)=<480 verdict(actual)>=480
task-view-0.5-600-900: parsed=1.50 actual=1200.00 verdict(parsed)=<480 verdict(actual)>=480
grade_for(severing real-clip, task-view-1.5-500) today: accept-as-legacy
```

and on the throwaway-fixed copy:

```
filename fallback only (task-view-1.5-500): accept-as-legacy
manifest-derived width 666.67:             fix-now
filename fallback only (task-view-0.5-600-900): accept-as-legacy
manifest-derived width 1200:               fix-now
```

### 4.3 Commit 3 — #1892: structurally-malformed sidecars take the honest-skip path

**The crash shapes reproduced today (each verbatim from this planning
session's probe on a constructed corpus):**

| Sidecar shape | Exception today | Reached at |
|---|---|---|
| missing `axes` table | `KeyError: 'axes'` | `run()` `:1567` |
| `axes = 5` (non-dict), two-row band present | `TypeError: 'int' object is not subscriptable` | `detect_g2` `axes["width"]` `:1276` |
| `axes` missing `width` | `KeyError: 'width'` | `:1276` |
| `axes` `width = "wide"` (non-numeric) | `ValueError: could not convert string to float` | `float(axes["width"])` `:1276` |
| `[[element]]` row without `rect` | `KeyError: 'rect'` | `detect_g1` `:1231` / `_axis_bands` `:1204` |
| `rect = 5` (non-dict) | `TypeError: 'int' object is not subscriptable` | `:1231` |
| `element = "oops"` (non-list) | `AttributeError: 'str' object has no attribute 'get'` | `detect_g1` row access |

(The decode-failure path — `tomllib.TOMLDecodeError` → `(None, note)` —
already works and stays; `:423-427`.)

**Fix:** `load_sidecar` (`:410-428`) validates, after a successful
parse, exactly the shapes the geometry branch touches, returning
`(None, note)` naming the file on any malformation — the same outcome
type as the decode path, so `run()` needs NO change (the geometry
branch only runs `if sidecar is not None`; the golden keeps its pixel
findings and gains a `[[skip]]` row — the honest-skip mechanism, D3's
contract letter). Validation:

- `axes` must be a dict whose `width` and `height` are numeric
  (`isinstance(v, (int, float)) and not isinstance(v, bool)` — a small
  local helper, `bool` excluded because it subclasses `int`);
- `element`, when present, must be a list of dicts, each with a dict
  `rect` carrying numeric `x`, `y`, `w`, `h`;
- anything else → `(None, note)`. **No bare `except`** — isinstance
  checks, not exception swallowing. The top level needs no check:
  `tomllib.load` always returns a dict (a scalar document is a decode
  error, already handled).

**Tests (new pins):**

- Reader-level: for each of the seven shapes above, built in a
  tempdir from raw TOML strings, `load_sidecar(tmp, name)` returns
  `(None, <note not None>)`; the well-formed shape returns
  `(data, None)`; the decode-error shape returns `(None, <note not
  None>)` (this last one is GREEN today and is the pin the throwaway
  edit protects — see below).
- Run-level pin (RED today), `check` label
  `"a structurally-malformed sidecar yields the honest-skip row and pixel-only behaviour, never a crash (#1892)"`:
  a one-golden corpus (the `panel` fixture canvas) whose sidecar lacks
  `axes`; `run(tmp, out, geometry=True)` completes; parse the findings
  TOML and assert structurally: the `[[skip]]` rows include that
  golden; no finding row for that golden carries invariant G1/G2/G3;
  the golden's C1 pixel finding is still present (pixel-only
  behaviour). Today this pin does not get to assert anything — `run()`
  raises `KeyError: 'axes'` first.

**Proof on today's tree (verbatim, the RED leg):**

```
missing axes: CRASH KeyError: 'axes'
non-dict axes + 2-row band: CRASH TypeError: 'int' object is not subscriptable
axes missing width + 2-row band: CRASH KeyError: 'width'
axes width non-numeric: CRASH ValueError: could not convert string to float: 'wide'
element row without rect: CRASH KeyError: 'rect'
non-dict rect: CRASH TypeError: 'int' object is not subscriptable
non-list element: CRASH AttributeError: 'str' object has no attribute 'get'
decode error: NO CRASH (the already-handled path)
```

**Proof on the throwaway-fixed copy (verbatim, the GREEN leg):** all
seven shapes yield `sidecar=False note=True` and `run()` completes with
the golden's pixel findings plus the skip note; the well-formed shape
parses verbatim (`sidecar=True note=False`).

**Throwaway-edit proof for the GREEN-today pin:** delete the
`try/except tomllib.TOMLDecodeError` from `load_sidecar` on a copy →
the decode-error pin crashes → RED. Restore. (Byte-identical restore
verified by re-running the probe suite.)

### 4.4 Commit 4 — #1913: `group_lines` merges transitively

**Root cause (verified):** `group_lines` (`:898-930`) sorts glyphs by
`(y0, x0)` (`:905`) and greedily appends each glyph to the FIRST line
whose grown bounding box passes the centre tolerance (`LINE_CENTRE_TOL_FRACTION`
× taller, `:159`) and gap tolerance (`LINE_X_GAP_LOGICAL` × scale,
`:163`). Two failure modes compose: (a) the pairwise predicate is
**non-transitive** — probed P(A,B) ∧ P(B,C) true while P(A,C) false
(the centre tolerance uses the taller member, so a tall↔short pair can
pass where two shorts fail); (b) greedy first-match under the `(y0, x0)`
order strands ascenders whose neighbours' line box has not grown yet.
On a 10-glyph "Standalone"-shaped word (ascenders S/t/d/l sort before
the x-height glyphs) today's pass returns **3 lines** — the corpus's
`Stan`+`dalone`+stranded-`l` shape.

**Fix (the issue's proposed direction, probed):** replace the greedy
pass with **union-find over the pairwise predicate** — two components
join when their vertical centres differ by at most
`LINE_CENTRE_TOL_FRACTION` × the taller of the two components AND their
horizontal gap is at most `LINE_X_GAP_LOGICAL` × scale; the grouping is
the relation's **transitive closure** (input-order independent by
construction). Sweep glyphs sorted by `x0`, breaking the inner loop
once the next glyph's `x0` passes the window (`x0 - x1 > xgap`) —
deterministic, near-linear, and the closure does not depend on sweep
order. **Emission order: the total `(y0, x0)` order of the merged
boxes** — the same total order the current output list follows, so
downstream consumers see stable output. The constants, the return
shape `(x0, y0, x1, y1, member_count)`, and `detect_t1`/Q1/I1's
consumption are untouched.

**Tests (new pins):**

- Pin A (RED today), `check` label
  `"group_lines is transitive: the ascender-ordered word shape merges into one line (#1913)"` —
  the 10-glyph word shape below → `len(group_lines(glyphs, 1.0)) == 1`.
  Today: 3.
- Pin B (RED today), `check` label
  `"group_lines ignores processing order (the ordered-triple non-transitivity pin, #1913)"` —
  the triple `[(0,0,1,13), (10,3,11,9), (5,4,6,10)]` (C sorts before B
  under `(y0, x0)`, the exact greedy trap) → 1 line. Today: 2, with
  the B–C pair split.
- Pin C (GREEN, the contract), `check` label
  `"group_lines output is input-order independent"` — pin A's glyph set
  under ≥ 5 deterministic shuffles (`random.Random(7)`) produces the
  identical output list each time.

**Verbatim probes (today's tree vs the throwaway-fixed copy):**

```
== the issue's 'Standalone' shape ==
  greedy today: [(0, 89, 33, 100, 4), (36, 90, 51, 100, 2), (54, 90, 83, 100, 4)]
  union-find:   [(0, 89, 83, 100, 10)]
== ordered-triple pin ==
  greedy today: [(0, 0, 6, 13, 2), (10, 3, 11, 9, 1)]
  union-find:   [(0, 0, 11, 13, 3)]
== existing shapes stay ==
  mixed band (t1_mixed shape): 6 lines both; stacked 14-em lines (q1 shape): 2 lines both
== input-order independence ==
  union-find result identical under 5 random input shuffles
```

All existing `--self-test` pins pass with the replacement probed in
(verified end-to-end: `--self-test` exit 0, "all invariants pinned").
The corpus delta is §3's T1 520 → 510.

## 5. Commit shape and order

One branch, one PR, four commits, each standalone (tree's
`--self-test` green and hooks passing at every commit — each fix only
turns its own RED pins GREEN and breaks no existing pin; verified per
fix during planning). No inter-commit dependency (the four touch
disjoint functions: `detect_c1`'s literal; `grade_for`/`analyze_golden`/
`apply_host_edge_regrades`/`run` signatures; `load_sidecar`;
`group_lines`). Order is presentation only — smallest and most
independent first:

1. `refactor(analyzer): drop the duplicate extent key in detect_c1's finding literal (#1891)` —
   body: what Python does with the duplicate (last write wins, values
   identical, no behaviour change), the AST coordinates (638/640), the
   new structural pin, `Closes #1891`.
2. `fix(analyzer): the C1 fixture-noise grade reads the manifest window width (#1836)` —
   body: the two task-view naming shapes, the 19 misparsed goldens (10
   verdict-flipping), the latent-correctness statement (zero live
   victims today, §3), the pins, `Closes #1836`.
3. `fix(analyzer): structurally-malformed geometry sidecars take the honest-skip path (#1892)` —
   body: the seven crash shapes, the D3 contract restored, the pins,
   `Closes #1892`.
4. `fix(analyzer): group_lines merges text lines transitively (#1913)` —
   body: the non-transitivity, the closure, the delta (T1 −10 net,
   zero grade flips), the pins, `Closes #1913`.

## 6. Gates — exactly what applies

This is a **Python-only chunk**: `scripts/layout_review.py` and this
plan file are the entire diff. No `.rs` file, no golden, no sidecar,
no manifest byte changes.

- **The script's test module:** `python3 scripts/layout_review.py
  --self-test` after every commit (0.6 s; exit 0 required).
- **The corpus oracle** (for the delta evidence):
  `python3 -I scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens
  --geometry` from the worktree root — run it BEFORE the first fix
  commit and AFTER the last; the after-line must equal §3's AFTER
  account (`2921 findings`, T1 510, no other family moved). ~11–22 s,
  writes nothing without `--out`.
- **Pre-commit hooks run regardless** (`.githooks/pre-commit` via
  `core.hooksPath`): `cargo fmt --all -- --check`, the slint token
  lint, the mockup token check, `stage-digest-check.sh`, shellcheck
  over `scripts/*.sh`, and clippy through `scripts/memory-gate.sh`
  (the clippy step is a real build even on a Python-only diff — warm
  branch target dir; first commit pays the hook queue).
- **cargo fmt/clippy/nextest as GATES: not applicable** — no Rust
  surface changes and no Rust test references the script (the only
  Rust mention is the `presentation.rs:952-958` doc comment, untouched).
  The hooks' fmt/clippy steps still execute mechanically; they are not
  this chunk's review target. **No `cargo test`, no coverage trio
  (CI's Code Coverage job is the oracle; operator ruling 2026-12-04),
  no `cargo mutants` (operator ruling 2026-12-16 — mutations only in
  dedicated mutation work), no golden regen
  (`TASKBOARD_REGEN_GOLDENS=1` writes files), never `--no-verify`.**
- Python discipline: run the script with `python3 -I` whenever it
  reads the corpus (files the agent did not write); watch pipe exit
  codes (`set -o pipefail`; capture `cmd; echo exit=$?` without pipes
  — `docs/agent_dispatch.org` §5's false-green law).
- Scratch law: probes and findings TOMLs go under `/var/tmp/` (never
  host `/tmp`), never into the tree; importing the module from a probe
  creates `scripts/__pycache__/` — remove it before committing (the
  planning session hit exactly this).

## 7. Explicit non-goals

- **No golden, sidecar, or manifest byte changes** — the tool READS
  them and never writes them; this chunk contains no `TASKBOARD_REGEN_GOLDENS`
  run and no committed-corpus edit of any kind.
- **No CI wiring for `--self-test`** — the advisory-first posture
  (`:7-10`) records "no CI wiring" as a deliberate decision; reopening
  it is an operator decision, not this chunk's.
- **No manifest-entry shape validation** — `run()`'s
  `float(entry["axes"]["scale"])` (`:1555`) is the twin hazard of
  #1892's class but reads the machine-upserted, Rust-pinned manifest;
  recorded on the issue (comment 2026-12-21), deliberately out of the
  fix.
- **No re-baseline of any committed findings report** — the
  `.artifacts` analyzer reports are point-in-time records.
- **No threshold retuning in `group_lines`** — `LINE_CENTRE_TOL_FRACTION`
  and `LINE_X_GAP_LOGICAL` keep their calibration comments and values;
  only the grouping algorithm changes.
- **No pytest/test-file adoption** — the in-script `--self-test` module
  is the house pattern; no new dependency, no new test file.
- **No `design_logical_width` rewrite** — the filename parse stays as
  the documented fallback (the self-test helpers depend on it); only
  its docstring gains the naming-shape truth.

## 8. Risks — the invariants that could silently break

- **`group_lines`' consumers are three:** `detect_t1` (ladder
  judgment + skip note), `detect_q1` (sampling boxes), `detect_i1`
  (line claims). The union-find change alters line boxes on the real
  corpus (§3: 53/43 T1 churn) but must not alter the FIXTURE pins —
  verified (all pins pass), and stage 2 re-runs `--self-test` per
  commit to keep that true. A pin that flips under this commit is a
  finding to diagnose, never a pin to weaken (AGENTS §5).
- **`grade_for`'s signature change is additive-only** — every existing
  call site keeps working via the `design_width=None` fallback; the
  two call sites that must forward the real width are `analyze_golden`
  and `apply_host_edge_regrades` (the latter is easy to miss — it
  re-grades C1 findings AFTER detection, inside `run()`'s geometry
  branch `:1568`; a missed forwarding silently re-introduces the
  misparse for witnessed host-edge re-grades).
- **The `_geometry_fixture` extension must be a keyword with a
  default** — thirteen existing call sites (`:2471`, `:2480`, `:2496`,
  `:2504`, `:2514`, `:2523`, `:2535`, `:2544`, `:2553`, `:2563`,
  `:2574`, `:2586`, `:2603`) keep their exact behaviour.
- **The #1892 validation must not reject any committed sidecar** — the
  corpus oracle run is the tripwire (zero new `[[skip]]` rows: §3
  records skips 0 → 0).
- **No text assertions anywhere in the new pins** — notes and
  rationales are asserted by presence/structure only (AGENTS §5).

## 9. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for the layout_review script batch (branch fix/layout-review-script-batch-2026-12-21), in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-script-batch-2026-12-21 (it exists; recreate it on that branch only if missing — never `git worktree add <path> main`, and if the branch's PR already landed, work on <branch>-v2 per AGENTS §8).

Long-command discipline (binding, verbatim): the coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks (automatic) plus, if you need a cargo test at all, `scripts/run-quality-gates.sh cargo nextest run --workspace` — but this chunk needs NO cargo test (Python-only diff; no Rust test references the script). Any command you expect over ~5 minutes runs backgrounded with short interleaved polls and useful work between polls; commit all landed work BEFORE any wait. Flock deferral: when the gate lock is contended and no other useful work remains, never block — commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation (including the pre-commit hook's clippy step, which runs automatically) routes through scripts/memory-gate.sh — never a bare cargo. Never run scripts/run-quality-gates.sh bare for anything, never the coverage trio, never cargo mutants (operator ruling 2026-12-16), never a golden regen, never --no-verify.

1. Read AGENTS.md, docs/agent_dispatch.org, and the stage-1 plan .artifacts/plans/2026-12-21-layout-review-script-batch-plan.md in the worktree. The plan is normative; deviations need a recorded reason in your report.
2. Verify the BEFORE oracle line first: from the worktree root, `python3 -I scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry` (writes nothing; ~22 s; `python3 -I` because the script reads the committed corpus). It must print `analyzed 111 goldens: 2931 findings` with A1 1116 / A2 661 / T1 520 / M1 17 / C1 22 / I1 59 / G1 24 / G2 509 / G3 3. A different line means the tree moved — STOP and report instead of adapting silently.
3. Implement the four fixes exactly per the plan §4, one commit per issue in the plan §5 order, each `<type>(<module>): ...` subject with a body and `Closes #N` (§5 gives the exact subjects). TDD: the plan marks each pin RED-first (#1836, #1892 run-level pins, #1913 pins A/B) or GREEN-with-throwaway-RED (#1891, #1892 reader-level decode pin) — write the pin, watch it fail for the recorded reason on the unfixed code, then fix. Every pin is a `check(...)` in `self_test()` reusing the existing helpers by call; no text assertions; no new file; no pytest. The `_geometry_fixture` extension is an optional keyword with a default.
4. After every commit: `python3 scripts/layout_review.py --self-test` (exit 0 required; ~0.6 s). The pre-commit hooks run on every commit (fmt, slint lint, mockup tokens, stage-digest-check, shellcheck, clippy via memory-gate — the clippy step builds; the branch target dir is warm).
5. After the last commit, re-run the corpus oracle exactly as in step 2. Required AFTER line: `analyzed 111 goldens: 2921 findings` with T1 510 and every other family identical, zero new skip rows. Also record per-commit oracle lines if a commit boundary moves a count (#1891/#1836/#1892 individually must move nothing; #1913 alone carries the whole −10).
6. Housekeeping: probes and findings TOMLs live under /var/tmp/, never in the tree; remove any scripts/__pycache__/ (importing the module from a probe creates it); `git status --short` after the last commit shows nothing untracked; tests/goldens/ bytes untouched (`git status` proves it). Do not push, do not open a PR — shipping is stage 3's last task. Never merge, never touch main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, the before/after oracle lines verbatim, any deviation from the plan and why.
```

## 10. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for the layout_review script batch (branch fix/layout-review-script-batch-2026-12-21).

Long-command discipline (binding, verbatim): the coverage trio NEVER runs inside a subagent — CI's Code Coverage job is the oracle. Your gate is the pre-commit hooks (automatic) plus, if you need a cargo test at all, `scripts/run-quality-gates.sh cargo nextest run --workspace` — this chunk needs NO cargo test (Python-only diff). Any command you expect over ~5 minutes runs backgrounded with short interleaved polls; commit all landed work BEFORE any wait. Flock deferral: contended lock + no other useful work = commit, report "gate deferred: lock held by <holder>", end the stage. Every cargo invocation routes through scripts/memory-gate.sh — never a bare cargo; never run scripts/run-quality-gates.sh bare; never the coverage trio; never cargo mutants; never a golden regen; never --no-verify. Your scope ENDS at PR-open: you push and open the PR, you do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, the teardown, and the at-merge issue closures.

1. Read AGENTS.md, docs/agent_dispatch.org, and the stage-1 plan .artifacts/plans/2026-12-21-layout-review-script-batch-plan.md (the code-quality mandate applies to you); then `git fetch origin --prune` and rebase the branch onto origin/main (AGENTS §8 rebase dance; drop already-merged duplicates; resolve only real conflicts; push --force-with-lease if history rewrote) BEFORE reviewing the full branch diff versus the post-rebase base in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-layout-review-script-batch-2026-12-21.
2. Functional focus — this chunk's specific traps: (a) `grade_for`'s new `design_width` parameter must reach BOTH forwarding call sites (`analyze_golden` AND `apply_host_edge_regrades` inside run()'s geometry branch — a missed forwarding silently re-introduces the #1836 misparse for host-edge re-grades); (b) the four commits are standalone: `python3 scripts/layout_review.py --self-test` must be green at EVERY commit (`git rebase -x` over the four or checkout-and-run each); (c) the diff touches ONLY scripts/layout_review.py — any byte under crates/taskboard-ui-slint/tests/goldens/ (PNG, .geometry.toml, manifest.toml) is a blocking finding; (d) no text assertions in the new pins (notes/rationales asserted by presence/structure only); (e) the #1892 fix uses isinstance checks, never a bare except; (f) `design_logical_width`'s filename parse survives as the documented fallback and the existing board-*/icon-probe-* fixture-noise pins are untouched; (g) `_geometry_fixture` gains only an optional defaulted keyword — its thirteen existing call sites (fourteen matches of `_geometry_fixture(` including the definition; stage-2 correction 2026-12-21, §8's count confirmed) behave identically.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — here the analogous line is the script's own layering (reader / detectors / rubric / emission); (c) a single level of abstraction per function body. The script is OUTSIDE SonarCloud's scope (sonar-project.properties sets sonar.sources=crates) — record that fact; the no-copy/share-by-import law still binds: new pins reuse `findings_of`/`_geometry_fixture`/`_sidecar_text` by call, never paste leg sequences.
4. Re-run the gates yourself: `python3 scripts/layout_review.py --self-test` (exit 0), the corpus oracle `python3 -I scripts/layout_review.py crates/taskboard-ui-slint/tests/goldens --geometry` from the worktree root (expect the AFTER account: `analyzed 111 goldens: 2921 findings`, T1 510, no other family moved, zero new skip rows), and let the pre-commit hooks run on any fix commit. Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups); re-run the oracle if a fix could move a count.
6. Ship: push the branch, open the PR to main with gh (body: the four issues, the delta account §3 of the plan, the note that no committed artefact changes), then report the URL. Do NOT watch checks — the dispatcher owns the watch, CLEAN verification, teardown (from the project root, `git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-fix-layout-review-script-batch-2026-12-21`, confirmed via `git worktree list`), and the at-merge closures of #1836, #1891, #1892, #1913. Never merge; never touch main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, oracle lines you re-ran, worktree-left state.
```

## 11. Completion bookkeeping (dispatcher-owned)

- At merge, close #1836, #1891, #1892, #1913 (the commits carry
  `Closes #N`; verify all four closed, none silently dropped).
- The planning session commented on #1836 (the 19-golden misparse
  audit + the zero-live-victim fact), #1892 (the seven-shape crash
  audit + the manifest-entry twin hazard), and #1913 (the minimal
  reproduction + the updated 111-golden delta) on 2026-12-21 — those
  comments are the evidence trail for the merge.
- No backlog issue was FILED by planning (all four findings already had
  issues; the manifest-entry twin hazard is recorded as a comment on
  #1892 rather than a new issue — same reader path, same
  machine-generated-input defence, one idea).
- Deliberately not dispatched here: CI wiring for `--self-test`
  (posture decision, needs an operator ruling), manifest-entry shape
  validation, any group_lines threshold recalibration, any
  SonarCloud-scope change for `scripts/`.
