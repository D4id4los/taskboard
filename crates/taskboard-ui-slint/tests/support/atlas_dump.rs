// SPDX-License-Identifier: AGPL-3.0-only

//! The layout-atlas sidecar module (#1411 chunk 1): the deterministic
//! TOML renderer and the typed parse half of the `*.geometry.toml`
//! family beside the golden corpus (dispatch plan §2.2 — normative).
//!
//! Purity seam: everything here consumes `driver::Element` reads and
//! std fmt/fs — this file never names the testing-backend crate
//! (`driver.rs` stays the churn-isolation seam), runs no async, and
//! owns no clock beyond the date stamp the regen call site passes in.
//!
//! Byte contract (dispatch plan §2.2, the determinism law): a re-run
//! over unchanged pixels produces byte-identical TOML — one fixed
//! float formatter, a documented sort order, no timestamps beyond the
//! capture date, no RNG.
//!
//! Which named instances surface in a sidecar is the id-minting rule
//! (#2284), documented normatively in `docs/testing_strategy.org` §7
//! ("The layout atlas sidecars and the id-minting rule"): the
//! mount/clip-visibility walk, the
//! `DeclaringComponent::markup-name` id mint, the first-wins
//! geometry dedupe, and the anonymous-row drop — version-bound to the
//! slint 1.18.1 pins. The corpus census tests in
//! `tests/atlas/harness_selftest.rs` pin the rule's two on-disk
//! invariants (no duplicate rect bits, the qualified-id shape).

use std::path::Path;

/// The #1462 interactive minimum in design-logical px: the app
/// window's `min-width: 480px * base-scale` / `min-height: 400px *
/// base-scale` law, read as width/scale ≥ 480 and height/scale ≥ 400.
/// `pub` so the corpus assertions re-prove the reachability law from
/// the same constants the writer used, never a copied literal.
pub const MIN_LOGICAL_WIDTH: f32 = 480.0;
pub const MIN_LOGICAL_HEIGHT: f32 = 400.0;

/// A capture cell's axis triple (the manifest header's #1462
/// semantics): the app's own base-scale multiplier and the window's
/// pixel size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axes {
    pub scale: f32,
    pub width: u32,
    pub height: u32,
}

/// The window facts the renderer derives (`logical-* = size / scale`,
/// plus the #1462 reachability law) — computed by the writer, never
/// passed in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window {
    pub logical_width: f32,
    pub logical_height: f32,
}

/// One element row's geometry in logical px.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// One atlas row: an addressed element's identity and geometry. Empty
/// `id`/`label` render as `""`; a row carrying neither is dropped by
/// the write-side rule (anonymous geometry is noise for every
/// consumer — the review template judges named things).
#[derive(Debug, Clone, PartialEq)]
pub struct AtlasElement {
    pub id: String,
    pub label: String,
    pub role: String,
    pub type_name: String,
    pub rect: Rect,
    pub opacity: f32,
}

/// One parsed sidecar document.
#[derive(Debug, Clone, PartialEq)]
pub struct Sidecar {
    pub name: String,
    pub axes: Axes,
    pub window: Window,
    pub reachable: bool,
    pub capture: String,
    pub elements: Vec<AtlasElement>,
}

/// The typed sidecar failures (the `golden_manifest::ManifestError`
/// shape): read/parse, a missing or mistyped field, an on-disk
/// anonymous row, and a rect coordinate that does not survive the
/// 3-place round trip.
#[derive(Debug, thiserror::Error)]
pub enum SidecarError {
    #[error("sidecar read failed")]
    Read(#[from] std::io::Error),
    #[error("sidecar parse failed")]
    Parse(#[from] toml_edit::TomlError),
    #[error("sidecar {name} is missing the {field} field or it is not the expected type")]
    Field { name: String, field: &'static str },
    #[error(
        "sidecar {name} element {index} has neither id nor label (the drop rule forbids anonymous rows on disk)"
    )]
    AnonymousRow { name: String, index: usize },
    #[error("sidecar {name} rect coordinate does not round-trip at the 3-place contract")]
    FloatRoundTrip { name: String },
}

/// The one float formatter of the row contract: decimal with exactly
/// three fractional places, `-0.000` normalized to `0.000` (the f32
/// sign bit would otherwise leak a distinction the parser folds back).
/// Never `Display`/`{:?}` — their shortest-repr is the drift the
/// determinism law forbids (dispatch plan §4 trap c).
#[must_use]
pub fn fmt_f32(value: f32) -> String {
    if value == 0.0 {
        return "0.000".to_owned();
    }
    format!("{value:.3}")
}

/// The header's one-place float rendering — the §2.3 worked example's
/// `scale = 1.0` / `logical-width = 1000.0` bytes. Informational
/// header facts only; the 3-place round-trip law covers rect/opacity.
/// `pub` so the corpus test re-derives expected header bytes through
/// the very fn the writer used, never a reimplemented contract.
#[must_use]
pub fn fmt_header_f32(value: f32) -> String {
    format!("{value:.1}")
}

/// Renders the sidecar document for `name` at `axes` over `elements`.
/// The rows must already be sorted (the dump's total order — the
/// renderer never re-orders, the determinism test pins the ordering).
/// Byte-identical for equal inputs.
///
/// `capture_date` is the document's one clock-derived byte, minted at
/// the regen call site (`chrono::Utc::now().date_naive()`), never
/// inside this module.
#[must_use]
pub fn render_sidecar(
    name: &str,
    axes: &Axes,
    elements: &[AtlasElement],
    capture_date: &str,
) -> String {
    use std::fmt::Write as _;

    let window = window_of(axes);
    let reachable = is_reachable(window);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# harness-generated; do not edit (the regen pass owns this file)"
    );
    let _ = writeln!(out, "name = {}", toml_string(name));
    let _ = writeln!(
        out,
        "axes = {{ scale = {}, width = {}, height = {} }}",
        fmt_header_f32(axes.scale),
        axes.width,
        axes.height
    );
    let _ = writeln!(
        out,
        "window = {{ logical-width = {}, logical-height = {} }}",
        fmt_header_f32(window.logical_width),
        fmt_header_f32(window.logical_height)
    );
    let _ = writeln!(out, "reachable = {reachable}");
    let _ = writeln!(out, "capture = {}", toml_string(capture_date));
    for element in elements {
        let _ = writeln!(out, "\n[[element]]");
        let _ = writeln!(out, "id = {}", toml_string(&element.id));
        let _ = writeln!(out, "label = {}", toml_string(&element.label));
        let _ = writeln!(out, "role = {}", toml_string(&element.role));
        let _ = writeln!(out, "type = {}", toml_string(&element.type_name));
        let _ = writeln!(
            out,
            "rect = {{ x = {}, y = {}, w = {}, h = {} }}",
            fmt_f32(element.rect.x),
            fmt_f32(element.rect.y),
            fmt_f32(element.rect.w),
            fmt_f32(element.rect.h)
        );
        let _ = writeln!(out, "opacity = {}", fmt_f32(element.opacity));
    }
    out
}

/// The design-logical window of `axes` (`logical-* = size / scale`).
fn window_of(axes: &Axes) -> Window {
    #[allow(clippy::cast_precision_loss)] // UI-scale px values
    let logical_width = axes.width as f32 / axes.scale;
    #[allow(clippy::cast_precision_loss)] // UI-scale px values
    let logical_height = axes.height as f32 / axes.scale;
    Window {
        logical_width,
        logical_height,
    }
}

/// The #1462 reachability law over a design-logical window.
fn is_reachable(window: Window) -> bool {
    window.logical_width >= MIN_LOGICAL_WIDTH && window.logical_height >= MIN_LOGICAL_HEIGHT
}

/// Writes `rendered` to `path` — plain `std::fs::write`, no lock:
/// per-golden files under nextest's process-per-test model share
/// nothing (the manifest's lock covers its one shared file only).
///
/// # Errors
///
/// The path is unwritable (`SidecarError::Read` at the read half).
pub fn write_sidecar(path: &Path, rendered: &str) -> std::io::Result<()> {
    std::fs::write(path, rendered)
}

/// Reads and parses one sidecar (the corpus tests' entry point).
///
/// # Errors
///
/// An unreadable file is [`SidecarError::Read`]; everything else is
/// [`parse_sidecar`]'s contract.
pub fn read_sidecar(path: &Path) -> Result<Sidecar, SidecarError> {
    let text = std::fs::read_to_string(path)?;
    parse_sidecar(&text)
}

/// Parses sidecar text into its typed document. Total over the
/// committed corpus: a missing/mistyped header field is
/// [`SidecarError::Field`], an on-disk anonymous row is
/// [`SidecarError::AnonymousRow`] (the drop rule is a write-side
/// filter; a row that slipped through is a typed failure, not a
/// silent skip), a rect coordinate that does not survive the 3-place
/// round trip is [`SidecarError::FloatRoundTrip`].
///
/// # Errors
///
/// Every disagreement is a distinct [`SidecarError`] variant.
pub fn parse_sidecar(text: &str) -> Result<Sidecar, SidecarError> {
    let doc = text.parse::<toml_edit::DocumentMut>()?;
    let root = doc.as_table();
    let name = root
        .get("name")
        .and_then(toml_edit::Item::as_str)
        .map_or_else(|| UNNAMED.to_owned(), str::to_owned);
    let field = |field: &'static str| SidecarError::Field {
        name: name.clone(),
        field,
    };
    let (axes, window, reachable, capture) = parse_header(root, &field)?;
    let elements = parse_rows(root, &name, &field)?;

    Ok(Sidecar {
        name,
        axes,
        window,
        reachable,
        capture,
        elements,
    })
}

/// The header half of [`parse_sidecar`]: `axes`, the derived-shape
/// `window` facts as committed, `reachable`, and `capture`.
fn parse_header(
    root: &toml_edit::Table,
    field: &impl Fn(&'static str) -> SidecarError,
) -> Result<(Axes, Window, bool, String), SidecarError> {
    let axes_table = root
        .get("axes")
        .and_then(toml_edit::Item::as_inline_table)
        .ok_or_else(|| field("axes"))?;
    let scale = axes_table
        .get("scale")
        .and_then(toml_edit::Value::as_float)
        .ok_or_else(|| field("scale"))?;
    let width = axes_table
        .get("width")
        .and_then(toml_edit::Value::as_integer)
        .and_then(|value| u32::try_from(value).ok())
        .ok_or_else(|| field("width"))?;
    let height = axes_table
        .get("height")
        .and_then(toml_edit::Value::as_integer)
        .and_then(|value| u32::try_from(value).ok())
        .ok_or_else(|| field("height"))?;

    let window_table = root
        .get("window")
        .and_then(toml_edit::Item::as_inline_table)
        .ok_or_else(|| field("window"))?;
    let logical_width = window_table
        .get("logical-width")
        .and_then(toml_edit::Value::as_float)
        .ok_or_else(|| field("logical-width"))?;
    let logical_height = window_table
        .get("logical-height")
        .and_then(toml_edit::Value::as_float)
        .ok_or_else(|| field("logical-height"))?;

    let reachable = root
        .get("reachable")
        .and_then(toml_edit::Item::as_bool)
        .ok_or_else(|| field("reachable"))?;
    let capture = root
        .get("capture")
        .and_then(toml_edit::Item::as_str)
        .ok_or_else(|| field("capture"))?
        .to_owned();

    let axes = Axes {
        scale: f32_of(scale),
        width,
        height,
    };
    let window = Window {
        logical_width: f32_of(logical_width),
        logical_height: f32_of(logical_height),
    };
    Ok((axes, window, reachable, capture))
}

/// The rows half of [`parse_sidecar`]: every `[[element]]` table
/// minted to an [`AtlasElement`], the on-disk anonymous row rejected.
fn parse_rows(
    root: &toml_edit::Table,
    name: &str,
    field: &impl Fn(&'static str) -> SidecarError,
) -> Result<Vec<AtlasElement>, SidecarError> {
    let mut elements = Vec::new();
    for (index, table) in root
        .get("element")
        .and_then(toml_edit::Item::as_array_of_tables)
        .map(|array| array.iter().collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .enumerate()
    {
        let id = table
            .get("id")
            .and_then(toml_edit::Item::as_str)
            .ok_or_else(|| field("id"))?
            .to_owned();
        let label = table
            .get("label")
            .and_then(toml_edit::Item::as_str)
            .ok_or_else(|| field("label"))?
            .to_owned();
        if id.is_empty() && label.is_empty() {
            return Err(SidecarError::AnonymousRow {
                name: name.to_owned(),
                index,
            });
        }
        let role = table
            .get("role")
            .and_then(toml_edit::Item::as_str)
            .ok_or_else(|| field("role"))?
            .to_owned();
        let type_name = table
            .get("type")
            .and_then(toml_edit::Item::as_str)
            .ok_or_else(|| field("type"))?
            .to_owned();
        let rect_table = table
            .get("rect")
            .and_then(toml_edit::Item::as_inline_table)
            .ok_or_else(|| field("rect"))?;
        let rect = Rect {
            x: rect_coord(rect_table, "x", name)?,
            y: rect_coord(rect_table, "y", name)?,
            w: rect_coord(rect_table, "w", name)?,
            h: rect_coord(rect_table, "h", name)?,
        };
        let opacity = f32_of(
            table
                .get("opacity")
                .and_then(toml_edit::Item::as_float)
                .ok_or_else(|| field("opacity"))?,
        );
        elements.push(AtlasElement {
            id,
            label,
            role,
            type_name,
            rect,
            opacity,
        });
    }
    Ok(elements)
}

/// `f64` → `f32` for values the writer rendered from f32 (the
/// deliberate narrowing; f32 is the sidecar's float type, axis scales
/// are half-steps, widths are integers).
#[allow(clippy::cast_possible_truncation)] // deliberate: f32 is the sidecar's float type
fn f32_of(value: f64) -> f32 {
    value as f32
}

/// One rect coordinate: read, narrowed to the sidecar's f32, and
/// checked against the write contract (the 3-place render must parse
/// back exactly — a committed coordinate that would not re-render
/// byte-identically is a typed failure, not silently kept).
#[allow(clippy::cast_possible_truncation)] // deliberate: f32 is the sidecar's float type
fn rect_coord(
    table: &toml_edit::InlineTable,
    field: &'static str,
    name: &str,
) -> Result<f32, SidecarError> {
    let raw = table
        .get(field)
        .and_then(toml_edit::Value::as_float)
        .ok_or_else(|| SidecarError::Field {
            name: name.to_owned(),
            field,
        })?;
    let value = raw as f32;
    #[allow(clippy::float_cmp)] // exact equality is the point (the settle loop's precedent)
    if fmt_f32(value)
        .parse::<f32>()
        .is_ok_and(|parsed| parsed == value)
    {
        Ok(value)
    } else {
        Err(SidecarError::FloatRoundTrip {
            name: name.to_owned(),
        })
    }
}

/// A TOML string literal rendered by the pinned `toml_edit` encoder —
/// quoting and escaping stay its contract, never hand-rolled.
fn toml_string(value: &str) -> String {
    toml_edit::Value::from(value).to_string()
}

/// The typed corpus-verification failures of the sidecar family (the
/// `golden_manifest::CorpusError` shape, scoped to PNG↔sidecar).
#[derive(Debug, thiserror::Error)]
pub enum AtlasCorpusError {
    #[error("sidecar with no PNG: {0}")]
    OrphanSidecar(String),
}

/// Verifies the sidecar family against the committed PNG stems: every
/// sidecar stem must carry its PNG (the half-present pair is the typed
/// failure). PNGs without sidecars are the non-atlas corpus state, not
/// an error here — the caller logs the count. The atlas tier's own
/// tightening lives in chunk 2's
/// `every_atlas_primary_cell_commits_a_reachable_sidecar_pair`, which
/// enumerates the explicit cell list; this verifier stays the typed
/// orphan backstop over the whole corpus.
///
/// # Errors
///
/// A sidecar stem with no PNG is [`AtlasCorpusError::OrphanSidecar`].
pub fn verify_sidecar_corpus(
    png_stems: &[String],
    sidecar_stems: &[String],
) -> Result<(), AtlasCorpusError> {
    let pngs: std::collections::BTreeSet<&str> = png_stems.iter().map(String::as_str).collect();
    sidecar_stems
        .iter()
        .find(|stem| !pngs.contains(stem.as_str()))
        .map_or(Ok(()), |stem| {
            Err(AtlasCorpusError::OrphanSidecar((**stem).to_owned()))
        })
}

/// The parse-side name fallback (the manifest's `<unnamed>` shape):
/// row-level errors reference the sidecar's own `name` field, which a
/// malformed header may not carry.
const UNNAMED: &str = "<unnamed>";

/// The atlas dump over any mounted component — the ONLY public row
/// producer. Every visible element the driver's walk yields (the
/// backend visits visible items only, so the dump sees the mounted,
/// visible tree exactly), minted to rows, anonymous rows (neither id
/// nor label) dropped, sorted by the sidecar total order. The renderer
/// takes the rows as already sorted.
///
/// Dedupe runs BEFORE the mint: the walk's geometry-bits identity (the
/// `find_all_by_id` dedupe) collapses genuinely coincident elements —
/// accepted, never re-widened (#373's lesson); since #2139 the walk
/// itself yields each element once, so the stacked spelling's
/// per-ancestor duplicates no longer exist.
#[must_use]
pub fn dump_sorted<C: slint::ComponentHandle>(component: &C) -> Vec<AtlasElement> {
    let mut rows: Vec<AtlasElement> = super::driver::all_elements_on(component)
        .iter()
        .map(mint_row)
        .filter(|row| !(row.id.is_empty() && row.label.is_empty()))
        .collect();
    rows.sort_by(row_order);
    rows
}

/// Mints one row from the element's reads: addresses become `""` when
/// the backend carries none, and the role string comes from the
/// driver's naming seam (role-less elements render `"none"` — never a
/// skip; dispatch plan §4 trap b).
fn mint_row(element: &super::driver::Element) -> AtlasElement {
    let position = element.absolute_position();
    let size = element.size();
    AtlasElement {
        id: element.id().unwrap_or_default(),
        label: element.label().unwrap_or_default(),
        role: super::driver::role_name(element.accessible_role()),
        type_name: element.type_name().unwrap_or_default(),
        rect: Rect {
            x: position.x,
            y: position.y,
            w: size.width,
            h: size.height,
        },
        opacity: element.opacity(),
    }
}

/// The sidecar sort order: `(id, label, rect geometry bits)`. Bits,
/// not floats — ±0.0 order identically and layout values are finite,
/// so the order is total without NaN fast-paths.
fn row_order(a: &AtlasElement, b: &AtlasElement) -> std::cmp::Ordering {
    (
        a.id.as_str(),
        a.label.as_str(),
        a.rect.x.to_bits(),
        a.rect.y.to_bits(),
        a.rect.w.to_bits(),
        a.rect.h.to_bits(),
    )
        .cmp(&(
            b.id.as_str(),
            b.label.as_str(),
            b.rect.x.to_bits(),
            b.rect.y.to_bits(),
            b.rect.w.to_bits(),
            b.rect.h.to_bits(),
        ))
}

/// The dump's sortedness contract, as a predicate — the determinism
/// pin's oracle over any row slice.
#[must_use]
pub fn is_sorted_by_sidecar_order(rows: &[AtlasElement]) -> bool {
    rows.windows(2)
        .all(|pair| row_order(&pair[0], &pair[1]) != std::cmp::Ordering::Greater)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T3 — the formatter's round-trip law over the representative
    /// value set (§2.3), plus the minus-zero normalization pin.
    #[test]
    fn the_float_formatter_round_trips() {
        for value in [0.0_f32, 0.5, 1.0, 24.0, 0.001, 1234.567, -0.0] {
            let rendered = fmt_f32(value);
            #[allow(clippy::float_cmp)] // exact equality is the point
            {
                assert_eq!(
                    rendered.parse::<f32>().ok(),
                    Some(value),
                    "{value} survives the 3-place round trip"
                );
            }
        }
        assert_eq!(fmt_f32(-0.0), "0.000", "minus zero renders normalized");
        assert_eq!(fmt_f32(0.0), "0.000");
    }

    /// T4 — the renderer reproduces the documented byte block exactly
    /// (the format is the deliverable; the plan's worked example is
    /// the oracle). Rows arrive already sorted (the dump's contract);
    /// the renderer never re-orders.
    #[test]
    fn the_sidecar_renderer_produces_the_documented_bytes() {
        let axes = Axes {
            scale: 1.0,
            width: 1000,
            height: 900,
        };
        let elements = vec![
            AtlasElement {
                id: "TaskCard::root".to_owned(),
                label: "Write plan".to_owned(),
                role: "Button".to_owned(),
                type_name: "TaskCard".to_owned(),
                rect: Rect {
                    x: 24.0,
                    y: 64.0,
                    w: 300.0,
                    h: 512.0,
                },
                opacity: 1.0,
            },
            AtlasElement {
                id: String::new(),
                label: "Board".to_owned(),
                role: "none".to_owned(),
                type_name: "BoardTile".to_owned(),
                rect: Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 600.0,
                    h: 900.0,
                },
                opacity: 1.0,
            },
        ];
        let rendered = render_sidecar("board-1.0-1000", &axes, &elements, "2026-12-12");
        let documented = r#"# harness-generated; do not edit (the regen pass owns this file)
name = "board-1.0-1000"
axes = { scale = 1.0, width = 1000, height = 900 }
window = { logical-width = 1000.0, logical-height = 900.0 }
reachable = true
capture = "2026-12-12"

[[element]]
id = "TaskCard::root"
label = "Write plan"
role = "Button"
type = "TaskCard"
rect = { x = 24.000, y = 64.000, w = 300.000, h = 512.000 }
opacity = 1.000

[[element]]
id = ""
label = "Board"
role = "none"
type = "BoardTile"
rect = { x = 0.000, y = 0.000, w = 600.000, h = 900.000 }
opacity = 1.000
"#;
        assert_eq!(rendered, documented, "the documented bytes, verbatim");
    }

    /// T5 — every disagreement is a typed variant (the
    /// `every_disagreement_is_typed` shape): a missing/mistyped field,
    /// an on-disk anonymous row, and a rect coordinate that does not
    /// survive the 3-place round trip.
    #[test]
    fn sidecar_parse_errors_are_typed() {
        let header = "\
name = \"probe\"
axes = { scale = 1.0, width = 100, height = 100 }
window = { logical-width = 100.0, logical-height = 100.0 }
reachable = true
capture = \"2026-12-12\"
";

        // Malformed TOML is the parse variant.
        assert!(matches!(
            parse_sidecar("not toml [["),
            Err(SidecarError::Parse(_))
        ));

        // A missing header field is the field variant naming it.
        let missing_reachable = header.replace("reachable = true\n", "");
        assert!(matches!(
            parse_sidecar(&missing_reachable),
            Err(SidecarError::Field {
                field: "reachable",
                ..
            })
        ));

        // An on-disk anonymous row is the typed anonymous-row failure.
        let anonymous = format!(
            "{header}\n[[element]]\nid = \"\"\nlabel = \"\"\nrole = \"none\"\ntype = \"Box\"\n\
             rect = {{ x = 0.000, y = 0.000, w = 1.000, h = 1.000 }}\nopacity = 1.000\n"
        );
        assert!(matches!(
            parse_sidecar(&anonymous),
            Err(SidecarError::AnonymousRow { index: 0, .. })
        ));

        // A rect coordinate with more than 3 significant decimals does
        // not survive the round trip.
        let lossy = format!(
            "{header}\n[[element]]\nid = \"Probe::el\"\nlabel = \"Probe\"\nrole = \"Button\"\n\
             type = \"Probe\"\nrect = {{ x = 0.1234, y = 0.000, w = 1.000, h = 1.000 }}\nopacity = 1.000\n"
        );
        assert!(matches!(
            parse_sidecar(&lossy),
            Err(SidecarError::FloatRoundTrip { .. })
        ));

        // The happy path parses into the typed document.
        let good = format!(
            "{header}\n[[element]]\nid = \"Probe::el\"\nlabel = \"Probe\"\nrole = \"Button\"\n\
             type = \"Probe\"\nrect = {{ x = 24.000, y = 64.000, w = 300.000, h = 512.000 }}\nopacity = 1.000\n"
        );
        let parsed = parse_sidecar(&good).expect("the well-formed sidecar parses");
        assert_eq!(parsed.name, "probe");
        assert_eq!(
            parsed.axes,
            Axes {
                scale: 1.0,
                width: 100,
                height: 100
            }
        );
        assert!(parsed.reachable);
        assert_eq!(parsed.elements.len(), 1);
        #[allow(clippy::float_cmp)] // exact equality is the point
        {
            assert_eq!(parsed.elements[0].rect.w, 300.0);
        }
    }

    /// T6's pure half — the corpus verifier's own pin (the settle
    /// guard's fixture-pin rationale): the typed orphan failure must
    /// fire even while the live corpus test can only walk the green
    /// path over the sidecar-empty chunk-1 corpus.
    #[test]
    fn sidecar_corpus_verification_rejects_orphans_and_accepts_pairs() {
        let pngs = vec!["board-1.0-1000".to_owned(), "today-1.0-1000".to_owned()];
        // Green: a sidecar stem that carries its PNG, and the empty
        // sidecar set (the chunk-1 corpus state).
        assert!(
            verify_sidecar_corpus(&pngs, &[pngs[0].clone()]).is_ok(),
            "a paired sidecar stem is accepted"
        );
        assert!(
            verify_sidecar_corpus(&pngs, &[]).is_ok(),
            "the sidecar-empty corpus is accepted"
        );
        // Red: a sidecar stem with no PNG is the typed half-present
        // failure naming the orphan.
        assert!(matches!(
            verify_sidecar_corpus(&pngs, &["ghost-1.0-1000".to_owned()]),
            Err(AtlasCorpusError::OrphanSidecar(ref stem)) if stem == "ghost-1.0-1000"
        ));
    }
}
