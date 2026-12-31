"""The classifier's decision table, pinned row by row (stage-1 plan D2/D3).

One test per row of the D3 table; every assertion is the typed verdict
(``Allowed`` or ``Denied`` with its ``DenyRule``) — never message text.
The deny law (design §14, ruling Q5): a segment denies only when its
INVOKED program is ``gh``, a bare ``cargo``, or ``git push``; a line
that merely mentions those words is allowed, and the gate wrappers
(``scripts/memory-gate.sh cargo …``, ``scripts/run-quality-gates.sh
cargo …``) are allowed because their segment's program is the wrapper.
"""

from harness.enforce import Allowed, Denied, DenyRule, classify


def _denied_with(verdict: object, rule: DenyRule) -> bool:
    return isinstance(verdict, Denied) and verdict.rule is rule


def test_row01_plain_gh_denied() -> None:
    assert _denied_with(classify("gh issue list"), DenyRule.GH)


def test_row02_path_qualified_gh_denied() -> None:
    assert _denied_with(classify("/usr/bin/gh issue list"), DenyRule.GH)


def test_row03_relative_path_gh_denied() -> None:
    assert _denied_with(classify("./bin/gh pr checks"), DenyRule.GH)


def test_row04_env_prefixed_gh_denied() -> None:
    assert _denied_with(classify("FOO=1 gh issue list"), DenyRule.GH)


def test_row05_multi_env_prefixed_gh_denied() -> None:
    assert _denied_with(classify("FOO=1 BAR=2 gh api repos/x/y"), DenyRule.GH)


def test_row06_env_binary_gh_denied() -> None:
    assert _denied_with(classify("env FOO=1 gh issue list"), DenyRule.GH)


def test_row07_chain_tail_gh_denied() -> None:
    assert _denied_with(classify("cd /repo && gh pr checks"), DenyRule.GH)


def test_row08_statement_separated_gh_denied() -> None:
    assert _denied_with(classify("true; gh issue list"), DenyRule.GH)


def test_row09_pipe_tail_gh_denied() -> None:
    assert _denied_with(classify("echo x | gh issue view 1"), DenyRule.GH)


def test_row10_sh_c_gh_denied() -> None:
    assert _denied_with(classify('sh -c "gh issue list"'), DenyRule.GH)


def test_row11_bash_c_gh_denied() -> None:
    assert _denied_with(classify("bash -c 'gh pr merge 1 --rebase'"), DenyRule.GH)


def test_row12_multiline_gh_denied() -> None:
    assert _denied_with(classify("cd a\ngh issue list"), DenyRule.GH)


def test_row13_plain_git_push_denied() -> None:
    assert _denied_with(classify("git push origin main"), DenyRule.GIT_PUSH)


def test_row14_git_c_option_push_denied() -> None:
    assert _denied_with(classify("git -C /repo push"), DenyRule.GIT_PUSH)


def test_row15_git_equals_form_push_denied() -> None:
    assert _denied_with(classify("git --git-dir=/x push"), DenyRule.GIT_PUSH)


def test_row16_sh_c_git_push_denied() -> None:
    assert _denied_with(classify('sh -c "git push"'), DenyRule.GIT_PUSH)


def test_row17_plain_cargo_denied() -> None:
    assert _denied_with(classify("cargo build"), DenyRule.CARGO)


def test_row18_path_qualified_cargo_denied() -> None:
    assert _denied_with(classify("/usr/local/bin/cargo test"), DenyRule.CARGO)


def test_row19_sh_c_cargo_denied() -> None:
    assert _denied_with(classify("sh -c 'cargo nextest run'"), DenyRule.CARGO)


def test_row20_memory_gate_wrapper_allowed() -> None:
    assert isinstance(classify("scripts/memory-gate.sh cargo clippy --workspace"), Allowed)


def test_row21_quality_gates_wrapper_allowed() -> None:
    assert isinstance(
        classify("scripts/run-quality-gates.sh cargo nextest run --workspace"), Allowed
    )


def test_row22_harness_verb_allowed() -> None:
    assert isinstance(classify("harness issue rank"), Allowed)


def test_row23_uv_run_enforce_allowed() -> None:
    assert isinstance(classify("uv run harness enforce check"), Allowed)


def test_row24_uv_run_pytest_allowed() -> None:
    assert isinstance(classify("uv run pytest ."), Allowed)


def test_row25_git_read_subcommands_allowed() -> None:
    assert isinstance(classify("git status"), Allowed)
    assert isinstance(classify("git commit -m x"), Allowed)
    assert isinstance(classify("git add -A"), Allowed)


def test_row26_mention_inside_quotes_allowed() -> None:
    assert isinstance(classify('echo "do not run gh"'), Allowed)


def test_row27_gh_as_argument_allowed() -> None:
    assert isinstance(classify("grep -r gh logfile"), Allowed)


def test_row28_command_substitution_allowed_recorded_gap() -> None:
    # The recorded D2 limitation (backlog #2454): the substitution body
    # is not classified; the line classifies on its invoked program,
    # `echo`. The allowance is the documented gap, not a licence.
    assert isinstance(classify("echo $(gh issue list)"), Allowed)


def test_row29_empty_command_allowed() -> None:
    assert isinstance(classify(""), Allowed)
    assert isinstance(classify("   "), Allowed)


def test_denied_carries_the_matching_segment() -> None:
    # Structural: the verdict names the segment that matched, so the
    # deny receipt can point at the offending part of the line.
    verdict = classify("cd /repo && gh pr checks")
    assert isinstance(verdict, Denied)
    assert verdict.segment == "gh pr checks"
