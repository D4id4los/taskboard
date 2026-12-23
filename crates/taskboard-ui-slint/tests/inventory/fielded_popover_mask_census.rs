// SPDX-License-Identifier: AGPL-3.0-only

//! The fielded-popover mask census (the #2154 type rule's mechanical
//! guard, plan §16.2): the operator's ruling — every fielded popover
//! takes the keyboard over while it is open (no key reaches the
//! surface underneath; only the popover's own keys work) — is a TYPE
//! rule: a fielded popover found or added later inherits the posture
//! with no new ruling. This census is the net that makes "found or
//! added later" mechanical, in the house's source-scan census style
//! (`seam_inventory`'s structural manifest assertion; the #2082
//! lesson: a scanner that cannot fail pins nothing — both sides here
//! are two-sided, the bites live in the commit body).
//!
//! Side A scans `shell.rs`'s `KeymapShell` arming flags (the facts
//! that feed `keyscope::scope_stack`'s boolean arms) and classifies
//! every flag; every masked row asserts the compiled truth — the
//! flag's context sits in EVERY preset's masks list and
//! `scope_stack` over the armed flag heads the chain with it.
//!
//! Side B scans `app-window.slint`'s window-level overlay hosts (the
//! `AnchoredOverlayHost` / `ModalDialogHost` mounts inside the
//! key-root) and classifies every one; every FIELDED row asserts its
//! arming fact is a Side-A masked flag or a declared flow head (the
//! head token `surfaces.rs`'s `FlowTag::scope_head` carries). A
//! fielded host with NO arming fact — the leak net — REDs (this is
//! the row that would have caught the capture dialog and the
//! due/scheduled editors, #2157/#2158 — the capture dialog flipped
//! with #2157's mask; the editors' declared-empty head carries their
//! filed issue until that chunk lands).
//!
//! Side A2 scans the WRITE half: `adapter/sync.rs`'s
//! `sync_view_context` funnel is the production path that pushes
//! every `KeymapShell` mirror bit, so the set of `self.shell.<field>
//! =` writes inside that one function's body span must equal
//! `SYNC_MIRROR_WRITES` exactly — a removed pull is the phantom-mask
//! bite (the bit stops following its source), a pull added without a
//! row is the unclassified-mirror bite, a stale row is the
//! moved-write bite. The behavioral half for the gap pulls drives the
//! same funnel from the adapter's own test module
//! (`src/adapter/tests.rs`, #2251); this net keeps the family total.
//!
//! Structural scanning only (no platform init) — `source_scan`'s
//! blanked-source matcher, so comments and string literals never
//! vote.

use crate::overlay_host_stacking_inventory::key_root_span;
use crate::source_scan::Blanked;
use std::path::PathBuf;
use taskboard_ui_slint::actions::ContextId;
use taskboard_ui_slint::keymap::Preset;
use taskboard_ui_slint::keyscope::{self, ScopeInputs};
use taskboard_ui_slint::shell::KeymapShell;
use taskboard_ui_slint::view_state::Flow;

fn blanked(relative: &str) -> Blanked {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(relative)
        .to_string_lossy()
        .into_owned();
    let src = std::fs::read_to_string(path).expect("the source reads");
    Blanked::blank(&src)
}

/// One Side-A row: the arming flag's classification.
struct FlagRow {
    flag: &'static str,
    context: ContextId,
}

/// The masked flags (the fielded-popover type rule's members and the
/// masked modal family beside them). A flag found in `KeymapShell`
/// that this table does not classify REDs Side A (the added-flag
/// bite); a row classified here whose compiled truth breaks (the
/// masks list drops the context, the scope arm stops heading the
/// chain) REDs the mask assertion (the flipped-classification bite
/// flips the row's kind instead — same net).
const MASKED_FLAGS: &[FlagRow] = &[
    FlagRow {
        flag: "palette",
        context: ContextId::Palette,
    },
    FlagRow {
        flag: "focus_overlay",
        context: ContextId::FocusMode,
    },
    FlagRow {
        flag: "track_entries",
        context: ContextId::TrackEntries,
    },
    FlagRow {
        flag: "review_walk",
        context: ContextId::ReviewWalk,
    },
    FlagRow {
        flag: "export_dialog",
        context: ContextId::ExportDialog,
    },
    FlagRow {
        flag: "habit_history",
        context: ContextId::HabitHistory,
    },
    // The fielded-popover family (the type rule's members): the
    // quota (#1744), the timer setter (#2111), the habit pause
    // editor and the habit create form (#2150), the series pause
    // editor (#2154), and the due/scheduled date editors (#2158 —
    // the type rule's flow-backed member: the `date_editor` mirror
    // of the `Flow::EditDate` chain truth).
    FlagRow {
        flag: "habit_quota",
        context: ContextId::HabitQuota,
    },
    FlagRow {
        flag: "timer_setter",
        context: ContextId::TimerSetter,
    },
    FlagRow {
        flag: "habit_pause",
        context: ContextId::HabitPause,
    },
    FlagRow {
        flag: "habit_create",
        context: ContextId::HabitCreate,
    },
    FlagRow {
        flag: "series_pause",
        context: ContextId::SeriesPause,
    },
    // The capture dialog (#2157, the type rule's fourth member): the
    // flow-backed member — the fallback boolean mirrors the chain
    // truth (`chain_has_flow`), the declared head is the mask.
    FlagRow {
        flag: "capture_dialog",
        context: ContextId::CaptureDialog,
    },
    FlagRow {
        flag: "date_editor",
        context: ContextId::DateEditor,
    },
    // The full habit editor (#1780): the TaskDetail-root variant's
    // modal context — fielded, masked.
    FlagRow {
        flag: "habit_editor",
        context: ContextId::HabitEditor,
    },
    FlagRow {
        flag: "undo_picker",
        context: ContextId::UndoPicker,
    },
    FlagRow {
        flag: "cascade_confirm",
        context: ContextId::CascadeConfirm,
    },
];

/// The `KeymapShell` flags that are NOT popover arming facts (the
/// row-state mirrors and the picker-grid phase): classified so the
/// added-flag net stays total. A flag listed here that grew into a
/// popover's arming fact must MOVE to `MASKED_FLAGS` (the census
/// does not — cannot — read intent; the author classifies).
const NOT_A_POPOVER_FLAGS: &[&str] = &[
    // The notification surface's arming fact: the surface is not a
    // popover and arms NO mask (its chain keeps its tails — the
    // notification lane is read-only grammar over the running view).
    "notification_surface",
    "focused_task_done",
    "focused_task_tracker",
    "focused_task_scheduled",
    "focused_task_tracking",
    "focused_task_effort",
    "date_picker_grid",
];

fn keymap_shell_bools(src: &Blanked) -> Vec<String> {
    let struct_at = src
        .text
        .find("pub struct KeymapShell")
        .expect("KeymapShell exists in shell.rs");
    let open = src.text[struct_at..]
        .find('{')
        .map(|off| struct_at + off)
        .expect("the KeymapShell body opens");
    let body = src.body(open).expect("the KeymapShell body is balanced");
    let mut flags = Vec::new();
    for line in src.text[body.start..body.end].lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("pub ")
            && let Some((name, ty)) = rest.split_once(':')
            && ty.trim().trim_end_matches(',') == "bool"
        {
            flags.push(name.trim().to_string());
        }
    }
    flags.sort();
    flags
}

/// Side A — the arming flags' census: the found set equals the
/// classification, and every masked row's compiled truth holds (the
/// context masks in every preset; `scope_stack` over the armed flag
/// heads the chain with it).
#[test]
fn fielded_popover_census_side_a_classifies_every_arming_flag() {
    let shell_src = blanked("src/shell.rs");
    let found = keymap_shell_bools(&shell_src);
    assert!(
        !found.is_empty(),
        "the KeymapShell bool scan found the arming flags"
    );

    // The found set equals the classified set (bijection, both
    // directions — an added flag REDs here until classified; a
    // deleted flag's stale row REDs here too).
    let mut classified: Vec<String> = MASKED_FLAGS
        .iter()
        .map(|row| row.flag.to_string())
        .chain(
            NOT_A_POPOVER_FLAGS
                .iter()
                .map(std::string::ToString::to_string),
        )
        .collect();
    classified.sort();
    assert_eq!(
        found, classified,
        "every KeymapShell arming flag is classified exactly once \
         (an unclassified flag is an unruled popover — the #2154 \
         type rule's net)"
    );

    // The compiled truth per masked row: the context sits in every
    // preset's masks list, and `scope_stack` over the armed flag
    // heads the chain with it (the zero-row head's whole contract).
    for preset in [Preset::Standard, Preset::Emacs, Preset::Vi] {
        let masks = preset.masks();
        for row in MASKED_FLAGS {
            assert!(
                masks.contains(&row.context),
                "{preset:?}'s masks list carries {} (the arming head is \
                 a total mask — the fielded-popover type rule)",
                row.context.name()
            );
        }
    }
    for row in MASKED_FLAGS {
        let mut shell = shell_with(row.flag);
        shell.view = Some(ContextId::Today);
        let no_flow = Flow::None;
        let inputs = ScopeInputs {
            shell: &shell,
            picker_open: false,
            editor_focus: false,
            flow: &no_flow,
            chain: &[],
            stroke: None,
            at_key_doorway: false,
            preset: Preset::Standard,
        };
        let stack = keyscope::scope_stack(&inputs);
        assert_eq!(
            stack.first(),
            Some(&row.context),
            "scope_stack over the armed {} flag heads the chain with \
             its mask context (the arming head leads)",
            row.flag
        );
    }

    // The reverse truth (the flipped-classification bite's teeth):
    // any flag whose `scope_stack` arms a MASKING head must be
    // classified masked — a popover's arming fact classified
    // NotAPopover REDs here (the #2154 type rule: the posture is
    // ruled, the census only reads whether the head masks).
    for flag in &found {
        let mut shell = shell_with(flag);
        shell.view = Some(ContextId::Today);
        let no_flow = Flow::None;
        let inputs = ScopeInputs {
            shell: &shell,
            picker_open: false,
            editor_focus: false,
            flow: &no_flow,
            chain: &[],
            stroke: None,
            at_key_doorway: false,
            preset: Preset::Standard,
        };
        let stack = keyscope::scope_stack(&inputs);
        if let Some(head) = stack.first() {
            let masks_all = [Preset::Standard, Preset::Emacs, Preset::Vi]
                .iter()
                .all(|preset| preset.masks().contains(head));
            let classified_masked = MASKED_FLAGS.iter().any(|row| row.flag == flag.as_str());
            if masks_all && head != &ContextId::Menu {
                assert!(
                    classified_masked,
                    "the flag {flag} arms the masking head {} — it is \
                     classified masked (a popover's arming fact is \
                     never a NotAPopover row — the #2154 type rule)",
                    head.name()
                );
            }
        }
    }
}

/// The per-flag `KeymapShell` construction (the census's one match
/// over the family; a new flag joins the match alongside its
/// `MASKED_FLAGS`/`NOT_A_POPOVER_FLAGS` row).
fn shell_with(flag: &str) -> KeymapShell {
    let mut shell = KeymapShell::default();
    match flag {
        "palette" => shell.palette = true,
        "focus_overlay" => shell.focus_overlay = true,
        "track_entries" => shell.track_entries = true,
        "review_walk" => shell.review_walk = true,
        "notification_surface" => shell.notification_surface = true,
        "export_dialog" => shell.export_dialog = true,
        "habit_history" => shell.habit_history = true,
        "habit_quota" => shell.habit_quota = true,
        "timer_setter" => shell.timer_setter = true,
        "habit_pause" => shell.habit_pause = true,
        "habit_create" => shell.habit_create = true,
        "series_pause" => shell.series_pause = true,
        "capture_dialog" => shell.capture_dialog = true,
        "date_editor" => shell.date_editor = true,
        "habit_editor" => shell.habit_editor = true,
        "undo_picker" => shell.undo_picker = true,
        "cascade_confirm" => shell.cascade_confirm = true,
        "focused_task_done" => shell.focused_task_done = true,
        "focused_task_tracker" => shell.focused_task_tracker = true,
        "focused_task_scheduled" => shell.focused_task_scheduled = true,
        "focused_task_tracking" => shell.focused_task_tracking = true,
        "focused_task_effort" => shell.focused_task_effort = true,
        "date_picker_grid" => shell.date_picker_grid = true,
        other => unreachable!("unclassified flag reached the truth half: {other}"),
    }
    shell
}

/// One Side-B row: the window-level host mount's key (the mount's
/// own guard fragment or element name, extracted from the blanked
/// source) and its classification. `Fielded` rows name the arming
/// fact: the Side-A flag (`Arming::Flag`) or the declared flow tag
/// (`Arming::Head` — `FlowTag::scope_head`'s token; a declared-EMPTY
/// head is the #2158 shape, its filed issue carries — `Capture`'s
/// flipped with #2157's mask). A fielded row with neither — the leak
/// net — REDs.
struct HostRow {
    key: &'static str,
    fielded: bool,
}

/// The window-level host mounts (`app-window.slint`, inside the
/// key-root — the plan §16.1's enumeration, mechanical here). The
/// keys are the mounts' own distinguishing fragments (the element
/// name or the mount guard's condition); a mount whose key is absent
/// from this table REDs Side B (the deleted-capture-row bite).
const HOST_ROWS: &[HostRow] = &[
    // The due/scheduled date editors' host (#2158's mask): fielded,
    // armed by the DECLARED `Flow::EditDate` head (the `DateEditor`
    // total mask — the picker phases complete it with the
    // `DatePicker` grammar; the clean-close ladder rides the mask's
    // Escape rung).
    HostRow {
        key: "editor-overlay :=",
        fielded: true,
    },
    // The habit pause editor (#2150's mask): fielded, armed by the
    // Side-A flag.
    HostRow {
        key: "if (root.habits-pause-open)",
        fielded: true,
    },
    // The habit quota popover (#1744): NOT fielded (steppers,
    // phrase, save — listed for completeness), masked all the same.
    HostRow {
        key: "if (root.habits-quota-open)",
        fielded: false,
    },
    // The timer setter (#2111's mask): fielded, armed by the flag.
    HostRow {
        key: "if (root.timer-setter-open)",
        fielded: true,
    },
    // The track-entries overlay and its modal twin: fielded (the
    // entry form), masked.
    HostRow {
        key: "track-entries-host :=",
        fielded: true,
    },
    HostRow {
        key: "track-entries-modal-host :=",
        fielded: true,
    },
    // The labels overlays (the detail's and the board's): fielded
    // (the create-label field), masked by the declared
    // `Flow::Labels` head.
    HostRow {
        key: "if (root.current-view == View.task-detail)",
        fielded: true,
    },
    HostRow {
        key: "if (root.current-view == View.board)",
        fielded: true,
    },
    // The board colour strip: not fielded, masked by the declared
    // `Flow::BoardColorPick` head.
    HostRow {
        key: "if (root.board-color-strip-open)",
        fielded: false,
    },
    // The action menu: not fielded, masked by the menu head.
    HostRow {
        key: "if (KeyboardState.menu-open)",
        fielded: false,
    },
    // The undo picker: not fielded, masked by the flag.
    HostRow {
        key: "if (KeyboardState.undo-picker-open)",
        fielded: false,
    },
    // The capture dialog (#2157): fielded (the title field + the
    // target rows), armed by the DECLARED `Flow::Capture` head (the
    // #2154 type rule's fourth member — the mask + the raw-Tab walk
    // arm are that chunk's).
    HostRow {
        key: "capture-host :=",
        fielded: true,
    },
    // The recurrence-rule editor: fielded, masked by the declared
    // `Flow::EditRecur` head.
    HostRow {
        key: "if (root.recur-editor-open)",
        fielded: true,
    },
    // The export dialog: fielded, masked by the flag.
    HostRow {
        key: "if (root.export-dialog-mounted)",
        fielded: true,
    },
    // The search palette: fielded (the search field), masked by the
    // declared `Flow::Palette` head.
    HostRow {
        key: "if (root.palette-open)",
        fielded: true,
    },
    // The habit history dialog: not fielded, masked by the flag.
    HostRow {
        key: "if (root.habit-history-open)",
        fielded: false,
    },
    // The review walk and its abort confirm: not fielded, masked by
    // the declared `Flow::ReviewWalk` head.
    HostRow {
        key: "if (root.walk-model.open)",
        fielded: false,
    },
    HostRow {
        key: "if (root.walk-model.open && root.walk-model.abort-confirm)",
        fielded: false,
    },
    // The focus overlay: not fielded, masked by the flag.
    HostRow {
        key: "if (root.focus-overlay-open)",
        fielded: false,
    },
    // The cascade confirm: not fielded, masked by the flag.
    HostRow {
        key: "if (SettingsFacts.cascade-open)",
        fielded: false,
    },
    // The dropdown flyout host: not fielded (rows/segments) — the
    // ladder-arms family, outside the type's universe.
    HostRow {
        key: "if (DropdownFacts.open && DropdownFacts.consumer != DropdownConsumer.capture-target)",
        fielded: false,
    },
];

/// The `ChildOverlayPanel` mounts' census row: the flyout-children
/// grammar (C-4(a)) — none fielded, each rides its parent host's
/// arming. The count pins the family (a new child panel joins its
/// parent host's row's story, never a new arming fact).
const CHILD_PANEL_MOUNTS: usize = 8;

/// The declared flow heads' fielded surfaces (the census's
/// `Arming::Head` rows): the tag must exist in `surfaces.rs`'s
/// `scope_head` enumeration (a deleted flow fails the census at
/// compile time via the enum; a retired declaration REDs this
/// scan), and its head context — when the declaration is non-empty —
/// sits in every preset's masks list. The declared-EMPTY pin is now
/// vacuous: `Capture` flipped with #2157's mask, and the `EditDate`
/// twin landed its own — #2158 — both rows read Masked above.
const HEAD_ROWS: &[(&str, FlowHead)] = &[
    ("Labels", FlowHead::Masked(ContextId::Labels)),
    ("RecurEditor", FlowHead::Masked(ContextId::RecurEditor)),
    (
        "BoardColorPick",
        FlowHead::Masked(ContextId::BoardColorPick),
    ),
    ("Palette", FlowHead::Masked(ContextId::Palette)),
    ("ReviewWalk", FlowHead::Masked(ContextId::ReviewWalk)),
    ("TrackEntries", FlowHead::Masked(ContextId::TrackEntries)),
    ("FocusMode", FlowHead::Masked(ContextId::FocusMode)),
    ("Capture", FlowHead::Masked(ContextId::CaptureDialog)),
    ("EditDate", FlowHead::Masked(ContextId::DateEditor)),
];

#[derive(Clone, Copy)]
enum FlowHead {
    Masked(ContextId),
    // Vacuous since both awaited members carry their masks (#2157's
    // `CaptureDialog`, #2158's `DateEditor`): the classification
    // vocabulary stays — a future declared-empty head re-arms this
    // arm (the row's classification IS the pin).
    #[allow(dead_code)]
    DeclaredEmpty,
}

/// Side B — the overlay-host mounts' census: the found set equals
/// the classification, and every fielded row's arming fact resolves
/// (a masked flag per Side A, or a declared flow head with its
/// masks-list truth).
#[test]
fn fielded_popover_census_side_b_classifies_every_overlay_host() {
    let window_src = blanked("ui/app-window.slint");

    // The mount scan: every window-level host instantiation inside
    // the key-root, keyed by its distinguishing fragment (the
    // element name, else the mount guard's condition). Named mounts
    // key on the name; guarded mounts key on the guard; a bare
    // mount keys on its enclosing unit's guard within eight lines.
    let span = key_root_span(&window_src);
    let lines: Vec<&str> = window_src.text[span.0..span.1].lines().collect();
    let mut found: Vec<(String, &'static str)> = Vec::new();
    let mut child_panels = 0usize;
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let kind = if trimmed.contains("AnchoredOverlayHost {") {
            "AnchoredOverlayHost"
        } else if trimmed.contains("ModalDialogHost {") {
            "ModalDialogHost"
        } else if trimmed.contains("ChildOverlayPanel {") {
            "ChildOverlayPanel"
        } else {
            continue;
        };
        if kind == "ChildOverlayPanel" {
            child_panels += 1;
            continue;
        }
        let mut key = String::new();
        if let Some(pos) = trimmed.find(":=") {
            key = trimmed[..pos].trim().to_string();
        } else if let Some(pos) = trimmed.find("if (") {
            let rest = &trimmed[pos..];
            key = rest.split("):").next().unwrap_or(rest).to_string() + ")";
        } else {
            // Bare mount: walk back for the enclosing guard or name.
            for prev in lines[..idx].iter().rev().take(8) {
                let prev_trimmed = prev.trim_start();
                if prev_trimmed.starts_with("if (") {
                    key = prev_trimmed
                        .split("):")
                        .next()
                        .unwrap_or(prev_trimmed)
                        .to_string()
                        + ")";
                    break;
                }
            }
        }
        assert!(
            !key.is_empty(),
            "the host mount at {kind} carries a keyable name or guard"
        );
        found.push((key, kind));
    }

    // The bijection: every found key is classified, every
    // classified key is found (the deleted-capture-row bite REDs on
    // the found-unclassified half).
    let classified: Vec<&str> = HOST_ROWS.iter().map(|row| row.key).collect();
    for (key, kind) in &found {
        let hit = classified
            .iter()
            .any(|row_key| key.contains(row_key) || row_key.contains(key.as_str()));
        assert!(
            hit,
            "the {kind} mount keyed {key:?} is classified (an \
             unclassified overlay host cannot ship — the #2154 type \
             rule's fielded-popover net)"
        );
    }
    for row_key in &classified {
        let hit = found
            .iter()
            .any(|(key, _)| key.contains(row_key) || row_key.contains(key.as_str()));
        assert!(
            hit,
            "the classified host row {row_key:?} mounts (a stale row \
             misstates the mount census)"
        );
    }
    assert_eq!(
        child_panels, CHILD_PANEL_MOUNTS,
        "the ChildOverlayPanel flyout-children family's count (none \
         fielded — each rides its parent host's arming)"
    );
}

/// Side B's truth half: every FIELDED row's arming fact resolves (a
/// masked flag per Side A, or a declared flow head with its
/// masks-list truth). The leak net's positive face — the scan that
/// fails when a fielded host's arming fact is missing entirely —
/// lives in the bijection above.
#[test]
fn fielded_popover_census_side_b_verifies_every_fielded_hosts_arming() {
    let window_src = blanked("ui/app-window.slint");
    let span = key_root_span(&window_src);
    let lines: Vec<&str> = window_src.text[span.0..span.1].lines().collect();
    let mut found: Vec<(String, &'static str)> = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let kind = if trimmed.contains("AnchoredOverlayHost {") {
            "AnchoredOverlayHost"
        } else if trimmed.contains("ModalDialogHost {") {
            "ModalDialogHost"
        } else {
            continue;
        };
        let mut key = String::new();
        if let Some(pos) = trimmed.find(":=") {
            key = trimmed[..pos].trim().to_string();
        } else if let Some(pos) = trimmed.find("if (") {
            let rest = &trimmed[pos..];
            key = rest.split("):").next().unwrap_or(rest).to_string() + ")";
        } else {
            for prev in lines[..idx].iter().rev().take(8) {
                let prev_trimmed = prev.trim_start();
                if prev_trimmed.starts_with("if (") {
                    key = prev_trimmed
                        .split("):")
                        .next()
                        .unwrap_or(prev_trimmed)
                        .to_string()
                        + ")";
                    break;
                }
            }
        }
        found.push((key, kind));
    }
    let child_panels = lines
        .iter()
        .filter(|l| l.contains("ChildOverlayPanel {"))
        .count();
    assert_eq!(child_panels, CHILD_PANEL_MOUNTS, "the child family");

    // The fielded rows' arming truth: the Side-A flag masked, or the
    // declared flow head's masks-list truth.
    for (key, fielded) in found.iter().map(|(key, _)| {
        (key, {
            HOST_ROWS
                .iter()
                .find(|row| key.contains(row.key) || row.key.contains(key.as_str()))
                .map(|row| row.fielded)
                .expect("the host row is classified")
        })
    }) {
        if !fielded {
            continue;
        }
        let arming = arming_of(key);
        match arming {
            Arming::Flag(flag) => {
                let row = MASKED_FLAGS
                    .iter()
                    .find(|row| row.flag == flag)
                    .unwrap_or_else(|| {
                        panic!(
                            "the fielded host {key:?}'s flag {flag} is \
                             a Side-A masked row"
                        )
                    });
                for preset in [Preset::Standard, Preset::Emacs, Preset::Vi] {
                    assert!(
                        preset.masks().contains(&row.context),
                        "{preset:?}'s masks list carries {} (the fielded \
                         host {key:?}'s arming flag masks — the #2154 \
                         type rule)",
                        row.context.name()
                    );
                }
            }
            Arming::Head(tag) => {
                let surfaces = blanked("src/surfaces.rs");
                assert!(
                    surfaces.text.contains(tag),
                    "surfaces.rs declares the {tag} flow head (the \
                     fielded host {key:?}'s arming fact)"
                );
                let (_, head) = HEAD_ROWS
                    .iter()
                    .find(|(name, _)| name == &tag)
                    .unwrap_or_else(|| panic!("the {tag} head is classified in HEAD_ROWS"));
                if let FlowHead::Masked(context) = head {
                    for preset in [Preset::Standard, Preset::Emacs, Preset::Vi] {
                        assert!(
                            preset.masks().contains(context),
                            "{preset:?}'s masks list carries {} (the \
                             {tag} head masks its fielded host)",
                            context.name()
                        );
                    }
                }
                // DeclaredEmpty: the type rule's declared-empty
                // members' pin — vacuous today (`Capture` flipped
                // with #2157's mask; the `EditDate` twin landed its
                // mask — #2158 — and reads Masked); the row's
                // classification IS the pin.
            }
        }
    }
}

enum Arming<'a> {
    Flag(&'a str),
    Head(&'a str),
}

/// The fielded rows' arming facts (the table's second half — the
/// census's one match over the family).
fn arming_of(key: &str) -> Arming<'static> {
    if key.contains("editor-overlay") || key.contains("View.task-detail") {
        // The due/scheduled editors and the labels detail overlay.
        // The labels overlay's guard rides the view guard, the
        // editors' the overlay name — disambiguated by the labels'
        // own mount line ordering the census cannot see; both are
        // classified: the labels detail overlay arms by the
        // declared `Flow::Labels` head, the editors by the declared
        // `Flow::EditDate` head.
        if key.contains("View.task-detail") {
            Arming::Head("Labels")
        } else {
            Arming::Head("EditDate")
        }
    } else if key.contains("habits-pause-open") {
        Arming::Flag("habit_pause")
    } else if key.contains("timer-setter-open") {
        Arming::Flag("timer_setter")
    } else if key.contains("track-entries") {
        Arming::Flag("track_entries")
    } else if key.contains("View.board") {
        Arming::Head("Labels")
    } else if key.contains("capture-host") {
        Arming::Head("Capture")
    } else if key.contains("recur-editor-open") {
        Arming::Head("RecurEditor")
    } else if key.contains("export-dialog-mounted") {
        Arming::Flag("export_dialog")
    } else if key.contains("palette-open") {
        Arming::Head("Palette")
    } else {
        unreachable!("unclassified fielded host reached the truth half: {key}")
    }
}

/// One Side-A2 row: a `sync_view_context` mirror write's field name.
/// The exact sorted rows of the funnel's 23 pulls (the #2251 plan's
/// measured inventory — copied, never re-derived); a rename of the
/// pulled field moves its row in the same commit that renames the
/// write.
const SYNC_MIRROR_WRITES: &[&str] = &[
    "capture_dialog",
    "cascade_confirm",
    "date_editor",
    "export_dialog",
    "focus_overlay",
    "focused_stack",
    "focused_task",
    "focused_task_done",
    "focused_task_effort",
    "focused_task_scheduled",
    "focused_task_tracker",
    "habit_create",
    "habit_editor",
    "habit_history",
    "habit_pause",
    "habit_quota",
    "notification_surface",
    "palette",
    "review_walk",
    "series_pause",
    "timer_setter",
    "track_entries",
    "view",
];

/// The funnel body's found `self.shell.<field> =` writes, span-bounded
/// to `sync_view_context` (the disarm seam's own
/// `self.shell.habit_quota = false` write lives outside the span and
/// never votes) on the blanked source (comments never vote). A write
/// line is one whose first line names the field before a spaced
/// single `=`; a `==` comparison never carries one, so the
/// `habit_editor` row (a comparison in its assigned expression) still
/// matches exactly once.
fn sync_view_context_shell_writes(src: &Blanked) -> Vec<String> {
    let fn_at = src
        .text
        .find("fn sync_view_context")
        .expect("sync_view_context exists in adapter/sync.rs");
    let open = src.text[fn_at..]
        .find('{')
        .map(|off| fn_at + off)
        .expect("the sync_view_context body opens");
    let body = src
        .body(open)
        .expect("the sync_view_context body is balanced");
    let mut found = Vec::new();
    for line in src.text[body.start..body.end].lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("self.shell.")
            && let Some((name, _assigned)) = rest.split_once(" = ")
        {
            found.push(name.trim().to_string());
        }
    }
    found.sort();
    found
}

/// Side A2 — the write half's census: the funnel's found write set
/// equals `SYNC_MIRROR_WRITES` (bijection, both directions — the
/// removal oracle for every pull, including the members whose
/// behavioral oracles live elsewhere).
#[test]
fn fielded_popover_census_side_a2_classifies_every_sync_view_context_write() {
    let sync_src = blanked("src/adapter/sync.rs");
    let found = sync_view_context_shell_writes(&sync_src);
    assert!(
        !found.is_empty(),
        "the sync_view_context write scan found the mirror pulls"
    );
    let mut classified: Vec<String> = SYNC_MIRROR_WRITES
        .iter()
        .map(std::string::ToString::to_string)
        .collect();
    classified.sort();
    assert_eq!(
        found, classified,
        "every sync_view_context shell write is classified exactly once \
         (a removed pull leaves a phantom mask — a pull that stops \
         following its source is the #2251 gap; an unclassified write \
         is an unruled mirror)"
    );
}
