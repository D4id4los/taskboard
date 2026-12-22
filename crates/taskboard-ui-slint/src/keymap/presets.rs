// SPDX-License-Identifier: AGPL-3.0-only

//! The three shipped keymap presets (chunk decision D8, design §5.4,
//! Q14): `standard` (CUA), `emacs` (C-x prefix families, source-
//! editor-authentic), and `vi` (normal-mode home-row motions, modes
//! as contexts). All three ship at core-verb coverage — no preset is
//! a second-class citizen, enforced by the contract tests in
//! [`crate::keymap`] (D21), not by this table.
//!
//! The exact strokes are a session-tunable draft: retuning re-runs
//! the contract tests and regenerates the keymap snapshots.

use crate::actions::{ActionId, ContextId};

/// A shipped preset. Serde naming lives app-side (the config enum);
/// this is the binding data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Preset {
    #[default]
    Standard,
    Emacs,
    Vi,
}

impl Preset {
    /// The stable config/snapshot name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Emacs => "emacs",
            Self::Vi => "vi",
        }
    }

    /// The binding table: `(action, binding context, stroke
    /// spellings)`. Two rows may share `(action, context)` — that is
    /// the alternates shape (D7, e.g. emacs `menu.dismiss`). Row
    /// order is the resolver's chain-order contract — the shared
    /// window-local blocks chain at each preset's textual position
    /// (the C-5 precedence pin depends on the order).
    #[must_use]
    pub fn rows(self) -> Vec<(ActionId, ContextId, &'static [&'static str])> {
        match self {
            Self::Standard => chained(&[
                STANDARD_S0,
                HABIT_TODAY_ROWS,
                ROW_MENU_ROWS,
                STANDARD_S0B,
                LABELS_CONTROL_WALK_ROWS,
                BOARD_COLOUR_CONTROL_WALK_ROWS,
                STANDARD_S1,
                CONTROL_WALK_ROWS,
                CONTROL_WALK_SETTINGS_ROWS,
                STANDARD_S2,
                ALT_AXIS_ROWS,
                INSERT_AXIS_ROWS,
                TRACK_ENTRIES_ROWS,
                REVIEW_WALK_ROWS,
                REVIEW_WALK_STAGE_ROWS,
                STANDARD_S4,
                ALARM_WINDOW_ROWS,
                NOTIFICATION_ROWS,
                MODAL_DISMISS_ROWS,
                MENU_SUBMENU_ROWS,
            ]),
            Self::Emacs => chained(&[
                EMACS_S0,
                HABIT_TODAY_ROWS,
                ROW_MENU_ROWS,
                EMACS_S0B,
                LABELS_CONTROL_WALK_ROWS,
                BOARD_COLOUR_CONTROL_WALK_ROWS,
                EMACS_S1,
                EMACS_ALT_QUARTET_ROWS,
                EMACS_INSERT_QUARTET_ROWS,
                ALT_AXIS_ROWS,
                INSERT_AXIS_ROWS,
                REVIEW_WALK_STAGE_ROWS,
                ALARM_WINDOW_ROWS,
                NOTIFICATION_ROWS,
                EMACS_MODAL_DISMISS_ROWS,
                MODAL_DISMISS_ROWS,
                MENU_SUBMENU_ROWS,
            ]),
            Self::Vi => chained(&[
                VI_S0,
                HABIT_TODAY_ROWS,
                ROW_MENU_ROWS,
                VI_S0B,
                CONTROL_WALK_ROWS,
                VI_S1,
                CONTROL_WALK_SETTINGS_ROWS,
                VI_S2,
                VI_PLAN_BOX_ROWS,
                TRACK_ENTRIES_ROWS,
                REVIEW_WALK_ROWS,
                REVIEW_WALK_STAGE_ROWS,
                VI_S4,
                ALARM_WINDOW_ROWS,
                NOTIFICATION_ROWS,
                VI_S6,
                LABELS_CONTROL_WALK_ROWS,
                BOARD_COLOUR_CONTROL_WALK_ROWS,
                MODAL_DISMISS_ROWS,
                MENU_SUBMENU_ROWS,
            ]),
        }
    }

    /// The contexts this preset declares as masking (D11): walks that
    /// reach them stop. `ViInsert` deliberately shadows without
    /// masking (Ctrl-chords keep working while typing).
    #[must_use]
    pub const fn masks(self) -> &'static [ContextId] {
        // Every shipped preset masks below the open menu and the open
        // search palette (#348): both are modal surfaces; `ViInsert`
        // shadows without masking (D11).
        let _ = self;
        &[
            ContextId::Menu,
            ContextId::Palette,
            ContextId::FocusMode,
            ContextId::TrackEntries,
            ContextId::Labels,
            ContextId::ReviewWalk,
            ContextId::RecurEditor,
            ContextId::ExportDialog,
            ContextId::HabitHistory,
            ContextId::HabitQuota,
            // The timer setter popover (#2111, operator ruling
            // 2026-12-21 option B): a total mask like `HabitQuota` —
            // while the panel holds, no key reaches the view beneath
            // it; the panel's own keys ride the pre-resolver arms and
            // the focused stops' raw-key halves.
            ContextId::TimerSetter,
            // The habit pause editor (#2150, operator ruling
            // 2026-12-21 option 1): a total mask like `HabitQuota` —
            // while the editor holds, no key reaches the view beneath
            // it; the editor's own keys ride the pre-resolver arms and
            // the focused stops' raw-key halves.
            ContextId::HabitPause,
            // The habit create form (#2150, operator ruling
            // 2026-12-21 option 1): a total mask like `HabitQuota` —
            // while the form holds, no key reaches the view beneath
            // it; the form's own keys ride the pre-resolver arms and
            // the focused stops' raw-key halves.
            ContextId::HabitCreate,
            // The series pause editor (#2154, operator ruling
            // 2026-12-21 — the fielded-popover type rule): a total
            // mask like `HabitQuota` — while the editor holds, no
            // key reaches the detail beneath it; the editor's own
            // keys ride the pre-resolver arms and the focused stops'
            // raw-key halves.
            ContextId::SeriesPause,
            // The capture dialog (#2157, operator ruling 2026-12-21
            // — the fielded-popover type rule's fourth member): a
            // total mask like `HabitQuota` — while the dialog holds,
            // no key reaches the surface beneath it; the dialog's
            // own keys ride the monopoly, the walk pair, and the
            // focused stops' raw-key halves.
            ContextId::CaptureDialog,
            // The due/scheduled date editors (#2158, operator ruling
            // 2026-12-21 — the fielded-popover type rule, Decision
            // 55): a total mask like `HabitQuota` — while the
            // `Flow::EditDate` editor holds, no key reaches the
            // surface beneath it; the editor's own keys ride the
            // field's raw-key half and the picker-phase grammar (the
            // head's `DatePicker` completion), and the mask's Escape
            // rung is the clean-close ladder's funnel.
            ContextId::DateEditor,
            // The full habit editor (#1780): a total mask like
            // `HabitHistory` — while the variant mounts as the
            // TaskDetail root, the editor's own dismiss binding heads
            // the ladder (the fields' `ViInsert` masked).
            ContextId::HabitEditor,
            ContextId::BoardColorPick,
            ContextId::UndoPicker,
            // The cascade confirm overlay (#700 chunk 2): non-flow
            // modal masking like `HabitHistory` / `UndoPicker`.
            ContextId::CascadeConfirm,
            // The alarm window (T-22, #805): a total mask like the
            // other modal surfaces — while the window holds, it owns
            // the keyboard exactly as a modal should (the window's
            // own key grammar consumes; nothing underneath fires).
            ContextId::AlarmWindow,
            // The armed editor's editor-Normal mask (M3b-3c, #691):
            // the vi description editor resting at Normal is a total
            // mask like the menu — the ladder letters are consumed
            // ahead of the resolver, and the vi-Normal app grammar
            // (`Z Q` quit, `:` menu, `u` undo) must not leak into
            // editor-Normal.
            ContextId::EditorNormal,
        ]
    }
}

/// The labels overlay's Tab/Shift+Tab walk pair (all presets).
const LABELS_CONTROL_WALK_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (ActionId::NavNextControl, ContextId::Labels, &["Tab"]),
    (ActionId::NavPrevControl, ContextId::Labels, &["Shift+Tab"]),
];

/// The board colour strip's Tab/Shift+Tab walk pair (all presets;
/// #1446, the labels pair's twin): the strip's mask context carries
/// the walk rows in its own head so the masked walk reaches the
/// assembly's four stops (the entry field is not a native tab stop —
/// the #1203 grammar). No new `ActionId` (the plan's law): the ids are
/// the control walk's own.
const BOARD_COLOUR_CONTROL_WALK_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (
        ActionId::NavNextControl,
        ContextId::BoardColorPick,
        &["Tab"],
    ),
    (
        ActionId::NavPrevControl,
        ContextId::BoardColorPick,
        &["Shift+Tab"],
    ),
];

/// The habit family's Today-context rows (all presets — the O-8
/// parity law, D4/D7 + HF1/W-11 + W-5): the chunk-8 reorder pair and
/// arm/undo keys, the HF1 skip/pause/resume trio, and the W-5 inline
/// quota edit. The per-preset `HabitCreate` opener keeps its own
/// preset-specific comment upstream of this block.
const HABIT_TODAY_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    // Chunk 8 (D4/D7, #934): keyboard reorder through the chunk-6
    // one-shot pair — the row-scoped movement grammar; Today's
    // shifted arrows are free (the board's shift-walk selection
    // extension is Board-scoped) and the arrows' shift-fold leniency
    // covers printable rows only, so the shifted arrows reach the
    // keymap intact. The arm/undo keys are the free chords (the
    // chunk-1 case-law spelling).
    (ActionId::HabitMoveUp, ContextId::Today, &["Shift+Up"]),
    (ActionId::HabitMoveDown, ContextId::Today, &["Shift+Down"]),
    (
        ActionId::HabitConvertArm,
        ContextId::Today,
        &["Ctrl+Shift+c"],
    ),
    (ActionId::HabitUndoLog, ContextId::Today, &["Ctrl+Shift+u"]),
    // HF1 (W-11, #955/#958): the skip/pause/resume trio — Today
    // context rows in every preset (the O-8 parity law; the free
    // Ctrl+Shift chords, the chunk-1 case-law spelling).
    (ActionId::HabitSkip, ContextId::Today, &["Ctrl+Shift+o"]),
    (ActionId::HabitPause, ContextId::Today, &["Ctrl+Shift+y"]),
    (ActionId::HabitResume, ContextId::Today, &["Ctrl+Shift+w"]),
    // The inline quota edit (W-5/O-8, #961; re-keyed by wave-1 D-5,
    // #1627): the focused row's key twin of the phrase click — one
    // stroke across all three presets (the O-8 parity law). The old
    // `Ctrl+Shift+q` shadowed Global `AppExit` in Standard's
    // `[Today, ViNormal, Global]` chain (making quit unreachable from
    // Today and firing the quota popover on a quit attempt). Moving to
    // `Ctrl+Alt+q` joins the ratified `Ctrl+Alt` secondary-opener
    // family beside `HabitLog` (`l`), `HabitScheduleEdit` (`d`), and
    // `HabitReminderEdit` (`e`) — mnemonic preserved, chain-verified
    // free in every chain of every preset, and `Ctrl+Shift+q` reaches
    // Global `AppExit` from Today again.
    (ActionId::HabitQuotaEdit, ContextId::Today, &["Ctrl+Alt+q"]),
    // HF3 (W-11, US-7/S1, O-8 parity): the history opener is bound in
    // every preset (the no-second-class gate) — the Today-context
    // chord is free (Ctrl+Shift+t is ViewToday's global row; the
    // Today chain resolves Today first, so no shadow).
    (ActionId::HabitHistory, ContextId::Today, &["Ctrl+Shift+i"]),
    // US-8 (W-9, #1057, O-8 parity): the streak-repair chord — the
    // focused habit's key twin of the card strip's repair button
    // (click ≡ key through the shared one-shot mint). The Today
    // chain's `d` was free in every preset; the case-law spelling.
    (ActionId::HabitRepair, ContextId::Today, &["Ctrl+Shift+d"]),
    // D3a (W-5, #1202 — the accepted R-5 supersession; re-keyed by
    // the wave-1 D-6 move, #1630): the focused row's log chord — the
    // HabitQuotaEdit key's precedent (a section-scoped id routing
    // over the walk cursor via ctx.habit_target; no per-row dispatch
    // bypass). The old `Ctrl+Shift+l` was double-booked: LabelManage
    // binds the identical chord at Board and TaskDetail, and Today
    // and Board are sibling views — the same chord logged a habit in
    // one and opened labels in the other. HabitLog (the younger row)
    // moves to `Ctrl+Alt+l`, the ratified `Ctrl+Alt` secondary-opener
    // family (the l mnemonic survives); chain-verified free in every
    // chain of every preset. LabelManage keeps `Ctrl+Shift+l`, and
    // the chord frees at Today.
    (ActionId::HabitLog, ContextId::Today, &["Ctrl+Alt+l"]),
    // The smart habit-tracking toggle's dedicated `Ctrl+F10` row
    // RETIRED with the wave-1 D-1 unification (keymap wave 1 chunk 2,
    // #1626): the toggle's chord is the task toggle's row in all four
    // card contexts (`Ctrl+F9` / emacs `C-c i` / vi `c`) and the
    // adapter flips the dispatched id to `HabitTrackToggle` under a
    // habit walk landing at Today — one chord, one verb, both row
    // kinds (the R-8 move-pair flip's mirror; the verb survives, the
    // C-5 rule).
    // The editor's schedule/reminder openers (keymap wave 1 chunk 2,
    // D-9, #1632): the seven-verb family's openers become
    // keyboard-reachable — Today-context rows in every preset (the
    // O-8 parity law). They take the RATIFIED `Ctrl+Alt`
    // secondary-opener family (the acceptance's recorded home for
    // second-tier openers; the `Ctrl+Shift+<letter>` space is
    // saturated — audit §7 — and its two free identities are D-5's
    // and D-8's). d = days/weekday-picker anchor, e = reminder edit;
    // both route the shared `HabitEdit` effect over the walk cursor's
    // subject (the click ≡ key law). Chain-verified free in every
    // chain of every preset (the family's only other `Ctrl+Alt`
    // occupants are `Ctrl+Alt+l` at Today and `Ctrl+Alt+m` at Board —
    // distinct strokes, no contact).
    (
        ActionId::HabitScheduleEdit,
        ContextId::Today,
        &["Ctrl+Alt+d"],
    ),
    (
        ActionId::HabitReminderEdit,
        ContextId::Today,
        &["Ctrl+Alt+e"],
    ),
    // D3a (W-16, #1202 — the keyboard-first law, docs/ux_planning.org
    // §2.7): the row activation is the TaskEdit twin. The single
    // Return row at Today serves the widened walk's BOTH row kinds —
    // over a habit landing it routes `HabitEdit`; over a task landing
    // the adapter's cursor-aware fall-through opens the task editor
    // through the landed Activate shape (the rule-cursor activation's
    // parity law: the cursor is a pointer, not a new verb family).
    // The superseded per-kind rows (standard/emacs `(TaskEdit, Today,
    // Return)`) retired with the semantics preserved — no verb lost,
    // the C-5 rule (a collision moves the spelling, never drops the
    // row; here the collision was the twins', and one shared row +
    // subject-aware dispatch keeps every verb bound).
    (ActionId::HabitEdit, ContextId::Today, &["Return"]),
];

/// The focused row's context-menu opener (US-7, W-8, #1032): the row
/// right-click's keyboard twin, bound in the Board and Today contexts
/// of every preset (the O-8 parity law; the shared block rides each
/// preset's chain after the habit rows). Shift+F10 — the CUA
/// context-menu convention — is a named-key row, free in both
/// contexts of all three presets (the clock pair's F10 binds in the
/// view contexts without the shift; the named-key identity keeps the
/// shift bit distinct).
const ROW_MENU_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (ActionId::RowMenu, ContextId::Board, &["Shift+F10"]),
    (ActionId::RowMenu, ContextId::Today, &["Shift+F10"]),
];

/// The control walk's Tab/Shift+Tab pairs over the four view contexts (the standard/vi letter) — the Settings pair chains separately where each preset's textual position puts it.
const CONTROL_WALK_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (ActionId::NavNextControl, ContextId::Today, &["Tab"]),
    (ActionId::NavPrevControl, ContextId::Today, &["Shift+Tab"]),
    (ActionId::NavNextControl, ContextId::Board, &["Tab"]),
    (ActionId::NavPrevControl, ContextId::Board, &["Shift+Tab"]),
    (ActionId::NavNextControl, ContextId::StackDetail, &["Tab"]),
    (
        ActionId::NavPrevControl,
        ContextId::StackDetail,
        &["Shift+Tab"],
    ),
    (ActionId::NavNextControl, ContextId::TaskDetail, &["Tab"]),
    (
        ActionId::NavPrevControl,
        ContextId::TaskDetail,
        &["Shift+Tab"],
    ),
];

/// The Settings control-walk pair (vi's textual position differs from standard's).
const CONTROL_WALK_SETTINGS_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (ActionId::NavNextControl, ContextId::Settings, &["Tab"]),
    (
        ActionId::NavPrevControl,
        ContextId::Settings,
        &["Shift+Tab"],
    ),
];

/// The time-entries overlay's ladder + walk (the standard/vi letter).
const TRACK_ENTRIES_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (
        ActionId::TaskTrackEntryDismiss,
        ContextId::TrackEntries,
        &["Escape"],
    ),
    (ActionId::NavNextControl, ContextId::TrackEntries, &["Tab"]),
    (
        ActionId::NavPrevControl,
        ContextId::TrackEntries,
        &["Shift+Tab"],
    ),
];

/// The review walk's cursor/back rows (the standard/vi letter).
const REVIEW_WALK_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (ActionId::ReviewWalkCursorUp, ContextId::ReviewWalk, &["Up"]),
    (
        ActionId::ReviewWalkCursorDown,
        ContextId::ReviewWalk,
        &["Down"],
    ),
    (ActionId::ReviewWalkBack, ContextId::ReviewWalk, &["Escape"]),
];

/// The review walk's stage verbs (#1393, D2): one shared block wired
/// into all three presets' chains (emacs carries its cursor rows in
/// `EMACS_S1`, so the stage rows ride a sibling shared block rather
/// than growing this one — no existing row moves, the C-5 rule).
/// Every spelling is non-printable and absent from both editor
/// tables, so each is stage-proof beside the walk's Prompts-stage
/// reflection field. `ReviewAbortAccept`/`ReviewAbortDismiss` get NO
/// row — the armed Return/Escape grammar stands (a second address
/// for one semantics is what the O-8 law forbids).
const REVIEW_WALK_STAGE_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    // The File-to picker's horizontal axis — free in the masking
    // walk context (no Left/Right rows there) and meaningful exactly
    // while the picker is armed on the cursor row, where no field
    // holds focus.
    (
        ActionId::ReviewFileTargetPrev,
        ContextId::ReviewWalk,
        &["Left"],
    ),
    (
        ActionId::ReviewFileTargetNext,
        ContextId::ReviewWalk,
        &["Right"],
    ),
    // The app-wide Alt+Left = "back" convention applied inside the
    // masking walk context, where the Global row is unreachable (no
    // collision); Alt is never caret, never printable.
    (
        ActionId::ReviewWalkPrev,
        ContextId::ReviewWalk,
        &["Alt+Left"],
    ),
    // The planner mnemonic — the same spelling as `ViewPlanNextDay`'s
    // Global row, unreachable in the walk (masked), and not an editor
    // command, so field-safe.
    (
        ActionId::ReviewWalkPlanner,
        ContextId::ReviewWalk,
        &["Ctrl+Shift+p"],
    ),
    // The arm verb joins the Alt family rather than stealing a caret
    // key (`Ctrl+a` is the emacs LineStart in-field); free app-wide.
    (ActionId::ReviewAbortArm, ContextId::ReviewWalk, &["Alt+a"]),
];

/// The alarm window's local grammar (all presets, the r5 letter).
const ALARM_WINDOW_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (ActionId::MenuPrevious, ContextId::AlarmWindow, &["Up"]),
    (ActionId::MenuNext, ContextId::AlarmWindow, &["Down"]),
    (ActionId::AlarmDismiss, ContextId::AlarmWindow, &["d"]),
    (ActionId::AlarmSnooze, ContextId::AlarmWindow, &["s"]),
    (ActionId::AlarmCancel, ContextId::AlarmWindow, &["c"]),
    (ActionId::MenuDismiss, ContextId::AlarmWindow, &["Escape"]),
];

/// The notification surface's grammar (all presets; the focus-restoration plan US-6/W-6, D-N1).
const NOTIFICATION_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (
        ActionId::MenuPrevious,
        ContextId::NotificationSurface,
        &["Up"],
    ),
    (
        ActionId::MenuNext,
        ContextId::NotificationSurface,
        &["Down"],
    ),
    (
        ActionId::MenuDismiss,
        ContextId::NotificationSurface,
        &["Escape"],
    ),
    (
        ActionId::NotificationDismiss,
        ContextId::NotificationSurface,
        &["d"],
    ),
    (
        ActionId::NotificationDone,
        ContextId::NotificationSurface,
        &["e"],
    ),
    (
        ActionId::NotificationSnooze,
        ContextId::NotificationSurface,
        &["s"],
    ),
    (
        ActionId::NotificationMute,
        ContextId::NotificationSurface,
        &["m"],
    ),
    (
        ActionId::NotificationCancel,
        ContextId::NotificationSurface,
        &["c"],
    ),
    (
        ActionId::NotificationTrackStart,
        ContextId::NotificationSurface,
        &["t"],
    ),
    (
        ActionId::NotificationOpen,
        ContextId::NotificationSurface,
        &["o"],
    ),
];

/// Modal dismissal rows shared by all three presets (#1742, #1743, #1744,
/// #1745): each masking modal binds raw `Escape` in its head context so
/// dismissal never falls through to an unreachable masked tail.
const MODAL_DISMISS_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    // #1742: `ContextId::RecurEditor` masks `ViInsert`/`Global`, so raw
    // Escape must be bound directly in the head context.
    (ActionId::ModeNormal, ContextId::RecurEditor, &["Escape"]),
    // #2157: `ContextId::CaptureDialog` masks `ViInsert`/`Global` while
    // the capture dialog holds — the head row re-binds the EXISTING
    // discard route (`ModeNormal` → the funnel's `close_capture`)
    // inside the mask; without it the masked dialog would be
    // inescapable by keyboard (the reachability inventory enforces
    // the row — its HARNESS_EXEMPTIONS ledger is empty).
    (ActionId::ModeNormal, ContextId::CaptureDialog, &["Escape"]),
    // #1743: `ContextId::HabitHistory` masks underlying views while the
    // habit history dialog is mounted.
    (ActionId::MenuDismiss, ContextId::HabitHistory, &["Escape"]),
    // #1744: `ContextId::HabitQuota` masks underlying Today bindings while
    // the habit quota popover is mounted.
    (ActionId::MenuDismiss, ContextId::HabitQuota, &["Escape"]),
    // #1780: `ContextId::HabitEditor` masks the mounted editor's fields'
    // `ViInsert` while the full habit editor mounts as the TaskDetail
    // root.
    (ActionId::MenuDismiss, ContextId::HabitEditor, &["Escape"]),
    // #700 chunk 2: `ContextId::CascadeConfirm` masks the settings
    // bindings while the account-removal overlay holds.
    (
        ActionId::MenuDismiss,
        ContextId::CascadeConfirm,
        &["Escape"],
    ),
    // #1745: `ContextId::BoardColorPick` masks underlying Board bindings
    // while the swatch strip is mounted.
    (
        ActionId::TaskMoveCancel,
        ContextId::BoardColorPick,
        &["Escape"],
    ),
    // M3b-3c (#691, R-2(a) 2026-12-04): the armed editor's
    // editor-Normal mask carries its own dismiss rung — the
    // second Escape discards through the existing `ModeNormal`
    // funnel (the mask arms vi-only; the row is shared data for
    // every preset's symmetry).
    (ActionId::ModeNormal, ContextId::EditorNormal, &["Escape"]),
    // #2158: `ContextId::DateEditor` masks `ViInsert`/`Global`, so raw
    // Escape must be bound directly in the head context (the
    // #1742 spelling). The row resolves the SAME `ModeNormal` funnel
    // the `ViInsert` twin routes to today, so the r4-D25 ladder's
    // step-back/clean-close semantics stay byte-equal.
    (ActionId::ModeNormal, ContextId::DateEditor, &["Escape"]),
];

/// Emacs `Ctrl+g` modal dismissal alternates (#1742, #1743, #1744, #1745):
/// chained ahead of `MODAL_DISMISS_ROWS` in `Preset::Emacs` (the
/// `Menu`/`Palette` precedent).
const EMACS_MODAL_DISMISS_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (ActionId::ModeNormal, ContextId::RecurEditor, &["Ctrl+g"]),
    (ActionId::MenuDismiss, ContextId::HabitHistory, &["Ctrl+g"]),
    (ActionId::MenuDismiss, ContextId::HabitQuota, &["Ctrl+g"]),
    (ActionId::MenuDismiss, ContextId::HabitEditor, &["Ctrl+g"]),
    (
        ActionId::MenuDismiss,
        ContextId::CascadeConfirm,
        &["Ctrl+g"],
    ),
    (
        ActionId::TaskMoveCancel,
        ContextId::BoardColorPick,
        &["Ctrl+g"],
    ),
];

/// Arrow-key submenu navigation + Space toggle rows shared by all
/// three presets in `ContextId::Menu` (#1789, operator ruling
/// 2026-12-13). Scoped strictly to `ContextId::Menu` so `Palette`
/// and `FocusMode` text inputs never intercept Left/Right/Space.
const MENU_SUBMENU_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (ActionId::MenuSubmenuOpen, ContextId::Menu, &["Right"]),
    (ActionId::MenuLevelBack, ContextId::Menu, &["Left"]),
    (ActionId::MenuToggle, ContextId::Menu, &["Space"]),
];

/// The preset chain (the parts in the resolver's row order — the
/// chain-order contract; the shared window-local blocks sit at each
/// preset's textual position).
fn chained(
    parts: &[&'static [(ActionId, ContextId, &'static [&'static str])]],
) -> Vec<(ActionId, ContextId, &'static [&'static str])> {
    parts.iter().flat_map(|part| part.iter().copied()).collect()
}

/// `standard` — CUA conventions: arrows *are* this preset's
/// convention, Ctrl-chords for the global verbs.
static STANDARD_S0: &[(ActionId, ContextId, &[&str])] = &[
    // Global
    (ActionId::AppUndo, ContextId::Global, &["Ctrl+Shift+z"]),
    (ActionId::AppRedo, ContextId::Global, &["Ctrl+y"]),
    // The picker entry (UF2, #353): the branches chord rides behind
    // the undo/redo pair; the vi preset stays chord-free (its
    // alphabet is dense — the menu row is the vi path, O-8's case
    // law: no forced chord where the alphabet objects).
    (
        ActionId::AppUndoBranches,
        ContextId::Global,
        &["Ctrl+Shift+e"],
    ),
    (ActionId::AppMenu, ContextId::Global, &["Ctrl+Shift+m"]),
    (ActionId::AppExit, ContextId::Global, &["Ctrl+Shift+q"]),
    (ActionId::AppSettings, ContextId::Global, &["Ctrl+,"]),
    // The status panel's open chord (#1194): the close twin is the
    // panel's Escape (the D28b shape); the open rides the
    // settings-opener's grammar, shifted off the taken `Ctrl+,`.
    (
        ActionId::StatusPanelOpen,
        ContextId::Global,
        &["Ctrl+Shift+,"],
    ),
    (ActionId::AppHelp, ContextId::Global, &["F1"]),
    (ActionId::CaptureQuick, ContextId::Global, &["Ctrl+Shift+k"]),
    (
        ActionId::PaletteSearch,
        ContextId::Global,
        &["Ctrl+Shift+f"],
    ),
    // Focus mode (#496): one stroke from anywhere (the overlay is the
    // desktop's concentration affordance); the in-overlay rows use
    // the menu vocabulary — arrows, not j/k, for the same reason the
    // palette records (the panel has a text field), and the toggle
    // itself closes (Escape and the stroke both dismiss).
    (
        ActionId::FocusModeToggle,
        ContextId::Global,
        &["Ctrl+Shift+j"],
    ),
    // Chunk 10 (D11): the today jump is one stroke from anywhere, all
    // presets (P10's promise); view.inbox and task.due-today stay
    // menu-reachable without default strokes.
    (ActionId::ViewToday, ContextId::Global, &["Ctrl+Shift+t"]),
    // The inbox view jump (keymap wave 1 chunk 2, D-8, #1636): the
    // go-to cluster's second chord beside the today jump — the
    // chordless verb was the audit's sibling-asymmetry finding.
    // Chain-verified free in every chain of this preset (the
    // chorded-case fold lands on `Ctrl+v`, unbound here).
    (ActionId::ViewInbox, ContextId::Global, &["Ctrl+Shift+v"]),
    // The plan-next-day surface (#622, D-6): the one new binding —
    // the opener (toggle; the planner-context Escape row closes).
    (
        ActionId::ViewPlanNextDay,
        ContextId::Global,
        &["Ctrl+Shift+p"],
    ),
    // The review walk's opener (UX R-4 D-8, #804; unshadowed by wave-1
    // D-5, #1627): Global terminates every view chain, so TaskDetail's
    // old `SeriesEdit` (`Ctrl+Shift+r`) shadowed this row in the detail
    // chain. D-5 moved `SeriesEdit` to `Ctrl+Alt+r`, leaving
    // `Ctrl+Shift+r` unambiguous across every chain of this preset.
    (ActionId::ReviewOpen, ContextId::Global, &["Ctrl+Shift+r"]),
    (
        ActionId::ViewPlanNextDay,
        ContextId::PlanNextDay,
        &["Escape"],
    ),
    // The planner's pane-switch grammar (J3 R-5, round 9 chunk 9):
    // left/right flip the boxes ↔ pool focus; the arrows are free in
    // this context (the settings slider's raw-arrow ownership does
    // not reach the planner).
    (ActionId::NavFocusLeft, ContextId::PlanNextDay, &["Left"]),
    (ActionId::NavFocusRight, ContextId::PlanNextDay, &["Right"]),
    // The planner's vertical half (#1635, the wave-1 evidence-decided
    // rows): the bare arrows join their left/right siblings — the
    // five-view directional grammar's planner completion. The
    // interpretation table already reads the verticals (the K4
    // cursor's arm-and-walk over the focused pane's rows), so this is
    // a pure keymap parity gap. The Alt-axis spellings (#1257) remain
    // as the alternates; chain-verified free in this preset's planner
    // chain.
    (ActionId::NavFocusUp, ContextId::PlanNextDay, &["Up"]),
    (ActionId::NavFocusDown, ContextId::PlanNextDay, &["Down"]),
    // The plan-window box family (#1394, D1): the reorder twins join
    // the cross-preset "Shift along the walk axis acts on the focused
    // thing" grammar (the habit pair's spellings); Delete joins the
    // removal family. PlanCommitPlace gets NO row — the armed Return
    // stands (no second address for one semantics, the O-8 law). The
    // rows are PlanNextDay-scoped, free in this preset at the base.
    (
        ActionId::PlanBoxEarlier,
        ContextId::PlanNextDay,
        &["Shift+Up"],
    ),
    (
        ActionId::PlanBoxLater,
        ContextId::PlanNextDay,
        &["Shift+Down"],
    ),
    (ActionId::PlanRemoveBox, ContextId::PlanNextDay, &["Delete"]),
    (ActionId::NavNextView, ContextId::Global, &["Ctrl+PageDown"]),
    (ActionId::NavPrevView, ContextId::Global, &["Ctrl+PageUp"]),
    // Primary board-return chord (#1724: dead `Alt+Left` dropped — shadowed
    // by `NavFocusLeft` in every view context).
    (ActionId::NavFocusBoard, ContextId::Global, &["Alt+1"]),
    // Round 3 (D29, #231): the banner verbs' preset bindings —
    // snooze/bell (Ctrl+Shift+U avoided: the IBus unicode composer);
    // key-reachable exactly when a banner target is armed, NoTarget
    // without one (the typed machinery).
    (
        ActionId::ReminderSnooze,
        ContextId::Global,
        &["Ctrl+Shift+s"],
    ),
    (ActionId::ReminderMute, ContextId::Global, &["Ctrl+Shift+b"]),
    // Round 2 (D16): move-cancel is all-preset via Escape (Global);
    // the emacs C-g alternate lives in Board, never Global (the
    // exact-match-first resolution keeps `app.redo`'s C-g prefix
    // reachable everywhere the Board context is absent).
    (ActionId::TaskMoveCancel, ContextId::Global, &["Escape"]),
    // Board
    // The directional rows (J3 US-1, round 9 chunk 9): the arrows
    // ARE this preset's directional-focus keys (R-1); up/down
    // re-point the item walk (the same walk at Board — the table's
    // up/down body is FocusNext/Prev's), left/right are new (stack
    // step). Shift+Down/Up are the explicit extend rows (#875): the
    // named-key intercept stays as the fallback front for
    // base-glyph-delivering layouts — the route-level rows win
    // (the intercept returns before route, so exactly one front
    // fires; the seam test pins it).
    (ActionId::NavFocusLeft, ContextId::Board, &["Left"]),
    (ActionId::NavFocusRight, ContextId::Board, &["Right"]),
    (ActionId::NavFocusUp, ContextId::Board, &["Up"]),
    (ActionId::NavFocusDown, ContextId::Board, &["Down"]),
    (ActionId::NavExtendNext, ContextId::Board, &["Shift+Down"]),
    (ActionId::NavExtendPrev, ContextId::Board, &["Shift+Up"]),
    (ActionId::NavFirstItem, ContextId::Board, &["Ctrl+Home"]),
    (ActionId::NavLastItem, ContextId::Board, &["Ctrl+End"]),
    (ActionId::TaskComplete, ContextId::Board, &["Space"]),
    (ActionId::TaskReopen, ContextId::Board, &["Ctrl+Space"]),
    (ActionId::TaskCreate, ContextId::Board, &["N"]),
    (ActionId::StackCreate, ContextId::Board, &["S"]),
    (ActionId::TaskEdit, ContextId::Board, &["Return"]),
    (ActionId::TaskMove, ContextId::Board, &["M"]),
    (ActionId::TaskDelete, ContextId::Board, &["Delete"]),
    // Chunk 10 (D3/D11): the today view carries the same item walk and
    // task-verb strokes as the board (the D3 registry widenings made
    // them available; these rows make them resolvable).
    // The directional rows (J3 US-1, round 9 chunk 9): up/down
    // re-point the today item walk (the same walk); left/right are
    // the control-walk first cut (R-4).
    (ActionId::NavFocusLeft, ContextId::Today, &["Left"]),
    (ActionId::NavFocusRight, ContextId::Today, &["Right"]),
    (ActionId::NavFocusUp, ContextId::Today, &["Up"]),
    (ActionId::NavFocusDown, ContextId::Today, &["Down"]),
    (ActionId::NavFirstItem, ContextId::Today, &["Ctrl+Home"]),
    (ActionId::NavLastItem, ContextId::Today, &["Ctrl+End"]),
    (ActionId::TaskComplete, ContextId::Today, &["Space"]),
    (ActionId::TaskReopen, ContextId::Today, &["Ctrl+Space"]),
    // D3a (W-16): TaskEdit's Today Return row retired — the shared
    // HabitEdit row in HABIT_TODAY_ROWS owns the stroke now (the
    // widened walk's subject-aware dispatch opens the task editor
    // over a task landing; see the row's comment there).
    (ActionId::TaskMove, ContextId::Today, &["M"]),
    (ActionId::TaskDelete, ContextId::Today, &["Delete"]),
    // The today re-commit (UX R-4 D-8, #796): the bare mnemonic — the
    // round-10 D11 "menu-reachable without default strokes" note is
    // deliberately overturned (the accepted triage classed the
    // absence MAJOR: a today-re-commit verb living only in the
    // two-tier menu fails keyboard/mouse parity for the Today
    // surface's core loop).
    (ActionId::TaskDueToday, ContextId::Today, &["T"]),
    // Round 7 (D-7.2): the create form's opener — keyboard parity is
    // the accessibility ledger's demand, so all three presets carry
    // it (the habit family's deliberate exception).
    (ActionId::HabitCreate, ContextId::Today, &["Ctrl+Shift+h"]),
];

/// `standard` continued after the shared [`HABIT_TODAY_ROWS`] block.
static STANDARD_S0B: &[(ActionId, ContextId, &[&str])] = &[
    (ActionId::BoardNext, ContextId::Board, &["b"]),
    (ActionId::BoardPrevious, ContextId::Board, &["B"]),
    // The switcher flyout's opener (UX R-4 D-4, #794): the jump-to
    // mnemonic — a target-free stroke now opens the bar's flyout
    // (the b/B walk steps, Ctrl+Shift+g jumps).
    (ActionId::BoardSelect, ContextId::Board, &["Ctrl+Shift+g"]),
    (ActionId::BoardCreate, ContextId::Board, &["Ctrl+Shift+n"]),
    (ActionId::BoardRename, ContextId::Board, &["Ctrl+F2"]),
    // The color picker's opener (UX R-4 D-1, #791): the CUA function
    // sequence continues after F2's rename (the F3/F4 pickers'
    // precedent, one context over).
    (ActionId::BoardColorEdit, ContextId::Board, &["Ctrl+F3"]),
    // The empty-board preset (UX R-4 D-5, #795): the bare mnemonic —
    // free in this preset's Board context (verified against the
    // conflict contract); the dispatch gate makes a non-empty board
    // the typed no-op.
    (ActionId::BoardDefaultPreset, ContextId::Board, &["P"]),
    (
        ActionId::BoardDelete,
        ContextId::Board,
        &["Ctrl+Shift+Delete"],
    ),
    // Round 2 (D17/D18): Ctrl+Shift+arrows (not the design's
    // Ctrl+Alt-arrows — the GNOME/KDE workspace switch seizes those)
    // sit one modifier beside the width pair's Ctrl+arrows.
    (ActionId::StackNext, ContextId::Board, &["Ctrl+Shift+Right"]),
    (ActionId::StackPrev, ContextId::Board, &["Ctrl+Shift+Left"]),
    (ActionId::StackRename, ContextId::Board, &["F2"]),
    (ActionId::StackMove, ContextId::Board, &["Ctrl+Alt+m"]),
    (ActionId::StackDelete, ContextId::Board, &["Ctrl+Delete"]),
    // Round-1 chunk 2 (D18): the stack-width verbs share the CUA
    // Ctrl+arrows in the Board context.
    (ActionId::StackWider, ContextId::Board, &["Ctrl+Right"]),
    (ActionId::StackNarrower, ContextId::Board, &["Ctrl+Left"]),
    // StackDetail: the directional rows (J3 US-1, round 9 chunk 9) —
    // up/down re-point the item walk; left/right are the control walk.
    (ActionId::NavFocusLeft, ContextId::StackDetail, &["Left"]),
    (ActionId::NavFocusRight, ContextId::StackDetail, &["Right"]),
    (ActionId::NavFocusUp, ContextId::StackDetail, &["Up"]),
    (ActionId::NavFocusDown, ContextId::StackDetail, &["Down"]),
    (
        ActionId::NavFirstItem,
        ContextId::StackDetail,
        &["Ctrl+Home"],
    ),
    (ActionId::NavLastItem, ContextId::StackDetail, &["Ctrl+End"]),
    (ActionId::TaskCreate, ContextId::StackDetail, &["N"]),
    // TaskDetail: the item-walk member rows are RETIRED (J3 R-3,
    // 2026-11-19 — the subject walk is gone, census-dated) and the
    // directional rows (J3 US-1, round 9 chunk 9) take the detail's
    // keys: the CONTROL walk now (the degenerate ladder geometry is
    // the interpretation table's recorded reading). The title re-arm
    // keeps its F2.
    (ActionId::NavFocusLeft, ContextId::TaskDetail, &["Left"]),
    (ActionId::NavFocusRight, ContextId::TaskDetail, &["Right"]),
    (ActionId::NavFocusUp, ContextId::TaskDetail, &["Up"]),
    (ActionId::NavFocusDown, ContextId::TaskDetail, &["Down"]),
    // Round 3 (W-SM-d, F26): the title re-arm — F2, the CUA rename
    // convention, matching this preset's own `StackRename = F2`.
    (ActionId::TaskTitleEdit, ContextId::TaskDetail, &["F2"]),
    // The recurrence editor's opener (round-7 D-7.1; re-keyed by wave-1
    // D-5, #1627): moved off `Ctrl+Shift+r` — which shadowed Global
    // `ReviewOpen` inside `[TaskDetail, ViNormal, Global]` — onto
    // `Ctrl+Alt+r` (the ratified `Ctrl+Alt` secondary-opener family,
    // repeat mnemonic preserved). Chain-verified free in every chain of
    // this preset; `Ctrl+Shift+r` reaches Global `ReviewOpen` from
    // `TaskDetail` again.
    (ActionId::SeriesEdit, ContextId::TaskDetail, &["Ctrl+Alt+r"]),
    // The priority pickers (UX R-3 D-1, #788): F3/F4 — the CUA
    // sequence continues after F2's rename (free in this preset's
    // TaskDetail; verified against the conflict contract).
    (ActionId::TaskImportanceEdit, ContextId::TaskDetail, &["F3"]),
    (ActionId::TaskUrgencyEdit, ContextId::TaskDetail, &["F4"]),
    // The labels overlay's opener (UX R-3 D-2, #789): Ctrl+Shift+l — the
    // labels mnemonic, verified free in all three presets'
    // TaskDetail at this HEAD (stage-1 D-4's recorded check).
    (
        ActionId::LabelManage,
        ContextId::TaskDetail,
        &["Ctrl+Shift+l"],
    ),
    // The roster-only mount's stroke (tag-color plan D-7, US-2): the
    // same action carries the same mnemonic across its contexts.
    (ActionId::LabelManage, ContextId::Board, &["Ctrl+Shift+l"]),
    // The detail editors' shortcuts (keymap-parity plan US-3, D-1/D-4):
    // the CUA function sequence continues after F4's pickers — F5/F6
    // the date editors, F7 the description editor, F8 the rule add
    // (F1-F4 and F12 were bound; F5-F11 free in this preset).
    (ActionId::TaskDueEdit, ContextId::TaskDetail, &["F5"]),
    (ActionId::TaskScheduledEdit, ContextId::TaskDetail, &["F6"]),
    (
        ActionId::TaskDescriptionEdit,
        ContextId::TaskDetail,
        &["F7"],
    ),
    (ActionId::ReminderRuleAdd, ContextId::TaskDetail, &["F8"]),
    // --- J3 US-4/US-5, round 9 chunk 11 (the D-table rows; plan
    // .artifacts/plans/2026-11-19-taskdetail-shortcuts-plan.md §3.2),
    // amended by the wave-1 D-1 retirement (keymap wave 1 chunk 2,
    // #1626/#1625): the dedicated TaskTrackStart/TaskTrackStop rows
    // RETIRED preset-wide (the operator's 2026-11-29 ruling — keeping
    // start bound beside the smart toggle makes no sense; the stop
    // twins retire symmetrically, the toggle covers both halves) and
    // the ONE smart toggle binds in all four card contexts (R-8) with
    // subject-aware dispatch — over a habit walk landing at Today the
    // adapter flips the id to `HabitTrackToggle` (the retired
    // `Ctrl+F10` row's verb survives through the shared chord; the
    // R-8 move-pair flip's mirror). The detail's remaining Tab-only
    // verbs get strokes — Complete/Reopen mirror this preset's
    // Board/Today spellings, entries takes F12 (the only free F-key),
    // and `TaskEffortEdit` takes the free `Ctrl+e` (unshifted — distinct
    // from Global `AppUndoBranches` `Ctrl+Shift+e` per the R-6 case law;
    // `TaskEffortClear` moved to `Ctrl+Shift+x` in wave-1 D-5 below).
    (ActionId::TaskComplete, ContextId::TaskDetail, &["Space"]),
    (ActionId::TaskReopen, ContextId::TaskDetail, &["Ctrl+Space"]),
    (
        ActionId::TaskTrackToggle,
        ContextId::TaskDetail,
        &["Ctrl+F9"],
    ),
    (ActionId::TaskTrackToggle, ContextId::Board, &["Ctrl+F9"]),
    (
        ActionId::TaskTrackToggle,
        ContextId::StackDetail,
        &["Ctrl+F9"],
    ),
    (ActionId::TaskTrackToggle, ContextId::Today, &["Ctrl+F9"]),
    (ActionId::TaskTrackEntries, ContextId::TaskDetail, &["F12"]),
    // The history verb's unified chord (keymap wave 1 chunk 2, D-2,
    // #1638): `Ctrl+Shift+i` is the history verb in BOTH card
    // contexts — occupied at Today by HabitHistory, the same verb
    // post-unification (the habit row opens the heatmap dialog, this
    // row opens the entries overlay; the projection difference is a
    // surface choice, not a verb difference). F12 stays as the D7
    // alternate (the endorsed F-key ladder). Chain-verified free at
    // the detail in every preset.
    (
        ActionId::TaskTrackEntries,
        ContextId::TaskDetail,
        &["Ctrl+Shift+i"],
    ),
    // The detail delete row (keymap wave 1 chunk 2, D-7, #1631):
    // delete reaches the task detail in this preset's own delete
    // spelling (`Delete`, the Board/Today rows' spelling) — the
    // detail was the delete verb's one card context without a chord.
    // Chain-verified free at the detail.
    (ActionId::TaskDelete, ContextId::TaskDetail, &["Delete"]),
    (ActionId::TaskEffortEdit, ContextId::TaskDetail, &["Ctrl+e"]),
    // Re-keyed by wave-1 D-5 (#1627): the old `Ctrl+Shift+e` shadowed
    // Global `AppUndoBranches` in `[TaskDetail, ViNormal, Global]`
    // (making the branches picker unreachable from the detail view).
    // `Ctrl+Shift+x` takes the family's clear mnemonic (matching emacs
    // `C-c X`; vi keeps `F` beside `f` `TaskEffortEdit`, while `X` in vi
    // is `TaskUnschedule`), claims the final free `Ctrl+Shift+<letter>`
    // identity in Standard (saturation gate), and is chain-verified free
    // in every chain of this preset; `Ctrl+Shift+e` reaches Global
    // `AppUndoBranches` from `TaskDetail` again.
    (
        ActionId::TaskEffortClear,
        ContextId::TaskDetail,
        &["Ctrl+Shift+x"],
    ),
    // The series row's chords (US-11, W-12, #1067) and the
    // tracker-kind toggle (US-12, W-13, #1068): the parity remainder's
    // detail rows. The pause/resume spellings are the wave-1 D-3 move
    // (#1629): pause = `Ctrl+Shift+y`, resume = `Ctrl+Shift+w` — the
    // habit trio's exact scheme (HabitPause/HabitResume at Today),
    // so pause/resume no longer flips meaning one view away. The
    // chain replay verified `Ctrl+Shift+y` free in every chain of
    // every preset (occupied only at Today by HabitPause — the same
    // verb family), and `Ctrl+Shift+w` free at the detail once
    // SeriesPause vacates it. `Ctrl+Shift+u` freed at the detail
    // (Today's HabitUndoLog keeps it). The kind toggle's `Ctrl+Shift+k`
    // is identity-identical to Global `CaptureQuick` and intentionally
    // shadows it inside the detail chain — the context-precedence shadow
    // is the recorded D-5 cost (audit §5.3, ledgered in
    // `chain_oracle.rs`; `CaptureQuick` stays menu-reachable at detail
    // and chord-reachable everywhere else).
    (
        ActionId::SeriesPause,
        ContextId::TaskDetail,
        &["Ctrl+Shift+y"],
    ),
    (
        ActionId::SeriesResume,
        ContextId::TaskDetail,
        &["Ctrl+Shift+w"],
    ),
    (
        ActionId::TaskToggleTracker,
        ContextId::TaskDetail,
        &["Ctrl+Shift+k"],
    ),
    // US-10 (W-11, #1091): the rule cursor's disarm chord — free in
    // this preset's detail chain.
    (
        ActionId::RowCursorDisarm,
        ContextId::TaskDetail,
        &["Ctrl+Shift+a"],
    ),
    // The scheduled field's quick verbs (UX-R8 chunk-5 US-1/AC-5,
    // D-10): the CUA F-key family continues after F10 — F11 free in
    // this preset (F1-F10 and F12 were bound; verified). The
    // Ctrl+Shift+U fallback is avoided (the IBus unicode composer
    // precedent, the snooze note's rule); the shift-chord F11
    // continuation carries the clear twin.
    (ActionId::TaskScheduleToday, ContextId::Board, &["F11"]),
    (ActionId::TaskScheduleToday, ContextId::Today, &["F11"]),
    (
        ActionId::TaskScheduleToday,
        ContextId::StackDetail,
        &["F11"],
    ),
    (ActionId::TaskScheduleToday, ContextId::TaskDetail, &["F11"]),
    (
        ActionId::TaskScheduleTomorrow,
        ContextId::Board,
        &["Ctrl+F11"],
    ),
    (
        ActionId::TaskScheduleTomorrow,
        ContextId::Today,
        &["Ctrl+F11"],
    ),
    (
        ActionId::TaskScheduleTomorrow,
        ContextId::StackDetail,
        &["Ctrl+F11"],
    ),
    (
        ActionId::TaskScheduleTomorrow,
        ContextId::TaskDetail,
        &["Ctrl+F11"],
    ),
    (
        ActionId::TaskUnschedule,
        ContextId::Board,
        &["Ctrl+Shift+F11"],
    ),
    (
        ActionId::TaskUnschedule,
        ContextId::Today,
        &["Ctrl+Shift+F11"],
    ),
    (
        ActionId::TaskUnschedule,
        ContextId::StackDetail,
        &["Ctrl+Shift+F11"],
    ),
    (
        ActionId::TaskUnschedule,
        ContextId::TaskDetail,
        &["Ctrl+Shift+F11"],
    ),
    // The overlay's own context (D-2): the Escape ladder + the tab
    // walk (the entries-overlay's per-view row pattern).
    (
        ActionId::LabelOverlayDismiss,
        ContextId::Labels,
        &["Escape"],
    ),
    // The export dialog's Escape rung (the J2 export plan W-1's
    // close callback): the dialog context is a total mask; the
    // close dispatches nothing (US-1/AC-2).
    (
        ActionId::ExportDialogClose,
        ContextId::ExportDialog,
        &["Escape"],
    ),
];

static STANDARD_S1: &[(ActionId, ContextId, &[&str])] = &[
    // Menu
    (ActionId::MenuNext, ContextId::Menu, &["Down"]),
    (ActionId::MenuPrevious, ContextId::Menu, &["Up"]),
    (ActionId::MenuInvoke, ContextId::Menu, &["Return"]),
    (ActionId::MenuDismiss, ContextId::Menu, &["Escape"]),
    // UndoPicker (#1693, Batch 2a ruling 8b): the same CUA menu vocabulary.
    (ActionId::MenuNext, ContextId::UndoPicker, &["Down"]),
    (ActionId::MenuPrevious, ContextId::UndoPicker, &["Up"]),
    (ActionId::MenuInvoke, ContextId::UndoPicker, &["Return"]),
    (ActionId::MenuDismiss, ContextId::UndoPicker, &["Escape"]),
    // Palette (#348): the same CUA vocabulary as the menu; Return is
    // bound in the head context so the capture layer consumes it
    // before the field's `accepted` — Activate is jump-to.
    (ActionId::MenuNext, ContextId::Palette, &["Down"]),
    (ActionId::MenuPrevious, ContextId::Palette, &["Up"]),
    (ActionId::MenuInvoke, ContextId::Palette, &["Return"]),
    (ActionId::MenuDismiss, ContextId::Palette, &["Escape"]),
    // Focus mode (#496): the overlay's own context — Escape and the
    // toggle stroke close, arrows walk the switcher, Return starts
    // the selected task.
    (ActionId::FocusModeToggle, ContextId::FocusMode, &["Escape"]),
    (
        ActionId::FocusModeToggle,
        ContextId::FocusMode,
        &["Ctrl+Shift+j"],
    ),
    (ActionId::MenuNext, ContextId::FocusMode, &["Down"]),
    (ActionId::MenuPrevious, ContextId::FocusMode, &["Up"]),
    (ActionId::MenuInvoke, ContextId::FocusMode, &["Return"]),
    // D5: insert-mode exit — the same single key vi has (the insert
    // chain masks the view context; printables reach the field).
    (ActionId::ModeNormal, ContextId::ViInsert, &["Escape"]),
    // Round-1 chunk 3 (D28b): Escape closes the settings surface
    // (dialog semantics; the opener is the global Ctrl+, route).
    (ActionId::AppSettings, ContextId::Settings, &["Escape"]),
    (
        ActionId::StatusPanelOpen,
        ContextId::StatusPanel,
        &["Escape"],
    ),
    // The Settings directional rows are DELIBERATELY ABSENT in this
    // preset (J3 US-1 deviation, recorded 2026-11-19): the settings
    // pane's slider owns the raw arrows as its keyboard step
    // (the_slider_steps journey — a pointer-parity affordance the
    // arrows-as-directional plan did not anticipate); the settings
    // directional grammar rides emacs' chord rows, and the routed
    // NavFocus* ids still interpret as the control walk (the table's
    // Settings row stands).
    // Round 3 (D25): the control walk — Tab/Shift+Tab are the CUA
    // convention and were unbound in every context; the five view
    // contexts only (under insert the chain masks them and Tab stays
    // the fields' native traversal).
];

static STANDARD_S2: &[(ActionId, ContextId, &[&str])] = &[
    // Round 3 (D26): the scroll actions — PageDown/PageUp, the CUA
    // paging convention, in the five view contexts (never Global:
    // Global is chain-visible under insert and the page keys are
    // native text-field motions there).
    (ActionId::ViewScrollDown, ContextId::Today, &["PageDown"]),
    (ActionId::ViewScrollUp, ContextId::Today, &["PageUp"]),
    (ActionId::ViewScrollDown, ContextId::Board, &["PageDown"]),
    (ActionId::ViewScrollUp, ContextId::Board, &["PageUp"]),
    (
        ActionId::ViewScrollDown,
        ContextId::StackDetail,
        &["PageDown"],
    ),
    (ActionId::ViewScrollUp, ContextId::StackDetail, &["PageUp"]),
    (
        ActionId::ViewScrollDown,
        ContextId::TaskDetail,
        &["PageDown"],
    ),
    (ActionId::ViewScrollUp, ContextId::TaskDetail, &["PageUp"]),
    (ActionId::ViewScrollDown, ContextId::Settings, &["PageDown"]),
    (ActionId::ViewScrollUp, ContextId::Settings, &["PageUp"]),
    // Round 3 (D25): the picker keys — the CUA arrows and navigation on the DatePicker context (armed exactly while the grid holds focus). The time steppers stay button-only.
    (ActionId::PickerLeft, ContextId::DatePicker, &["Left"]),
    (ActionId::PickerRight, ContextId::DatePicker, &["Right"]),
    (ActionId::PickerUp, ContextId::DatePicker, &["Up"]),
    (ActionId::PickerDown, ContextId::DatePicker, &["Down"]),
    (
        ActionId::PickerPrevMonth,
        ContextId::DatePicker,
        &["PageUp"],
    ),
    (
        ActionId::PickerNextMonth,
        ContextId::DatePicker,
        &["PageDown"],
    ),
    (ActionId::PickerMonthStart, ContextId::DatePicker, &["Home"]),
    (ActionId::PickerMonthEnd, ContextId::DatePicker, &["End"]),
    (ActionId::PickerCommit, ContextId::DatePicker, &["Return"]),
    // The time-entries overlay (r4 chunk 10, D-TS2): the modal's own
    // three rows — the Escape ladder + the panel walk (the per-view
    // row pattern; pointer-driven otherwise, no preset binding for
    // the panel verbs).
];

/// The departure-axis row generator (#1257, D3): one shape, four
/// spellings — the macro is the single home of the row list (the
/// axis, its emacs home-row quartet, and their `ViInsert` twins
/// differ only in the spellings, never in the shape; the required
/// new-code duplication gate forbids a second copy). The `view` arm
/// walks the six directional contexts; the `insert` arm is the same
/// four directions in the `ViInsert` context (the in-field half).
macro_rules! departure_axis_rows {
    (view, $left:expr, $right:expr, $up:expr, $down:expr) => {
        &[
            (ActionId::NavFocusLeft, ContextId::Today, &[$left]),
            (ActionId::NavFocusRight, ContextId::Today, &[$right]),
            (ActionId::NavFocusUp, ContextId::Today, &[$up]),
            (ActionId::NavFocusDown, ContextId::Today, &[$down]),
            (ActionId::NavFocusLeft, ContextId::Board, &[$left]),
            (ActionId::NavFocusRight, ContextId::Board, &[$right]),
            (ActionId::NavFocusUp, ContextId::Board, &[$up]),
            (ActionId::NavFocusDown, ContextId::Board, &[$down]),
            (ActionId::NavFocusLeft, ContextId::StackDetail, &[$left]),
            (ActionId::NavFocusRight, ContextId::StackDetail, &[$right]),
            (ActionId::NavFocusUp, ContextId::StackDetail, &[$up]),
            (ActionId::NavFocusDown, ContextId::StackDetail, &[$down]),
            (ActionId::NavFocusLeft, ContextId::TaskDetail, &[$left]),
            (ActionId::NavFocusRight, ContextId::TaskDetail, &[$right]),
            (ActionId::NavFocusUp, ContextId::TaskDetail, &[$up]),
            (ActionId::NavFocusDown, ContextId::TaskDetail, &[$down]),
            (ActionId::NavFocusLeft, ContextId::Settings, &[$left]),
            (ActionId::NavFocusRight, ContextId::Settings, &[$right]),
            (ActionId::NavFocusUp, ContextId::Settings, &[$up]),
            (ActionId::NavFocusDown, ContextId::Settings, &[$down]),
            (ActionId::NavFocusLeft, ContextId::PlanNextDay, &[$left]),
            (ActionId::NavFocusRight, ContextId::PlanNextDay, &[$right]),
            (ActionId::NavFocusUp, ContextId::PlanNextDay, &[$up]),
            (ActionId::NavFocusDown, ContextId::PlanNextDay, &[$down]),
        ]
    };
    (insert, $left:expr, $right:expr, $up:expr, $down:expr) => {
        &[
            (ActionId::NavFocusLeft, ContextId::ViInsert, &[$left]),
            (ActionId::NavFocusRight, ContextId::ViInsert, &[$right]),
            (ActionId::NavFocusUp, ContextId::ViInsert, &[$up]),
            (ActionId::NavFocusDown, ContextId::ViInsert, &[$down]),
        ]
    };
}

/// The field-departing walk axis (#1257, D3): `Alt+<direction>` — a
/// parallel walk axis no text input ever consumes (no editor table
/// binds an Alt+direction; Slint's `TextInput` caret behaviour
/// consumes bare caret keys and printables only; every caret key
/// keeps its in-field meaning). One shared table for the Standard and
/// Emacs presets (the ladder's binding set is per preset — vi keeps
/// the Escape contract, no rows). The rows join the six view contexts
/// that carry directional rows; in those chains the context rows
/// shadow the Global `Alt+Left` board-return alternate (the C-5/D-5
/// shadow is the recorded cost — the primaries `Alt+1` / `C-x C-b` /
/// `g g` stand).
const ALT_AXIS_ROWS: &[(ActionId, ContextId, &[&str])] =
    departure_axis_rows!(view, "Alt+Left", "Alt+Right", "Alt+Up", "Alt+Down");

/// The chords-only emacs departure quartet (#1257, D3): `Alt+f`/`b` =
/// nav.focus-right/left, `Alt+n`/`p` = nav.focus-down/up — the
/// home-row twin of the [`ALT_AXIS_ROWS`] axis, the same six view
/// contexts, Emacs only (the source-editor-authentic preset gains the
/// Alt axis it never had). All four spellings are free app-wide and
/// in no editor table, so they depart focused text fields untouched.
const EMACS_ALT_QUARTET_ROWS: &[(ActionId, ContextId, &[&str])] =
    departure_axis_rows!(view, "Alt+b", "Alt+f", "Alt+p", "Alt+n");

/// The axis's in-field half (#1257, D3, the journey-oracle fix): a
/// focused text field flips the shell to `Mode::Insert` and the
/// insert chain replaces the view context — `[ViInsert, Global]` —
/// so the view-context rows above can never resolve while a field
/// holds focus. The same Alt spellings therefore bind in the
/// `ViInsert` context of the Standard and Emacs presets, where the
/// non-printable chord resolves past the field (no editor table
/// binds it; no caret behaviour claims it) and departs the field
/// along the walk. Vi carries no rows here — its Escape contract is
/// the insert-chain exit.
const INSERT_AXIS_ROWS: &[(ActionId, ContextId, &[&str])] =
    departure_axis_rows!(insert, "Alt+Left", "Alt+Right", "Alt+Up", "Alt+Down");

/// The quartet's in-field half (#1257, D3): the emacs Alt-letter
/// spellings in the `ViInsert` context, the same law as
/// [`INSERT_AXIS_ROWS`].
const EMACS_INSERT_QUARTET_ROWS: &[(ActionId, ContextId, &[&str])] =
    departure_axis_rows!(insert, "Alt+b", "Alt+f", "Alt+p", "Alt+n");

static STANDARD_S4: &[(ActionId, ContextId, &[&str])] = &[
    // The alarm window (T-22, #805): the walk + the three verbs, the
    // window-local grammar's registry mirror (the window's
    // FocusScope handles the same keys; the ids carry them in the
    // keymap contract).
];

/// `emacs` — default-emacs-authentic (the review's tmux standard):
/// `C-x C-c` exits, `C-h` is the help prefix, `M-x` is the command
/// surface, org-mode owns the `C-c` prefix for our domain verbs, and
/// navigation rides `C-n`/`C-p`.
static EMACS_S0: &[(ActionId, ContextId, &[&str])] = &[
    // Global
    (ActionId::AppExit, ContextId::Global, &["Ctrl+x", "Ctrl+c"]),
    (ActionId::AppUndo, ContextId::Global, &["Ctrl+x", "u"]),
    (ActionId::AppRedo, ContextId::Global, &["Ctrl+g", "Ctrl+/"]),
    (
        ActionId::AppUndoBranches,
        ContextId::Global,
        &["Ctrl+x", "b"],
    ),
    (ActionId::AppMenu, ContextId::Global, &["Alt+x"]),
    (ActionId::AppHelp, ContextId::Global, &["Ctrl+h"]),
    (ActionId::AppSettings, ContextId::Global, &["Ctrl+x", "c"]),
    // The status panel's open chord (#1194): the close twin is the
    // panel's Escape; the same mnemonic chord as the other presets —
    // a deliberate deviation from strict emacs grammar for
    // cross-preset consistency (this preset's settings opener is the
    // `Ctrl+x c` chain, not a comma chord).
    (
        ActionId::StatusPanelOpen,
        ContextId::Global,
        &["Ctrl+Shift+,"],
    ),
    (ActionId::CaptureQuick, ContextId::Global, &["Ctrl+c", "c"]),
    (ActionId::PaletteSearch, ContextId::Global, &["Ctrl+s"]),
    // Focus mode (#496): the CUA toggle chord (Ctrl+j is free in this
    // preset's Global — emacs' own C-j has no domain verb here).
    (
        ActionId::FocusModeToggle,
        ContextId::Global,
        &["Ctrl+Shift+j"],
    ),
    (ActionId::ViewToday, ContextId::Global, &["Ctrl+Shift+t"]),
    // The review walk's opener (UX R-4 D-8, #804): the C-c family's
    // free Ctrl+v second stroke (the scroll pair owns bare C-v/Alt-v
    // in the view contexts — the chord is unambiguous).
    (
        ActionId::ReviewOpen,
        ContextId::Global,
        &["Ctrl+c", "Ctrl+v"],
    ),
    // The inbox view jump (keymap wave 1 chunk 2, D-8, #1636): the
    // bare `v` second stroke forms the endorsed bare/chord family
    // beside review's `C-c Ctrl+v` (the accepted `C-c i`/`C-c C-i`
    // pairs' shape). The audit's `Ctrl+Shift+v` candidate folds onto
    // `Ctrl+v` — ViewScrollDown's row in every view chain — so the
    // chord would be dead on arrival (the design's audit
    // correction); chain-verified free.
    (ActionId::ViewInbox, ContextId::Global, &["Ctrl+c", "v"]),
    (ActionId::NavNextView, ContextId::Global, &["Ctrl+x", "]"]),
    (ActionId::NavPrevView, ContextId::Global, &["Ctrl+x", "["]),
    // The board-return chord (#1724): `Ctrl+x Ctrl+b` is Emacs's primary
    // (dead `Alt+Left` dropped — shadowed by `NavFocusLeft` in every view
    // context).
    (
        ActionId::NavFocusBoard,
        ContextId::Global,
        &["Ctrl+x", "Ctrl+b"],
    ),
    // Round 2 (D16): Escape cancels a move flow everywhere; the lone
    // C-g lives in Board only — over the Global context it is redo's
    // pending prefix (the resolver is exact-match-first, so a Global
    // C-g would make `app.redo` permanently unreachable).
    (ActionId::TaskMoveCancel, ContextId::Global, &["Escape"]),
    // Round 3 (D28): the double-C-g convention — the first C-g parks
    // as a pending prefix (of both C-g C-g and C-g C-/), the second
    // exactly resolves the cancel. Over the Board context the lone
    // C-g still cancels instantly (exact-match-first); from the
    // Today/TaskDetail chains the convention is the only C-g route.
    (
        ActionId::TaskMoveCancel,
        ContextId::Global,
        &["Ctrl+g", "Ctrl+g"],
    ),
    // Round 3 (D29, #231): the banner verbs join the C-c domain
    // family (C-c C-m avoided — Ctrl+M is CR-ambiguous; wave 1 D-4,
    // #1628 moved BoardCreate off C-c Ctrl+b onto C-c N, so this
    // Global row is unambiguous in every chain including Board).
    (
        ActionId::ReminderSnooze,
        ContextId::Global,
        &["Ctrl+c", "Ctrl+s"],
    ),
    (
        ActionId::ReminderMute,
        ContextId::Global,
        &["Ctrl+c", "Ctrl+b"],
    ),
    // Board (J3 US-1 retune, round 9 chunk 9): C-n/C-p carry
    // nav.focus-down/up — the same card walk (the table's up/down
    // body is FocusNext/Prev's). The extend twin rides
    // Ctrl+Shift+n/p (#875: the explicit Shift rows — the chorded
    // case law makes the delivered event resolve them; both free in
    // this preset's Board).
    (ActionId::NavFocusDown, ContextId::Board, &["Ctrl+n"]),
    (ActionId::NavFocusUp, ContextId::Board, &["Ctrl+p"]),
    (ActionId::NavExtendNext, ContextId::Board, &["Ctrl+Shift+n"]),
    (ActionId::NavExtendPrev, ContextId::Board, &["Ctrl+Shift+p"]),
    (ActionId::NavFirstItem, ContextId::Board, &["Alt+<"]),
    (ActionId::NavLastItem, ContextId::Board, &["Alt+>"]),
    (
        ActionId::TaskComplete,
        ContextId::Board,
        &["Ctrl+c", "Ctrl+t"],
    ),
    (ActionId::TaskCreate, ContextId::Board, &["Ctrl+o"]),
    (ActionId::TaskEdit, ContextId::Board, &["Return"]),
    (ActionId::TaskMove, ContextId::Board, &["Ctrl+c", "Ctrl+w"]),
    (ActionId::TaskDelete, ContextId::Board, &["Ctrl+d"]),
    // Chunk 10 (D3/D11): the today mirror of the board rows — the
    // retune re-points C-n/C-p onto nav.focus-down/up (J3 US-1,
    // round 9 chunk 9; the same today walk).
    (ActionId::NavFocusDown, ContextId::Today, &["Ctrl+n"]),
    (ActionId::NavFocusUp, ContextId::Today, &["Ctrl+p"]),
    (ActionId::NavFirstItem, ContextId::Today, &["Alt+<"]),
    (ActionId::NavLastItem, ContextId::Today, &["Alt+>"]),
    (
        ActionId::TaskComplete,
        ContextId::Today,
        &["Ctrl+c", "Ctrl+t"],
    ),
    // D3a (W-16): TaskEdit's Today Return row retired — the shared
    // HabitEdit row in HABIT_TODAY_ROWS owns the stroke now (see the
    // row's comment there).
    (ActionId::TaskMove, ContextId::Today, &["Ctrl+c", "Ctrl+w"]),
    (ActionId::TaskDelete, ContextId::Today, &["Ctrl+d"]),
    // The today re-commit (UX R-4 D-8, #796): the C-c family's free
    // bare t (C-c Ctrl+t is the complete verb — the chord stays
    // unambiguous); the round-10 D11 note is overturned with the
    // accepted triage as authority.
    (ActionId::TaskDueToday, ContextId::Today, &["Ctrl+c", "t"]),
    // Round 7 (D-7.2): the create form's opener — the CUA chord, free
    // in this preset's Today (the accessibility ledger's parity row).
    (ActionId::HabitCreate, ContextId::Today, &["Ctrl+Shift+h"]),
];

/// `emacs` continued after the shared [`HABIT_TODAY_ROWS`] block.
static EMACS_S0B: &[(ActionId, ContextId, &[&str])] = &[
    // Round 3 (W-SM-d, F26): the title re-arm. DATED SUPERSESSION
    // 2026-11-22 (round 5 chunk A2, #1205): the round-3 assumption —
    // "Return at detail is unambiguous once task-detail entry no
    // longer auto-arms" — is falsified by the view's current shape:
    // the detail is a full form now, and a context-wide Return row
    // with no per-widget attribution stole the press from every
    // census-less activation widget. The row stays as the
    // no-claimant fallback (title-edit remains keyboard-reachable
    // from the view at large); a focused form widget that owns an
    // activation claims its Return first (the D18 reservation's
    // activation-focus census, pushed by the widgets themselves).
    (ActionId::TaskTitleEdit, ContextId::TaskDetail, &["Return"]),
    // The recurrence editor's opener (round-7 D-7.1; re-spelled by
    // the wave-1 D-4 bundle, #1634): the shifted-twin second stroke
    // C-c Ctrl+R. The bare `r` was a second-stroke contradiction —
    // the board family's C-c r binds StackRename at Board, so the
    // detail's series-edit and the board's rename shared one spelling
    // across sibling chains. Ctrl+R identity-folds onto
    // Ctrl+Shift+r, unbound as a second stroke in this preset's every
    // chain (chain-verified); the row spells the shifted identity
    // canonically (Ctrl+Shift+r — the chorded-letter spelling law);
    // StackRename keeps bare C-c r.
    (
        ActionId::SeriesEdit,
        ContextId::TaskDetail,
        &["Ctrl+c", "Ctrl+Shift+r"],
    ),
    // The priority pickers (UX R-3 D-1, #788): the CUA function keys
    // are free in emacs' TaskDetail too (no emacs-authentic
    // candidate; the recorded no-drift rule — the pair shares the
    // CUA strokes).
    (ActionId::TaskImportanceEdit, ContextId::TaskDetail, &["F3"]),
    (ActionId::TaskUrgencyEdit, ContextId::TaskDetail, &["F4"]),
    // The labels overlay's opener (UX R-3 D-2, #789): Ctrl+Shift+l is
    // free in emacs' TaskDetail (real emacs rebinds it in buffers,
    // but this preset's TaskDetail never binds it — the recorded
    // no-drift share, the StackWider pair's rule).
    (
        ActionId::LabelManage,
        ContextId::TaskDetail,
        &["Ctrl+Shift+l"],
    ),
    // The roster-only mount's stroke (tag-color plan D-7, US-2): the
    // same action carries the same mnemonic across its contexts.
    (ActionId::LabelManage, ContextId::Board, &["Ctrl+Shift+l"]),
    // The detail editors' shortcuts (keymap-parity plan US-3, D-1/D-4;
    // re-spelled by the wave-1 D-4 bundle, #1634): the shifted-twin
    // second stroke C-c Ctrl+D. The bare C-c Ctrl+d was a
    // second-stroke contradiction — BoardDelete binds the identical
    // sequence at Board, so the due editor's chord resolved
    // board-delete in the board chain and the due editor only at the
    // detail. Ctrl+D identity-folds onto Ctrl+Shift+d, unbound as a
    // second stroke in this preset's every chain (chain-verified);
    // BoardDelete keeps C-c Ctrl+d, now unambiguous at the detail
    // too; the row spells the shifted identity canonically
    // (Ctrl+Shift+d — the chorded-letter spelling law, test-pinned).
    (
        ActionId::TaskDueEdit,
        ContextId::TaskDetail,
        &["Ctrl+c", "Ctrl+Shift+d"],
    ),
    // C-c ' opens the description editor (bare printable second
    // stroke; unambiguous in every chain).
    (
        ActionId::TaskDescriptionEdit,
        ContextId::TaskDetail,
        &["Ctrl+c", "'"],
    ),
    // The scheduled twin (keymap-parity plan US-3 AC-1, D-1/D-5): the
    // Global ReminderSnooze chord (C-c C-s) is *shadowed* inside the
    // detail chain by context precedence — the view context resolves
    // first (chain-order first-match); the snooze stays key-reachable
    // in every other chain and menu-reachable everywhere (the D-5
    // pin holds both rows verbatim, no retune).
    (
        ActionId::TaskScheduledEdit,
        ContextId::TaskDetail,
        &["Ctrl+c", "Ctrl+s"],
    ),
    // The rule-add mnemonic (keymap-parity plan US-3/S4, D-1): free
    // at TaskDetail (C-c C-u is unbound anywhere in this preset).
    (
        ActionId::ReminderRuleAdd,
        ContextId::TaskDetail,
        &["Ctrl+c", "Ctrl+u"],
    ),
    // The clock pair's rows RETIRED with the wave-1 D-1 move (keymap
    // wave 1 chunk 2, #1626/#1625): the two-stroke approximation of
    // org's C-c C-x C-i/o was the dedicated start/stop grammar — the
    // smart toggle's bare `C-c i` (below) is the chord now, and the
    // chorded `C-c C-i`/`C-c C-o` spellings freed (the contract pin
    // asserts the retirement shape). The R-2 bare/chord hazard
    // resolves with the retirement: `C-c i` no longer shares its
    // namespace with a chorded twin.
    // --- J3 US-4/US-5, round 9 chunk 11 (the D-table rows; plan
    // .artifacts/plans/2026-11-19-taskdetail-shortcuts-plan.md §3.2):
    // the ONE smart toggle binds in all four card contexts (R-8,
    // subject-aware at Today over a habit landing — the adapter flips
    // the id to `HabitTrackToggle`), and the detail's remaining
    // Tab-only verbs join the org C-c user-namespace —
    // Complete/Reopen mirror the Board/Today spellings, entries the
    // free bare e second stroke, the effort pair C-c C-e / C-c X
    // (bare-shift twin of vi's X; C-c C-x is the unschedule chord).
    (
        ActionId::TaskComplete,
        ContextId::TaskDetail,
        &["Ctrl+c", "Ctrl+t"],
    ),
    (ActionId::TaskReopen, ContextId::TaskDetail, &["Ctrl+Space"]),
    (
        ActionId::TaskTrackToggle,
        ContextId::TaskDetail,
        &["Ctrl+c", "i"],
    ),
    (
        ActionId::TaskTrackToggle,
        ContextId::Board,
        &["Ctrl+c", "i"],
    ),
    (
        ActionId::TaskTrackToggle,
        ContextId::StackDetail,
        &["Ctrl+c", "i"],
    ),
    (
        ActionId::TaskTrackToggle,
        ContextId::Today,
        &["Ctrl+c", "i"],
    ),
    (
        ActionId::TaskTrackEntries,
        ContextId::TaskDetail,
        &["Ctrl+c", "e"],
    ),
    // The history verb's unified chord (keymap wave 1 chunk 2, D-2,
    // #1638 — the standard row's twin): `Ctrl+Shift+i` in both card
    // contexts; the bare `C-c e` second stroke stays as the D7
    // alternate (the C-c namespace's letter grammar). Chain-verified
    // free at the detail.
    (
        ActionId::TaskTrackEntries,
        ContextId::TaskDetail,
        &["Ctrl+Shift+i"],
    ),
    // The detail delete row (keymap wave 1 chunk 2, D-7, #1631 — the
    // accepted refinement of the audit's `Delete`): this preset's own
    // delete spelling `Ctrl+d`, matching the Board/Today rows —
    // preset grammar kept, equally free (the editor table's `Ctrl+d`
    // DeleteForward is the field scope; in normal mode the chord is
    // unbound at the detail).
    (ActionId::TaskDelete, ContextId::TaskDetail, &["Ctrl+d"]),
    (
        ActionId::TaskEffortEdit,
        ContextId::TaskDetail,
        &["Ctrl+c", "Ctrl+e"],
    ),
    (
        ActionId::TaskEffortClear,
        ContextId::TaskDetail,
        &["Ctrl+c", "X"],
    ),
    // The series row's chords (US-11, W-12, #1067) and the
    // tracker-kind toggle (US-12, W-13, #1068): the pause/resume
    // spellings are the wave-1 D-3 move (#1629) — the same
    // all-preset shared shape as the other presets (pause =
    // `Ctrl+Shift+y`, resume = `Ctrl+Shift+w`, the habit trio's
    // scheme; chain-verified free in this preset's detail chain after
    // the vacate). The kind toggle takes the C-c user-namespace's
    // bare k (the plan's emacs candidate; the bare second stroke
    // rides the row-verb convention).
    (
        ActionId::SeriesPause,
        ContextId::TaskDetail,
        &["Ctrl+Shift+y"],
    ),
    (
        ActionId::SeriesResume,
        ContextId::TaskDetail,
        &["Ctrl+Shift+w"],
    ),
    (
        ActionId::TaskToggleTracker,
        ContextId::TaskDetail,
        &["Ctrl+c", "k"],
    ),
    // US-10 (W-11, #1091): the disarm chord — free in this preset's
    // detail chain (the shared spelling).
    (
        ActionId::RowCursorDisarm,
        ContextId::TaskDetail,
        &["Ctrl+Shift+a"],
    ),
    // The scheduled field's quick verbs (UX-R8 chunk-5 US-1/AC-5,
    // D-10 with the C-5 re-picks recorded): the plan's C-c C-o and
    // C-c C-u candidates are OCCUPIED (the clock pair's stop and the
    // rule-add mnemonic — verified against the chord inventory), so
    // the free-set re-picks: C-c C-y the today stamp (the yank-to-
    // today mnemonic; free), C-c C-n tomorrow (the next-day mnemonic;
    // free), C-c C-x the clear twin (org's C-x submenu mnemonic; free
    // in this preset).
    (
        ActionId::TaskScheduleToday,
        ContextId::Board,
        &["Ctrl+c", "Ctrl+y"],
    ),
    (
        ActionId::TaskScheduleToday,
        ContextId::Today,
        &["Ctrl+c", "Ctrl+y"],
    ),
    (
        ActionId::TaskScheduleToday,
        ContextId::StackDetail,
        &["Ctrl+c", "Ctrl+y"],
    ),
    (
        ActionId::TaskScheduleToday,
        ContextId::TaskDetail,
        &["Ctrl+c", "Ctrl+y"],
    ),
    (
        ActionId::TaskScheduleTomorrow,
        ContextId::Board,
        &["Ctrl+c", "Ctrl+n"],
    ),
    (
        ActionId::TaskScheduleTomorrow,
        ContextId::Today,
        &["Ctrl+c", "Ctrl+n"],
    ),
    (
        ActionId::TaskScheduleTomorrow,
        ContextId::StackDetail,
        &["Ctrl+c", "Ctrl+n"],
    ),
    (
        ActionId::TaskScheduleTomorrow,
        ContextId::TaskDetail,
        &["Ctrl+c", "Ctrl+n"],
    ),
    (
        ActionId::TaskUnschedule,
        ContextId::Board,
        &["Ctrl+c", "Ctrl+x"],
    ),
    (
        ActionId::TaskUnschedule,
        ContextId::Today,
        &["Ctrl+c", "Ctrl+x"],
    ),
    (
        ActionId::TaskUnschedule,
        ContextId::StackDetail,
        &["Ctrl+c", "Ctrl+x"],
    ),
    (
        ActionId::TaskUnschedule,
        ContextId::TaskDetail,
        &["Ctrl+c", "Ctrl+x"],
    ),
    (
        ActionId::LabelOverlayDismiss,
        ContextId::Labels,
        &["Escape"],
    ),
    // The export dialog's Escape rung (the J2 export plan W-1's
    // close callback): the dialog context is a total mask; the
    // close dispatches nothing (US-1/AC-2).
    (
        ActionId::ExportDialogClose,
        ContextId::ExportDialog,
        &["Escape"],
    ),
];

static EMACS_S1: &[(ActionId, ContextId, &[&str])] = &[
    // Round 2 (D16): the board-view C-g alternate for move-cancel.
    (ActionId::TaskMoveCancel, ContextId::Board, &["Ctrl+g"]),
    // The retune re-points C-f/C-b onto nav.focus-right/left (J3
    // US-1, round 9 chunk 9) — the same stack step at Board (the
    // table's horizontal body is StackNext/Prev's). StackNext/Prev
    // keep their alternate rows in the other presets (vi g l/g h,
    // Standard Ctrl+Shift+Left/Right); mid-move the directional keys
    // are the kept arms that hop the drop column (US-2 — the
    // settle-matrix fix).
    (ActionId::NavFocusRight, ContextId::Board, &["Ctrl+f"]),
    (ActionId::NavFocusLeft, ContextId::Board, &["Ctrl+b"]),
    (ActionId::BoardNext, ContextId::Board, &["b"]),
    (ActionId::BoardPrevious, ContextId::Board, &["B"]),
    // The switcher flyout's opener (UX R-4 D-4, #794): the C-c
    // family's free bare g second stroke (C-c N is board-create and
    // C-c Ctrl+b is reminder-mute — the chord stays unambiguous; the
    // lone C-g is move-cancel).
    (ActionId::BoardSelect, ContextId::Board, &["Ctrl+c", "g"]),
    // Round 2 (D18): the org-mode C-c family extends — bare second
    // strokes for stack verbs, chorded for board verbs.
    (ActionId::StackCreate, ContextId::Board, &["Ctrl+c", "s"]),
    (ActionId::StackRename, ContextId::Board, &["Ctrl+c", "r"]),
    (ActionId::StackMove, ContextId::Board, &["Ctrl+c", "m"]),
    (
        ActionId::StackDelete,
        ContextId::Board,
        &["Ctrl+c", "Delete"],
    ),
    // Board-create (re-spelled by the wave-1 D-4 bundle, #1628): the
    // bare-shift second stroke C-c N — the landed C-c X bare-shift
    // twin precedent. The old C-c Ctrl+b was sequence-identical
    // to ReminderMute's Global row: the Board row won the board chain
    // (presses opened new boards over armed banners) and the
    // documented mute chord was dead on the app's main surface. The
    // bell mnemonic keeps C-c Ctrl+b; `N` is a bare-shift printable
    // (`ctrl=false, key='N'`), distinct from `Ctrl+Shift+n` and
    // `Ctrl+n`, and unbound as a `C-c` second stroke in every chain
    // (chain-verified; the C-c Ctrl+N candidate was trapped by
    // TaskScheduleTomorrow's C-c Ctrl+n via chorded-letter folding
    // and rejected).
    (ActionId::BoardCreate, ContextId::Board, &["Ctrl+c", "N"]),
    (ActionId::BoardRename, ContextId::Board, &["Ctrl+c", "b"]),
    // The color picker's opener (UX R-4 D-1, #791): the C-c family's
    // free Ctrl+f second stroke (StackNext owns bare Ctrl+f here —
    // the chord is unambiguous, exact-match-first).
    (
        ActionId::BoardColorEdit,
        ContextId::Board,
        &["Ctrl+c", "Ctrl+f"],
    ),
    // The empty-board preset (UX R-4 D-5, #795): the C-c family's
    // free p second stroke (the chord stays unambiguous).
    (
        ActionId::BoardDefaultPreset,
        ContextId::Board,
        &["Ctrl+c", "p"],
    ),
    (
        ActionId::BoardDelete,
        ContextId::Board,
        &["Ctrl+c", "Ctrl+d"],
    ),
    // Task-reopen at Board (re-spelled by the wave-1 D-4 bundle,
    // #1633): the plain CUA chord Ctrl+Space — the same spelling this
    // preset already binds at Today and TaskDetail, so one verb, one
    // chord in every context. The old C-c Ctrl+Space was this
    // preset's lone divergent reopen spelling (standard uses
    // Ctrl+Space throughout); the chord frees and the unification is
    // exact (chain-verified free at Board).
    (ActionId::TaskReopen, ContextId::Board, &["Ctrl+Space"]),
    (ActionId::TaskReopen, ContextId::Today, &["Ctrl+Space"]),
    // Round-1 chunk 2 (D18): no emacs-authentic candidate exists, so
    // the pair shares the CUA strokes (the design's recorded rule).
    (ActionId::StackWider, ContextId::Board, &["Ctrl+Right"]),
    (ActionId::StackNarrower, ContextId::Board, &["Ctrl+Left"]),
    // StackDetail (the retune): C-n/C-p carry nav.focus-down/up —
    // the same item walk.
    (ActionId::NavFocusDown, ContextId::StackDetail, &["Ctrl+n"]),
    (ActionId::NavFocusUp, ContextId::StackDetail, &["Ctrl+p"]),
    (ActionId::NavFirstItem, ContextId::StackDetail, &["Alt+<"]),
    (ActionId::NavLastItem, ContextId::StackDetail, &["Alt+>"]),
    (ActionId::TaskCreate, ContextId::StackDetail, &["Ctrl+o"]),
    // TaskDetail: the D-1 item-walk rows (C-n/C-p item walk,
    // M-</M-> jumps) are RETIRED (J3 R-3, 2026-11-19 — the subject
    // walk is gone, census-dated; the retune re-points the detail's
    // C-n/C-p onto nav.focus-down/up). The control walk keeps its
    // isearch pair (C-f/C-b, the r3 D25 rows below).
    // Menu
    (ActionId::MenuNext, ContextId::Menu, &["Ctrl+n"]),
    (ActionId::MenuPrevious, ContextId::Menu, &["Ctrl+p"]),
    (ActionId::MenuInvoke, ContextId::Menu, &["Return"]),
    (ActionId::MenuDismiss, ContextId::Menu, &["Ctrl+g"]),
    (ActionId::MenuDismiss, ContextId::Menu, &["Escape"]),
    // The arrow-nav twins (#1789, the 2026-12-13 ruling): C-f opens
    // the focused parent row's page, C-b steps back (the isearch
    // family's letter, menu-scoped so the palette's field never
    // sees it).
    (ActionId::MenuSubmenuOpen, ContextId::Menu, &["Ctrl+f"]),
    (ActionId::MenuLevelBack, ContextId::Menu, &["Ctrl+b"]),
    // UndoPicker (#1693, Batch 2a ruling 8b): the Emacs menu vocabulary;
    // both Ctrl+g and Escape dismiss.
    (ActionId::MenuNext, ContextId::UndoPicker, &["Ctrl+n"]),
    (ActionId::MenuPrevious, ContextId::UndoPicker, &["Ctrl+p"]),
    (ActionId::MenuInvoke, ContextId::UndoPicker, &["Return"]),
    (ActionId::MenuDismiss, ContextId::UndoPicker, &["Ctrl+g"]),
    (ActionId::MenuDismiss, ContextId::UndoPicker, &["Escape"]),
    // Palette (#348): the emacs menu vocabulary; both dismissals ride.
    (ActionId::MenuNext, ContextId::Palette, &["Ctrl+n"]),
    (ActionId::MenuPrevious, ContextId::Palette, &["Ctrl+p"]),
    (ActionId::MenuInvoke, ContextId::Palette, &["Return"]),
    (ActionId::MenuDismiss, ContextId::Palette, &["Ctrl+g"]),
    (ActionId::MenuDismiss, ContextId::Palette, &["Escape"]),
    // Focus mode (#496): the emacs menu vocabulary rides (both
    // dismissals); arrows as the palette-shaped alternates.
    (ActionId::FocusModeToggle, ContextId::FocusMode, &["Escape"]),
    (
        ActionId::FocusModeToggle,
        ContextId::FocusMode,
        &["Ctrl+Shift+j"],
    ),
    (ActionId::MenuNext, ContextId::FocusMode, &["Ctrl+n"]),
    (ActionId::MenuNext, ContextId::FocusMode, &["Down"]),
    (ActionId::MenuPrevious, ContextId::FocusMode, &["Ctrl+p"]),
    (ActionId::MenuPrevious, ContextId::FocusMode, &["Up"]),
    (ActionId::MenuInvoke, ContextId::FocusMode, &["Return"]),
    (ActionId::MenuDismiss, ContextId::FocusMode, &["Ctrl+g"]),
    // D5: insert-mode exit (see standard's note).
    (ActionId::ModeNormal, ContextId::ViInsert, &["Escape"]),
    // Round-1 chunk 3 (D28b): Escape closes the settings surface.
    (ActionId::AppSettings, ContextId::Settings, &["Escape"]),
    (
        ActionId::StatusPanelOpen,
        ContextId::StatusPanel,
        &["Escape"],
    ),
    // The planner's pane-switch grammar (J3 R-5, round 9 chunk 9):
    // C-f/C-b flip the boxes ↔ pool focus (free in this context —
    // the palette's isearch shadow does not reach the planner).
    (ActionId::NavFocusRight, ContextId::PlanNextDay, &["Ctrl+f"]),
    (ActionId::NavFocusLeft, ContextId::PlanNextDay, &["Ctrl+b"]),
    // The planner's vertical half (#1635, the wave-1 evidence-decided
    // rows): C-n/C-p join their C-f/C-b siblings — the same
    // home-row directional grammar this preset binds in the other
    // view contexts. The interpretation table already reads the
    // verticals (the K4 cursor's arm-and-walk), a pure keymap parity
    // gap. The Alt-axis spellings (#1257) remain as the alternates;
    // chain-verified free in this preset's planner chain.
    (ActionId::NavFocusDown, ContextId::PlanNextDay, &["Ctrl+n"]),
    (ActionId::NavFocusUp, ContextId::PlanNextDay, &["Ctrl+p"]),
    // The plan-window box family (#1394, D1): the Board extend twins'
    // spellings in their own context (`Ctrl+Shift+n`/`Ctrl+Shift+p`
    // are Board-scoped chords over there — free here); Delete joins
    // the removal family. PlanCommitPlace gets NO row — the armed
    // Return stands.
    (
        ActionId::PlanBoxEarlier,
        ContextId::PlanNextDay,
        &["Ctrl+Shift+p"],
    ),
    (
        ActionId::PlanBoxLater,
        ContextId::PlanNextDay,
        &["Ctrl+Shift+n"],
    ),
    (ActionId::PlanRemoveBox, ContextId::PlanNextDay, &["Delete"]),
    // chords carry nav.focus-* in every view context — the
    // horizontal pair reads as the control walk in the non-board
    // view contexts (R-4's first cut; the isearch C-f/C-b
    // *semantics* — the control step — survive under the new ids),
    // and C-n/C-p read as the control walk at Settings (r4 D19
    // kept). The board's controls keep native Tab (unbound →
    // Unhandled → traversal).
    (ActionId::NavFocusRight, ContextId::Today, &["Ctrl+f"]),
    (ActionId::NavFocusLeft, ContextId::Today, &["Ctrl+b"]),
    (ActionId::NavFocusRight, ContextId::StackDetail, &["Ctrl+f"]),
    (ActionId::NavFocusLeft, ContextId::StackDetail, &["Ctrl+b"]),
    (ActionId::NavFocusRight, ContextId::TaskDetail, &["Ctrl+f"]),
    (ActionId::NavFocusLeft, ContextId::TaskDetail, &["Ctrl+b"]),
    // The detail's vertical pair (J3 R-3's successor rows): the
    // control walk up the stop ladder — never the subject walk.
    (ActionId::NavFocusDown, ContextId::TaskDetail, &["Ctrl+n"]),
    (ActionId::NavFocusUp, ContextId::TaskDetail, &["Ctrl+p"]),
    (ActionId::NavFocusRight, ContextId::Settings, &["Ctrl+f"]),
    (ActionId::NavFocusLeft, ContextId::Settings, &["Ctrl+b"]),
    (ActionId::NavFocusDown, ContextId::Settings, &["Ctrl+n"]),
    (ActionId::NavFocusUp, ContextId::Settings, &["Ctrl+p"]),
    // Round 3 (D26): the scroll actions — C-v/M-v, emacs'
    // scroll-up/down commands, in the five view contexts.
    (ActionId::ViewScrollDown, ContextId::Today, &["Ctrl+v"]),
    (ActionId::ViewScrollUp, ContextId::Today, &["Alt+v"]),
    (ActionId::ViewScrollDown, ContextId::Board, &["Ctrl+v"]),
    (ActionId::ViewScrollUp, ContextId::Board, &["Alt+v"]),
    (
        ActionId::ViewScrollDown,
        ContextId::StackDetail,
        &["Ctrl+v"],
    ),
    (ActionId::ViewScrollUp, ContextId::StackDetail, &["Alt+v"]),
    (ActionId::ViewScrollDown, ContextId::TaskDetail, &["Ctrl+v"]),
    (ActionId::ViewScrollUp, ContextId::TaskDetail, &["Alt+v"]),
    (ActionId::ViewScrollDown, ContextId::Settings, &["Ctrl+v"]),
    (ActionId::ViewScrollUp, ContextId::Settings, &["Alt+v"]),
    // Round 3 (D25): the picker keys — emacs' calendar-mode vocabulary (C-v/M-v are calendar-scroll: an intentional shadowing of the Global scroll rows *within* the DatePicker context — chain-head priority, different contexts, no contract contact).
    (ActionId::PickerLeft, ContextId::DatePicker, &["Ctrl+b"]),
    (ActionId::PickerRight, ContextId::DatePicker, &["Ctrl+f"]),
    (ActionId::PickerUp, ContextId::DatePicker, &["Ctrl+p"]),
    (ActionId::PickerDown, ContextId::DatePicker, &["Ctrl+n"]),
    (ActionId::PickerPrevMonth, ContextId::DatePicker, &["Alt+v"]),
    (
        ActionId::PickerNextMonth,
        ContextId::DatePicker,
        &["Ctrl+v"],
    ),
    (
        ActionId::PickerMonthStart,
        ContextId::DatePicker,
        &["Alt+<"],
    ),
    (ActionId::PickerMonthEnd, ContextId::DatePicker, &["Alt+>"]),
    (ActionId::PickerCommit, ContextId::DatePicker, &["Return"]),
    // The entries overlay (r4 chunk 10, D-TS2): the emacs vocabulary
    // — the ladder's Escape plus its C-g alternate; the walk rides
    // the source-editor C-n/C-p pair.
    (
        ActionId::TaskTrackEntryDismiss,
        ContextId::TrackEntries,
        &["Escape"],
    ),
    (
        ActionId::TaskTrackEntryDismiss,
        ContextId::TrackEntries,
        &["Ctrl+g"],
    ),
    (
        ActionId::NavNextControl,
        ContextId::TrackEntries,
        &["Ctrl+n"],
    ),
    (
        ActionId::NavPrevControl,
        ContextId::TrackEntries,
        &["Ctrl+p"],
    ),
    // The review walk (DR-7 chunk 3, #638): the emacs vocabulary —
    // the ladder's Escape + its C-g alternate; the cursor rides the
    // source-editor C-p/C-n pair.
    (
        ActionId::ReviewWalkCursorUp,
        ContextId::ReviewWalk,
        &["Ctrl+p"],
    ),
    (
        ActionId::ReviewWalkCursorDown,
        ContextId::ReviewWalk,
        &["Ctrl+n"],
    ),
    (ActionId::ReviewWalkBack, ContextId::ReviewWalk, &["Escape"]),
    (ActionId::ReviewWalkBack, ContextId::ReviewWalk, &["Ctrl+g"]),
    // The alarm window (T-22, #805): the same window-local grammar
    // (the context scopes the single keys away from the emacs
    // chords; nothing collides).
];

/// The plan-window box family's vi rows (#1394, D1): the Board
/// uppercase-printable precedent verbatim (`J`/`K`) — the placement
/// form rides `ViInsert` (the insert chain drops the view context),
/// so in `ViNormal` the uppercase glyphs never edit text; Delete
/// joins the removal family. `PlanCommitPlace` gets NO row — the armed
/// Return stands.
static VI_PLAN_BOX_ROWS: &[(ActionId, ContextId, &[&str])] = &[
    (ActionId::PlanBoxEarlier, ContextId::PlanNextDay, &["K"]),
    (ActionId::PlanBoxLater, ContextId::PlanNextDay, &["J"]),
    (ActionId::PlanRemoveBox, ContextId::PlanNextDay, &["Delete"]),
];

/// `vi` — vim-authentic: everything lives in `ViNormal` (the honest
/// vim model — normal-mode keys mean nothing in insert mode), `g`/`d`
/// /`Z` are real prefix families (the resolver's accumulation
/// reproduces vim's operator-waits-for-motion behaviour), `ViInsert`
/// binds only Escape.
static VI_S0: &[(ActionId, ContextId, &[&str])] = &[
    // ViNormal carries everything; Global is empty. The motion keys
    // are the directional-focus keys (J3 US-1 retune, R-1 — round 9
    // chunk 9): j/k carry nav.focus-down/up (the same walk they
    // carried as NavNextItem/PrevItem), h/l join (free in ViNormal —
    // the g-family rows are prefixes, not conflicts). The extend
    // twin (#875): J/K are the explicit Board-context rows — a
    // Shift+j press folds the shift into the glyph (the D6 law) and
    // delivers `J` exactly; the named-key arrow intercept stays the
    // fallback front.
    (ActionId::NavFocusDown, ContextId::ViNormal, &["j"]),
    (ActionId::NavFocusUp, ContextId::ViNormal, &["k"]),
    (ActionId::NavFocusLeft, ContextId::ViNormal, &["h"]),
    (ActionId::NavFocusRight, ContextId::ViNormal, &["l"]),
    (ActionId::NavExtendNext, ContextId::Board, &["J"]),
    (ActionId::NavExtendPrev, ContextId::Board, &["K"]),
    (ActionId::NavNextView, ContextId::ViNormal, &["g", "t"]),
    (ActionId::NavPrevView, ContextId::ViNormal, &["g", "T"]),
    (ActionId::NavFocusBoard, ContextId::ViNormal, &["g", "g"]),
    // The review walk's opener (UX R-4 D-8, #804): the g-family's
    // free w (the walk), beside the view-nav's g t.
    (ActionId::ReviewOpen, ContextId::ViNormal, &["g", "w"]),
    (ActionId::ViewToday, ContextId::Global, &["Ctrl+Shift+t"]),
    // The inbox view jump (keymap wave 1 chunk 2, D-8, #1636): the
    // go-to cluster's second chord beside the today jump; the
    // `g i` candidate was trapped (TaskTitleEdit's `g i` second
    // stroke) — recorded and rejected. Chain-verified free in every
    // chain of this preset.
    (ActionId::ViewInbox, ContextId::Global, &["Ctrl+Shift+v"]),
    // The status panel's open chord (#1194): the close twin is the
    // panel's Escape; the shared mnemonic chord rides vi's small
    // Global block (this preset already carries the Ctrl+Shift+t
    // global — the vi-shape contract's Global is not empty).
    (
        ActionId::StatusPanelOpen,
        ContextId::Global,
        &["Ctrl+Shift+,"],
    ),
    (ActionId::TaskComplete, ContextId::ViNormal, &["Space"]),
    (ActionId::TaskCreate, ContextId::ViNormal, &["o"]),
    (ActionId::StackCreate, ContextId::ViNormal, &["O"]),
    (ActionId::TaskEdit, ContextId::ViNormal, &["Return"]),
    (ActionId::TaskDelete, ContextId::ViNormal, &["d", "d"]),
    (ActionId::TaskMove, ContextId::ViNormal, &["g", "m"]),
    // Round 7 (D-7.2): the create form's opener — the ledger's
    // parity row; the Today context is chain-visible in vi too
    // (the `[Today, ViNormal, Global]` chain shape).
    (ActionId::HabitCreate, ContextId::Today, &["Ctrl+Shift+h"]),
];

/// `vi` continued after the shared [`HABIT_TODAY_ROWS`] block.
static VI_S0B: &[(ActionId, ContextId, &[&str])] = &[
    // The today re-commit (UX R-4 D-8, #796): the bare mnemonic in
    // the Today context (the HabitCreate row's pattern — the view
    // context resolves before ViNormal); free in both contexts.
    (ActionId::TaskDueToday, ContextId::Today, &["t"]),
    // The scheduled field's quick verbs (UX-R8 chunk-5 US-1/AC-5,
    // D-10 with the C-5 re-picks recorded): the preset carries no
    // function keys (the F-family grep found none), so the letter
    // grammar carries the family — y the today stamp (yank-to-today;
    // free), Y tomorrow (the shifted twin; free), X the clear twin
    // (free; x is unbound at these contexts too). The ViNormal rows
    // (the board walk's motion chain) carry the same trio.
    (ActionId::TaskScheduleToday, ContextId::Today, &["y"]),
    (ActionId::TaskScheduleToday, ContextId::Board, &["y"]),
    (ActionId::TaskScheduleToday, ContextId::StackDetail, &["y"]),
    (ActionId::TaskScheduleToday, ContextId::TaskDetail, &["y"]),
    (ActionId::TaskScheduleTomorrow, ContextId::Today, &["Y"]),
    (ActionId::TaskScheduleTomorrow, ContextId::Board, &["Y"]),
    (
        ActionId::TaskScheduleTomorrow,
        ContextId::StackDetail,
        &["Y"],
    ),
    (
        ActionId::TaskScheduleTomorrow,
        ContextId::TaskDetail,
        &["Y"],
    ),
    (ActionId::TaskUnschedule, ContextId::Today, &["X"]),
    (ActionId::TaskUnschedule, ContextId::Board, &["X"]),
    (ActionId::TaskUnschedule, ContextId::StackDetail, &["X"]),
    (ActionId::TaskUnschedule, ContextId::TaskDetail, &["X"]),
    // Round 3 (D29, #231): the banner verbs — bare s/m in ViNormal
    // (free; no family growth). Global stays exactly one row (the
    // vi-shape contract).
    (ActionId::ReminderSnooze, ContextId::ViNormal, &["s"]),
    (ActionId::ReminderMute, ContextId::ViNormal, &["m"]),
    // The ONE smart tracking toggle (J3 R-8, round 9 chunk 11): `c`
    // = clock, free in ViNormal — one row serves all four card
    // contexts (TaskDetail/Today/Board/StackDetail fall through to
    // ViNormal in the chain; no per-context rows needed).
    (ActionId::TaskTrackToggle, ContextId::ViNormal, &["c"]),
    // The board-return's alternate (J3 US-4, round 9 chunk 11 — the
    // D-table's Back ruling): Alt+Left, beside the `g g` primary (the
    // D7 alternates shape; Global row, the vi-shape contract's Global
    // stays the Ctrl+Shift+t row + this alternate).
    (ActionId::NavFocusBoard, ContextId::Global, &["Alt+Left"]),
    // Round 2 (D16): vi's cancel lives in ViNormal, never Global (the
    // vi-shape contract keeps Global empty); Escape conflicts with
    // nothing there — ViInsert's Escape still wins while typing.
    (ActionId::TaskMoveCancel, ContextId::ViNormal, &["Escape"]),
    // Round 2 (D17/D18): the g-family extends — the d/D delete pair
    // convention, r/R renames, v for the stack move.
    (ActionId::StackNext, ContextId::ViNormal, &["g", "l"]),
    (ActionId::StackPrev, ContextId::ViNormal, &["g", "h"]),
    (ActionId::StackRename, ContextId::ViNormal, &["g", "r"]),
    (ActionId::StackMove, ContextId::ViNormal, &["g", "v"]),
    (ActionId::StackDelete, ContextId::ViNormal, &["g", "D"]),
    (ActionId::BoardCreate, ContextId::ViNormal, &["g", "n"]),
    (ActionId::BoardRename, ContextId::ViNormal, &["g", "R"]),
    // The color picker's opener (UX R-4 D-1, #791): the g-family's
    // free c (colors), beside the rename's g R.
    (ActionId::BoardColorEdit, ContextId::ViNormal, &["g", "c"]),
    // The empty-board preset (UX R-4 D-5, #795): the g-family's free
    // p (preset), beside the picker's g c.
    (
        ActionId::BoardDefaultPreset,
        ContextId::ViNormal,
        &["g", "p"],
    ),
    (ActionId::BoardDelete, ContextId::ViNormal, &["g", "d"]),
    // Round 2 (D20): H/G are vim's top/bottom motions, mapped to
    // first/last item in reading order.
    (ActionId::NavFirstItem, ContextId::ViNormal, &["H"]),
    (ActionId::NavLastItem, ContextId::ViNormal, &["G"]),
    (ActionId::TaskReopen, ContextId::ViNormal, &["U"]),
    (ActionId::BoardNext, ContextId::ViNormal, &["b"]),
    (ActionId::BoardPrevious, ContextId::ViNormal, &["B"]),
    // The switcher flyout's opener (UX R-4 D-4, #794): the g-family's
    // free b (no family conflict; the buffer-switch shadow is vim's,
    // ours is the flyout).
    (ActionId::BoardSelect, ContextId::ViNormal, &["g", "b"]),
    // Round-1 chunk 2 (D18): vim's own window-resize family; `Ctrl+w`
    // alone is unbound, so the prefix-shadow pass stays clean.
    (ActionId::StackWider, ContextId::ViNormal, &["Ctrl+w", ">"]),
    (
        ActionId::StackNarrower,
        ContextId::ViNormal,
        &["Ctrl+w", "<"],
    ),
    (ActionId::ModeInsert, ContextId::ViNormal, &["i"]),
    (ActionId::ModeInsert, ContextId::ViNormal, &["a"]),
    (ActionId::AppUndo, ContextId::ViNormal, &["u"]),
    (ActionId::AppRedo, ContextId::ViNormal, &["Ctrl+r"]),
    (ActionId::AppExit, ContextId::ViNormal, &["Z", "Q"]),
    (ActionId::AppSettings, ContextId::ViNormal, &["Z", "s"]),
    (ActionId::CaptureQuick, ContextId::ViNormal, &["Z", "c"]),
    (ActionId::AppMenu, ContextId::ViNormal, &[":"]),
    (ActionId::PaletteSearch, ContextId::ViNormal, &["/"]),
    // Focus mode (#496): `Z f` — the Z leader family's free letter
    // (Z c capture, Z Q exit, Z s settings).
    (ActionId::FocusModeToggle, ContextId::ViNormal, &["Z", "f"]),
    (ActionId::AppHelp, ContextId::ViNormal, &["F1"]),
    // ViInsert: the only insert binding (as in vim, only Escape acts).
    (ActionId::ModeNormal, ContextId::ViInsert, &["Escape"]),
    // Menu
    (ActionId::MenuNext, ContextId::Menu, &["j"]),
    (ActionId::MenuPrevious, ContextId::Menu, &["k"]),
    (ActionId::MenuInvoke, ContextId::Menu, &["Return"]),
    (ActionId::MenuDismiss, ContextId::Menu, &["Escape"]),
    // The arrow-nav twins (#1789, the 2026-12-13 ruling): vim's
    // horizontal motions, menu-scoped (the palette's field never
    // sees them — the palette rides arrows, its comment below).
    (ActionId::MenuSubmenuOpen, ContextId::Menu, &["l"]),
    (ActionId::MenuLevelBack, ContextId::Menu, &["h"]),
    // UndoPicker (#1693, Batch 2a ruling 8b): the Vi menu vocabulary.
    (ActionId::MenuNext, ContextId::UndoPicker, &["j"]),
    (ActionId::MenuPrevious, ContextId::UndoPicker, &["k"]),
    (ActionId::MenuInvoke, ContextId::UndoPicker, &["Return"]),
    (ActionId::MenuDismiss, ContextId::UndoPicker, &["Escape"]),
    // Palette (#348): arrows, not j/k — the palette has a text field,
    // so j/k are printables that must reach it.
    (ActionId::MenuNext, ContextId::Palette, &["Down"]),
    (ActionId::MenuPrevious, ContextId::Palette, &["Up"]),
    (ActionId::MenuInvoke, ContextId::Palette, &["Return"]),
    (ActionId::MenuDismiss, ContextId::Palette, &["Escape"]),
    // Focus mode (#496): arrows, not j/k — the palette's text-field
    // reason verbatim; the leader stroke and Escape both dismiss.
    (ActionId::FocusModeToggle, ContextId::FocusMode, &["Escape"]),
    (ActionId::FocusModeToggle, ContextId::FocusMode, &["Z", "f"]),
    (ActionId::MenuNext, ContextId::FocusMode, &["Down"]),
    (ActionId::MenuPrevious, ContextId::FocusMode, &["Up"]),
    (ActionId::MenuInvoke, ContextId::FocusMode, &["Return"]),
    // Round-1 chunk 3 (D28b): Escape closes the settings surface.
    (ActionId::AppSettings, ContextId::Settings, &["Escape"]),
    (
        ActionId::StatusPanelOpen,
        ContextId::StatusPanel,
        &["Escape"],
    ),
    // Round 3 (D25): the control walk — Tab/Shift+Tab in the five
    // view contexts (unbound today; under ViInsert the chain masks
    // them and Tab stays the fields' native traversal).
];

static VI_S1: &[(ActionId, ContextId, &[&str])] = &[
    // The recurrence editor's opener (round-7 D-7.1): bare r at the
    // task detail — vi-normal's repeat mnemonic (`g r` is the stack
    // rename's prefix family; bare r is free).
    (ActionId::SeriesEdit, ContextId::TaskDetail, &["r"]),
    // The priority pickers (UX R-3 D-1, #788): the function keys are
    // motion-free in normal mode — F3/F4 bind here too (the
    // no-second-class gate; the insert path never sees them).
    (ActionId::TaskImportanceEdit, ContextId::TaskDetail, &["F3"]),
    (ActionId::TaskUrgencyEdit, ContextId::TaskDetail, &["F4"]),
    // The detail editors' shortcuts (keymap-parity plan US-3, D-1/D-4):
    // single-mnemonic detail verbs at the TaskDetail context (the
    // SeriesEdit `r` precedent) — d the due editor (vim
    // delete-into-register: the date change as the detail's "delete"),
    // s the scheduled twin, e the description editor, a the rule add
    // (vim append — the mnemonic add). Within the detail chain s and a
    // shadow their ViNormal spellings (`ReminderSnooze` / `ModeInsert`)
    // and bare d is a strict-prefix trap over ViNormal's `d d`
    // (`TaskDelete`, which is chain-visible at TaskDetail; detail delete
    // therefore rides `D` per wave-1 D-7, #1631) — all three are
    // recorded D-5 costs (audit §5.4, ledgered in `chain_oracle.rs`).
    (ActionId::TaskDueEdit, ContextId::TaskDetail, &["d"]),
    (ActionId::TaskScheduledEdit, ContextId::TaskDetail, &["s"]),
    (ActionId::TaskDescriptionEdit, ContextId::TaskDetail, &["e"]),
    (ActionId::ReminderRuleAdd, ContextId::TaskDetail, &["a"]),
    // The clock pair's rows RETIRED with the wave-1 D-1 move (keymap
    // wave 1 chunk 2, #1626/#1625 — this is also #1625's fix): the
    // I/O uppercase twins were the dedicated start/stop grammar, and
    // the `O` rows shadowed ViNormal's StackCreate in every card
    // chain (each card chain is `[View, ViNormal, Global]`, so the
    // context row exact-matched first and `O` fired track-stop where
    // the verb was not even offered). With the rows dropped, `O`
    // falls through to ViNormal and StackCreate regains its key in
    // exactly the two chains where the verb is offered (Board,
    // StackDetail); the smart toggle rides ViNormal `c` below.
    // --- J3 US-4/US-5, round 9 chunk 11 (the D-table rows; plan
    // .artifacts/plans/2026-11-19-taskdetail-shortcuts-plan.md §3.2):
    // the title re-arm gains `g i` (vim gi = insert at the last edit
    // position; the g-family's free second stroke), and the detail's
    // remaining Tab-only verbs take the detail-local letters —
    // entries the uppercase twin of the description editor's `e`,
    // the effort pair `f`/`F` (the natural uppercase twin pair; the
    // bare `c` clock toggle lives in ViNormal).
    (ActionId::TaskTitleEdit, ContextId::TaskDetail, &["g", "i"]),
    (ActionId::TaskTrackEntries, ContextId::TaskDetail, &["E"]),
    // The history verb's unified chord (keymap wave 1 chunk 2, D-2,
    // #1638 — the standard row's twin): `Ctrl+Shift+i` in both card
    // contexts; the uppercase-twin `E` stays as the D7 alternate
    // (the detail-local letter grammar beside the description
    // editor's `e`). Chain-verified free at the detail.
    (
        ActionId::TaskTrackEntries,
        ContextId::TaskDetail,
        &["Ctrl+Shift+i"],
    ),
    // The detail delete row (keymap wave 1 chunk 2, D-7, #1631):
    // vim's delete-to-end `D` — the detail delete in normal mode only
    // (ViInsert binds only Escape; the editor table binds no `D`).
    // The recorded `d` shadow stands: bare `d` exact-matches the due
    // editor first, so the Today delete spelling `d d` is (and
    // stays) unreachable at the detail — `D` is the detail delete.
    // Chain-verified free in every vi chain.
    (ActionId::TaskDelete, ContextId::TaskDetail, &["D"]),
    (ActionId::TaskEffortEdit, ContextId::TaskDetail, &["f"]),
    (ActionId::TaskEffortClear, ContextId::TaskDetail, &["F"]),
    // The series row's chords (US-11, W-12, #1067) and the
    // tracker-kind toggle (US-12, W-13, #1068): the pause/resume
    // spellings are the wave-1 D-3 move (#1629) — the same all-preset
    // shared shape (pause = `Ctrl+Shift+y`, resume = `Ctrl+Shift+w`,
    // the habit trio's scheme; chain-verified free in this preset's
    // detail chain after the vacate). The kind toggle takes the
    // g-family's free k second stroke (the plan's vi candidate;
    // exact-match-first keeps bare k's motion exact).
    (
        ActionId::SeriesPause,
        ContextId::TaskDetail,
        &["Ctrl+Shift+y"],
    ),
    (
        ActionId::SeriesResume,
        ContextId::TaskDetail,
        &["Ctrl+Shift+w"],
    ),
    (
        ActionId::TaskToggleTracker,
        ContextId::TaskDetail,
        &["g", "k"],
    ),
    // US-10 (W-11, #1091): the disarm chord — free in this preset's
    // detail chain (the shared spelling).
    (
        ActionId::RowCursorDisarm,
        ContextId::TaskDetail,
        &["Ctrl+Shift+a"],
    ),
];

static VI_S2: &[(ActionId, ContextId, &[&str])] = &[
    // Round 3 (D26): the scroll actions ride ViNormal once — motions
    // are modal (the vi model); ViNormal is absent from insert chains,
    // so text is safe.
    (ActionId::ViewScrollDown, ContextId::ViNormal, &["Ctrl+f"]),
    (ActionId::ViewScrollUp, ContextId::ViNormal, &["Ctrl+b"]),
    // Round 3 (D25): the picker keys — the home-row motions on the DatePicker context (armed only while the grid holds focus, so the field's printables are untouched).
    (ActionId::PickerLeft, ContextId::DatePicker, &["h"]),
    (ActionId::PickerRight, ContextId::DatePicker, &["l"]),
    (ActionId::PickerUp, ContextId::DatePicker, &["k"]),
    (ActionId::PickerDown, ContextId::DatePicker, &["j"]),
    (
        ActionId::PickerPrevMonth,
        ContextId::DatePicker,
        &["Ctrl+b"],
    ),
    (
        ActionId::PickerNextMonth,
        ContextId::DatePicker,
        &["Ctrl+f"],
    ),
    (
        ActionId::PickerMonthStart,
        ContextId::DatePicker,
        &["g", "g"],
    ),
    (ActionId::PickerMonthEnd, ContextId::DatePicker, &["G"]),
    (ActionId::PickerCommit, ContextId::DatePicker, &["Return"]),
    // The entries overlay (r4 chunk 10, D-TS2): the ladder row plus
    // the tab walk (the vi preset's per-view row pattern).
];

static VI_S4: &[(ActionId, ContextId, &[&str])] = &[
    // The alarm window (T-22, #805): the same window-local grammar —
    // the arrows are the cursors (the menu-cursor vocabulary) and the
    // single keys fire the verbs (the context scopes them; nothing
    // collides in normal mode).
];

static VI_S6: &[(ActionId, ContextId, &[&str])] = &[
    // The labels overlay (UX R-3 D-2, #789): Ctrl+Shift+l is unbound in
    // normal mode here; the overlay's own context carries the
    // ladder + tab rows (the entries-overlay's vi pattern).
    (
        ActionId::LabelManage,
        ContextId::TaskDetail,
        &["Ctrl+Shift+l"],
    ),
    // The roster-only mount's stroke (tag-color plan D-7, US-2): the
    // same action carries the same mnemonic across its contexts.
    (ActionId::LabelManage, ContextId::Board, &["Ctrl+Shift+l"]),
    (
        ActionId::LabelOverlayDismiss,
        ContextId::Labels,
        &["Escape"],
    ),
    // The export dialog's Escape rung (the J2 export plan W-1's
    // close callback): the dialog context is a total mask; the
    // close dispatches nothing (US-1/AC-2).
    (
        ActionId::ExportDialogClose,
        ContextId::ExportDialog,
        &["Escape"],
    ),
];
