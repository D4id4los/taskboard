// SPDX-License-Identifier: AGPL-3.0-only

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle as _;

use taskboard_domain::StateCommand;

use crate::actions::ActionId;
use crate::view_state::Flow;
use crate::{AppWindow, KeyboardState};

use super::Adapter;
use super::FocusHandover;
use super::{parse_effort_row, settle_pointer_conflict};
use crate::adapter::install_seam;

/// The picker grid's focus seam (round-3 D25, plan §5.3): the
/// grid `FocusScope`'s `changed has-focus` mirrors onto the shell —
/// the `DatePicker` context rides the chain head exactly while the
/// grid holds focus, and never masks (Escape resolves `ModeNormal`
/// from `ViInsert` regardless).
pub(in crate::adapter) fn install_picker_grid_seam(
    window: &AppWindow,
    adapter: &Rc<RefCell<Adapter>>,
) {
    install_seam!(window: window.on_date_picker_grid_focus_changed, adapter: adapter; // slint: date-picker-grid-focus-changed
    bind mut (a, window), args (focused: bool), {        a.shell.date_picker_grid = focused;
    // The mirror rides with the seam (the Down-in-field path
    // lands here without a `sync` around it).
    window
        .global::<KeyboardState>()
        .set_date_picker_grid(focused);

    });
}

/// #2045's click-arm gate: the settle funnel's only click-path entry
/// is the date field's own focus loss (the composition's `focus-lost`
/// seam), so a click arm guards a real settle-skip iff its grab can
/// take the field's focus — the read sees the PRE-GRAB mirror (the
/// funnel is deferred after the seam, the D-3.4 ordering the design
/// already relies on). An ungated arm whose grab fires no funnel
/// strands the one-shot latch and swallows the NEXT genuine settle
/// once (#2045).
fn click_grab_can_fire_funnel(window: &AppWindow) -> bool {
    window
        .global::<crate::DateEditorFacts>()
        .get_field_focused()
}

#[allow(clippy::too_many_lines)] // the r2 D25 seam family, kept flat
pub(in crate::adapter) fn install_due_seam(window: &AppWindow, adapter: &Rc<RefCell<Adapter>>) {
    install_seam!(window: window.on_task_due_edit_opened, adapter: adapter; // slint: task-due-edit-opened
    bind mut (a, window), args (), {        a.begin_date_edit(&window, crate::view_state::DateField::Due);

    });

    // The rule section's jump affordance (r4 D30): an unarmed row's
    // due-date repair opens the SAME due editor — the callback is the
    // metadata row's due-edit seam under a second name, no new focus
    // plumbing (chunk 6's machinery arms from there).
    install_seam!(window: window.on_task_rule_jump_to_due_clicked, adapter: adapter; // slint: task-rule-jump-to-due-clicked
    bind mut (a, window), args (), {        a.begin_date_edit(&window, crate::view_state::DateField::Due);

    });

    // D31a: the section's un-mute affordance — the focused task is the
    // target (the section always names its subject), the banner's
    // one-shot machinery is not needed.
    install_seam!(window: window.on_task_rule_unmute_clicked, adapter: adapter; // slint: task-rule-unmute-clicked
    bind mut (a, window), args (), {        a.route(&window, ActionId::ReminderUnmute);

    });

    install_seam!(window: window.on_task_scheduled_edit_opened, adapter: adapter; // slint: task-scheduled-edit-opened
    bind mut (a, window), args (), {        a.begin_date_edit(&window, crate::view_state::DateField::Scheduled);

    });

    install_seam!(window: window.on_task_date_edited, adapter: adapter; // slint: task-date-edited
    bind mut (a, window), args (text), {        if let Some(editor) = a.view_state.date_editor_mut() {
        editor.buffer = text.to_string();
        editor.echo =
            crate::due_edit::echo(&editor.buffer, chrono::Utc::now(), &chrono::Local);
        // The Buffer-source live sync (r4 D25): a parseable buffer
        // re-seeds the picker per keystroke (the field wins while
        // typing); empty or junk leaves it untouched — the validity
        // flavour carries the state.
        let now = chrono::Utc::now();
        let seeded = editor.picker.as_ref().and_then(|picker| {
            crate::due_edit::sync_buffer_picker(
                &editor.buffer,
                picker,
                crate::due_edit::SyncSource::Buffer,
                now,
                &chrono::Local,
            )
        });
        if let Some((_, Some(seeded))) = seeded {
            editor.picker = Some(seeded);
        }
    }
    // The echo and the seeded picker both ride a full pass now.
    a.refresh_forced(&window);

    });

    install_seam!(window: window.on_task_date_accepted, adapter: adapter; // slint: task-date-accepted
    bind mut (a, window), args (text), {        // The N-4/#893/#1764 stamping law: `Due` stamps the day-window
        // end (`DayEnd`), `Scheduled` stamps the day-window start
        // (`DayStart`) over the injected day facts.
        let Flow::EditDate { field, .. } = *a.view_state.flow() else {
            return;
        };
        match crate::due_edit::parse_stamp(
            &text,
            chrono::Utc::now(),
            &a.calendar(),
            bare_stamp_for_field(field),
        ) {
            // A refusal keeps the buffer and dispatches nothing.
            Err(crate::due_edit::DueParseError) => {}
            parsed => commit_date(&mut a, &window, parsed.expect("non-error parse")),
        }

    });

    install_seam!(window: window.on_task_date_picker_toggled, adapter: adapter; // slint: task-date-picker-toggled
    bind mut (a, window), args (), {        // Both arms set the steal latch (round-5 F8, D-3.4): the
    // calendar button's click grab can settle the armed editor
    // before/around the toggle arrives, ending the flow the toggle
    // is supposed to serve. The open arm additionally hands focus
    // back to the field (the default-open contract: visible,
    // click-armed, idle, the text field keeps focus).
    // Both arms set the steal latch; the take decides the arm.
    let mut picker_was_open = false;
    // The gate reads the pre-grab mirror before any state move: both
    // arms arm iff the field held focus at the click — an arm whose
    // grab fires no funnel strands the one-shot latch and swallows
    // the NEXT genuine settle once (#2045).
    let grab_can_fire_funnel = click_grab_can_fire_funnel(&window);
    if let Some(editor) = a.view_state.date_editor_mut() {
        picker_was_open = editor.picker.take().is_some();
        if grab_can_fire_funnel {
            editor.focus_steal = true;
        }
    }
    if picker_was_open {
        // The close arm kills the picker's quick list with it (M3b
        // B2c — the grandchild never outlives its parent): the class's
        // open bit closes, the field's watcher closes the toggle, and
        // the per-parent panel's gate AND unmounts it. Without this,
        // a stale bit would re-mount the quick panel uninvited on the
        // next picker open (the composition instance survives the
        // picker's close).
        window.global::<crate::TimeFieldFacts>().set_open(false);
        a.refresh_forced(&window);
    } else {
        let _ = a.seed_due_picker(false);
        a.focus_handover = FocusHandover::Field;
        a.refresh_forced(&window);
    }

    });

    install_seam!(window: window.on_task_date_picker_key, adapter: adapter; // slint: task-date-picker-key
    bind mut (a, window), args (code), {        // The click seams carry the widget's int code space; the
    // registry actions arrive as typed `PickerKey` effects on the
    // same function (round-3 D25: one implementation, two
    // dispatch sites).
    let Some(key) = crate::due_edit::DatePickerKey::from_code(code) else {
        return;
    };
    // The click seams' grab guard (r4 D24): a panel interaction may
    // move focus (the IconButtons' click grabs) — the settle funnel
    // must skip that steal. The keyboard path arms nothing (#1854:
    // the old per-key entry set survived every grid-phase exit that
    // fires no funnel and swallowed the NEXT genuine settle).
    if let Some(editor) = a.view_state.date_editor_mut()
        && editor.picker.is_some()
        && click_grab_can_fire_funnel(&window)
    {
        editor.focus_steal = true;
    }
    a.apply_picker_key(&window, key);

    });

    install_seam!(window: window.on_date_picker_dismiss_requested, adapter: adapter; // slint: date-picker-dismiss-requested
    bind mut (a, window), args (), {        // The child-first ladder's child rung (M3b B2a, #1254, the ruled
    // C-4(a)): the editor host's `dismissed` (an outside click) and
    // its routed dead-space knob (`child-dismissed`) both land here
    // while the picker — the host's nested child panel — is open, and
    // close ONLY the picker: the editor and its buffer stay armed
    // (the r4 D24 rule). No settle.
    drop_date_picker(&mut a, &window);

    });

    install_seam!(window: window.on_date_editor_focus_lost, adapter: adapter; // slint: date-editor-focus-lost
    bind mut (a, window), args (), {        settle_date_editor(&mut a, &window);

    });

    // The intra-picker click arm (task-detail-editor UX plan US-2/D-6,
    // N-5): the TimeField's field click arms the same one-shot
    // focus-steal latch the programmatic field→grid hand-over uses —
    // the settle funnel consumes it once, so the focus move into the
    // picker's time field never settles the editor (the reproduction
    // journey us2_s1's oracle).
    // slint: task-date-time-field-armed
    install_seam!(window: window.on_task_date_time_field_armed, adapter: adapter;
    bind mut (a, window), args (), {        // The gate (#2045): the arm guards the funnel skip iff the
    // grab can take the field's focus; an ungated arm whose grab
    // fires no funnel strands the one-shot latch and swallows the
    // NEXT genuine settle once.
    if click_grab_can_fire_funnel(&window)
        && let Some(editor) = a.view_state.date_editor_mut()
    {
        editor.focus_steal = true;
    }
    a.refresh_forced(&window);

    });

    install_seam!(window: window.on_task_date_time_edited, adapter: adapter; // slint: task-date-time-edited
    bind mut (a, window), args (text), {        apply_due_time_edited(&mut a, &window, &text);

    });

    // The quick list's typed-shim seam (round-5 D6): the flyout scope
    // forwards the raw key text; the adapter appends it to the mirror
    // and runs the field's own edited logic (the old in-widget shim
    // appended to the field buffer, which the adapter echoes verbatim
    // — the mirror is the same single writer).
    install_seam!(window: window.on_task_date_quick_typed, adapter: adapter; // slint: task-date-quick-typed
    bind mut (a, window), args (key), {        let mut text = a
        .view_state
        .date_editor()
        .map_or(String::from("--:--"), |editor| editor.time_text.clone());
    text.push_str(&key);
    apply_due_time_edited(&mut a, &window, &text);

    });

    // The quick-times chevron's seam (round-5 F8): the latch skips
    // the settle funnel the chevron's click-grab would otherwise
    // trigger, the digit filter disarms for this open (the full list
    // seeds), and the focus nonce re-grabs the fresh panel (the P5
    // record — an init grab alone does not take).
    install_seam!(window: window.on_task_date_quick_toggled, adapter: adapter; // slint: task-date-quick-toggled
    bind mut (a, window), args (), {        if let Some(editor) = a.view_state.date_editor_mut() {
        // The gate (#2045): the arm guards the funnel skip iff the
        // grab can take the field's focus; an ungated arm whose grab
        // fires no funnel strands the one-shot latch and swallows the
        // NEXT genuine settle once. The filter's disarm below is the
        // quick list's own open contract (round-5 F8), not the
        // latch — it stays unconditional.
        if click_grab_can_fire_funnel(&window) {
            editor.focus_steal = true;
        }
        editor.time_filter_armed = false;
    }
    a.refresh_forced(&window);
    let nonce = window.get_date_quick_nonce();
    window.set_date_quick_nonce(nonce.wrapping_add(1));

    });

    install_seam!(window: window.on_task_date_time_picked, adapter: adapter; // slint: task-date-time-picked
    bind mut (a, window), args (minutes), {        let Some(time) = crate::due_edit::time_of_minutes(minutes) else {
        return;
    };
    let Some(editor) = a.view_state.date_editor_mut() else {
        return;
    };
    let Some(picker) = editor.picker.as_mut() else {
        return;
    };
    picker.set_time(Some(time));
    // The pick is a picker-source write — the typing session's
    // filter disarms (round-5 F10: the next open seeds unfiltered).
    editor.time_filter_armed = false;
    // Picker-source sync (r4 D26): the canonical rendering wins
    // the field mirror, and the due buffer re-renders from the
    // selection.
    editor.time_text = crate::due_edit::format_time_hm(time);
    sync_buffer_from_picker(&mut a);
    a.refresh_forced(&window);

    });

    install_seam!(window: window.on_task_date_time_accepted, adapter: adapter; // slint: task-date-time-accepted
    bind mut (a, window), args (text), {        if let Some(editor) = a.view_state.date_editor_mut() {
        editor.time_filter_armed = false;
    }
    match crate::due_edit::parse_time_lenient(&text) {
        // A refusal keeps the typed text — the validity flavour
        // makes it visible — and dispatches nothing.
        None => {
            if let Some(editor) = a.view_state.date_editor_mut() {
                editor.time_text = text.to_string();
            }
            a.refresh_forced(&window);
        }
        Some(time) => {
            let Some(editor) = a.view_state.date_editor_mut() else {
                return;
            };
            let Some(picker) = editor.picker.as_mut() else {
                return;
            };
            picker.set_time(Some(time));
            let Some(instant) = picker.commit_instant(&chrono::Local) else {
                a.refresh_forced(&window);
                return;
            };
                    commit_date(&mut a, &window, Some(instant));
        }
    }

    });

    install_seam!(window: window.on_task_date_day_clicked, adapter: adapter; // slint: task-date-day-clicked
    bind mut (a, window), args (cell), {        let Flow::EditDate { field, .. } = *a.view_state.flow() else {
        return;
    };
    let Some(editor) = a.view_state.date_editor_mut() else {
        return;
    };
    let Some(date) = editor
        .picker
        .as_ref()
        .and_then(|picker| {
            picker
                .grid()
                .get(usize::try_from(cell).unwrap_or(usize::MAX))
                .and_then(|c| c.date)
        })
    else {
        return; // a blank or a stale index
    };
    editor
        .picker
        .as_mut()
        .expect("checked above")
        .set_cursor(date);
    let picker_time = editor
        .picker
        .as_ref()
        .expect("checked above")
        .time();
    // The commit mint: a timed picker carries the picked/stepped time
    // (round-3 D9 — the typed time is data); a date-only picker stamps
    // the field's day boundary (`Due` → `DayEnd`, `Scheduled` →
    // `DayStart`, #893/#1764) over the injected day facts. The law
    // applies exactly when no time component exists anywhere in the
    // entry path.
    let instant = if picker_time.is_none() {
        Some(bare_stamp_for_field(field).stamp(&a.calendar(), date))
    } else {
        editor
            .picker
            .as_ref()
            .expect("checked above")
            .commit_instant(&chrono::Local)
    };
    let Some(instant) = instant else {
        a.refresh_forced(&window);
        return;
    };
    commit_date(&mut a, &window, Some(instant));

    });
}

impl Adapter {
    /// The one date-begin funnel (round-3 D11; keymap-parity plan
    /// D-4): settle any live flow, arm `field`'s editor, seed the
    /// buffer with the field's *current value*, refresh, then open
    /// the picker default-open. Both fronts land here — the row
    /// affordance's callbacks (the `// slint:` seams) and the
    /// `task.due-edit`/`task.scheduled-edit` keyboard route — click
    /// ≡ key at the funnel; the subjectless detail is the typed inert
    /// (the flow never arms).
    pub(in crate::adapter) fn begin_date_edit(
        &mut self,
        window: &AppWindow,
        field: crate::view_state::DateField,
    ) {
        settle_pointer_conflict(self, window);
        // The detail exclusivity posture (US-3/D-8): opening a date
        // editor closes the effort editor (one editor at a time).
        self.effort_editor = None;
        let state = self.state.load_full();
        let outcomes = self.view_state.begin_edit_date(&state, field);
        let value = self
            .view_state
            .subject_task()
            .and_then(|id| state.tasks.get(&id))
            .and_then(|t| match field {
                crate::view_state::DateField::Due => t.duedate,
                crate::view_state::DateField::Scheduled => t.scheduled,
            });
        if let Some(editor) = self.view_state.date_editor_mut() {
            editor.buffer = crate::due_edit::format_entry(value, &chrono::Local);
            editor.echo = crate::due_edit::echo(&editor.buffer, chrono::Utc::now(), &chrono::Local);
        }
        // The picker is default-open on edit entry (round-3 D10) —
        // visible, click-armed, and idle: the text field keeps focus
        // (typing-first preserved). Seed before `apply_outcomes` so the
        // begin lands in a single derive pass (#1751); inert when the
        // begin refused (the flow never armed).
        let _ = self.seed_due_picker(false);
        self.apply_outcomes(window, &outcomes);
    }

    /// The description editor's begin funnel (round-3 D15; keymap-parity
    /// plan D-4): settle any live flow, then arm the subject's editor
    /// (the buffer seeds view-state side, the `EditDescription` flow's
    /// own rule). Both fronts land here — the closed body's click seam
    /// and the `task.description-edit` keyboard route.
    pub(in crate::adapter) fn begin_description_edit(&mut self, window: &AppWindow) {
        settle_pointer_conflict(self, window);
        let state = self.state.load_full();
        let Some(task) = self.view_state.subject_task() else {
            return; // the subjectless detail: the typed inert
        };
        let outcomes = self.view_state.begin_edit_description(&state, task);
        self.apply_outcomes(window, &outcomes);
    }

    /// The picker's one key body (round-3 D25): the keyboard's
    /// `picker.*` actions and the widget's click seams both land
    /// here — the same `due_picker` mutations, the commit through the
    /// one `commit_date` funnel, the refresh after every move.
    pub(in crate::adapter) fn apply_picker_key(
        &mut self,
        window: &AppWindow,
        key: crate::due_edit::DatePickerKey,
    ) {
        use crate::due_edit::DatePickerKey as K;
        let Some(editor) = self.view_state.date_editor_mut() else {
            return; // a stale stroke against an already-closed picker
        };
        let Some(picker) = editor.picker.as_mut() else {
            return; // a stale stroke against an already-closed picker
        };
        // Grid-Enter is the phase hand-over, never a commit
        // (r4 D25, review focus b): the armed field takes focus
        // via the one-shot flag; the typed path and the combobox
        // own the commits through the one funnel. Day-cell clicks
        // keep their direct `commit_date`.
        let mut hand_over = false;
        match key {
            K::Left => picker.move_days(-1),
            K::Right => picker.move_days(1),
            K::Up => picker.move_days(-7),
            K::Down => picker.move_days(7),
            K::PrevMonth => picker.move_months(-1),
            K::NextMonth => picker.move_months(1),
            K::MonthStart => picker.month_edge(true),
            K::MonthEnd => picker.month_edge(false),
            // The time steppers (round-3 D9, r4 D26): ±15 min,
            // wrapping — the date follows the wrap, an unset time
            // seeds midnight first (r4 D23). Button-only; the combobox
            // row's steppers land on the same codes.
            K::TimeBack => picker.step_time(-1),
            K::TimeForward => picker.step_time(1),
            K::Commit => hand_over = true,
        }
        if hand_over {
            // The programmatic hand-over fires no settle (a focus
            // GAIN has no funnel): a latch left armed — a
            // picker-panel click grab whose settle funnel never
            // fired — is stale here, and a latch left riding would
            // swallow the NEXT genuine settle (the drop funnel's
            // recorded hazard; the ruled walk cells' precedent,
            // #1854).
            editor.focus_steal = false;
            self.focus_handover = FocusHandover::Field;
            self.refresh_forced(window);
            return;
        }
        // The Picker-source live sync (r4 D25): every move re-renders
        // the buffer/echo from the selection, and a stepped time wins
        // the combobox's mirror.
        if matches!(key, K::TimeBack | K::TimeForward)
            && let Some(picker) = editor.picker.as_ref()
        {
            // A picker-source write disarms the digit filter
            // (round-5 F10).
            editor.time_filter_armed = false;
            editor.time_text = picker
                .time()
                .map_or("--:--".to_owned(), crate::due_edit::format_time_hm);
        }
        sync_buffer_from_picker(self);
        self.refresh_forced(window);
    }
}

/// Opens the picker anchored on the armed field's current value (or
/// today) — the calendar button's, the Down-in-field toggle's, and
/// the default-open begin's shared path. `focus_grid` is the one-shot
/// `focus-on-mount` flag: `false` keeps the text field focused
/// (typing-first), `true` hands focus to the grid.
impl Adapter {
    /// Seeds the armed date editor's picker state without triggering a
    /// refresh pass (#1751). Returns `true` when an `EditDate` flow was
    /// active and seeded.
    pub(in crate::adapter) fn seed_due_picker(&mut self, focus_grid: bool) -> bool {
        let state = self.state.load_full();
        let field = match self.view_state.flow() {
            Flow::EditDate { field, .. } => *field,
            _ => return false,
        };
        let anchor = self
            .view_state
            .subject_task()
            .and_then(|id| state.tasks.get(&id))
            .and_then(|t| match field {
                crate::view_state::DateField::Due => t.duedate,
                crate::view_state::DateField::Scheduled => t.scheduled,
            });
        self.focus_handover = if focus_grid {
            FocusHandover::Grid
        } else {
            FocusHandover::None
        };
        let Some(editor) = self.view_state.date_editor_mut() else {
            return false;
        };
        editor.picker = Some(crate::due_edit::DuePickerState::open(
            chrono::Local::now().date_naive(),
            anchor,
            &chrono::Local,
        ));
        // The combobox's mirror opens on the picker's seeded time —
        // canonical when a non-midnight anchor carries one, the
        // unset echo otherwise (r4 D23's display rule).
        editor.time_text = editor
            .picker
            .as_ref()
            .and_then(crate::due_edit::DuePickerState::time)
            .map_or("--:--".to_owned(), crate::due_edit::format_time_hm);
        // A fresh open seeds the quick list unfiltered (round-5 F10):
        // the value mirror is the filter's input, but only a typed
        // keystroke arms it.
        editor.time_filter_armed = false;
        true
    }

    pub(in crate::adapter) fn open_due_picker(&mut self, window: &AppWindow, focus_grid: bool) {
        if self.seed_due_picker(focus_grid) {
            self.refresh_forced(window);
        }
    }
}

/// The due combobox's edited logic (r4 D26), shared by the field's
/// `edited` seam and the quick list's typed-shim seam (round-5 D6 —
/// the shim appends to the mirror, then runs this same body).
pub(in crate::adapter) fn apply_due_time_edited(a: &mut Adapter, window: &AppWindow, text: &str) {
    // The keystroke arms the digit filter (round-5 F10, D-3.5):
    // narrowing is per-keystroke only, never an open-time seed.
    let Some(editor) = a.view_state.date_editor_mut() else {
        a.refresh_forced(window);
        return;
    };
    editor.time_filter_armed = true;
    // The field's value echo seeds its buffer ("--:--" while no
    // time exists), so the first keystroke's text carries it as a
    // prefix — strip the echo, keep the typed digits.
    let mut text = text.to_string();
    if let Some(stripped) = text.strip_prefix("--:--") {
        text = stripped.to_owned();
    }
    editor.time_text.clone_from(&text);
    // Buffer-source seeding (r4 D26): a lenient-parse hit moves
    // the picker's time live; junk/partial leaves it untouched
    // (the validity flavour shows the state).
    if let Some(time) = crate::due_edit::parse_time_lenient(&text)
        && let Some(picker) = editor.picker.as_mut()
    {
        picker.set_time(Some(time));
    }
    a.refresh_forced(window);
}

/// The picker-source buffer sync (r4 D26, the §4.3 helper's Picker
/// arm in its adapter plumbing until the pure helper lands): the due
/// buffer/echo re-render from the picker's current selection.
pub(in crate::adapter) fn sync_buffer_from_picker(a: &mut Adapter) {
    let now = chrono::Utc::now();
    let synced = a.view_state.date_editor_mut().and_then(|editor| {
        let picker = editor.picker.as_ref()?;
        crate::due_edit::sync_buffer_picker(
            &editor.buffer,
            picker,
            crate::due_edit::SyncSource::Picker,
            now,
            &chrono::Local,
        )
    });
    if let Some((buffer, None)) = synced
        && let Some(editor) = a.view_state.date_editor_mut()
    {
        editor.echo = crate::due_edit::echo(&buffer, now, &chrono::Local);
        editor.buffer = buffer;
    }
}

/// Maps a date editor's target field onto the bare-date stamping
/// boundary (`#1764`): `Due` stamps the day-window end (`DayEnd`),
/// `Scheduled` stamps the day-window start (`DayStart`).
fn bare_stamp_for_field(field: crate::view_state::DateField) -> taskboard_domain::BareDateStamp {
    match field {
        crate::view_state::DateField::Due => taskboard_domain::BareDateStamp::DayEnd,
        crate::view_state::DateField::Scheduled => taskboard_domain::BareDateStamp::DayStart,
    }
}

/// The picker-only drop (the child-first ladder's top rung, M3b B2a,
/// #1254): takes the open date picker off the armed editor and
/// nothing else — the flow, the buffer and the focus stay. `true` =
/// a picker was open and dropped. The ladder's ROUTE lives at the
/// mount site (the editor host's `dismissed` resolves child-first in
/// Slint): this funnel is the child rung alone, never the field's
/// own focus loss (that keeps `settle_date_editor`).
///
/// The drop also consumes the one-shot focus-steal latch: the
/// toggle's open arm arms it against the grab around its own click,
/// and the outside click that drops the picker ENDS that hand-over —
/// a latch left armed would swallow the NEXT genuine settle (the
/// following outside click could no longer close the editor).
pub(in crate::adapter) fn drop_date_picker(a: &mut Adapter, window: &AppWindow) -> bool {
    let Some(editor) = a.view_state.date_editor_mut() else {
        return false;
    };
    if editor.picker.take().is_none() {
        return false;
    }
    // The picker's death closes its quick list with it (M3b B2c — the
    // grandchild never outlives its parent; the widget's watcher
    // chain closes the field's toggle through the facts write).
    window.global::<crate::TimeFieldFacts>().set_open(false);
    editor.focus_steal = false;
    a.refresh_forced(window);
    true
}

/// The D24 settle funnel (r4 D24): the one commit/discard rule for
/// the armed date editor's own seams (focus loss, the dismissal
/// click). A non-empty parseable buffer commits through the one
/// `commit_date`; empty or non-conforming discards — no command, the
/// prior value survives, the editor collapses. The programmatic
/// focus-steal latch (the phase steps, the panel's own controls)
/// consumes the skip: a hand-over never settles the text the user is
/// mid-way through. `true` = committed.
pub(in crate::adapter) fn settle_date_editor(a: &mut Adapter, window: &AppWindow) -> bool {
    let Flow::EditDate { field, .. } = *a.view_state.flow() else {
        return false;
    };
    match a.view_state.date_editor_mut() {
        Some(editor) if editor.focus_steal => {
            editor.focus_steal = false;
            return false;
        }
        _ => {}
    }
    // The typing session ends with the flow (the armed filter never
    // outlives the buffer it filters — D-3.5's funnel passenger).
    if let Some(editor) = a.view_state.date_editor_mut() {
        editor.time_filter_armed = false;
    }
    let text = a
        .view_state
        .date_editor()
        .map_or(String::new(), |editor| editor.buffer.clone());
    let now = chrono::Utc::now();
    // Non-empty and parseable: click-away ≡ Return — the same
    // `parse_stamp` mint the typed Return path uses (the N-4/#1764 law:
    // one funnel, one mint per field).
    if let Ok(Some(instant)) =
        crate::due_edit::parse_stamp(&text, now, &a.calendar(), bare_stamp_for_field(field))
    {
        commit_date(a, window, Some(instant));
        return true;
    }
    // Empty never means clear on focus loss (a stray steal must not
    // nuke a due date) and junk cannot linger: both discard — the
    // flow ends clean, the prior value survives. The discard's wipe
    // is the level's drop (D-H2).
    let outcomes = a.view_state.end_edit_date();
    a.apply_outcomes(window, &outcomes);
    false
}

/// The one commit funnel (r2 D25, round-3 D8): dispatch the typed
/// `UpdateTask` change for the flow's field, then end the flow.
/// `None` clears (the empty-entry / x-clear semantics).
pub(in crate::adapter) fn commit_date(
    a: &mut Adapter,
    window: &AppWindow,
    instant: Option<chrono::DateTime<chrono::Utc>>,
) {
    let task = match a.view_state.flow() {
        Flow::EditDate { task, field } => (*task, *field),
        _ => return,
    };
    let (duedate, scheduled) = match task.1 {
        crate::view_state::DateField::Due => (Some(instant), None),
        crate::view_state::DateField::Scheduled => (None, Some(instant)),
    };
    let command = StateCommand::UpdateTask {
        id: task.0,
        changes: taskboard_domain::TaskChanges {
            duedate,
            scheduled,
            ..taskboard_domain::TaskChanges::default()
        },
    };
    if a.commands.try_send(command).is_err() {
        tracing::warn!("command channel full or closed; dropped");
    }
    // The commit's consume is the flow's end — the level drops with
    // its buffers (D-H2), so the next pass renders the empty editor.
    let outcomes = a.view_state.end_edit_date();
    a.apply_outcomes(window, &outcomes);
}

/// The effort editor's one commit funnel (US-3/D-8): parse through
/// the shared predicate (`parse_effort_row` — the walk placement's
/// parse), dispatch the exact sparse mask, close the editor.
pub(in crate::adapter) fn commit_effort_editor(a: &mut Adapter, window: &AppWindow) {
    let Some(editor) = a.effort_editor.as_ref() else {
        return;
    };
    let trimmed = editor.buffer.trim().to_owned();
    // The D-5 guard: a commit of an unchanged value dispatches
    // nothing (the always-on row blurs constantly; nothing ever
    // consumed the editor, so the buffer stays).
    if trimmed == editor.last_committed {
        return;
    }
    let effort_change = if trimmed.is_empty() {
        Some(None)
    } else if let Some(effort) = parse_effort_row(&trimmed) {
        Some(Some(effort))
    } else {
        // The refusal: the buffer kept, nothing dispatches
        // (the date-editor refusal posture, AC-2).
        a.refresh_forced(window);
        return;
    };
    let id = editor.task;
    if a.commands
        .try_send(StateCommand::UpdateTask {
            id,
            changes: taskboard_domain::TaskChanges {
                effort: effort_change,
                ..taskboard_domain::TaskChanges::default()
            },
        })
        .is_err()
    {
        tracing::warn!("effort commit dropped: command channel full or closed");
        return;
    }
    // The row stays armed (always-on): the baseline moves to the
    // committed value, so the Return+blur pair never double-dispatches.
    if let Some(editor) = a.effort_editor.as_mut() {
        editor.last_committed = trimmed;
    }
    a.finish_mutation(window);
    a.refresh_forced(window);
}

impl Adapter {
    /// The picker-invoke routing (#1227, US-1/S3): the cursor's row
    /// index resolves against the same published projection the rows
    /// were minted from — 0/1 are the plain reflex rows (the exact
    /// `AppUndo`/`AppRedo` routes the keyboard uses), 2+i an undo-step
    /// row, then the branch rows. Every arm lands in the same seam
    /// bodies the click path runs (`undo_picker_commit` — US-4/AC-2's
    /// byte-identical dispatch).
    pub(in crate::adapter) fn invoke_picker_row(&mut self, window: &AppWindow, index: usize) {
        let resolved = {
            let undo = &self.state.load_full().undo;
            let targets = undo.recent.len();
            if index == 0 || index == 1 {
                None
            } else if index < 2 + targets {
                undo.recent.get(index - 2).map(|row| (row.id, false))
            } else {
                undo.branch_children
                    .get(index - 2 - targets)
                    .map(|row| (row.id, true))
            }
        };
        match resolved {
            None if index == 0 => self.undo_picker_commit(window, |a, window| {
                a.route(window, ActionId::AppUndo);
            }),
            None if index == 1 => self.undo_picker_commit(window, |a, window| {
                a.route(window, ActionId::AppRedo);
            }),
            Some((target, false)) => self.pick_undo_target(window, target),
            Some((target, true)) => self.pick_undo_branch(window, target),
            // A cursor past the projection's rows (a refresh shrank
            // the windows between the stroke and the invoke): the
            // close with nothing dispatched — the AC-4 shape.
            _ => {
                self.shell.undo_picker = false;
                self.sync_undo_picker_models(window);
            }
        }
    }
}
