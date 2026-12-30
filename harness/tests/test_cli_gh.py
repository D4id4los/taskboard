"""The chunk-2 CLI verbs: routing, envelopes, the exit-code trio.

Every test scripts the recording fake; the seams carry the injected
clock and sleeper, so the retry paths record their sleeps instead of
sleeping. Guards surface as typed exits (3/4) through ``main``.
"""

import json
from collections.abc import Callable
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import (
    api_ok,
    cli_json,
    comments_json,
    issue_cli_json,
    issue_rest_json,
    milestone_rest_json,
    milestones_json,
    search_json,
    transport_failure,
)

from harness.cli import Seams, main
from harness.clock import FrozenClock
from harness.config import issues_db_path
from harness.gh.issues import Issue
from harness.issues import store as issues_store
from harness.runner import FakeResult, FakeRunner

_FROZEN = FrozenClock(datetime(2026, 1, 1, tzinfo=UTC))

_FULL_LABELS = ["backlog", "bug", "p2", "effort:low", "scope:existing"]


def _seams(runner: FakeRunner, tmp_path: Path, sleeper: RecordingSleeper | None = None) -> Seams:
    return Seams(
        runner=runner,
        env={"HARNESS_HOME": str(tmp_path)},
        isatty=False,
        clock=_FROZEN,
        sleeper=sleeper if sleeper is not None else RecordingSleeper(),
    )


def _run(
    argv: list[str],
    runner: FakeRunner,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    sleeper: RecordingSleeper | None = None,
) -> tuple[int, dict[str, object]]:
    code = main(argv, seams=_seams(runner, tmp_path, sleeper))
    out = capsys.readouterr().out
    return code, json.loads(out) if out.strip() else {}


def _sub(document: dict[str, object], key: str) -> dict[str, object]:
    value = document[key]
    assert isinstance(value, dict)
    return value


def _items(document: dict[str, object], key: str) -> list[dict[str, object]]:
    value = document[key]
    assert isinstance(value, list)
    return [entry for entry in value if isinstance(entry, dict)]


def _body_file(tmp_path: Path, name: str, text: str) -> str:
    path = tmp_path / name
    path.write_text(text, encoding="utf-8")
    return str(path)


def _seed_store(tmp_path: Path, *issues: Issue) -> None:
    """Seed the tmp store the CLI opens through HARNESS_HOME."""
    conn = issues_store.connect(issues_db_path({"HARNESS_HOME": str(tmp_path)}))
    issues_store.migrate(conn)
    issues_store.upsert_issues(conn, issues, fetched_at="2026-01-01T00:00:00+00:00")
    conn.close()


def _cached_issue(number: int, *, title: str, labels: tuple[str, ...] = ()) -> Issue:
    return Issue(
        number=number,
        title=title,
        state="OPEN",
        created_at="2026-01-01T00:00:00Z",
        updated_at="2026-01-02T00:00:00Z",
        labels=labels,
        body="the body",
    )


def test_issue_search_json_envelope_and_rows(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    # Store-backed (design §8): seeded rows, zero gh calls.
    _seed_store(tmp_path, _cached_issue(7, title="worktree plan"))
    code, document = _run(
        ["--json", "issue", "search", "worktree", "--limit", "5"], fake_runner, tmp_path, capsys
    )
    assert code == 0
    assert document["schema"] == "harness/issue/search"
    assert document["v"] == 1
    assert document["count"] == 1
    row = _items(document, "issues")[0]
    assert row["number"] == 7
    assert row["title"] == "worktree plan"
    assert document["fetched_at"] == "2026-01-01T00:00:00+00:00"
    assert fake_runner.calls == []


def test_issue_search_human_rows_are_structural(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    # The human table is exercised as structure (D2.17): rows, not bytes.
    _seed_store(tmp_path, _cached_issue(9, title="worktree two"))
    code = main(["issue", "search", "worktree"], seams=_seams(fake_runner, tmp_path))
    captured = capsys.readouterr()
    assert code == 0
    assert "9" in captured.out


def test_issue_show_json_envelope(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _seed_store(tmp_path, _cached_issue(42, title="cached"))
    code, document = _run(["--json", "issue", "show", "42"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert document["schema"] == "harness/issue/show"
    assert document["v"] == 1
    assert _sub(document, "issue")["number"] == 42
    assert _sub(document, "issue")["body"] == "the body"
    assert document["fetched_at"] == "2026-01-01T00:00:00+00:00"
    assert fake_runner.calls == []  # the cached read makes no gh call


@pytest.mark.parametrize(
    ("labels", "expected"),
    [
        (_FULL_LABELS, 0),
        (["bug"], 1),
    ],
)
def test_labels_check_exit_pair(
    labels: list[str],
    expected: int,
    fake_runner: FakeRunner,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    fake_runner._scripted = [api_ok(json.dumps(issue_rest_json(number=7, labels=labels)).encode())]
    code, document = _run(["--json", "issue", "labels-check", "7"], fake_runner, tmp_path, capsys)
    assert code == expected
    assert document["schema"] == "harness/issue/labels-check"
    assert document["checked"] == 1
    if expected == 1:
        assert _items(document, "violations")[0]["number"] == 7
        assert _items(document, "violations")[0]["violations"]


def test_labels_check_transport_is_exit_five(
    fake_runner: FakeRunner,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    sleeper_recorder: RecordingSleeper,
) -> None:
    fake_runner._scripted = [transport_failure()] * 5
    code = main(
        ["--json", "issue", "labels-check", "7"],
        seams=_seams(fake_runner, tmp_path, sleeper_recorder),
    )
    captured = capsys.readouterr()
    document = json.loads(captured.out)
    assert code == 5
    assert _sub(document, "error")["kind"] == "Transport"
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_labels_check_all_checks_the_open_corpus(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    rows = [
        issue_rest_json(number=1, labels=_FULL_LABELS),
        issue_rest_json(number=2, labels=["ui"]),
    ]
    fake_runner._scripted = [FakeResult(returncode=0, stdout=cli_json(*rows))]
    code, document = _run(
        ["--json", "issue", "labels-check", "--all"], fake_runner, tmp_path, capsys
    )
    assert code == 1  # one violating issue among the checked corpus
    assert document["checked"] == 2
    assert _items(document, "violations")[0]["number"] == 2


WriteCase = tuple[str, str, Callable[[Path], list[str]], list[FakeResult]]

_WRITE_CASES: list[WriteCase] = [
    (
        "issue",
        "create",
        lambda tmp: [
            "issue",
            "create",
            "--title",
            "t",
            "--body-file",
            _body_file(tmp, "body.md", "b"),
            "--label",
            "backlog",
            "--label",
            "bug",
            "--label",
            "p2",
            "--label",
            "effort:low",
            "--label",
            "scope:existing",
        ],
        [
            FakeResult(returncode=0, stdout=cli_json()),
            api_ok(json.dumps({"number": 5, "html_url": "u5"}).encode()),
        ],
    ),
    (
        "issue",
        "close",
        lambda tmp: [
            "issue",
            "close",
            "7",
            "--evidence-file",
            _body_file(tmp, "ev.md", "evidence"),
        ],
        [
            # The wrapper's refresh_target (get + comments page) precedes
            # the verb's own scan/post/patch (D3.14's read-before-write).
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
            api_ok(comments_json()),
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 3, "html_url": "u3"}).encode()),
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
        ],
    ),
    (
        "issue",
        "reopen",
        lambda tmp: ["issue", "reopen", "7", "--new-information", "it moved upstream"],
        [
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
            api_ok(comments_json()),
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 4, "html_url": "u4"}).encode()),
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
        ],
    ),
    (
        "issue",
        "comment",
        lambda tmp: ["issue", "comment", "7", "--body-file", _body_file(tmp, "c.md", "note")],
        [
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
            api_ok(comments_json()),
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 5, "html_url": "u5"}).encode()),
        ],
    ),
    (
        "issue",
        "edit",
        lambda tmp: ["issue", "edit", "7", "--title", "renamed"],
        [
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
            api_ok(comments_json()),
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
        ],
    ),
    (
        "issue",
        "label-add",
        lambda tmp: ["issue", "label-add", "7", "--label", "bug"],
        [
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
            api_ok(comments_json()),
            api_ok(json.dumps(issue_rest_json(number=7, labels=_FULL_LABELS)).encode()),
            api_ok(json.dumps([{"id": 1, "name": name} for name in _FULL_LABELS]).encode()),
        ],
    ),
    (
        "issue",
        "label-remove",
        lambda tmp: ["issue", "label-remove", "7", "--label", "watchlist"],
        [
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
            api_ok(comments_json()),
            api_ok(
                json.dumps(issue_rest_json(number=7, labels=[*_FULL_LABELS, "watchlist"])).encode()
            ),
            api_ok(json.dumps([{"id": 1, "name": name} for name in _FULL_LABELS]).encode()),
        ],
    ),
    (
        "issue",
        "label-set",
        lambda tmp: [
            "issue",
            "label-set",
            "7",
            "--label",
            "backlog",
            "--label",
            "bug",
            "--label",
            "p2",
            "--label",
            "effort:low",
            "--label",
            "scope:existing",
        ],
        [
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
            api_ok(comments_json()),
            api_ok(json.dumps([{"id": 1, "name": name} for name in _FULL_LABELS]).encode()),
        ],
    ),
    (
        "issue",
        "link",
        lambda tmp: ["issue", "link", "3", "7", "--kind", "blocked-by"],
        [
            api_ok(json.dumps(issue_rest_json(number=3)).encode()),
            api_ok(comments_json()),
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 6, "html_url": "u6"}).encode()),
        ],
    ),
    (
        "issue",
        "milestone-set",
        lambda tmp: ["issue", "milestone-set", "7", "pipeline-harness"],
        [
            api_ok(milestones_json(milestone_rest_json(number=8, title="pipeline-harness"))),
            FakeResult(returncode=0, stdout=b""),
        ],
    ),
]


@pytest.mark.parametrize(("noun", "verb", "argv_of", "scripted"), _WRITE_CASES)
def test_issue_write_verbs_route_and_render(
    noun: str,
    verb: str,
    argv_of: Callable[[Path], list[str]],
    scripted: list[FakeResult],
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    runner = FakeRunner(scripted)
    argv = argv_of(tmp_path)
    code, document = _run(["--json", *argv], runner, tmp_path, capsys)
    assert code == 0, document
    assert document["schema"] == f"harness/{noun}/{verb}"
    assert document["v"] == 1


def test_issue_create_guard_surfaces_as_exit_three(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    fake_runner._scripted = [
        FakeResult(
            returncode=0,
            stdout=cli_json({"number": 101, "title": "backlog: the exact same title"}),
        )
    ]
    body = _body_file(tmp_path, "body.md", "b")
    label_flags = [flag for name in _FULL_LABELS for flag in ("--label", name)]
    code, document = _run(
        [
            "--json",
            "issue",
            "create",
            "--title",
            "backlog: the exact same title",
            "--body-file",
            body,
            *label_flags,
        ],
        fake_runner,
        tmp_path,
        capsys,
    )
    assert code == 3
    assert _sub(document, "error")["kind"] == "PossibleDuplicate"


def test_label_set_guard_surfaces_as_exit_three(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    code, document = _run(
        ["--json", "issue", "label-set", "7", "--label", "not-in-schema"],
        fake_runner,
        tmp_path,
        capsys,
    )
    assert code == 3
    assert _sub(document, "error")["kind"] == "LabelSchemaViolation"
    assert fake_runner.calls == []  # zero gh calls on a violation


def test_milestone_verbs_route(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    # list
    fake_runner._scripted = [
        api_ok(milestones_json(milestone_rest_json(number=8, title="pipeline-harness")))
    ]
    code, document = _run(["--json", "milestone", "list"], fake_runner, tmp_path, capsys)
    assert code == 0
    assert document["schema"] == "harness/milestone/list"
    assert _items(document, "milestones")[0]["number"] == 8

    # create twice over the idempotent script: exit 0 twice, one POST
    fresh = FakeRunner(
        [
            api_ok(milestones_json()),
            api_ok(json.dumps(milestone_rest_json(number=8, title="pipeline-harness")).encode()),
            api_ok(milestones_json(milestone_rest_json(number=8, title="pipeline-harness"))),
        ]
    )
    code, document = _run(
        ["--json", "milestone", "create", "--title", "pipeline-harness"], fresh, tmp_path, capsys
    )
    assert code == 0
    assert document["schema"] == "harness/milestone/create"
    code, document = _run(
        ["--json", "milestone", "create", "--title", "pipeline-harness"], fresh, tmp_path, capsys
    )
    assert code == 0
    posts = [
        argv
        for argv in fresh.calls
        if "--method" in argv and argv[argv.index("--method") + 1] == "POST"
    ]
    assert len(posts) == 1

    # edit
    fresh = FakeRunner(
        [api_ok(json.dumps(milestone_rest_json(number=8, title="renamed")).encode())]
    )
    code, document = _run(
        ["--json", "milestone", "edit", "8", "--title", "renamed"], fresh, tmp_path, capsys
    )
    assert code == 0
    assert document["schema"] == "harness/milestone/edit"

    # close
    fresh = FakeRunner([api_ok(json.dumps(milestone_rest_json(number=8, state="closed")).encode())])
    code, document = _run(["--json", "milestone", "close", "8"], fresh, tmp_path, capsys)
    assert code == 0
    assert document["schema"] == "harness/milestone/close"


def test_milestone_set_none_token_clears(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    fake_runner._scripted = [FakeResult(returncode=0, stdout=b"")]
    code, document = _run(
        ["--json", "issue", "milestone-set", "7", "none"], fake_runner, tmp_path, capsys
    )
    assert code == 0
    assert document["schema"] == "harness/issue/milestone-set"
    assert "--remove-milestone" in fake_runner.calls[0]


@pytest.mark.parametrize(
    "argv",
    [
        ["issue", "create", "--body-file", "x"],  # no --title
        ["issue", "edit", "7"],  # neither --title nor --body-file
        ["issue", "link", "3", "7"],  # no --kind
        ["issue", "labels-check"],  # neither number nor --all
    ],
)
def test_missing_required_flags_are_usage_exit_4(
    argv: list[str],
    fake_runner: FakeRunner,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    code, document = _run(["--json", *argv], fake_runner, tmp_path, capsys)
    assert code == 4
    assert _sub(document, "error")["kind"] == "Usage"
    assert fake_runner.calls == []  # the guards fire before any gh call


def test_issue_link_kind_is_enforced_at_the_cli(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    code, document = _run(
        ["--json", "issue", "link", "3", "7", "--kind", "blocks-on"], fake_runner, tmp_path, capsys
    )
    assert code == 4
    assert _sub(document, "error")["kind"] == "Usage"
    assert fake_runner.calls == []


def test_issue_flaky_record_envelope(
    fake_runner: FakeRunner, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    observation = _body_file(tmp_path, "obs.md", "second occurrence, 2026-12-30 run")
    scripted = FakeRunner(
        [
            FakeResult(
                returncode=0,
                stdout=search_json(
                    issue_cli_json(number=5, title="flaky-test: taskboard-app test_x (gate)")
                ),
            ),
            api_ok(b"[]"),  # the marker scan: no comments yet
            api_ok(json.dumps({"id": 77, "html_url": "https://github.com/x#c77"}).encode()),
        ]
    )
    code, document = _run(
        ["--json", "issue", "flaky-record", "--test", "test_x", "--observation-file", observation],
        scripted,
        tmp_path,
        capsys,
    )
    assert code == 0
    assert document["schema"] == "harness/issue/flaky-record"
    assert document["v"] == 1
    assert document["outcome"] == "Appended"
    assert document["issue"] == 5
    assert document["comment_id"] == 77
    assert document["url"] == "https://github.com/x#c77"
    assert document["title"] == "flaky-test: taskboard-app test_x (gate)"
    # Missing --test is usage (exit 4) before any gh call.
    assert (
        main(
            ["--json", "issue", "flaky-record", "--observation-file", observation],
            seams=_seams(FakeRunner([]), tmp_path),
        )
        == 4
    )
