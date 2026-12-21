// SPDX-License-Identifier: AGPL-3.0-only

//! The small-widget probe suite (round-9 W5, plan §4): the theme
//! tone-ladder functions' eight Tone arms (T1) and the five new
//! primitives' contracts. Every assertion is a typed root seam or a
//! structural relation — no text assertions, no clocks (AGENTS §5).

mod support;

/// The one-platform mode this binary standardizes on: the `support`
/// self-tests read it so their `DriverOptions` agree with the members
/// sharing the process (`driver::run`'s guard asserts one platform
/// per process; see #1016).
pub(crate) const HEADLESS_RENDERER: bool = true;

use slint::SharedString;
use support::driver::{DriverOptions, advance_probe_clock};
use support::golden_compare::Rgba8Image;

include!(concat!(env!("OUT_DIR"), "/small_widget_probe.rs"));

fn run_probe(job: impl FnOnce(&SmallWidgetProbe) + Send + 'static) {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        move |_driver| {
            let window = SmallWidgetProbe::new().expect("the probe window instantiates");
            window.show().expect("show on the testing platform");
            job(&window);
        },
    );
}

fn settle() {
    advance_probe_clock(0);
    advance_probe_clock(0);
}

/// Dispatches a synthetic left click at the window coordinates (the
/// labeled-value-row probe's recorded dispatch pattern): the mock
/// platform delivers the click on the tick between press and
/// release.
fn click_at(window: &SmallWidgetProbe, x: f32, y: f32) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let p = slint::LogicalPosition::new(x, y);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: p });
    advance_probe_clock(1);
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: p,
        button: PointerEventButton::Left,
    });
    advance_probe_clock(1);
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: p,
            button: PointerEventButton::Left,
        });
    advance_probe_clock(1);
}

// ---- T1: the tone ladder (F-3, #952) ------------------------------

/// `Semantic.tone-color` maps every `Tone` arm onto the canonical
/// colour: neutral→text-secondary, info→text-primary, the semantic
/// tones verbatim, offline→its own (text-secondary) mapping.
#[test]
fn tone_color_maps_every_arm_onto_the_canonical_colour() {
    run_probe(|window| {
        settle();
        assert_eq!(window.get_tone_neutral(), window.get_theme_text_secondary());
        assert_eq!(window.get_tone_info(), window.get_theme_text_primary());
        assert_eq!(window.get_tone_success(), window.get_semantic_success());
        assert_eq!(window.get_tone_warning(), window.get_semantic_warning());
        assert_eq!(window.get_tone_danger(), window.get_semantic_danger());
        assert_eq!(window.get_tone_overdue(), window.get_semantic_overdue());
        assert_eq!(
            window.get_tone_sync_active(),
            window.get_semantic_sync_active()
        );
        assert_eq!(window.get_tone_offline(), window.get_semantic_offline());
    });
}

/// `Semantic.tone-fill` is the 0.2-alpha derivation of the same
/// ladder (the Badge family's translucent chip fill).
#[test]
fn tone_fill_is_the_alpha_derivation_of_tone_color() {
    run_probe(|window| {
        settle();
        assert_eq!(window.get_fill_success(), window.get_literal_success_fill());
        assert_eq!(window.get_fill_danger(), window.get_literal_danger_fill());
    });
}

// ---- T2: StatusNotice ----------------------------------------------

/// The boxed shape reproduces the `ErrorLine` grammar: raised box,
/// focus-ring-width `Theme.border` border, radius, danger caption,
/// word-wrap, and the horizontal stretch inside a fixed-sibling row
/// (the R-3 width identity: the notice absorbs the leftover width).
#[test]
fn the_boxed_notice_reproduces_the_error_line_grammar_and_stretches() {
    run_probe(|window| {
        settle();
        assert_eq!(
            window.get_boxed_notice_background(),
            window.get_theme_surface_raised()
        );
        assert_eq!(
            window.get_boxed_notice_border_width(),
            window.get_theme_focus_ring_width()
        );
        assert_eq!(
            window.get_boxed_notice_text_color(),
            window.get_semantic_danger()
        );
        assert!(window.get_boxed_notice_wrapping());
        // The text inset (space-2 both sides) and the vertical
        // centring (the ErrorLine's y law).
        assert_eq!(window.get_boxed_notice_text_x(), window.get_theme_space_2());
        // The R-3 stretch: fixed space-15 sibling + the notice takes
        // the rest of the host row.
        assert!(
            window.get_boxed_notice_width() > window.get_theme_space_15() * 2.0,
            "the boxed notice absorbs the row's leftover width"
        );
        // The min-height-from-preferred law: the box is at least the
        // text's height plus the space-1 insets.
        assert!(window.get_boxed_notice_height() >= window.get_theme_space_1() * 2.0);
    });
}

/// The inline shape is the bare caption: no box paint, no border,
/// the tone ladder's colour per arm, elide by default and word-wrap
/// under `wrap: true` (the absence captions' law).
#[test]
fn the_inline_notice_is_the_bare_caption_with_the_ladder_colour() {
    run_probe(|window| {
        settle();
        assert_eq!(
            window.get_inline_notice_text_color(),
            window.get_semantic_danger()
        );
        assert_eq!(
            window.get_inline_notice_background(),
            slint::Color::from_argb_encoded(0)
        );
        assert_eq!(window.get_inline_notice_border_width(), 0.0);
        assert!(window.get_inline_notice_eliding());
        assert!(window.get_wrapped_notice_wrapping());
        // The neutral arm rides the ladder's secondary notice colour.
        assert_eq!(
            window.get_wrapped_notice_text_color(),
            window.get_theme_text_secondary()
        );
    });
}

// ---- T3: ConfirmStrip ----------------------------------------------

/// The destructive grammar: message danger, confirm danger (the
/// board/timers remove strips' exact tones), and the Confirm/Cancel
/// seams route their own counters.
#[test]
fn the_destructive_strip_paints_the_danger_grammar_and_routes_the_seams() {
    run_probe(|window| {
        settle();
        assert_eq!(
            window.get_destructive_message_color(),
            window.get_semantic_danger()
        );
        assert_eq!(
            window.get_destructive_confirm_color(),
            window.get_semantic_danger()
        );
        let confirm = support::driver::find_by_label_on(window, "Confirm delete stack")
            .expect("the confirm affordance mounts");
        let cancel = support::driver::find_by_label_on(window, "Cancel delete stack")
            .expect("the cancel affordance mounts");
        confirm.invoke_default_action();
        cancel.invoke_default_action();
        settle();
        assert_eq!(window.get_destructive_confirm_count(), 1);
        assert_eq!(window.get_destructive_cancel_count(), 1);
    });
}

/// The non-destructive grammar: message secondary, confirm success
/// (the recur convert strip's exact tones).
#[test]
fn the_convert_strip_paints_the_success_grammar() {
    run_probe(|window| {
        settle();
        assert_eq!(
            window.get_convert_message_color(),
            window.get_theme_text_secondary()
        );
        assert_eq!(
            window.get_convert_confirm_color(),
            window.get_semantic_success()
        );
    });
}

/// US-82/S1 (ruling 44b): the danger tint holds in BOTH shapes and
/// BOTH button styles — inline and framed destructive carry the
/// danger message + danger confirm (framed adds the danger border);
/// inline and framed non-destructive carry the secondary message +
/// success confirm (framed adds the focus-ring border). The
/// text-button pair routes confirm/cancel, the busy gate blocks
/// Confirm while Cancel stays clickable, and the `confirm-visible:
/// false` posture mounts Cancel only (the reconcile-pending
/// contract).
#[test]
fn us82_s1_confirm_strip_danger_tint_holds_in_inline_and_framed_shapes() {
    run_probe(|window| {
        settle();
        // Framed destructive: danger message + danger confirm +
        // danger border.
        assert_eq!(
            window.get_framed_destructive_message_color(),
            window.get_semantic_danger()
        );
        assert_eq!(
            window.get_framed_destructive_confirm_color(),
            window.get_semantic_danger()
        );
        assert_eq!(
            window.get_framed_destructive_border_color(),
            window.get_semantic_danger()
        );
        // Framed non-destructive: secondary message + success confirm
        // + focus-ring border.
        assert_eq!(
            window.get_framed_restore_message_color(),
            window.get_theme_text_secondary()
        );
        assert_eq!(
            window.get_framed_restore_confirm_color(),
            window.get_semantic_success()
        );
        assert_eq!(
            window.get_framed_restore_border_color(),
            window.get_semantic_focus_ring()
        );
        // Text-button grammar: danger tint on the message (ruling
        // 44b's Settings/Status gain), the pair routes, and the busy
        // gate blocks Confirm while Cancel stays clickable.
        assert_eq!(
            window.get_text_strip_message_color(),
            window.get_semantic_danger()
        );
        let confirm = support::driver::find_by_label_on(window, "Confirm text action")
            .expect("the text confirm affordance mounts");
        let cancel = support::driver::find_by_label_on(window, "Cancel text action")
            .expect("the text cancel affordance mounts");
        window.set_text_strip_confirm_enabled(false);
        confirm.invoke_default_action();
        settle();
        assert_eq!(
            window.get_text_confirm_count(),
            0,
            "the disabled confirm refuses clicks"
        );
        cancel.invoke_default_action();
        settle();
        assert_eq!(
            window.get_text_cancel_count(),
            1,
            "cancel stays clickable while confirm is gated"
        );
        window.set_text_strip_confirm_enabled(true);
        confirm.invoke_default_action();
        settle();
        assert_eq!(window.get_text_confirm_count(), 1);
        // The pending posture: Confirm is unmounted, Cancel mounts
        // and routes (the BoardCeremonyLetter reconcile-pending
        // contract).
        assert!(
            support::driver::find_by_label_on(window, "Confirm pending").is_none(),
            "confirm-visible: false leaves no confirm affordance in the tree"
        );
        let pending_cancel = support::driver::find_by_label_on(window, "Cancel pending")
            .expect("the pending cancel affordance mounts");
        pending_cancel.invoke_default_action();
        settle();
        assert_eq!(window.get_pending_cancel_count(), 1);
        assert_eq!(window.get_destructive_confirm_count(), 0);
    });
}

/// The operator's button rule (#700 chunk 2, W-6 — recorded with the
/// Q1 ruling, 2026-12-12): the confirm strip's text-style pair renders
/// over the always-on-border `TextButton` treatment — each button's
/// realized border-width reads `Theme.focus-ring-width` while
/// unhovered/unfocused (the "not recognisable as buttons" look the
/// ruling rejected). The icon-style branches are untouched: the
/// icon-style fixture carries no text-button border seam, and its
/// affordances are the `IconButton` pair's own grammar.
#[test]
fn the_confirm_strip_text_buttons_carry_an_always_on_border() {
    run_probe(|window| {
        settle();
        assert_eq!(
            window.get_text_strip_confirm_border_width(),
            window.get_theme_focus_ring_width(),
            "the text-style confirm affordance carries the always-on border"
        );
        assert_eq!(
            window.get_text_strip_cancel_border_width(),
            window.get_theme_focus_ring_width(),
            "the text-style cancel affordance carries the always-on border"
        );
    });
}

/// US-82/S2 (ruling 44b): a framed strip carrying a long consequence
/// at a narrow width word-wraps and its dynamic min-height grows
/// strictly past the `space-5 + space-2` floor, while a short-copy
/// framed strip holds the floor (no collapse, no clip).
#[test]
fn us82_s2_framed_confirm_strip_grows_min_height_for_wrapped_copy() {
    run_probe(|window| {
        settle();
        assert!(
            window.get_framed_restore_wrapping(),
            "the narrow framed strip wraps its long copy"
        );
        assert!(
            window.get_framed_restore_min_height() > window.get_theme_framed_floor(),
            "the wrapped framed strip's min-height expands past the floor (got {})",
            window.get_framed_restore_min_height(),
        );
        assert!(
            window.get_framed_destructive_min_height() >= window.get_theme_framed_floor(),
            "the short framed strip holds the floor"
        );
    });
}

/// US-83/S1 (ruling 45b): a `TippedField` mounted with default
/// properties never steals Slint focus on mount — the silent
/// `TextField.autofocus: true` inheritance is dead.
#[test]
fn us83_s1_tipped_field_defaults_to_no_autofocus() {
    run_probe(|window| {
        window.set_mount_default_tipped(true);
        settle();
        assert!(
            !window.get_default_tipped_focused(),
            "a default TippedField does not grab focus on mount"
        );
    });
}

/// US-83/S2 (ruling 45b): an explicit `autofocus: true` opt-in
/// forwards to the inner field — the field holds focus immediately
/// on mount.
#[test]
fn us83_s2_tipped_field_forwards_explicit_autofocus_true() {
    run_probe(|window| {
        window.set_mount_autofocus_tipped(true);
        settle();
        assert!(
            window.get_autofocus_tipped_focused(),
            "the explicit autofocus opt-in grabs focus on mount"
        );
    });
}

// ---- T3c: TextField selected-on-focus (#1808) ------------------------

/// The four selection-law fixtures' qualified element ids (keep in
/// step with `small_widget_probe.slint`).
const SELECTION_PROBE: &str = "SmallWidgetProbe::selection-probe";
const SELECTION_BASELINE: &str = "SmallWidgetProbe::selection-baseline";
const SELECTION_FOCUSED_PROBE: &str = "SmallWidgetProbe::selection-focused-probe";
const SELECTION_FOCUSED_BASELINE: &str = "SmallWidgetProbe::selection-focused-baseline";

/// The selection fixture's window-space rect as physical crop
/// coordinates (the probe renders at scale 1.0, so logical == physical).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // UI px
fn selection_fixture_rect(window: &SmallWidgetProbe, id: &str) -> (u32, u32, u32, u32) {
    let element = support::driver::find_all_by_id_on(window, id)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("the selection fixture {id} mounts"));
    let position = element.absolute_position();
    let size = element.size();
    (
        position.x as u32,
        position.y as u32,
        size.width as u32,
        size.height as u32,
    )
}

/// Renders the probe window and returns the rect's pixel crop.
fn crop_window(window: &SmallWidgetProbe, rect: (u32, u32, u32, u32)) -> Rgba8Image {
    let (x, y, width, height) = rect;
    let buffer = window
        .window()
        .take_snapshot()
        .expect("the software renderer captures the probe (renderer-presence contract)");
    let image = Rgba8Image::new(buffer.width(), buffer.height(), buffer.as_bytes().to_vec());
    let mut data = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for row in y..y + height {
        let start = (row as usize * image.width as usize + x as usize) * 4;
        data.extend_from_slice(&image.data[start..start + (width as usize) * 4]);
    }
    Rgba8Image::new(width, height, data)
}

/// US-83/S3 (#1808): a field mounted UNFOCUSED with
/// `selected-on-focus` carries no selection — pixel-indistinguishable
/// from the same mount with the flag off. The property's only
/// consumer is the init select-all (`text-field.slint` feeds nothing
/// else), so byte-equality of the two mounts' field crops is the
/// no-selection fact. The pre-fix defect ran the init select-all
/// unconditionally, painting a phantom selection highlight on the
/// never-focused mounts (the recur editor's interval field).
#[test]
fn us83_s3_selected_on_focus_without_focus_renders_no_selection() {
    run_probe(|window| {
        window.set_mount_selection_probe(true);
        settle();
        let probe_crop = crop_window(window, selection_fixture_rect(window, SELECTION_PROBE));
        window.set_mount_selection_probe(false);
        window.set_mount_selection_baseline(true);
        settle();
        let baseline_crop = crop_window(window, selection_fixture_rect(window, SELECTION_BASELINE));
        assert_eq!(
            probe_crop, baseline_crop,
            "an unfocused selected-on-focus mount renders exactly like the flag-off mount"
        );
    });
}

/// US-83/S4 (#1808): the positive control — a field mounted FOCUSED
/// (the explicit `autofocus` opt-in) with `selected-on-focus` renders
/// the selection the flag promises. Both mounts hold focus, so the
/// focus ring is common; the flag feeds only the init select-all, so
/// byte-inequality of the two mounts' field crops is the
/// selection-materialized fact.
#[test]
fn us83_s4_selected_on_focus_with_autofocus_renders_the_selection() {
    run_probe(|window| {
        window.set_mount_selection_focused_probe(true);
        settle();
        let focused_probe_crop = crop_window(
            window,
            selection_fixture_rect(window, SELECTION_FOCUSED_PROBE),
        );
        window.set_mount_selection_focused_probe(false);
        window.set_mount_selection_focused_baseline(true);
        settle();
        let focused_baseline_crop = crop_window(
            window,
            selection_fixture_rect(window, SELECTION_FOCUSED_BASELINE),
        );
        assert_ne!(
            focused_probe_crop, focused_baseline_crop,
            "the focused selected-on-focus mount renders the selection the flag promises"
        );
    });
}

// ---- The push re-seed contract (#2100/#2106) ------------------------

/// The leg-3 field's element: the a11y value seam is the painted-buffer
/// oracle (the journeys' echo-oracle convention).
fn leg3_field(window: &SmallWidgetProbe) -> support::driver::Element {
    support::driver::find_by_label_on(window, "Echo leg field")
        .filter(support::driver::Element::is_text_input)
        .expect("the leg-3 field is addressable")
}

/// Clicks the leg-3 field's centre (the file's dispatch idiom): a
/// TouchArea-free path — the `TextInput` takes focus from the click.
fn leg3_click(window: &SmallWidgetProbe) {
    let field = leg3_field(window);
    let (x, y) = support::driver::centre(&field);
    click_at(window, x, y);
}

/// Types raw characters into the focused field: the per-char
/// KeyPressed/KeyReleased pair, each on its own probe-clock tick (the
/// file's dispatch idiom — the mock platform delivers on the tick).
fn leg3_type(window: &SmallWidgetProbe, text: &str) {
    use slint::platform::WindowEvent;
    for ch in text.chars() {
        let c = ch.to_string();
        window.window().dispatch_event(WindowEvent::KeyPressed {
            text: c.clone().into(),
        });
        advance_probe_clock(1);
        window
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: c.into() });
        advance_probe_clock(1);
    }
}

/// The model-wins pin (RED-first): a differing model push rewrites a
/// focused field's dirty buffer (the DueEditor/TimeField law — the
/// pick beats the typed prefix). Also the over-guard tripwire: a
/// future "never touch a focused field" guard turns this RED.
#[test]
fn the_push_reseed_model_move_wins_over_a_focused_dirty_buffer() {
    run_probe(|window| {
        window.set_leg3_seed("2026-03-15".into());
        window.set_mount_leg3(true);
        settle();
        assert_eq!(
            leg3_field(window).value().as_deref(),
            Some("2026-03-15"),
            "the mount seed paints"
        );
        leg3_click(window);
        settle();
        leg3_type(window, "x");
        settle();
        assert_eq!(
            leg3_field(window).value().as_deref(),
            Some("2026-03-15x"),
            "the typed buffer holds"
        );

        // The model move: a differing push while focused and dirty.
        window.set_leg3_seed("2026-05-09".into());
        settle();
        assert_eq!(
            leg3_field(window).value().as_deref(),
            Some("2026-05-09"),
            "the model's move rewrites the dirty buffer"
        );
    });
}

/// The silent-echo pin (regression guard): the adapter's verbatim
/// echo never alters the painted buffer and never masquerades as a
/// user edit (the re-seed is a silent paint write). Bite-proof: a
/// re-seed routed through the `edited` seam counts a phantom edit.
#[test]
fn the_push_reseed_verbatim_echo_is_silent_and_non_clobbering() {
    run_probe(|window| {
        window.set_leg3_seed("2026-03-15".into());
        window.set_mount_leg3(true);
        settle();
        leg3_click(window);
        settle();
        leg3_type(window, "x");
        settle();
        let typed = leg3_field(window).value().expect("the buffer reads");
        assert_eq!(window.get_leg3_edits(), 1, "one user edit so far");

        // The verbatim echo of what the adapter holds.
        window.set_leg3_seed(SharedString::from(typed.clone()));
        settle();
        assert_eq!(
            leg3_field(window).value().as_deref(),
            Some(typed.as_str()),
            "the echo leaves the buffer untouched"
        );
        assert_eq!(window.get_leg3_edits(), 1, "the re-seed fires no edit");
    });
}

// ---- T4: ActionChip -------------------------------------------------

/// The swatch chip (the label-chip grammar): the space-3 echo square
/// rides the ladder's text colour, the trailing remove affordance
/// routes `removed`, and the passive body never invokes.
#[test]
fn the_swatch_chip_renders_the_echo_square_and_routes_removed() {
    run_probe(|window| {
        settle();
        assert_eq!(window.get_chip_swatch_width(), window.get_theme_space_3());
        assert_eq!(
            window.get_chip_text_color(),
            window.get_theme_text_primary()
        );
        let remove = support::driver::find_by_label_on(window, "Remove label probe")
            .expect("the remove affordance mounts");
        remove.invoke_default_action();
        settle();
        assert_eq!(window.get_chip_removed_count(), 1);
        assert_eq!(window.get_chip_invoked_count(), 0);
    });
}

/// #1704: an `ActionChip` carrying a very long title bounds its text
/// host (`Theme.menu-min-width` + elide) so the chip cannot push the
/// enclosing row layout.
#[test]
fn a_long_title_action_chip_stays_width_bounded() {
    run_probe(|window| {
        settle();
        let max_expected = window.get_theme_menu_min_width()
            + window.get_theme_space_6()
            + window.get_theme_space_3()
            + window.get_theme_space_2()
            + window.get_theme_space_1() * 3.0;
        assert!(
            window.get_long_title_chip_width() <= max_expected,
            "long-title chip width ({}) must stay bounded by <= {max_expected}",
            window.get_long_title_chip_width(),
        );
    });
}

/// The preset chip (the `ActivationStop` grammar): the token floor pin
/// holds and the FIRST physical click invokes (the F8 hit-test law —
/// the touch hit-tests before the scope overlay).
#[test]
fn the_preset_chip_holds_its_floor_pin_and_invokes_on_the_first_click() {
    run_probe(|window| {
        settle();
        assert!(window.get_preset_chip_height() >= window.get_theme_space_5());
        assert!(window.get_preset_chip_width() >= window.get_theme_space_6());
        click_at(
            window,
            window.get_preset_chip_x() + window.get_preset_chip_width() / 2.0,
            window.get_preset_chip_y() + window.get_preset_chip_height() / 2.0,
        );
        settle();
        assert_eq!(window.get_chip_invoked_count(), 1);
    });
}

/// The plain-scope chip (the timers-chip grammar): the first click
/// invokes through the raw scope posture too.
#[test]
fn the_plain_scope_chip_invokes_on_the_first_click() {
    run_probe(|window| {
        settle();
        click_at(
            window,
            window.get_plain_chip_x() + window.get_plain_chip_width() / 2.0,
            window.get_plain_chip_y() + window.get_plain_chip_height() / 2.0,
        );
        settle();
        assert_eq!(window.get_plain_scope_chip_count(), 1);
    });
}

/// The passive chip (the paused-chip posture): no scope, no touch —
/// a click lands on nothing and the invoked counter stays at zero.
#[test]
fn the_passive_chip_never_invokes() {
    run_probe(|window| {
        settle();
        click_at(
            window,
            window.get_passive_chip_x() + window.get_passive_chip_width() / 2.0,
            window.get_passive_chip_y() + window.get_passive_chip_height() / 2.0,
        );
        settle();
        assert_eq!(window.get_chip_invoked_count(), 0);
        assert_eq!(window.get_plain_scope_chip_count(), 0);
    });
}

// ---- T5: SectionHeader ----------------------------------------------

/// The header row's anatomy order: title < count < badge < trailing
/// action; the bare fixture (the habits grammar) hides the count and
/// the badge (the driver finds neither label).
#[test]
fn the_header_row_orders_title_count_badge_actions_and_hides_empties() {
    run_probe(|window| {
        settle();
        let title_x = window.get_header_title_x();
        let count_x = window.get_header_count_x();
        let badge_x = window.get_header_badge_x();
        let actions_x = window.get_header_actions_x();
        assert!(title_x < count_x, "the count follows the title");
        assert!(count_x < badge_x, "the badge follows the count");
        assert!(badge_x < actions_x, "the actions follow the stretch");
        // The empty count/badge slots hide on the bare fixture (the
        // conditional hide's structural read).
        assert!(window.get_full_count_shown());
        assert!(window.get_full_badge_shown());
        assert!(!window.get_bare_count_shown());
        assert!(!window.get_bare_badge_shown());
    });
}

// ---- T5b: SectionHeader disclosure (#1699) ---------------------------

/// The disclosure anatomy: a collapsible header shows the chevron (its
/// face reads the collapsed flag), a non-collapsible one shows none.
/// (The toggle ROUTING is the wired seams' journey; the probe carries
/// no drive seam for the widget-level callback.)
#[test]
fn the_section_header_disclosure_shows_the_chevron_face() {
    run_probe(|window| {
        settle();
        // The chevron's presence/face (typed witness properties): the
        // expanded-collapsible fixture shows the chevron with the
        // expanded (down) face; the bare header mounts none. (The
        // toggle ROUTING is the wired seams' journey — the probe
        // carries no drive seam for the widget-level callback.)
        assert!(window.get_disclosure_chevron_shown());
        assert!(window.get_expanded_chevron_shown());
        assert!(!window.get_disclosure_chevron_collapsed());
        assert!(!window.get_expanded_chevron_collapsed());
        assert!(
            !window.get_bare_chevron_shown(),
            "a non-collapsible header mounts no chevron"
        );
        window.set_disclosure_collapsed(true);
        assert!(
            window.get_disclosure_chevron_collapsed(),
            "the collapsed face reads the flipped flag"
        );
    });
}

// ---- T6: GhostOpener -------------------------------------------------

/// The ghost fixtures' orientation geometry (§2.6): the row band is
/// the space-6 + 2·space-1 control row; the column sliver is
/// space-6 + space-2 wide and fills its host's height.
#[test]
fn the_ghosts_carry_their_orientation_geometry() {
    run_probe(|window| {
        settle();
        assert_eq!(
            window.get_row_ghost_height(),
            window.get_theme_space_6() + 2.0 * window.get_theme_space_1()
        );
        assert_eq!(
            window.get_column_ghost_width(),
            window.get_theme_space_6() + window.get_theme_space_2()
        );
    });
}

/// The F8 first-click law (R-1): the first physical click on each
/// ghost invokes — the touch hit-tests before the scope overlay.
#[test]
fn the_ghosts_invoke_on_the_first_physical_click() {
    run_probe(|window| {
        settle();
        click_at(
            window,
            window.get_row_ghost_x() + window.get_row_ghost_width() / 2.0,
            window.get_row_ghost_y() + window.get_row_ghost_height() / 2.0,
        );
        click_at(
            window,
            window.get_column_ghost_x() + window.get_column_ghost_width() / 2.0,
            window.get_column_ghost_y() + window.get_column_ghost_height() / 2.0,
        );
        settle();
        assert_eq!(window.get_row_ghost_count(), 1);
        assert_eq!(window.get_column_ghost_count(), 1);
    });
}

/// The mode-selector's icon grammar (#1430, US-12/S3): the habit
/// editor's Nudge day / Period start strip resolves its pushed
/// per-slot icons — calendar-days for the nudge day, alarm-clock for
/// the period start (the issue's Lucide family) — and a slot past the
/// pushed icons still falls to the founding check glyph. The oracle
/// is the typed enum, never a pixel.
#[test]
fn the_mode_strip_resolves_its_pushed_icons() {
    run_probe(|window| {
        assert_eq!(
            window.get_mode_icon_nudge(),
            IconKind::CalendarDays,
            "the Nudge day slot carries the calendar-days glyph"
        );
        assert_eq!(
            window.get_mode_icon_period(),
            IconKind::AlarmClock,
            "the Period start slot carries the alarm-clock glyph"
        );
        assert_eq!(
            window.get_fallback_icon(),
            IconKind::Check,
            "a slot past the pushed icons falls to the check glyph"
        );
    });
}
