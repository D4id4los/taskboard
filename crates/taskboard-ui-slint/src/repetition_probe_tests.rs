// SPDX-License-Identifier: AGPL-3.0-only

//! The stage-1 repetition probe (r2 interaction plan §2.7 test 1),
//! checked in: pins the pinned Slint's `for`-repeater semantics —
//! the mechanism D9's row-diff push relies on (in-place
//! `set_row_data` re-instantiates nothing; a fresh `ModelRc` resets
//! the repetition). The canary for future Slint bumps: a failure here
//! invalidates D9's no-op-path assumption and must be triaged before
//! any transport change is trusted.

use crate::test_platform::{self, on_slint_thread};
use i_slint_core::graphics::Rgb8Pixel;
use slint::{ComponentHandle as _, Model as _, ModelRc, SharedString, VecModel};
use std::rc::Rc;

slint::slint! {
    export global ProbeCounter {
        in-out property <int> count: 0;
        in-out property <int> cond: 0;
    }
    component ProbeRow inherits Text {
        init => {
            ProbeCounter.count += 1;
        }
    }
    component ProbeCondRow inherits Text {
        init => {
            ProbeCounter.cond += 1;
        }
    }

    export struct ProbeGroup {
        rows: [string],
    }
    export struct ProbeColumn {
        open: bool,
        cards: [string],
    }
    export struct ProbeBoard {
        columns: [ProbeColumn],
    }
    export struct ProbeScalarBoard {
        selected: int,
        columns: [ProbeColumn],
    }
    export component ProbeWindow inherits Window {
        width: 200px;
        height: 200px;
        in property <[string]> rows;
        // The struct-property shape (the per-refresh `set_board_model`
        // push): a plain struct re-assigned wholesale, its model
        // field carried by handle.
        in property <ProbeGroup> group;
        // The nested shape (the column → cards pair): an outer
        // model of structs, each carrying an inner model.
        in property <[ProbeGroup]> groups;
        in property <[ProbeColumn]> columns;
        // The real push's wiring: a struct property whose model
        // field rebinds through an intermediate property.
        in property <ProbeBoard> board;
        in property <[ProbeColumn]> mirror: root.board.columns;
        // The #1751 canary wiring: a struct holding BOTH a scalar
        // field and a persistent model handle (the exact BoardModel /
        // BoardBarModel / TaskDetailModel / PlanModel / TodayModel
        // shape).
        in property <ProbeScalarBoard> scalar-board;
        scalar-board-repeater := VerticalLayout {
            for c in root.scalar-board.columns: VerticalLayout {
                if (c.open): ProbeCondRow {
                    text: "scalar-cond";
                }
            }
        }
        board-mirror := VerticalLayout {
            for c in mirror: VerticalLayout {
                if (c.open): ProbeRow {
                    text: "wired";
                }
            }
        }
        // The second hop: a repeater bound through an
        // intermediate property, like BoardLayout.stacks.
        wired := VerticalLayout {
            for c in root.mirror: VerticalLayout {
                if (c.open): ProbeRow {
                    text: "wired2";
                }
            }
        }
        VerticalLayout {
            for row in rows: ProbeRow {
                text: row;
            }
            for inner in group.rows: ProbeRow {
                text: inner;
            }
            for g in groups: VerticalLayout {
                for inner in g.rows: ProbeRow {
                    text: inner;
                }
            }
            for c in columns: VerticalLayout {
                HorizontalLayout {
                    for card in c.cards: ProbeRow {
                        text: card;
                    }
                }
                if (c.open): ProbeCondRow {
                    text: "cond";
                }
            }
        }
    }
}

fn mounted() -> ProbeWindow {
    let window = ProbeWindow::new().expect("the probe window instantiates");
    window
        .window()
        .set_size(slint::WindowSize::Physical(slint::PhysicalSize::new(
            200, 200,
        )));
    window
}

/// Forces a layout pass (the repeaters update during layout) and
/// returns how many row instances were instantiated since the
/// last `reset`.
fn settle_with_parts(window: &ProbeWindow) -> (i32, i32) {
    let adapter = test_platform::window_adapter().expect("the probe owns the last window");
    let mut buffer = vec![Rgb8Pixel::default(); 200 * 200];
    let _ = adapter.render_into(&mut buffer, 200);
    let g = window.global::<ProbeCounter>();
    (g.get_count(), g.get_cond())
}

fn settle(window: &ProbeWindow) -> i32 {
    let adapter = test_platform::window_adapter().expect("the probe owns the last window");
    let mut buffer = vec![Rgb8Pixel::default(); 200 * 200];
    let _ = adapter.render_into(&mut buffer, 200);
    window.global::<ProbeCounter>().get_count()
}

fn reset(window: &ProbeWindow) {
    window.global::<ProbeCounter>().set_count(0);
}

fn strings(values: &[&str]) -> Vec<SharedString> {
    values.iter().map(|v| SharedString::from(*v)).collect()
}

/// A conditional inside a repeated row mounts when the row's
/// scalar flips via `set_row_data` (the D9 create-row mechanism).
#[test]
fn a_conditional_inside_a_repeated_row_mounts_on_an_in_place_flip() {
    on_slint_thread(|| {
        let window = mounted();
        let columns = Rc::new(VecModel::from(vec![
            ProbeColumn {
                open: false,
                cards: ModelRc::new(VecModel::from(strings(&["c0"]))),
            },
            ProbeColumn {
                open: false,
                cards: ModelRc::new(VecModel::from(strings(&["c1"]))),
            },
        ]));
        window.set_columns(ModelRc::from(columns.clone()));
        assert_eq!(settle(&window), 2, "the cards mount; nothing conditional");
        // Keep the same inner cards handle, exactly as the D9 push
        // does for an unchanged column.
        let same_cards = columns.row_data(1).expect("row").cards;
        columns.set_row_data(
            1,
            ProbeColumn {
                open: true,
                cards: same_cards,
            },
        );
        let (_, cond) = settle_with_parts(&window);
        assert_eq!(cond, 1, "the flipped row's conditional mounts");
    });
}

/// The real push's wiring: struct re-assignment (equal handles)
/// around a `set_row_data` flip must not swallow the row update.
#[test]
fn a_struct_reassignment_around_an_in_place_flip_keeps_the_mount() {
    on_slint_thread(|| {
        let window = mounted();
        let columns = Rc::new(VecModel::from(vec![
            ProbeColumn {
                open: false,
                cards: ModelRc::default(),
            },
            ProbeColumn {
                open: false,
                cards: ModelRc::default(),
            },
        ]));
        window.set_board(ProbeBoard {
            columns: ModelRc::from(columns.clone()),
        });
        assert_eq!(settle(&window), 0, "nothing conditional mounts");
        columns.set_row_data(
            1,
            ProbeColumn {
                open: true,
                cards: ModelRc::default(),
            },
        );
        window.set_board(ProbeBoard {
            columns: ModelRc::from(columns.clone()),
        });
        assert_eq!(settle(&window), 2, "the flip mounts through both hops");
    });
}

/// The F-3 table (plan §1, probe results 1–8): mount-once,
/// in-place row updates and same-handle re-assignments churn
/// nothing, a fresh `ModelRc` resets everything, `insert` adds
/// exactly one, and the handle/struct equality is identity-based.
#[test]
fn the_repetition_semantics_table_holds_on_the_pinned_slint() {
    on_slint_thread(|| {
        let window = mounted();
        let rows = Rc::new(VecModel::from(strings(&["a", "b", "c"])));
        window.set_rows(ModelRc::from(rows.clone()));

        // 1. The initial mount instantiates each row exactly once,
        //    and an unchanged re-render adds nothing.
        assert_eq!(settle(&window), 3, "initial mount: one instance per row");
        reset(&window);
        assert_eq!(settle(&window), 0, "an unchanged re-render adds nothing");

        // 2. set_row_data — equal or changed — updates in place,
        //    re-instantiating nothing.
        rows.set_row_data(0, SharedString::from("a"));
        assert_eq!(settle(&window), 0, "an equal set_row_data is a no-op");
        rows.set_row_data(0, SharedString::from("a2"));
        assert_eq!(
            settle(&window),
            0,
            "a changed set_row_data updates in place"
        );

        // 3. insert adds exactly one instance; remove adds none.
        rows.insert(1, SharedString::from("x"));
        assert_eq!(settle(&window), 1, "insert adds exactly one instance");
        reset(&window);
        let _removed = rows.remove(1);
        assert_eq!(settle(&window), 0, "remove re-instantiates nothing");

        // 4. A different ModelRc — even with byte-equal content —
        //    resets the repetition: every row re-instantiates.
        window.set_rows(ModelRc::new(VecModel::from(strings(&["a2", "b", "c"]))));
        assert_eq!(settle(&window), 3, "a fresh ModelRc resets the repetition");

        // 5. Re-assigning the current handle is a no-op (capture
        //    the installed handle — phase 4 replaced it).
        let installed = window.get_rows();
        reset(&window);
        window.set_rows(installed.clone());
        assert_eq!(settle(&window), 0, "the same handle re-assigns for free");

        // 8. ModelRc's PartialEq is handle identity; the generated
        //    struct's is value equality over its fields (handles
        //    included).
        let same = installed;
        let other: ModelRc<SharedString> = ModelRc::new(VecModel::from(strings(&["a2", "b", "c"])));
        assert_eq!(
            same,
            window.get_rows(),
            "the installed handle reads back equal"
        );
        assert_ne!(same, other, "distinct handles compare unequal");
    });
}

/// F-3.6/7 — a struct property re-assigned wholesale with the same
/// inner model handle churns nothing, an inner `set_row_data`
/// reaches the inner repeater with zero churn and no outer write,
/// and an outer row update over a persistent outer model that
/// keeps the inner handle churns nothing inner.
#[test]
fn struct_reassignment_with_persistent_handles_and_inner_updates_churn_nothing() {
    on_slint_thread(|| {
        let window = mounted();
        let inner = Rc::new(VecModel::from(strings(&["x", "y"])));
        window.set_group(ProbeGroup {
            rows: ModelRc::from(inner.clone()),
        });
        assert_eq!(settle(&window), 2, "the inner rows mount once");
        reset(&window);

        // 6. A fresh struct value carrying the same inner handle:
        //    zero re-instantiation.
        window.set_group(ProbeGroup {
            rows: ModelRc::from(inner.clone()),
        });
        assert_eq!(
            settle(&window),
            0,
            "same-handle struct re-assignment is a no-op"
        );

        // 7a. An inner set_row_data reaches the inner repeater in
        //     place, with no outer write.
        inner.set_row_data(0, SharedString::from("x2"));
        assert_eq!(settle(&window), 0, "the inner update is in place");
    });
}

/// F-3.7 (nested models) — an outer `set_row_data` (equal or
/// changed scalars) that keeps the same inner handle
/// re-instantiates nothing inner.
#[test]
fn an_outer_row_update_keeping_the_inner_handle_churns_nothing_inner() {
    on_slint_thread(|| {
        let window = mounted();
        let inner = Rc::new(VecModel::from(strings(&["x", "y"])));
        let outer: Rc<VecModel<ProbeGroup>> = Rc::new(VecModel::from(vec![ProbeGroup {
            rows: ModelRc::from(inner.clone()),
        }]));
        window.set_groups(ModelRc::from(outer.clone()));
        assert_eq!(settle(&window), 2, "the inner rows mount once");
        reset(&window);

        outer.set_row_data(
            0,
            ProbeGroup {
                rows: ModelRc::from(inner.clone()),
            },
        );
        assert_eq!(
            settle(&window),
            0,
            "the outer row update churns nothing inner"
        );

        // The struct's PartialEq compares its fields (handles by
        // identity).
        let g = ProbeGroup {
            rows: ModelRc::from(inner.clone()),
        };
        assert_eq!(g, g.clone(), "structs with identical handles compare equal");
        assert_ne!(
            g,
            ProbeGroup {
                rows: ModelRc::new(VecModel::from(strings(&["x", "y"]))),
            },
            "a fresh inner handle makes the struct unequal"
        );
    });
}

/// Self-firing upstream canary (#1751, Slint 1.18.1): pins the
/// `RepeaterTracker::row_changed` bug in `i-slint-core-1.18.1` where
/// dirtying an enclosing struct's scalar field (same `ModelRc` handle)
/// followed by an in-place `set_row_data` before the next frame's
/// `ensure_updated` drops the row update (`c.0 = Dirty` without
/// `is_dirty.set(true)`, and `old_model == m` skips `is_dirty.set(true)`
/// on `ensure_updated`).
///
/// When Slint is upgraded past 1.18.1 to a release that fixes this
/// upstream bug, this test fails with `1 != 0` as an automatic signal to
/// re-verify #1751 and flip the canary to assert the fixed behavior.
#[test]
fn currently_pins_slint_1_18_1_repeater_drops_row_changed_after_dirty_struct_scalar() {
    on_slint_thread(|| {
        let window = mounted();
        let columns = Rc::new(VecModel::from(vec![
            ProbeColumn {
                open: false,
                cards: ModelRc::default(),
            },
            ProbeColumn {
                open: false,
                cards: ModelRc::default(),
            },
        ]));
        window.set_scalar_board(ProbeScalarBoard {
            selected: 0,
            columns: ModelRc::from(columns.clone()),
        });
        let (_, cond) = settle_with_parts(&window);
        assert_eq!(cond, 0, "initial mount has no open conditional");

        // Pass 1: dirty the outer struct scalar while keeping the same
        // persistent `ModelRc` handle.
        window.set_scalar_board(ProbeScalarBoard {
            selected: 1,
            columns: ModelRc::from(columns.clone()),
        });
        // Pass 2 (same frame, before `ensure_updated`): mutate row 1
        // in-place via `set_row_data`.
        columns.set_row_data(
            1,
            ProbeColumn {
                open: true,
                cards: ModelRc::default(),
            },
        );
        let (_, cond) = settle_with_parts(&window);
        assert_eq!(
            cond, 0,
            "Slint 1.18.1 drops row_changed after a dirty struct scalar; \
             if this fails with 1 != 0 after a Slint upgrade, re-verify #1751"
        );
    });
}
