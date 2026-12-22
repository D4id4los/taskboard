// SPDX-License-Identifier: AGPL-3.0-only

//! The keybind context stack (round-5 chunk 7, D-KS1): the
//! declarative replacement for `KeymapShell::chain`'s boolean
//! reconstruction. A scope is a registration row evaluated (pulled)
//! at intercept time from already-mirrored state — no stored
//! registrations, so none can outlive its surface (the P5-class
//! stale-scope trap is avoided by construction: every arming
//! condition is a fact the adapter re-reads per keystroke).
//!
//! Ordering (round plan §4.7): focused-element scopes (innermost
//! first) → enclosing surface scopes (innermost first) → view → mode
//! → global. [`scope_stack`] is pure — no slint types; the adapter
//! passes the pulled facts in [`ScopeInputs`].

use std::collections::BTreeMap;

use crate::actions::ContextId;
use crate::shell::KeymapShell;
use crate::view_state::Flow;

/// The facts one intercept (or refresh pass) pulls for
/// [`scope_stack`]. Every field is already-mirrored state — nothing
/// here is stored between keystrokes (D-KS1's self-healing rule).
#[derive(Debug, Clone, Copy)]
pub struct ScopeInputs<'a> {
    /// The shell's mode/menu/modal mirrors (the legacy chain's
    /// inputs, verbatim).
    pub shell: &'a KeymapShell,
    /// The due/scheduled picker panel is mounted (`due_picker.is_some()`
    /// in the adapter). Together with the `Flow::EditDate` flow and a
    /// non-focused grid this arms the F11 field-phase head (D-δ1).
    pub picker_open: bool,
    /// `EditingFacts.editor-focus-count > 0`: the multi-line editor's
    /// element scope rides the head (D-δ2).
    pub editor_focus: bool,
    /// The view-state flow, pulled per intercept (the `EditDate`
    /// arming's other half).
    pub flow: &'a Flow,
    /// The chain's flow tags, innermost first (D-H6/D9): the
    /// concatenation walk's input. Callers that don't describe a
    /// chain (the legacy synthetic states) pass empty — the legacy
    /// boolean arms stay as the fallback.
    pub chain: &'a [crate::surfaces::FlowTag],
    /// The pending stroke at the key doorway (`None` everywhere else —
    /// refresh-pass hint chains never arm the deltas).
    pub stroke: Option<crate::keymap::Stroke>,
    /// Whether the caller is the key doorway (`intercept`). The two
    /// deltas arm ONLY there: resolution happens at the doorway, so
    /// that is the only place a new context can change outcomes; the
    /// refresh-pass hint chains stay byte-legacy.
    pub at_key_doorway: bool,
    /// The live keymap preset (M3b-3c, #691): the editor-Normal mask
    /// head is vi-only (the ruled carve R-1(a)), so the stack must
    /// know which grammar is live. The legacy arms never read it.
    pub preset: crate::keymap::Preset,
}

impl ScopeInputs<'_> {
    /// D-δ1's arming predicate: the picker's FIELD phase — the
    /// `EditDate` flow holds, the picker panel is mounted, and the
    /// grid does NOT hold slint focus (the grid phase already rides
    /// the head through `date_picker_grid`).
    #[must_use]
    pub fn picker_field_phase(&self) -> bool {
        matches!(self.flow, Flow::EditDate { .. })
            && self.picker_open
            && !self.shell.date_picker_grid
    }

    /// D-δ1's ladder exemption: bare Return and bare Escape stay with
    /// the field. Both are pinned journeys
    /// (`the_due_picker_journeys_reach_the_boundary`: the field's
    /// Return commits the typed date; the field phase's Escape is the
    /// phase step back) — the field-phase head serves only the
    /// chord-class and month-navigation strokes, never these two.
    #[must_use]
    pub fn field_phase_head_exempt(&self) -> bool {
        let Some(stroke) = self.stroke else {
            return false;
        };
        is_bare(stroke) && matches!(stroke.named_name(), Some("Return" | "Escape"))
    }

    /// Whether the field-phase picker head arms under these facts.
    #[must_use]
    pub fn field_phase_head_arms(&self) -> bool {
        self.at_key_doorway && self.picker_field_phase() && !self.field_phase_head_exempt()
    }

    /// The `EditorNormal` mask head's arming predicate (M3b-3c,
    /// #691): doorway-only like the other deltas — the refresh-pass
    /// hint chains stay byte-legacy.
    #[must_use]
    pub fn editor_normal_mask_arms(&self) -> bool {
        self.at_key_doorway
            && editor_normal_rests(self.flow, self.shell.mode, self.preset, self.editor_focus)
    }
}

/// The armed vi description editor's shared arming core (M3b-3c,
/// #691, R-1(a) 2026-12-04): the flow + focus + preset facts both the
/// first-Escape doorway arm and the mask/pull-carve rest predicate
/// read. Exactly the editor table's arming facts plus the preset.
fn editor_armed_vi(flow: &Flow, preset: crate::keymap::Preset, editor_focus: bool) -> bool {
    editor_focus
        && preset == crate::keymap::Preset::Vi
        && matches!(flow, Flow::EditDescription { .. })
}

/// The armed editor resting at editor-Normal (M3b-3c, #691): the
/// shared predicate of the D20 pull's carve and the `EditorNormal`
/// mask head — the armed vi description editor and the mode AT rest.
/// Every other preset, mode, flow, or focusless state keeps today's
/// machine (the truth tables' negative rows are the guard).
#[must_use]
pub fn editor_normal_rests(
    flow: &Flow,
    mode: crate::router::Mode,
    preset: crate::keymap::Preset,
    editor_focus: bool,
) -> bool {
    mode == crate::router::Mode::Normal && editor_armed_vi(flow, preset, editor_focus)
}

/// The editor-Normal inert-printable-or-deletion consume (the #1858
/// printable and #1862 deletion-keys operator rulings, both
/// 2026-12-12, option (a)): while the armed vi description editor
/// rests at editor-Normal, a stroke that would MUTATE the buffer is
/// consumed, not delivered. Two classes qualify: a printable the vi
/// editor table did NOT claim (#1858 — it must not type itself into
/// the buffer under a resting mode), and a bare Backspace or Delete
/// (#1862 — vi users expect nothing from the deletion keys at Normal;
/// "do nothing", deliberately NOT a remap onto the ladder, Backspace
/// is not `h`). The first class's stroke classification is the
/// monopoly's (`is_monopolizable`: every bare printable plus Space,
/// the reclassified printable text). Shift rides along on both
/// classes — it is not a chord (printables fold it into the
/// character; named keys carry it raw, so `Shift+Delete` is a
/// distinct stroke and inert by the same clause) — while Ctrl/Alt/Meta
/// chords keep today's yield for both. The other named keys never
/// qualify, so the field's own grammar survives verbatim — plain
/// Return inserts its newline, Shift+Return commits through
/// `accepted`, Escape is the mask's dismiss rung — and the caret-only
/// keys (arrows, Home/End, the paging keys) keep today's delivery.
/// The ladder letters satisfy this predicate too but never reach the
/// consume point: `editor_scope_arm` claims them ahead of the
/// resolver (the strip's ordering is the guard; no second ladder
/// table). Wired in the resolver's `Unhandled` arm, AFTER the
/// notification fallback — which, since Decision 26.10 (#1857),
/// defers to mask-headed chains: at editor-Normal the D-N1 grammar's
/// letters no longer claim the stroke ahead of this consume; the
/// verb letters starve INTO it (they are printables here), and
/// Down/Up decline it as caret-only keys (today's delivery). The
/// deletion keys never overlap the grammar's strokes.
#[must_use]
pub fn editor_normal_printable_or_deletion_is_inert(
    editor_normal_rest: bool,
    stroke: crate::keymap::Stroke,
) -> bool {
    editor_normal_rest
        && !stroke.ctrl
        && !stroke.alt
        && !stroke.meta
        && (stroke.is_monopolizable()
            || matches!(stroke.named_name(), Some("Backspace" | "Delete")))
}

/// The first-Escape doorway arm (M3b-3c, #691, R-1(a) 2026-12-04):
/// inside the armed vi description editor in Insert, bare Escape with
/// no pending keymap prefix arms editor-Normal — the resolver is not
/// fed, the flow untouched, the editor stays mounted and focused, and
/// the ladder arms. The `!prefix_pending` clause is the monopoly's
/// precedent (U-1): a pending keymap prefix owns the next stroke. The
/// second Escape is the resolver's dismiss (R-2(a)) — the arm
/// requires the Insert phase, so at Normal it never fires.
#[must_use]
pub fn editor_normal_arms(
    flow: &Flow,
    mode: crate::router::Mode,
    preset: crate::keymap::Preset,
    editor_focus: bool,
    stroke: crate::keymap::Stroke,
    prefix_pending: bool,
) -> bool {
    !prefix_pending
        && mode == crate::router::Mode::Insert
        && is_bare(stroke)
        && stroke.named_name() == Some("Escape")
        && editor_armed_vi(flow, preset, editor_focus)
}

/// The independent-popover family's boolean arms (the #1744 quota,
/// the #2111 setter, the #2150 pause editor and create form — the
/// fielded-popover type rule's masked members), extracted from
/// [`scope_stack`]'s boolean ladder so each new member appends HERE
/// without growing the walk past the house's function-length law.
/// Each arm returns the same shape: the arming head + `ViInsert` +
/// `Global` (the head masks, so `masks()` membership makes the
/// VISIBLE chain the head alone).
fn independent_popover_mask_arm(shell: &KeymapShell) -> Option<Vec<ContextId>> {
    if shell.habit_quota {
        // The habit quota popover's mask (#1744): non-flow modal mounted on
        // `AnchoredOverlayHost` (the `export_dialog` / `habit_history` twin).
        return Some(vec![
            ContextId::HabitQuota,
            ContextId::ViInsert,
            ContextId::Global,
        ]);
    }
    if shell.timer_setter {
        // The timer setter popover's mask (#2111, operator ruling
        // 2026-12-21 option B — the `habit_quota` twin): while the
        // panel holds, NO key resolves against the view beneath it —
        // the head binds nothing, so every stroke the panel's own
        // arms/stops do not claim starves behind the mask, and the
        // Global chords (menu, undo-picker, history, row menu, the vi
        // view flips) are inert until the doorway Escape dismisses it.
        return Some(vec![
            ContextId::TimerSetter,
            ContextId::ViInsert,
            ContextId::Global,
        ]);
    }
    if shell.habit_pause {
        // The habit pause editor's mask (#2150, operator ruling
        // 2026-12-21 option 1 — the `habit_quota` twin, the fielded
        // popover type rule): while the editor holds, NO key resolves
        // against the view beneath it — the head binds nothing, so
        // every stroke the editor's own arms/stops do not claim
        // starves behind the mask, and the Global chords are inert
        // until the doorway Escape dismisses it.
        return Some(vec![
            ContextId::HabitPause,
            ContextId::ViInsert,
            ContextId::Global,
        ]);
    }
    if shell.habit_create {
        // The habit create form's mask (#2150, operator ruling
        // 2026-12-21 option 1 — the `habit_quota` twin, the fielded
        // popover type rule): while the form holds, NO key resolves
        // against the view beneath it — the head binds nothing, so
        // every stroke the form's own arms/stops do not claim starves
        // behind the mask, and the Global chords are inert until the
        // doorway Escape dismisses it.
        return Some(vec![
            ContextId::HabitCreate,
            ContextId::ViInsert,
            ContextId::Global,
        ]);
    }
    if shell.series_pause {
        // The series pause editor's mask (#2154, operator ruling
        // 2026-12-21 — the fielded-popover type rule's last unmasked
        // member): while the editor holds, NO key resolves against
        // the detail beneath it — the head binds nothing, so every
        // stroke the editor's own arms/stops do not claim starves
        // behind the mask, and the Global chords are inert until the
        // doorway Escape dismisses it.
        return Some(vec![
            ContextId::SeriesPause,
            ContextId::ViInsert,
            ContextId::Global,
        ]);
    }
    None
}

/// The date editor's completed masking head (#2158, operator ruling
/// 2026-12-21 — the fielded-popover type rule, Decision 55): the
/// declared `FlowTag::EditDate` head, completed with the picker's
/// grammar context INSERTED AT THE FRONT exactly while the picker
/// phases arm (D25/D-δ1 — the same one-line predicate the D25 push in
/// `scope_stack` repeats for the tail chain; append and insert are
/// different shapes, so the predicate is spelled twice — both sites
/// carry the D25/D-δ1 names and are greppable twins). The picker
/// grammar must PRECEDE the mask: `Keymap::visible_chain` truncates
/// at the FIRST masking context, so a head-leading `DatePicker` keeps
/// the picker's rows reachable in the picker phases while everything
/// below the `DateEditor` head starves; the bare Return/Escape
/// exemption rides inside `field_phase_head_arms`. Consumed by BOTH
/// call sites — the chain walk (the declared `Flow::EditDate` head)
/// and the `date_editor` boolean fallback arm (the legacy synthetic
/// states the chain facts don't describe).
fn date_editor_scope_head(inputs: &ScopeInputs<'_>, bare_head: &[ContextId]) -> Vec<ContextId> {
    if inputs.shell.date_picker_grid || inputs.field_phase_head_arms() {
        let mut head = bare_head.to_vec();
        head.insert(0, ContextId::DatePicker);
        head
    } else {
        bare_head.to_vec()
    }
}

/// The ordered context stack under the pulled facts. Byte-equal to
/// the retired `KeymapShell::chain` for every legacy state (the T-S1
/// port checklist pins every shape); the two declared deltas are the
/// field-phase picker head (D-δ1) and the editor head (D-δ2).
#[must_use]
pub fn scope_stack(inputs: &ScopeInputs) -> Vec<ContextId> {
    let shell = inputs.shell;
    if shell.menu.open {
        return vec![ContextId::Menu];
    }
    // The chain concatenation (D-H6/D9): the levels' declared
    // contexts innermost-first, stopping at the first masking head.
    // The nested children declare empty heads (`FlowTag::scope_head`'s
    // `_` arm), so for every reachable state the walk finds the mask
    // at the same position the flat single-level read did —
    // byte-equal. The boolean arms below stay as the fallback for the
    // legacy synthetic states the chain facts don't describe (the
    // T-S1 checklist).
    for tag in inputs.chain {
        let head = tag.scope_head();
        if !head.is_empty() {
            // The date editor's phase-aware head completion (#2158,
            // D25/D-δ1): the declared EditDate head gains the picker
            // grammar at its front while the picker phases arm —
            // see `date_editor_scope_head`.
            if matches!(tag, crate::surfaces::FlowTag::EditDate) {
                return date_editor_scope_head(inputs, head);
            }
            return head.to_vec();
        }
    }
    // The five masking modals' heads are each kind's declaration
    // (D-H6/D10 — `FlowTag::scope_head`); the arming facts stay the
    // `KeymapShell` booleans. Byte-equal to the retired hard-coded
    // vectors for every legacy state (the T-S1 checklist).
    if shell.palette {
        // The palette is the second modal context (D8).
        return crate::surfaces::FlowTag::Palette.scope_head().to_vec();
    }
    if shell.focus_overlay {
        // The concentration overlay is the third modal context (#496).
        return crate::surfaces::FlowTag::FocusMode.scope_head().to_vec();
    }
    if shell.track_entries {
        // The time-entries overlay is the fourth modal context
        // (r4 chunk 10, D-TS2).
        return crate::surfaces::FlowTag::TrackEntries.scope_head().to_vec();
    }
    if shell.review_walk {
        // The review walk is the fifth modal context (DR-7 chunk 3,
        // #638).
        return crate::surfaces::FlowTag::ReviewWalk.scope_head().to_vec();
    }
    if shell.capture_dialog {
        // The capture dialog's mask (#2157, the fielded-popover type
        // rule's fourth member): the flow-mirrored twin's fallback
        // arm — it serves the legacy synthetic states the chain facts
        // don't describe (the T-S1 checklist pattern); every real
        // state rides the DECLARED `FlowTag::Capture` head through
        // the chain walk above, byte-equal either way.
        return crate::surfaces::FlowTag::Capture.scope_head().to_vec();
    }
    if shell.date_editor {
        // The due/scheduled date editor's mask (#2158, operator
        // ruling 2026-12-21 — the fielded-popover type rule):
        // flow-backed, so the arm mirrors the walk's completed head
        // (`date_editor_scope_head` — the picker phases complete it
        // with the `DatePicker` grammar, D25/D-δ1). The arm serves
        // the legacy synthetic states the chain facts don't
        // describe (the census's Side-A truth); the chain walk
        // shadows it for every real state.
        return date_editor_scope_head(inputs, crate::surfaces::FlowTag::EditDate.scope_head());
    }
    if shell.notification_surface {
        // The notification surface's ENGAGED mask (US-6/W-6, D-N1):
        // the r5 alarm letter at engagement — the grammar owns the
        // keyboard exactly while the surface is engaged.
        return vec![ContextId::NotificationSurface];
    }
    if shell.export_dialog {
        // The export dialog's mask (the J2 export plan W-1): the
        // adapter-owned VM's modal context — the dialog's fields
        // ride `ViInsert` masking and the Escape close lives in the
        // head context.
        return vec![
            ContextId::ExportDialog,
            ContextId::ViInsert,
            ContextId::Global,
        ];
    }
    if shell.habit_history {
        // The habit history dialog's mask (#1743): non-flow modal mounted on
        // `ModalDialogHost` (the `export_dialog` precedent).
        return vec![
            ContextId::HabitHistory,
            ContextId::ViInsert,
            ContextId::Global,
        ];
    }
    if let Some(arm) = independent_popover_mask_arm(shell) {
        return arm;
    }
    if shell.habit_editor {
        // The full habit editor's mask (#1780): the mounted variant's
        // modal context (the `habit_history`/`export_dialog` shape) —
        // ahead of the mode arms so the head binding resolves EVEN in
        // the insert phase (a focused field never swallows the
        // editor's Escape).
        return vec![
            ContextId::HabitEditor,
            ContextId::ViInsert,
            ContextId::Global,
        ];
    }
    if shell.undo_picker {
        // The undo branch picker's mask (#1693, Batch 2a ruling 8b):
        // non-flow modal mounted on `ModalDialogHost` (the `habit_history` /
        // `habit_quota` twin).
        return vec![
            ContextId::UndoPicker,
            ContextId::ViInsert,
            ContextId::Global,
        ];
    }
    if shell.cascade_confirm {
        // The cascade confirm overlay's mask (#700 chunk 2): non-flow
        // modal mounted on `ModalDialogHost` (the `habit_history` /
        // `undo_picker` twin) — the dismissal rung heads the ladder
        // while the armed bound-account posture holds.
        return vec![
            ContextId::CascadeConfirm,
            ContextId::ViInsert,
            ContextId::Global,
        ];
    }
    // The armed editor's editor-Normal mask (M3b-3c, #691, R-1(a)):
    // the vi description editor resting at Normal rides the total
    // mask head — the editor table owns the ladder letters ahead of
    // the resolver, this context carries the dismiss rung, and the
    // vi-Normal app grammar starves behind it. Doorway-only like the
    // other deltas; the mask's Escape row is shared data
    // (`MODAL_DISMISS_ROWS`).
    if inputs.editor_normal_mask_arms() {
        return vec![ContextId::EditorNormal];
    }
    let mut chain = Vec::with_capacity(5);
    // D-δ2: the editor element scope rides the head (non-masking,
    // keymap-unbound — its verbs are the command tables, not rows).
    // Doorway-only: the refresh-pass hint chains stay byte-legacy.
    if inputs.editor_focus && inputs.at_key_doorway {
        chain.push(ContextId::Editor);
    }
    // The picker surface's scope: the grid phase (round-3 D25) and —
    // the F11 delta — the field phase (D-δ1), both non-masking. The
    // field-phase arm carries the Return/Escape exemption.
    if shell.date_picker_grid || inputs.field_phase_head_arms() {
        chain.push(ContextId::DatePicker);
    }
    if shell.mode == crate::router::Mode::Insert {
        chain.push(ContextId::ViInsert);
        chain.push(ContextId::Global);
        return chain;
    }
    if let Some(view) = shell.view {
        chain.push(view);
    }
    chain.push(ContextId::ViNormal);
    chain.push(ContextId::Global);
    chain
}

/// The notification surface's pre-engagement grammar (US-6/W-6,
/// D-N1): the strokes the surface claims while rows are visible —
/// the walk pair and the seven per-verb keys, plain (unmodified)
/// only. Escape is deliberately absent: it never arms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationGrammar {
    /// `direction`: 1 = `MenuNext` (Down), −1 = `MenuPrevious` (Up).
    Walk(i32),
    Verb(crate::router::NotificationVerb),
}

/// The stroke's grammar reading, `None` when the stroke is not the
/// surface's (any modifier disqualifies — the plain-key law).
#[must_use]
pub fn notification_grammar_stroke(stroke: &crate::keymap::Stroke) -> Option<NotificationGrammar> {
    use crate::router::NotificationVerb as V;
    if stroke.ctrl || stroke.alt || stroke.meta {
        return None;
    }
    match (stroke.key, stroke.shift) {
        ('\u{F701}', false) => Some(NotificationGrammar::Walk(1)),
        ('\u{F700}', false) => Some(NotificationGrammar::Walk(-1)),
        ('d', false) => Some(NotificationGrammar::Verb(V::Dismiss)),
        ('e', false) => Some(NotificationGrammar::Verb(V::Done)),
        ('s', false) => Some(NotificationGrammar::Verb(V::Snooze)),
        ('m', false) => Some(NotificationGrammar::Verb(V::Mute)),
        ('c', false) => Some(NotificationGrammar::Verb(V::Cancel)),
        ('t', false) => Some(NotificationGrammar::Verb(V::TrackStart)),
        ('o', false) => Some(NotificationGrammar::Verb(V::Open)),
        _ => None,
    }
}

/// The printable monopoly (D-KS2): while a text field holds slint
/// focus, it claims every monopolizable stroke outright — `intercept`
/// rejects (returns `Unhandled`) before any scope or resolver step,
/// so the focused field receives the key. Gated on the insert mode:
/// in every flowless state the D20 pull makes the mode Insert exactly
/// while `text_focus > 0`, so the gate reproduces today's insert-mask
/// protection verbatim (an assertion in T-M1) while keeping the vi
/// preset's Normal-mode editor ladder reachable. A pending keymap
/// prefix owns the next stroke (`C-x u` while typing is the undo, an
/// unbound follower aborts and is consumed) — the field never sees a
/// prefix's follower, exactly as under the retired insert mask.
#[must_use]
pub fn monopoly_declines(
    mode: crate::router::Mode,
    text_focus: usize,
    prefix_pending: bool,
    stroke: crate::keymap::Stroke,
) -> bool {
    mode == crate::router::Mode::Insert
        && text_focus > 0
        && !prefix_pending
        && !stroke.ctrl
        && !stroke.alt
        && !stroke.meta
        && stroke.is_monopolizable()
}

// The retired special cases (D-KS4), as declarative arms evaluated
// at the key doorway. Each arming fact is exactly the condition the
// imperative special case tested; each fires exactly where its
// original block fired (before the resolver, after the monopoly).
// The pin journeys are the acceptance contract — none of their
// assertions may move.

/// Which dropdown ladder global reports open (r4 D39/D40, round-5
/// D6 — the widgets' facts globals).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LadderGlobal {
    /// `SettingsBoardFacts.open` — a remote row's local-board picker flyout.
    SettingsBoard,
    /// `BoardBarFacts.open` — the board-bar segment flyout.
    BoardBar,
    /// `TimeFieldFacts.open` — the quick-list flyout.
    TimeField,
    /// `DropdownFacts.open` with a task-detail consumer (round-9
    /// chunk 15 D-7): the detail's importance/urgency dropdown
    /// flyout. Checked LAST — the settings/board-bar globals are
    /// read first, so this arm only catches the detail's own pickers
    /// (a settings dropdown's open fact never reaches it).
    TaskDetailPriority,
}

/// The dropdown ladders' decline arm (special case D): while a
/// flyout is open, its keys decline the single key path — the
/// focused widget's modal arm owns them. Reproduces the retired
/// closure's stroke sets verbatim: the three selector ladders
/// decline the arrows (any modifiers), emacs' C-n/C-p, and
/// Escape/Return; the quick-list ladder declines the arrows, Escape
/// and Return (no chords).
#[must_use]
pub fn dropdown_ladder_declines(open: Option<LadderGlobal>, stroke: crate::keymap::Stroke) -> bool {
    let arrow = matches!(stroke.named_name(), Some("Up" | "Down"));
    let escape_or_return = matches!(stroke.named_name(), Some("Escape" | "Return"));
    match open {
        Some(
            LadderGlobal::SettingsBoard | LadderGlobal::BoardBar | LadderGlobal::TaskDetailPriority,
        ) => arrow || escape_or_return || (stroke.ctrl && (stroke.key == 'n' || stroke.key == 'p')),
        Some(LadderGlobal::TimeField) => arrow || escape_or_return,
        None => false,
    }
}

/// The timer setter's dismissal arm (special case A, r4 D33): bare
/// Escape ahead of the resolver — the panel is presentation state,
/// not a flow, so the dismissal is an explicit decline routed to the
/// existing `clear_timer_setter` funnel (nothing commits; the draft
/// clears with the panel).
#[must_use]
pub fn timer_setter_dismisses(open: bool, stroke: crate::keymap::Stroke) -> bool {
    open && is_bare(stroke) && stroke.named_name() == Some("Escape")
}

/// The habit create form's dismissal arm (round-7 D-7.2, the timer
/// setter's twin): bare Escape ahead of the resolver — the armed form
/// is presentation state, so its Escape is an explicit decline routed
/// to the adapter's disarm funnel (nothing commits). A `Today`-context
/// Escape *binding* would statically shadow Global `TaskMoveCancel`'s
/// Escape on the whole view (exact-match-first resolution) — this arm
/// is the action layer's existing funnel for that shape.
#[must_use]
pub fn habit_create_dismisses(open: bool, stroke: crate::keymap::Stroke) -> bool {
    open && is_bare(stroke) && stroke.named_name() == Some("Escape")
}

/// The habit pause editor's dismissal arm (D3a W-7, #1208): the
/// create form's twin — bare Escape ahead of the resolver while the
/// section-level editor is mounted. The editor's date field holds
/// the insert phase (the D20 pull), so the dismissal must live in
/// the funnel: the resolver never sees the stroke from this surface.
#[must_use]
pub fn habit_pause_dismisses(open: bool, stroke: crate::keymap::Stroke) -> bool {
    open && is_bare(stroke) && stroke.named_name() == Some("Escape")
}

/// The series pause editor's dismissal arm (#2154, the twins'
/// shape — the operator's fielded-popover type rule): bare Escape
/// ahead of the resolver — the armed editor is presentation state,
/// so its Escape is an explicit decline routed to the adapter's
/// disarm funnel (cancel writes nothing). Today no arm exists and
/// the Global `TaskMoveCancel` Escape row resolves BENEATH the open
/// editor (the walk cancel runs while the editor stays open) — the
/// leak this arm closes.
#[must_use]
pub fn series_pause_dismisses(open: bool, stroke: crate::keymap::Stroke) -> bool {
    open && is_bare(stroke) && stroke.named_name() == Some("Escape")
}

/// The due editor's Down arm (special case B, r2 D25 / round-3 D10):
/// while the `EditDate` flow holds, bare Down opens the picker
/// grid-focused — or, with the picker already open, performs the
/// field→grid focus hand-over. The stateful mechanics stay in the
/// adapter (`open_due_picker` / `FocusHandover::Grid`); the arm here
/// is only the declaration of which stroke under which fact fires it.
#[must_use]
pub fn due_down_arms(edit_date_flow: bool, stroke: crate::keymap::Stroke) -> bool {
    edit_date_flow && is_bare(stroke) && stroke.named_name() == Some("Down")
}

/// The date editor's Tab arm (#1829, the operator's 2026-12-07
/// ruling): while the `EditDate` flow holds, the bare Tab pair is the
/// editor unit's walk — Tab forwards, Shift+Tab backwards (the shift
/// is the direction bit; every other modifier never arms). The
/// stateful mechanics stay in the adapter; the arm here is only the
/// declaration of which stroke under which fact fires it. Consumed in
/// the special-scope arms ahead of the resolver exactly like
/// [`due_down_arms`]: the insert-mode chain binds neither stroke (the
/// recorded `walk_to` idiom — a ladder step onto a field makes the
/// walk stroke the native Tab), so a keymap row could never see them.
#[must_use]
pub fn due_tab_walks(edit_date_flow: bool, stroke: crate::keymap::Stroke) -> bool {
    edit_date_flow
        && !stroke.ctrl
        && !stroke.alt
        && !stroke.meta
        && stroke.named_name() == Some("Tab")
}

/// A masked popover's walk arm (#2090 the timer setter, #2102 the
/// habit quota; the [`due_tab_walks`] twin): while the popover holds,
/// the bare Tab pair is the panel's mask walk — Tab forwards,
/// Shift+Tab backwards (the shift is the direction bit, read at the
/// call site; every other modifier never arms). Consumed in the
/// special-scope arms ahead of the resolver exactly like
/// [`due_tab_walks`], one arm per popover (the setter passes
/// `timer_setter_open`, the quota `habits_quota_open`): from a field
/// the insert-mode chain binds no Tab (the native traversal would
/// move, then leak out of the popover the moment a non-field stop
/// flipped the mode — the clamp is the containment mechanism), and
/// from the open grab the view chain's Tab would resolve a view verb
/// over the panel. A masking *head* would retire every `ViNormal`
/// verb over the open panel (the setter letter) — the arms claim only
/// the two strokes each.
#[must_use]
pub fn popover_walks(open: bool, stroke: crate::keymap::Stroke) -> bool {
    open && !stroke.ctrl && !stroke.alt && !stroke.meta && stroke.named_name() == Some("Tab")
}

/// The mask walk's clamp step (US-2/W-2, D-W2; #2090's shared
/// spelling): the next stop within `extent` from `cursor` — forwards,
/// or backwards when `backwards`; the degenerate extent (≤ 1) stays
/// on 0. ONE function states the arithmetic (#1034's one-statement
/// law): the interpret walk tail and the masked popovers' Tab arms
/// (the setter #2090, the quota #2102) all consume this verdict, so
/// the clamp can never fork.
#[must_use]
pub fn mask_walk_next(extent: i32, cursor: i32, backwards: bool) -> i32 {
    if extent <= 1 {
        0
    } else if backwards {
        (cursor + extent - 1) % extent
    } else {
        (cursor + 1) % extent
    }
}

/// No modifier at all (the retired arms compared against the bare
/// parsed stroke).
const fn is_bare(stroke: crate::keymap::Stroke) -> bool {
    !stroke.ctrl && !stroke.alt && !stroke.shift && !stroke.meta
}

/// The activation reservation (special case C, r4 §2 D18): while an
/// activation stop holds focus, bare Return/Space belong to the
/// focused cell — the resolver is still fed first (prefix semantics
/// preserved), but an `Action` or `Unhandled` answer yields to the
/// cell. Disjoint from the monopoly by the facts (an activation stop
/// is not a text field — T-M4). `activation_focus` is the caller's OR
/// over the publisher sets — the task view's closed-cell stops and,
/// since the Decision 26.7 toolbar pilot (#1926), the toolbar
/// view-switcher's segments.
#[must_use]
pub fn activation_reserved(
    activation_focus: bool,
    menu_open: bool,
    palette: bool,
    stroke: crate::keymap::Stroke,
) -> bool {
    activation_focus
        && !menu_open
        && !palette
        && (stroke.key == '\n' || stroke.key == ' ')
        && is_bare(stroke)
}

/// The concentration overlay's note-commit yield (#2190, decision
/// 12-B): while the overlay holds and its note field (the only text
/// field it mounts) holds slint focus, bare Return belongs to the
/// focused field — declined ahead of the resolver, whose `FocusMode`
/// head would otherwise consume the stroke as `MenuInvoke`, so the
/// field's own `accepted` commits the note (the ruling's field leg).
/// The `activation_reserved` Return half's twin, keyed on the text
/// focus instead of the activation stops; mode-independent by
/// declaration (the focus-conditional is the ruling's semantics, and
/// the mode-flip arm has already flipped Insert by the time the call
/// site runs). A pending keymap prefix owns the next stroke (the
/// monopoly's clause), so the field never sees a prefix follower.
#[must_use]
pub fn focus_note_return_yields(
    focus_overlay: bool,
    text_focus: usize,
    prefix_pending: bool,
    stroke: crate::keymap::Stroke,
) -> bool {
    focus_overlay && text_focus > 0 && !prefix_pending && stroke.key == '\n' && is_bare(stroke)
}

/// One editor-scope command (D-KS3): what the adapter performs on the
/// focused editor target through the seam. The command model is
/// motion/surgery-neutral — the adapter computes the new text and
/// cursor byte offsets, the widget applies them to its `TextInput`
/// (the L1 boundary chunk 2 set: Rust never touches `TextInput`
/// internals; the widget's `invoke-editor-command` handler does).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorCommand {
    /// C-b: one character back.
    CursorBackward,
    /// C-f: one character forward.
    CursorForward,
    /// C-p: one logical line up (documented leniency: logical lines,
    /// not visual — `TextInput` cursor APIs give offsets only).
    LineUp,
    /// C-n: one logical line down.
    LineDown,
    /// C-a: line start.
    LineStart,
    /// C-e: line end.
    LineEnd,
    /// C-k: kill to the line end (into the clipboard slot).
    KillToLineEnd,
    /// C-d: delete one character forward (or the selection).
    DeleteForward,
    /// C-Space: set the mark at the cursor.
    SetMark,
    /// C-w: cut the marked region into the clipboard slot.
    CutRegion,
    /// M-w: copy the marked region into the clipboard slot.
    CopyRegion,
    /// C-y: paste the clipboard slot at the cursor.
    Paste,
    /// Shift+Return (≡ the checkmark) and C-c C-c: commit through
    /// the existing `accepted` funnel.
    Commit,
    /// C-c C-k: the flow's discard — the same outcome as Escape
    /// today (the existing settle, never a new one). Escape itself
    /// is NOT rebound (the plan's explicit ruling).
    Discard,
    /// vi's `i`: back to insert — the shell's mode flip.
    EnterInsert,
}

impl EditorCommand {
    /// The widget-seam command code (see `ui/editor-scope.slint`'s
    /// table — kept in step by this mapping and the seam's comment).
    #[must_use]
    pub const fn code(self) -> i32 {
        match self {
            Self::CursorBackward => 0,
            Self::CursorForward => 1,
            Self::LineUp => 2,
            Self::LineDown => 3,
            Self::LineStart => 4,
            Self::LineEnd => 5,
            Self::KillToLineEnd => 6,
            Self::DeleteForward => 7,
            Self::SetMark => 8,
            Self::CutRegion => 9,
            Self::CopyRegion => 10,
            Self::Paste => 11,
            Self::Commit => 12,
            Self::Discard => 13,
            Self::EnterInsert => 14,
        }
    }
}

/// The editor command table (D-KS3): spelled strokes → commands per
/// preset. A `BTreeMap` for deterministic lookup order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EditorTable(BTreeMap<Vec<crate::keymap::Stroke>, EditorCommand>);

impl EditorTable {
    /// The exact binding, if any.
    #[must_use]
    pub fn exact(&self, seq: &[crate::keymap::Stroke]) -> Option<EditorCommand> {
        self.0.get(seq).copied()
    }

    /// Whether any binding starts with `seq` (the prefix test).
    #[must_use]
    pub fn has_prefix(&self, seq: &[crate::keymap::Stroke]) -> bool {
        self.0.keys().any(|binding| binding.starts_with(seq))
    }

    fn bind(&mut self, spellings: &[&str], command: EditorCommand) {
        let seq = crate::keymap::stroke::parse_sequence(spellings.iter().copied())
            .expect("editor table spellings parse (const data)");
        self.0.insert(seq, command);
    }
}

/// The preset's editor command table (D-KS3). The emacs set is the
/// dispatch §8 list verbatim; the vi set is the deliberate strip
/// (h, l, j, k, 0, $, x, i — recorded; no yank/register grammar).
/// The `AltGr` limitation is recorded at the emacs M-w row (stage-1
/// plan §8): `AltGr` surfaces as Ctrl+Alt, which the table does not
/// bind — M-w is unreachable while `AltGr` is held, a layout-level
/// leniency, never a misfire.
#[must_use]
pub fn editor_table(preset: crate::keymap::Preset) -> EditorTable {
    let mut table = EditorTable::default();
    match preset {
        crate::keymap::Preset::Standard => {}
        crate::keymap::Preset::Emacs => {
            table.bind(&["Ctrl+b"], EditorCommand::CursorBackward);
            table.bind(&["Ctrl+f"], EditorCommand::CursorForward);
            table.bind(&["Ctrl+p"], EditorCommand::LineUp);
            table.bind(&["Ctrl+n"], EditorCommand::LineDown);
            table.bind(&["Ctrl+a"], EditorCommand::LineStart);
            table.bind(&["Ctrl+e"], EditorCommand::LineEnd);
            table.bind(&["Ctrl+k"], EditorCommand::KillToLineEnd);
            table.bind(&["Ctrl+d"], EditorCommand::DeleteForward);
            table.bind(&["Ctrl+Space"], EditorCommand::SetMark);
            table.bind(&["Ctrl+w"], EditorCommand::CutRegion);
            table.bind(&["Alt+w"], EditorCommand::CopyRegion);
            table.bind(&["Ctrl+y"], EditorCommand::Paste);
            table.bind(&["Ctrl+c", "Ctrl+c"], EditorCommand::Commit);
            table.bind(&["Ctrl+c", "Ctrl+k"], EditorCommand::Discard);
        }
        crate::keymap::Preset::Vi => {
            table.bind(&["h"], EditorCommand::CursorBackward);
            table.bind(&["l"], EditorCommand::CursorForward);
            table.bind(&["j"], EditorCommand::LineDown);
            table.bind(&["k"], EditorCommand::LineUp);
            table.bind(&["0"], EditorCommand::LineStart);
            table.bind(&["$"], EditorCommand::LineEnd);
            table.bind(&["x"], EditorCommand::DeleteForward);
            table.bind(&["i"], EditorCommand::EnterInsert);
        }
    }
    table
}

/// The editor state one command reads (D-KS3): the buffer, the
/// cursor and mark as UTF-8 byte offsets, and the single-slot
/// clipboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorState<'a> {
    pub buffer: &'a str,
    pub cursor: usize,
    pub mark: Option<usize>,
    pub clipboard: Option<&'a str>,
}

/// One command's outcome (D-KS3): the replacement text (`None` = the
/// buffer is untouched), the new cursor, the new mark, and the new
/// clipboard slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorEdit {
    pub text: Option<String>,
    pub cursor: usize,
    pub mark: Option<usize>,
    pub clipboard: Option<String>,
}

/// The editor command arithmetic (D-KS3), pure: the adapter feeds the
/// widget-mirrored state and writes the outcome back through the
/// seam. Documented leniencies (backlog-recorded): line motions move
/// by LOGICAL lines (`TextInput` cursor APIs give offsets only —
/// visual-line motion is backlog); C-k at a line end kills nothing
/// (no newline join); C-d deletes one character, never the region.
/// Motions keep the mark (the emacs region semantics: a motion after
/// C-Space extends the region); the region-consuming commands clear
/// it. Commit/Discard/EnterInsert produce no edit here (they ride the
/// adapter's funnels: the commit/discard pair through the description
/// funnel, `EnterInsert` through the mode flip that makes the vi
/// ladder's re-insert reachable — M3b-3c, #691).
#[must_use]
pub fn apply_editor_command(state: &EditorState<'_>, command: EditorCommand) -> EditorEdit {
    let buffer = state.buffer;
    let cursor = floor_boundary(buffer, state.cursor);
    let mut edit = EditorEdit {
        text: None,
        cursor,
        mark: state.mark.map(|mark| floor_boundary(buffer, mark)),
        clipboard: state.clipboard.map(str::to_owned),
    };
    match command {
        EditorCommand::CursorBackward => edit.cursor = boundary_back(buffer, cursor),
        EditorCommand::CursorForward => edit.cursor = boundary_forward(buffer, cursor),
        EditorCommand::LineStart => edit.cursor = line_start(buffer, cursor),
        EditorCommand::LineEnd => edit.cursor = line_end(buffer, cursor),
        EditorCommand::LineUp => {
            let start = line_start(buffer, cursor);
            if start > 0 {
                let prev_end = start - 1;
                let prev_start = line_start(buffer, prev_end);
                edit.cursor = floor_boundary(buffer, (prev_start + cursor - start).min(prev_end));
            }
        }
        EditorCommand::LineDown => {
            let end = line_end(buffer, cursor);
            if end < buffer.len() {
                let next_start = end + 1;
                let next_end = line_end(buffer, next_start);
                let column = cursor - line_start(buffer, cursor);
                edit.cursor = floor_boundary(buffer, (next_start + column).min(next_end));
            }
        }
        EditorCommand::KillToLineEnd => {
            let end = line_end(buffer, cursor);
            if end > cursor {
                edit.clipboard = Some(buffer[cursor..end].to_owned());
                edit.text = Some(splice(buffer, cursor, end, ""));
            }
            edit.mark = None;
        }
        EditorCommand::DeleteForward => {
            if cursor < buffer.len() {
                edit.text = Some(splice(buffer, cursor, boundary_forward(buffer, cursor), ""));
            }
            edit.mark = None;
        }
        EditorCommand::SetMark => edit.mark = Some(cursor),
        EditorCommand::CutRegion | EditorCommand::CopyRegion => {
            if let Some(mark) = edit.mark {
                let (from, to) = (mark.min(cursor), mark.max(cursor));
                if to > from {
                    edit.clipboard = Some(buffer[from..to].to_owned());
                }
                if command == EditorCommand::CutRegion {
                    edit.text = Some(splice(buffer, from, to, ""));
                    edit.cursor = from;
                }
                edit.mark = None;
            }
        }
        EditorCommand::Paste => {
            if let Some(clip) = state.clipboard {
                edit.text = Some(splice(buffer, cursor, cursor, clip));
                edit.cursor = cursor + clip.len();
                edit.mark = None;
            }
        }
        EditorCommand::Commit | EditorCommand::Discard | EditorCommand::EnterInsert => {}
    }
    edit
}

/// The largest scalar boundary ≤ `at` (clamped to the buffer).
fn floor_boundary(text: &str, at: usize) -> usize {
    let mut at = at.min(text.len());
    while at > 0 && !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// One scalar back (multi-byte characters move whole).
fn boundary_back(text: &str, at: usize) -> usize {
    if at == 0 {
        return 0;
    }
    floor_boundary(text, at - 1)
}

/// One scalar forward (multi-byte characters move whole).
fn boundary_forward(text: &str, at: usize) -> usize {
    let mut at = at;
    if at < text.len() {
        at += 1;
        while at < text.len() && !text.is_char_boundary(at) {
            at += 1;
        }
    }
    at
}

fn line_start(text: &str, at: usize) -> usize {
    text[..at].rfind('\n').map_or(0, |pos| pos + 1)
}

fn line_end(text: &str, at: usize) -> usize {
    text[at..].find('\n').map_or(text.len(), |pos| at + pos)
}

fn splice(text: &str, from: usize, to: usize, with: &str) -> String {
    let mut out = String::with_capacity(text.len() - (to - from) + with.len());
    out.push_str(&text[..from]);
    out.push_str(with);
    out.push_str(&text[to..]);
    out
}

/// What the editor table did with one stroke (the resolver's
/// Resolution shape, scope-local).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorClaim {
    /// The table claims the stroke: `intercept` performs the command
    /// and consumes the event.
    Command(EditorCommand),
    /// The stroke entered (or stays in) a pending prefix — consumed,
    /// no command yet.
    Consumed,
    /// A fresh stroke the table doesn't shape at all: the ordinary
    /// resolver feed must see it.
    Pass,
}

/// The editor scope's LOCAL prefix accumulator (D-KS3's recorded
/// decision: the keymap resolver is not reused for editor commands).
/// Same prefix discipline as `KeymapResolver`, one scope-local
/// pending sequence.
#[derive(Debug, Default)]
pub struct EditorResolver {
    pending: Vec<crate::keymap::Stroke>,
}

impl EditorResolver {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            pending: Vec::new(),
        }
    }

    /// Feeds one stroke against the table. A completed prefix's
    /// stray second stroke aborts the accumulation and is consumed
    /// (the resolver's `Aborted` shape) — it does NOT fall through.
    pub fn feed(&mut self, stroke: crate::keymap::Stroke, table: &EditorTable) -> EditorClaim {
        let had_pending = !self.pending.is_empty();
        self.pending.push(stroke);

        if let Some(command) = table.exact(&self.pending) {
            self.pending.clear();
            return EditorClaim::Command(command);
        }
        if table.has_prefix(&self.pending) {
            return EditorClaim::Consumed;
        }
        self.pending.clear();
        if had_pending {
            EditorClaim::Consumed
        } else {
            EditorClaim::Pass
        }
    }

    /// Drops any pending accumulation (focus/flow ends).
    pub fn reset(&mut self) {
        self.pending.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::ContextId;
    use crate::router::Mode;
    use crate::view_state::{DateField, Flow};
    use proptest::prelude::*;
    use taskboard_domain::TaskId;

    fn inputs<'a>(
        shell: &'a KeymapShell,
        flow: &'a Flow,
        picker_open: bool,
        editor_focus: bool,
    ) -> ScopeInputs<'a> {
        ScopeInputs {
            shell,
            picker_open,
            editor_focus,
            flow,
            chain: &[],
            stroke: None,
            at_key_doorway: false,
            // The legacy arms never read the preset; the neutral
            // grammar keeps the ported shapes byte-identical.
            preset: crate::keymap::Preset::Standard,
        }
    }

    /// The fallback grammar's hard-coded keys must equal the preset
    /// rows (US-6/W-6, D-N1): the resolver-side fallback arm
    /// (`notification_grammar_stroke`) duplicates the letters the
    /// presets bind over `NotificationSurface` — a preset retune
    /// without this pin would leave the fallback claiming a key the
    /// keymap no longer names (the C-5 drift law).
    #[test]
    fn the_fallback_grammar_keys_equal_the_preset_rows() {
        let action_of = |gram: &NotificationGrammar| match *gram {
            NotificationGrammar::Walk(1) => crate::actions::ActionId::MenuNext,
            NotificationGrammar::Walk(-1) => crate::actions::ActionId::MenuPrevious,
            NotificationGrammar::Verb(v) => match v {
                crate::router::NotificationVerb::Dismiss => {
                    crate::actions::ActionId::NotificationDismiss
                }
                crate::router::NotificationVerb::Done => crate::actions::ActionId::NotificationDone,
                crate::router::NotificationVerb::Snooze => {
                    crate::actions::ActionId::NotificationSnooze
                }
                crate::router::NotificationVerb::Mute => crate::actions::ActionId::NotificationMute,
                crate::router::NotificationVerb::Cancel => {
                    crate::actions::ActionId::NotificationCancel
                }
                crate::router::NotificationVerb::TrackStart => {
                    crate::actions::ActionId::NotificationTrackStart
                }
                crate::router::NotificationVerb::Open => crate::actions::ActionId::NotificationOpen,
            },
            NotificationGrammar::Walk(_) => unreachable!("only ±1 are grammar steps"),
        };
        for preset in [
            crate::keymap::Preset::Standard,
            crate::keymap::Preset::Emacs,
            crate::keymap::Preset::Vi,
        ] {
            let keymap = crate::keymap::Keymap::from_preset(preset);
            let bindings = keymap
                .bindings_in(ContextId::NotificationSurface)
                .expect("the notification surface context is bound");
            for (spelling, expected) in [
                ("Up", NotificationGrammar::Walk(-1)),
                ("Down", NotificationGrammar::Walk(1)),
                (
                    "d",
                    NotificationGrammar::Verb(crate::router::NotificationVerb::Dismiss),
                ),
                (
                    "e",
                    NotificationGrammar::Verb(crate::router::NotificationVerb::Done),
                ),
                (
                    "s",
                    NotificationGrammar::Verb(crate::router::NotificationVerb::Snooze),
                ),
                (
                    "m",
                    NotificationGrammar::Verb(crate::router::NotificationVerb::Mute),
                ),
                (
                    "c",
                    NotificationGrammar::Verb(crate::router::NotificationVerb::Cancel),
                ),
                (
                    "t",
                    NotificationGrammar::Verb(crate::router::NotificationVerb::TrackStart),
                ),
                (
                    "o",
                    NotificationGrammar::Verb(crate::router::NotificationVerb::Open),
                ),
            ] {
                let stroke = crate::keymap::stroke::parse(spelling).expect("parses");
                assert_eq!(
                    bindings.get(std::slice::from_ref(&stroke)),
                    Some(&action_of(&expected)),
                    "{preset:?} binds {spelling} differently than the fallback grammar"
                );
                assert_eq!(
                    notification_grammar_stroke(&stroke),
                    Some(expected),
                    "the fallback grammar reads {spelling} differently than the preset row"
                );
            }
        }
    }

    fn doorway<'a>(
        shell: &'a KeymapShell,
        flow: &'a Flow,
        picker_open: bool,
        editor_focus: bool,
        stroke: Option<crate::keymap::Stroke>,
    ) -> ScopeInputs<'a> {
        ScopeInputs {
            at_key_doorway: true,
            stroke,
            ..inputs(shell, flow, picker_open, editor_focus)
        }
    }

    // ---- M3b-3c (#691, R-1(a)/R-2(a) 2026-12-04): the armed editor's
    // Normal doorway arm and the `EditorNormal` mask's rest predicate ----

    fn armed_description_flow() -> Flow {
        Flow::EditDescription {
            subject: crate::view_state::EditSubject::Task(TaskId::from_uuid(uuid::Uuid::now_v7())),
        }
    }

    fn parse_stroke(sp: &str) -> crate::keymap::Stroke {
        crate::keymap::stroke::parse(sp).expect("stroke parses")
    }

    /// T-EN1 — the doorway arm's truth table (R-1(a)): arms exactly
    /// when the armed vi description editor in Insert receives bare
    /// Escape with no pending keymap prefix. Every other preset,
    /// mode, flow, focus fact, stroke shape, or prefix state
    /// declines — the negative rows are the pull carve's
    /// blast-radius guard (every non-vi, non-editor, non-armed state
    /// keeps today's machine).
    #[test]
    fn the_editor_normal_arm_truth_table_gates_every_fact() {
        let flow = armed_description_flow();
        let title = Flow::EditTitle {
            subject: crate::view_state::EditSubject::Task(TaskId::from_uuid(uuid::Uuid::now_v7())),
        };
        let escape = parse_stroke("Escape");
        let presets = [
            (crate::keymap::Preset::Vi, true),
            (crate::keymap::Preset::Standard, false),
            (crate::keymap::Preset::Emacs, false),
        ];
        for (preset, arms) in presets {
            assert_eq!(
                editor_normal_arms(&flow, Mode::Insert, preset, true, escape, false),
                arms,
                "{preset:?}: only vi arms the editor-Normal doorway"
            );
        }
        // The second Escape is the resolver's dismiss (R-2(a)), never
        // the arm's: the arm requires the INSERT phase.
        assert!(!editor_normal_arms(
            &flow,
            Mode::Normal,
            crate::keymap::Preset::Vi,
            true,
            escape,
            false,
        ));
        // Other flows keep their one-Escape contract (US-5/S3): the
        // arm does not fire outside `Flow::EditDescription`.
        for flow in [Flow::None, title] {
            assert!(!editor_normal_arms(
                &flow,
                Mode::Insert,
                crate::keymap::Preset::Vi,
                true,
                escape,
                false,
            ));
        }
        // No editor focus, no arm (the table's arming fact verbatim).
        assert!(!editor_normal_arms(
            &flow,
            Mode::Insert,
            crate::keymap::Preset::Vi,
            false,
            escape,
            false,
        ));
        // Only bare Escape arms: the ladder letters, Return, and the
        // chorded/shifted Escape shapes stay with today's machine.
        for stroke in ["x", "Return", "Ctrl+Escape", "Shift+Escape"] {
            assert!(
                !editor_normal_arms(
                    &flow,
                    Mode::Insert,
                    crate::keymap::Preset::Vi,
                    true,
                    parse_stroke(stroke),
                    false,
                ),
                "{stroke} never arms the editor-Normal doorway"
            );
        }
        // U-1's law row: a pending keymap prefix owns the next stroke
        // (the monopoly's `!prefix_pending` clause verbatim).
        assert!(!editor_normal_arms(
            &flow,
            Mode::Insert,
            crate::keymap::Preset::Vi,
            true,
            escape,
            true,
        ));
    }

    /// T-EN2 — the rest predicate's truth table: the shared
    /// predicate of the D20 pull's carve and the `EditorNormal` mask
    /// head. True exactly for the armed vi description editor resting
    /// at Normal; every other preset/mode/flow/focus state keeps the
    /// pull and the legacy chain (the negative rows guard the carve's
    /// blast radius).
    #[test]
    fn the_editor_normal_rest_truth_table_gates_the_mask_and_the_pull() {
        let flow = armed_description_flow();
        let presets = [
            (crate::keymap::Preset::Vi, true),
            (crate::keymap::Preset::Standard, false),
            (crate::keymap::Preset::Emacs, false),
        ];
        for (preset, rests) in presets {
            assert_eq!(
                editor_normal_rests(&flow, Mode::Normal, preset, true),
                rests,
                "{preset:?}: only the armed vi editor rests at editor-Normal"
            );
            assert!(
                !editor_normal_rests(&flow, Mode::Insert, preset, true),
                "{preset:?}: the insert phase keeps the D20 pull"
            );
        }
        // Other flows never rest (the pull stays everywhere else).
        assert!(!editor_normal_rests(
            &Flow::None,
            Mode::Normal,
            crate::keymap::Preset::Vi,
            true,
        ));
        // No editor focus, no rest.
        assert!(!editor_normal_rests(
            &flow,
            Mode::Normal,
            crate::keymap::Preset::Vi,
            false,
        ));
    }

    /// T-EN4 — the inert consume's truth table (the #1858 printable
    /// and #1862 deletion-keys rulings, both 2026-12-12, option (a)):
    /// at editor-Normal every non-chord printable is inert — the
    /// monopoly's classification (`is_monopolizable`, Space included)
    /// — joined by the bare deletion keys Backspace/Delete (their
    /// Shift variants ride the same clause: shift is not a chord);
    /// every other named key keeps its yield (the field's grammar:
    /// plain Return's newline, Shift+Return's commit, Escape's
    /// dismiss rung, and the caret-only keys' native behavior),
    /// chords keep today's yield, and the resting gate is exactly the
    /// `editor_normal_rests` composition the wiring feeds (the T-EN2
    /// negative rows, re-guarded through it).
    #[test]
    fn the_editor_normal_inert_printable_and_deletion_truth_table_gates_the_consume() {
        let flow = armed_description_flow();
        for (mode, preset, focus, expected) in [
            (Mode::Normal, crate::keymap::Preset::Vi, true, true),
            (Mode::Insert, crate::keymap::Preset::Vi, true, false),
            (Mode::Normal, crate::keymap::Preset::Standard, true, false),
            (Mode::Normal, crate::keymap::Preset::Emacs, true, false),
            (Mode::Normal, crate::keymap::Preset::Vi, false, false),
        ] {
            let rest = editor_normal_rests(&flow, mode, preset, focus);
            assert_eq!(
                editor_normal_printable_or_deletion_is_inert(rest, parse_stroke("q")),
                expected,
                "{mode:?}/{preset:?}/focus={focus}: the resting gate"
            );
        }
        // Other flows never rest (the consume stays off everywhere
        // else — the pull carve's blast radius, verbatim).
        assert!(!editor_normal_printable_or_deletion_is_inert(
            editor_normal_rests(&Flow::None, Mode::Normal, crate::keymap::Preset::Vi, true),
            parse_stroke("q"),
        ));

        // The stroke classification at rest: the non-ladder
        // printables — the issue's leak strip (`q z u`), the ruling's
        // other examples (`w b a`), the digits past `0`, the
        // case-carrying uppers (shift folds away on printable
        // events), punctuation, and Space (the monopoly's
        // reclassified printable text).
        for spelling in [
            "q", "z", "u", "w", "b", "a", "1", "9", "Q", "Z", "Space", "!", ".",
        ] {
            assert!(
                editor_normal_printable_or_deletion_is_inert(true, parse_stroke(spelling)),
                "{spelling} is inert at editor-Normal"
            );
        }
        // The named keys never qualify — the field's own grammar and
        // the mask's rung survive verbatim, and the non-printable
        // named keys keep today's delivery.
        for spelling in [
            "Return",
            "Shift+Return",
            "Escape",
            "Tab",
            "Insert",
            "Home",
            "End",
            "PageUp",
            "PageDown",
            "Up",
            "Down",
            "Left",
            "Right",
        ] {
            assert!(
                !editor_normal_printable_or_deletion_is_inert(true, parse_stroke(spelling)),
                "{spelling} keeps its yield at editor-Normal"
            );
        }
        // The deletion keys are inert too (the #1862 operator ruling,
        // 2026-12-12, option (a)): bare Backspace and Delete — and
        // their Shift variants, which are distinct strokes here (named
        // keys carry the raw shift bit) but ride the same clause,
        // shift not being a chord — do nothing under a resting Normal.
        for spelling in ["Backspace", "Delete", "Shift+Backspace", "Shift+Delete"] {
            assert!(
                editor_normal_printable_or_deletion_is_inert(true, parse_stroke(spelling)),
                "{spelling} is inert at editor-Normal"
            );
        }
        // Chords keep today's yield (the rulings rule on bare keys;
        // the emacs table's chords ride the editor table at Insert,
        // never through here) — the deletion-relevant ones spelled out
        // (Ctrl+h, the historic backspace chord; Alt+Backspace, the
        // word-delete chord).
        for spelling in [
            "Ctrl+u",
            "Alt+w",
            "Meta+q",
            "Ctrl+Space",
            "Ctrl+h",
            "Alt+Backspace",
        ] {
            assert!(
                !editor_normal_printable_or_deletion_is_inert(true, parse_stroke(spelling)),
                "{spelling} keeps today's chord yield"
            );
        }
    }

    /// T-EN3 — the mask head's stack shape (the pull carve's
    /// coexistence half, U-3): the armed vi editor resting at Normal
    /// heads the stack with the total `EditorNormal` mask at the key
    /// doorway only; the refresh-pass hint chains and every
    /// non-resting state stay byte-legacy.
    #[test]
    fn the_armed_editor_resting_at_normal_heads_the_stack_with_editor_normal() {
        let flow = armed_description_flow();
        let detail = KeymapShell {
            mode: Mode::Normal,
            view: Some(ContextId::TaskDetail),
            ..KeymapShell::default()
        };

        // The doorway stack: the total mask head — vi's app grammar
        // (`Z Q`/`:`/`u`) starves behind it.
        assert_eq!(
            scope_stack(&ScopeInputs {
                preset: crate::keymap::Preset::Vi,
                ..doorway(&detail, &flow, false, true, None)
            }),
            vec![ContextId::EditorNormal]
        );

        // The pull carve's negative rows: Standard/Emacs never arm
        // the mask (the ruled carve is vi-only) — the legacy shape
        // keeps the D-δ2 editor head (the head is preset-blind) —
        // and the armed insert phase keeps editor head + insert tail.
        assert_eq!(
            scope_stack(&ScopeInputs {
                preset: crate::keymap::Preset::Standard,
                ..doorway(&detail, &flow, false, true, None)
            }),
            vec![
                ContextId::Editor,
                ContextId::TaskDetail,
                ContextId::ViNormal,
                ContextId::Global
            ]
        );
        let insert_shell = KeymapShell {
            mode: Mode::Insert,
            ..KeymapShell::default()
        };
        assert_eq!(
            scope_stack(&ScopeInputs {
                preset: crate::keymap::Preset::Vi,
                ..doorway(&insert_shell, &flow, false, true, None)
            }),
            vec![ContextId::Editor, ContextId::ViInsert, ContextId::Global]
        );

        // The refresh-pass hint chains stay byte-legacy (the deltas
        // arm only at the key doorway).
        assert_eq!(
            scope_stack(&ScopeInputs {
                preset: crate::keymap::Preset::Vi,
                ..inputs(&detail, &flow, false, true)
            }),
            vec![
                ContextId::TaskDetail,
                ContextId::ViNormal,
                ContextId::Global
            ]
        );
    }

    /// D9 — the concatenation: the synthetic depth-3 chain
    /// `[root, TrackEntries, TrackEntryForm, EntryDatePicker]` reads
    /// the same head as the flat single-level mask — the silent
    /// children append nothing and the walk stops at the first
    /// masking head.
    #[test]
    fn the_scope_stack_concatenates_the_chain_stopping_at_the_first_mask() {
        use crate::surfaces::{FlowTag, Surface, Surfaces};
        let task = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut chain = Surfaces::rooted(crate::view_state::ViewId::TaskDetail);
        chain
            .push(Surface::Flow(Flow::TrackEntries { task }))
            .expect("push");
        chain
            .push(Surface::Flow(Flow::TrackEntryForm { task, seed: None }))
            .expect("push");
        chain
            .push(Surface::Flow(Flow::EntryDatePicker))
            .expect("push");
        let tags: Vec<FlowTag> = chain
            .above_levels()
            .iter()
            .rev()
            .filter_map(|level| level.flow().map(crate::view_state::Flow::tag))
            .collect();
        let shell = KeymapShell {
            track_entries: true,
            ..KeymapShell::default()
        };
        let no_flow = Flow::None;
        let i = ScopeInputs {
            shell: &shell,
            picker_open: false,
            editor_focus: false,
            flow: &no_flow,
            chain: &tags,
            stroke: None,
            at_key_doorway: false,
            preset: crate::keymap::Preset::Standard,
        };
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::TrackEntries,
                ContextId::ViInsert,
                ContextId::Global
            ]
        );
    }

    /// The recur editor's chain row (round-7 D-7.1, the T-S1
    /// checklist's sibling): an armed `Flow::EditRecur` masks over
    /// the task-detail root — the entries overlay's exact head shape.
    #[test]
    fn the_recur_editor_arms_the_masking_head_over_the_task_detail_root() {
        use crate::surfaces::{Surface, Surfaces};
        let task = TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut chain = Surfaces::rooted(crate::view_state::ViewId::TaskDetail);
        chain
            .push(Surface::Flow(Flow::EditRecur { task }))
            .expect("push");
        let tags: Vec<crate::surfaces::FlowTag> = chain
            .above_levels()
            .iter()
            .rev()
            .filter_map(|level| level.flow().map(crate::view_state::Flow::tag))
            .collect();
        let flow = Flow::EditRecur { task };
        let i = ScopeInputs {
            shell: &KeymapShell::default(),
            picker_open: false,
            editor_focus: false,
            flow: &flow,
            chain: &tags,
            stroke: None,
            at_key_doorway: false,
            preset: crate::keymap::Preset::Standard,
        };
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::RecurEditor,
                ContextId::ViInsert,
                ContextId::Global
            ]
        );
    }

    #[test]
    fn habit_history_arms_its_masking_scope_head() {
        let shell = KeymapShell {
            habit_history: true,
            view: Some(ContextId::Today),
            ..KeymapShell::default()
        };
        let no_flow = Flow::None;
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::HabitHistory,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    #[test]
    fn habit_quota_arms_its_masking_scope_head() {
        let shell = KeymapShell {
            habit_quota: true,
            view: Some(ContextId::Today),
            ..KeymapShell::default()
        };
        let no_flow = Flow::None;
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::HabitQuota,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    #[test]
    fn timer_setter_arms_its_masking_scope_head() {
        let shell = KeymapShell {
            timer_setter: true,
            view: Some(ContextId::Today),
            ..KeymapShell::default()
        };
        let no_flow = Flow::None;
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::TimerSetter,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    #[test]
    fn habit_pause_arms_its_masking_scope_head() {
        let shell = KeymapShell {
            habit_pause: true,
            view: Some(ContextId::Today),
            ..KeymapShell::default()
        };
        let no_flow = Flow::None;
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::HabitPause,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    #[test]
    fn habit_create_arms_its_masking_scope_head() {
        let shell = KeymapShell {
            habit_create: true,
            view: Some(ContextId::Today),
            ..KeymapShell::default()
        };
        let no_flow = Flow::None;
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::HabitCreate,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    #[test]
    fn series_pause_arms_its_masking_scope_head() {
        let shell = KeymapShell {
            series_pause: true,
            view: Some(ContextId::TaskDetail),
            ..KeymapShell::default()
        };
        let no_flow = Flow::None;
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::SeriesPause,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    /// #2157 — the capture dialog's mask (the #2154 type rule's
    /// fourth member): the boolean mirror's fallback arm serves the
    /// legacy synthetic states (the T-S1 checklist pattern), and the
    /// arming head is the DECLARED `Flow::Capture` head's triple.
    #[test]
    fn capture_dialog_arms_its_masking_scope_head() {
        let shell = KeymapShell {
            capture_dialog: true,
            view: Some(ContextId::Today),
            ..KeymapShell::default()
        };
        let no_flow = Flow::None;
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::CaptureDialog,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    /// #2157 — the chain form: the declared `FlowTag::Capture` head
    /// alone (default shell, no boolean) arms the same triple through
    /// the chain walk — every real state rides this arm; the boolean
    /// is the fallback only.
    #[test]
    fn the_capture_chain_declares_its_masking_head() {
        use crate::surfaces::FlowTag;
        let capture_flow = Flow::Capture;
        let i = ScopeInputs {
            shell: &KeymapShell::default(),
            picker_open: false,
            editor_focus: false,
            flow: &capture_flow,
            chain: &[FlowTag::Capture],
            stroke: None,
            at_key_doorway: false,
            preset: crate::keymap::Preset::Standard,
        };
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::CaptureDialog,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    /// The date editor's boolean-form pin (#2158, operator ruling
    /// 2026-12-21 — the fielded-popover type rule): the armed
    /// `date_editor` mirror arms the masking `DateEditor` head —
    /// the `series_pause` twin's shape, one flow-backed member
    /// later.
    #[test]
    fn date_editor_arms_its_masking_scope_head() {
        let shell = KeymapShell {
            date_editor: true,
            view: Some(ContextId::Today),
            ..KeymapShell::default()
        };
        let no_flow = Flow::None;
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::DateEditor,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    /// The chain-form pin (#2158): the `Flow::EditDate` level's
    /// DECLARED head masks — the boolean fallback's byte-equal twin
    /// (the walk completes it phase-aware; on these pickerless
    /// facts the bare triple).
    #[test]
    fn the_date_editor_chain_declares_its_masking_head() {
        let shell = KeymapShell::default();
        let edit_date = Flow::EditDate {
            task: TaskId::from_uuid(uuid::Uuid::now_v7()),
            field: DateField::Due,
        };
        let i = ScopeInputs {
            shell: &shell,
            picker_open: false,
            editor_focus: false,
            flow: &edit_date,
            chain: &[crate::surfaces::FlowTag::EditDate],
            stroke: None,
            at_key_doorway: false,
            preset: crate::keymap::Preset::Standard,
        };
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::DateEditor,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    /// The phase-aware completion's grid-phase pin (#2158, D25): the
    /// picker grammar PRECEDES the mask — the visible chain keeps the
    /// picker's rows reachable while the mask cuts everything below
    /// (`Keymap::visible_chain` truncates at the FIRST masking
    /// context).
    #[test]
    fn the_date_editor_head_carries_the_picker_grammar_in_grid_phase() {
        let shell = KeymapShell {
            date_picker_grid: true,
            ..KeymapShell::default()
        };
        let edit_date = Flow::EditDate {
            task: TaskId::from_uuid(uuid::Uuid::now_v7()),
            field: DateField::Due,
        };
        let i = ScopeInputs {
            shell: &shell,
            picker_open: false,
            editor_focus: false,
            flow: &edit_date,
            chain: &[crate::surfaces::FlowTag::EditDate],
            stroke: None,
            at_key_doorway: false,
            preset: crate::keymap::Preset::Standard,
        };
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::DatePicker,
                ContextId::DateEditor,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    /// The phase-aware completion's field-phase pin (#2158, D-δ1):
    /// the bare Return/Escape exemption rides inside
    /// `field_phase_head_arms` — the exempt strokes see the BARE
    /// `DateEditor` head (Return falls to the field's `accepted`,
    /// Escape to the mask's dismiss rung → the ladder's step-back),
    /// every other stroke sees the picker grammar lead.
    #[test]
    fn the_date_editor_field_phase_exempts_bare_return_and_escape_from_the_picker_head() {
        let shell = KeymapShell {
            date_editor: true,
            ..KeymapShell::default()
        };
        let edit_date = Flow::EditDate {
            task: TaskId::from_uuid(uuid::Uuid::now_v7()),
            field: DateField::Due,
        };
        let exempt = ScopeInputs {
            shell: &shell,
            picker_open: true,
            editor_focus: false,
            flow: &edit_date,
            chain: &[crate::surfaces::FlowTag::EditDate],
            stroke: Some(parse_stroke("Return")),
            at_key_doorway: true,
            preset: crate::keymap::Preset::Standard,
        };
        let stack = scope_stack(&exempt);
        assert_eq!(
            stack,
            vec![
                ContextId::DateEditor,
                ContextId::ViInsert,
                ContextId::Global,
            ],
            "bare Return is exempt from the picker head (the field's \
             own commit route stays)"
        );
        assert!(
            !stack.contains(&ContextId::DatePicker),
            "no DatePicker row resolves over the exempt stroke"
        );
        let armed = ScopeInputs {
            stroke: Some(parse_stroke("Left")),
            ..exempt
        };
        assert_eq!(
            scope_stack(&armed),
            vec![
                ContextId::DatePicker,
                ContextId::DateEditor,
                ContextId::ViInsert,
                ContextId::Global,
            ],
            "a non-exempt stroke's head leads with the picker grammar"
        );
    }

    #[test]
    fn undo_picker_arms_its_masking_scope_head() {
        let shell = KeymapShell {
            undo_picker: true,
            view: Some(ContextId::Board),
            ..KeymapShell::default()
        };
        let no_flow = Flow::None;
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::UndoPicker,
                ContextId::ViInsert,
                ContextId::Global,
            ]
        );
    }

    /// T-S1 — the port checklist (plan §4): every legacy chain shape
    /// byte-equal between `scope_stack` and the retired
    /// `KeymapShell::chain` (the deltas' arming facts off). The
    /// checklist's nine rows are the contract's length.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn the_port_checklist_matches_the_legacy_chain_byte_for_byte() {
        let task = TaskId::from_uuid(uuid::Uuid::now_v7());
        let no_flow = Flow::None;
        let edit_date = Flow::EditDate {
            task,
            field: DateField::Due,
        };

        // 1. menu open → [Menu].
        let shell = KeymapShell {
            menu: crate::shell::MenuState {
                open: true,
                ..crate::shell::MenuState::default()
            },
            ..KeymapShell::default()
        };
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(scope_stack(&i), vec![ContextId::Menu]);

        // 2–5. the modal surfaces: the flow-armed chains.
        let shell = KeymapShell {
            palette: true,
            ..KeymapShell::default()
        };
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![ContextId::Palette, ContextId::ViInsert, ContextId::Global]
        );

        let shell = KeymapShell {
            focus_overlay: true,
            ..KeymapShell::default()
        };
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![ContextId::FocusMode, ContextId::ViInsert, ContextId::Global]
        );

        let shell = KeymapShell {
            track_entries: true,
            ..KeymapShell::default()
        };
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::TrackEntries,
                ContextId::ViInsert,
                ContextId::Global
            ]
        );

        let shell = KeymapShell {
            review_walk: true,
            ..KeymapShell::default()
        };
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::ReviewWalk,
                ContextId::ViInsert,
                ContextId::Global
            ]
        );

        // 6. insert + grid focus → [DatePicker, ViInsert, Global].
        let shell = KeymapShell {
            mode: Mode::Insert,
            date_picker_grid: true,
            ..KeymapShell::default()
        };
        let i = inputs(&shell, &edit_date, true, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::DatePicker,
                ContextId::ViInsert,
                ContextId::Global
            ]
        );

        // 7. insert, no grid → [ViInsert, Global] (the field phase's
        //    delta OFF: the legacy shape).
        let shell = KeymapShell {
            mode: Mode::Insert,
            ..KeymapShell::default()
        };
        let i = inputs(&shell, &edit_date, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![ContextId::ViInsert, ContextId::Global]
        );

        // 8. normal, grid focus, view Board → [DatePicker, Board,
        //    ViNormal, Global].
        let shell = KeymapShell {
            view: Some(ContextId::Board),
            date_picker_grid: true,
            ..KeymapShell::default()
        };
        let i = inputs(&shell, &edit_date, true, false);
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::DatePicker,
                ContextId::Board,
                ContextId::ViNormal,
                ContextId::Global
            ]
        );

        // 0. normal, no view → [ViNormal, Global] (the mode context
        //    is always present — D10/D11; the retired shell test's
        //    first row).
        let shell = KeymapShell::default();
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![ContextId::ViNormal, ContextId::Global]
        );

        // 9. normal, view Board → [Board, ViNormal, Global].
        let shell = KeymapShell {
            view: Some(ContextId::Board),
            ..KeymapShell::default()
        };
        let i = inputs(&shell, &no_flow, false, false);
        assert_eq!(
            scope_stack(&i),
            vec![ContextId::Board, ContextId::ViNormal, ContextId::Global]
        );
    }

    /// T-S1's delta rows: the two intentional behavioral diffs.
    #[test]
    fn the_declared_deltas_ride_the_head() {
        let task = TaskId::from_uuid(uuid::Uuid::now_v7());
        let edit_date = Flow::EditDate {
            task,
            field: DateField::Due,
        };

        // D-δ1: the picker's field phase arms the head non-masking —
        // `[DatePicker, ViInsert, Global]` where the legacy chain is
        // `[ViInsert, Global]` — at the key doorway, for chord-class
        // strokes only.
        let shell = KeymapShell {
            mode: Mode::Insert,
            ..KeymapShell::default()
        };
        let chord = crate::keymap::stroke::parse("Ctrl+p").expect("parses");
        let i = doorway(&shell, &edit_date, true, false, Some(chord));
        assert!(i.picker_field_phase());
        assert!(i.field_phase_head_arms());
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::DatePicker,
                ContextId::ViInsert,
                ContextId::Global
            ]
        );
        // The pinned exemption: bare Return/Escape keep the legacy
        // chain (the field's commit and the phase step-back).
        for spelling in ["Return", "Escape"] {
            let bare = crate::keymap::stroke::parse(spelling).expect("parses");
            let i = doorway(&shell, &edit_date, true, false, Some(bare));
            assert!(i.picker_field_phase());
            assert!(
                !i.field_phase_head_arms(),
                "{spelling} stays with the field"
            );
            assert_eq!(
                scope_stack(&i),
                vec![ContextId::ViInsert, ContextId::Global]
            );
        }
        // Off-doorway callers (refresh-pass hints) never arm it.
        let i = inputs(&shell, &edit_date, true, false);
        assert!(i.picker_field_phase());
        assert!(!i.field_phase_head_arms());
        assert_eq!(
            scope_stack(&i),
            vec![ContextId::ViInsert, ContextId::Global]
        );
        // The grid phase keeps the legacy head (no double ride).
        let shell = KeymapShell {
            mode: Mode::Insert,
            date_picker_grid: true,
            ..KeymapShell::default()
        };
        let i = doorway(&shell, &edit_date, true, false, Some(chord));
        assert!(!i.picker_field_phase());
        assert_eq!(
            scope_stack(&i),
            vec![
                ContextId::DatePicker,
                ContextId::ViInsert,
                ContextId::Global
            ]
        );
        // A mounted picker without the EditDate flow arms nothing.
        let shell = KeymapShell {
            mode: Mode::Insert,
            ..KeymapShell::default()
        };
        let i = doorway(&shell, &Flow::None, true, false, Some(chord));
        assert!(!i.picker_field_phase());
        assert_eq!(
            scope_stack(&i),
            vec![ContextId::ViInsert, ContextId::Global]
        );

        // D-δ2: the editor element scope rides the head — doorway only.
        let shell = KeymapShell {
            mode: Mode::Insert,
            ..KeymapShell::default()
        };
        let i = doorway(&shell, &Flow::None, false, true, Some(chord));
        assert_eq!(
            scope_stack(&i),
            vec![ContextId::Editor, ContextId::ViInsert, ContextId::Global]
        );
        let i = inputs(&shell, &Flow::None, false, true);
        assert_eq!(
            scope_stack(&i),
            vec![ContextId::ViInsert, ContextId::Global],
            "off-doorway stays legacy"
        );
        // The Editor context is keymap-unbound in every preset and
        // never masks — the resolver's chain walk skips it.
        for preset in [
            crate::keymap::Preset::Standard,
            crate::keymap::Preset::Emacs,
            crate::keymap::Preset::Vi,
        ] {
            let keymap = crate::keymap::Keymap::from_preset(preset);
            assert!(!preset.masks().contains(&ContextId::Editor));
            assert!(keymap.bindings_in(ContextId::Editor).is_none());
        }
    }

    // T-S1's property arm: for arbitrary (modal, mode, grid, view,
    // picker, editor-focus, doorway, stroke) tuples, `scope_stack`
    // follows the ordering specification — the legacy shapes plus
    // exactly the two declared deltas.
    proptest! {
        #[test]
        fn scope_stack_follows_the_ordering_specification(
            menu in proptest::bool::ANY,
            palette in proptest::bool::ANY,
            focus_overlay in proptest::bool::ANY,
            track_entries in proptest::bool::ANY,
            review_walk in proptest::bool::ANY,
            insert in proptest::bool::ANY,
            grid in proptest::bool::ANY,
            has_view in proptest::bool::ANY,
            picker_open in proptest::bool::ANY,
            editor_focus in proptest::bool::ANY,
            edit_date_flow in proptest::bool::ANY,
            at_doorway in proptest::bool::ANY,
            bare_return_escape in proptest::bool::ANY,
            habit_editor in proptest::bool::ANY,
        ) {
            let shell = KeymapShell {
                menu: crate::shell::MenuState {
                    open: menu,
                    ..crate::shell::MenuState::default()
                },
                palette,
                focus_overlay,
                track_entries,
                review_walk,
                habit_editor,
                mode: if insert { Mode::Insert } else { Mode::Normal },
                date_picker_grid: grid,
                view: has_view.then_some(ContextId::Board),
                ..KeymapShell::default()
            };
            let task = TaskId::from_uuid(uuid::Uuid::new_v4());
            let flow = if edit_date_flow {
                Flow::EditDate { task, field: DateField::Due }
            } else {
                Flow::None
            };
            let stroke = bare_return_escape.then(|| {
                crate::keymap::stroke::parse("Return").expect("parses")
            });
            let i = ScopeInputs {
                at_key_doorway: at_doorway,
                stroke,
                ..inputs(&shell, &flow, picker_open, editor_focus)
            };
            let stack = scope_stack(&i);
            // The specification (round plan §4.7 ordering), not a
            // reimplementation: the modal surfaces are total shapes;
            // otherwise the stack is [Editor?] [DatePicker?] then the
            // mode tail — insert: [ViInsert, Global]; normal:
            // [view?, ViNormal, Global] — with the element/surface
            // heads present exactly under their arming facts.
            let modal = [
                (palette, ContextId::Palette),
                (focus_overlay, ContextId::FocusMode),
                (track_entries, ContextId::TrackEntries),
                (review_walk, ContextId::ReviewWalk),
                // The #1780 mask head rides the review walk's tail (the
                // scope_stack arm order).
                (habit_editor, ContextId::HabitEditor),
            ]
            .into_iter()
            .find_map(|(armed, head)| armed.then_some(head));
            if menu {
                prop_assert_eq!(stack, vec![ContextId::Menu]);
            } else if let Some(head) = modal {
                prop_assert_eq!(stack, vec![head, ContextId::ViInsert, ContextId::Global]);
            } else {
                let mut expected = Vec::new();
                if at_doorway && editor_focus {
                    expected.push(ContextId::Editor);
                }
                let field_phase = at_doorway
                    && edit_date_flow
                    && picker_open
                    && !grid
                    && !bare_return_escape;
                if grid || field_phase {
                    expected.push(ContextId::DatePicker);
                }
                if insert {
                    expected.extend([ContextId::ViInsert, ContextId::Global]);
                } else {
                    if has_view {
                        expected.push(ContextId::Board);
                    }
                    expected.extend([ContextId::ViNormal, ContextId::Global]);
                }
                prop_assert_eq!(stack, expected);
            }
        }
    }
    /// The #1780 mask head's insert-phase contract: over the
    /// `HabitEditor` mask shape (`[HabitEditor, ViInsert, Global]` —
    /// the head ahead of the mode arms), raw `Escape` resolves to the
    /// editor's dismiss binding in every preset — the head binding
    /// wins over `ViInsert`'s `ModeNormal` even while a field holds
    /// the insert phase (the `habit_history` shape's reason to exist;
    /// the raw-stroke funnel's resolution half).
    #[test]
    fn us60_s2_the_mask_head_wins_over_the_insert_phase() {
        for preset in [
            crate::keymap::Preset::Standard,
            crate::keymap::Preset::Emacs,
            crate::keymap::Preset::Vi,
        ] {
            let keymap = crate::keymap::Keymap::from_preset(preset);
            let seq = crate::keymap::stroke::parse("Escape").expect("Escape parses");
            assert_eq!(
                keymap.resolve(
                    &[
                        ContextId::HabitEditor,
                        ContextId::ViInsert,
                        ContextId::Global
                    ],
                    &[seq],
                ),
                Some(crate::actions::ActionId::MenuDismiss),
                "{preset:?}: the mask head resolves the dismiss binding in the insert phase"
            );
        }
    }

    /// T-M1 — the monopolized set: every bare printable and Space is
    /// the field's in insert mode; a chord is not; and the D20
    /// convergence: the mode gate makes the monopoly agree with the
    /// insert chain (a flowless field is Insert whenever the count is
    /// positive), while the Normal-mode gate keeps the vi editor
    /// ladder reachable.
    #[test]
    fn the_monopoly_claims_printables_and_space_in_insert() {
        let ok = |sp: &str| {
            let s = crate::keymap::stroke::parse(sp).expect("parses");
            assert!(s.is_monopolizable(), "{sp} is monopolizable");
            assert!(
                monopoly_declines(Mode::Insert, 1, false, s),
                "{sp} declines to the field"
            );
        };
        for sp in ["a", "Z", "9", "!", "Space"] {
            ok(sp);
        }
        // Chords never monopolize — even of a monopolizable key (the
        // rule gates on the modifiers, the predicate on the key).
        let chord = crate::keymap::stroke::parse("Ctrl+a").expect("parses");
        assert!(chord.is_monopolizable());
        assert!(!monopoly_declines(Mode::Insert, 1, false, chord));
        // No focus, no monopoly; no insert, no monopoly (the vi
        // Normal-mode ladder stays reachable).
        let a = crate::keymap::stroke::parse("a").expect("parses");
        assert!(!monopoly_declines(Mode::Insert, 0, false, a));
        assert!(!monopoly_declines(Mode::Normal, 1, false, a));
        // A pending keymap prefix owns the follower.
        assert!(!monopoly_declines(Mode::Insert, 1, true, a));
    }

    /// T-M2 — the chord-class set: every named non-Space key is
    /// scope-bindable (the monopoly never takes it), so Tab traversal,
    /// Return/Escape commit-discard, and vi insert's Escape survive
    /// every field.
    #[test]
    fn named_keys_stay_chord_class() {
        for sp in [
            "Return",
            "Escape",
            "Tab",
            "Backspace",
            "Delete",
            "Insert",
            "Home",
            "End",
            "PageUp",
            "PageDown",
            "Up",
            "Down",
            "Left",
            "Right",
            "F1",
            "F12",
        ] {
            let s = crate::keymap::stroke::parse(sp).expect("parses");
            assert!(!s.is_monopolizable(), "{sp} stays chord-class");
            assert!(!monopoly_declines(Mode::Insert, 1, false, s));
        }
    }

    /// T-M3 — Backspace's fall-through: no preset binds Backspace
    /// anywhere, so the unmonopolized stroke resolves Unhandled on
    /// every chain and reaches the field natively — the same
    /// falls-through-to-native result as today.
    #[test]
    fn backspace_is_bound_nowhere_and_falls_through() {
        for preset in [
            crate::keymap::Preset::Standard,
            crate::keymap::Preset::Emacs,
            crate::keymap::Preset::Vi,
        ] {
            for (_, context, spellings) in preset.rows() {
                for sp in spellings.iter().copied() {
                    let parsed = crate::keymap::stroke::parse(sp).expect("preset rows parse");
                    assert_ne!(
                        parsed.named_name(),
                        Some("Backspace"),
                        "{preset:?} binds Backspace in {context}"
                    );
                }
            }
        }
    }

    /// T-M4 — the activation disjointness: the reservation
    /// (Return/Space for a focused activation cell) and the monopoly
    /// are disjoint by the facts — an activation stop holds
    /// `activation-focus-count > 0` with `text-focus-count == 0`, so
    /// the monopoly never fires on a reserved stroke. Pinned here on
    /// the pure rule: the reservation's Space is monopolizable ONLY
    /// when a text focus exists.
    #[test]
    fn the_reservation_and_the_monopoly_are_disjoint_by_the_facts() {
        let space = crate::keymap::stroke::parse("Space").expect("parses");
        let ret = crate::keymap::stroke::parse("Return").expect("parses");
        for stroke in [space, ret] {
            // The activation cell's fact state: zero text focus.
            assert!(!monopoly_declines(Mode::Insert, 0, false, stroke));
        }
        // And the reservation's own gate requires a bare stroke.
        let chord_space = crate::keymap::stroke::parse("Ctrl+Space").expect("parses");
        assert!(activation_reserved(true, false, false, space));
        assert!(!activation_reserved(true, false, false, chord_space));
    }
    /// T-E1 — the editor tables map the preset grammars verbatim
    /// (D-KS3): the emacs dispatch list, the vi deliberate strip, and
    /// the standard preset's empty table (native editing only).
    #[test]
    fn the_editor_tables_map_the_preset_grammars() {
        let parse = |sp: &str| crate::keymap::stroke::parse(sp).expect("parses");
        let seq = |sp: &[&str]| {
            sp.iter()
                .map(|s| parse(s))
                .collect::<Vec<crate::keymap::Stroke>>()
        };

        let emacs = editor_table(crate::keymap::Preset::Emacs);
        let expected = [
            (&["Ctrl+b"][..], EditorCommand::CursorBackward),
            (&["Ctrl+f"], EditorCommand::CursorForward),
            (&["Ctrl+p"], EditorCommand::LineUp),
            (&["Ctrl+n"], EditorCommand::LineDown),
            (&["Ctrl+a"], EditorCommand::LineStart),
            (&["Ctrl+e"], EditorCommand::LineEnd),
            (&["Ctrl+k"], EditorCommand::KillToLineEnd),
            (&["Ctrl+d"], EditorCommand::DeleteForward),
            (&["Ctrl+Space"], EditorCommand::SetMark),
            (&["Ctrl+w"], EditorCommand::CutRegion),
            (&["Alt+w"], EditorCommand::CopyRegion),
            (&["Ctrl+y"], EditorCommand::Paste),
            (&["Ctrl+c", "Ctrl+c"], EditorCommand::Commit),
            (&["Ctrl+c", "Ctrl+k"], EditorCommand::Discard),
        ];
        for (spelling, command) in expected {
            assert_eq!(emacs.exact(&seq(spelling)), Some(command));
        }
        // Escape is NOT rebound (the plan's ruling): the existing
        // ModeNormal funnel keeps it.
        assert_eq!(emacs.exact(&seq(&["Escape"])), None);

        let vi = editor_table(crate::keymap::Preset::Vi);
        let vi_expected = [
            (&["h"][..], EditorCommand::CursorBackward),
            (&["l"], EditorCommand::CursorForward),
            (&["j"], EditorCommand::LineDown),
            (&["k"], EditorCommand::LineUp),
            (&["0"], EditorCommand::LineStart),
            (&["$"], EditorCommand::LineEnd),
            (&["x"], EditorCommand::DeleteForward),
            (&["i"], EditorCommand::EnterInsert),
        ];
        for (spelling, command) in vi_expected {
            assert_eq!(vi.exact(&seq(spelling)), Some(command));
        }
        // The recorded strip: nothing more ships (no yank/register
        // grammar, no d d prefix).
        assert!(!vi.has_prefix(&seq(&["d"])));
        assert_eq!(vi.exact(&seq(&["y"])), None);

        assert_eq!(
            editor_table(crate::keymap::Preset::Standard),
            EditorTable::default()
        );
    }

    /// T-E2 — the local prefix accumulator: exact, pending, complete,
    /// abort-consumed, and pass-through claims.
    #[test]
    fn the_editor_accumulator_claims_prefixes() {
        let parse = |sp: &str| crate::keymap::stroke::parse(sp).expect("parses");
        let table = editor_table(crate::keymap::Preset::Emacs);
        let mut acc = EditorResolver::new();

        // A single-stroke entry claims outright.
        assert_eq!(
            acc.feed(parse("Ctrl+k"), &table),
            EditorClaim::Command(EditorCommand::KillToLineEnd)
        );
        // The C-c prefix parks.
        assert_eq!(acc.feed(parse("Ctrl+c"), &table), EditorClaim::Consumed);
        // Completing: C-c C-c is the commit.
        assert_eq!(
            acc.feed(parse("Ctrl+c"), &table),
            EditorClaim::Command(EditorCommand::Commit)
        );
        // The stray twin: C-c then C-k discards.
        assert_eq!(acc.feed(parse("Ctrl+c"), &table), EditorClaim::Consumed);
        assert_eq!(
            acc.feed(parse("Ctrl+k"), &table),
            EditorClaim::Command(EditorCommand::Discard)
        );
        // Abort: C-c then an unrelated chord is consumed, claims
        // nothing.
        assert_eq!(acc.feed(parse("Ctrl+c"), &table), EditorClaim::Consumed);
        assert_eq!(
            acc.feed(parse("Ctrl+x"), &table),
            EditorClaim::Consumed,
            "an aborted editor prefix is consumed, never passed"
        );
        // Pass-through: a fresh stroke outside the table's shapes.
        assert_eq!(acc.feed(parse("Ctrl+x"), &table), EditorClaim::Pass);
        assert_eq!(acc.feed(parse("Z"), &table), EditorClaim::Pass);
    }
    fn edit(
        buffer: &str,
        cursor: usize,
        mark: Option<usize>,
        clip: Option<&str>,
        command: EditorCommand,
    ) -> EditorEdit {
        apply_editor_command(
            &EditorState {
                buffer,
                cursor,
                mark,
                clipboard: clip,
            },
            command,
        )
    }

    /// T-E3 — the motions: scalar steps (multi-byte whole), logical
    /// line edges and line up/down with column clamping; motions keep
    /// the mark (the region extends).
    #[test]
    fn the_motions_move_by_scalars_and_logical_lines() {
        use EditorCommand::*;
        assert_eq!(
            edit("añb", 1, None, None, CursorForward).cursor,
            3,
            "ñ moves whole"
        );
        assert_eq!(edit("añb", 3, None, None, CursorBackward).cursor, 1);
        assert_eq!(
            edit("ab", 0, None, None, CursorBackward).cursor,
            0,
            "clamped at 0"
        );
        assert_eq!(
            edit("ab", 2, None, None, CursorForward).cursor,
            2,
            "clamped at end"
        );
        let text = "one\ntwo2\nx";
        assert_eq!(edit(text, 6, None, None, LineStart).cursor, 4);
        assert_eq!(edit(text, 5, None, None, LineEnd).cursor, 8);
        assert_eq!(edit(text, 6, None, None, LineUp).cursor, 2, "column kept");
        assert_eq!(
            edit(text, 7, None, None, LineDown).cursor,
            10,
            "column clamped to the short line"
        );
        assert_eq!(edit(text, 1, None, None, LineUp).cursor, 1, "no line above");
        assert_eq!(
            edit(text, 9, Some(2), None, LineStart).mark,
            Some(2),
            "motions keep the mark"
        );
    }

    /// T-E4 — the surgery: kill to the line end (into the slot, the
    /// newline kept), forward delete, mark/region cut and copy, paste.
    #[test]
    fn the_surgery_edits_through_the_single_slot() {
        use EditorCommand::*;
        let kill = edit("ab\ncd", 1, None, None, KillToLineEnd);
        assert_eq!(kill.text.as_deref(), Some("a\ncd"));
        assert_eq!(kill.clipboard.as_deref(), Some("b"));
        assert_eq!(
            edit("ab\ncd", 2, None, None, KillToLineEnd).text,
            None,
            "nothing at the line end"
        );

        assert_eq!(
            edit("hold", 0, None, None, DeleteForward).text.as_deref(),
            Some("old")
        );
        assert_eq!(edit("hold", 4, None, None, DeleteForward).text, None);

        let cut = edit("alpha beta", 10, Some(2), None, CutRegion);
        assert_eq!(cut.text.as_deref(), Some("al"));
        assert_eq!(cut.cursor, 2);
        assert_eq!(cut.clipboard.as_deref(), Some("pha beta"));
        assert_eq!(cut.mark, None);

        let copy = edit("prefixed", 2, Some(0), Some("old"), CopyRegion);
        assert_eq!(copy.text, None, "copy never edits");
        assert_eq!(
            copy.clipboard.as_deref(),
            Some("pr"),
            "copy overwrites the slot"
        );
        assert_eq!(copy.cursor, 2);

        assert_eq!(
            edit("ab", 1, None, None, CutRegion).text,
            None,
            "no mark, no region"
        );

        let paste = edit("al", 2, None, Some("pha beta"), Paste);
        assert_eq!(paste.text.as_deref(), Some("alpha beta"));
        assert_eq!(paste.cursor, 10);
        assert_eq!(
            edit("al", 2, None, None, Paste).text,
            None,
            "an empty slot pastes nothing"
        );
    }

    proptest! {
        // T-E5 — every outcome's cursor lands on a scalar boundary
        // inside the (new) buffer, whatever the input offsets.
        #[test]
        fn every_outcome_lands_on_a_boundary(
            buffer in "[a-zñ\\n€]{0,12}",
            cursor in 0usize..40,
            mark in proptest::option::of(0usize..40),
            command_index in 0usize..12,
        ) {
            use EditorCommand::*;
            let commands = [
                CursorBackward, CursorForward, LineUp, LineDown, LineStart,
                LineEnd, KillToLineEnd, DeleteForward, SetMark, CutRegion,
                CopyRegion, Paste,
            ];
            let out = edit(&buffer, cursor, mark, Some("ü"), commands[command_index]);
            let text = out.text.as_deref().unwrap_or(&buffer);
            prop_assert!(out.cursor <= text.len());
            prop_assert!(text.is_char_boundary(out.cursor));
            if let Some(mark) = out.mark {
                prop_assert!(mark <= text.len() && text.is_char_boundary(mark));
            }
        }

        // T-E6 — cut then paste at the same cursor restores the buffer.
        #[test]
        fn cut_then_paste_restores_the_buffer(
            buffer in "[a-zñ€]{0,12}",
            cursor in 0usize..40,
            mark in 0usize..40,
        ) {
            let cut = edit(&buffer, cursor, Some(mark), None, EditorCommand::CutRegion);
            let after = cut.text.clone().unwrap_or_else(|| buffer.clone());
            let paste = edit(&after, cut.cursor, None, cut.clipboard.as_deref(), EditorCommand::Paste);
            let restored = paste.text.unwrap_or(after);
            prop_assert_eq!(restored, buffer);
        }
    }
}
