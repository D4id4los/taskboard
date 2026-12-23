// SPDX-License-Identifier: AGPL-3.0-only

//! The settings view's text-channel census (#2152): every model-backed
//! text field of the settings form rides the `initial-text:` mirror
//! channel (the #2118 widget re-seed; the recur/due editors' shipped
//! idiom) — NO `text <=> SettingsModel.*` two-way binding may exist in
//! `ui/views/settings-view.slint`. The two-way shape carried a
//! write-through hazard: the `TextField` `init` seeds its empty
//! `initial-text` into the buffer, and a two-way binding lands that
//! write IN the model global at every instantiation (the r3 D20a
//! clobber the mount pass had to compensate). With the fields on the
//! mirror channel the init write cannot reach the model, so the D20a
//! site class is retired structurally — this census is the law.
//!
//! The two survivors of the `text <=>` count are the wrapper-internal
//! buffer aliases — `LabeledField`'s `text <=> root.text` and
//! `GeneralField`'s twin — composition-local buffer bridges that never
//! touch a model global (the `TippedField` precedent,
//! `ui/widgets/tipped-field.slint` `text <=> field.text`). They carry
//! the commit path's buffer read and the password field's click-time
//! read; the census keeps them named so a deletion is an on-purpose
//! edit too.
//!
//! Scope: the census votes on `text <=>` statements only (the
//! left-hand token is `text`) — the scroll host's
//! `content-y <=> SettingsScrollFacts.viewport-y` viewport mirror is a
//! different channel (no text buffer, no init seed), outside this law.
//!
//! On-purpose-update discipline (the seam-inventory rule): a future
//! legitimate composition-local two-way text binding in this view
//! edits this census deliberately — the survivor count AND this doc,
//! with the reason in the commit body. Never a relaxation, never a
//! silent bump.
//!
//! Source-scan, not compiler introspection — the shared `source_scan`
//! module (the sibling `severing_census` technique); no copied
//! scanner code.

use crate::source_scan::{Blanked, declared_components};

/// The statement range holding byte offset `pos`: between the nearest
/// statement boundary (`;`, `{`, `}`) before and after, exclusive at
/// both ends — a property binding is exactly one such statement.
fn statement_of(src: &Blanked, pos: usize) -> std::ops::Range<usize> {
    let bytes = src.text.as_bytes();
    let start = bytes[..pos]
        .iter()
        .rposition(|&b| matches!(b, b';' | b'{' | b'}'))
        .map_or(0, |i| i + 1);
    let end = bytes[pos..]
        .iter()
        .position(|&b| matches!(b, b';' | b'{' | b'}'))
        .map_or(src.text.len(), |i| pos + i);
    start..end
}

/// 1-based line of a byte offset (failure messages address the fixer).
fn line_of(src: &Blanked, pos: usize) -> usize {
    src.text[..pos].bytes().filter(|&b| b == b'\n').count() + 1
}

/// #2152's law, three asserts over the blanked settings view source:
/// (a) zero `text <=>` statements name `SettingsModel`; (b) total
/// `text <=>` statements == 2 (the two wrapper-internal buffer
/// aliases); (c) both wrapper bodies declare the mirror-channel
/// pass-through (`in property <string> initial-text;`), so the call
/// sites bind `initial-text:` and the pushed value reaches the inner
/// field.
#[test]
fn the_settings_view_binds_no_model_text_two_way() {
    let src = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("ui")
            .join("views")
            .join("settings-view.slint"),
    )
    .expect("the settings view source is readable");
    let blanked = Blanked::blank(&src);

    // (a) + (b): every `text <=>` statement votes (the token before
    // `<=>` is `text`); a statement naming `SettingsModel` is a
    // model-backed two-way text binding (the retired write-through
    // class).
    let tokens = blanked.tokens(0..blanked.text.len());
    let mut model_two_ways: Vec<(usize, String)> = Vec::new();
    let mut total_text_two_ways = 0usize;
    for (idx, (pos, token)) in tokens.iter().enumerate() {
        if *token != "<=>" || idx == 0 || tokens[idx - 1].1 != "text" {
            continue;
        }
        total_text_two_ways += 1;
        let stmt = statement_of(&blanked, *pos);
        let stmt_tokens = blanked.tokens(stmt);
        if stmt_tokens.iter().any(|(_, t)| *t == "SettingsModel") {
            let target = stmt_tokens
                .iter()
                .skip_while(|(_, t)| *t != "<=>")
                .nth(1)
                .map_or_else(|| "<unparsed>".to_owned(), |(_, t)| (*t).to_owned());
            model_two_ways.push((line_of(&blanked, *pos), target));
        }
    }

    // (c): both wrappers declare the pass-through the call sites
    // bind (the forward itself is composition plumbing — the census
    // pins the declared channel, the revisit journey pins the paint).
    let components = declared_components(&blanked);
    let missing_channel: Vec<&str> = ["LabeledField", "GeneralField"]
        .into_iter()
        .filter(|wrapper| {
            components
                .iter()
                .find(|c| c.name == *wrapper)
                .is_none_or(|c| {
                    let body = blanked.tokens(c.body_open + 1..c.body_end);
                    !body.windows(4).any(|w| {
                        w[0].1 == "in"
                            && w[1].1 == "property"
                            && w[2].1 == "string"
                            && w[3].1 == "initial-text"
                    })
                })
        })
        .collect();

    let mut findings: Vec<String> = Vec::new();
    if !model_two_ways.is_empty() {
        findings.push(format!(
            "(a) {} `text <=>` statement(s) name SettingsModel (the law: 0): {:?}",
            model_two_ways.len(),
            model_two_ways
        ));
    }
    if total_text_two_ways != 2 {
        findings.push(format!(
            "(b) total `text <=>` statements is {total_text_two_ways} (the law: 2 — the \
             wrapper-internal buffer aliases)"
        ));
    }
    if !missing_channel.is_empty() {
        findings.push(format!(
            "(c) wrapper(s) missing the `in property <string> initial-text` mirror \
             channel (the law: both declare it): {missing_channel:?}"
        ));
    }
    assert!(
        findings.is_empty(),
        "the settings view's text-channel law (#2152) is violated:\n{}",
        findings.join("\n")
    );
}
