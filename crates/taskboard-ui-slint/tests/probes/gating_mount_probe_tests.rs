// SPDX-License-Identifier: AGPL-3.0-only

//! The gating-mount probe suite (#1464, the §5 `visible:`→`if` law's
//! structural tier): per surface, the converted gates must UNMOUNT
//! (an `if` gate removes the element; the old `visible: false` kept
//! the layout slot). Typed mount/geometry assertions only — element
//! id lookups, realized heights, out-property reads; no text oracles,
//! no pixel oracles, no sleeps.

use crate::support;

use slint::{ModelRc, VecModel};

use support::driver::{DriverOptions, advance_probe_clock, find_all_by_id_on};

include!(concat!(env!("OUT_DIR"), "/gating_mount_probe.rs"));

fn run_probe(job: impl FnOnce(&GatingMountProbe) + Send + 'static) {
    support::driver::run(
        DriverOptions {
            headless_renderer: false,
        },
        move |_driver| {
            let window = GatingMountProbe::new().expect("the probe window instantiates");
            window.show().expect("show on the testing platform");
            advance_probe_clock(0);
            job(&window);
        },
    );
}

/// The today model with one populated section (a header, no rows —
/// the count drives the gate, not the rows) and one empty section.
fn today_model_with_empty_section() -> TodayModel {
    let sections = vec![
        TodaySectionModel {
            label: "Overdue".into(),
            count: 1,
            rows: ModelRc::new(VecModel::from(std::vec::Vec::new())),
            collapsed: false,
            section_key: 0,
        },
        TodaySectionModel {
            label: "Done".into(),
            count: 0,
            rows: ModelRc::new(VecModel::from(std::vec::Vec::new())),
            collapsed: false,
            section_key: 4,
        },
    ];
    TodayModel {
        sections: ModelRc::new(VecModel::from(sections)),
        empty: false,
        tracked_today: ModelRc::new(VecModel::from(std::vec::Vec::new())),
        tracked_day_total: "".into(),
    }
}

/// The palette's rows-present, no-overflow model (neither caption
/// gate holds).
fn palette_rows() -> ModelRc<PaletteRowModel> {
    let rows = vec![PaletteRowModel {
        text: "task-0".into(),
        meta: "board › stack".into(),
        emphasis: false,
        history: false,
        tombstone: false,
    }];
    ModelRc::new(VecModel::from(rows))
}

/// The today model with one collapsed populated section and one
/// expanded populated section (both keep headers; only the expanded
/// body mounts — the #1699 mount-law probe).
fn today_model_with_collapsed_section() -> TodayModel {
    let sections = vec![
        TodaySectionModel {
            label: "Overdue".into(),
            count: 2,
            rows: ModelRc::new(VecModel::from(std::vec::Vec::new())),
            collapsed: true,
            section_key: 0,
        },
        TodaySectionModel {
            label: "Scheduled".into(),
            count: 1,
            rows: ModelRc::new(VecModel::from(std::vec::Vec::new())),
            collapsed: false,
            section_key: 1,
        },
    ];
    TodayModel {
        sections: ModelRc::new(VecModel::from(sections)),
        empty: false,
        tracked_today: ModelRc::new(VecModel::from(std::vec::Vec::new())),
        tracked_day_total: "".into(),
    }
}

/// (i) today: the empty section contributes zero height — its header
/// is UNMOUNTED (exactly one header resolves: the populated
/// section's) and the empty delegate's realized height is zero while
/// the populated one renders.
#[test]
fn the_empty_today_section_mounts_no_header_and_zero_height() {
    run_probe(|window| {
        window.set_today(today_model_with_empty_section());
        advance_probe_clock(0);
        let headers = find_all_by_id_on(window, "TodaySectionBlock::section-header");
        assert_eq!(
            headers.len(),
            1,
            "the populated section mounts exactly one header; the empty one mounts none"
        );
        let blocks = find_all_by_id_on(window, "TodayView::section-block");
        assert_eq!(blocks.len(), 2, "both section delegates mount");
        let mut zero = 0;
        let mut live = 0;
        for block in &blocks {
            if block.size().height == 0.0 {
                zero += 1;
            } else {
                live += 1;
            }
        }
        assert_eq!(zero, 1, "the empty section collapses to zero height");
        assert_eq!(live, 1, "the populated section renders");
    });
}

/// (i-collapsed, #1699): a collapsed populated section keeps its
/// header (the count badge stays) while its body `if`-unmounts — the
/// row viewport resolves only for the expanded sibling (the §5 mount
/// law: zero height, zero gap, no hidden-kept-clip).
#[test]
fn the_collapsed_today_section_keeps_the_header_and_unmounts_the_body() {
    run_probe(|window| {
        window.set_today(today_model_with_collapsed_section());
        advance_probe_clock(0);
        let headers = find_all_by_id_on(window, "TodaySectionBlock::section-header");
        assert_eq!(
            headers.len(),
            2,
            "both sections mount their headers — collapsed keeps the count badge"
        );
        let clips = find_all_by_id_on(window, "TodaySectionBlock::row-viewport-clip");
        assert_eq!(
            clips.len(),
            1,
            "only the expanded section's body mounts; the collapsed one unmounts"
        );
    });
}

/// (iv) palette: with rows present and no overflow, neither caption
/// resolves (both gates unmount).
#[test]
fn the_palette_captures_neither_caption_when_unneeded() {
    run_probe(|window| {
        window.set_palette_rows(palette_rows());
        window.set_palette_overflow(0);
        advance_probe_clock(0);
        for id in [
            "SearchPalette::overflow-caption",
            "SearchPalette::empty-state-caption",
        ] {
            let elements = find_all_by_id_on(window, id);
            assert!(
                elements.is_empty(),
                "{id} must stay unmounted with rows present and no overflow"
            );
        }
    });
}

/// The US-84/S1 fixtures: the task variant (`is_habit: false`) and
/// the habit variant (`is_habit: true`) over the same probe window.
fn task_variant_model() -> TaskDetailModel {
    TaskDetailModel {
        title: "Suppe fertigkochen".into(),
        stack_title: "To Do".into(),
        due_phrase: "in 9h".into(),
        scheduled_phrase: "tomorrow".into(),
        tracked_total: "0s".into(),
        can_done: true,
        ..Default::default()
    }
}

fn habit_variant_models() -> (TaskDetailModel, HabitDetailModel) {
    let task = TaskDetailModel {
        is_habit: true,
        ..Default::default()
    };
    let habit = HabitDetailModel {
        title: "Stretch".into(),
        nudge_preview: NudgePreviewModel {
            visible: false,
            ..Default::default()
        },
        ..Default::default()
    };
    (task, habit)
}

/// US-84/S1 (ruling 45b, the §5 mount law's task-view half): the
/// habit variant mounts NONE of the seven task-only rows (exactly one
/// instance resolves across the two bands — the task variant's), the
/// hidden nudge preview unmounts (zero instances; one after the flip),
/// and the push-edge geometry mirrors stay live on the task variant
/// while reading zero on the habit variant.
#[test]
fn us84_s1_habit_variant_unmounts_all_seven_task_rows_and_hidden_nudge_preview() {
    run_probe(|window| {
        window.set_task_model(task_variant_model());
        let (habit_task, habit_model) = habit_variant_models();
        window.set_habit_task_model(habit_task);
        window.set_habit_model(habit_model);
        advance_probe_clock(0);

        for id in [
            "TaskView::task-header-row",
            "TaskView::metadata-row",
            "TaskView::priority-row",
            "TaskView::effort-row",
            "TaskView::tracked-row",
            "TaskView::rule-list",
            "TaskView::description-section",
        ] {
            let elements = find_all_by_id_on(window, id);
            assert_eq!(
                elements.len(),
                1,
                "{id} must mount exactly once (the task variant); the habit variant unmounts it"
            );
        }
        assert!(
            find_all_by_id_on(window, "TaskView::nudge-preview").is_empty(),
            "the hidden nudge preview must stay unmounted"
        );

        assert!(
            window.get_task_effort_height() > 0.0,
            "the task variant's effort row publishes non-zero height"
        );
        assert!(
            window.get_task_description_height() > 0.0,
            "the task variant's description section publishes non-zero height"
        );
        assert_eq!(
            window.get_habit_effort_height(),
            0.0,
            "the habit variant's unmounted effort row reads zero"
        );
        assert_eq!(
            window.get_habit_description_height(),
            0.0,
            "the habit variant's unmounted description section reads zero"
        );

        // The flip: a visible nudge preview mounts exactly one.
        let mut habit = window.get_habit_model();
        habit.nudge_preview.visible = true;
        window.set_habit_model(habit);
        advance_probe_clock(0);
        assert_eq!(
            find_all_by_id_on(window, "TaskView::nudge-preview").len(),
            1,
            "the visible nudge preview mounts exactly once"
        );
    });
}
