"""The pure lints: the measured subject rules, body rule, length warning,
the SPDX diff rules and the unsafe-root warning.

Every assertion is typed (dataclass variant via ``isinstance`` plus its
fields); the fixture subject ``fix(ui): Tab walks into the staged
track-entry calendar (#2277)`` pins the no-case-rule fact. Rule set and
parse per the stage-1 plan D1/D3/D4/D6/D7 (conformance table §1).
"""

from harness.commitlint.lint import (
    AddedFile,
    BadType,
    EmptyScope,
    MissingBody,
    MissingScope,
    MissingSeparator,
    MissingSpdx,
    SubjectTooLong,
    UnsafeRootMissing,
    WipSubject,
    lint_commit_diff,
    lint_commit_message,
)

#: The acceptance fixture: a real landed subject (mixed case in the
#: description) with a body — the conforming shape every rule must pass.
_CONFORMING = "fix(ui): Tab walks into the staged track-entry calendar (#2277)\n\nBody.\n"


def test_conforming_subject_is_clean() -> None:
    findings = lint_commit_message(_CONFORMING)
    assert findings.violations == ()
    assert findings.warnings == ()


def test_bad_type_reports_the_token() -> None:
    findings = lint_commit_message("build(deps): bump notify to 7.0\n\nDependabot bump.\n")
    assert len(findings.violations) == 1
    violation = findings.violations[0]
    assert isinstance(violation, BadType)
    assert violation.type == "build"


def test_missing_scope_reports_the_type() -> None:
    findings = lint_commit_message("docs: the runbook\n\nWords.\n")
    assert len(findings.violations) == 1
    violation = findings.violations[0]
    assert isinstance(violation, MissingScope)
    assert violation.type == "docs"


def test_empty_scope_reports_the_type() -> None:
    findings = lint_commit_message("chore(): x\n\nWords.\n")
    assert len(findings.violations) == 1
    violation = findings.violations[0]
    assert isinstance(violation, EmptyScope)
    assert violation.type == "chore"


def test_missing_separator_when_no_colon_space() -> None:
    findings = lint_commit_message("feat(ui) walks the board\n\nWords.\n")
    assert findings.violations == (MissingSeparator(),)


def test_compound_header_is_missing_separator() -> None:
    # The measured historical shape (stage-1 plan §1, three outliers):
    # a compound header is outside the single-pair grammar.
    findings = lint_commit_message("docs(plan)+refactor(ui): the rows\n\nWords.\n")
    assert findings.violations == (MissingSeparator(),)


def test_wip_subject_reported_as_prefix() -> None:
    # "WIP:" carries a ": ", so the bare "WIP" header also fails the
    # grammar (D3.3: rules evaluate independently — every independent
    # violation is reported); the pin is one WipSubject instance, the
    # plan's wording.
    findings = lint_commit_message("WIP: stash before the walk\n\nWords.\n")
    wip = [violation for violation in findings.violations if isinstance(violation, WipSubject)]
    assert len(wip) == 1


def test_wip_subject_reported_mid_subject() -> None:
    findings = lint_commit_message("fix(ui): the WIP marker mid-subject\n\nWords.\n")
    assert findings.violations == (WipSubject(),)


def test_wip_inside_a_larger_token_does_not_fire() -> None:
    # D4: the word-token form, so a legitimate word containing "wip"
    # can never false-positive.
    findings = lint_commit_message("fix(ui): the swooping transition\n\nWords.\n")
    assert findings.violations == ()


def test_independent_rules_all_report() -> None:
    # D3.3: rules evaluate independently — a malformed separator does
    # not suppress the wip, body or length rules.
    findings = lint_commit_message("WIP no separator here\n")
    assert WipSubject() in findings.violations
    assert MissingSeparator() in findings.violations
    assert MissingBody() in findings.violations


def test_missing_body_reported() -> None:
    findings = lint_commit_message("feat(ui): x\n")
    assert findings.violations == (MissingBody(),)
    assert findings.warnings == ()


def test_body_present_is_clean() -> None:
    findings = lint_commit_message("feat(ui): x\n\nwhy\n")
    assert findings.violations == ()
    assert findings.warnings == ()


def test_overlong_subject_warns_but_does_not_violate() -> None:
    subject = "feat(ui): " + "x" * 63  # 73 characters
    findings = lint_commit_message(f"{subject}\n\nWords.\n")
    assert findings.warnings == (SubjectTooLong(length=73),)
    assert findings.violations == ()


def test_subject_at_the_limit_does_not_warn() -> None:
    subject = "feat(ui): " + "x" * 62  # exactly 72 characters
    findings = lint_commit_message(f"{subject}\n\nWords.\n")
    assert findings.warnings == ()
    assert findings.violations == ()


def test_body_length_never_warns() -> None:
    # The length rule is subject-only; a long body line is fine.
    findings = lint_commit_message(f"feat(ui): short\n\n{'y' * 100}\n")
    assert findings.warnings == ()
    assert findings.violations == ()


# --- B4: the SPDX diff lint (plan D6; the two acceptance cases verbatim) ---


def test_new_app_rs_without_header_is_missing_spdx_agpl() -> None:
    # The acceptance case, isolated: the forbid attribute is present so
    # the crate-root warning cannot fire — only the SPDX verdict shows.
    findings = lint_commit_diff(
        [
            AddedFile(
                path="crates/taskboard-app/src/main.rs",
                content="#![forbid(unsafe_code)]\nfn main() {}\n",
            )
        ]
    )
    assert findings.violations == (MissingSpdx(crate="taskboard-app", tier="agpl"),)
    assert findings.warnings == ()


def test_new_domain_rs_with_lib_header_is_clean() -> None:
    findings = lint_commit_diff(
        [
            AddedFile(
                path="crates/taskboard-domain/src/lib.rs",
                content="// SPDX-License-Identifier: MIT OR Apache-2.0\n#![forbid(unsafe_code)]\n",
            )
        ]
    )
    assert findings.violations == ()
    assert findings.warnings == ()


def test_ui_slint_maps_to_agpl_tier() -> None:
    findings = lint_commit_diff(
        [
            AddedFile(
                path="crates/taskboard-ui-slint/src/board.rs",
                content="// SPDX-License-Identifier: MIT OR Apache-2.0\n",
            )
        ]
    )
    assert findings.violations == (MissingSpdx(crate="taskboard-ui-slint", tier="agpl"),)


def test_wrong_tier_on_lib_crate_reported() -> None:
    # The crate's OWN tier is required, not any SPDX line.
    findings = lint_commit_diff(
        [
            AddedFile(
                path="crates/taskboard-domain/src/new_module.rs",
                content="// SPDX-License-Identifier: AGPL-3.0-only\n",
            )
        ]
    )
    assert findings.violations == (MissingSpdx(crate="taskboard-domain", tier="lib"),)


def test_spdx_must_be_line_one_exact() -> None:
    # D6: "at the top" reads as line 1, exact bytes — the tree already
    # satisfies that convention.
    findings = lint_commit_diff(
        [
            AddedFile(
                path="crates/taskboard-state/src/lib.rs",
                content="#![forbid(unsafe_code)]\n// SPDX-License-Identifier: MIT OR Apache-2.0\n",
            )
        ]
    )
    assert findings.violations == (MissingSpdx(crate="taskboard-state", tier="lib"),)


def test_non_rs_added_files_are_ignored() -> None:
    findings = lint_commit_diff([AddedFile(path="docs/x.org", content="no header\n")])
    assert findings.violations == ()
    assert findings.warnings == ()


def test_rs_outside_crates_is_ignored() -> None:
    # D6: no crate to derive a tier from outside crates/<crate>/.
    findings = lint_commit_diff([AddedFile(path="misc/x.rs", content="no header\n")])
    assert findings.violations == ()
    assert findings.warnings == ()


def test_empty_diff_is_clean() -> None:
    findings = lint_commit_diff([])
    assert findings.violations == ()
    assert findings.warnings == ()


# --- B5: the UnsafeRootMissing warning (plan D7) ---


def test_lib_root_without_forbid_warns() -> None:
    findings = lint_commit_diff(
        [
            AddedFile(
                path="crates/taskboard-state/src/lib.rs",
                content="// SPDX-License-Identifier: MIT OR Apache-2.0\npub mod x;\n",
            )
        ]
    )
    assert findings.warnings == (UnsafeRootMissing(crate="taskboard-state"),)
    assert findings.violations == ()


def test_lib_root_with_forbid_does_not_warn() -> None:
    findings = lint_commit_diff(
        [
            AddedFile(
                path="crates/taskboard-sync-files/src/lib.rs",
                content="// SPDX-License-Identifier: MIT OR Apache-2.0\n#![forbid(unsafe_code)]\n",
            )
        ]
    )
    assert findings.warnings == ()
    assert findings.violations == ()


def test_ui_slint_root_is_carved_out() -> None:
    # AGENTS §6: every crate except taskboard-ui-slint forbids unsafe.
    findings = lint_commit_diff(
        [
            AddedFile(
                path="crates/taskboard-ui-slint/src/lib.rs",
                content="// SPDX-License-Identifier: AGPL-3.0-only\n",
            )
        ]
    )
    assert findings.warnings == ()
    assert findings.violations == ()


def test_app_main_root_without_forbid_warns() -> None:
    # D7: the app crate's root is main.rs and AGENTS §6 covers it.
    findings = lint_commit_diff(
        [
            AddedFile(
                path="crates/taskboard-app/src/main.rs",
                content="// SPDX-License-Identifier: AGPL-3.0-only\nfn main() {}\n",
            )
        ]
    )
    assert findings.warnings == (UnsafeRootMissing(crate="taskboard-app"),)
    assert findings.violations == ()


def test_non_root_rs_without_forbid_never_warns() -> None:
    # The warning is crate-root-scoped; an ordinary module never warns.
    findings = lint_commit_diff(
        [
            AddedFile(
                path="crates/taskboard-state/src/actor.rs",
                content="// SPDX-License-Identifier: MIT OR Apache-2.0\npub struct S;\n",
            )
        ]
    )
    assert findings.warnings == ()
    assert findings.violations == ()
