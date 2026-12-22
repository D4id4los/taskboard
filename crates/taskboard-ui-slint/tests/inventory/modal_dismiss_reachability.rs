// SPDX-License-Identifier: AGPL-3.0-only

//! Modal-surface keymap context-head & raw-stroke dismiss reachability gate
//! (#1709; mechanisation candidate from OBS-14 / #1693).
//!
//! Enforces two invariants for every modal / overlay surface in the shell
//! across every shipped keymap preset (`Standard`, `Emacs`, `Vi`):
//!
//! 1. **Scope-head arming & preset dismiss binding** (keymap / `keyscope`
//!    layer, pure — no layout): opening the surface arms a context head
//!    distinct from the underlying view (or an explicit doorway intercept
//!    arm), and at least one raw stroke sequence in that visible scope
//!    resolves through [`KeymapResolver`] to one of the surface's dismiss
//!    actions in EVERY preset.
//! 2. **Raw-stroke dismissal through the mounted window** (harness layer,
//!    never calling `dispatch_action(<dismiss>)`): opening each modal
//!    surface on a real mounted [`taskboard_ui_slint::AppWindow`] under
//!    every preset and delivering raw keystrokes via [`Harness::stroke`]
//!    closes the surface with zero [`StateCommand`]s dispatched.
//!
//! Known violators are recorded in explicit, commented exemption ledgers
//! naming their tracking issues — never silently skipped. Both ledgers are
//! bidirectional: once a tracked violator is fixed, the gate fails loudly
//! (`StaleExemption`) so the exemption is removed and the surface joins the
//! enforced set.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use slint::ComponentHandle as _;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::actions::{ActionId, ContextId};
use taskboard_ui_slint::keymap::stroke::{self, Stroke};
use taskboard_ui_slint::keymap::{Keymap, Preset};
use taskboard_ui_slint::keyscope::{self, ScopeInputs, scope_stack};
use taskboard_ui_slint::resolver::{KeymapResolver, Resolution};
use taskboard_ui_slint::router::Mode;
use taskboard_ui_slint::shell::{KeymapShell, MenuState};
use taskboard_ui_slint::surfaces::FlowTag;
use taskboard_ui_slint::view_state::Flow;
use taskboard_ui_slint::{KeyboardState, UiSettings};

use crate::habit_surface_journeys::state_habit;
use crate::journeys_support::seed_daily_recur;
use crate::support;
use crate::support::driver::{DriverOptions, JourneyDriver as _, SlintDriver};
use crate::support::fixture;
use crate::support::harness::Harness;
use crate::walk_planner_support as planner_support;

const ALL_PRESETS: [Preset; 3] = [Preset::Standard, Preset::Emacs, Preset::Vi];

fn parse(spelling: &str) -> Stroke {
    stroke::parse(spelling).unwrap_or_else(|e| panic!("{spelling:?} parses as stroke: {e}"))
}

// ---------------------------------------------------------------------------
// 1. Exhaustive FlowTag classification (compile-time coverage guard)
// ---------------------------------------------------------------------------

/// Classification of every [`FlowTag`] variant with respect to modal overlay
/// reachability. Adding a new `FlowTag` variant fails to compile here until
/// classified, preventing a new modal overlay from silently escaping the gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FlowSurfaceClass {
    /// Masking modal flow: declares a non-empty `FlowTag::scope_head()` whose
    /// head context masks underlying view bindings.
    MaskingModal,
    /// Non-masking overlay flow mounted on `ModalDialogHost` or
    /// `AnchoredOverlayHost` (`scope_head()` is empty; dismissal rides
    /// `ViInsert` or foreign-flow settle).
    // Vacuous since both awaited fielded-popover members carry their
    // masks (#2157's `CaptureDialog`, #2158's `DateEditor`): the
    // classification vocabulary stays — a future non-masking overlay
    // flow re-arms this arm.
    #[allow(dead_code)]
    NonMaskingOverlay,
    /// Inline text editor, move/drag mode, inline confirm strip, child picker
    /// riding a parent modal's mask, or `FlowTag::None`.
    NonModalOrInline,
}

const fn classify_flow_tag(tag: FlowTag) -> FlowSurfaceClass {
    match tag {
        FlowTag::Palette
        | FlowTag::FocusMode
        | FlowTag::TrackEntries
        | FlowTag::TrackEntryForm
        | FlowTag::ReviewWalk
        | FlowTag::ReviewPlanner
        | FlowTag::Labels
        | FlowTag::EditRecur
        | FlowTag::BoardColorPick
        // The capture dialog masks (#2157, the fielded-popover type
        // rule's fourth member): the declared head truncates the
        // chain while the dialog holds.
        // The date editors' declared head masks (#2158 — the
        // fielded-popover type rule's flow-backed member).
        | FlowTag::Capture
        | FlowTag::EditDate => FlowSurfaceClass::MaskingModal,

        FlowTag::None
        | FlowTag::Create
        | FlowTag::CreateStack
        | FlowTag::EditTitle
        | FlowTag::EditDescription
        | FlowTag::Move
        | FlowTag::CreateBoard
        | FlowTag::RenameStack
        | FlowTag::RenameBoard
        | FlowTag::MoveStack
        | FlowTag::DragMove
        | FlowTag::PlanPlace
        | FlowTag::EntryDatePicker
        | FlowTag::WalkFilePick
        | FlowTag::WalkDatePick
        | FlowTag::ConfirmDelete
        | FlowTag::BoardCeremony => FlowSurfaceClass::NonModalOrInline,
    }
}

const ALL_FLOW_TAGS: &[FlowTag] = &[
    FlowTag::None,
    FlowTag::Create,
    FlowTag::CreateStack,
    FlowTag::EditTitle,
    FlowTag::EditDate,
    FlowTag::EditRecur,
    FlowTag::EditDescription,
    FlowTag::Move,
    FlowTag::Palette,
    FlowTag::Capture,
    FlowTag::FocusMode,
    FlowTag::CreateBoard,
    FlowTag::RenameStack,
    FlowTag::RenameBoard,
    FlowTag::MoveStack,
    FlowTag::TrackEntries,
    FlowTag::TrackEntryForm,
    FlowTag::DragMove,
    FlowTag::PlanPlace,
    FlowTag::ReviewWalk,
    FlowTag::ReviewPlanner,
    FlowTag::EntryDatePicker,
    FlowTag::WalkFilePick,
    FlowTag::WalkDatePick,
    FlowTag::ConfirmDelete,
    FlowTag::Labels,
    FlowTag::BoardColorPick,
    FlowTag::BoardCeremony,
];

#[test]
fn inventory_flow_tag_classification_matches_scope_head() {
    for &tag in ALL_FLOW_TAGS {
        let head = tag.scope_head();
        match classify_flow_tag(tag) {
            FlowSurfaceClass::MaskingModal => {
                assert!(
                    !head.is_empty(),
                    "MaskingModal {tag:?} must declare a non-empty FlowTag::scope_head()"
                );
            }
            FlowSurfaceClass::NonMaskingOverlay | FlowSurfaceClass::NonModalOrInline => {
                assert!(
                    head.is_empty(),
                    "Non-masking {tag:?} declared a non-empty scope_head {head:?} — reclassify as MaskingModal"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 2. Modal surface census & explicit exemption ledgers
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ModalSurface {
    Menu,
    Palette,
    FocusMode,
    TrackEntries,
    TrackEntryForm,
    ReviewWalk,
    ReviewPlanner,
    Labels,
    ExportDialog,
    NotificationSurface,
    AlarmWindow,
    Capture,
    DueEditor,
    TimerSetter,
    BoardColorPick,
    UndoPicker,
    RecurEditor,
    HabitHistory,
    HabitQuota,
    HabitEditor,
    DescriptionEditor,
    CascadeConfirm,
}

const ALL_MODAL_SURFACES: &[ModalSurface] = &[
    ModalSurface::Menu,
    ModalSurface::Palette,
    ModalSurface::FocusMode,
    ModalSurface::TrackEntries,
    ModalSurface::TrackEntryForm,
    ModalSurface::ReviewWalk,
    ModalSurface::ReviewPlanner,
    ModalSurface::Labels,
    ModalSurface::ExportDialog,
    ModalSurface::NotificationSurface,
    ModalSurface::AlarmWindow,
    ModalSurface::Capture,
    ModalSurface::DueEditor,
    ModalSurface::TimerSetter,
    ModalSurface::BoardColorPick,
    ModalSurface::UndoPicker,
    ModalSurface::RecurEditor,
    ModalSurface::HabitHistory,
    ModalSurface::HabitQuota,
    ModalSurface::HabitEditor,
    ModalSurface::CascadeConfirm,
    // M3b-3c (#691): the armed description editor resting at
    // editor-Normal — the flow-mounted pattern (the scope reads the
    // flow + the editor focus + the preset, never a shell boolean).
    ModalSurface::DescriptionEditor,
];

/// An explicit, issue-tracked exemption for a known modal-reachability
/// violator. Never silently skipped: the bidirectional ledger check fails
/// with `StaleExemption` the moment the underlying bug is fixed.
#[derive(Debug, Clone, Copy)]
struct Exemption {
    surface: ModalSurface,
    issue: &'static str,
    reason: &'static str,
}

/// Surfaces known to violate the scope-head / preset-binding invariant today.
const SCOPE_EXEMPTIONS: &[Exemption] = &[];

/// Surfaces known to leave the overlay open on raw `Escape` in the live
/// mounted window today. Note `BoardColorPick` and `UndoPicker` are NOT listed
/// here — raw-stroke Escape dismissal is enforced across all three presets.
const HARNESS_EXEMPTIONS: &[Exemption] = &[];

/// Surfaces whose `Escape` dismissal passes in every preset (enforced above)
/// but whose Emacs `Ctrl+g` head binding currently fails to close the overlay.
const EMACS_CTRL_G_EXEMPTIONS: &[Exemption] = &[];

impl ModalSurface {
    /// Expected dismiss action(s) that a raw stroke in this surface's scope
    /// must resolve to.
    fn dismiss_actions(self) -> &'static [ActionId] {
        match self {
            Self::Menu
            | Self::Palette
            | Self::NotificationSurface
            | Self::AlarmWindow
            | Self::HabitHistory
            | Self::HabitQuota
            | Self::HabitEditor
            | Self::UndoPicker
            // The cascade confirm overlay (#700 chunk 2): the shared
            // modal-dismiss rung routes the cancel funnel.
            | Self::CascadeConfirm => &[ActionId::MenuDismiss],
            Self::FocusMode => &[ActionId::FocusModeToggle, ActionId::MenuDismiss],
            Self::TrackEntries | Self::TrackEntryForm => &[ActionId::TaskTrackEntryDismiss],
            Self::ReviewWalk | Self::ReviewPlanner => &[ActionId::ReviewWalkBack],
            Self::Labels => &[ActionId::LabelOverlayDismiss],
            Self::ExportDialog => &[ActionId::ExportDialogClose],
            // M3b-3c (#691): the editor-Normal mask's own dismiss rung
            // joins the ModeNormal family (the second Escape discards
            // through the ModeNormal funnel).
            Self::Capture | Self::DueEditor | Self::RecurEditor | Self::DescriptionEditor => {
                &[ActionId::ModeNormal]
            }
            Self::BoardColorPick => &[ActionId::TaskMoveCancel],
            // Presentation-only doorway-arm / host overlays (no ActionId).
            Self::TimerSetter => &[],
        }
    }

    /// Whether the Emacs preset binds `Ctrl+g` to dismiss this surface in its
    /// head context (tested in the live harness alongside raw `Escape`).
    const fn emacs_has_ctrl_g_dismiss(self) -> bool {
        matches!(
            self,
            Self::Menu
                | Self::Palette
                | Self::FocusMode
                | Self::TrackEntries
                | Self::TrackEntryForm
                | Self::ReviewWalk
                | Self::ReviewPlanner
                | Self::RecurEditor
                | Self::HabitHistory
                | Self::HabitQuota
                | Self::HabitEditor
                | Self::BoardColorPick
                | Self::UndoPicker
                | Self::CascadeConfirm
        )
    }

    /// Evaluates the surface's scope stack against a Board Normal-mode base.
    /// Returns `None` only for `TimerSetter`, which uses an explicit
    /// pre-resolver doorway intercept arm (`keyscope::timer_setter_dismisses`).
    #[allow(clippy::too_many_lines)] // one arm per modal surface, kept flat
    fn scope_stack_over_board(self) -> Option<Vec<ContextId>> {
        if self == Self::TimerSetter {
            return None;
        }
        if self == Self::AlarmWindow {
            return Some(vec![ContextId::AlarmWindow]);
        }

        let mut shell = KeymapShell {
            view: Some(ContextId::Board),
            mode: Mode::Normal,
            ..KeymapShell::default()
        };
        let chain: &[FlowTag] = match self {
            Self::Menu => {
                shell.menu = MenuState {
                    open: true,
                    ..MenuState::default()
                };
                &[]
            }
            Self::Palette => {
                shell.palette = true;
                &[FlowTag::Palette]
            }
            Self::FocusMode => {
                shell.focus_overlay = true;
                &[FlowTag::FocusMode]
            }
            Self::TrackEntries => {
                shell.track_entries = true;
                &[FlowTag::TrackEntries]
            }
            Self::TrackEntryForm => {
                shell.track_entries = true;
                &[FlowTag::TrackEntryForm, FlowTag::TrackEntries]
            }
            Self::ReviewWalk => {
                shell.review_walk = true;
                &[FlowTag::ReviewWalk]
            }
            Self::ReviewPlanner => {
                shell.review_walk = true;
                &[FlowTag::ReviewPlanner, FlowTag::ReviewWalk]
            }
            Self::Labels => &[FlowTag::Labels],
            Self::ExportDialog => {
                shell.export_dialog = true;
                &[]
            }
            Self::CascadeConfirm => {
                shell.cascade_confirm = true;
                &[]
            }
            Self::NotificationSurface => {
                shell.notification_surface = true;
                &[]
            }
            Self::Capture => {
                shell.mode = Mode::Insert;
                // #2157: the boolean fallback arm serves the same
                // head — the oracle exercises the fallback too (the
                // chain walk returns the declared head either way,
                // byte-equal).
                shell.capture_dialog = true;
                &[FlowTag::Capture]
            }
            Self::DueEditor => {
                shell.mode = Mode::Insert;
                shell.date_picker_grid = true;
                // #2158: the editor's mirror bit rides too — the
                // oracle exercises the boolean fallback's completed
                // head (byte-equal: the chain walk returns the same
                // completed head either way).
                shell.date_editor = true;
                &[FlowTag::EditDate]
            }
            Self::BoardColorPick => &[FlowTag::BoardColorPick],
            Self::UndoPicker => {
                shell.undo_picker = true;
                &[]
            }
            Self::RecurEditor => &[FlowTag::EditRecur],
            Self::HabitHistory => {
                shell.habit_history = true;
                &[]
            }
            Self::HabitQuota => {
                shell.habit_quota = true;
                &[]
            }
            // #1780: the editor's scope reads over the TASK DETAIL root
            // (the variant replaces it; the mask heads the ladder).
            Self::HabitEditor => {
                shell.habit_editor = true;
                shell.view = Some(ContextId::TaskDetail);
                &[]
            }
            // M3b-3c (#691): the armed editor's editor-Normal rest
            // state — the flow-mounted pattern: the mask arms from the
            // flow + the editor focus + the vi preset (the rest
            // predicate), never a shell boolean. The detail root is
            // the underlying view the mask replaces.
            Self::DescriptionEditor => {
                shell.view = Some(ContextId::TaskDetail);
                &[FlowTag::EditDescription]
            }
            Self::TimerSetter | Self::AlarmWindow => unreachable!("handled above"),
        };

        let no_flow = Flow::None;
        let edit_flow = Flow::EditDescription {
            subject: taskboard_ui_slint::view_state::EditSubject::Task(
                taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7()),
            ),
        };
        let (flow, editor_focus, preset) = match self {
            Self::DescriptionEditor => (&edit_flow, true, Preset::Vi),
            _ => (&no_flow, false, Preset::Standard),
        };
        Some(scope_stack(&ScopeInputs {
            shell: &shell,
            picker_open: false,
            editor_focus,
            flow,
            chain,
            stroke: Some(parse("Escape")),
            at_key_doorway: true,
            preset,
        }))
    }
}

// ---------------------------------------------------------------------------
// 3. Scope-head & preset keymap reachability oracle (pure, no platform init)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum ScopeViolation {
    /// Opening the surface did not change `scope_stack`'s head away from the
    /// underlying view (`ContextId::Board`).
    NoContextHeadArmed {
        surface: ModalSurface,
        head: Option<ContextId>,
    },
    /// In `preset`, no raw stroke sequence bound in the surface's visible
    /// scope stack resolves through `KeymapResolver` to one of the surface's
    /// dismiss actions.
    NoReachableDismissBinding {
        surface: ModalSurface,
        preset: Preset,
        visible_chain: Vec<ContextId>,
    },
}

fn check_scope_and_keymap(surface: ModalSurface) -> Vec<ScopeViolation> {
    let mut violations = Vec::new();

    if surface == ModalSurface::TimerSetter {
        if !keyscope::timer_setter_dismisses(true, parse("Escape")) {
            violations.push(ScopeViolation::NoContextHeadArmed {
                surface,
                head: None,
            });
        }
        return violations;
    }

    let stack = surface
        .scope_stack_over_board()
        .expect("all non-TimerSetter surfaces evaluate a scope stack");

    if stack.first().copied() == Some(ContextId::Board) || stack.is_empty() {
        violations.push(ScopeViolation::NoContextHeadArmed {
            surface,
            head: stack.first().copied(),
        });
    }

    let expected_dismiss = surface.dismiss_actions();
    for preset in ALL_PRESETS {
        let keymap = Keymap::from_preset(preset);
        let visible = keymap.visible_chain(&stack);
        let mut reachable = false;
        for &ctx in &visible {
            if let Some(bindings) = keymap.bindings_in(ctx) {
                for (seq, &action) in bindings {
                    if !expected_dismiss.contains(&action) {
                        continue;
                    }
                    let mut resolver = KeymapResolver::new();
                    let mut last = Resolution::Unhandled;
                    for &stroke in seq {
                        last = resolver.feed(stroke, &stack, &keymap);
                    }
                    if last == Resolution::Action(action) {
                        reachable = true;
                        break;
                    }
                }
            }
            if reachable {
                break;
            }
        }
        if !reachable {
            violations.push(ScopeViolation::NoReachableDismissBinding {
                surface,
                preset,
                visible_chain: visible,
            });
        }
    }

    violations
}

#[test]
fn inventory_modal_surfaces_arm_context_head_with_dismiss_binding() {
    let exempt: BTreeSet<ModalSurface> = SCOPE_EXEMPTIONS.iter().map(|e| e.surface).collect();
    assert_eq!(
        exempt.len(),
        SCOPE_EXEMPTIONS.len(),
        "SCOPE_EXEMPTIONS must not contain duplicate surfaces"
    );

    let mut unexpected = Vec::new();
    let mut stale = Vec::new();

    for &surface in ALL_MODAL_SURFACES {
        let violations = check_scope_and_keymap(surface);
        if exempt.contains(&surface) {
            if violations.is_empty() {
                let entry = SCOPE_EXEMPTIONS
                    .iter()
                    .find(|e| e.surface == surface)
                    .expect("exempt entry exists");
                stale.push((surface, entry.issue, entry.reason));
            }
        } else if !violations.is_empty() {
            unexpected.push((surface, violations));
        }
    }

    assert!(
        unexpected.is_empty(),
        "unexempted modal surfaces failed scope-head / preset-dismiss reachability: {unexpected:#?}"
    );
    assert!(
        stale.is_empty(),
        "stale SCOPE_EXEMPTIONS now pass — remove them so they are permanently enforced: {stale:#?}"
    );
}

// ---------------------------------------------------------------------------
// 4. Raw-stroke harness dismissal gate (live mounted AppWindow, all presets)
// ---------------------------------------------------------------------------

fn preset_settings(preset: Preset) -> UiSettings {
    UiSettings {
        keymap: Keymap::from_preset(preset),
        keymap_preset: preset,
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    }
}

fn run_with_preset(
    state: AppState,
    preset: Preset,
    escape_board: bool,
    body: impl FnOnce(&mut Harness) + Send + 'static,
) {
    run_with_preset_settings(state, preset, preset_settings(preset), escape_board, body);
}

/// The settings-hand-over variant (the cascade overlay's connectors —
/// the fold's account cards): the keymap fields stay the preset's own
/// (the caller's `settings` never overrides them), the clock stays
/// pinned by `preset_settings` when the caller builds on it.
fn run_with_preset_settings(
    state: AppState,
    preset: Preset,
    settings: UiSettings,
    escape_board: bool,
    body: impl FnOnce(&mut Harness) + Send + 'static,
) {
    let settings = UiSettings {
        keymap: Keymap::from_preset(preset),
        keymap_preset: preset,
        ..settings
    };
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = if escape_board {
                Harness::mount_with_settings(SlintDriver::default(), state, settings)
            } else {
                Harness::mount_no_escape_with_settings(SlintDriver::default(), state, settings)
            };
            body(&mut harness);
        },
    );
}

fn open_task_detail(harness: &mut Harness) {
    harness.handle.dispatch_action(ActionId::NavFocusDown);
    harness.handle.dispatch_action(ActionId::TaskEdit);
    harness.driver.advance_time(0);
    assert_eq!(
        harness.handle.window().get_current_view(),
        taskboard_ui_slint::View::TaskDetail,
        "fixture task owns TaskDetail"
    );
}

fn focus_enabled_state() -> AppState {
    let (_fx, mut state) = fixture::golden_state();
    let timing = taskboard_domain::focus::FocusTiming::try_new(
        chrono::TimeDelta::minutes(25),
        chrono::TimeDelta::minutes(5),
        chrono::TimeDelta::minutes(15),
        4,
    )
    .expect("positive timings");
    state.settings = taskboard_domain::SettingsSnapshot {
        focus_enabled: true,
        focus: Some(timing),
        ..taskboard_domain::SettingsSnapshot::default()
    };
    state
}

fn today_habit_state() -> AppState {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    state
}

#[derive(Debug, Clone, PartialEq)]
enum HarnessViolation {
    StillOpen {
        surface: ModalSurface,
        preset: Preset,
        stroke: &'static str,
    },
    UnexpectedCommands {
        surface: ModalSurface,
        preset: Preset,
        stroke: &'static str,
        commands: Vec<StateCommand>,
    },
}

fn record_outcome(
    slot: &Arc<Mutex<Option<HarnessViolation>>>,
    surface: ModalSurface,
    preset: Preset,
    stroke_label: &'static str,
    closed: bool,
    drained: Vec<StateCommand>,
) {
    let mut guard = slot.lock().expect("result lock");
    if !closed {
        *guard = Some(HarnessViolation::StillOpen {
            surface,
            preset,
            stroke: stroke_label,
        });
    } else if !drained.is_empty() {
        *guard = Some(HarnessViolation::UnexpectedCommands {
            surface,
            preset,
            stroke: stroke_label,
            commands: drained,
        });
    }
}

/// Probes raw-stroke dismissal of `surface` on a live mounted `AppWindow`
/// under `preset` with `dismiss_stroke` (`"Escape"` or `"Ctrl+g"`).
///
/// Dismissal ALWAYS goes through `harness.stroke(...)` (the real window key
/// doorway) — NEVER `dispatch_action(<dismiss>)`.
#[allow(clippy::too_many_lines)] // one arm per modal surface in ALL_MODAL_SURFACES
fn probe_raw_stroke_once(
    surface: ModalSurface,
    preset: Preset,
    stroke_label: &'static str,
) -> Option<HarnessViolation> {
    let stroke = parse(stroke_label);
    let slot: Arc<Mutex<Option<HarnessViolation>>> = Arc::new(Mutex::new(None));
    let out = Arc::clone(&slot);

    match surface {
        ModalSurface::AlarmWindow => {
            // Standalone top-level window outside `AppWindow` (see #1360);
            // its preset keymap reachability is verified in the pure suite.
            return None;
        }
        ModalSurface::Menu => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                harness.handle.dispatch_action(ActionId::AppMenu);
                harness.driver.advance_time(0);
                assert!(
                    harness
                        .handle
                        .window()
                        .global::<KeyboardState>()
                        .get_menu_open(),
                    "menu opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness
                    .handle
                    .window()
                    .global::<KeyboardState>()
                    .get_menu_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::Palette => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                harness.handle.dispatch_action(ActionId::PaletteSearch);
                harness.driver.advance_time(0);
                assert!(harness.handle.window().get_palette_open(), "palette opened");
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_palette_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::FocusMode => {
            let state = focus_enabled_state();
            run_with_preset(state, preset, false, move |harness| {
                harness.handle.dispatch_action(ActionId::FocusModeToggle);
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_focus_overlay_open(),
                    "focus overlay opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_focus_overlay_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::TrackEntries => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                open_task_detail(harness);
                harness.handle.dispatch_action(ActionId::TaskTrackEntries);
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_task_model().track_entries_open,
                    "track entries opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_task_model().track_entries_open;
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::TrackEntryForm => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                open_task_detail(harness);
                harness.handle.dispatch_action(ActionId::TaskTrackEntries);
                harness.driver.advance_time(0);
                harness.handle.window().invoke_track_form_add_requested();
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_track_form_open(),
                    "track entry form opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_track_form_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::ReviewWalk => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                harness.handle.dispatch_action(ActionId::ReviewOpen);
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_walk_model().open,
                    "review walk opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_walk_model().open;
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::ReviewPlanner => {
            let (fx, mut state) = fixture::golden_state();
            state.reflection.entries.clear();
            let inbox_stack = planner_support::insert_inbox_stack(&mut state);
            let task = planner_support::walk_new_task(inbox_stack, "triage-me");
            state.tasks.insert(task.id, task);
            // Anchor yesterday relative to the frozen clock `PINNED_NOW` so
            // the walk's Carry stage is populated deterministically.
            let calendar = fixture::harness_calendar();
            let yesterday = calendar
                .today(fixture::PINNED_NOW)
                .pred_opt()
                .expect("yesterday");
            let carry = calendar.instant(
                yesterday,
                chrono::NaiveTime::from_hms_opt(9, 0, 0).expect("9:00"),
            );
            state
                .tasks
                .get_mut(&fx.task0)
                .expect("fixture task")
                .scheduled = Some(carry);
            run_with_preset(state, preset, true, move |harness| {
                harness.handle.dispatch_action(ActionId::ReviewOpen);
                harness.driver.advance_time(0);
                // Advance to CarryForward (stage_kind 1), then open the embedded planner (stage_kind 3).
                for _ in 0..4 {
                    if harness.handle.window().get_walk_model().stage_kind == 1 {
                        break;
                    }
                    harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
                    harness.driver.advance_time(0);
                }
                harness.handle.dispatch_action(ActionId::ReviewWalkPlanner);
                harness.driver.advance_time(0);
                assert_eq!(
                    harness.handle.window().get_walk_model().stage_kind,
                    3,
                    "embedded review planner opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                // Backing out of the embedded planner returns to the walk stage.
                let closed = harness.handle.window().get_walk_model().stage_kind != 3;
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::Labels => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                open_task_detail(harness);
                harness.handle.dispatch_action(ActionId::LabelManage);
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_task_model().labels_open,
                    "labels overlay opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_task_model().labels_open;
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::ExportDialog => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                harness.handle.dispatch_action(ActionId::ExportDialogOpen);
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_export_dialog_mounted(),
                    "export dialog mounted"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_export_dialog_mounted();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::NotificationSurface => {
            let (fx, mut state) = fixture::golden_state();
            let due = fixture::PINNED_NOW - chrono::TimeDelta::minutes(5);
            fixture::deliver_task_notification(&mut state, fx.task1, due);
            run_with_preset(state, preset, true, move |harness| {
                harness.handle.dispatch_action(ActionId::AppSettings);
                harness.driver.advance_time(0);
                harness.stroke(parse("Down"));
                harness.driver.advance_time(0);
                assert_eq!(
                    harness.handle.window().get_notification_selected(),
                    0,
                    "notification surface engaged"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = harness.handle.window().get_notification_selected() == -1;
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::Capture => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                harness.handle.dispatch_action(ActionId::CaptureQuick);
                harness.driver.advance_time(0);
                assert!(harness.handle.window().get_capture_open(), "capture opened");
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_capture_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::DueEditor => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                open_task_detail(harness);
                harness.handle.dispatch_action(ActionId::TaskDueEdit);
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_task_model().date_picker_open,
                    "due editor opened"
                );
                // DueEditor carries a 2-phase Escape ladder (field -> grid -> close).
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                if harness.handle.window().get_task_model().date_picker_open {
                    harness.stroke(stroke);
                    harness.driver.advance_time(0);
                }
                let closed = !harness.handle.window().get_task_model().date_picker_open;
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::TimerSetter => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, false, move |harness| {
                harness.handle.window().invoke_timers_setter_opened();
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_timer_setter_open(),
                    "timer setter opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_timer_setter_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::BoardColorPick => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                harness.handle.dispatch_action(ActionId::BoardColorEdit);
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_board_color_strip_open(),
                    "board color strip opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_board_color_strip_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::CascadeConfirm => {
            // The cascade confirm overlay (#700 chunk 2): the armed
            // bound account on the settings view — raw Escape (and the
            // Emacs Ctrl+g alternate) dismisses with zero commands.
            let mut state = AppState::default();
            crate::journeys_support::state_board(
                &mut state,
                uuid::Uuid::new_v4(),
                "bound",
                Some("work"),
            );
            let settings = UiSettings {
                connectors: vec![crate::journeys_support::connector_row("work")],
                ..preset_settings(preset)
            };
            run_with_preset_settings(state, preset, settings, true, move |harness| {
                harness.handle.dispatch_action(ActionId::AppSettings);
                harness.driver.advance_time(0);
                let _ = harness.drain_requests();
                harness.handle.window().invoke_settings_remove_clicked(0);
                harness.driver.advance_time(0);
                assert!(
                    harness
                        .handle
                        .window()
                        .global::<taskboard_ui_slint::SettingsFacts>()
                        .get_cascade_open(),
                    "cascade overlay opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness
                    .handle
                    .window()
                    .global::<taskboard_ui_slint::SettingsFacts>()
                    .get_cascade_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::UndoPicker => {
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                harness.handle.dispatch_action(ActionId::AppUndoBranches);
                harness.driver.advance_time(0);
                assert!(
                    harness
                        .handle
                        .window()
                        .global::<KeyboardState>()
                        .get_undo_picker_open(),
                    "undo picker opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness
                    .handle
                    .window()
                    .global::<KeyboardState>()
                    .get_undo_picker_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::DescriptionEditor => {
            // M3b-3c (#691): the armed description editor's
            // preset-shaped dismissal spelling — under vi the first
            // Escape ARMS editor-Normal (the editor stays mounted;
            // the intermediate state is asserted, never skipped) and
            // the second Escape discards; under Standard/Emacs one
            // Escape discards today-style. Zero commands in every
            // preset (the discard dispatches nothing).
            let (_fx, state) = fixture::golden_state();
            run_with_preset(state, preset, true, move |harness| {
                open_task_detail(harness);
                harness
                    .handle
                    .dispatch_action(ActionId::TaskDescriptionEdit);
                harness.driver.advance_time(0);
                assert!(
                    harness
                        .handle
                        .window()
                        .get_task_model()
                        .description_edit_open,
                    "description editor opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                if preset == Preset::Vi {
                    assert!(
                        harness
                            .handle
                            .window()
                            .get_task_model()
                            .description_edit_open,
                        "the first Escape armed editor-Normal (still mounted)"
                    );
                    harness.stroke(stroke);
                    harness.driver.advance_time(0);
                }
                let closed = !harness
                    .handle
                    .window()
                    .get_task_model()
                    .description_edit_open;
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::RecurEditor => {
            let (fx, mut state) = fixture::golden_state();
            seed_daily_recur(&mut state, fx.task0);
            run_with_preset(state, preset, true, move |harness| {
                open_task_detail(harness);
                harness.handle.dispatch_action(ActionId::SeriesEdit);
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_recur_editor_open(),
                    "recur editor opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_recur_editor_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::HabitHistory => {
            let state = today_habit_state();
            run_with_preset(state, preset, false, move |harness| {
                harness.driver.advance_time(0);
                harness.handle.dispatch_action(ActionId::NavLastItem);
                harness.driver.advance_time(0);
                harness.handle.dispatch_action(ActionId::HabitHistory);
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_habit_history_open(),
                    "habit history opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_habit_history_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::HabitQuota => {
            let state = today_habit_state();
            run_with_preset(state, preset, false, move |harness| {
                harness.driver.advance_time(0);
                harness.handle.dispatch_action(ActionId::NavLastItem);
                harness.driver.advance_time(0);
                harness.handle.dispatch_action(ActionId::HabitQuotaEdit);
                harness.driver.advance_time(0);
                assert!(
                    harness.handle.window().get_habits_quota_open(),
                    "habit quota popover opened"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed = !harness.handle.window().get_habits_quota_open();
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
        ModalSurface::HabitEditor => {
            // #1780: the editor opens from the Today habit row (the
            // `HabitEdit` verb); the raw stroke cancels back to Today
            // with zero commands.
            let state = today_habit_state();
            run_with_preset(state, preset, false, move |harness| {
                harness.driver.advance_time(0);
                harness.handle.window().invoke_habits_row_activated(0);
                harness.driver.advance_time(0);
                harness.handle.dispatch_action(ActionId::HabitEdit);
                harness.driver.advance_time(0);
                assert_eq!(
                    harness.handle.window().get_current_view(),
                    taskboard_ui_slint::View::TaskDetail,
                    "the editor variant mounted"
                );
                harness.stroke(stroke);
                harness.driver.advance_time(0);
                let closed =
                    harness.handle.window().get_current_view() == taskboard_ui_slint::View::Today;
                record_outcome(
                    &out,
                    surface,
                    preset,
                    stroke_label,
                    closed,
                    harness.engine.drain(),
                );
            });
        }
    }

    slot.lock().expect("result lock").clone()
}

fn check_harness_escape(surface: ModalSurface) -> Vec<HarnessViolation> {
    let mut violations = Vec::new();
    for preset in ALL_PRESETS {
        if let Some(v) = probe_raw_stroke_once(surface, preset, "Escape") {
            violations.push(v);
        }
    }
    violations
}

#[test]
fn inventory_modal_surfaces_dismiss_via_raw_strokes_in_every_preset() {
    let exempt: BTreeSet<ModalSurface> = HARNESS_EXEMPTIONS.iter().map(|e| e.surface).collect();
    assert_eq!(
        exempt.len(),
        HARNESS_EXEMPTIONS.len(),
        "HARNESS_EXEMPTIONS must not contain duplicate surfaces"
    );
    let ctrl_g_exempt: BTreeSet<ModalSurface> =
        EMACS_CTRL_G_EXEMPTIONS.iter().map(|e| e.surface).collect();
    assert_eq!(
        ctrl_g_exempt.len(),
        EMACS_CTRL_G_EXEMPTIONS.len(),
        "EMACS_CTRL_G_EXEMPTIONS must not contain duplicate surfaces"
    );

    let mut unexpected = Vec::new();
    let mut stale = Vec::new();

    for &surface in ALL_MODAL_SURFACES {
        let violations = check_harness_escape(surface);
        if exempt.contains(&surface) {
            if violations.is_empty() {
                let entry = HARNESS_EXEMPTIONS
                    .iter()
                    .find(|e| e.surface == surface)
                    .expect("exempt entry exists");
                stale.push((surface, "Escape", entry.issue, entry.reason));
            }
        } else if !violations.is_empty() {
            unexpected.push((surface, violations));
        }

        if surface.emacs_has_ctrl_g_dismiss() {
            let ctrl_g_violation = probe_raw_stroke_once(surface, Preset::Emacs, "Ctrl+g");
            if ctrl_g_exempt.contains(&surface) {
                if ctrl_g_violation.is_none() {
                    let entry = EMACS_CTRL_G_EXEMPTIONS
                        .iter()
                        .find(|e| e.surface == surface)
                        .expect("ctrl+g exempt entry exists");
                    stale.push((surface, "Ctrl+g", entry.issue, entry.reason));
                }
            } else if let Some(v) = ctrl_g_violation {
                unexpected.push((surface, vec![v]));
            }
        }
    }

    assert!(
        unexpected.is_empty(),
        "unexempted modal surfaces failed raw-stroke dismissal across presets: {unexpected:#?}"
    );
    assert!(
        stale.is_empty(),
        "stale HARNESS/EMACS_CTRL_G exemptions now pass — remove them so they are permanently enforced: {stale:#?}"
    );
}

#[test]
fn habit_history_masks_underlying_today_bindings_until_raw_escape() {
    let state = today_habit_state();
    run_with_preset(state, Preset::Standard, false, |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::HabitHistory);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habit_history_open(),
            "habit history dialog opened"
        );

        // Underlying Today and Global bindings must be masked while mounted.
        for stroke_label in ["Ctrl+Shift+o", "Ctrl+Alt+l", "Ctrl+Shift+q"] {
            harness.stroke(parse(stroke_label));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_habit_history_open(),
                "{stroke_label} must stay masked while habit history is open"
            );
        }
        assert_eq!(
            harness.handle.quit_requests(),
            0,
            "Global AppExit stays masked under HabitHistory"
        );
        harness.assert_commands(&[]);

        // Raw Escape closes cleanly with zero commands.
        harness.stroke(parse("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habit_history_open(),
            "raw Escape closes habit history dialog"
        );
        harness.assert_commands(&[]);
    });
}

#[test]
fn habit_quota_masks_underlying_today_bindings_until_raw_escape() {
    let state = today_habit_state();
    run_with_preset(state, Preset::Standard, false, |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavLastItem);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::HabitQuotaEdit);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_habits_quota_open(),
            "habit quota popover opened"
        );

        // Underlying Today and Global bindings must be masked while mounted.
        for stroke_label in ["Ctrl+Shift+o", "Ctrl+Alt+l", "Ctrl+Shift+q"] {
            harness.stroke(parse(stroke_label));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_habits_quota_open(),
                "{stroke_label} must stay masked while habit quota popover is open"
            );
        }
        assert_eq!(
            harness.handle.quit_requests(),
            0,
            "Global AppExit stays masked under HabitQuota"
        );
        harness.assert_commands(&[]);

        // Raw Escape closes cleanly with zero commands.
        harness.stroke(parse("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_habits_quota_open(),
            "raw Escape closes habit quota popover"
        );
        harness.assert_commands(&[]);
    });
}

#[test]
fn board_color_pick_masks_underlying_board_bindings_until_raw_escape() {
    let (_fx, state) = fixture::two_board_state();
    run_with_preset(state, Preset::Standard, true, |harness| {
        // Focus a task so Space would genuinely dispatch SetTaskDone if unmasked.
        harness.handle.dispatch_action(ActionId::NavFocusDown);
        harness.driver.advance_time(0);
        let board_before = harness.handle.window().get_board_bar_model().selected;

        harness.handle.dispatch_action(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_board_color_strip_open(),
            "board color strip opened"
        );

        // Underlying Board and Global bindings must be masked while mounted.
        for stroke_label in ["Space", "N", "b", "Ctrl+Shift+q"] {
            harness.stroke(parse(stroke_label));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_board_color_strip_open(),
                "{stroke_label} must stay masked while board color strip is open"
            );
        }
        assert_eq!(
            harness.handle.window().get_board_bar_model().selected,
            board_before,
            "BoardNext stays masked under BoardColorPick"
        );
        assert_eq!(
            harness.handle.quit_requests(),
            0,
            "Global AppExit stays masked under BoardColorPick"
        );
        harness.assert_commands(&[]);

        // Raw Escape closes cleanly with zero commands.
        harness.stroke(parse("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "raw Escape closes board color strip"
        );
        harness.assert_commands(&[]);
    });
}
