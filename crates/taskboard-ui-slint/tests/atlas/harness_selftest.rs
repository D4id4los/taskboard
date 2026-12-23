// SPDX-License-Identifier: AGPL-3.0-only

//! The atlas harness's self-tests (chunk 1): the dump's byte
//! stability over the mounted `AppWindow` (the determinism pin, the
//! chunk plan §9 fallback shape) and the settle-hook table's
//! structural bijection with the `fn capture_*` definitions under
//! `tests/atlas/` (dispatch plan §2.6 — the repeater refresh guard's
//! two-sided honesty shape, applied to a string table).

use std::path::PathBuf;
use std::sync::Arc;

use arc_swap::ArcSwap;

use crate::common::{Cell, RegenRefusal, goldens_dir, regen_job_contract};
use crate::settle_hooks::{SETTLE_HOOKS, SettleHook};
use crate::support;
use crate::support::atlas_dump::Axes;
use crate::support::driver::{DriverOptions, JourneyDriver as _, SlintDriver};

/// T2 — the determinism pin, over the mounted `AppWindow` (the chunk
/// plan §9's recorded fallback, triggered: an inline `slint!` macro
/// host compiles WITHOUT the Slint element debug info the `ElementHandle`
/// API requires — `build.rs` compiles the committed fixtures with it,
/// macro expansions cannot carry it — so the pin rides the real tree
/// T1's walk addresses). Two independent dumps render byte-identically,
/// every adjacent row pair is in the sidecar total order (the sort ran),
/// the anonymous-drop rule holds on every row, and the row metadata
/// rides along through the delegation surface. The `"none"` role
/// rendering itself is pinned at the lowest layer by
/// `driver::role_name`'s platform-free unit test.
#[test]
fn the_atlas_dump_is_byte_stable_across_runs() {
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        |driver: &mut SlintDriver| {
            let (commands_tx, _commands_rx) = tokio::sync::mpsc::channel(16);
            let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
            let (system_tx, system_rx) = tokio::sync::broadcast::channel(4);
            let (signals_tx, signals_rx) = tokio::sync::broadcast::channel(4);
            drop(system_tx);
            drop(signals_tx);
            let (_htx, health) = tokio::sync::watch::channel(
                taskboard_ui_slint::presentation::DeliveryHealth::default(),
            );
            let handle = taskboard_ui_slint::mount(
                Arc::new(ArcSwap::from_pointee(taskboard_domain::AppState::default())),
                signals_rx,
                system_rx,
                commands_tx,
                requests_tx,
                taskboard_ui_slint::UiSettings::default(),
                health,
                crate::support::health::detached_audio(),
                None,
            )
            .expect("mount succeeds on the testing backend");
            handle.dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
            driver.bind(&handle);
            driver.advance_time(0); // instantiate conditionals

            let axes = Axes {
                scale: 1.0,
                width: 1000,
                height: 900,
            };
            let first = support::atlas_dump::dump_sorted(handle.window());
            let second = support::atlas_dump::dump_sorted(handle.window());
            assert_eq!(first, second, "two independent dumps agree structurally");
            let rendered =
                support::atlas_dump::render_sidecar(DOCUMENT_NAME, &axes, &first, CAPTURE_DATE);
            let rendered_again =
                support::atlas_dump::render_sidecar(DOCUMENT_NAME, &axes, &second, CAPTURE_DATE);
            assert_eq!(rendered, rendered_again, "byte stability across two runs");

            // The real tree yields a populated dump in the sidecar's
            // total order.
            assert!(!first.is_empty(), "the mounted board yields rows");
            assert!(
                support::atlas_dump::is_sorted_by_sidecar_order(&first),
                "the dump is sorted by (id, label, rect bits)"
            );

            // The drop rule: every surviving row carries an address.
            assert!(
                first
                    .iter()
                    .all(|row| !row.id.is_empty() || !row.label.is_empty()),
                "no anonymous row survived the mint"
            );
            // Qualified ids ride along (the second addressing family).
            assert!(
                first.iter().any(|row| row.id.contains("::")),
                "qualified-id rows are present"
            );
            // The role and opacity metadata are populated, never empty.
            assert!(
                first.iter().all(|row| !row.role.is_empty()),
                "every row renders a role string"
            );
            #[allow(clippy::float_cmp)] // the fully-opaque default is exact
            {
                assert!(
                    first.iter().any(|row| row.opacity == 1.0),
                    "the computed opacity rides along"
                );
            }
        },
    );
}

/// The determinism pin's fixed document facts (never the wall clock —
/// the real capture date is minted at the regen call site in chunk 2).
const DOCUMENT_NAME: &str = "atlas-harness-pin";
const CAPTURE_DATE: &str = "2026-12-12";

/// The committed corpus's PNG stems and sidecar stems (sorted; a
/// sidecar stem is the file name minus the `.geometry.toml` suffix).
fn committed_corpus_stems() -> (Vec<String>, Vec<String>) {
    let mut pngs = Vec::new();
    let mut sidecars = Vec::new();
    for entry in std::fs::read_dir(goldens_dir()).expect("the goldens dir is readable") {
        let name = entry
            .expect("a dir entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if let Some(stem) = name.strip_suffix(".geometry.toml") {
            sidecars.push(stem.to_owned());
        } else if std::path::Path::new(&name)
            .extension()
            .is_some_and(|extension| extension == "png")
        {
            pngs.push(name.trim_end_matches(".png").to_owned());
        }
    }
    pngs.sort();
    sidecars.sort();
    (pngs, sidecars)
}

/// The committed corpus's parsed sidecars (the census tests' shared
/// input): `(stem, document)` pairs in stem order, one read per
/// sidecar through the same `read_sidecar` seam the corpus
/// assertions use.
fn committed_sidecars() -> Vec<(String, support::atlas_dump::Sidecar)> {
    committed_corpus_stems()
        .1
        .into_iter()
        .map(|stem| {
            let sidecar = support::atlas_dump::read_sidecar(
                &goldens_dir().join(format!("{stem}.geometry.toml")),
            )
            .expect("every committed sidecar parses for the census");
            (stem, sidecar)
        })
        .collect()
}

/// T6 (dispatch plan §4, the sidecar-absent tolerance): every
/// committed sidecar stem carries its PNG — the half-present pair is
/// the typed failure. PNGs without sidecars remain the NON-atlas
/// corpus state (chunk 3's Tier S cells land the same way): the count
/// is logged, never asserted — the atlas tier's own tightening lives
/// in `every_atlas_primary_cell_commits_a_reachable_sidecar_pair`,
/// and this log-not-assert shape is not weakened.
#[test]
fn every_sidecar_bijects_with_the_golden_corpus() {
    let (pngs, sidecars) = committed_corpus_stems();
    support::atlas_dump::verify_sidecar_corpus(&pngs, &sidecars)
        .expect("every sidecar stem carries its PNG");
    let committed_pngs_without_sidecars = pngs.iter().filter(|png| !sidecars.contains(png)).count();
    // A log line, not an assertion — the non-atlas corpus tolerance.
    dbg!(committed_pngs_without_sidecars);
}

/// T6: every committed sidecar parses with typed fields and every
/// element row is well-formed — a non-empty role string, a finite
/// rect, opacity in the unit interval. The chunk-2 cells give it its
/// real population.
#[test]
fn every_committed_sidecar_parses_with_typed_fields() {
    let (_, sidecars) = committed_corpus_stems();
    for stem in sidecars {
        let path = goldens_dir().join(format!("{stem}.geometry.toml"));
        let sidecar = support::atlas_dump::read_sidecar(&path)
            .unwrap_or_else(|error| panic!("sidecar {stem} must parse, got {error:?}"));
        assert!(
            !sidecar.name.is_empty() && !sidecar.capture.is_empty(),
            "sidecar {stem} carries its identity fields"
        );
        for (index, row) in sidecar.elements.iter().enumerate() {
            assert!(
                !row.role.is_empty(),
                "sidecar {stem} row {index} renders a role string"
            );
            assert!(
                row.rect.x.is_finite()
                    && row.rect.y.is_finite()
                    && row.rect.w.is_finite()
                    && row.rect.h.is_finite(),
                "sidecar {stem} row {index} carries a finite rect"
            );
            assert!(
                (0.0..=1.0).contains(&row.opacity),
                "sidecar {stem} row {index} carries an opacity in the unit interval"
            );
        }
    }
}

/// The id-minting rule's rule-3 invariant over the committed corpus
/// (`docs/testing_strategy.org` §7, "The layout atlas sidecars and the
/// id-minting rule"): identity is exact geometry — within one
/// sidecar, no two rows share the exact `(x, y, w, h)` float-BIT
/// tuple. `to_bits()`, not float equality: the same identity
/// `support::driver::dedupe_instances` keys the walk's first-wins
/// collapse on, so this reddens exactly when the walk's dedupe
/// semantics move shape. A refinement that keeps named elements over
/// anonymous ones changes WHICH rows exist (a reviewed golden
/// change) but never produces duplicates — the census survives it. A
/// red run means the rule or the corpus moved: re-derive the rule
/// before touching any golden.
#[test]
fn no_committed_sidecar_carries_duplicate_rect_bits() {
    for (stem, sidecar) in committed_sidecars() {
        let mut seen = std::collections::HashSet::<[u32; 4]>::new();
        for row in &sidecar.elements {
            let bits = [
                row.rect.x.to_bits(),
                row.rect.y.to_bits(),
                row.rect.w.to_bits(),
                row.rect.h.to_bits(),
            ];
            assert!(
                seen.insert(bits),
                "sidecar {stem} carries two rows with the exact rect bits {bits:?}"
            );
        }
    }
}

/// The id-minting rule's rule-2 mint shape over the committed corpus
/// (`docs/testing_strategy.org` §7): every non-empty committed id is a
/// qualified `<Component>::<element>` pair — a CamelCase component, a
/// `::` join, a kebab-case element (the parse-time mint's shape,
/// i-slint-compiler 1.18.1 `object_tree.rs`, quoted as the character
/// predicate below — the workspace pins no regex crate). A Slint bump
/// that changes the qualified-id convention reddens here loudly
/// instead of silently invalidating the documented rule. The empty id
/// stays legal: the mint seeds no id for anonymous elements, and the
/// anonymous-drop rule governs the rows those would carry.
#[test]
fn every_committed_sidecar_id_is_a_qualified_component_element_pair() {
    let sidecars = committed_sidecars();
    let ids: Vec<&str> = sidecars
        .iter()
        .flat_map(|(_, sidecar)| sidecar.elements.iter().map(|row| row.id.as_str()))
        .filter(|id| !id.is_empty())
        .collect();
    assert!(
        !ids.is_empty(),
        "the committed corpus yields non-empty ids to census"
    );
    let unqualified = ids
        .iter()
        .find(|id| !id_is_a_qualified_component_element_pair(id));
    assert!(
        unqualified.is_none(),
        "a committed id is not a qualified Component::element pair: {unqualified:?}"
    );
}

/// The `^[A-Z][A-Za-z0-9]*::[a-z][a-z0-9-]*$` mint shape as a
/// character predicate: an uppercase-leading CamelCase component, the
/// `::` join, a lowercase-leading kebab element — and nothing else
/// (a second `::` fails the element half, an unqualified id fails the
/// split).
fn id_is_a_qualified_component_element_pair(id: &str) -> bool {
    let Some((component, element)) = id.split_once("::") else {
        return false;
    };
    let camel_case = |s: &str| {
        let mut chars = s.chars();
        matches!(chars.next(), Some(head) if head.is_ascii_uppercase())
            && chars.all(|ch| ch.is_ascii_alphanumeric())
    };
    let kebab_case = |s: &str| {
        let mut chars = s.chars();
        matches!(chars.next(), Some(tail) if tail.is_ascii_lowercase())
            && chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
    };
    camel_case(component) && kebab_case(element)
}

/// T6's chunk-2 tightening (the chunk plan §6, the reachability
/// corpus assertion): every atlas primary cell commits BOTH halves of
/// its pair — the PNG and the parsed `.geometry.toml` — and the
/// sidecar agrees with the cell as data:
/// `reachable == true` (the §3 sub-grid's arithmetic, re-proven per
/// cell — the (600, 1.5)/(600, 2.0) pairs are absent from the cell
/// tables, which IS the enforcement), the axes equal the cell's
/// triple, the window equals the design-logical size computed HERE
/// (never copied from the sidecar), and the committed bytes re-render
/// byte-identically from their parsed content (the corpus half of the
/// determinism pin; the per-capture live half is
/// `primary::verify_sidecar_against_capture`). Each cell also settles
/// as its capture fn's settle-table entry — one law, one place.
#[test]
fn every_atlas_primary_cell_commits_a_reachable_sidecar_pair() {
    every_cell_pair_table_commits([
        ("capture_board_cells", crate::primary::BOARD_CELLS),
        ("capture_today_cells", crate::primary::TODAY_CELLS),
        ("capture_task_view_cells", crate::primary::TASK_VIEW_CELLS),
        (
            "capture_task_view_mid_short_cell",
            crate::primary::TASK_VIEW_MID_SHORT_CELLS,
        ),
    ]);
}

/// T-3 (the chunk-3 sibling of the corpus assertion above): every
/// Tier S surface cell commits BOTH halves of its pair under the
/// same law — PNG present, sidecar parses, `reachable == true`, the
/// axes equal the cell triple, the design-logical window computed
/// here, the committed bytes re-render byte-identically, and the
/// cell settles as its capture fn's table entry.
#[test]
fn every_atlas_surface_cell_commits_a_reachable_sidecar_pair() {
    every_cell_pair_table_commits([
        (
            "capture_status_panel_cell",
            crate::surfaces::STATUS_PANEL_CELLS,
        ),
        (
            "capture_export_dialog_cell",
            crate::surfaces::EXPORT_DIALOG_CELLS,
        ),
        (
            "capture_habit_history_cell",
            crate::surfaces::HABIT_HISTORY_CELLS,
        ),
        ("capture_stack_view_cell", crate::surfaces::STACK_VIEW_CELLS),
        (
            "capture_habit_edit_cells",
            crate::surfaces::HABIT_EDIT_CELLS,
        ),
        (
            "capture_habit_edit_readonly_cell",
            crate::surfaces::HABIT_EDIT_READONLY_CELLS,
        ),
        (
            "capture_track_entries_form_cell",
            crate::surfaces::TRACK_ENTRIES_FORM_CELLS,
        ),
        ("capture_catalogue_cells", crate::catalogue::CATALOGUE_CELLS),
    ]);
}

/// T-5 (the chunk-11 sibling, Decision 26.11 #1879): every wave-1
/// legacy remount cell commits BOTH halves of its pair, with the
/// reachability law AS COMPUTED (the chunk-11 plan D5): the alarm
/// window's content-sized stems (351×64, and the forced 600×64 /
/// 1500×64 breakpoint staging) sit below the #1462 interactive
/// minimum and record `reachable = false` honestly — the writer's own
/// arithmetic, re-proven per cell from the same constants. Everything
/// else under the shared law: PNG present, sidecar parses, name, axes,
/// the design-logical window computed here, byte-identity, hook
/// agreement. The Decision 26.5 task-rule cell (#1893's one-cell job,
/// `alarm-window-task-rule-1.0-351`) is pair-checked under the same
/// law, its 351×100 stem recording `reachable = false` honestly per
/// the chunk-11 plan D5.
#[test]
#[allow(clippy::too_many_lines)] // the pair tables are explicit data — one row per (job, table)
fn every_atlas_remount_cell_commits_a_sidecar_pair() {
    every_cell_pair_table_commits_under(
        [
            (
                "capture_capture_overlay_cells",
                crate::legacy_remount::CAPTURE_OVERLAY_CELLS,
            ),
            (
                "capture_plan_next_day_cells",
                crate::legacy_remount::PLAN_NEXT_DAY_CELLS,
            ),
            (
                "capture_review_walk_cells",
                crate::legacy_remount::REVIEW_WALK_CELLS,
            ),
            (
                "capture_action_menu_cells",
                crate::legacy_remount::ACTION_MENU_CELLS,
            ),
            (
                "capture_search_palette_cells",
                crate::legacy_remount::SEARCH_PALETTE_CELLS,
            ),
            (
                "capture_settings_cells",
                crate::legacy_remount::SETTINGS_CELLS,
            ),
            (
                "capture_settings_enabled_cell",
                crate::legacy_remount::SETTINGS_ENABLED_CELLS,
            ),
            (
                "capture_alarm_window_cells",
                crate::legacy_remount::ALARM_WINDOW_CELLS,
            ),
            (
                "capture_alarm_window_task_rule_cells",
                crate::legacy_remount::ALARM_TASK_RULE_CELLS,
            ),
            // The legacy-tail remount's tables (#2008, the deferral
            // tail): the same AsComputed law — the tail's 12
            // sub-minimum stems record `reachable = false` honestly.
            (
                "capture_board_extreme_cells",
                crate::legacy_tail::BOARD_EXTREME_CELLS,
            ),
            (
                "capture_today_extreme_cells",
                crate::legacy_tail::TODAY_EXTREME_CELLS,
            ),
            (
                "capture_task_view_extreme_cells",
                crate::legacy_tail::TASK_VIEW_EXTREME_CELLS,
            ),
            (
                "capture_labels_family_cells",
                crate::legacy_tail::LABELS_SUBMENU_CELLS,
            ),
            (
                "capture_labels_family_cells",
                crate::legacy_tail::LABELS_OVERLAY_CELLS,
            ),
            (
                "capture_labels_family_cells",
                crate::legacy_tail::LABELS_FORM_OPEN_CELLS,
            ),
            (
                "capture_labels_family_cells",
                crate::legacy_tail::LABELS_FORM_OPEN_LIGHT_CELLS,
            ),
            (
                "capture_editor_overlay_cells",
                crate::legacy_tail::FOCUS_OVERLAY_CELLS,
            ),
            (
                "capture_editor_overlay_cells",
                crate::legacy_tail::FOCUS_OVERLAY_LIGHT_CELLS,
            ),
            (
                "capture_editor_overlay_cells",
                crate::legacy_tail::DUE_EDITOR_CELLS,
            ),
            (
                "capture_editor_overlay_cells",
                crate::legacy_tail::RECUR_MODAL_CELLS,
            ),
            (
                "capture_editor_overlay_cells",
                crate::legacy_tail::RECUR_DETACH_CELLS,
            ),
            (
                "capture_editor_overlay_cells",
                crate::legacy_tail::CONFIRM_DANGER_CELLS,
            ),
            (
                "capture_editor_overlay_cells",
                crate::legacy_tail::CONFIRM_SUCCESS_CELLS,
            ),
            (
                "capture_editor_overlay_cells",
                crate::legacy_tail::CASCADE_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::BOARD_EMPTY_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::TODAY_EMPTY_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::REVIEW_EMPTY_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::REVIEW_EMPTY_LIGHT_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::SEARCH_PALETTE_EMPTY_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::BOARD_OVERFLOW_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::BOARD_MOVE_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::TRACK_ENTRIES_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::BOARD_LIGHT_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::TASK_VIEW_LIGHT_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::FOCUS_CELL_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::OVERDUE_BANNER_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::SETTINGS_LIGHT_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::REVIEW_LEDGER_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::KIOSK_BOARD_CELLS,
            ),
            (
                "capture_single_state_cells",
                crate::legacy_tail::SETTINGS_HALF_CELLS,
            ),
            (
                "capture_today_populated_cells",
                crate::legacy_tail::TODAY_LIGHT_CELLS,
            ),
            (
                "capture_today_populated_cells",
                crate::legacy_tail::TODAY_TWO_COLUMN_CELLS,
            ),
            (
                "capture_today_populated_cells",
                crate::legacy_tail::TODAY_TWO_COLUMN_LIGHT_CELLS,
            ),
            (
                "capture_today_populated_cells",
                crate::legacy_tail::HABITS_CELLS,
            ),
            (
                "capture_today_populated_cells",
                crate::legacy_tail::HABITS_KIOSK_CELLS,
            ),
            (
                "capture_today_populated_cells",
                crate::legacy_tail::KIOSK_TODAY_CELLS,
            ),
            (
                "capture_today_populated_cells",
                crate::legacy_tail::NOTIFICATION_CELLS,
            ),
            (
                "capture_icon_probe_tail_cells",
                crate::legacy_tail::ICON_PROBE_CELLS,
            ),
        ],
        ReachableLaw::AsComputed,
    );
}

/// The reachability law a corpus assertion pins (the chunk-11 plan
/// D5): `PinnedTrue` keeps the primary/Tier-S sub-grid law — those
/// cells are reachable by construction (the absent unreachable cells
/// ARE the enforcement). `AsComputed` pins the #1462 arithmetic
/// itself, so a sub-minimum window records `reachable = false`
/// honestly instead of failing the pair assertion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReachableLaw {
    PinnedTrue,
    AsComputed,
}

/// The shared corpus-assertion body (one definition — the three named
/// tests above are its entry points, the duplication-gate law): the
/// per-cell half-pair verification of the `(capture fn, cell table)`
/// pairs.
fn every_cell_pair_table_commits<const N: usize>(pairs: [(&str, &'static [Cell]); N]) {
    every_cell_pair_table_commits_under(pairs, ReachableLaw::PinnedTrue);
}

fn every_cell_pair_table_commits_under<const N: usize>(
    pairs: [(&str, &'static [Cell]); N],
    law: ReachableLaw,
) {
    let goldens = goldens_dir();
    for (capture_fn, cells) in pairs {
        let table_hook = settle_hook_of(capture_fn);
        for cell in cells {
            assert_eq!(
                cell.hook, table_hook,
                "cell {} settles as its capture fn's table entry",
                cell.name
            );
            let png = goldens.join(format!("{}.png", cell.name));
            assert!(png.is_file(), "atlas cell {} commits its PNG", cell.name);
            let sidecar_path = goldens.join(format!("{}.geometry.toml", cell.name));
            let sidecar = support::atlas_dump::read_sidecar(&sidecar_path)
                .unwrap_or_else(|error| panic!("sidecar {} parses: {error:?}", cell.name));
            assert_eq!(sidecar.name, cell.name, "the sidecar names its cell");
            let expected_axes = cell_axes(cell);
            // The design-logical window, computed here from the cell —
            // never copied from the sidecar's own header. The header
            // records it at the renderer's one-place contract
            // (`fmt_header_f32`: informational header facts; the exact
            // division underneath is re-proven by the D-4 byte-identity
            // pin, which re-renders the committed bytes from fresh rows
            // on every capture run), so the expected bytes go through
            // the same contract fn the writer used and round-trip to
            // the parsed value exactly.
            #[allow(clippy::cast_precision_loss)] // UI-scale px values
            let (logical_width, logical_height) = (
                cell.width as f32 / expected_axes.scale,
                cell.height as f32 / expected_axes.scale,
            );
            match law {
                ReachableLaw::PinnedTrue => assert!(
                    sidecar.reachable,
                    "atlas cell {} records reachable = true",
                    cell.name
                ),
                ReachableLaw::AsComputed => {
                    let computed = logical_width >= support::atlas_dump::MIN_LOGICAL_WIDTH
                        && logical_height >= support::atlas_dump::MIN_LOGICAL_HEIGHT;
                    assert_eq!(
                        sidecar.reachable, computed,
                        "atlas cell {} records the #1462 reachability arithmetic as computed",
                        cell.name
                    );
                }
            }
            assert_eq!(
                sidecar.axes, expected_axes,
                "sidecar {} axes equal the cell's (scale, width, height)",
                cell.name
            );
            #[allow(clippy::float_cmp)] // exact: the same 1-place round trip the writer ran
            {
                assert_eq!(
                    support::atlas_dump::fmt_header_f32(logical_width)
                        .parse::<f32>()
                        .ok(),
                    Some(sidecar.window.logical_width),
                    "sidecar {} records the computed design-logical width at the header's one-place contract",
                    cell.name
                );
                assert_eq!(
                    support::atlas_dump::fmt_header_f32(logical_height)
                        .parse::<f32>()
                        .ok(),
                    Some(sidecar.window.logical_height),
                    "sidecar {} records the computed design-logical height at the header's one-place contract",
                    cell.name
                );
            }
            let committed =
                std::fs::read_to_string(&sidecar_path).expect("the sidecar is readable");
            let re_rendered = support::atlas_dump::render_sidecar(
                &sidecar.name,
                &sidecar.axes,
                &sidecar.elements,
                &sidecar.capture,
            );
            assert_eq!(
                re_rendered, committed,
                "sidecar {} re-renders byte-identically from its parsed content",
                cell.name
            );
        }
    }
}

/// The cell's axis triple for the sidecar contract (the same mint the
/// capture path runs).
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)] // deliberate: f32 is the sidecar's float type
fn cell_axes(cell: &crate::common::Cell) -> Axes {
    Axes {
        scale: cell.scale as f32,
        width: cell.width,
        height: cell.height,
    }
}

/// The table hook for a capture fn. The entry's existence is the
/// settle guard's bijection law
/// (`the_settle_hook_table_bijects_with_the_atlas_captures` is the
/// structural backstop; a missing entry here is a guard failure).
fn settle_hook_of(capture_fn: &str) -> SettleHook {
    SETTLE_HOOKS
        .iter()
        .find(|(key, _)| *key == capture_fn)
        .map(|(_, hook)| *hook)
        .expect("the settle table names every capture fn")
}

/// The settle-hook table's bijection violations, typed (the guard's
/// pure half — the fixture test pins each variant, the live test runs
/// it over the real member sources).
#[derive(Debug, thiserror::Error)]
enum SettleGuardError {
    #[error("settle-hook entry {key} names no fn under tests/atlas/")]
    EntryWithoutCapture { key: String },
    #[error("capture fn {name} has no settle-hook entry")]
    CaptureWithoutEntry { name: String },
    #[error("settle-hook entry {key} appears twice")]
    DuplicateEntry { key: String },
}

/// The guard's pure half: `table` and the `tests/atlas/*.rs` sources
/// biject — every entry names a defined fn, every `fn capture_*`
/// definition has an entry, no entry repeats. The `capture_` name
/// prefix is RESERVED for the settle-hook table's subjects: any other
/// fn under `tests/atlas/` must not start with it (the #1874 trap:
/// `capture_date()` failed the guard until renamed
/// `minted_capture_date` — which is accepted precisely because the
/// law is `starts_with`, never `contains`).
fn settle_guard(
    table: &[(&str, SettleHook)],
    sources: &[(String, String)],
) -> Result<(), SettleGuardError> {
    let mut seen = std::collections::BTreeSet::new();
    for (key, _) in table {
        if !seen.insert(*key) {
            return Err(SettleGuardError::DuplicateEntry {
                key: (*key).to_owned(),
            });
        }
    }
    for (key, _) in table {
        let live = sources
            .iter()
            .any(|(_, source)| defined_fn_names(source).iter().any(|name| name == key));
        if !live {
            return Err(SettleGuardError::EntryWithoutCapture {
                key: (*key).to_owned(),
            });
        }
    }
    let keys: std::collections::BTreeSet<&str> = table.iter().map(|(key, _)| *key).collect();
    for (_, source) in sources {
        for name in defined_fn_names(source) {
            if name.starts_with("capture_") && !keys.contains(name.as_str()) {
                return Err(SettleGuardError::CaptureWithoutEntry { name });
            }
        }
    }
    Ok(())
}

/// The fn-definition extractor: names of the fns a source text
/// defines, one per line whose trimmed text starts with `fn ` (after
/// a leading visibility qualifier — `pub` and the `pub(...)` forms —
/// so a capture fn in any visibility spelling stays visible to the
/// law) and opens a paren right after the name. String literals and
/// comments never start a line with `fn `, so mention-style text
/// (doc comments, fixture strings) stays invisible to the scan.
fn defined_fn_names(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| {
            let trimmed = strip_visibility(line.trim_start());
            let body = trimmed.strip_prefix("fn ")?;
            let name: String = body
                .chars()
                .take_while(|ch| ch.is_alphanumeric() || *ch == '_')
                .collect();
            let opens = body[name.len()..].starts_with('(');
            (!name.is_empty() && opens).then_some(name)
        })
        .collect()
}

/// Strips a leading visibility qualifier (`pub`, `pub(crate)`,
/// `pub(super)`, `pub(in path)`) from a trimmed line, so the
/// extractor sees the `fn` behind it; a line that is not a
/// visibility-qualified item is returned unchanged.
fn strip_visibility(line: &str) -> &str {
    if let Some(rest) = line.strip_prefix("pub(") {
        return match rest.find(')') {
            Some(end) => rest[end + 1..].trim_start(),
            None => line,
        };
    }
    line.strip_prefix("pub ").unwrap_or(line)
}

/// The `tests/atlas/*.rs` member sources, sorted by path (the live
/// scan's input).
fn atlas_member_sources() -> Vec<(String, String)> {
    let dir = PathBuf::from(format!("{}/tests/atlas", env!("CARGO_MANIFEST_DIR")));
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("the atlas member dir is readable")
        .map(|entry| entry.expect("a dir entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let name = path
                .file_name()
                .expect("the member has a file name")
                .to_string_lossy()
                .into_owned();
            let source = std::fs::read_to_string(&path).expect("the member is readable");
            (name, source)
        })
        .collect()
}

/// T7 — the structural law over the live tree (dispatch plan §2.6):
/// the settle-hook table and the `fn capture_*` definitions under
/// `tests/atlas/` biject. With zero captures (the chunk-1 state) this
/// passes vacuously on the live side; the fixture pin below keeps the
/// guard non-vacuous as a mechanism.
#[test]
fn the_settle_hook_table_bijects_with_the_atlas_captures() {
    let sources = atlas_member_sources();
    assert!(
        !sources.is_empty(),
        "the atlas member dir yields scanned sources"
    );
    settle_guard(SETTLE_HOOKS, &sources)
        .expect("the settle-hook table bijects with the capture fns");
}

/// T7 side 3 — the extractor/guard's own pin: the synthetic module
/// text exercises every typed violation and the extraction rules, so
/// the guard cannot rot into a no-op while the corpus is
/// capture-empty. The synthetic capture definitions are assembled at
/// runtime — this file's own text must never contain a line-initial
/// capture definition in any spelling the extractor reads (`fn
/// capture_`, `pub fn capture_`, `pub(...) fn capture_`), because the
/// live scan above reads this very file and would phantom-match it.
#[test]
fn the_settle_guard_pins_the_synthetic_module() {
    let definition = ["fn ", "capture", "_alpha("].concat();
    let crate_definition = ["pub(crate) fn ", "capture", "_crate_vis("].concat();
    let super_definition = ["pub(super) fn ", "capture", "_super_vis("].concat();
    let source = format!(
        "noise line\n{definition} {{}}\n// fn capture_commented() {{}}\n\
         \"fn capture_in_string() {{}}\"\nfn minted_capture_date() {{}}\npub fn capture_late(exported: bool) {{}}\n\
         {crate_definition} {{}}\n{super_definition} {{}}\n"
    );
    let sources = vec![("synthetic.rs".to_owned(), source)];
    let names = defined_fn_names(&sources[0].1);
    assert!(
        names.contains(&"capture_alpha".to_owned()),
        "a line-initial fn definition is extracted"
    );
    assert!(
        names.contains(&"capture_late".to_owned()),
        "a pub fn definition is extracted"
    );
    assert!(
        names.contains(&"capture_crate_vis".to_owned()),
        "a pub(crate) fn definition is extracted"
    );
    assert!(
        names.contains(&"capture_super_vis".to_owned()),
        "a pub(super) fn definition is extracted"
    );
    assert!(
        !names.iter().any(|name| name.contains("commented")),
        "a commented mention is not a definition"
    );
    assert!(
        !names.iter().any(|name| name.contains("in_string")),
        "a string-literal mention is not a definition"
    );
    assert!(
        names.contains(&"minted_capture_date".to_owned()),
        "a substring-named helper is extracted"
    );

    // Side 2's red: a capture without an entry is the typed failure.
    let empty_table: &[(&str, SettleHook)] = &[];
    assert!(matches!(
        settle_guard(empty_table, &sources),
        Err(SettleGuardError::CaptureWithoutEntry { ref name }) if name == "capture_alpha"
    ));

    // Side 1's red: an entry naming no live fn.
    let dangling: &[(&str, SettleHook)] = &[("capture_ghost", SettleHook::Trivial)];
    assert!(matches!(
        settle_guard(dangling, &sources),
        Err(SettleGuardError::EntryWithoutCapture { ref key }) if key == "capture_ghost"
    ));

    // A repeated key is its own typed failure.
    let duplicated: &[(&str, SettleHook)] = &[
        ("capture_alpha", SettleHook::Trivial),
        ("capture_alpha", SettleHook::TodayFacts),
    ];
    assert!(matches!(
        settle_guard(duplicated, &sources),
        Err(SettleGuardError::DuplicateEntry { ref key }) if key == "capture_alpha"
    ));

    // The bijective green: entries exactly naming the captures. The
    // substring-named helper needs NO entry — the reserved-prefix law
    // is starts_with, never contains.
    let bijective: &[(&str, SettleHook)] = &[
        ("capture_alpha", SettleHook::Trivial),
        ("capture_late", SettleHook::TodayFacts),
        ("capture_crate_vis", SettleHook::Trivial),
        ("capture_super_vis", SettleHook::TodayFacts),
    ];
    assert!(
        settle_guard(bijective, &sources).is_ok(),
        "the bijective synthetic module passes (minted_capture_date \
         needs no entry)"
    );
}

/// The today settle loop's single-home census (#1873): the settle pair
/// is defined exactly once across the scanned test tree and that home
/// is the shared `tests/support/settle.rs` — the per-binary verbatim
/// duplication (the chunk plan D-5 cost) is retired, structurally
/// pinned. The extractor is mention-proof (only line-initial `fn`
/// definitions extract), so doc mentions in the scanned members
/// cannot false-fail the census.
#[test]
fn the_today_settle_loop_has_one_home() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let support_dir = PathBuf::from(format!("{manifest}/tests/support"));
    let mut scanned: Vec<(String, String)> = std::fs::read_dir(&support_dir)
        .expect("the support member dir is readable")
        .map(|entry| entry.expect("a dir entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| {
            let name = path
                .file_name()
                .expect("the member has a file name")
                .to_string_lossy()
                .into_owned();
            let source = std::fs::read_to_string(&path).expect("the member is readable");
            (name, source)
        })
        .collect();
    for member in [
        "tests/journeys/golden_visuals.rs",
        "tests/atlas/settle_hooks.rs",
    ] {
        let source = std::fs::read_to_string(PathBuf::from(format!("{manifest}/{member}")))
            .expect("the settle-census member is readable");
        scanned.push((member.to_owned(), source));
    }
    for law_fn in ["settle_today_facts", "today_clip_facts"] {
        let homes: Vec<&str> = scanned
            .iter()
            .filter(|(_, source)| defined_fn_names(source).iter().any(|name| name == law_fn))
            .map(|(name, _)| name.as_str())
            .collect();
        assert!(
            homes == ["settle.rs"],
            "the settle loop's single home is tests/support/; \
             fn {law_fn} is defined in {homes:?}"
        );
    }
}

/// T8 — the #2171 regen guard's pure fixture pin: the single-job
/// contract refuses every spelling but the named single job. The env
/// values are parameters, so this test writes no env, no corpus, and
/// boots no Slint runtime (the settle-guard's pure-half/live-half
/// split: the wiring in `run_capture_job` is the small live half any
/// review sees).
#[test]
fn the_regen_job_contract_refuses_every_spelling_but_the_named_single_job() {
    const JOB: &str = "the_named_single_capture_job";
    let other = "the_other_capture_job";

    // Unnamed: a regen run must name its one capture job.
    assert!(matches!(
        regen_job_contract(JOB, None, None),
        Err(RegenRefusal::Unnamed)
    ));

    // Mismatch: the request names another job than this one.
    assert!(matches!(
        regen_job_contract(JOB, Some(other), None),
        Err(RegenRefusal::Mismatch { ref requested, .. }) if requested == other
    ));

    // The green path: the named single job with no cross-check input
    // (plain `cargo test` carries no running-test name).
    assert!(
        regen_job_contract(JOB, Some(JOB), None).is_ok(),
        "the named single job is the one green spelling"
    );

    // The cross-check's green paths: the running name agrees — bare,
    // and module-qualified (nextest's per-process NEXTEST_TEST_NAME
    // carries the module path, measured on 0.9.148; the leaf segment
    // is the registered job).
    assert!(regen_job_contract(JOB, Some(JOB), Some(JOB)).is_ok());
    assert!(
        regen_job_contract(
            JOB,
            Some(JOB),
            Some("primary::the_named_single_capture_job")
        )
        .is_ok()
    );

    // RunningMismatch: nextest runs another test — the copy-pasted
    // call-site literal under nextest is caught, bare or qualified.
    assert!(matches!(
        regen_job_contract(JOB, Some(JOB), Some("primary::the_other_capture_job")),
        Err(RegenRefusal::RunningMismatch { ref running, .. }) if running == "primary::the_other_capture_job"
    ));
    assert!(matches!(
        regen_job_contract(JOB, Some(JOB), Some(other)),
        Err(RegenRefusal::RunningMismatch { .. })
    ));
}

include!(concat!(env!("OUT_DIR"), "/atlas_winner_fixture.rs"));

/// The id-minting rule's rule-3 winner choice on a mounted fixture
/// (`docs/testing_strategy.org` §7, "The layout atlas sidecars and the
/// id-minting rule"): of two coincident named elements the geometry
/// collapse hands the rect to the FIRST walked element, and the second
/// rows nowhere. No committed artefact can show this — the rule-3
/// census above pins survivor uniqueness, and a collapsed loser
/// leaves no row anywhere — so the pin mounts a compiled probe
/// (`probes/atlas_winner_fixture.slint`: two named sibling Rectangles
/// declared first-winner/second-loser at one exact rect) through the
/// catalogue cell's head shape. The compiled-probe route is forced:
/// only build.rs's probe codegen emits the element debug info the
/// qualified-id reads require (the T2 fact above) — the inline
/// `slint::slint!` route mints no ids and the winner question would
/// be unanswerable. Walk order for flat siblings is declaration order
/// (the backend traversal's `BackToFront` pass), so "first walked"
/// means "first declared" on this fixture. This test is the bite
/// target: flipping `dedupe_instances` to last-wins re-reddens it
/// and nothing else in the workspace.
#[test]
fn the_geometry_collapse_hands_a_coincident_rect_to_the_first_walked_element() {
    use slint::ComponentHandle as _;

    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        |_driver: &mut SlintDriver| {
            let fixture = AtlasWinnerFixture::new().expect("the winner fixture instantiates");
            fixture.show().expect("show on the testing platform");
            // The trivial settle, two passes: the resize handler and
            // the tree instantiation land on their own clock ticks
            // (the catalogue cell's head shape).
            support::driver::advance_probe_clock(0);
            support::driver::advance_probe_clock(0);

            let rows = support::atlas_dump::dump_sorted(&fixture);
            let fixture_rect = [
                30.0f32.to_bits(),
                40.0f32.to_bits(),
                80.0f32.to_bits(),
                60.0f32.to_bits(),
            ];
            let winners: Vec<_> = rows
                .iter()
                .filter(|row| {
                    [
                        row.rect.x.to_bits(),
                        row.rect.y.to_bits(),
                        row.rect.w.to_bits(),
                        row.rect.h.to_bits(),
                    ] == fixture_rect
                })
                .collect();
            assert_eq!(
                winners.len(),
                1,
                "the collapse leaves exactly one row at the fixture rect"
            );
            assert_eq!(
                winners[0].id, "AtlasWinnerFixture::first-winner",
                "the first walked element wins the collapsed rect"
            );
            assert!(
                rows.iter()
                    .all(|row| row.id != "AtlasWinnerFixture::second-loser"),
                "the second walked element rows nowhere after the collapse"
            );
        },
    );
}
