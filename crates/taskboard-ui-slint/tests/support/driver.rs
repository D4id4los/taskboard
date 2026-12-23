// SPDX-License-Identifier: AGPL-3.0-only

//! The journey-driver module (design §8.1, chunk decision D3) — the
//! tests-side churn-isolation seam: the **only** file under `tests/`
//! that names `i_slint_backend_testing` or Slint's platform event
//! APIs; the src tree names the backend only through the test
//! platform's clock seam (`src/test_platform.rs::advance_test_clock`,
//! #1869). A Slint bump edits these two files and nothing else in the
//! harness — `tests/inventory/backend_naming_inventory.rs` pins the
//! file set.
//!
//! Shape: a long-lived worker thread owns the process-global testing
//! platform (and the font context); journey jobs run on it serially
//! via [`run`]. Under nextest's process-per-test model every journey
//! gets a fresh process; under a threaded runner (`cargo test`,
//! llvm-cov) jobs serialise onto the worker. The platform is the
//! testing backend with `mock_time` (AGENTS §5: the mock clock is the
//! only clock — [`JourneyDriver::advance_time`] fires timers,
//! animations, change handlers, and tree instantiation) and, when
//! requested, the embedded software renderer for [`JourneyDriver::
//! snapshot`].
//!
//! Key injection goes through `Window::dispatch_event` — the same
//! public delivery path (window → focused item → the root
//! `FocusScope`'s capture handler) real backends use and Slint's own
//! gated test helpers call internally (D3). Modifier-carrying strokes
//! press and release their modifier keys around the character event;
//! a stroke is one physical press — held modifiers are plumbing and
//! contribute no count (§9.2 accounting).
//!
//! Known backend quirk (#995, pinned in the widget-framework probe's
//! `..._currently_pins_...` test): raw focus restoration after a
//! visibility toggle can land on a **disabled** `FocusScope` —
//! `has-focus` reads true on an element the walk must never enter.
//! Walk/focus oracles therefore assert the *widget-level gates* (the
//! enabled bit, the seam write guard, the focused-seam property),
//! never raw `has-focus` on a possibly-disabled scope; the upstream
//! invalidation/exclusion fix is #954's chunk-17 focus work.
//!
//! Second known quirk (#1023, also a #954 facet, pinned in the
//! stale-remount probe): element-query geometry on **freshly
//! remounted conditional subtrees** may read stale (pre-attach zeros
//! / mid-layout reads), and a conditional mount's `changed panel-*`
//! mirrors may not deliver (the mount's init write can read
//! pre-attach values). Journey oracles therefore use **typed root
//! seams** on conditionally remounted subtrees — the unconditional
//! mount pushes its realized geometry through a root property and
//! the test reads that — never element queries or changed-mirrors
//! from a conditional mount; the invalidation fix is #954's chunk-17
//! / W6 home.
//!
//! Third known quirk (#1938, pinned in the modal-dialog reach
//! journeys): a pushed **struct model** whose Rust writer is a
//! draft-mutating seam may not re-push on the mutation at all — the
//! recur editor's `recur-editor-model` refreshes only through the
//! adapter's `sync()` callers (install, `apply_outcomes`' mode
//! change, the menu opens, `finish_mutation` after an engine reply),
//! and a draft toggle emits no `StateCommand`, so no reply arrives
//! and a fresh `get_recur_editor_model()` read stays at its open-time
//! snapshot for the session. A draft mutation is therefore observed
//! through its **ground truth** — the commit funnel's minted
//! `UpdateTask` (the `modal_dialog_reach_journeys.rs` spelling) —
//! never through the session-stale mirror bits.

#![allow(clippy::missing_panics_doc)] // harness-internal invariants

use i_slint_backend_testing::ElementHandle;
use i_slint_backend_testing::ElementQuery;
use i_slint_backend_testing::testing_backend::{
    TestingBackend, TestingBackendOptions, mock_elapsed_time,
};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle as _, LogicalSize, SharedString, WindowSize};

use taskboard_ui_slint::UiHandle;
use taskboard_ui_slint::keymap::Stroke;

use super::golden_compare::Rgba8Image;

/// How the platform is initialised. Decides the first `run` call's
/// registration; a process has exactly one platform.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DriverOptions {
    /// Embeds the software rasterizer so `Window::take_snapshot`
    /// works headlessly (the golden tier). Compile-time guarantee:
    /// without the `renderer-software` dev feature the field is
    /// deleted — a compile error, never a silent fallback.
    pub headless_renderer: bool,
}

/// The harness's vocabulary over the testing backend (the whole
/// trait is the seam). Implemented by [`SlintDriver`].
pub trait JourneyDriver {
    /// Binds the driver to a mounted UI: injection, sizing, capture,
    /// and queries address its window.
    fn bind(&mut self, handle: &UiHandle);
    /// Advances the mock clock by `ms` (fires timers incl. the D1
    /// repaint driver, repeaters, change handlers).
    fn advance_time(&mut self, ms: u64);
    /// Injects one stroke through the real key path. Returns the
    /// count of physical presses contributed (always 1).
    ///
    /// Headless caveat (#1216, rule in `docs/testing_strategy.org`
    /// §"journey key routing"): the delivery channel is the real
    /// window's, but Slint's focus-root key routing needs a focus
    /// owner — a raw stroke fired right after a modal mount whose
    /// panel-scope focus grab does not survive the headless pass
    /// lands nowhere. Route the binding's typed action
    /// (`handle.dispatch_action(ActionId::…)`) instead, and assert
    /// the typed outcome.
    fn press_stroke(&mut self, stroke: Stroke) -> u32;
    /// Delivers a real pointer click (press + release) at the logical
    /// window position — the dismissal layer's and the context menu's
    /// coordinate-space seam (round-1 D2/D13).
    fn click_at(&mut self, x: f32, y: f32);
    /// Delivers a pointer move (hover) at the logical window
    /// position — the tooltip trigger's seam (round-1 D8).
    fn hover_at(&mut self, x: f32, y: f32);
    /// The pointer-drag primitives (r2 chunk-8): raw left press /
    /// move / release dispatches, the slint `native_drag.rs` driving
    /// pattern — a press, moves past the 8-px slop, a release. The
    /// mock clock's handler pass (`advance_time`) delivers the
    /// property-change callbacks between them.
    fn press_at(&mut self, x: f32, y: f32);
    fn drag_move_to(&mut self, x: f32, y: f32);
    fn release_at(&mut self, x: f32, y: f32);
    /// A right-button press (r3 D4): the body-context seam's probe —
    /// the pointer-event down fires with the right button.
    fn right_press_at(&mut self, x: f32, y: f32);
    /// A full right-button click (move + press + release): releases the
    /// pointer grab so subsequent clicks hit their targets even when the
    /// pressed `TouchArea` stays mounted (M3b B2d).
    fn right_click_at(&mut self, x: f32, y: f32);
    /// Sets the window size in logical px (scale factor 1 → also
    /// physical); drives the `Responsive` breakpoints.
    fn set_window_size(&mut self, width: u32, height: u32);
    /// Renders and captures the window (software renderer) as RGBA8.
    fn snapshot(&mut self) -> Rgba8Image;
    /// Finds the first element whose accessible label equals `label`
    /// (labels are element *addresses*, never assertion text).
    fn find_by_label(&self, label: &str) -> Option<Element>;
    /// Finds every element with the given qualified element id
    /// (`Component::element-name`) — one per repetition instance.
    fn find_all_by_id(&self, id: &str) -> Vec<Element>;
    /// Finds every element whose accessible label equals `label`.
    fn find_all_by_label(&self, label: &str) -> Vec<Element>;
    /// Delivers a real click to the labelled element's accessible
    /// default action (§7.1's click-equivalence seam — no coordinate
    /// arithmetic).
    fn click_by_label(&mut self, label: &str);
    /// Releases the stroke's key (the `KeyReleased` half
    /// `press_stroke` never sends) — the slider's commit-on-release
    /// seam. Modifiers are not re-pressed.
    fn release_stroke(&mut self, stroke: Stroke);
    /// The accessible label of the item holding keyboard focus (an
    /// address for walking to a stop, never assertion text).
    ///
    /// Constraint (#1846): a focused `TextInput` whose
    /// `accessible-label` sits on the enclosing widget root reads
    /// `None` here; declaring any `accessible-label` on the input —
    /// the root's moved onto it or a fresh one added beside it —
    /// fixes this read but blanks the walk-side labels of the input
    /// rows in the committed atlas sidecars (both spellings measured
    /// 2026-12-21, slint 1.18.1). A text-field walk landing is
    /// therefore asserted through the typed probe
    /// (`EditingFacts.text_focus_count`, the m3b `focus_field`
    /// spelling), never through this seam.
    fn focused_label(&self) -> Option<String>;
    /// The focused item's window-space rect `(x, y, width, height)`
    /// in logical px — the focus-ring pixel probes' region.
    fn focused_rect(&self) -> Option<(f32, f32, f32, f32)>;
}

/// One addressed element: an [`ElementHandle`] behind only the a11y
/// read the journeys assert through — never item-tree internals
/// (design §14 journey-brittleness).
pub struct Element {
    handle: ElementHandle,
}

impl Element {
    /// The accessible label (the address, for `assert!` diagnostics).
    #[must_use]
    pub fn label(&self) -> Option<String> {
        self.handle.accessible_label().map(Into::into)
    }

    /// The accessible description (e.g. live brightness on the colour
    /// picker SV square, #1503).
    #[must_use]
    pub fn description(&self) -> Option<String> {
        self.handle.accessible_description().map(Into::into)
    }

    /// The element's size in logical px (the geometry oracle for the
    /// layout pins — header heights, column fills, glyph squares).
    #[must_use]
    pub fn size(&self) -> slint::LogicalSize {
        self.handle.size()
    }

    /// The accessible value (a text-input's buffer) — the
    /// buffer-emptiness oracle (r2 D24); a value is never assertion
    /// text, only emptiness/presence is pinned.
    #[must_use]
    pub fn value(&self) -> Option<String> {
        self.handle.accessible_value().map(Into::into)
    }

    /// The element's position in window coordinates (logical px).
    #[must_use]
    pub fn absolute_position(&self) -> slint::LogicalPosition {
        self.handle.absolute_position()
    }

    /// The qualified element id (`Component::element-name`) — the
    /// atlas dump's second addressing family; `None` for anonymous
    /// elements and for non-zero `element_index` splits. An address
    /// for dumps and queries, never assertion text.
    #[must_use]
    pub fn id(&self) -> Option<String> {
        self.handle.id().map(Into::into)
    }

    /// The element's type name (e.g. `TaskCard`) — atlas-dump
    /// metadata.
    #[must_use]
    pub fn type_name(&self) -> Option<String> {
        self.handle.type_name().map(Into::into)
    }

    /// The accessible role — `None` means the backend could not mint
    /// a role for this element (the non-accessible item or the
    /// `element_index != 0` split). The atlas row renders that as the
    /// `"none"` role string; it never skips the row.
    #[must_use]
    pub fn accessible_role(&self) -> Option<i_slint_backend_testing::AccessibleRole> {
        self.handle.accessible_role()
    }

    /// The element's computed opacity (0.0–1.0) — atlas-dump
    /// metadata, an address-adjacent fact, never assertion text.
    #[must_use]
    pub fn opacity(&self) -> f32 {
        self.handle.computed_opacity()
    }

    /// Whether the element is an accessible button — the
    /// disambiguator when a label (a column title) addresses several
    /// items (the column list *and* its header button).
    #[must_use]
    pub fn is_accessible_button(&self) -> bool {
        self.handle.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Button)
    }

    /// Whether the element is an accessible text input — the label
    /// field's role read (#1324's scoped-lookup guard): a label string
    /// can echo on static `Text` nodes beside the editable it names.
    #[must_use]
    pub fn is_text_input(&self) -> bool {
        self.handle.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::TextInput)
    }

    /// Whether the element is an accessible radio button — the
    /// segmented-control pin's role read (r2 D26).
    #[must_use]
    pub fn is_radio_button(&self) -> bool {
        self.handle.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::RadioButton)
    }

    /// Whether the element is an accessible slider — disambiguates
    /// `RatingScale` widgets from static stat labels sharing the same
    /// caption ("Mood" / "Energy"; #1765).
    #[must_use]
    pub fn is_slider(&self) -> bool {
        self.handle.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Slider)
    }

    /// The element's accessible-checked bit (the radio stop's typed
    /// selected fact). The r2-era note that `accessible-checked` had
    /// no backend read is stale: backend-testing 1.18 exposes
    /// `accessible_checked`, so the segmented-control read moved from
    /// the model fallback to the element itself.
    #[must_use]
    pub fn is_checked(&self) -> bool {
        self.handle.accessible_checked() == Some(true)
    }

    /// The element's accessible-enabled bit (`None` when the element
    /// carries no `accessible-enabled` property) — the disabled
    /// control's structural render fact (the M2c disabled-segment
    /// journeys assert it; the dimmed label tone itself stays the
    /// widget probes' colour seam).
    #[must_use]
    pub fn accessible_enabled(&self) -> Option<bool> {
        self.handle.accessible_enabled()
    }

    /// Invokes the element's accessible default action (the click
    /// equivalence seam, §7.1).
    pub fn invoke_default_action(&self) {
        self.handle.invoke_accessible_default_action();
    }
}

/// The atlas row's role string: the backend could not mint a role for
/// role-less elements (and for the `element_index != 0` splits), and
/// the row renders that as `"none"` — it never skips the row. A minted
/// role renders its variant name (the Cargo.lock-pinned i-slint's
/// stable identifiers; a rename is a regen-class diff event). Lives
/// here because the role type must not leak past this module.
#[must_use]
pub fn role_name(role: Option<i_slint_backend_testing::AccessibleRole>) -> String {
    role.map_or_else(|| "none".to_owned(), |role| format!("{role:?}"))
}

/// The [`JourneyDriver`] implementation over the testing backend.
#[derive(Default)]
pub struct SlintDriver {
    window: Option<slint::Weak<taskboard_ui_slint::AppWindow>>,
}

impl SlintDriver {
    fn window(&self) -> taskboard_ui_slint::AppWindow {
        self.window
            .as_ref()
            .expect("driver bound to a mounted UI first")
            .upgrade()
            .expect("the journey's window lives for the job's duration")
    }

    fn click_button_at(&mut self, x: f32, y: f32, button: i_slint_core::items::PointerEventButton) {
        let position = slint::LogicalPosition::new(x, y);
        for event in [
            slint::platform::WindowEvent::PointerMoved { position },
            slint::platform::WindowEvent::PointerPressed { position, button },
            slint::platform::WindowEvent::PointerReleased { position, button },
        ] {
            self.dispatch_pointer(event);
        }
    }
}

// The trait surface the journey/golden binaries exercise; each binary
// uses its subset (the module-level `dead_code` allow in `mod.rs`
// covers the per-binary rest).
impl JourneyDriver for SlintDriver {
    fn bind(&mut self, handle: &UiHandle) {
        self.window = Some(handle.window().as_weak());
    }

    fn advance_time(&mut self, ms: u64) {
        mock_elapsed_time(ms);
    }

    fn press_stroke(&mut self, stroke: Stroke) -> u32 {
        let component = self.window();
        let window = component.window();
        let mut held: Vec<Key> = Vec::new();
        if stroke.ctrl {
            held.push(Key::Control);
        }
        if stroke.alt {
            held.push(Key::Alt);
        }
        if stroke.shift {
            held.push(Key::Shift);
        }
        if stroke.meta {
            held.push(Key::Meta);
        }
        for key in &held {
            dispatch(window, Key::into(*key), true);
        }
        let mut key = String::new();
        key.push(stroke.key);
        dispatch(window, SharedString::from(key), true);
        for key in held.iter().rev() {
            dispatch(window, Key::into(*key), false);
        }
        1
    }

    fn click_at(&mut self, x: f32, y: f32) {
        self.click_button_at(x, y, i_slint_core::items::PointerEventButton::Left);
    }

    fn hover_at(&mut self, x: f32, y: f32) {
        self.dispatch_pointer(slint::platform::WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(x, y),
        });
    }

    fn press_at(&mut self, x: f32, y: f32) {
        self.dispatch_pointer(slint::platform::WindowEvent::PointerPressed {
            position: slint::LogicalPosition::new(x, y),
            button: i_slint_core::items::PointerEventButton::Left,
        });
    }

    fn drag_move_to(&mut self, x: f32, y: f32) {
        self.dispatch_pointer(slint::platform::WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(x, y),
        });
    }

    fn release_at(&mut self, x: f32, y: f32) {
        self.dispatch_pointer(slint::platform::WindowEvent::PointerReleased {
            position: slint::LogicalPosition::new(x, y),
            button: i_slint_core::items::PointerEventButton::Left,
        });
    }

    fn right_press_at(&mut self, x: f32, y: f32) {
        self.dispatch_pointer(slint::platform::WindowEvent::PointerPressed {
            position: slint::LogicalPosition::new(x, y),
            button: i_slint_core::items::PointerEventButton::Right,
        });
    }

    fn right_click_at(&mut self, x: f32, y: f32) {
        self.click_button_at(x, y, i_slint_core::items::PointerEventButton::Right);
    }

    fn set_window_size(&mut self, width: u32, height: u32) {
        #[allow(clippy::cast_precision_loss)] // UI-scale px values
        let size = LogicalSize::new(width as f32, height as f32);
        self.window().window().set_size(WindowSize::from(size));
        // The markup's width push is a property change handler; the
        // mock clock's handler pass delivers it.
        mock_elapsed_time(0);
    }

    fn snapshot(&mut self) -> Rgba8Image {
        let binding = self.window();
        let buffer = binding
            .window()
            .take_snapshot()
            .expect("the software renderer captures the window (renderer-presence contract)");
        Rgba8Image::new(buffer.width(), buffer.height(), buffer.as_bytes().to_vec())
    }

    fn find_by_label(&self, label: &str) -> Option<Element> {
        let window = self.window();
        ElementHandle::find_by_accessible_label(&window, label)
            .next()
            .map(|handle| Element { handle })
    }

    fn find_all_by_id(&self, id: &str) -> Vec<Element> {
        let window = self.window();
        // `from_root` already matches all descendants (one
        // `MatchDescendants` instruction, backend `search_api.rs`);
        // the stacked second call this fn carried until #1838 visited
        // every node once per ancestor (the #373 11x lesson's true
        // mechanism).
        dedupe_instances(
            ElementQuery::from_root(&window)
                .match_id(id)
                .find_all()
                .into_iter()
                // The backend's chain match also reports a match for
                // descendants of the addressed element; only the exact
                // qualified id is the element itself.
                .filter(|handle| handle.id().as_deref() == Some(id))
                .map(|handle| Element { handle })
                .collect(),
        )
    }

    fn find_all_by_label(&self, label: &str) -> Vec<Element> {
        let window = self.window();
        ElementHandle::find_by_accessible_label(&window, label)
            .map(|handle| Element { handle })
            .collect()
    }

    fn click_by_label(&mut self, label: &str) {
        let element = self
            .find_by_label(label)
            .unwrap_or_else(|| panic!("the labelled element {label:?} is present"));
        element.invoke_default_action();
    }

    fn release_stroke(&mut self, stroke: Stroke) {
        let component = self.window();
        let mut key = String::new();
        key.push(stroke.key);
        dispatch(component.window(), SharedString::from(key), false);
    }

    fn focused_label(&self) -> Option<String> {
        let component = self.window();
        let inner = i_slint_core::window::WindowInner::from_pub(component.window());
        let focused = inner.focus_item.borrow().upgrade()?;
        focused
            .accessible_string_property(
                i_slint_core::accessibility::AccessibleStringProperty::Label,
            )
            .map(Into::into)
    }

    fn focused_rect(&self) -> Option<(f32, f32, f32, f32)> {
        let component = self.window();
        let inner = i_slint_core::window::WindowInner::from_pub(component.window());
        let focused = inner.focus_item.borrow().upgrade()?;
        let geometry = focused.geometry();
        let origin = focused.map_to_window(geometry.origin);
        Some((
            origin.x,
            origin.y,
            geometry.size.width,
            geometry.size.height,
        ))
    }
}

impl SlintDriver {
    fn dispatch_pointer(&mut self, event: slint::platform::WindowEvent) {
        let component = self.window();
        component.window().dispatch_event(event);
    }
}

/// The test-local component seams (the #373 virtualisation probes):
/// the same queries as the `JourneyDriver` methods, over any
/// generated component — the probes instantiate `slint::slint!`
/// hosts that are not the `AppWindow`, and this module stays the only
/// file naming the testing backend.
pub fn find_all_by_id_on<C: slint::ComponentHandle>(component: &C, id: &str) -> Vec<Element> {
    dedupe_instances(
        ElementQuery::from_root(component)
            .match_id(id)
            .find_all()
            .into_iter()
            .filter(|handle| handle.id().as_deref() == Some(id))
            .map(|handle| Element { handle })
            .collect(),
    )
}

/// Every visible element in the component's tree, deduped to one
/// `Element` per real instance by geometry bits (the same identity as
/// `find_all_by_id`) — the atlas dump's walk. The backend's traversal
/// visits visible items only, so the dump sees the mounted, visible
/// tree exactly.
pub fn all_elements_on<C: slint::ComponentHandle>(component: &C) -> Vec<Element> {
    dedupe_instances(
        ElementQuery::from_root(component)
            .find_all()
            .into_iter()
            .map(|handle| Element { handle })
            .collect(),
    )
}

/// Collapses geometry-equal elements to one `Element` per real
/// instance; since #1838 and #2139 that coincident-instance collapse
/// is the helper's surviving job — the traversal multiplicity it
/// once masked (the #373 instrument lesson: an id query over a deep
/// tree reported an 11x multiplicity the repeater — `ops.len()` —
/// did not have) came from the query fns' own stacked descendants
/// instruction: `from_root` already seeds one `MatchDescendants`,
/// and the chained second re-walked every node once per strict
/// ancestor (the id query's stood until #1838 — measured there: 52
/// raw query hits for the detail view's 4 cell instances;
/// `all_elements_on`'s until #2139). The backend's walk itself is
/// not the source: the per-position traversal (`i-slint-core`'s
/// `item_tree.rs` visits each item once per unique tree position)
/// emits every depth ≥ 1 element exactly once under the single
/// seeded instruction — the stacked spelling emitted a depth-1 node
/// ZERO times (a `MatchDescendants` instruction never emits the
/// element it stands on). Identity is still taken from the node's
/// own geometry:
/// duplicates of one instance read back exactly equal positions and
/// sizes; distinct list delegates never overlap. (2026-11-24,
/// round-6 A1: the
/// "distinct delegates never overlap" assumption is now a REAL
/// invariant — the today sections' viewports are declaratively
/// content-sized (#1310/#1304), and the today geometry probes
/// (`tests/probes/virtualisation.rs`) pin it; note also that this
/// dedupe STALE-reads on freshly materialized repeater subtrees —
/// the #1023 law — so today-section geometry tests read the
/// `TodayClipFacts` root seam instead of element queries.)
fn dedupe_instances(elements: Vec<Element>) -> Vec<Element> {
    let mut seen = std::collections::HashSet::new();
    elements
        .into_iter()
        .filter(|element| {
            let position = element.absolute_position();
            let size = element.size();
            let key = (
                position.x.to_bits(),
                position.y.to_bits(),
                size.width.to_bits(),
                size.height.to_bits(),
            );
            seen.insert(key)
        })
        .collect()
}

/// The labelled-element search over any generated component (the
/// "engaged but renders nothing" guard's seam).
pub fn find_by_label_on<C: slint::ComponentHandle>(component: &C, label: &str) -> Option<Element> {
    ElementHandle::find_by_accessible_label(component, label)
        .next()
        .map(|handle| Element { handle })
}

/// Every element addressing `label` (the om probe's shared-label
/// disambiguation: the caption and the editor both address
/// "Description" — the test picks by geometry).
pub fn find_all_by_label_on<C: slint::ComponentHandle>(component: &C, label: &str) -> Vec<Element> {
    ElementHandle::find_by_accessible_label(component, label)
        .map(|handle| Element { handle })
        .collect()
}

/// Advances the mock clock for the platform the process registered
/// through [`run`] (the probes instantiate their own components but
/// share the one registered testing backend).
pub fn advance_probe_clock(ms: u64) {
    mock_elapsed_time(ms);
}

/// A real pointer click at the logical window position (the probes'
/// dispatch shape): move, press, release — one clock tick between the
/// phases so each event lands on its own handler pass.
pub fn pointer_click_at(window: &slint::Window, x: f32, y: f32) {
    let position = slint::LogicalPosition::new(x, y);
    let button = i_slint_core::items::PointerEventButton::Left;
    for event in [
        WindowEvent::PointerMoved { position },
        WindowEvent::PointerPressed { position, button },
        WindowEvent::PointerReleased { position, button },
    ] {
        window.dispatch_event(event);
        advance_probe_clock(1);
    }
}

/// The card/element centre helper the drag journeys address by.
pub fn centre(element: &Element) -> (f32, f32) {
    let pos = element.absolute_position();
    let size = element.size();
    (pos.x + size.width / 2.0, pos.y + size.height / 2.0)
}

fn dispatch(window: &slint::Window, text: SharedString, pressed: bool) {
    let event = if pressed {
        WindowEvent::KeyPressed { text }
    } else {
        WindowEvent::KeyReleased { text }
    };
    window.dispatch_event(event);
}

/// Runs `job` on the driver thread, registering the testing platform
/// there on the first call. Every journey runs as one whole job:
/// mount, drive, assert, drop.
///
/// # Panics
///
/// Panics on the *calling* thread with the job's payload if the job
/// panicked (the worker isolates the unwind, ships the payload over
/// the completion channel, and survives; the caller resumes it so the
/// offending test fails alone — #1016). Also panics if the platform
/// is already registered elsewhere, or if two `run` calls request
/// different [`DriverOptions`] (never: options are per test binary).
pub fn run<R>(options: DriverOptions, job: impl FnOnce(&mut SlintDriver) -> R + Send + 'static) -> R
where
    R: Send + 'static,
{
    type Job = Box<dyn FnOnce() + Send>;
    type PanicPayload = Box<dyn std::any::Any + Send>;
    static SENDER: std::sync::OnceLock<std::sync::mpsc::Sender<Job>> = std::sync::OnceLock::new();
    static OPTIONS: std::sync::OnceLock<DriverOptions> = std::sync::OnceLock::new();

    let first = OPTIONS.get_or_init(|| options);
    assert_eq!(
        *first, options,
        "a process has one platform: journey binaries must agree on DriverOptions"
    );
    let sender = SENDER.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("journey-driver".into())
            .spawn(move || {
                let renderer_name = options
                    .headless_renderer
                    .then(|| slint::SharedString::from("software"));
                slint::platform::set_platform(Box::new(TestingBackend::new(
                    TestingBackendOptions {
                        mock_time: true,
                        threading: false,
                        renderer_name,
                    },
                )))
                .expect("the testing platform registers exactly once per journey process");
                // #1582 constraint: the theme's family names must
                // resolve to the bundled instances in every probe and
                // journey process — register on the driver thread
                // before any component is instantiated (the testing
                // platform must own the backend first: touching the
                // fontique collection before `set_platform` spins up
                // Slint's default backend and the platform slot is
                // gone). Idempotent per process
                // (`fonts::REGISTER_ONCE`), so journeys that go on to
                // `mount` overlap harmlessly.
                taskboard_ui_slint::fonts::register_bundled_fonts();
                for job in rx {
                    job();
                }
            })
            .expect("the driver worker spawns");
        tx
    });

    let (reply_tx, reply_rx) = std::sync::mpsc::channel::<Result<R, PanicPayload>>();
    sender
        .send(Box::new(move || {
            let mut driver = SlintDriver::default();
            let outcome =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&mut driver)));
            let _ = reply_tx.send(outcome);
        }))
        .expect("the driver worker is alive");
    match reply_rx.recv().expect("the journey job returned a result") {
        Ok(value) => value,
        Err(payload) => std::panic::resume_unwind(payload),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_swap::ArcSwap;
    use std::sync::Arc;
    use taskboard_domain::AppState;
    use taskboard_ui_slint::UiSettings;
    use tokio::sync::{broadcast, mpsc};

    /// T4 — the harness itself boots: platform init, mount, first
    /// refresh, the accessible "Board" query resolves, and
    /// `set_window_size` maps the breakpoints.
    #[test]
    fn driver_boots_mounts_and_addresses_the_board() {
        run(
            DriverOptions {
                headless_renderer: crate::HEADLESS_RENDERER,
            },
            |driver: &mut SlintDriver| {
                let (commands_tx, _commands_rx) = mpsc::channel(16);
                let (requests_tx, _requests_rx) = mpsc::channel(16);
                let (system_tx, system_rx) = broadcast::channel(4);
                let (signals_tx, signals_rx) = broadcast::channel(4);
                drop(system_tx);
                drop(signals_tx);
                let (_htx, health) = tokio::sync::watch::channel(
                    taskboard_ui_slint::presentation::DeliveryHealth::default(),
                );
                let handle = taskboard_ui_slint::mount(
                    Arc::new(ArcSwap::from_pointee(AppState::default())),
                    signals_rx,
                    system_rx,
                    commands_tx,
                    requests_tx,
                    UiSettings::default(),
                    health,
                    crate::support::health::detached_audio(),
                    None,
                )
                .expect("mount succeeds on the testing backend");
                // Escape the desktop Today default (chunk 10 D2): the
                // self-tests address the board region.
                handle.dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
                driver.bind(&handle);
                // Instantiate conditional trees before querying.
                driver.advance_time(0);

                let board = driver
                    .find_by_label("Board")
                    .expect("the board region is addressable by its a11y label");
                assert_eq!(board.label().as_deref(), Some("Board"));

                driver.set_window_size(600, 800);
                assert_eq!(
                    handle
                        .window()
                        .global::<taskboard_ui_slint::Responsive>()
                        .get_current_breakpoint(),
                    taskboard_ui_slint::Breakpoint::Compact,
                    "the width push maps the compact breakpoint"
                );
                driver.set_window_size(1500, 900);
                assert_eq!(
                    handle
                        .window()
                        .global::<taskboard_ui_slint::Responsive>()
                        .get_current_breakpoint(),
                    taskboard_ui_slint::Breakpoint::Expansive,
                );

                // The mock clock advances without an event loop.
                driver.advance_time(1_000);
            },
        );
    }

    /// T-0 (r2 chunk 1) — the geometry oracle exists: the bound
    /// element reads its logical size back (window-filling region),
    /// the find-all queries address repetition instances (empty over
    /// an absent id / a single over the one labelled element).
    ///
    /// Mode-agnostic on purpose: `run` pins one `DriverOptions` per
    /// process (`#431`), so both self-tests agree with whichever
    /// merged binary hosts them via its root `HEADLESS_RENDERER`
    /// const; the geometry reads below do not depend on the
    /// renderer-name arm.
    #[test]
    fn driver_reads_element_geometry_and_queries_all_instances() {
        run(
            DriverOptions {
                headless_renderer: crate::HEADLESS_RENDERER,
            },
            |driver: &mut SlintDriver| {
                let (commands_tx, _commands_rx) = mpsc::channel(16);
                let (requests_tx, _requests_rx) = mpsc::channel(16);
                let (system_tx, system_rx) = broadcast::channel(4);
                let (signals_tx, signals_rx) = broadcast::channel(4);
                drop(system_tx);
                drop(signals_tx);
                let (_htx, health) = tokio::sync::watch::channel(
                    taskboard_ui_slint::presentation::DeliveryHealth::default(),
                );
                let handle = taskboard_ui_slint::mount(
                    Arc::new(ArcSwap::from_pointee(AppState::default())),
                    signals_rx,
                    system_rx,
                    commands_tx,
                    requests_tx,
                    UiSettings::default(),
                    health,
                    crate::support::health::detached_audio(),
                    None,
                )
                .expect("mount succeeds on the testing backend");
                // Escape the desktop Today default (chunk 10 D2): the
                // self-tests address the board region.
                handle.dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
                driver.bind(&handle);
                driver.advance_time(0);
                driver.set_window_size(1000, 800);

                // The round-3 toolbar switcher's segment and its
                // label text share the string; the region is the
                // full-width match (its width reads the window).
                let board = driver
                    .find_all_by_label("Board")
                    .into_iter()
                    .find(|el| (el.size().width - 1000.0).abs() < f32::EPSILON)
                    .expect("the board region is addressable");
                let size = board.size();
                assert_eq!(size.width, 1000.0, "the region reads its width back");
                assert!(size.height > 0.0, "the region reads a real height");
                let position = board.absolute_position();
                assert_eq!(position.x, 0.0);
                assert!(
                    position.y > 0.0,
                    "the region sits below the toolbar (window coordinates)"
                );

                assert!(
                    driver.find_all_by_id("BoardLayout::column-body").is_empty(),
                    "an absent element id finds nothing"
                );
                assert_eq!(
                    driver.find_all_by_label("Board").len(),
                    3,
                    "the find-all label query addresses every instance \
                     (region + the switcher's segment and its label)"
                );
                assert!(
                    driver
                        .find_all_by_label("Board")
                        .iter()
                        .any(super::Element::is_radio_button),
                    "the switcher's segment is a distinct radio address"
                );
            },
        );
    }

    /// T1 (atlas chunk 1) — the harness self-test for the atlas dump's
    /// addressing seams: over the mounted window, `all_elements_on`
    /// yields at least one row carrying a qualified id (`Component::
    /// element-name`, the `::` join is the structural marker) and at
    /// least one row carrying an accessible label — read through the
    /// new `id`/`label` delegation surface (labels and ids are
    /// addresses, never assertion text).
    #[test]
    fn driver_selftest_walk_yields_qualified_ids_and_labels() {
        run(
            DriverOptions {
                headless_renderer: crate::HEADLESS_RENDERER,
            },
            |driver: &mut SlintDriver| {
                let (commands_tx, _commands_rx) = mpsc::channel(16);
                let (requests_tx, _requests_rx) = mpsc::channel(16);
                let (system_tx, system_rx) = broadcast::channel(4);
                let (signals_tx, signals_rx) = broadcast::channel(4);
                drop(system_tx);
                drop(signals_tx);
                let (_htx, health) = tokio::sync::watch::channel(
                    taskboard_ui_slint::presentation::DeliveryHealth::default(),
                );
                let handle = taskboard_ui_slint::mount(
                    Arc::new(ArcSwap::from_pointee(AppState::default())),
                    signals_rx,
                    system_rx,
                    commands_tx,
                    requests_tx,
                    UiSettings::default(),
                    health,
                    crate::support::health::detached_audio(),
                    None,
                )
                .expect("mount succeeds on the testing backend");
                handle.dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
                driver.bind(&handle);
                driver.advance_time(0);

                let elements = all_elements_on(handle.window());
                assert!(
                    elements
                        .iter()
                        .any(|element| matches!(element.id(), Some(id) if id.contains("::"))),
                    "the walk yields at least one qualified-id row"
                );
                assert!(
                    elements.iter().any(|element| element.label().is_some()),
                    "the walk yields at least one labelled row"
                );
            },
        );
    }

    /// The atlas mint's role-string contract, at the lowest layer
    /// (platform-free): a minted role renders its variant name, the
    /// role-less arms render the `"none"` string — never a skip.
    #[test]
    fn role_name_renders_minted_variants_and_the_none_role() {
        assert_eq!(
            role_name(Some(i_slint_backend_testing::AccessibleRole::Button)),
            "Button",
            "a minted role renders its variant name"
        );
        assert_eq!(
            role_name(None),
            "none",
            "the role-less arm renders the none role"
        );
    }

    /// The panic-isolation seam (#1016 residue R1): a panicking job
    /// ships its payload back and the *caller's* thread resumes it —
    /// the offending test fails alone, the worker thread survives,
    /// and a follow-up job on the same process completes. The `String`
    /// payload is the typed fact (the formatted panic of the job, not
    /// the channel-teardown `&'static str` the unisolated loop
    /// produced); the content is never asserted.
    #[test]
    fn driver_job_panic_fails_the_caller_and_the_worker_survives() {
        let options = DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        };
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let () = run(options, |_driver: &mut SlintDriver| {
                panic!("{}", "the isolated job's payload");
            });
        }));
        let Err(payload) = outcome else {
            panic!("the panicking job must fail the calling thread");
        };
        assert!(
            payload.downcast_ref::<String>().is_some(),
            "the worker shipped the job's panic payload to the caller"
        );
        // The worker survived: a follow-up job still completes.
        let value = run(options, |_driver: &mut SlintDriver| 7_u32);
        assert_eq!(value, 7, "the follow-up job ran on the live worker");
    }

    /// The probe tier's font seam, pinned at the lowest layer (#1582,
    /// plan D4): after `run` has initialized the driver, the theme's
    /// two family names are members of Slint's shared font collection
    /// — the bundled faces are registered process-wide, on every
    /// machine, without consulting a rendered pixel. A typed registry
    /// fact only.
    #[test]
    fn the_probe_driver_registers_the_bundled_faces() {
        run(
            DriverOptions {
                headless_renderer: crate::HEADLESS_RENDERER,
            },
            |_driver: &mut SlintDriver| {
                let mut collection = slint::fontique_011::shared_collection();
                let registered: std::collections::HashSet<&str> =
                    collection.family_names().collect();
                assert!(
                    registered.contains("Inter"),
                    "the bundled Inter faces must be registered in the shared collection"
                );
                assert!(
                    registered.contains("JetBrains Mono"),
                    "the bundled JetBrains Mono face must be registered in the shared collection"
                );
            },
        );
    }

    /// #1838's behavioural pin: `find_all_by_id` reports ONE entry
    /// per real instance. The count 4 is the task-detail cell
    /// grammar's pinned fact (`board_basics_and_geometry_journeys.rs`
    /// asserts the same 4 through position-deduped spots), borrowed
    /// here as the fixture's known truth; the test's SUBJECT is the
    /// driver, so a grammar change to 5 cells fails this test loudly
    /// and is re-derived then. The staging is the journey harness's
    /// own (`run_journey` + `press` — the keymap stroke path the
    /// journey's fact is pinned against; raw `dispatch_action` does
    /// not drive the focus engine, measured in #1838's staging round:
    /// the view precondition read Today, never `TaskDetail`). GREEN by
    /// construction before and after the #1838 query fix
    /// (`dedupe_instances` masks the traversal multiplicity) — a
    /// characterization guard at the Slint-upgrade boundary
    /// (`docs/testing_strategy.org` §7); the census
    /// (`the_slintdriver_id_query_is_single_descendants`) is the
    /// RED-first leg.
    #[test]
    fn find_all_by_id_reports_one_entry_per_instance() {
        let (_fixture, state) = crate::support::fixture::golden_state();
        crate::support::harness::run_journey(state, move |harness| {
            // The board_basics task-detail staging
            // (`board_basics_and_geometry_journeys.rs`): the regular
            // width, NavFocusDown, TaskEdit, one mock pass — the
            // detail view's four closed cells.
            harness.driver.set_window_size(1000, 900);
            harness.press(taskboard_ui_slint::actions::ActionId::NavFocusDown);
            harness.press(taskboard_ui_slint::actions::ActionId::TaskEdit);
            harness.driver.advance_time(0);
            assert_eq!(
                harness.handle.window().get_current_view(),
                taskboard_ui_slint::View::TaskDetail,
                "the board_basics staging reached the task detail"
            );
            let spots: Vec<(f32, f32)> = harness
                .driver
                .find_all_by_id("LabeledValueRow::cell-touch")
                .iter()
                .map(|el| {
                    let p = el.absolute_position();
                    (p.x, p.y)
                })
                .collect();
            assert_eq!(
                spots.len(),
                4,
                "the id query reports one entry per instance"
            );
            let mut distinct = spots.clone();
            distinct.sort_by(|a, b| a.partial_cmp(b).expect("no NaN positions"));
            distinct.dedup();
            assert_eq!(
                distinct.len(),
                spots.len(),
                "the reported instances sit at pairwise-distinct positions"
            );
        });
    }

    /// The structural pins' shared span extraction: finds `marker` in
    /// `source` and walks the body brace-balanced (the marker's
    /// trailing ` {` opens the fn body), returning the span up to the
    /// matching close brace. The markers carry the trailing ` {` so
    /// the doc mentions and trait declarations never match.
    fn fn_body_after_marker<'a>(source: &'a str, marker: &str) -> &'a str {
        let start = source
            .find(marker)
            .expect("the pinned fn's body is present");
        let body = &source[start + marker.len()..];
        let mut depth = 1usize;
        let end = body
            .char_indices()
            .find(|(_, ch)| {
                match ch {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                depth == 0
            })
            .map(|(i, _)| i)
            .expect("the impl body's braces balance");
        &body[..end]
    }

    /// #1838's structural pin: the `find_all_by_id` impl body carries
    /// ONE descendants instruction — `from_root` already seeds
    /// `MatchDescendants` (backend `search_api.rs`), so the stacked
    /// second `.match_descendants()` this fn carried until #1838
    /// re-walked every node once per strict ancestor (the
    /// ancestor-depth duplication; the #373 11x lesson's true
    /// mechanism). The marker carries the trailing ` {` so the trait
    /// declaration — which ends in `;` — never matches (the helper's
    /// law). Self-scan of the file's own text is the
    /// `harness_selftest` precedent; file-read only — no platform
    /// init, so the scan runs once per declaring binary.
    #[test]
    fn the_slintdriver_id_query_is_single_descendants() {
        let source = std::fs::read_to_string(format!(
            "{}/tests/support/driver.rs",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("the driver source reads");
        assert!(
            !fn_body_after_marker(
                &source,
                "fn find_all_by_id(&self, id: &str) -> Vec<Element> {",
            )
            .contains(".match_descendants()"),
            "the id query's chain carries no stacked descendants match \
             (from_root already matches all descendants)"
        );
    }

    /// #2139's structural pin: the `all_elements_on` body carries ONE
    /// descendants instruction — `from_root` already seeds
    /// `MatchDescendants` (backend `search_api.rs`), and a
    /// `MatchDescendants` instruction never emits the element it
    /// stands on, so the stacked second `.match_descendants()` this
    /// fn carried until #2139 walked the tree twice yet emitted only
    /// depth ≥ 2 nodes: the depth-1 elements (the `key-root` focus
    /// scope, the top-level overlay hosts) were never emitted and the
    /// atlas dump missed them. The marker carries the trailing ` {` so
    /// the doc mentions never match (the helper's law; same shape as
    /// the twin pin `the_slintdriver_id_query_is_single_descendants`).
    /// Self-scan of the file's own text is the `harness_selftest`
    /// precedent; file-read only — no platform init, so the scan runs
    /// once per declaring binary.
    #[test]
    fn the_all_elements_query_is_single_descendants() {
        let source = std::fs::read_to_string(format!(
            "{}/tests/support/driver.rs",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("the driver source reads");
        assert!(
            !fn_body_after_marker(
                &source,
                "pub fn all_elements_on<C: slint::ComponentHandle>(component: &C) -> Vec<Element> {",
            )
            .contains(".match_descendants()"),
            "the all-elements query's chain carries no stacked \
             descendants match (from_root already matches all \
             descendants)"
        );
    }
}
