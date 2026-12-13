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

/// The goldens dir (the corpus tests' input).
fn goldens_dir() -> PathBuf {
    PathBuf::from(format!("{}/tests/goldens", env!("CARGO_MANIFEST_DIR")))
}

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

/// T6 (dispatch plan §4, the sidecar-absent tolerance): every
/// committed sidecar stem carries its PNG — the half-present pair is
/// the typed failure. PNGs without sidecars are the pre-chunk-2
/// corpus state: the count is logged, never asserted (the assertion
/// tightens in chunk 2 when cells land with sidecars by
/// construction).
#[test]
fn every_sidecar_bijects_with_the_golden_corpus() {
    let (pngs, sidecars) = committed_corpus_stems();
    support::atlas_dump::verify_sidecar_corpus(&pngs, &sidecars)
        .expect("every sidecar stem carries its PNG");
    let committed_pngs_without_sidecars = pngs.iter().filter(|png| !sidecars.contains(png)).count();
    // A log line, not an assertion — the corpus is pre-chunk-2.
    dbg!(committed_pngs_without_sidecars);
}

/// T6: every committed sidecar parses with typed fields and every
/// element row is well-formed — a non-empty role string, a finite
/// rect, opacity in the unit interval. Vacuously green while no
/// sidecars are committed (the chunk-1 state); chunk 2's cells give
/// it its real population.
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
/// definition has an entry, no entry repeats.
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
         \"fn capture_in_string() {{}}\"\npub fn capture_late(exported: bool) {{}}\n\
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

    // The bijective green: entries exactly naming the captures.
    let bijective: &[(&str, SettleHook)] = &[
        ("capture_alpha", SettleHook::Trivial),
        ("capture_late", SettleHook::TodayFacts),
        ("capture_crate_vis", SettleHook::Trivial),
        ("capture_super_vis", SettleHook::TodayFacts),
    ];
    assert!(
        settle_guard(bijective, &sources).is_ok(),
        "the bijective synthetic module passes"
    );
}
