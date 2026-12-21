// SPDX-License-Identifier: AGPL-3.0-only

use std::cell::RefCell;
use std::rc::Rc;

use slint::{ComponentHandle as _, SharedString};

use taskboard_domain::TaskId;

use crate::AppWindow;
use crate::actions::ActionId;
use crate::view_state::TodaySectionKey;

use super::Adapter;
use super::{send_card_track_toggle, send_toggled_done, settle_pointer_conflict};
use crate::adapter::install_seam;

/// The today view's row seams (chunk 10 D7): click, activation, and
/// context — every one focuses the row first (the board card's §7.1
/// discipline, with the selection-follows-focus retarget), then the
/// activation/context seams route through the action layer's verbs.
#[allow(clippy::too_many_lines)] // one seam block, kept flat
pub(in crate::adapter) fn install_today_row_seams(
    window: &AppWindow,
    adapter: &Rc<RefCell<Adapter>>,
) {
    install_seam!(window: window.on_today_row_clicked, adapter: adapter; // slint: today-row-clicked
    bind mut (a, window), args (section, row), {        settle_pointer_conflict(&mut a, &window);
    focus_today_row(&mut a, &window, section, row);

    });
    // The disclosure toggle's seam (#1699): the section index maps to
    // its view-state key, the toggle flips the per-session set (the
    // landing retarget inside), and the refresh re-derives the section
    // models (the mount law's data half — the pass owns the render).
    install_seam!(window: window.on_today_section_toggled, adapter: adapter; // slint: today-section-toggled
    bind mut (a, window), args (section), {        let Some(key) = section_key(usize::try_from(section).unwrap_or(usize::MAX))
    else {
        return; // a stale index degrades to a no-op
    };
    let day = a.day_ctx();
    let kiosk = a.kiosk;
    let state = a.state.load_full();
    let outcomes = a
        .view_state
        .toggle_today_section(key, &state, kiosk, &day);
    drop(state);
    a.apply_outcomes(&window, &outcomes);
    a.refresh_forced(&window);

    });
    // The meta sections' toggles (#1699): the habits and timers
    // blocks' headers route the same view-state toggle under their
    // own keys.
    install_seam!(window: window.on_today_habits_section_toggled, adapter: adapter; // slint: today-habits-section-toggled
    bind mut (a, window), args (), {        let day = a.day_ctx();
    let kiosk = a.kiosk;
    let state = a.state.load_full();
    let outcomes = a.view_state.toggle_today_section(
        crate::view_state::TodaySectionKey::Habits,
        &state,
        kiosk,
        &day,
    );
    drop(state);
    a.apply_outcomes(&window, &outcomes);
    a.refresh_forced(&window);

    });
    install_seam!(window: window.on_today_timers_section_toggled, adapter: adapter; // slint: today-timers-section-toggled
    bind mut (a, window), args (), {        let day = a.day_ctx();
    let kiosk = a.kiosk;
    let state = a.state.load_full();
    let outcomes = a.view_state.toggle_today_section(
        crate::view_state::TodaySectionKey::Timers,
        &state,
        kiosk,
        &day,
    );
    drop(state);
    a.apply_outcomes(&window, &outcomes);
    a.refresh_forced(&window);

    });
    // -- the plan-next-day surface (#622, D-3/D-6) --
    install_seam!(window: window.on_plan_box_activated, adapter: adapter; // slint: plan-box-activated
    bind mut (a, window), args (index), {        let Some(task) = a
        .tables
        .plan_rows
        .get(usize::try_from(index).unwrap_or(usize::MAX))
        .copied()
    else {
        return; // a stale index degrades to a no-op
    };
    a.begin_plan_place(&window, task, true);

    });

    install_seam!(window: window.on_plan_pool_activated, adapter: adapter; // slint: plan-pool-activated
    bind mut (a, window), args (index), {        let Some(task) = a
        .tables
        .plan_rows
        .get(
            a.tables
                .plan_box_count
                .saturating_add(usize::try_from(index).unwrap_or(usize::MAX)),
        )
        .copied()
    else {
        return; // a stale index degrades to a no-op
    };
    a.begin_plan_place(&window, task, false);

    });

    install_seam!(window: window.on_plan_box_earlier, adapter: adapter; // slint: plan-box-earlier
    bind mut (a, window), args (index), {        let Some(task) = a
        .tables
        .plan_rows
        .get(usize::try_from(index).unwrap_or(usize::MAX))
        .copied()
    else {
        return;
    };
    a.plan_target = Some(task);
    a.route(&window, ActionId::PlanBoxEarlier);

    });

    install_seam!(window: window.on_plan_box_later, adapter: adapter; // slint: plan-box-later
    bind mut (a, window), args (index), {        let Some(task) = a
        .tables
        .plan_rows
        .get(usize::try_from(index).unwrap_or(usize::MAX))
        .copied()
    else {
        return;
    };
    a.plan_target = Some(task);
    a.route(&window, ActionId::PlanBoxLater);

    });

    install_seam!(window: window.on_plan_box_remove, adapter: adapter; // slint: plan-box-remove
    bind mut (a, window), args (index), {        let Some(task) = a
        .tables
        .plan_rows
        .get(usize::try_from(index).unwrap_or(usize::MAX))
        .copied()
    else {
        return;
    };
    a.plan_target = Some(task);
    a.route(&window, ActionId::PlanRemoveBox);

    });

    install_seam!(window: window.on_plan_time_edited, adapter: adapter; // slint: plan-time-edited
    bind mut (a, _window), args (text), {        // The D9 mirror rule: the level-held buffers update per
    // keystroke; a refresh never clobbers them while the flow
    // holds them.
    if let Some(place) = a.view_state.plan_place_mut() {
        place.time_text = text.to_string();
    }

    });

    install_seam!(window: window.on_plan_effort_edited, adapter: adapter; // slint: plan-effort-edited
    bind mut (a, _window), args (text), {        if let Some(place) = a.view_state.plan_place_mut() {
        place.effort_text = text.to_string();
    }

    });

    install_seam!(window: window.on_plan_place_commit, adapter: adapter; // slint: plan-place-commit
    bind mut (a, window), args (), {        a.route(&window, ActionId::PlanCommitPlace);
    if matches!(a.view_state.flow(), crate::view_state::Flow::PlanPlace { .. }) {
        // The parse refusal kept the form: echo the typed text back
        // (the due editor's validity flavour, minus the tint).
        window.set_plan_time_text(SharedString::from(
            a.view_state
                .plan_place()
                .map_or(String::new(), |place| place.time_text.clone()),
        ));
        window.set_plan_effort_text(SharedString::from(
            a.view_state
                .plan_place()
                .map_or(String::new(), |place| place.effort_text.clone()),
        ));
    } else {
        window.set_plan_time_text(SharedString::new());
        window.set_plan_effort_text(SharedString::new());
    }

    });

    install_seam!(window: window.on_plan_place_cancel, adapter: adapter; // slint: plan-place-cancel
    bind mut (a, _window), args (), {        // The cancel's wipe is the level's drop (D-H2).
    a.view_state.close_plan_place();

    });

    // #592: the live rows' extent reports feed the height cache
    // (deduped — a no-op report costs one map insert comparison).
    // #1310/#1304 (2026-11-24): a report that CHANGES a cached
    // extent also re-derives — the today sections' clip heights bind
    // to the cache-summed content extents (`push_today`), so a
    // first-materializing row's report must land as a model update,
    // not sit for the next unrelated pass. The delegate-side
    // last-report gate bounds the loop: only a real height change
    // reports, and a re-derivation never changes row widths, so no
    // further report fires (the refresh settles in one pass).
    install_seam!(window: window.on_today_row_extent, adapter: adapter; // slint: today-row-extent
    bind mut (a, window), args (id, extent), {
        apply_row_extent(
            &mut a.models,
            &window.global::<crate::TodayClipFacts>(),
            &id,
            extent,
        );
    });

    // #1310/#1304 (2026-11-24): the section viewports' realized
    // geometry report (the `section-clip-geometry` witness binding)
    // mirrored into the `TodayClipFacts` display global — the tests'
    // #1023 root seam. Display state only; the report is
    // re-evaluated declaratively by the view, never a command, so no
    // refresh rides it (the raw handler, not `install_seam!`: the
    // callback returns the witness's length).
    {
        let seam_weak = window.as_weak();
        window.global::<crate::TodayClipFacts>().on_section_height(
            move |section: i32, extent: f32, cap: f32| {
                let Some(window) = seam_weak.upgrade() else {
                    return 0.0;
                };
                let facts = window.global::<crate::TodayClipFacts>();
                let height = extent.min(cap);
                // The witness write keys off the section key — the
                // row-extent push's twin (#2120): the `_` fallthrough
                // landed slot 4's realized height in slot 3's witness.
                // A stray index (unreachable from the view's sindex)
                // writes no witness — the stale-index law, never a
                // panic.
                if let Ok(slot) = usize::try_from(section) {
                    match crate::view_state::TodaySectionKey::CLIP_SLOT_ORDER
                        .get(slot)
                        .copied()
                    {
                        Some(TodaySectionKey::Overdue) => facts.set_h0(height),
                        Some(TodaySectionKey::Scheduled) => facts.set_h1(height),
                        Some(TodaySectionKey::DueToday) => facts.set_h2(height),
                        Some(TodaySectionKey::Upcoming) => facts.set_h3(height),
                        Some(TodaySectionKey::Done) => facts.set_h4(height),
                        // The meta sections hold no clip slot (the
                        // table never contains them); a stray index
                        // (never reachable from the view's sindex)
                        // writes no witness either.
                        Some(TodaySectionKey::Habits | TodaySectionKey::Timers) | None => {}
                    }
                }
                height
            },
        );
    }

    install_seam!(window: window.on_today_row_activated, adapter: adapter; // slint: today-row-activated
    bind mut (a, window), args (section, row), {        settle_pointer_conflict(&mut a, &window);
    if focus_today_row(&mut a, &window, section, row).is_some() {
        a.route(&window, ActionId::TaskEdit);
    }

    });
    // The done checkbox (r3 D6): the toggled command, the board
    // cards' seam verbatim (a stale index absorbed).
    install_seam!(window: window.on_today_row_done_toggled, adapter: adapter; [bare_ref] // slint: today-row-done-toggled
    bind (a), args (section, row), {        let (Ok(section), Ok(row)) = (usize::try_from(section), usize::try_from(row)) else {
        return;
    };
    if let Some(task) = a.tables.today_row(section, row) {
        send_toggled_done(&a, task);
    }

    });

    // The card play/pause control (UX-R8 chunk-5 D-6): the today
    // leg's addressing chain.
    install_seam!(window: window.on_today_row_track_toggled, adapter: adapter; // slint: today-row-track-toggled
    bind mut (a, window), args (section, row), {        let (Ok(section), Ok(row)) = (usize::try_from(section), usize::try_from(row)) else {
        return;
    };
    if let Some(task) = a.tables.today_row(section, row) {
        send_card_track_toggle(&mut a, &window, task);
    }

    });
    // The Tracked section's activation (#490, D-TS7): resolves the
    // row through the tracked-today table and opens the task — the
    // today-row-activated arm verbatim (click ≡ key, §7.1).
    install_seam!(window: window.on_today_tracked_activated, adapter: adapter; // slint: today-tracked-activated
    bind mut (a, window), args (row), {        settle_pointer_conflict(&mut a, &window);
    if focus_tracked_today_row(&mut a, &window, row).is_some() {
        a.route(&window, ActionId::TaskEdit);
    }

    });
    install_seam!(window: window.on_today_row_context_requested, adapter: adapter; // slint: today-row-context-requested
    bind mut (a, window), args (section, row, x, y), {        settle_pointer_conflict(&mut a, &window);
    if focus_today_row(&mut a, &window, section, row).is_some() {
        // The today surface carries no selection (R-1's scoping).
        a.open_task_context_menu(&window, x, y, &[ActionId::TaskDueToday], None);
    }

    });
}

/// A today row at `(section, row)`: resolves the id tables (the
/// per-section prefix sums over `today_tasks`) and applies the click's
/// focus state. Returns the addressed task, or `None` for a stale
/// index against an older tables pass.
pub(in crate::adapter) fn focus_tracked_today_row(
    adapter: &mut Adapter,
    window: &AppWindow,
    row: i32,
) -> Option<TaskId> {
    let Ok(row) = usize::try_from(row) else {
        return None;
    };
    let task = adapter.tables.tracked_today.get(row).copied()?;
    let stack = adapter.state.load().tasks.get(&task).map(|t| t.stack);
    if let Some(stack) = stack {
        adapter.view_state.activate_card(task, stack);
    } else {
        adapter.view_state.set_focused(Some(task));
    }
    adapter.finish_mutation(window);
    Some(task)
}

pub(in crate::adapter) fn focus_today_row(
    adapter: &mut Adapter,
    window: &AppWindow,
    section: i32,
    row: i32,
) -> Option<TaskId> {
    let (Ok(section), Ok(row)) = (usize::try_from(section), usize::try_from(row)) else {
        return None;
    };
    let task = adapter.tables.today_row(section, row)?;
    let stack = {
        let state = adapter.state.load();
        state.tasks.get(&task).map(|t| t.stack)?
    };
    let outcomes = adapter
        .view_state
        .activate_today_row(&adapter.state.load(), task, stack);
    adapter.apply_outcomes(window, &outcomes);
    Some(task)
}

/// The today section index → view-state key (#1699): a lookup in
/// `TodaySectionKey::CLIP_SLOT_ORDER` — the clip-slot order's single
/// home (#2120); a stray index is `None` (the stale-index law —
/// never a panic).
fn section_key(index: usize) -> Option<crate::view_state::TodaySectionKey> {
    crate::view_state::TodaySectionKey::CLIP_SLOT_ORDER
        .get(index)
        .copied()
}

/// The row-extent report's application (the seam body's extraction,
/// the unit-test seam, #2120): dedup-cache the extent, then push the
/// owning section's summed extent into its clip slot.
pub(crate) fn apply_row_extent(
    models: &mut crate::models::PushModels,
    facts: &crate::TodayClipFacts,
    id: &SharedString,
    extent: f32,
) {
    if models.today_row_extents.get(id) != Some(&extent) {
        models.today_row_extents.insert(id.clone(), extent);
        // The section's content extent updates SYNCHRONOUSLY
        // (round-6 A1, #1310/#1304): the clip height binding
        // reads the `TodayClipFacts` extents, so a one-pass lag
        // here would leave the clip smaller than its rows for a
        // pass — the virtualizer's placement math scrolls the
        // content by exactly that difference. The incremental
        // sum matches `push_today`'s wholesale re-derivation.
        if let Some(section) = models
            .today_section_row_ids
            .iter()
            .position(|ids| ids.iter().any(|row_id| row_id == id))
        {
            let sum: f32 = models.today_section_row_ids[section]
                .iter()
                .map(|row_id| models.today_row_extents.get(row_id).copied().unwrap_or(0.0))
                .sum();
            models.today_section_extents[section] = sum;
            // The slot write keys off the section key, never the raw
            // index (#2120): the four-section `_` spelling landed the
            // Done section's incremental sum in Upcoming's clip slot
            // and left `e4` at 0. The exhaustive key match breaks at
            // compile time when a sixth task section joins the table;
            // the table indexing above panics loudly on a stray index
            // instead of writing a neighbour's slot.
            match crate::view_state::TodaySectionKey::CLIP_SLOT_ORDER[section] {
                TodaySectionKey::Overdue => facts.set_e0(sum),
                TodaySectionKey::Scheduled => facts.set_e1(sum),
                TodaySectionKey::DueToday => facts.set_e2(sum),
                TodaySectionKey::Upcoming => facts.set_e3(sum),
                TodaySectionKey::Done => facts.set_e4(sum),
                // The meta sections hold no task-clip slot (the table
                // never contains them).
                TodaySectionKey::Habits | TodaySectionKey::Timers => {}
            }
        }
    }
}

#[cfg(test)]
mod today_extent_seam_tests {
    use super::*;

    use crate::mount_tests::handover;
    use crate::test_platform::on_slint_thread;

    /// The seam rig: the real adapter's null-platform mount (the
    /// `first_frame_tests` spelling) — the extracted helper drives
    /// the real adapter's models and the window's `TodayClipFacts`.
    fn rig() -> crate::UiHandle {
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        crate::mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            crate::UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform")
    }

    /// #2120: a Done-section row's first report (a cache miss — the
    /// born-done mount class) writes ITS OWN section's clip slot. The
    /// four-section spelling wrote slot 4's sum into slot 3
    /// (Upcoming) and left `e4` at 0.
    #[test]
    #[allow(clippy::float_cmp)] // the facts are f32 sums; exact reads
    fn a_done_section_report_writes_slot_4_and_leaves_slot_3() {
        on_slint_thread(|| {
            let handle = rig();
            let facts = handle.window().global::<crate::TodayClipFacts>();
            let adapter = handle.test_adapter();
            {
                let mut a = adapter.borrow_mut();
                a.models.today_section_row_ids[3] = vec![SharedString::from("upcoming-row")];
                a.models.today_section_row_ids[4] = vec![
                    SharedString::from("done-row"),
                    SharedString::from("done-row-2"),
                ];
            }
            apply_row_extent(
                &mut adapter.borrow_mut().models,
                &facts,
                &SharedString::from("done-row"),
                67.0,
            );
            assert_eq!(
                facts.get_e4(),
                67.0,
                "the Done section's report lands in its own clip slot"
            );
            assert_eq!(facts.get_e3(), 0.0, "Upcoming's slot stays empty");
            // A second Done row's report: the section sum accumulates
            // into slot 4, slot 3 untouched.
            apply_row_extent(
                &mut adapter.borrow_mut().models,
                &facts,
                &SharedString::from("done-row-2"),
                41.0,
            );
            assert_eq!(
                facts.get_e4(),
                108.0,
                "the Done slot carries the section's summed extent"
            );
            assert_eq!(facts.get_e3(), 0.0, "Upcoming's slot still empty");
        });
    }
}
