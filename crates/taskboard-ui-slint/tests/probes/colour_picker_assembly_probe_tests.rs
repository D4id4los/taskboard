// SPDX-License-Identifier: AGPL-3.0-only

//! The colour-picker-assembly probe suite (labels-palette dispatch
//! chunk 1): the real `ColourPickerAssembly` mounted at the 360 px
//! dialog's inner width (344 px at base-scale 1.0), driven through
//! pointer and key events. The matrix pins the widget's contract:
//!
//! - the flat `col·3 + row` click matrix over the real
//!   `presentation::derived_swatches()` model (the ladder-major index
//!   contract `us29_s1` pins at the overlay layer);
//! - the 32 px / 4 px grid lattice and the pair's full-width band
//!   geometry (SV 64 px above the 24 px hue bar);
//! - the roving-cursor keyboard grammar (one tab stop: init to
//!   `swatch-selected` on focus, arrows move clamped, Home/End jump,
//!   Enter/Space activate the identical seam);
//! - the 24 px compression floor under narrow mounts;
//! - the `mode` unmount law (grid-only / free-only remove the other
//!   half's gestures and tab stops).
//!
//! Deterministic: every dispatch lands inside one platform turn, the
//! mock clock advances explicitly, assertions are typed outcomes
//! (dispatch counts, indices, projection values) — never text.

use crate::support;

use support::driver::{DriverOptions, advance_probe_clock};

use slint::Color;
use slint::ComponentHandle as _;
use slint::{ModelRc, VecModel};

use taskboard_ui_slint::presentation;

include!(concat!(env!("OUT_DIR"), "/colour_picker_assembly_probe.rs"));

fn run_probe(job: impl FnOnce(&ColourPickerAssemblyProbe) + Send + 'static) {
    support::driver::run(
        DriverOptions {
            headless_renderer: false,
        },
        move |_driver| {
            let window = ColourPickerAssemblyProbe::new().expect("the probe window instantiates");
            window.show().expect("show on the testing platform");
            job(&window);
        },
    );
}

/// The REAL 27-row palette model (`presentation::derived_swatches()`,
/// ladder-major): the same model the labels overlay pushes today, so
/// the mapping pins run against production data, not a fixture.
fn derived_palette() -> ModelRc<Color> {
    let colours: Vec<Color> = presentation::derived_swatches()
        .into_iter()
        .map(|hex| {
            let body = u32::from_str_radix(&hex, 16).expect("a minted 6-hex body");
            // The byte-splitting shifts are exact (a minted 6-hex
            // body fits three bytes); the truncation allows are the
            // palette.rs precedent.
            #[allow(clippy::cast_possible_truncation)]
            let r = (body >> 16) as u8;
            #[allow(clippy::cast_possible_truncation)]
            let g = (body >> 8) as u8;
            #[allow(clippy::cast_possible_truncation)]
            let b = body as u8;
            Color::from_rgb_u8(r, g, b)
        })
        .collect();
    assert_eq!(colours.len(), 27, "the palette is 9 bases × 3 tones");
    ModelRc::new(VecModel::from(colours))
}

fn key(window: &ColourPickerAssemblyProbe, text: &str, pressed: bool) {
    let event = if pressed {
        slint::platform::WindowEvent::KeyPressed { text: text.into() }
    } else {
        slint::platform::WindowEvent::KeyReleased { text: text.into() }
    };
    window.window().dispatch_event(event);
}

fn press(window: &ColourPickerAssemblyProbe, text: &str) {
    key(window, text, true);
    key(window, text, false);
}

fn click(window: &ColourPickerAssemblyProbe, x: f32, y: f32) {
    let position = slint::LogicalPosition::new(x, y);
    let button = i_slint_core::items::PointerEventButton::Left;
    for event in [
        slint::platform::WindowEvent::PointerMoved { position },
        slint::platform::WindowEvent::PointerPressed { position, button },
        slint::platform::WindowEvent::PointerReleased { position, button },
    ] {
        window.window().dispatch_event(event);
    }
    advance_probe_clock(0);
}

/// Tabs to the grid's tab stop (the probe window's third stop with
/// both halves mounted: SV area, hue bar, grid).
fn tab_to_grid(window: &ColourPickerAssemblyProbe) {
    for _ in 0..3 {
        press(window, "\t");
    }
}

/// The entry row's height above the picker pair at base-scale 1.0:
/// the row is the field's natural height (its 17 px caption line +
/// 2 · space-2 = 33 px — it overtops the 32 px preview echo) plus
/// the 8 px section spacing.
const ENTRY_ROW: f32 = 41.0;
/// The grid's top edge at the full-width mount: entry row 41 + pair
/// 64 + spacing 8 + bar 24 + spacing 8.
const GRID_TOP: f32 = 145.0;

/// Cell (col, row)'s click centre at the full 32 px / 4 px lattice.
fn cell_centre(col: f32, row: f32) -> (f32, f32) {
    (col * 36.0 + 16.0, GRID_TOP + row * 36.0 + 16.0)
}

/// T1 — the mapping pin: every cell dispatches its exact flat
/// `col·3 + row` index (the ladder-major contract; clicking the
/// second base's darker tone lands on 3, not 1 — a row-major
/// transpose would re-seed wrong tones).
#[test]
fn the_click_matrix_maps_every_cell_to_its_ladder_major_flat_index() {
    run_probe(|window| {
        window.global::<AssemblyProbe>().set_swatch_selected(-1);
        window
            .global::<AssemblyProbe>()
            .set_swatches(derived_palette());
        for flat in 0..27 {
            // The lattice indices are 0..9 — far inside f32's exact
            // integer range (the house cast_precision_loss allows).
            #[allow(clippy::cast_precision_loss)]
            let (col, row) = ((flat / 3) as f32, (flat % 3) as f32);
            let (x, y) = cell_centre(col, row);
            click(window, x, y);
            assert_eq!(
                window.global::<AssemblyProbe>().get_last_clicked(),
                flat,
                "cell ({col},{row}) dispatches flat index {flat} (col·3+row)"
            );
        }
        assert_eq!(
            window.global::<AssemblyProbe>().get_clicks(),
            27,
            "each of the 27 cells dispatches exactly once"
        );
    });
}

/// T2 — the geometry pin: at the full-width mount the 32 px / 4 px
/// lattice holds (T1's matrix only passes on it) and the grid's
/// realized width equals the mount's inner width.
#[test]
fn the_grid_geometry_is_the_full_width_mount() {
    run_probe(|window| {
        window
            .global::<AssemblyProbe>()
            .set_swatches(derived_palette());
        // The full 32 px / 4 px lattice answers across the whole
        // mount: the first and last cells' exact centres dispatch.
        for (col, row, flat) in [(0.0, 0.0, 0), (8.0, 2.0, 26)] {
            let (x, y) = cell_centre(col, row);
            click(window, x, y);
            assert_eq!(
                window.global::<AssemblyProbe>().get_last_clicked(),
                flat,
                "the lattice cell ({col},{row}) answers at its 32 px centre"
            );
        }
    });
}

/// T3 — the keyboard pin: the grid is ONE tab stop whose roving
/// cursor initialises to `swatch-selected` on focus, moves clamped
/// with the arrows, jumps with Home/End, and Enter/Space activate the
/// identical `swatch-clicked` seam a pointer click rides.
#[test]
fn the_roving_cursor_initialises_moves_and_activates() {
    run_probe(|window| {
        window
            .global::<AssemblyProbe>()
            .set_swatches(derived_palette());
        // The armed tone: base 1's middle tone (flat 4).
        window.global::<AssemblyProbe>().set_swatch_selected(4);

        tab_to_grid(window);
        advance_probe_clock(0);
        assert_eq!(
            window.get_cursor(),
            4,
            "focus lands on the armed tone (recognition over recall)"
        );

        // ↓ → 5 (base 1, light); ↑↑ clamps at the ladder's top (3).
        press(window, "\u{F701}");
        assert_eq!(window.get_cursor(), 5);
        press(window, "\u{F700}");
        press(window, "\u{F700}");
        assert_eq!(window.get_cursor(), 3, "the row clamp holds at tone 0");

        // → → 6 (base 2); ←←←←← clamps at base 0 — the flat index
        // strides by 3 per column, and the column floor holds.
        press(window, "\u{F703}");
        assert_eq!(window.get_cursor(), 6);
        for _ in 0..5 {
            press(window, "\u{F702}");
        }
        assert_eq!(window.get_cursor(), 0, "the column clamp holds at base 0");

        // → from base 0's dark tone is 3, ← back to 0.
        press(window, "\u{F703}");
        assert_eq!(window.get_cursor(), 3);
        press(window, "\u{F702}");
        assert_eq!(window.get_cursor(), 0);

        // Home/End jump the cursor's row to the first/last column.
        press(window, "\u{F729}");
        assert_eq!(window.get_cursor(), 0, "Home jumps to the first column");
        press(window, "\u{F703}"); // → base 1 (3)
        press(window, "\u{F701}"); // ↓ base tone (4)
        press(window, "\u{F72B}");
        assert_eq!(window.get_cursor(), 25, "End jumps to the last column");

        // Enter activates the identical seam.
        press(window, "\n");
        assert_eq!(window.global::<AssemblyProbe>().get_last_clicked(), 25);
        assert_eq!(window.global::<AssemblyProbe>().get_clicks(), 1);
        // Space activates it too.
        press(window, " ");
        assert_eq!(window.global::<AssemblyProbe>().get_last_clicked(), 25);
        assert_eq!(window.global::<AssemblyProbe>().get_clicks(), 2);
    });
}

/// T4 — the picker pair's geometry: the SV band spans the mount's
/// full width above the 24 px hue bar; each surface re-emits its own
/// projection seam with the pointer-mapped values.
#[test]
fn the_picker_pair_spans_the_full_width_with_the_bar_below() {
    run_probe(|window| {
        // The SV band (y 41–105, under the entry row): its right
        // extreme reads saturation ≈ 1 — the surface reaches the
        // mount's full width (the ≥ 2/3 law at the 344 px mount,
        // report §3.2).
        click(window, 343.0, ENTRY_ROW + 32.0);
        assert_eq!(window.global::<AssemblyProbe>().get_sv_picks(), 1);
        assert!(
            (window.global::<AssemblyProbe>().get_last_sat() - 343.0 / 344.0).abs() < 0.01,
            "the SV surface spans the mount width (sat maps the pointer x)"
        );
        assert!(
            (window.global::<AssemblyProbe>().get_last_val() - 0.5).abs() < 0.01,
            "the SV surface spans the 64 px band height (val maps the pointer y)"
        );

        // The hue bar (y 113–137, BELOW the SV band — ruling 1): its
        // centre reads 180° — a click at y 125 only reaches it when
        // the band sits under the square.
        click(window, 172.0, ENTRY_ROW + 84.0);
        assert_eq!(window.global::<AssemblyProbe>().get_hue_picks(), 1);
        assert!(
            (window.global::<AssemblyProbe>().get_last_hue() - 180.0).abs() < 0.5,
            "the bar maps the pointer x onto the hue ramp"
        );

        // The SV band keeps its own seam apart from the bar's.
        click(window, 86.0, ENTRY_ROW + 16.0);
        assert_eq!(window.global::<AssemblyProbe>().get_sv_picks(), 2);
        assert!(
            (window.global::<AssemblyProbe>().get_last_sat() - 0.25).abs() < 0.01,
            "saturation maps across the full width"
        );
        assert!(
            (window.global::<AssemblyProbe>().get_last_val() - 0.75).abs() < 0.01,
            "value runs white → black down the band"
        );
    });
}

/// T5 — the compression floor (§2.5): a narrower mount compresses the
/// cells (grid fits the container) and the cells never go below the
/// 24 px AA floor — at a 200 px mount the grid refuses to shrink
/// below its 248 px floor content and the last cell still receives
/// its click at the 24 px lattice.
#[test]
fn cells_compress_to_the_24px_floor_and_never_below() {
    run_probe(|window| {
        window
            .global::<AssemblyProbe>()
            .set_swatches(derived_palette());

        // The narrow-but-reachable regime (264 px inner width): the
        // grid compresses to fit the mount, nothing overflows.
        window.global::<AssemblyProbe>().set_mount_width(264.0);
        advance_probe_clock(0);
        // Cell width (264 − 8·4) / 9 ≈ 25.78 px — above the floor;
        // the last cell's centre at that compressed lattice (pitch
        // w + the 4 px gap) receives the click.
        let w = (264.0 - 32.0) / 9.0;
        click(
            window,
            8.0 * (w + 4.0) + w / 2.0,
            GRID_TOP + 2.0 * 36.0 + 16.0,
        );
        assert_eq!(
            window.global::<AssemblyProbe>().get_last_clicked(),
            26,
            "the compressed lattice still maps every cell"
        );

        // The unreachable regime (200 px mount): the cells pin at the
        // 24 px floor (grid content 248 px, overflowing the mount by
        // design — the Flickable fallback's non-goal regime). A click
        // at the 24 px lattice's last-cell centre dispatches — a
        // sub-24 px cell would put that point outside the grid.
        window.global::<AssemblyProbe>().set_mount_width(200.0);
        advance_probe_clock(0);
        click(window, 8.0 * 28.0 + 12.0, GRID_TOP + 2.0 * 36.0 + 16.0);
        assert_eq!(
            window.global::<AssemblyProbe>().get_last_clicked(),
            26,
            "the cells hold the 24 px floor under the narrowest mount"
        );
    });
}

/// T6 — the unmount law, grid-only: the picker pair's surfaces and
/// tab stops cease to exist (gestures dispatch nothing, the FIRST Tab
/// reaches the grid) while the grid keeps working.
#[test]
fn grid_only_mode_unmounts_the_picker() {
    run_probe(|window| {
        window
            .global::<AssemblyProbe>()
            .set_swatches(derived_palette());
        window
            .global::<AssemblyProbe>()
            .set_mode(PickMode::GridOnly);
        window.global::<AssemblyProbe>().set_swatch_selected(8);
        advance_probe_clock(0);

        // The pair's former surfaces dispatch nothing (the grid now
        // occupies y 41–145, under the entry row — its own cell still
        // answers).
        click(window, 16.0, ENTRY_ROW + 16.0);
        assert_eq!(window.global::<AssemblyProbe>().get_clicks(), 1);
        assert_eq!(window.global::<AssemblyProbe>().get_last_clicked(), 0);
        assert_eq!(window.global::<AssemblyProbe>().get_sv_picks(), 0);
        assert_eq!(window.global::<AssemblyProbe>().get_hue_picks(), 0);

        // ONE tab reaches the grid (the pair's two stops are gone).
        press(window, "\t");
        advance_probe_clock(0);
        assert_eq!(
            window.get_cursor(),
            8,
            "the grid is the first tab stop; the cursor arms on swatch-selected"
        );
    });
}

/// T7 — the unmount law, free-only: the grid's surfaces and tab stop
/// cease to exist while the pair keeps working.
#[test]
fn free_only_mode_unmounts_the_grid() {
    run_probe(|window| {
        window
            .global::<AssemblyProbe>()
            .set_swatches(derived_palette());
        window
            .global::<AssemblyProbe>()
            .set_mode(PickMode::FreeOnly);
        window.global::<AssemblyProbe>().set_swatch_selected(4);
        advance_probe_clock(0);

        // The grid's former cell (row 2's lattice, below the pair)
        // dispatches nothing — the grid is gone, not hidden.
        click(window, 16.0, GRID_TOP + 2.0 * 36.0 + 16.0);
        assert_eq!(window.global::<AssemblyProbe>().get_clicks(), 0);

        // The pair keeps its seams: the SV band answers (at the top
        // of the mount under the entry row — it covers the former
        // first-row lattice, y 41–105), the bar below it.
        click(window, 172.0, ENTRY_ROW + 32.0);
        assert_eq!(window.global::<AssemblyProbe>().get_sv_picks(), 1);
        click(window, 172.0, ENTRY_ROW + 92.0);
        assert_eq!(window.global::<AssemblyProbe>().get_hue_picks(), 1);

        // No grid tab stop exists: after Tabs the cursor never arms
        // (it holds its 0 default, not the armed 4) and no activation
        // dispatches.
        for _ in 0..4 {
            press(window, "\t");
        }
        press(window, "\n");
        advance_probe_clock(0);
        assert_eq!(window.get_cursor(), 0);
        assert_eq!(window.global::<AssemblyProbe>().get_clicks(), 0);
    });
}

/// T8 — the hex-entry row's contract (M3b chunk 1, the one-to-one
/// assembly law): every typed edit leaves via `colour-typed` verbatim
/// (never push-ward), the field's accept funnel emits the typed text
/// FIRST and then the commit request (the consumer's seam reads the
/// committed draft), and the armed-swatch push re-seeds the field's
/// text with the exact draft.
#[test]
fn the_entry_row_forwards_typed_edits_then_the_commit_and_reseeds() {
    run_probe(|window| {
        assert_eq!(
            window.get_field_text().as_str(),
            "31cc7c",
            "the field reads the draft on mount"
        );

        // Focus the field by pointer (the caret lands at the
        // field's end) and type — the edits append to the seed.
        click(window, 100.0, ENTRY_ROW / 2.0);
        for ch in "a1b2c3".chars() {
            for pressed in [true, false] {
                key(window, &ch.to_string(), pressed);
            }
            advance_probe_clock(0);
        }
        assert_eq!(
            window.global::<AssemblyProbe>().get_draft().as_str(),
            "31cc7ca1b2c3",
            "each typed edit leaves via `colour-typed` verbatim"
        );
        assert_eq!(window.global::<AssemblyProbe>().get_commits(), 0);

        // Return: the typed text precedes the commit request.
        press(window, "\n");
        advance_probe_clock(0);
        assert_eq!(window.global::<AssemblyProbe>().get_commits(), 1);
        assert_eq!(
            window.global::<AssemblyProbe>().get_log().as_str(),
            "T31cc7ca;T31cc7ca1;T31cc7ca1b;T31cc7ca1b2;T31cc7ca1b2c;T31cc7ca1b2c3;T31cc7ca1b2c3;C;",
            "the accept funnel types the text, then requests the commit"
        );

        // The armed-swatch push re-seeds the field's text.
        window.global::<AssemblyProbe>().set_draft("000000".into());
        window.global::<AssemblyProbe>().set_swatch_selected(5);
        advance_probe_clock(0);
        assert_eq!(
            window.get_field_text().as_str(),
            "000000",
            "the re-seed edge takes the exact draft value"
        );
    });
}

/// T9 — the picker re-mint's re-seed edge (M3b chunk 2, UX plan
/// US-3/S1+S2): a consumer-side draft push (the adapter's nudge
/// re-mint) re-seeds the field's text while the field does NOT hold
/// focus, so the accept funnel commits the CURRENT draft — never a
/// stale one; a push arriving while the field holds focus never
/// re-seeds it (the caret law: typing owns the buffer).
#[test]
fn the_remint_push_reseeds_the_unfocused_field_and_the_funnel_commits_it() {
    run_probe(|window| {
        assert_eq!(
            window.get_field_text().as_str(),
            "31cc7c",
            "the field reads the draft on mount"
        );

        // The mount-time autofocus holds the field; a real picker
        // gesture takes focus first (the SV click focuses the SV
        // scope before its seam fires), so the re-mint's push lands
        // on an unfocused field.
        click(window, 100.0, ENTRY_ROW + 32.0);
        window
            .global::<AssemblyProbe>()
            .set_draft(slint::SharedString::from("a1b2c3"));
        advance_probe_clock(0);
        assert_eq!(
            window.get_field_text().as_str(),
            "a1b2c3",
            "an unfocused field follows the re-minted draft"
        );

        // Return in the field commits the CURRENT draft: the accept
        // funnel's typed text is the re-seeded value, not a stale one
        // (the probe's commit log is the callback-order observation).
        click(window, 100.0, ENTRY_ROW / 2.0);
        press(window, "\n");
        advance_probe_clock(0);
        assert_eq!(window.global::<AssemblyProbe>().get_commits(), 1);
        assert_eq!(
            window.global::<AssemblyProbe>().get_log().as_str(),
            "Ta1b2c3;C;",
            "the funnel types the re-minted draft, then requests the commit"
        );

        // The caret law's other face: a push landing while the field
        // holds focus (Return leaves it focused; the funnel's own
        // echo must not fight the caret) never re-seeds the buffer.
        window
            .global::<AssemblyProbe>()
            .set_draft(slint::SharedString::from("999999"));
        advance_probe_clock(0);
        assert_eq!(
            window.get_field_text().as_str(),
            "a1b2c3",
            "a focused field is never push-ward re-seeded"
        );
    });
}

/// US-6/S1 (#1503): `sv-scope` exposes a live `accessible-description`
/// that updates whenever `val` changes (announcing the brightness axis
/// alongside the 1-D `accessible-value` saturation axis).
#[test]
fn us6_s1_sv_scope_live_accessible_description() {
    run_probe(|window| {
        window.global::<AssemblyProbe>().set_val(0.8);
        advance_probe_clock(0);
        let sv = support::driver::find_by_label_on(window, "Shade")
            .expect("sv-scope mounts with accessible-label Shade");
        let desc_high = sv
            .description()
            .expect("sv-scope exposes accessible-description");
        assert!(
            !desc_high.is_empty(),
            "accessible-description must be non-empty"
        );

        window.global::<AssemblyProbe>().set_val(0.25);
        advance_probe_clock(0);
        let desc_low = sv
            .description()
            .expect("sv-scope keeps accessible-description after val update");
        assert_ne!(
            desc_high, desc_low,
            "accessible-description must update live when val changes"
        );
    });
}
