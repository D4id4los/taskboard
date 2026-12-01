// SPDX-License-Identifier: AGPL-3.0-only

//! Chain-composition contract oracle, endorsed-shadows side-table ledger,
//! informational sibling-context lint, and `Ctrl+Shift+<letter>` saturation
//! gate (keymap-consistency wave 1, D-10, `#1637`).
//!
//! Every preset × reachable chain (enumerated from production
//! [`crate::keyscope::scope_stack`] + [`Preset::masks`]) is replayed against
//! [`Keymap::resolve`]:
//! - An exact same-chain shadow (two visible contexts binding identical
//!   normalized stroke sequences to different actions) fails unless listed in
//!   [`ENDORSED_SHADOWS`].
//! - A strict-prefix trap (the first `k` strokes of a bound multi-stroke
//!   sequence exact-resolving via [`Keymap::resolve`] to a different action in
//!   the same chain) fails unless listed in [`ENDORSED_SHADOWS`].
//! - The ledger is bidirectional: removing a shadow without cleaning its
//!   ledger row fails just like adding an unendorsed shadow.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};

use super::{Keymap, Preset, Stroke, seq_display, stroke};
use crate::actions::{ActionId, ContextId};
use crate::keyscope::{ScopeInputs, scope_stack};
use crate::router::Mode;
use crate::shell::{KeymapShell, MenuState};
use crate::surfaces::FlowTag;
use crate::view_state::Flow;

const ALL_PRESETS: [Preset; 3] = [Preset::Standard, Preset::Emacs, Preset::Vi];

/// All non-modal view contexts that `scope_stack` can mount on a Normal-mode
/// chain.
const VIEW_CONTEXTS: [ContextId; 8] = [
    ContextId::Today,
    ContextId::Board,
    ContextId::StackDetail,
    ContextId::TaskDetail,
    ContextId::Review,
    ContextId::Settings,
    ContextId::StatusPanel,
    ContextId::PlanNextDay,
];

/// Every `FlowTag` whose `scope_head()` returns a non-empty modal chain.
const MODAL_FLOW_TAGS: [FlowTag; 6] = [
    FlowTag::Palette,
    FlowTag::FocusMode,
    FlowTag::TrackEntries,
    FlowTag::ReviewWalk,
    FlowTag::Labels,
    FlowTag::EditRecur,
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct NamedChain {
    label: String,
    contexts: Vec<ContextId>,
}

/// Enumerates every reachable context stack by driving production
/// [`scope_stack`] across all shell/flow/mode/view/picker combinations, plus
/// the standalone top-level `[ContextId::AlarmWindow]` chain.
fn all_reachable_chains() -> Vec<NamedChain> {
    let mut seen: BTreeSet<Vec<ContextId>> = BTreeSet::new();
    let mut chains = Vec::new();
    let no_flow = Flow::None;

    let mut push_stack = |label: String, contexts: Vec<ContextId>| {
        if seen.insert(contexts.clone()) {
            chains.push(NamedChain { label, contexts });
        }
    };

    // 1. Menu modal (`shell.menu.open = true`).
    let menu_shell = KeymapShell {
        menu: MenuState {
            open: true,
            ..MenuState::default()
        },
        ..KeymapShell::default()
    };
    push_stack(
        "menu".to_owned(),
        scope_stack(&base_inputs(&menu_shell, &no_flow, &[], false)),
    );

    // 2. Every flow-chain masking modal declared by `FlowTag::scope_head`.
    let default_shell = KeymapShell::default();
    for tag in MODAL_FLOW_TAGS {
        let head = tag.scope_head();
        assert!(
            !head.is_empty(),
            "MODAL_FLOW_TAGS entry {tag:?} must declare a non-empty scope_head"
        );
        push_stack(
            format!("modal:{tag:?}"),
            scope_stack(&base_inputs(&default_shell, &no_flow, &[tag], false)),
        );
    }

    // 3. Engaged notification surface and export dialog (`KeymapShell` flags).
    let notif_shell = KeymapShell {
        notification_surface: true,
        ..KeymapShell::default()
    };
    push_stack(
        "notification-surface".to_owned(),
        scope_stack(&base_inputs(&notif_shell, &no_flow, &[], false)),
    );
    let export_shell = KeymapShell {
        export_dialog: true,
        ..KeymapShell::default()
    };
    push_stack(
        "export-dialog".to_owned(),
        scope_stack(&base_inputs(&export_shell, &no_flow, &[], false)),
    );

    // 4. Standalone top-level alarm window (separate Slint window outside
    //    main-window `scope_stack`; verified in `Preset::masks()`).
    push_stack("alarm-window".to_owned(), vec![ContextId::AlarmWindow]);

    // 5. Insert-mode chains (`[Editor?] [DatePicker?] [ViInsert, Global]`).
    for editor_focus in [false, true] {
        for date_picker_grid in [false, true] {
            let shell = KeymapShell {
                mode: Mode::Insert,
                date_picker_grid,
                ..KeymapShell::default()
            };
            let label = match (editor_focus, date_picker_grid) {
                (false, false) => "insert",
                (false, true) => "picker+insert",
                (true, false) => "editor+insert",
                (true, true) => "editor+picker+insert",
            };
            push_stack(
                label.to_owned(),
                scope_stack(&base_inputs(&shell, &no_flow, &[], editor_focus)),
            );
        }
    }

    // 6. Normal-mode chains (`[DatePicker?] [view?] [ViNormal, Global]`).
    for date_picker_grid in [false, true] {
        let no_view_shell = KeymapShell {
            mode: Mode::Normal,
            date_picker_grid,
            view: None,
            ..KeymapShell::default()
        };
        let prefix = if date_picker_grid { "picker+" } else { "" };
        push_stack(
            format!("{prefix}normal:none"),
            scope_stack(&base_inputs(&no_view_shell, &no_flow, &[], false)),
        );
        for view in VIEW_CONTEXTS {
            let shell = KeymapShell {
                mode: Mode::Normal,
                date_picker_grid,
                view: Some(view),
                ..KeymapShell::default()
            };
            push_stack(
                format!("{prefix}view:{}", view.name()),
                scope_stack(&base_inputs(&shell, &no_flow, &[], false)),
            );
        }
    }

    chains
}

fn base_inputs<'a>(
    shell: &'a KeymapShell,
    flow: &'a Flow,
    chain: &'a [FlowTag],
    editor_focus: bool,
) -> ScopeInputs<'a> {
    ScopeInputs {
        shell,
        picker_open: false,
        editor_focus,
        flow,
        chain,
        stroke: None,
        at_key_doorway: editor_focus,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ShadowKind {
    Exact,
    StrictPrefix,
}

impl fmt::Display for ShadowKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exact => f.write_str("exact-shadow"),
            Self::StrictPrefix => f.write_str("strict-prefix-trap"),
        }
    }
}

const fn preset_rank(preset: Preset) -> u8 {
    match preset {
        Preset::Standard => 0,
        Preset::Emacs => 1,
        Preset::Vi => 2,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ShadowKey {
    kind: ShadowKind,
    preset_rank: u8,
    winning_action: ActionId,
    losing_action: ActionId,
    sequence: Vec<Stroke>,
}

impl ShadowKey {
    fn new(
        kind: ShadowKind,
        preset: Preset,
        winning_action: ActionId,
        losing_action: ActionId,
        sequence: Vec<Stroke>,
    ) -> Self {
        Self {
            kind,
            preset_rank: preset_rank(preset),
            winning_action,
            losing_action,
            sequence,
        }
    }

    fn describe(&self, preset: Preset) -> String {
        format!(
            "[{} | {}] {} shadows {} on [{}]",
            preset.name(),
            self.kind,
            self.winning_action.id(),
            self.losing_action.id(),
            seq_display(&self.sequence),
        )
    }
}

/// Static side-table row for an intentionally endorsed cross-context shadow or
/// strict-prefix trap (D-10 accepted option (a)).
#[derive(Debug, Clone, Copy)]
struct EndorsedShadow {
    kind: ShadowKind,
    preset: Preset,
    winning_action: ActionId,
    losing_action: ActionId,
    sequence: &'static [&'static str],
    authority: &'static str,
    date: &'static str,
}

impl EndorsedShadow {
    fn key(&self) -> ShadowKey {
        let parsed = stroke::parse_sequence(self.sequence.iter().copied())
            .expect("endorsed shadow ledger sequence parses");
        ShadowKey::new(
            self.kind,
            self.preset,
            self.winning_action,
            self.losing_action,
            parsed,
        )
    }
}

/// Replays every chain in `chains` against `keymap`, collecting all observed
/// exact same-chain shadows and strict-prefix traps keyed by [`ShadowKey`].
fn audit_preset_chains(
    preset: Preset,
    keymap: &Keymap,
    chains: &[NamedChain],
) -> BTreeMap<ShadowKey, Vec<String>> {
    let mut observed: BTreeMap<ShadowKey, Vec<String>> = BTreeMap::new();
    for chain in chains {
        let visible = keymap.visible_chain(&chain.contexts);
        collect_exact_shadows(preset, keymap, chain, &visible, &mut observed);
        collect_strict_prefix_traps(preset, keymap, chain, &visible, &mut observed);
    }
    observed
}

fn collect_exact_shadows(
    preset: Preset,
    keymap: &Keymap,
    chain: &NamedChain,
    visible: &[ContextId],
    observed: &mut BTreeMap<ShadowKey, Vec<String>>,
) {
    let mut holders: BTreeMap<Vec<Stroke>, Vec<(ContextId, ActionId)>> = BTreeMap::new();
    for &context in visible {
        let Some(bindings) = keymap.bindings_in(context) else {
            continue;
        };
        for (seq, &action) in bindings {
            holders
                .entry(seq.clone())
                .or_default()
                .push((context, action));
        }
    }
    for (seq, entries) in holders {
        let (win_ctx, win_action) = entries[0];
        // Cross-check against the real resolver: the highest visible holder
        // must be what `Keymap::resolve` returns for `seq`.
        assert_eq!(
            keymap.resolve(&chain.contexts, &seq),
            Some(win_action),
            "{}: Keymap::resolve disagreed with visible-chain head {win_ctx} on {}",
            preset.name(),
            seq_display(&seq)
        );
        for &(_, lose_action) in &entries[1..] {
            if lose_action != win_action {
                let key = ShadowKey::new(
                    ShadowKind::Exact,
                    preset,
                    win_action,
                    lose_action,
                    seq.clone(),
                );
                observed.entry(key).or_default().push(chain.label.clone());
            }
        }
    }
}

fn collect_strict_prefix_traps(
    preset: Preset,
    keymap: &Keymap,
    chain: &NamedChain,
    visible: &[ContextId],
    observed: &mut BTreeMap<ShadowKey, Vec<String>>,
) {
    for &context in visible {
        let Some(bindings) = keymap.bindings_in(context) else {
            continue;
        };
        for (seq, &lose_action) in bindings {
            if seq.len() < 2 {
                continue;
            }
            for prefix_len in 1..seq.len() {
                let prefix = &seq[..prefix_len];
                if let Some(win_action) = keymap.resolve(&chain.contexts, prefix)
                    && win_action != lose_action
                {
                    let key = ShadowKey::new(
                        ShadowKind::StrictPrefix,
                        preset,
                        win_action,
                        lose_action,
                        prefix.to_vec(),
                    );
                    observed.entry(key).or_default().push(format!(
                        "{} (traps [{}])",
                        chain.label,
                        seq_display(seq)
                    ));
                }
            }
        }
    }
}

#[derive(Debug, Default)]
struct OracleReport {
    unendorsed: Vec<String>,
    stale: Vec<String>,
    duplicates: Vec<String>,
}

impl OracleReport {
    fn is_clean(&self) -> bool {
        self.unendorsed.is_empty() && self.stale.is_empty() && self.duplicates.is_empty()
    }
}

fn verify_against_ledger(
    preset: Preset,
    keymap: &Keymap,
    chains: &[NamedChain],
    ledger: &[EndorsedShadow],
) -> Result<(), OracleReport> {
    let observed = audit_preset_chains(preset, keymap, chains);
    let mut report = OracleReport::default();
    let mut expected: BTreeMap<ShadowKey, &EndorsedShadow> = BTreeMap::new();

    for entry in ledger.iter().filter(|entry| entry.preset == preset) {
        let key = entry.key();
        if expected.insert(key.clone(), entry).is_some() {
            report.duplicates.push(format!(
                "duplicate ledger entry: {} ({}, {})",
                key.describe(preset),
                entry.authority,
                entry.date,
            ));
        }
    }

    for (key, where_seen) in &observed {
        if !expected.contains_key(key) {
            report.unendorsed.push(format!(
                "{} in chains: {}",
                key.describe(preset),
                where_seen.join(", "),
            ));
        }
    }

    for (key, entry) in &expected {
        if !observed.contains_key(key) {
            report.stale.push(format!(
                "stale ledger entry: {} ({}, {})",
                key.describe(preset),
                entry.authority,
                entry.date,
            ));
        }
    }

    if report.is_clean() {
        Ok(())
    } else {
        Err(report)
    }
}

// ---------------------------------------------------------------------------
// Endorsed-shadows side-table ledger (D-10 accepted option (a))
//
// Complete accounting of all 14 items from the 2026-11-29 audit §5:
//   §5.1  Escape universal dismiss/disarm -> 9 Exact rows below (Settings,
//         StatusPanel, PlanNextDay, ViInsert over TaskMoveCancel; modals mask).
//   §5.2  Emacs TaskScheduledEdit C-c Ctrl+s > ReminderSnooze -> 1 Exact row.
//   §5.3  Standard TaskToggleTracker Ctrl+Shift+k > CaptureQuick -> 1 Exact row.
//   §5.4  Vi TaskDetail single-letter shadows (s, a, d) -> 2 Exact + 1
//         StrictPrefix row (e is unbound in ViNormal — no same-chain shadow).
//   §5.5  Shared HabitEdit/TaskEdit Return row at Today -> 1 Exact row in Vi
//         (Standard/Emacs bind TaskEdit at Board — sibling-only).
//   §5.6  Vi Menu j/k vs Palette/FocusMode arrows -> not detectable at table
//         level (mutually-exclusive masking modals; never co-occur).
//   §5.7  Emacs bare/chord second-stroke pairs -> not detectable at table
//         level (distinct Stroke identities: ctrl=false vs ctrl=true).
//   §5.8  Standard F-key ladders -> not detectable at table level (distinct
//         strokes or sibling-context pairs such as Board/TaskDetail F2).
//   §5.9  AlarmWindow & NotificationSurface letter grammars -> not detectable
//         at table level (standalone exclusive/masking heads).
//   §5.10 Emacs StackNext/StackPrev unbound -> not detectable at table level
//         (row absence; served by nav.focus-right/left).
//   §5.11 Emacs TaskTitleEdit Return at TaskDetail -> not detectable as a view
//         shadow (sibling to Board/Today; DatePicker head priority under D25).
//   §5.12 HabitMoveUp/Down Shift+Up/Down & internal TaskMoveUp/Down -> not
//         detectable at table level (internal ids carry zero preset rows).
//   §5.13 RowMenu Shift+F10 at Board+Today -> not detectable at table level
//         (same action across sibling contexts; named-key shift distinct).
//   §5.14 Cross-preset grammar divergence & O-8 shared habit blocks -> not
//         detectable at table level (oracle checks within each preset).
//
// Post-audit / pre-existing documented intentional shadows also ledgered:
//   - #1257 Alt+Left departure axis (NavFocusLeft > NavFocusBoard; Standard,
//     Emacs; presets.rs:1023-1027; hint/comment follow-up filed as #1724).
//   - Round-2 D16 / Round-3 D28 Emacs Board Ctrl+g strict-prefix trap over
//     Global AppRedo Ctrl+g Ctrl+/ (presets.rs:548-551,1132-1141).
//   - Round-3 D25 / Round-5 D-δ1 non-masking DatePicker head-over-view
//     priority (29 Exact rows across Standard/Emacs/Vi; explicitly listed so
//     an accidental DatePicker binding over AppExit/AppUndo fails red).
// ---------------------------------------------------------------------------

const ENDORSED_SHADOWS: &[EndorsedShadow] = &[
    // --- Audit §5.1: Escape dismiss/disarm over TaskMoveCancel -------------
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::AppSettings,
        losing_action: ActionId::TaskMoveCancel,
        sequence: &["Escape"],
        authority: "audit §5.1 (D28b Settings Escape close; presets.rs)",
        date: "2026-11-29",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::StatusPanelOpen,
        losing_action: ActionId::TaskMoveCancel,
        sequence: &["Escape"],
        authority: "audit §5.1 (OP3 StatusPanel Escape close; presets.rs)",
        date: "2026-11-29",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::ViewPlanNextDay,
        losing_action: ActionId::TaskMoveCancel,
        sequence: &["Escape"],
        authority: "audit §5.1 (#622 PlanNextDay Escape close; presets.rs)",
        date: "2026-11-29",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::ModeNormal,
        losing_action: ActionId::TaskMoveCancel,
        sequence: &["Escape"],
        authority: "audit §5.1 (D11 ViInsert Escape returns to normal; presets.rs)",
        date: "2026-11-29",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::AppSettings,
        losing_action: ActionId::TaskMoveCancel,
        sequence: &["Escape"],
        authority: "audit §5.1 (D28b Settings Escape close; presets.rs)",
        date: "2026-11-29",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::StatusPanelOpen,
        losing_action: ActionId::TaskMoveCancel,
        sequence: &["Escape"],
        authority: "audit §5.1 (OP3 StatusPanel Escape close; presets.rs)",
        date: "2026-11-29",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::ModeNormal,
        losing_action: ActionId::TaskMoveCancel,
        sequence: &["Escape"],
        authority: "audit §5.1 (D11 ViInsert Escape returns to normal; presets.rs)",
        date: "2026-11-29",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::AppSettings,
        losing_action: ActionId::TaskMoveCancel,
        sequence: &["Escape"],
        authority: "audit §5.1 (D28b Settings Escape close; presets.rs)",
        date: "2026-11-29",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::StatusPanelOpen,
        losing_action: ActionId::TaskMoveCancel,
        sequence: &["Escape"],
        authority: "audit §5.1 (OP3 StatusPanel Escape close; presets.rs)",
        date: "2026-11-29",
    },
    // --- Audit §5.2: Emacs TaskScheduledEdit C-c C-s > ReminderSnooze ------
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::TaskScheduledEdit,
        losing_action: ActionId::ReminderSnooze,
        sequence: &["Ctrl+c", "Ctrl+s"],
        authority: "audit §5.2 (keymap-parity D-5 pin; presets.rs:1279-1289)",
        date: "2026-11-29",
    },
    // --- Audit §5.3: Standard TaskToggleTracker Ctrl+Shift+k > CaptureQuick
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::TaskToggleTracker,
        losing_action: ActionId::CaptureQuick,
        sequence: &["Ctrl+Shift+k"],
        authority: "audit §5.3 (US-12 W-13 recorded D-5 cost; presets.rs:776-780)",
        date: "2026-11-29",
    },
    // --- Audit §5.4: Vi TaskDetail single-letter shadows -------------------
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::TaskScheduledEdit,
        losing_action: ActionId::ReminderSnooze,
        sequence: &["s"],
        authority: "audit §5.4 (keymap-parity D-5 detail letter; presets.rs:1950-1962)",
        date: "2026-11-29",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::ReminderRuleAdd,
        losing_action: ActionId::ModeInsert,
        sequence: &["a"],
        authority: "audit §5.4 (keymap-parity D-5 detail letter; presets.rs:1950-1962)",
        date: "2026-11-29",
    },
    EndorsedShadow {
        kind: ShadowKind::StrictPrefix,
        preset: Preset::Vi,
        winning_action: ActionId::TaskDueEdit,
        losing_action: ActionId::TaskDelete,
        sequence: &["d"],
        authority: "audit §5.4 & wave-1 D-7 (#1631: bare d traps ViNormal d d; detail delete rides D)",
        date: "2026-11-30",
    },
    // --- Audit §5.5: Shared HabitEdit/TaskEdit Return at Today -------------
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::HabitEdit,
        losing_action: ActionId::TaskEdit,
        sequence: &["Return"],
        authority: "audit §5.5 (D3a W-16 subject-aware Return at Today; presets.rs:225-237)",
        date: "2026-11-29",
    },
    // --- #1257 Departure axis: Alt+Left NavFocusLeft > NavFocusBoard -------
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::NavFocusLeft,
        losing_action: ActionId::NavFocusBoard,
        sequence: &["Alt+Left"],
        authority: "#1257 D3 recorded C-5/D-5 cost (Alt+1 primary stands; presets.rs:1023-1027)",
        date: "2026-11-30",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::NavFocusLeft,
        losing_action: ActionId::NavFocusBoard,
        sequence: &["Alt+Left"],
        authority: "#1257 D3 recorded C-5/D-5 cost (C-x C-b stands; presets.rs:1023-1027; #1724)",
        date: "2026-11-30",
    },
    // --- Round-2 D16 / Round-3 D28: Emacs Board C-g traps Global C-g C-/ ---
    EndorsedShadow {
        kind: ShadowKind::StrictPrefix,
        preset: Preset::Emacs,
        winning_action: ActionId::TaskMoveCancel,
        losing_action: ActionId::AppRedo,
        sequence: &["Ctrl+g"],
        authority: "round-2 D16 / round-3 D28 (Board lone C-g cancel pin; presets.rs:548-551,1132-1141)",
        date: "2026-11-12",
    },
    // --- Round-3 D25 / Round-5 D-δ1: DatePicker head-over-view (Standard) --
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::PickerCommit,
        losing_action: ActionId::HabitEdit,
        sequence: &["Return"],
        authority: "round-3 D25 DatePicker non-masking head priority (keymap/mod.rs:995)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::PickerCommit,
        losing_action: ActionId::TaskEdit,
        sequence: &["Return"],
        authority: "round-3 D25 DatePicker non-masking head priority (keymap/mod.rs:995)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::PickerLeft,
        losing_action: ActionId::NavFocusLeft,
        sequence: &["Left"],
        authority: "round-3 D25 DatePicker non-masking head priority (keymap/mod.rs:995)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::PickerRight,
        losing_action: ActionId::NavFocusRight,
        sequence: &["Right"],
        authority: "round-3 D25 DatePicker non-masking head priority (keymap/mod.rs:995)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::PickerUp,
        losing_action: ActionId::NavFocusUp,
        sequence: &["Up"],
        authority: "round-3 D25 DatePicker non-masking head priority (keymap/mod.rs:995)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::PickerDown,
        losing_action: ActionId::NavFocusDown,
        sequence: &["Down"],
        authority: "round-3 D25 DatePicker non-masking head priority (keymap/mod.rs:995)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::PickerPrevMonth,
        losing_action: ActionId::ViewScrollUp,
        sequence: &["PageUp"],
        authority: "round-3 D25 DatePicker non-masking head priority (keymap/mod.rs:995)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::PickerNextMonth,
        losing_action: ActionId::ViewScrollDown,
        sequence: &["PageDown"],
        authority: "round-3 D25 DatePicker non-masking head priority (keymap/mod.rs:995)",
        date: "2026-11-12",
    },
    // --- Round-3 D25: DatePicker head-over-view (Emacs) --------------------
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerCommit,
        losing_action: ActionId::HabitEdit,
        sequence: &["Return"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerCommit,
        losing_action: ActionId::TaskEdit,
        sequence: &["Return"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerCommit,
        losing_action: ActionId::TaskTitleEdit,
        sequence: &["Return"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerLeft,
        losing_action: ActionId::NavFocusLeft,
        sequence: &["Ctrl+b"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerRight,
        losing_action: ActionId::NavFocusRight,
        sequence: &["Ctrl+f"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerUp,
        losing_action: ActionId::NavFocusUp,
        sequence: &["Ctrl+p"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerDown,
        losing_action: ActionId::NavFocusDown,
        sequence: &["Ctrl+n"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerMonthStart,
        losing_action: ActionId::NavFirstItem,
        sequence: &["Alt+<"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerMonthEnd,
        losing_action: ActionId::NavLastItem,
        sequence: &["Alt+>"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerPrevMonth,
        losing_action: ActionId::ViewScrollUp,
        sequence: &["Alt+v"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Emacs,
        winning_action: ActionId::PickerNextMonth,
        losing_action: ActionId::ViewScrollDown,
        sequence: &["Ctrl+v"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:1676)",
        date: "2026-11-12",
    },
    // --- Round-3 D25: DatePicker head-over-view (Vi) -----------------------
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::PickerCommit,
        losing_action: ActionId::HabitEdit,
        sequence: &["Return"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:2041)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::PickerCommit,
        losing_action: ActionId::TaskEdit,
        sequence: &["Return"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:2041)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::PickerLeft,
        losing_action: ActionId::NavFocusLeft,
        sequence: &["h"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:2041)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::PickerRight,
        losing_action: ActionId::NavFocusRight,
        sequence: &["l"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:2041)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::PickerUp,
        losing_action: ActionId::NavFocusUp,
        sequence: &["k"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:2041)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::PickerDown,
        losing_action: ActionId::NavFocusDown,
        sequence: &["j"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:2041)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::PickerMonthStart,
        losing_action: ActionId::NavFocusBoard,
        sequence: &["g", "g"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:2041)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::PickerMonthEnd,
        losing_action: ActionId::NavLastItem,
        sequence: &["G"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:2041)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::PickerPrevMonth,
        losing_action: ActionId::ViewScrollUp,
        sequence: &["Ctrl+b"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:2041)",
        date: "2026-11-12",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Vi,
        winning_action: ActionId::PickerNextMonth,
        losing_action: ActionId::ViewScrollDown,
        sequence: &["Ctrl+f"],
        authority: "round-3 D25 DatePicker non-masking head priority (presets.rs:2041)",
        date: "2026-11-12",
    },
];

/// Temporary staging entries for the three `#1627` D-5 defects still present
/// on the post-chunk-2 table before the D-5 re-key commits land. Kept strictly
/// separate from [`ENDORSED_SHADOWS`]; each D-5 commit deletes its entry and
/// the final D-5 commit removes this slice altogether.
const PENDING_D5_SHADOWS: &[EndorsedShadow] = &[
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::HabitQuotaEdit,
        losing_action: ActionId::AppExit,
        sequence: &["Ctrl+Shift+q"],
        authority: "PENDING D-5 (#1627): removed by HabitQuotaEdit -> Ctrl+Alt+q",
        date: "2026-12-01",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::TaskEffortClear,
        losing_action: ActionId::AppUndoBranches,
        sequence: &["Ctrl+Shift+e"],
        authority: "PENDING D-5 (#1627): removed by TaskEffortClear -> Ctrl+Shift+x",
        date: "2026-12-01",
    },
    EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::SeriesEdit,
        losing_action: ActionId::ReviewOpen,
        sequence: &["Ctrl+Shift+r"],
        authority: "PENDING D-5 (#1627): removed by SeriesEdit -> Ctrl+Alt+r",
        date: "2026-12-01",
    },
];

// ---------------------------------------------------------------------------
// Informational sibling-context lint (disjoint view contexts, same sequence,
// different action — the F5/F6/F10 review class)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SiblingPair {
    sequence: Vec<Stroke>,
    first_context: ContextId,
    first_action: ActionId,
    second_context: ContextId,
    second_action: ActionId,
}

fn sibling_context_pairs(keymap: &Keymap, chains: &[NamedChain]) -> Vec<SiblingPair> {
    let mut cooccurring: BTreeSet<(ContextId, ContextId)> = BTreeSet::new();
    for chain in chains {
        let visible = keymap.visible_chain(&chain.contexts);
        for i in 0..visible.len() {
            for j in (i + 1)..visible.len() {
                let (a, b) = (visible[i], visible[j]);
                cooccurring.insert(if a <= b { (a, b) } else { (b, a) });
            }
        }
    }

    let mut by_seq: BTreeMap<Vec<Stroke>, Vec<(ContextId, ActionId)>> = BTreeMap::new();
    for view in VIEW_CONTEXTS {
        let Some(bindings) = keymap.bindings_in(view) else {
            continue;
        };
        for (seq, &action) in bindings {
            by_seq.entry(seq.clone()).or_default().push((view, action));
        }
    }

    let mut pairs = Vec::new();
    for (seq, entries) in by_seq {
        for i in 0..entries.len() {
            for j in (i + 1)..entries.len() {
                let (c1, a1) = entries[i];
                let (c2, a2) = entries[j];
                let pair_key = if c1 <= c2 { (c1, c2) } else { (c2, c1) };
                if c1 != c2 && a1 != a2 && !cooccurring.contains(&pair_key) {
                    pairs.push(SiblingPair {
                        sequence: seq.clone(),
                        first_context: c1,
                        first_action: a1,
                        second_context: c2,
                        second_action: a2,
                    });
                }
            }
        }
    }
    pairs.sort();
    pairs
}

// ---------------------------------------------------------------------------
// `Ctrl+Shift+<letter>` saturation gate (audit §7, D-10)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct CtrlShiftCensus {
    bound_letters: BTreeMap<char, Vec<(ContextId, ActionId)>>,
    free_letters: Vec<char>,
    binding_count: usize,
}

impl CtrlShiftCensus {
    fn format_report(&self, preset: Preset) -> String {
        let mut out = format!(
            "{}: {}/26 single-stroke Ctrl+Shift+<letter> identities bound ({} rows), free={:?}\n",
            preset.name(),
            self.bound_letters.len(),
            self.binding_count,
            self.free_letters,
        );
        for (letter, holders) in &self.bound_letters {
            let desc: Vec<String> = holders
                .iter()
                .map(|(ctx, act)| format!("{}:{}", ctx.name(), act.id()))
                .collect();
            let _ = writeln!(out, "  Ctrl+Shift+{letter}: {}", desc.join(", "));
        }
        out
    }
}

#[derive(Debug, Clone, Copy)]
struct SaturationSpec {
    preset: Preset,
    free_letters: &'static [char],
    binding_count: usize,
}

/// Recorded per-preset `Ctrl+Shift+<letter>` free sets and allocation counts
/// on the post-chunk-2 (pre-D5) table. Standard has only `'x'` free (claimed
/// by D-5 `TaskEffortClear`); Emacs and Vi free `'q'` when `HabitQuotaEdit`
/// moves in D-5.
const CTRL_SHIFT_SPECS: [SaturationSpec; 3] = [
    SaturationSpec {
        preset: Preset::Standard,
        free_letters: &['x'],
        binding_count: 35,
    },
    SaturationSpec {
        preset: Preset::Emacs,
        free_letters: &['b', 'e', 'f', 'g', 'k', 'm', 'r', 's', 'v', 'x', 'z'],
        binding_count: 23,
    },
    SaturationSpec {
        preset: Preset::Vi,
        free_letters: &['b', 'e', 'f', 'g', 'j', 'k', 'm', 'n', 'r', 's', 'x', 'z'],
        binding_count: 18,
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
enum SaturationError {
    UnrecordedAllocation {
        newly_bound: Vec<char>,
        census: String,
    },
    StaleFreeSet {
        newly_free: Vec<char>,
        census: String,
    },
    SaturatedAllocationGrowth {
        expected_rows: usize,
        actual_rows: usize,
        census: String,
    },
}

fn ctrl_shift_letter_census(keymap: &Keymap) -> CtrlShiftCensus {
    let mut bound_letters: BTreeMap<char, Vec<(ContextId, ActionId)>> = BTreeMap::new();
    let mut binding_count = 0;

    for context in keymap.contexts() {
        let Some(bindings) = keymap.bindings_in(context) else {
            continue;
        };
        for (seq, &action) in bindings {
            if let [s] = seq.as_slice()
                && s.ctrl
                && s.shift
                && !s.alt
                && !s.meta
                && s.named_name().is_none()
                && s.key.is_ascii_lowercase()
            {
                bound_letters
                    .entry(s.key)
                    .or_default()
                    .push((context, action));
                binding_count += 1;
            }
        }
    }

    let free_letters: Vec<char> = ('a'..='z')
        .filter(|letter| !bound_letters.contains_key(letter))
        .collect();

    CtrlShiftCensus {
        bound_letters,
        free_letters,
        binding_count,
    }
}

fn verify_ctrl_shift_saturation(
    preset: Preset,
    keymap: &Keymap,
    spec: &SaturationSpec,
) -> Result<CtrlShiftCensus, SaturationError> {
    let census = ctrl_shift_letter_census(keymap);
    let expected: BTreeSet<char> = spec.free_letters.iter().copied().collect();
    let actual: BTreeSet<char> = census.free_letters.iter().copied().collect();

    let newly_bound: Vec<char> = expected.difference(&actual).copied().collect();
    if !newly_bound.is_empty() {
        return Err(SaturationError::UnrecordedAllocation {
            newly_bound,
            census: census.format_report(preset),
        });
    }

    let newly_free: Vec<char> = actual.difference(&expected).copied().collect();
    if !newly_free.is_empty() {
        return Err(SaturationError::StaleFreeSet {
            newly_free,
            census: census.format_report(preset),
        });
    }

    if census.binding_count != spec.binding_count {
        return Err(SaturationError::SaturatedAllocationGrowth {
            expected_rows: spec.binding_count,
            actual_rows: census.binding_count,
            census: census.format_report(preset),
        });
    }

    Ok(census)
}

// ---------------------------------------------------------------------------
// Real-preset contract tests (D-10, #1637)
// ---------------------------------------------------------------------------

/// Totality of chain enumeration: every `ContextId` carrying at least one
/// binding in any shipped preset appears in at least one visible chain
/// produced by [`all_reachable_chains`].
#[test]
fn chain_enumeration_covers_every_bound_context() {
    let chains = all_reachable_chains();
    for preset in ALL_PRESETS {
        let keymap = Keymap::from_preset(preset);
        let mut reachable: BTreeSet<ContextId> = BTreeSet::new();
        for chain in &chains {
            reachable.extend(keymap.visible_chain(&chain.contexts));
        }
        for bound_ctx in keymap.contexts() {
            assert!(
                reachable.contains(&bound_ctx),
                "{}: bound context {bound_ctx} is missing from all_reachable_chains()",
                preset.name()
            );
        }
    }
}

/// D-10 (#1637): every shipped preset satisfies the chain-composition oracle
/// against the bidirectional endorsed-shadows ledger (zero unendorsed exact
/// shadows, zero unendorsed strict-prefix traps, zero stale or duplicate
/// ledger rows).
#[test]
fn presets_satisfy_the_chain_composition_oracle() {
    let chains = all_reachable_chains();
    let active_ledger: Vec<EndorsedShadow> = ENDORSED_SHADOWS
        .iter()
        .chain(PENDING_D5_SHADOWS.iter())
        .copied()
        .collect();
    for preset in ALL_PRESETS {
        let keymap = Keymap::from_preset(preset);
        if let Err(report) = verify_against_ledger(preset, &keymap, &chains, &active_ledger) {
            panic!(
                "chain-composition oracle failed for {}:\n  unendorsed: {:#?}\n  stale: {:#?}\n  duplicates: {:#?}",
                preset.name(),
                report.unendorsed,
                report.stale,
                report.duplicates,
            );
        }
    }
}

/// D-10 (#1637): every shipped preset matches its recorded
/// `Ctrl+Shift+<letter>` identity free-set and allocation count.
#[test]
fn presets_satisfy_the_ctrl_shift_letter_saturation_gate() {
    for spec in &CTRL_SHIFT_SPECS {
        let keymap = Keymap::from_preset(spec.preset);
        if let Err(err) = verify_ctrl_shift_saturation(spec.preset, &keymap, spec) {
            panic!("Ctrl+Shift+<letter> saturation gate failed: {err:#?}");
        }
    }
}

/// Informational sibling-context lint (D-10, #1637): prints same-sequence,
/// different-action pairs across non-modal view contexts that never share a
/// visible chain (review input for future consistency waves; never fails).
#[test]
fn sibling_context_same_sequence_lint() {
    let chains = all_reachable_chains();
    for preset in ALL_PRESETS {
        let keymap = Keymap::from_preset(preset);
        let pairs = sibling_context_pairs(&keymap, &chains);
        eprintln!(
            "[sibling-lint] {}: {} view-vs-view pairs",
            preset.name(),
            pairs.len()
        );
        for pair in pairs {
            eprintln!(
                "  [{}] {}:{} <-> {}:{}",
                seq_display(&pair.sequence),
                pair.first_context.name(),
                pair.first_action.id(),
                pair.second_context.name(),
                pair.second_action.id(),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Oracle, identity, sibling-lint, and saturation-gate self-tests (red paths)
// ---------------------------------------------------------------------------

fn synthetic_keymap(rows: &[(ActionId, ContextId, &[&str])]) -> Keymap {
    let mut keymap = Keymap::default();
    for &(action, context, spellings) in rows {
        let seq = stroke::parse_sequence(spellings.iter().copied()).expect("fixture parses");
        keymap.insert(action, context, seq);
    }
    keymap
}

#[test]
fn oracle_rejects_unendorsed_exact_shadow() {
    let chains = all_reachable_chains();
    let keymap = synthetic_keymap(&[
        (ActionId::AppExit, ContextId::Global, &["Ctrl+Shift+q"]),
        (
            ActionId::HabitQuotaEdit,
            ContextId::Today,
            &["Ctrl+Shift+q"],
        ),
    ]);
    let Err(report) = verify_against_ledger(Preset::Standard, &keymap, &chains, &[]) else {
        panic!("expected unendorsed exact shadow to fail the oracle");
    };
    assert_eq!(report.unendorsed.len(), 1);
    assert_eq!(report.stale, Vec::<String>::new());
}

#[test]
fn oracle_rejects_unendorsed_strict_prefix_trap() {
    let chains = all_reachable_chains();
    // Higher-context single stroke traps lower-context multi-stroke (vi F7 shape).
    let higher_traps_lower = synthetic_keymap(&[
        (ActionId::TaskDueEdit, ContextId::TaskDetail, &["d"]),
        (ActionId::TaskDelete, ContextId::ViNormal, &["d", "d"]),
    ]);
    let Err(report) = verify_against_ledger(Preset::Vi, &higher_traps_lower, &chains, &[]) else {
        panic!("expected higher-context strict-prefix trap to fail the oracle");
    };
    assert_eq!(report.unendorsed.len(), 1);

    // Lower-context single stroke also traps higher-context multi-stroke
    // because KeymapResolver resolves exact matches across the whole visible
    // chain before entering Pending.
    let lower_traps_higher = synthetic_keymap(&[
        (ActionId::AppHelp, ContextId::Global, &["Ctrl+c"]),
        (ActionId::BoardCreate, ContextId::Board, &["Ctrl+c", "N"]),
    ]);
    let Err(report) = verify_against_ledger(Preset::Emacs, &lower_traps_higher, &chains, &[])
    else {
        panic!("expected lower-context strict-prefix trap to fail the oracle");
    };
    assert_eq!(report.unendorsed.len(), 1);
}

#[test]
fn oracle_rejects_stale_ledger_entry() {
    let chains = all_reachable_chains();
    let clean_keymap = synthetic_keymap(&[
        (ActionId::AppExit, ContextId::Global, &["Ctrl+Shift+q"]),
        (ActionId::HabitQuotaEdit, ContextId::Today, &["Ctrl+Alt+q"]),
    ]);
    let stale_entry = [EndorsedShadow {
        kind: ShadowKind::Exact,
        preset: Preset::Standard,
        winning_action: ActionId::HabitQuotaEdit,
        losing_action: ActionId::AppExit,
        sequence: &["Ctrl+Shift+q"],
        authority: "fixture stale entry",
        date: "2026-12-01",
    }];
    let Err(report) = verify_against_ledger(Preset::Standard, &clean_keymap, &chains, &stale_entry)
    else {
        panic!("expected stale ledger entry to fail the oracle");
    };
    assert_eq!(report.unendorsed, Vec::<String>::new());
    assert_eq!(report.stale.len(), 1);
}

/// Stroke identity pin (D-10): the oracle mirrors `stroke.rs` normalization
/// verbatim — chorded uppercase folds onto `Ctrl+Shift+<lower>`, bare
/// `Shift+<lower>` folds onto `<UPPER>`, while unshifted chorded letters and
/// named-key shifts stay distinct (zero false greens, zero false positives).
#[test]
fn oracle_respects_stroke_identity_folding() {
    let chains = all_reachable_chains();

    // Chorded case-fold: `Ctrl+Q` ≡ `Ctrl+Shift+q` => exact shadow detected.
    let chorded_alias = synthetic_keymap(&[
        (ActionId::AppExit, ContextId::Global, &["Ctrl+Shift+q"]),
        (ActionId::HabitQuotaEdit, ContextId::Today, &["Ctrl+Q"]),
    ]);
    assert!(
        verify_against_ledger(Preset::Standard, &chorded_alias, &chains, &[]).is_err(),
        "Ctrl+Q must fold onto Ctrl+Shift+q and trigger an exact shadow"
    );

    // Bare printable shift-fold: `Shift+a` ≡ `A` => exact shadow detected.
    let bare_shift_alias = synthetic_keymap(&[
        (ActionId::ModeInsert, ContextId::ViNormal, &["A"]),
        (
            ActionId::ReminderRuleAdd,
            ContextId::TaskDetail,
            &["Shift+a"],
        ),
    ]);
    assert!(
        verify_against_ledger(Preset::Vi, &bare_shift_alias, &chains, &[]).is_err(),
        "Shift+a must fold onto A and trigger an exact shadow"
    );

    // Distinct identities: unshifted `Ctrl+q` ≠ `Ctrl+Shift+q`, and named
    // `Shift+F10` ≠ `F10` => clean pass.
    let distinct = synthetic_keymap(&[
        (ActionId::AppExit, ContextId::Global, &["Ctrl+Shift+q"]),
        (ActionId::HabitQuotaEdit, ContextId::Today, &["Ctrl+q"]),
        (ActionId::AppHelp, ContextId::Global, &["F10"]),
        (ActionId::RowMenu, ContextId::Today, &["Shift+F10"]),
    ]);
    assert!(
        verify_against_ledger(Preset::Standard, &distinct, &chains, &[]).is_ok(),
        "distinct shift identities must not raise false shadows"
    );
}

/// Saturation gate red-path fixture (D-10): proves the gate rejects (a) an
/// unrecorded allocation on a free letter, (b) an extra allocation on an
/// already-saturated 26/26 preset, and (c) a stale free-set after freeing a
/// letter — all on throwaway fixtures without breaking the real table.
#[test]
fn saturation_gate_rejects_unrecorded_ctrl_shift_allocation() {
    // (a) Claiming a free letter (`Ctrl+Shift+x`) without updating the spec.
    let mut claimed_free = Keymap::from_preset(Preset::Standard);
    claimed_free.insert(
        ActionId::TaskEffortClear,
        ContextId::Board,
        stroke::parse_sequence(["Ctrl+Shift+x"]).expect("parses"),
    );
    let err = verify_ctrl_shift_saturation(Preset::Standard, &claimed_free, &CTRL_SHIFT_SPECS[0])
        .expect_err("claiming free x without updating spec must fail");
    assert!(matches!(
        err,
        SaturationError::UnrecordedAllocation { ref newly_bound, .. } if newly_bound == &['x']
    ));

    // (b) Saturated 26/26 preset receives one more Ctrl+Shift+<letter> row on
    //     an already-occupied letter in a sibling context.
    let saturated_spec = SaturationSpec {
        preset: Preset::Standard,
        free_letters: &[],
        binding_count: CTRL_SHIFT_SPECS[0].binding_count + 1,
    };
    assert!(
        verify_ctrl_shift_saturation(Preset::Standard, &claimed_free, &saturated_spec).is_ok(),
        "baseline saturated fixture matches"
    );
    let mut overflow = claimed_free;
    overflow.insert(
        ActionId::BoardSelect,
        ContextId::Today,
        stroke::parse_sequence(["Ctrl+Shift+g"]).expect("parses"),
    );
    let err = verify_ctrl_shift_saturation(Preset::Standard, &overflow, &saturated_spec)
        .expect_err("growing a saturated 26/26 map must fail");
    assert!(matches!(
        err,
        SaturationError::SaturatedAllocationGrowth {
            expected_rows,
            actual_rows,
            ..
        } if actual_rows == expected_rows + 1
    ));

    // (c) Stale free-set when a previously-bound letter becomes free.
    let empty = Keymap::default();
    let err = verify_ctrl_shift_saturation(Preset::Standard, &empty, &CTRL_SHIFT_SPECS[0])
        .expect_err("stale free-set must fail");
    assert!(matches!(err, SaturationError::StaleFreeSet { .. }));
}

#[test]
fn sibling_lint_reports_view_contradiction() {
    let chains = all_reachable_chains();
    let keymap = synthetic_keymap(&[
        (ActionId::HabitLog, ContextId::Today, &["Ctrl+Shift+l"]),
        (ActionId::LabelManage, ContextId::Board, &["Ctrl+Shift+l"]),
    ]);
    let pairs = sibling_context_pairs(&keymap, &chains);
    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0].first_action, ActionId::HabitLog);
    assert_eq!(pairs[0].second_action, ActionId::LabelManage);
}
