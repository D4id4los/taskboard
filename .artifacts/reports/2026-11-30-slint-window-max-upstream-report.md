# Local Upstream Bug Report — Slint `VerticalLayout` Cross-Axis `LayoutInfo.max` Collapse Locks Window Max Width

> **Notice:** Prepared locally for the operator's review. Not submitted upstream; the operator alone decides whether to report it.

- **Date:** 2026-11-30
- **Tracking issue (local):** `D4id4los/taskboard#778` (supersedes draft `.artifacts/reports/2026-11-18-slint-window-max-upstream-issue-draft.md`)
- **Pinned Slint version (`Cargo.lock`):** `1.18.1` (`slint`, `slint-build`, `i-slint-core`, `i-slint-compiler`, `i-slint-backend-winit`, `i-slint-backend-testing` all at `1.18.1`)
- **Latest upstream Slint checked (read-only, 2026-11-30):** `1.19.1` (released 2026-11-24; `1.19.0` released 2026-11-16)
- **Standalone reproducer crate:** `.artifacts/reports/slint-window-max-reproducer/` (non-workspace crate; `[workspace]` empty table)

---

## 1. Summary of the Behaviour

When a single child row with a bounded `max-width` (such as an icon button or a bare `Rectangle` with explicit `min-width`/`max-width`) is mounted — unconditionally or conditionally via `if` — directly inside a stretched root `VerticalLayout`, Slint's cross-axis constraint merge collapses the **entire layout's** horizontal `LayoutInfo.max` once the conditional-materialization pass (`ensure_item_tree_instantiated`) has run:

1. On the cross axis of a stretched `VerticalLayout`, `LayoutInfo` merges children by taking `min = max(child.min)` and `max = min(child.max).max(min)`. As a result, a single narrow bounded-max row overrides every unbounded sibling row in the layout.
2. Whenever the bounded row's `max-width` is less than or equal to the largest sibling's `min-width`, the merged `LayoutInfo.max` collapses to `max_sibling_min_width + horizontal_padding` — making the collapsed maximum **invariant to the bounded row's own width, label text, and element type** (e.g., changing a bounded row from `32px` to `96px` produces the exact same collapsed root `h.max`).
3. If the enclosing `Window` declares a `min-width` larger than that collapsed layout `max` (e.g., `Window { min-width: 480px; }` with a collapsed layout `max` of `264px`), the `Window`'s own horizontal `LayoutInfo` becomes inconsistent (`min = 480.0`, `max = 264.0`, i.e., `max < min`).
4. On desktop, `i-slint-backend-winit` (`adjust_window_size_to_satisfy_constraints`) applies the root `LayoutInfo.max` as the OS window's maximum width hint (`max(collapsed_max, min_width)`). An already-open, freely resizable window is immediately shrunk down to its `min-width` floor and locked there for as long as the conditional row remains mounted (verified on X11/XWayland via `WM_NORMAL_HINTS` gaining `program specified maximum size: 528 by 16777215` at scale `1.1`, and observed live on Wayland/KWin).
5. Because the collapse only triggers after the conditional item tree materializes (`ensure_item_tree_instantiated`), it does not appear before the event loop / materialization pass runs, so simple non-materializing checks miss it until runtime.

---

## 2. Environment & Pinned Versions

Read directly from this repository's `Cargo.lock` (not guessed):

- `slint`: `1.18.1`
- `slint-build`: `1.18.1`
- `i-slint-core`: `1.18.1`
- `i-slint-compiler`: `1.18.1`
- `i-slint-backend-winit`: `1.18.1`
- `i-slint-backend-testing`: `1.18.1`
- Host OS / desktop where field collapses occurred: x86_64 Linux, Wayland/KWin and X11/XWayland, base scale `1.0` and `1.1`.
- Rust edition of the reproducer crate: `2024`.

---

## 3. Minimal Standalone Reproducer

We extracted a minimal, self-contained, standalone crate at `.artifacts/reports/slint-window-max-reproducer/` with an empty `[workspace]` table so it does not join the parent repository's Cargo workspace:

- `.artifacts/reports/slint-window-max-reproducer/Cargo.toml`
- `.artifacts/reports/slint-window-max-reproducer/build.rs`
- `.artifacts/reports/slint-window-max-reproducer/repro.slint`
- `.artifacts/reports/slint-window-max-reproducer/src/main.rs`

### `repro.slint`

```slint
component UnseveredView inherits Rectangle {
    in property <bool> show-bounded-row: false;
    in property <length> bounded-row-width: 32px;

    VerticalLayout {
        padding: 12px;
        spacing: 8px;

        // An unbounded content row that expects to expand freely with the window.
        Rectangle {
            min-width: 240px;
            height: 40px;
            background: #dce8ff;
            Text {
                text: "Unbounded content row — window should widen freely";
                vertical-alignment: center;
            }
        }

        // A single conditionally-mounted row with a bounded max-width (e.g. an icon button).
        if root.show-bounded-row: Rectangle {
            min-width: root.bounded-row-width;
            max-width: root.bounded-row-width;
            height: 32px;
            background: #ffccd5;
        }
    }
}

component SeveredView inherits Rectangle {
    // Workaround (house R6-4 severing idiom): explicitly bound the view root's
    // max-width to an effectively unbounded constant so the cross-axis merge
    // from child rows cannot propagate to the Window.
    max-width: 99999px;
    in property <bool> show-bounded-row: false;
    in property <length> bounded-row-width: 32px;

    VerticalLayout {
        padding: 12px;
        spacing: 8px;

        Rectangle {
            min-width: 240px;
            height: 40px;
            background: #dce8ff;
            Text {
                text: "Unbounded content row — root max-width severs the merge";
                vertical-alignment: center;
            }
        }

        if root.show-bounded-row: Rectangle {
            min-width: root.bounded-row-width;
            max-width: root.bounded-row-width;
            height: 32px;
            background: #c8f7dc;
        }
    }
}

export component ReproWindow inherits Window {
    title: "Slint VerticalLayout cross-axis max-width collapse";
    min-width: 480px;
    min-height: 200px;
    in property <bool> show-bounded-row: false;
    in property <length> bounded-row-width: 32px;

    UnseveredView {
        width: 100%;
        height: 100%;
        show-bounded-row: root.show-bounded-row;
        bounded-row-width: root.bounded-row-width;
    }
}

export component WorkaroundWindow inherits Window {
    title: "Slint VerticalLayout with root max-width severing";
    min-width: 480px;
    min-height: 200px;
    in property <bool> show-bounded-row: false;
    in property <length> bounded-row-width: 32px;

    SeveredView {
        width: 100%;
        height: 100%;
        show-bounded-row: root.show-bounded-row;
        bounded-row-width: root.bounded-row-width;
    }
}
```

The harness (`src/main.rs`) reads the root component's horizontal `LayoutInfo` via the exact same mechanism used by our in-repo probe family (`crates/taskboard-ui-slint/tests/probes/*_window_max_probe_tests.rs`):

```rust
let inner = i_slint_core::window::WindowInner::from_pub(window.window());
let rc = inner.component();
i_slint_core::item_tree::ensure_item_tree_instantiated(&rc);
let comp = i_slint_core::item_tree::ItemTreeRc::borrow_pin(&rc);
let h = comp.as_ref().layout_info(i_slint_core::layout::Orientation::Horizontal);
```

---

## 4. How to Run & Observed Results (Expected vs Actual)

### Headless probe (default; requires no display server)

From the repository root (keeping build artefacts outside the repo under `/var/tmp`):

```sh
CARGO_TARGET_DIR=/var/tmp/slint-repro-target \
  cargo run --manifest-path .artifacts/reports/slint-window-max-reproducer/Cargo.toml
```

### Interactive desktop window (optional; uses winit on an active display)

```sh
# Buggy window — cannot be widened beyond min-width (480px):
CARGO_TARGET_DIR=/var/tmp/slint-repro-target \
  cargo run --manifest-path .artifacts/reports/slint-window-max-reproducer/Cargo.toml -- --window

# Workaround window — widens freely:
CARGO_TARGET_DIR=/var/tmp/slint-repro-target \
  cargo run --manifest-path .artifacts/reports/slint-window-max-reproducer/Cargo.toml -- --window --workaround
```

### Observed output (verified headlessly on Slint `1.18.1`, 2026-11-30)

```text
Unsevered (row hidden):                       min=480.0 preferred=338.0 max=3.403e38 (f32::MAX / unbounded)
Unsevered (row shown, pre-materialization):   min=480.0 preferred=338.0 max=3.403e38 (f32::MAX / unbounded)
Unsevered (row shown, 32px, materialized):    min=480.0 preferred=264.0 max=264.0
Unsevered (row shown, 96px, materialized):    min=480.0 preferred=264.0 max=264.0
Severed   (row shown, 32px, materialized):    min=480.0 preferred=264.0 max=99999.0
```

### Expected vs Actual

- **Expected:** Mounting a single bounded-width row (e.g., an icon button) inside a `VerticalLayout` whose sibling rows are unbounded should not collapse the entire layout's cross-axis `LayoutInfo.max` below the `Window`'s own `min-width`, and should not lock an interactive desktop window so the user cannot widen it.
- **Actual:**
  - Before the conditional row mounts (`show-bounded-row: false`) — and even after setting `show-bounded-row: true` before `ensure_item_tree_instantiated` — `h.max` is `3.403e38` (`f32::MAX`, unbounded).
  - Once `ensure_item_tree_instantiated` runs, `h.max` collapses to **`264.0`** (`240px` wide-row `min-width` + `2 * 12px` padding), strictly less than the `Window`'s own `min-width` (`480.0`).
  - Tripling the bounded row's width from `32px` to `96px` leaves `h.max` unchanged at **`264.0`** (confirming the invariance observed in production whenever `bounded_row.max <= max_sibling_min`).
  - Applying `max-width: 99999px` at the view component root (`SeveredView`) restores `h.max = 99999.0`.

### Verification scope note

- **Verified (2026-11-30):** Standalone crate compiles cleanly on Slint `1.18.1` (outside the workspace; verified absent from `cargo metadata --no-deps`) and runs headlessly on `i-slint-backend-testing`, reproducing the exact `LayoutInfo.max` transition (`3.403e38` → `264.0`, invariant across `32px`/`96px`, restored to `99999.0` with severing).
- **Not run during this local preparation:** The interactive `--window` winit launch was intentionally not opened on the operator's live desktop session; the OS-level winit `WM_NORMAL_HINTS` clamping (`program specified maximum size: 528 by 16777215` at scale `1.1`) was previously verified directly on X11/XWayland and Wayland/KWin in `.artifacts/reports/2026-11-14-task-view-window-max-width-collapse-report.md`.

---

## 5. Real-World Occurrences in This Application

This behaviour is not a contrived synthetic case — we hit it repeatedly in production desktop usage across multiple views before introducing a systemic view-root severing rule and probe suite:

1. **Task view (`#778`, 2026-11-14, commit `8698fc0f`, report `.artifacts/reports/2026-11-14-task-view-window-max-width-collapse-report.md`):** Opening `TaskView` (`crates/taskboard-ui-slint/ui/views/task-view.slint`) on a rule-less open task mounted the conditional add-repeat `IconButton` row (`if (... && root.task.series-edit-visible)`). Root `h.max` collapsed to `238` px at scale `1.0` (`327.6` px at scale `1.1`), `WM_NORMAL_HINTS` gained `program specified maximum size: 528 by 16777215` (`480 * 1.1`), and the app window snapped down and could not be widened while the Task view was open.
2. **Plan-Next-Day view & Habit-History view (`#1029`, commits `8b70fe7b` and `1276151a`):** `PlanNextDayView` (`ui/views/plan-next-day-view.slint`) hit the same collapse when its empty-state mount bounded the root merge; during the systemic view-root severing sweep (`1276151a`), reverting the sever line on `HabitHistoryView` (`ui/views/habit-history-view.slint`) immediately collapsed its probe root to `h.max = 88` px from bounded default-mount content.
3. **Today view (`#1197`, 2026-11-21, census `.artifacts/plans/2026-11-22-today-severing-sweep-plan.md`):** Third user-reported recurrence on desktop — opening the Today view (`ui/views/today-view.slint`, which had been added after `TaskView` without a root sever line) once again capped the OS window's maximum width so it could not be widened. Resolved by the `1276151a` sweep, later extended to `AppWindow` (`1fd1e48c`, `#1378`) and `AlarmWindow` (`957b56e8`, `#1251`), and guarded permanently by ten per-view/per-window `*_window_max_probe` tests (`crates/taskboard-ui-slint/tests/*_window_max_probe.slint` and `crates/taskboard-ui-slint/tests/probes/*_window_max_probe_tests.rs`).

---

## 6. Workaround

We apply what we call the **R6-4 severing idiom** at every window-facing view root (and at `AppWindow` / `AlarmWindow`):

```slint
// ui/theme.slint
out property <length> layout-severing-max-width: 99999px;

// At the root of each view component (e.g. TaskView, TodayView, HabitHistoryView, ...):
export component TaskView inherits FocusScope {
    max-width: Theme.layout-severing-max-width;
    // ...
}
```

Stating an explicit effectively-unbounded `max-width` on the component root severs the upward propagation of its child `VerticalLayout`'s cross-axis `max`, so the `Window` receives `h.max = 99999.0` (effectively unbounded) regardless of any bounded-max rows added inside the view.

---

## 7. Read-Only Check Against Current Upstream Slint (2026-11-30)

We checked Slint's public GitHub releases, `CHANGELOG.md`, and issue tracker (read-only) against our pinned `1.18.1`:

- **Newer releases since `1.18.1`:** `1.19.0` (2026-11-16) and `1.19.1` (2026-11-24).
- **Fixed in `1.19.0` / `1.19.1`?** **No evidence of a fix.** Neither `1.19.0` nor `1.19.1` in `CHANGELOG.md` mentions changing `VerticalLayout` cross-axis `LayoutInfo.max` propagation or winit applying collapsed layout max constraints to the OS window. In fact, `1.19.0` *broadened* constraint propagation for `if` / `for` children under Slint edition 1.19 (`#407`, `#13592`, ecosystem note `#13972`). (Note: `1.18.0` had previously fixed min/max constraints being ignored when `cross-axis-alignment` is not `stretch`, which is already in our `1.18.1`.)
- **Important prior upstream triage context for the operator's decision:**
  - `slint-ui/slint#5391` (*"HorizontalLayout restricting window size"*, closed 2024-06-28 as working as designed): maintainers (`ogoffart`) stated that upward propagation of child `min`/`max` constraints through layouts to the `Window` is intentional, while noting that the `max < min` degenerate case is "not great" and suggesting non-stretch `alignment` as a workaround.
  - `slint-ui/slint#11170` (*"Layouts can stop window resizing"*, closed 2026-04-08 as a duplicate of `#8329`, *"Visualize invalid layout constraints in the live preview"*, referencing `#2587`): when a `VerticalLayout` contained a fixed-width rectangle alongside a `Window { min-width: 400px; }`, maintainers again confirmed this propagation is currently intentional because cross-axis alignment defaults to stretch, and directed the UX improvement toward unsatisfiable-constraint diagnostics (`#8329`) and documentation.
- **Implication for the operator:** Because upstream currently treats stretched-layout cross-axis `max` propagation to `Window` as by-design (tracking unsatisfiable `max < min` constraints under `#8329`), the most actionable upstream angle — if the operator chooses to report anything at all — is specifically the **runtime conditional-mount cliff** (a single `if`-mounted icon button in a stretched `VerticalLayout` flipping an already-open resizable desktop window into `max < min` and shrinking/locking the OS window mid-session) rather than claiming upward constraint propagation itself is unintended. Alternatively, the operator may choose not to file upstream and simply keep our R6-4 severing workaround and probe family in place.
