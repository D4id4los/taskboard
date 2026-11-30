# Test/infra batch T1 — plan

Branch `test/infra-batch-t1`, one commit per issue, one PR. Source
issues are read in full with comments; no user-visible behaviour
changes anywhere in this batch.

## Per-issue approach

1. **#1502 (harness FocusScope key seam).** The widget layer already
   exposes typed focus hand-offs (the nonce seams:
   `ColourPickerAssembly::focus-hue/sv/grid`, consumed by the labels
   overlay through the window's public `mask-focus(index)` seam); what
   the harness lacks is a primitive that invokes a window focus seam,
   settles the mock clock, and *asserts* the focus owner's accessible
   label. Add `Harness::focus_scope(seam, expected_label)` in
   `tests/support/harness.rs` (assertion = typed focus-owner fact, no
   sleeps). Migrate only the demonstration the issue names:
   `us28_s4_keyboard_nudges_reach_any_colour` now focuses the SV/hue
   scopes via `mask-focus` and drives the arrows as raw strokes
   (the widget's own `key-pressed` handlers), asserting the same
   projected-colour outcomes. File header note updated.

2. **#1592 (golden tolerance).** Measure first: temporary
   instrumentation prints the per-golden max luma/chroma cell diff;
   run the golden-compare corpus ≥ 3×; record the max deviation.
   Tighten `MAX_CELL_DIFF`/`MAX_CHROMA_CELL_DIFF` (currently 8/8) to
   measured-max + a stated margin, never below a value that passed
   all runs. If deviation is not zero-ish, do NOT tighten; report and
   leave the issue open with a comment instead.

3. **#1462 (scale-axis semantics).** Record in
   `tests/support/golden_manifest.rs` docs + a `manifest.toml` header
   comment: `scale` is the app's `Theme.base-scale` multiplier the
   capture mounted with (`UiSettings.scale` → the mount's global
   setter; the testing platform's scale factor is 1), so the
   design-logical width a cell exercises is `width / scale` and the
   whole 3.0 row (200/333/500 design-logical) samples sub-minimum
   windows (interactive minimum: 480 design-logical, app-window
   `min-width: 480px * base-scale`). Add base-scale goldens: board +
   today at base-scale 1.5 and 2.0 at width 1000 (4 new PNGs, regen
   pass, each PNG looked at before commit). Re-grade the
   sub-minimum-geometry C1s as fixture noise in
   `scripts/layout_review.py` (deterministic rubric arm keyed on
   `width/scale < 480` from the golden name) and regenerate the
   findings toml/md. No production UI code changes.

4. **#1492 (scrim-aware Q1).** In `scripts/layout_review.py`
   `detect_q1`: when the measured pair sits in the scrim band
   (`SCRIM_INK_MAX_CHANNEL` kept as the *detection* predicate), un-blend
   both ink and background through the known 50 % #0b0d12 transform
   (recovered = 2·measured − scrim) and compute the WCAG ratio on the
   recovered token pair; grade on the recovered ratio (no class-wide
   waiver — a real sub-floor defect under a scrim grades fix-now).
   Findings carry the recovered ratio + a `scrim` marker. Self-test
   extended: the blend-of-a-token case now passes clean, a genuine
   sub-floor ink under the scrim grades fix-now. No existing assertion
   weakened (the old scrim-blend self-test asserted the *band* waiver;
   the new semantics resolve the same fixture by recovering the
   above-floor token pair — the sub-floor detection strength strictly
   grows).

5. **#1533 (duration instrumentation).** `#[tracing::instrument]`
   spans (or span! + duration fields) on
   `taskboard-sync-files-nextcloud::send_with_retries`/`attempt` and
   `taskboard-sync-nextcloud::send_with_retries`/`attempt` (fields:
   method, url path, attempt index, duration, outcome), the cycle leg,
   and the state engine's per-batch persist (`repo.apply` in
   `taskboard-state/src/actor.rs` — duration + action count). Tests:
   a recording `tracing` layer (custom `Layer` collecting span names +
   fields in a Vec) asserted structurally — span names exist, duration
   field present; no log-text assertions.

6. **#1412 (source-scan inventories).** Two new members in
   `tests/inventory/`, wired into `tests/structural.rs`, built on
   `source_scan::Blanked` (slint side) and plain source scans (Rust
   side):
   - `widget_policy_inventory.rs`: over `ui/*.slint`, `ui/views/`,
     `ui/compositions/` (widgets and the sanctioned leaves exempt by
     rule), counting `key-pressed`, `TouchArea {`, `FocusScope {`,
     `visible:`-gating sites; every live site is an explicit,
     commented exemption entry (file, pattern, live count, issue
     link); totality (site count == exempted count, per file/pattern)
     and no-stale-entry both enforced.
   - `ui_purity_inventory.rs`: over `src/` production modules:
     no `std::fs/env/process/net`, no `async fn`/runtime, no
     `Mutex`/`RwLock`/`block_on`, no wall-clock reads outside the
     frozen-clock seam; same exemption discipline.
   Both pass on today's tree; planted-violation proof done as a
   throwaway local run, not committed.

7. **#1386 (put_create 412).** `FakeFilesTransport::answer_412_once`
   consulted in `put_create` too (before the exists-412 F3 arm; model
   unchanged, one-shot). One unit test beside the fake (a test of
   test-support is the deliverable here): armed path → 412 once with
   no model change, next `put_create` succeeds.

8. **#1079 (lld link-memory, measurement).** `/usr/bin/time -v`
   around `scripts/memory-gate.sh cargo build --release -p
   taskboard-app` with lld (config default) vs
   `RUSTFLAGS="-Clink-arg=-fuse-ld=bfd"`; record peak RSS both ways in
   `.artifacts/reports/2026-11-30-lld-link-memory-report.md`; comment
   on the issue with the gate-revisit verdict. No build-config change.

9. **#1590 (ui-pure mutation cost, measurement).** Bounded sample via
   `scripts/mutants-gate.sh` (never bare, never --jobs): a small
   `--file … --shard k/n` slice of the ui-pure spec, measured once
   with the workflow's current test tool args and once with the
   nextest filter lever (`--cargo-test-arg -E 'test(resolver)'`-class
   scoping). Numbers + a slice-adjustment recommendation (no SPECS
   edit) in `.artifacts/reports/2026-11-30-ui-pure-mutation-cost-report.md`.

## Gates

Per-commit pre-commit hooks; targeted
`scripts/memory-gate.sh cargo …` runs; one background
`scripts/run-quality-gates.sh cargo nextest run --workspace`;
scripts' self-tests (`python3 scripts/layout_review.py --self-test`,
per its main); golden compare ≥ 3 runs for #1592. No full §10 suite,
no llvm-cov (dispatcher-owned).
