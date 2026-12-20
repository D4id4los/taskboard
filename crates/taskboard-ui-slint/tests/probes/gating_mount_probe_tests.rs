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

/// The US-84/S5 fixture: the task variant whose subject CONTENT moves
/// the rows below the effort row — reminder rules give the rule list
/// a content-driven realized height (the habit variant carries none),
/// and a multi-line description fills the section. On the swap, the
/// dying pass re-lays-out with the empty habit variant: the rule list
/// shrinks, the description section's realized y and leftover height
/// MOVE, and — without the guards — the section's last keep-alive
/// writes re-publish non-zero dying values over the watch-habit-flip
/// handler's zeros. The default fixtures carry no rules and an empty
/// description, so their dying pass leaves that geometry invariant —
/// which is why `us84_s4` cannot reach the effort/description
/// mirrors' keep-alive writes.
fn described_task_variant_model() -> TaskDetailModel {
    TaskDetailModel {
        title: "Suppe fertigkochen".into(),
        stack_title: "To Do".into(),
        due_phrase: "in 9h".into(),
        scheduled_phrase: "tomorrow".into(),
        tracked_total: "0s".into(),
        can_done: true,
        description: [
            "First the stock, then the vegetables.",
            "Simmer until the rice is done.",
            "Season with the bay leaf and the paprika.",
            "Let the pot rest off the heat.",
            "Skim the surface before serving.",
            "Warm the bowls before ladling.",
            "Chop the parsley for the finish.",
            "Taste and adjust the salt.",
        ]
        .join("\n")
        .into(),
        rules: ModelRc::new(VecModel::from(
            (0..3)
                .map(|i| RuleRowModel {
                    before: format!("in {}m", 10 + i).into(),
                    created: "in 12m".into(),
                    detail: "fires at 09:42".into(),
                    armed: false,
                    selected: false,
                })
                .collect::<std::vec::Vec<_>>(),
        )),
        ..Default::default()
    }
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

/// The 13 push-edge rect mirrors on the band-2 task instance,
/// paired with their declaration names (the names appear only in
/// assertion messages for diagnosis — never asserted).
fn task_band_rects(window: &GatingMountProbe) -> [(&'static str, f32); 13] {
    [
        ("stack-rect-x", window.get_task_stack_rect_x()),
        ("stack-rect-y", window.get_task_stack_rect_y()),
        ("stack-rect-width", window.get_task_stack_rect_width()),
        ("stack-rect-height", window.get_task_stack_rect_height()),
        ("state-rect-x", window.get_task_state_rect_x()),
        ("state-rect-y", window.get_task_state_rect_y()),
        ("state-rect-width", window.get_task_state_rect_width()),
        ("state-rect-height", window.get_task_state_rect_height()),
        ("effort-rect-x", window.get_task_effort_rect_x()),
        ("effort-rect-y", window.get_task_effort_rect_y()),
        ("effort-rect-height", window.get_task_effort_height()),
        ("description-rect-y", window.get_task_description_rect_y()),
        (
            "description-rect-height",
            window.get_task_description_height(),
        ),
    ]
}

/// US-84/S4 (#2093, #1807's rect half): the mid-flight task→habit
/// model swap on ONE live `TaskView` re-zeroes all 13 push-edge
/// rects through the watch-habit-flip handler (the dying metadata
/// row's last keep-alive re-push must not overwrite them), and the
/// flip back re-pushes non-zero through the re-mount init.
#[test]
fn us84_s4_the_midflight_model_swap_rezeros_the_push_edges_and_flip_back_re_pushes() {
    run_probe(|window| {
        // Leg 1 (the precondition): the task variant mounted — all 13
        // rects live.
        window.set_task_model(task_variant_model());
        advance_probe_clock(0);
        for (name, value) in task_band_rects(window) {
            assert!(
                value > 0.0,
                "{name} publishes a non-zero rect while the task variant is mounted (pre-swap)"
            );
        }

        // Leg 2 (the swap): the same `set_task_model` write the
        // adapter performs on a subject flip (band 2 binds only
        // `task:`) — all 13 re-zero.
        window.set_task_model(habit_variant_models().0);
        advance_probe_clock(0);
        for (name, value) in task_band_rects(window) {
            assert_eq!(
                value, 0.0,
                "{name} re-zeroed through the watch-habit-flip handler after the mid-flight task-to-habit swap"
            );
        }

        // Leg 3 (the flip back): the re-mounted row's init re-pushes.
        window.set_task_model(task_variant_model());
        advance_probe_clock(0);
        for (name, value) in task_band_rects(window) {
            assert!(
                value > 0.0,
                "{name} re-publishes non-zero after the flip back re-mounts the metadata row"
            );
        }
    });
}

/// US-84/S5 (#2101, the #2093 guard's content leg): the same law as
/// `us84_s4` under a subject whose CONTENT changes the dying rows'
/// realized geometry. The described task variant's description
/// section has a wrap-driven preferred height; the habit variant's
/// description is empty, so the dying pass's re-layout changes the
/// section's height and — without the guard — the section's last
/// keep-alive write re-publishes a non-zero dying value over the
/// watch-habit-flip handler's zero. A sibling of `us84_s4`, not an
/// extension: the two tests pin the same swap-reset law against two
/// different fixture geometries (the default fixtures leave the
/// effort/description geometry invariant, so `us84_s4` cannot fire
/// this mechanism).
#[test]
fn us84_s5_the_content_varying_midflight_swap_rezeros_all_thirteen_push_edge_rects() {
    run_probe(|window| {
        // Leg 1 (the precondition): the described task variant
        // mounted — all 13 rects live.
        window.set_task_model(described_task_variant_model());
        advance_probe_clock(0);
        for (name, value) in task_band_rects(window) {
            assert!(
                value > 0.0,
                "{name} publishes a non-zero rect while the described task variant is mounted (pre-swap)"
            );
        }

        // Leg 2 (the swap): the habit variant's empty description
        // moves the dying description section's realized height — all
        // 13 must still re-zero.
        window.set_task_model(habit_variant_models().0);
        advance_probe_clock(0);
        for (name, value) in task_band_rects(window) {
            assert_eq!(
                value, 0.0,
                "{name} re-zeroed through the watch-habit-flip handler after the content-varying mid-flight task-to-habit swap"
            );
        }

        // Leg 3 (the flip back): the re-mounted described row's init
        // re-pushes the content-sized geometry.
        window.set_task_model(described_task_variant_model());
        advance_probe_clock(0);
        for (name, value) in task_band_rects(window) {
            assert!(
                value > 0.0,
                "{name} re-publishes non-zero after the flip back re-mounts the described rows"
            );
        }
    });
}
