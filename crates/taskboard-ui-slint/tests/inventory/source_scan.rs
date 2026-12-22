// SPDX-License-Identifier: AGPL-3.0-only

//! The structural Slint source scanner shared by the inventory
//! members (`view_mount_inventory`, `severing_census`): a comment- and
//! string-blanked view of a source with brace-depth tracking, so
//! `//`-in-strings and interpolated labels cannot desync structural
//! matching, plus the component-declaration helpers both inventories
//! read. Promoted verbatim from `view_mount_inventory` (chunk E1,
//! #1252) — the census reuses the identical technique.

use std::ops::Range;

/// A source blanked for structural scanning: line and block comments
/// and every character inside string literals (including `\{…}`
/// interpolations and escaped quotes) become spaces, so `//`-in-string
/// and braces in labels cannot desync the scanner. `depth` is
/// byte-indexed (one entry per byte of `text`, multi-byte characters
/// included): `depth[i]` is the number of open braces strictly before
/// byte offset `i`.
pub(crate) struct Blanked {
    pub(crate) text: String,
    pub(crate) depth: Vec<usize>,
}

impl Blanked {
    pub(crate) fn blank(src: &str) -> Self {
        let mut text = String::with_capacity(src.len());
        // One depth entry per byte, so consumers can index `depth`
        // with byte offsets from `text` (multi-byte characters in
        // comments and labels would otherwise shift every later
        // offset).
        let mut depth = Vec::with_capacity(src.len());
        let mut d = 0usize;
        let mut chars = src.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '/' && chars.peek() == Some(&'/') {
                // Line comment: blank to end of line (newline kept).
                text.push(' ');
                depth.push(d);
                for n in chars.by_ref() {
                    if n == '\n' {
                        text.push('\n');
                        depth.push(d);
                        break;
                    }
                    text.push(' ');
                    depth.push(d);
                }
                continue;
            }
            if c == '/' && chars.peek() == Some(&'*') {
                // Block comment: blank to the closing `*/` (the first
                // one; newlines kept) — a commented-out line must not
                // vote any more than a line-commented one.
                text.push(' ');
                depth.push(d);
                chars.next();
                text.push(' ');
                depth.push(d);
                let mut prev = '*';
                for n in chars.by_ref() {
                    if n == '\n' {
                        text.push('\n');
                    } else {
                        text.push(' ');
                    }
                    depth.push(d);
                    if prev == '*' && n == '/' {
                        break;
                    }
                    prev = n;
                }
                continue;
            }
            if c == '"' {
                // String literal: quote chars kept, contents blanked.
                text.push(c);
                depth.push(d);
                let mut escaped = false;
                for taken in chars.by_ref() {
                    // Escaped characters are kept verbatim (they may
                    // be multi-byte); everything else is blanked to a
                    // one-byte space. Depth follows the *text's* bytes.
                    let kept = escaped || taken == '"';
                    text.push(if kept { taken } else { ' ' });
                    for _ in 0..(if kept { taken.len_utf8() } else { 1 }) {
                        depth.push(d);
                    }
                    if escaped {
                        escaped = false;
                    } else if taken == '\\' {
                        escaped = true;
                    } else if taken == '"' {
                        break;
                    }
                }
                continue;
            }
            text.push(c);
            for _ in 0..c.len_utf8() {
                depth.push(d);
            }
            if c == '{' {
                d += 1;
            } else if c == '}' {
                d = d.saturating_sub(1);
            }
        }
        Self { text, depth }
    }

    /// The body range of the balanced block opened at byte offset
    /// `open` (a `{`): strictly between the braces. At the matching
    /// `}`, the recorded depth is still one past `open`'s (the
    /// decrement happens after the byte).
    pub(crate) fn body(&self, open: usize) -> Option<Range<usize>> {
        let outer = self.depth.get(open)?.checked_add(1)?;
        let mut i = open + 1;
        while i < self.text.len() {
            if self.text[i..].starts_with('}') && self.depth[i] == outer {
                return Some(open + 1..i);
            }
            i += 1;
        }
        None
    }

    /// Word runs (`[A-Za-z0-9_-]+`, identifier-style) plus the
    /// operator tokens the forwarding check reads (`=>`, `<=>`,
    /// parentheses), as (start, &str), in order. Other punctuation is
    /// skipped.
    pub(crate) fn tokens(&self, range: Range<usize>) -> Vec<(usize, &str)> {
        let bytes = self.text.as_bytes();
        let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
        let mut out = Vec::new();
        let mut i = range.start;
        while i < range.end {
            if is_word(bytes[i]) {
                let start = i;
                while i < range.end && is_word(bytes[i]) {
                    i += 1;
                }
                out.push((start, &self.text[start..i]));
            } else if self.text[i..].starts_with("<=>") {
                out.push((i, "<=>"));
                i += 3;
            } else if self.text[i..].starts_with("=>") {
                out.push((i, "=>"));
                i += 2;
            } else if bytes[i] == b'(' || bytes[i] == b')' {
                out.push((i, &self.text[i..=i]));
                i += 1;
            } else {
                i += 1;
            }
        }
        out
    }
}

/// A component declaration: name and its body's byte range.
pub(crate) struct ComponentDecl {
    pub(crate) name: String,
    pub(crate) name_start: usize,
    pub(crate) body_open: usize,
    pub(crate) body_end: usize,
}

/// Every component declared in a blanked source (any component body
/// may host instantiation sites, exported or not).
pub(crate) fn declared_components(src: &Blanked) -> Vec<ComponentDecl> {
    let mut out = Vec::new();
    for (start, token) in src.tokens(0..src.text.len()) {
        if token != "component" || src.depth[start] != 0 {
            continue;
        }
        let Some((name_start, name)) = src
            .tokens(start + token.len()..src.text.len())
            .into_iter()
            .next()
        else {
            continue;
        };
        // The body's opening brace: the first `{` after the name
        // (the `inherits` clause holds no braces).
        let Some(open) =
            (name_start + name.len()..src.text.len()).find(|&i| src.text[i..].starts_with('{'))
        else {
            continue;
        };
        if src.depth[open] != 0 {
            continue;
        }
        let Some(body) = src.body(open) else { continue };
        out.push(ComponentDecl {
            name: name.to_owned(),
            name_start,
            body_open: open,
            body_end: body.end,
        });
    }
    out
}

/// Whether a component declaration is exported: `export` appears in
/// the tokens just before the component keyword (the gap also holds
/// nothing else — `export component` is the only legal prefix).
pub(crate) fn is_exported(src: &Blanked, comp: &ComponentDecl) -> bool {
    let gap_start = comp.name_start.saturating_sub("export component ".len());
    src.tokens(gap_start..comp.name_start)
        .iter()
        .any(|(_, t)| *t == "export")
}

/// A hover-only `TouchArea` declared after a sibling subtree holding
/// an `IconButton` inside the same container (#1710, OBS-7).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct HoverTouchOrderViolation {
    pub(crate) touch_line: usize,
    pub(crate) icon_subtree_line: usize,
}

/// 1-based line number of a byte offset in `text`.
fn line_of(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())]
        .bytes()
        .filter(|&b| b == b'\n')
        .count()
        + 1
}

/// Whether the header slice immediately before a child `{` introduces
/// a Slint element instantiation, returning its element type name.
/// Rejects handler/function/type-definition blocks (`=>`, `->`,
/// `function`, `callback`, `struct`, `enum`, `global`).
fn child_element_type(src: &Blanked, header: Range<usize>) -> Option<&str> {
    let bytes = src.text.as_bytes();
    // Narrow to the statement tail after the last `;` or `}` in header.
    let tail_start = (header.start..header.end)
        .rev()
        .find(|&i| bytes[i] == b';' || bytes[i] == b'}')
        .map_or(header.start, |i| i + 1);
    let tokens = src.tokens(tail_start..header.end);
    let &(_, last) = tokens.last()?;
    if !last.as_bytes().first().is_some_and(u8::is_ascii_uppercase) {
        return None;
    }
    if tokens.iter().any(|&(_, t)| {
        matches!(
            t,
            "=>" | "function" | "callback" | "struct" | "enum" | "global"
        )
    }) {
        return None;
    }
    // `-> ReturnType {` on a function signature has `->` before the type.
    if src.text[tail_start..header.end].contains("->") {
        return None;
    }
    Some(last)
}

/// Whether a `TouchArea` body has no pointer-activation callbacks
/// (`clicked`, `double-clicked`, `pointer-event`, `moved`,
/// `scroll-event`) — i.e., hover-only (empty or `changed has-hover`
/// paint/tooltip only).
fn is_hover_only_touch_area(src: &Blanked, body: Range<usize>) -> bool {
    const ACTIVATION_CALLBACKS: &[&str] = &[
        "clicked",
        "double-clicked",
        "pointer-event",
        "moved",
        "scroll-event",
    ];
    let tokens = src.tokens(body);
    !tokens.windows(2).any(|pair| {
        ACTIVATION_CALLBACKS.contains(&pair[0].1) && (pair[1].1 == "=>" || pair[1].1 == "(")
    })
}

/// Scans a single brace block's direct child elements for hover-only
/// `TouchArea`s declared after any sibling subtree containing an
/// `IconButton`, recursing into all child element blocks.
fn scan_block_for_hover_touch_order(
    src: &Blanked,
    block_body: Range<usize>,
    child_depth: usize,
    out: &mut Vec<HoverTouchOrderViolation>,
) {
    let bytes = src.text.as_bytes();
    let mut cursor = block_body.start;
    let mut header_start = block_body.start;
    let mut first_icon_subtree: Option<usize> = None;

    while cursor < block_body.end {
        if bytes[cursor] == b'{' && src.depth[cursor] == child_depth {
            let Some(child_body) = src.body(cursor) else {
                break;
            };
            let next_cursor = child_body.end + 1;
            if let Some(ty) = child_element_type(src, header_start..cursor) {
                if ty == "TouchArea" && is_hover_only_touch_area(src, child_body.clone()) {
                    if let Some(icon_open) = first_icon_subtree {
                        out.push(HoverTouchOrderViolation {
                            touch_line: line_of(&src.text, cursor),
                            icon_subtree_line: line_of(&src.text, icon_open),
                        });
                    }
                } else {
                    let holds_icon_button = ty == "IconButton"
                        || src
                            .tokens(child_body.clone())
                            .iter()
                            .any(|&(_, tok)| tok == "IconButton");
                    if holds_icon_button && first_icon_subtree.is_none() {
                        first_icon_subtree = Some(cursor);
                    }
                    scan_block_for_hover_touch_order(src, child_body, child_depth + 1, out);
                }
            }
            cursor = next_cursor;
            header_start = next_cursor;
            continue;
        }
        cursor += 1;
    }
}

/// Returns every violation in `source` where a hover-only `TouchArea`
/// is declared after a sibling subtree containing an `IconButton`
/// (#1710).
pub(crate) fn hover_touch_order_violations(source: &str) -> Vec<HoverTouchOrderViolation> {
    let blanked = Blanked::blank(source);
    let mut violations = Vec::new();
    for comp in declared_components(&blanked) {
        scan_block_for_hover_touch_order(
            &blanked,
            comp.body_open + 1..comp.body_end,
            1,
            &mut violations,
        );
    }
    violations
}

/// Collects every `.slint` file under `crates/taskboard-ui-slint/ui/`
/// recursively, sorted deterministically (shared with the sibling
/// members that walk the same tree).
pub(crate) fn all_ui_slint_files() -> Vec<std::path::PathBuf> {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("ui dir readable") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "slint") {
                out.push(path);
            }
        }
    }
    let ui = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut files = Vec::new();
    walk(&ui, &mut files);
    files.sort();
    files
}

/// The flat `.slint` walk of the two mounted-content directories,
/// `ui/views/` then `ui/compositions/`, each directory's listing
/// sorted, `.slint`-extension-gated (case-sensitive). Shared by
/// `view_mount_inventory` and `widget_policy_inventory` — the
/// "self-maintaining walk" both census docs describe. Deliberately
/// NOT recursive: a directory nested under either root is invisible,
/// exactly as in the flat walks these members have always run. The
/// recursive whole-tree walk is `all_ui_slint_files`.
pub(crate) fn view_and_composition_slint_files() -> Vec<std::path::PathBuf> {
    let ui = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut files = Vec::new();
    for dir in ["views", "compositions"] {
        let mut found: Vec<_> = std::fs::read_dir(ui.join(dir))
            .expect("the ui subdirectories exist")
            .map(|e| e.expect("readable directory entry").path())
            .filter(|p| p.extension().is_some_and(|e| e == "slint"))
            .collect();
        found.sort();
        files.extend(found);
    }
    files
}

/// #1710 gate (OBS-7): in every `.slint` file under `ui/`, any
/// hover-only `TouchArea` inside a container that also hosts
/// `IconButton`s must be declared BEFORE the subtree containing the
/// `IconButton`s (Slint hit-tests later siblings first; declaring the
/// hover-only `TouchArea` after the content swallows button clicks).
#[test]
fn hover_only_touch_area_must_precede_icon_button_subtrees() {
    let ui = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut findings = Vec::new();
    for path in all_ui_slint_files() {
        let src = std::fs::read_to_string(&path).expect("slint source readable");
        let rel = path
            .strip_prefix(&ui)
            .expect("path under ui/")
            .to_string_lossy();
        for v in hover_touch_order_violations(&src) {
            findings.push(format!(
                "{rel}:{} (hover-only TouchArea declared after IconButton subtree at line {})",
                v.touch_line, v.icon_subtree_line
            ));
        }
    }
    assert!(
        findings.is_empty(),
        "hover-only TouchArea must precede any sibling subtree holding IconButtons (#1710):\n{}",
        findings.join("\n")
    );
}

#[test]
fn hover_touch_order_scanner_flags_late_hover_touch_and_accepts_clean_patterns() {
    let violating = r#"
export component BadRow inherits Rectangle {
    for row[i] in root.rows: Rectangle {
        HorizontalLayout {
            IconButton { label: "Edit"; }
        }
        row-touch := TouchArea {}
    }
}
"#;
    assert_eq!(
        hover_touch_order_violations(violating),
        vec![HoverTouchOrderViolation {
            touch_line: 7,
            icon_subtree_line: 4,
        }]
    );

    let violating_hover_handler = r#"
export component BadHoverRow inherits Rectangle {
    HorizontalLayout {
        IconButton { label: "Restore"; }
    }
    row-touch := TouchArea {
        changed has-hover => { root.hovered = self.has-hover; }
    }
}
"#;
    assert_eq!(
        hover_touch_order_violations(violating_hover_handler).len(),
        1
    );

    let clean_before = r#"
export component GoodRow inherits Rectangle {
    for row[i] in root.rows: Rectangle {
        row-touch := TouchArea {}
        HorizontalLayout {
            IconButton { label: "Edit"; }
        }
    }
}
"#;
    assert_eq!(hover_touch_order_violations(clean_before), Vec::new());

    let clean_separate_cell = r#"
export component GoodCellRow inherits Rectangle {
    HorizontalLayout {
        VerticalLayout {
            row-touch := TouchArea {
                changed has-hover => {}
            }
        }
        IconButton { label: "Act"; }
    }
}
"#;
    assert_eq!(
        hover_touch_order_violations(clean_separate_cell),
        Vec::new()
    );

    let clean_interactive = r#"
export component InteractiveTouch inherits Rectangle {
    HorizontalLayout {
        IconButton { label: "Act"; }
    }
    row-touch := TouchArea {
        clicked => { root.clicked(); }
    }
}
"#;
    assert_eq!(hover_touch_order_violations(clean_interactive), Vec::new());
}
