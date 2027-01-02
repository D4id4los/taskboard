"""The orchestrator loop (stage-1 plan §11, §13 phase F; design §13).

Every test runs the whole fixture world: real git in the throwaway
repository pair, the scripted agent runner, scripted ``gh``/``bash``
children, the ledger and the injected clock and sleeper. Typed
assertions on the ledger rows, the outcome verdicts and the recorded
child argvs — never message text.
"""

import json
import signal
from dataclasses import replace
from pathlib import Path

import pytest
from fixtures.agent_runner import AgentPlaybook
from fixtures.dispatch_world import (
    ADVISORY_FAIL_ROW,
    ISSUE,
    PLAN_TEXT_DOCS_ONLY,
    World,
    make_world,
    stage_report_text,
)
from fixtures.gh_json import api_ok, transport_failure

from harness.config import FIXUP_MAX_ATTEMPTS, ROSTER, STAGE_RETRY_DELAY_SECONDS, STAGE_RETRY_MAX
from harness.dispatch.agents import AgentDeath, AgentDeathKind
from harness.dispatch.ledger import (
    RunState,
    get_or_create_run,
    get_run,
    latest_stage_run,
    record_exit,
    record_spawn,
    set_stage_report_path,
)
from harness.dispatch.orchestrator import (
    _CONFLICT_LAG_PARK,
    MAIN_RED_POLL_LIMIT,
    MAIN_RED_POLL_SECONDS,
    NotDocsOnly,
    RunSpec,
    Verdict,
    abort_run,
    dispatch_status,
    finish_run,
    resume_run,
    run_dispatch,
)
from harness.errors import Tooling, Usage
from harness.gates.quality import package_gate_argv
from harness.gh.client import Transport
from harness.gh.rulesets import ruleset_list_argv
from harness.logstore import Event, EventKind, show_events
from harness.runner import FakeResult

_MERGE_SHA = "merge" + "0" * 37


def _spec(
    world: World,
    *,
    no_merge: bool = True,
    milestone: str | None = None,
    from_state: RunState | None = None,
    compressed: bool = False,
) -> RunSpec:
    return RunSpec(
        plan_path=world.plan_path,
        chunk=9,
        no_merge=no_merge,
        milestone=milestone,
        from_state=from_state,
        compressed=compressed,
    )


def _gh_pulls(world: World, count: int, head_oid: str = "0" * 40) -> None:
    """Plain pull-row reads (entry points that never verify a body)."""
    for _ in range(count):
        world.script_gh(FakeResult(returncode=0, stdout=world.pull_row(ISSUE, head_oid)))


def _ship_children(world: World, *, trailing_pulls: int = 1) -> None:
    """The orchestrator ship's gh children (D2, ruling Q5/#2461), in
    consumption order: the existing-PR detection read, the create call,
    the read-back (the head listing), the PR-facts verification (pull
    row + body), the PR_OPEN record read, plus the trailing URL reads
    (a parked or failed outcome's)."""
    world.script_gh(FakeResult(returncode=0, stdout=b"[]"))  # detection: no existing PR
    world.script_gh(FakeResult(returncode=0))  # the create call
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps([{"number": ISSUE, "url": f"https://x/pr/{ISSUE}"}]).encode(),
        )
    )  # the read-back (the head listing carries the created PR)
    world.script_pull()  # verify_pr_facts' pull_get
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": f"Closes #{ISSUE}"}).encode())
    )  # verify_pr_facts' pull_body
    world.script_pull()  # _record_pr_facts at PR_OPEN
    for _ in range(trailing_pulls):
        world.script_pull()


def _git_pushes(world: World) -> list[list[str]]:
    """The walk's real ``git push`` children — the git-carrier filter
    matters: the main-CI run listing carries ``--event push`` (2027-01-01
    plan §5.3), so a bare ``"push" in argv`` would count it."""
    return [argv for argv in world.runner.calls if argv[0] == "git" and "push" in argv]


def _ship_argv_pins(world: World, *, push_count: int = 1) -> None:
    """The ship's argv pins (C5): one push through pr_open's spelling,
    the composed title rode the create, the body file lives under the
    run's own directory, and the dispatch.ship NOTE carries OpenedPr."""
    outcome_run_id = world.ledger.execute(
        "SELECT run_id FROM run ORDER BY created_at DESC, rowid DESC LIMIT 1"
    ).fetchone()[0]
    pushes = _git_pushes(world)
    assert len(pushes) == push_count
    assert pushes[0] == ["git", "-C", str(world.worktree), "push", "-u", "origin", world.branch]
    (create_index,) = [i for i, argv in enumerate(world.runner.calls) if "create" in argv]
    create_argv = world.runner.calls[create_index]
    assert create_argv[create_argv.index("--title") + 1] == f"the fixture chunk (#{ISSUE})"
    body_files = [
        argv[argv.index("--body-file") + 1] for argv in world.runner.calls if "--body-file" in argv
    ]
    assert len(body_files) == 1
    assert str(world.home) in body_files[0]
    assert f"/runs/{outcome_run_id}/" in body_files[0]
    ships = [
        event
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.ship"
    ]
    assert len(ships) == 1
    assert ships[0].data["outcome"] == "OpenedPr"
    assert ships[0].data["pr"] == ISSUE


def _merge_children(
    world: World,
    *,
    labels: tuple[str, ...] = (),
    main_run: dict[str, object] | None = None,
) -> None:
    """The gh children of a successful guarded merge plus the inline
    finish's confirmation: the draft/labels read, the main-CI run
    listing (2027-01-01 plan §5.3), the merge call, the merge
    confirmation, the finish confirmation. The ruleset read is the
    world's standing answer, never a queued child."""
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps(
                {"isDraft": False, "labels": [{"name": label} for label in labels]}
            ).encode(),
        ),
        FakeResult(
            returncode=0,
            stdout=json.dumps(
                [main_run if main_run is not None else world.green_main_run()]
            ).encode(),
        ),
        FakeResult(returncode=0),  # the merge call itself
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": _MERGE_SHA}}).encode(),
        ),
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": _MERGE_SHA}}).encode(),
        ),
    )


def _refusal_children(world: World) -> None:
    """The merge guards pass; the merge call itself is refused, the
    read-back says OPEN, and the bounded re-issue is refused again —
    the D2 reconciliation shape (#2465): the real refusal surfaces only
    after the fresh guarded attempt fails too."""
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"isDraft": False}).encode()),
        FakeResult(returncode=0, stdout=json.dumps([world.green_main_run()]).encode()),
        FakeResult(returncode=1, stderr=b"refused"),  # the merge child
        FakeResult(returncode=0, stdout=json.dumps({"state": "OPEN"}).encode()),  # read-back
        FakeResult(returncode=0, stdout=json.dumps({"isDraft": False}).encode()),
        FakeResult(returncode=0, stdout=json.dumps([world.green_main_run()]).encode()),
        FakeResult(returncode=1, stderr=b"refused"),  # the re-issued child
        FakeResult(returncode=0, stdout=json.dumps({"state": "OPEN"}).encode()),  # read-back
    )


def _reeval_status_children(world: World) -> None:
    """The re-evaluation's fresh snapshot (a lazy green status read) —
    consumed after the first merge attempt's snapshot."""
    world.script_status()


def _closure_children(world: World, *, body: str) -> None:
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": body}).encode()),
        api_ok(b"[]"),  # the marker scan
        api_ok(b'{"id": 501, "html_url": "https://x/c/501"}'),  # the POST
        api_ok(b"{}"),  # the close PATCH
    )


def _merge_argv_count(world: World) -> int:
    return len([argv for argv in world.runner.calls if "merge" in argv and "pr" in argv])


def _remove_argv_count(world: World) -> int:
    return len([argv for argv in world.runner.calls if "worktree" in argv and "remove" in argv])


def _rebase_children(world: World) -> list[list[str]]:
    """The walk's scripted ``rebase`` children — under the 2027-01-01
    conflict-only reconcile the walk spawns NONE (the reconcile is a
    status read; ``git rebase-stack`` stays the manual tool), so every
    assertion on this list is a zero-assertion."""
    return [argv for argv in world.runner.calls if "rebase" in argv]


def _wait_children(world: World) -> list[list[str]]:
    """The walk's scripted ``wait`` children (one per watch entry)."""
    return [argv for argv in world.runner.calls if "wait" in argv]


def _notes_of(world: World, verb: str) -> list[Event]:
    """The walk's NOTE events carrying ``verb`` (the trail pins)."""
    return [
        event
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == verb
    ]


def _pushed_head(world: World) -> str:
    """The pushed branch head from the remote-tracking ref — the head
    the ship pushed and the merge guard verified against, readable even
    after a DONE walk's teardown removed the lane."""
    from fixtures.git_repo import git_out

    return git_out("rev-parse", f"refs/remotes/origin/{world.branch}", cwd=world.main)


def test_happy_path_parks_at_ready_for_merge_with_no_merge(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    assert outcome.pr == ISSUE
    # The --no-merge park: zero merge argv anywhere on the recording
    # runner (dispatch §9 acceptance).
    assert _merge_argv_count(world) == 0
    # The three stages spawned once each, all verified.
    assert world.agent.spawn_count("planner") == 1
    assert world.agent.spawn_count("implementer") == 1
    assert world.agent.spawn_count("reviewer") == 1
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.verified_sha == world.head()
    assert row.no_merge is True
    # The run ↔ chunk ↔ issue association recorded at PR-open (the
    # design §8 table note: the chunk_link rows are the orchestrator's).
    issues_conn = world.issues_conn
    assert issues_conn is not None
    links = issues_conn.execute("SELECT run_id, chunk_id, number FROM chunk_link").fetchall()
    assert links == [(outcome.run_id, "9", ISSUE)]
    # The orchestrator shipped (D2, ruling Q5/#2461): the argv pins.
    _ship_argv_pins(world)


def test_roster_variant_override_reaches_the_spawn(tmp_path: Path) -> None:
    # The operator's harness config lowers a kind's reasoning variant on
    # this machine (#2518): the override rides the seams to the spawn
    # site and touches nothing else — the model, and every kind the
    # table does not name, stay the committed roster's.
    world = make_world(tmp_path)
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    seams = replace(world.seams, roster_variants={"implementer": "medium"})
    run_dispatch(seams, _spec(world))
    implementer = world.agent.calls_of("implementer")[0]
    assert implementer.variant == "medium"
    assert implementer.model == ROSTER["implementer"].model
    assert world.agent.calls_of("planner")[0].variant == "high"
    assert world.agent.calls_of("reviewer")[0].variant == "high"


def test_happy_path_merges_tears_down_closes(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    # The guarded merge argv appears exactly once.
    assert _merge_argv_count(world) == 1
    # The guarded teardown removal argv once; the worktree is gone.
    assert _remove_argv_count(world) == 1
    assert not world.worktree.exists()
    # The closure POST precedes the PATCH (the evidence-first order).
    calls = world.runner.calls
    post_index = next(i for i, argv in enumerate(calls) if "POST" in argv)
    patch_index = next(i for i, argv in enumerate(calls) if "PATCH" in argv)
    assert post_index < patch_index
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.DONE


def test_compressed_refuses_unmarked_chunk(tmp_path: Path) -> None:
    # D8's refusal: --compressed against a chunk the dispatcher did not
    # mark docs-only is a typed refusal, before any run row exists.
    world = make_world(tmp_path)
    with pytest.raises(NotDocsOnly):
        run_dispatch(world.seams, _spec(world, compressed=True))
    count = world.ledger.execute("SELECT COUNT(*) FROM run").fetchone()[0]
    assert count == 0


def test_compressed_runs_stage2_only_and_merges(tmp_path: Path) -> None:
    # D8's flow, under ruling Q5/#2461: one implementer stage does all
    # three (plan first, edits, gates, report) — the agent does NOT
    # ship; the orchestrator's ship verifies the PR facts without a
    # stage-3 spawn, and the walk then merges through the guards.
    world = make_world(tmp_path, plan_text=PLAN_TEXT_DOCS_ONLY)

    def compressed_implementer_exit() -> None:
        world.commit_change()

    world.agent.playbooks[("implementer", 1)] = AgentPlaybook(
        final_text=stage_report_text(9, 2),
        session_id="ses_i1",
        on_exit=compressed_implementer_exit,
    )
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False, compressed=True))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    # Exactly one agent spawn: the implementer. No planner, no reviewer.
    assert world.agent.spawn_count("planner") == 0
    assert world.agent.spawn_count("implementer") == 1
    assert world.agent.spawn_count("reviewer") == 0
    # The compressed note part rode the implementer's prompt.
    calls = world.agent.calls_of("implementer")
    assert "<<<COMPRESSED" in calls[0].prompt
    # The guarded merge argv appears exactly once (the unattended merge).
    assert _merge_argv_count(world) == 1
    # The ship was the orchestrator's (D2): one push, no agent push.
    _ship_argv_pins(world)
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.DONE
    assert row.compressed is True


def _compressed_row_at_stage2_verified(world: World, run_id: str) -> None:
    """Hand-shape the trial's crash shape (D6): a compressed row parked
    at stage2_verified over the lane's worktree and branch."""
    world.ledger.execute(
        "UPDATE run SET state = 'stage2_verified', branch = ?, worktree = ?, "
        "compressed = 1, no_merge = 1 WHERE run_id = ?",
        (world.branch, str(world.worktree), run_id),
    )


def test_ship_refusal_fails_the_run_from_stage2_verified(tmp_path: Path) -> None:
    # The trial's crash, now typed (C6): a compressed row parked at
    # stage2_verified whose remote branch exists and DIVERGED while the
    # remote-tracking ref is absent -> the ship computes a plain push ->
    # it dies non-fast-forward -> FAILED with ship:Tooling (the
    # wildcard FAIL row from STAGE2_VERIFIED, #2460), and no create
    # argv ever ran.
    from fixtures.git_repo import git

    world = make_world(tmp_path, plan_text=PLAN_TEXT_DOCS_ONLY)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    world.push_branch()
    # Rewrite local history (a tree change pins the new sha) ...
    fixture = world.worktree / "harness" / "src" / "fixture.py"
    fixture.write_text("x = 2\n", encoding="utf-8")
    git("add", "--", "harness/src/fixture.py", cwd=world.worktree)
    git("commit", "-q", "--amend", "-m", "feat(harness): amended (#2399)", cwd=world.worktree)
    # ... and stale the remote-tracking ref, so push_mode_of computes a
    # plain push against a diverged remote.
    git("update-ref", "-d", f"refs/remotes/origin/{world.branch}", cwd=world.main)
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-ship-refusal",
        chunk_id=9,
        clock=world.clock,
    )
    _compressed_row_at_stage2_verified(world, run.run_id)
    world.script_gh(FakeResult(returncode=0, stdout=b"[]"))  # the detection read
    outcome = resume_run(world.seams, run.run_id)
    assert outcome.state is RunState.FAILED
    assert outcome.verdict is Verdict.FAILED
    assert outcome.error_reason == "ship:Tooling"
    row = get_run(world.ledger, run.run_id)
    assert row is not None
    assert row.state is RunState.FAILED
    assert row.error_reason == "ship:Tooling"
    # The push died before the create; the failed push was the plain
    # spelling (no lease — the tracking ref was absent).
    assert not [argv for argv in world.runner.calls if "create" in argv]
    pushes = [argv for argv in world.runner.calls if "push" in argv]
    assert len(pushes) == 1
    assert "--force-with-lease" not in pushes[0]


def test_ship_is_idempotent_when_the_pr_exists(tmp_path: Path) -> None:
    # C7: the same parked row, but the detection read finds an open PR
    # -> ExistingPr: zero push, zero create; the PR facts verify; the
    # row passes PR_OPEN with pr pinned by _record_pr_facts.
    world = make_world(tmp_path, plan_text=PLAN_TEXT_DOCS_ONLY)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-ship-idempotent",
        chunk_id=9,
        clock=world.clock,
    )
    _compressed_row_at_stage2_verified(world, run.run_id)
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps([{"number": ISSUE, "url": f"https://x/pr/{ISSUE}"}]).encode(),
        )
    )  # the detection read: one open PR
    world.script_pull()  # verify_pr_facts' pull_get
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": f"Closes #{ISSUE}"}).encode())
    )
    world.script_pull()  # _record_pr_facts
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    outcome = resume_run(world.seams, run.run_id)
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    row = get_run(world.ledger, run.run_id)
    assert row is not None
    assert row.pr == ISSUE
    assert row.verified_sha == world.head()
    assert not [argv for argv in world.runner.calls if "push" in argv]
    assert not [argv for argv in world.runner.calls if "create" in argv]
    ships = [
        event
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.ship"
    ]
    assert len(ships) == 1
    assert ships[0].data["outcome"] == "ExistingPr"
    assert ships[0].data["pr"] == ISSUE


def test_resume_stage2_verified_compressed_ships_without_rerunning(tmp_path: Path) -> None:
    # C8, the trial fixture (D6): a compressed row parked at
    # stage2_verified over a lane with two commits and the spilled
    # stage-2 evidence, NO agent playbooks armed. resume_run ships from
    # the ledger row alone — zero agent spawns, one push argv.
    world = make_world(tmp_path, plan_text=PLAN_TEXT_DOCS_ONLY, playbooks={})
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-trial-resume",
        chunk_id=9,
        clock=world.clock,
    )
    _compressed_row_at_stage2_verified(world, run.run_id)
    stage_run_id = record_spawn(
        world.ledger,
        run_id=run.run_id,
        stage=2,
        attempt=1,
        agent_kind="implementer",
        model=None,
        session_id="ses_i1",
        pid=4242,
        boot_id=None,
        startticks=None,
        clock=world.clock,
    )
    record_exit(world.ledger, stage_run_id, exit_code=0, clock=world.clock)
    spill = world.home / "runs" / run.run_id / "stage2-1-evidence.txt"
    spill.parent.mkdir(parents=True, exist_ok=True)
    spill.write_text("gates:\ntests_added: 2\n", encoding="utf-8")
    set_stage_report_path(world.ledger, stage_run_id, str(spill))
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = resume_run(world.seams, run.run_id)
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    # Zero agent spawns: verified stages are never re-run; the walk
    # ships from the ledger row alone.
    assert world.agent.spawn_count("planner") == 0
    assert world.agent.spawn_count("implementer") == 0
    assert world.agent.spawn_count("reviewer") == 0
    pushes = [argv for argv in world.runner.calls if "push" in argv]
    assert len(pushes) == 1
    row = get_run(world.ledger, run.run_id)
    assert row is not None
    assert row.pr == ISSUE


def test_fixup_round_pushes_with_force_with_lease(tmp_path: Path) -> None:
    # C9 (D7): the fixer cannot push under the deny list — the
    # orchestrator pushes the round's commits after the gates verify
    # clean, with --force-with-lease (the fixer amended, so history
    # diverged), and FIXUP_PUSHED applies.
    from fixtures.git_repo import git

    world = make_world(tmp_path)

    def fixer_amends() -> None:
        fixture = world.worktree / "harness" / "src" / "fixture.py"
        fixture.write_text("x = 3\n", encoding="utf-8")
        git("add", "--", "harness/src/fixture.py", cwd=world.worktree)
        git(
            "commit",
            "-q",
            "--amend",
            "-m",
            "feat(harness): the fixture fix (#2399)",
            cwd=world.worktree,
        )

    world.agent.playbooks[("fixer", 1)] = AgentPlaybook(
        final_text="fixed", session_id="ses_f1", on_exit=fixer_amends
    )
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_failing()
    world.script_status(check="FAIL")  # the fixup task's pr_status read
    world.script_status(check="FAIL")  # the bundle's status child
    world.script_diffstat()
    world.script_pull()  # the fixer prompt's pull read
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.fixup_attempts == 1
    pushes = [argv for argv in world.runner.calls if "push" in argv]
    assert len(pushes) == 2
    ship_push, fixup_push = pushes
    assert fixup_push == [
        "git",
        "-C",
        str(world.worktree),
        "push",
        "--force-with-lease",
        "origin",
        world.branch,
    ]
    assert "--force-with-lease" not in ship_push
    ships = [
        event
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.ship"
    ]
    assert len(ships) == 1


def test_fixup_path_fail_bundle_fixup_green(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    world.agent.playbooks[("fixer", 1)] = AgentPlaybook(final_text="fixed", session_id="ses_f1")
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_failing()  # wait(1) + the failing status read
    world.script_status(check="FAIL")  # the fixup task's pr_status read
    world.script_status(check="FAIL")  # the bundle's status child
    world.script_diffstat()  # the bundle's diffstat read
    world.script_pull()  # the fixer prompt's pull read
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.fixup_attempts == 1
    assert world.agent.spawn_count("fixer") == 1
    fixer_calls = world.agent.calls_of("fixer")
    assert "<<<DISCIPLINE" in fixer_calls[0].prompt
    assert "FAILURE_BUNDLE" in fixer_calls[0].prompt


def test_fixup_exhaustion_caps_at_three(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    world.agent.playbooks.update(
        {
            ("fixer", attempt): AgentPlaybook(exit_code=1, final_text="still broken")
            for attempt in range(1, FIXUP_MAX_ATTEMPTS + 1)
        }
    )
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_failing()  # the one watch that enters the loop
    for _round in range(FIXUP_MAX_ATTEMPTS):
        world.script_status(check="FAIL")  # the fixup task's read
        world.script_status(check="FAIL")  # the bundle's status child
        world.script_diffstat()
        world.script_pull()
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.FAILED
    assert outcome.error_reason == "fixup_exhausted"
    # The bound is asserted on the exhaustion path: three spawns, no fourth.
    assert world.agent.spawn_count("fixer") == FIXUP_MAX_ATTEMPTS
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.fixup_attempts == FIXUP_MAX_ATTEMPTS


def test_watch_conflict_reenters_watches_again_without_a_rebase(tmp_path: Path) -> None:
    # A mid-watch move (BehindOrDirty) re-enters the WATCHING arm; the
    # re-entry reconcile is one status read — under the 2027-01-01
    # non-strict policy a merely-behind base needs no rebase and no
    # re-run, so the second watch starts with NO rebase child anywhere
    # and no fixer.
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    # watch exit 3 (behind/dirty, no failed checks) + the status read;
    # the re-entry reconcile then re-reads the base (non-DIRTY).
    world.script_bash(FakeResult(returncode=3, stdout=b"behind\n"))
    world.script_status()
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert _rebase_children(world) == []
    assert world.agent.spawn_count("fixer") == 0


def test_watch_conflict_with_a_dirty_base_becomes_fixup(tmp_path: Path) -> None:
    # The one conflict route: the re-entry reconcile's status read
    # reports DIRTY and the fixup round takes over through the table's
    # conflict row — exactly the route a RebaseConflict used to take.
    world = make_world(tmp_path)
    world.agent.playbooks[("fixer", 1)] = AgentPlaybook(final_text="rebased by hand")
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_bash(FakeResult(returncode=3, stdout=b"behind\n"))
    world.script_status()
    # The re-entry reconcile's status read: DIRTY.
    world.script_reconcile_dirty()
    # The fixup round's pr_status (no failed checks → the rebase task).
    world.script_status()
    world.script_pull()  # the fixer prompt's pull
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert world.agent.spawn_count("fixer") == 1
    assert _rebase_children(world) == []


# --- the watch counts the ruleset's required checks only (#2521) ---


def _watch_children(world: World) -> tuple[list[str], list[str]]:
    """The watch's two verb children: the ``wait`` and the typed status
    read right after it (the reconcile's and the merge snapshot's status
    reads are not the watch's)."""
    verbs = [
        argv
        for argv in world.runner.calls
        if argv[:2] == ["bash", str(world.seams.script)] and argv[2] in ("wait", "status")
    ]
    wait_at = next(i for i, argv in enumerate(verbs) if argv[2] == "wait")
    return verbs[wait_at], verbs[wait_at + 1]


def test_watch_carries_the_rulesets_required_contexts(tmp_path: Path) -> None:
    # #2521: both watch verb children carry the live ruleset contexts as
    # the --required filter; a clean green watch leaves no dispatch.watch
    # NOTE, and the row parks exactly as before.
    world = make_world(tmp_path)
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    wait, read = _watch_children(world)
    assert wait[-2:] == ["--required", "CI"]
    assert read[-2:] == ["--required", "CI"]
    assert _notes_of(world, "dispatch.watch") == []


def test_watch_green_with_a_failed_advisory_check_stays_green(tmp_path: Path) -> None:
    # Ruling Q2 through the harness: Code Coverage is advisory on Rust
    # PRs. The child exits 0 and the read names the red advisory check —
    # the outcome is the green transition (READY_FOR_MERGE, no fixer,
    # no fixup attempt) plus one NOTE naming the check.
    world = make_world(tmp_path)
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green(advisory=ADVISORY_FAIL_ROW)
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    assert world.agent.spawn_count("fixer") == 0
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.fixup_attempts == 0
    notes = _notes_of(world, "dispatch.watch")
    assert [(note.data["outcome"], note.data["advisory_failed"]) for note in notes] == [
        ("green", ["Code Coverage"])
    ]


def test_watch_with_an_unreadable_ruleset_counts_every_check(tmp_path: Path) -> None:
    # An unreadable ruleset is not a park: the filter is unknown (no
    # --required flag — every check deciding, the pre-#2521 behaviour)
    # and one NOTE records the fact; the walk proceeds unchanged.
    world = make_world(tmp_path)
    world.runner.standing(list(ruleset_list_argv()), transport_failure())
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    wait, read = _watch_children(world)
    assert "--required" not in wait
    assert "--required" not in read
    notes = _notes_of(world, "dispatch.watch")
    assert [note.data["required_contexts"] for note in notes] == ["unknown"]


def test_fixup_task_ignores_a_failed_advisory_check(tmp_path: Path) -> None:
    # The conflict route with a red advisory check beside it: the fixup
    # round's task read counts the REQUIRED checks only, so the task is
    # the rebase one — no failure bundle is built (no diffstat read).
    world = make_world(tmp_path)
    world.agent.playbooks[("fixer", 1)] = AgentPlaybook(final_text="rebased by hand")
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_bash(FakeResult(returncode=3, stdout=b"behind\n"))
    world.script_status()
    world.script_reconcile_dirty()
    world.script_status(advisory=ADVISORY_FAIL_ROW)  # the fixup task's read
    world.script_pull()  # the fixer prompt's pull
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert world.agent.spawn_count("fixer") == 1
    assert [argv for argv in world.runner.calls if "changedFiles" in argv] == []
    # The status reads in order: the entry reconcile, the watch's
    # follow-up, the DIRTY re-entry reconcile, the fixup task's, the
    # post-fixup reconcile and watch read — the reconciles read the merge
    # state only and carry no filter; every deciding read carries it.
    status_reads = [
        argv
        for argv in world.runner.calls
        if argv[:2] == ["bash", str(world.seams.script)] and argv[2] == "status"
    ]
    assert [argv[-2:] for argv in status_reads] == [
        ["2399", "--json"],
        ["--required", "CI"],
        ["2399", "--json"],
        ["--required", "CI"],
        ["2399", "--json"],
        ["--required", "CI"],
    ]


def test_crash_records_failed_before_reraising(tmp_path: Path) -> None:
    # #2460 item 2: an escaping HarnessError records `failed` with
    # error_reason crash:<Type> BEFORE re-raising — the ledger never
    # disagrees with reality (the trial crash left stage2_verified with
    # error_reason NULL and no failed event).
    world = make_world(tmp_path)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-crash",
        chunk_id=9,
        clock=world.clock,
    )
    world.ledger.execute(
        "UPDATE run SET state = 'pr_open', branch = NULL, worktree = ?, no_merge = 1 "
        "WHERE run_id = ?",
        (str(world.worktree), run.run_id),
    )
    # A NON-transport program fault out of the PR_OPEN arm (#2465 E11):
    # _record_pr_facts raises Tooling (the run names no branch) — the
    # crash guard records crash:<Type> BEFORE re-raising. The transport
    # half of this test's old assertion MOVED to the park tests
    # (test_unguarded_transport_parks_via_crash_guard: park, not fail —
    # stronger), where it is recorded again.
    with pytest.raises(Tooling):
        resume_run(world.seams, run.run_id)
    row = get_run(world.ledger, run.run_id)
    assert row is not None
    assert row.state is RunState.FAILED
    assert row.error_reason == "crash:Tooling"


def test_watch_timeout_fails_with_pr_recorded(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_bash(FakeResult(returncode=2, stdout=b"pending\n"))
    world.script_status(check="PENDING")
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.FAILED
    assert outcome.error_reason == "watch_timeout"
    assert outcome.pr == ISSUE
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.pr == ISSUE


def test_abort_stops_only_recorded_pids_and_removes_nothing(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-this",
        chunk_id=9,
        clock=world.clock,
    )
    world.ledger.execute(
        "UPDATE run SET state = 'stage2_running', worktree = ? WHERE run_id = ?",
        (str(world.worktree), run.run_id),
    )
    record_spawn(
        world.ledger,
        run_id=run.run_id,
        stage=1,
        attempt=1,
        agent_kind="planner",
        model=None,
        session_id=None,
        pid=501,
        boot_id="boot-w",
        startticks=777,
        clock=world.clock,
    )
    record_spawn(
        world.ledger,
        run_id=run.run_id,
        stage=2,
        attempt=1,
        agent_kind="implementer",
        model=None,
        session_id=None,
        pid=502,  # no proc entry: dead
        boot_id="boot-w",
        startticks=888,
        clock=world.clock,
    )
    foreign = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-foreign",
        chunk_id=9,
        clock=world.clock,
    )
    record_spawn(
        world.ledger,
        run_id=foreign.run_id,
        stage=1,
        attempt=1,
        agent_kind="planner",
        model=None,
        session_id=None,
        pid=601,
        boot_id="boot-w",
        startticks=999,
        clock=world.clock,
    )
    _plant_proc(world.proc, 501, 777)
    _plant_proc(world.proc, 601, 999)
    outcome = abort_run(world.seams, run.run_id)
    assert outcome.state is RunState.ABORTED
    # Only this run's live recorded pid was signalled; the dead one and
    # the foreign run's child were never signalled.
    assert outcome.signalled == (501,)
    # The escalation law (D8): SIGTERM first, and SIGKILL follows only
    # for a pid whose identity still matches after the grace sleep.
    assert world.killer.signals == [(501, signal.SIGTERM), (501, signal.SIGKILL)]
    # Abort removes nothing: zero removal argv.
    assert _remove_argv_count(world) == 0
    foreign_row = get_run(world.ledger, foreign.run_id)
    assert foreign_row is not None
    assert foreign_row.state is RunState.ADMITTED


def test_abort_sigterm_death_in_grace_skips_sigkill(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-grace",
        chunk_id=9,
        clock=world.clock,
    )
    world.ledger.execute(
        "UPDATE run SET state = 'stage3_running', worktree = ? WHERE run_id = ?",
        (str(world.worktree), run.run_id),
    )
    record_spawn(
        world.ledger,
        run_id=run.run_id,
        stage=3,
        attempt=1,
        agent_kind="reviewer",
        model=None,
        session_id="ses_r1",
        pid=701,
        boot_id="boot-w",
        startticks=1234,
        clock=world.clock,
    )
    _plant_proc(world.proc, 701, 1234)
    # The SIGTERM lands: the child dies inside the grace window (the
    # fake proc entry goes away), so no SIGKILL ever fires.
    world.killer.on_signal = lambda pid, sig: _kill_fake_proc(world.proc, pid)
    outcome = abort_run(world.seams, run.run_id)
    assert outcome.state is RunState.ABORTED
    assert outcome.signalled == (701,)
    assert world.killer.signals == [(701, signal.SIGTERM)]


def _kill_fake_proc(proc: Path, pid: int) -> None:
    (proc / str(pid) / "stat").unlink(missing_ok=True)


def _plant_proc(proc: Path, pid: int, startticks: int) -> None:
    pid_dir = proc / str(pid)
    pid_dir.mkdir(exist_ok=True)
    fields = " ".join(str(i) for i in range(3, 22))
    (pid_dir / "stat").write_text(f"{pid} (agent) {fields} {startticks} 0 0\n", encoding="utf-8")


def _parked_run(world: World, *, issue: int = ISSUE) -> str:
    """A run row parked at READY_FOR_MERGE over the pushed branch."""
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-parked",
        chunk_id=9,
        clock=world.clock,
    )
    world.ledger.execute(
        "UPDATE run SET state = 'ready_for_merge', branch = ?, worktree = ?, pr = ?, "
        "verified_sha = ?, no_merge = 1 WHERE run_id = ?",
        (world.branch, str(world.worktree), issue, world._current_head(), run.run_id),
    )
    return run.run_id


def _watching_row(world: World, *, verified_sha: str) -> str:
    """A run row parked at WATCHING over the pushed branch (the trial's
    resume shape, chunk-14 D2t; the stale-sha variant is A5's foreign
    drift)."""
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-watching",
        chunk_id=9,
        clock=world.clock,
    )
    world.ledger.execute(
        "UPDATE run SET state = 'watching', branch = ?, worktree = ?, pr = ?, "
        "verified_sha = ?, no_merge = 0 WHERE run_id = ?",
        (world.branch, str(world.worktree), ISSUE, verified_sha, run.run_id),
    )
    return run.run_id


def test_finish_after_byhand_merge_closes_and_tears_down(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    world.push_branch()
    run_id = _parked_run(world)
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": _MERGE_SHA}}).encode(),
        ),  # watch-merge confirms
        FakeResult(returncode=0, stdout=world.pull_row(ISSUE, world.head())),  # the URL read
    )
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = finish_run(world.seams, run_id)
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    calls = world.runner.calls
    post_index = next(i for i, argv in enumerate(calls) if "POST" in argv)
    patch_index = next(i for i, argv in enumerate(calls) if "PATCH" in argv)
    assert post_index < patch_index
    assert _remove_argv_count(world) == 1
    assert not world.worktree.exists()


def test_finish_replay_makes_zero_writes(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    world.push_branch()
    run_id = _parked_run(world)
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": _MERGE_SHA}}).encode(),
        ),
        FakeResult(returncode=0, stdout=world.pull_row(ISSUE, world.head())),
    )
    _closure_children(world, body=f"Closes #{ISSUE}")
    first = finish_run(world.seams, run_id)
    assert first.state is RunState.DONE
    before = len(world.runner.calls)
    second = finish_run(world.seams, run_id)
    assert second.state is RunState.DONE
    # The replay: zero new children (no POST/PATCH, no removal).
    assert len(world.runner.calls) == before


def _milestone_children(
    world: World, *, milestones_page: bytes, issue_milestone: str | None, assign: bool
) -> None:
    world.script_gh(api_ok(milestones_page))  # milestone_create's list (state=all)
    if milestones_page == b"[]":
        world.script_gh(
            api_ok(json.dumps({"number": 7, "title": "pipeline-harness"}).encode())
        )  # the create POST
    # The REST shape: the milestone rides as {"title": ...} or null.
    issue_row = {
        "number": ISSUE,
        "title": "the fixture issue",
        "state": "OPEN",
        "milestone": {"title": issue_milestone} if issue_milestone is not None else None,
    }
    world.script_gh(api_ok(json.dumps(issue_row).encode()))  # issue_get
    if issue_milestone is None:
        # issue_milestone_set resolves the name over the list first; the
        # create just made it, so the resolution read sees it.
        world.script_gh(
            api_ok(
                json.dumps([{"number": 7, "title": "pipeline-harness", "state": "open"}]).encode()
            )
        )
        if assign:
            world.script_gh(FakeResult(returncode=0))  # gh issue edit --milestone


def test_milestone_ensured_and_assigned_once(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    _milestone_children(world, milestones_page=b"[]", issue_milestone=None, assign=True)
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = run_dispatch(world.seams, _spec(world, milestone="pipeline-harness"))
    assert outcome.state is RunState.READY_FOR_MERGE
    calls = world.runner.calls
    create_posts = [
        argv
        for argv in calls
        if "POST" in argv and any("milestones" in element for element in argv)
    ]
    assert len(create_posts) == 1
    edits = [argv for argv in calls if "--milestone" in argv]
    assert len(edits) == 1

    # The second run (the first is parked, so the test marks it done,
    # and the world drops the created lane so the forward create can run
    # again): the milestone exists and the issue carries it — zero write
    # calls (the fake scripts reads only; a write would run dry loudly).
    world.ledger.execute("UPDATE run SET state = 'done' WHERE run_id = ?", (outcome.run_id,))
    from fixtures.git_repo import git

    git("worktree", "remove", "--force", str(world.worktree), cwd=world.main)
    git("branch", "-D", world.branch, cwd=world.main)
    git("update-ref", "-d", f"refs/remotes/origin/{world.branch}", cwd=world.main)
    # The upstream's copy too — the next fetch --prune would restore it.
    git("branch", "-D", world.branch, cwd=world.upstream)
    before = len(world.runner.calls)
    _milestone_children(
        world,
        milestones_page=json.dumps(
            [{"number": 7, "title": "pipeline-harness", "state": "open"}]
        ).encode(),
        issue_milestone="pipeline-harness",
        assign=False,
    )
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    second = run_dispatch(world.seams, _spec(world, milestone="pipeline-harness"))
    assert second.state is RunState.READY_FOR_MERGE
    writes_after = [
        argv
        for argv in world.runner.calls[before:]
        if "--method" in argv and ("POST" in argv or "PATCH" in argv)
    ]
    assert writes_after == []


def test_milestone_skips_issue_with_milestone(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    _milestone_children(
        world,
        milestones_page=json.dumps(
            [{"number": 7, "title": "pipeline-harness", "state": "open"}]
        ).encode(),
        issue_milestone="other-milestone",
        assign=False,
    )
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = run_dispatch(world.seams, _spec(world, milestone="pipeline-harness"))
    assert outcome.state is RunState.READY_FOR_MERGE
    # Zero edit calls (the issue already carries a milestone); the note
    # event landed in the JSONL log.
    assert not [argv for argv in world.runner.calls if "--milestone" in argv]
    notes = [
        event
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.milestone"
    ]
    assert len(notes) == 1


def test_resume_does_not_rerun_verified_stages(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    world.push_branch()
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-resume",
        chunk_id=9,
        clock=world.clock,
    )
    world.ledger.execute(
        "UPDATE run SET state = 'stage2_verified', branch = ?, worktree = ?, no_merge = 1 "
        "WHERE run_id = ?",
        (world.branch, str(world.worktree), run.run_id),
    )
    # The pre-crash stage history: exits recorded (§6a's facts).
    first = record_spawn(
        world.ledger,
        run_id=run.run_id,
        stage=1,
        attempt=1,
        agent_kind="planner",
        model=None,
        session_id="ses_p1",
        pid=4242,
        boot_id=None,
        startticks=None,
        clock=world.clock,
    )
    record_exit(world.ledger, first, exit_code=0, clock=world.clock)
    second = record_spawn(
        world.ledger,
        run_id=run.run_id,
        stage=2,
        attempt=1,
        agent_kind="implementer",
        model=None,
        session_id="ses_i1",
        pid=4243,
        boot_id=None,
        startticks=None,
        clock=world.clock,
    )
    record_exit(world.ledger, second, exit_code=0, clock=world.clock)
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = resume_run(world.seams, run.run_id)
    assert outcome.state is RunState.READY_FOR_MERGE
    # Stages 1 and 2 never re-ran; stage 3 ran exactly once.
    assert world.agent.calls_of("planner") == []
    assert world.agent.calls_of("implementer") == []
    assert world.agent.spawn_count("reviewer") == 1


def test_resume_dead_session_with_landed_commits_sends_resume_message(
    tmp_path: Path,
) -> None:
    world = make_world(tmp_path)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-dead",
        chunk_id=9,
        clock=world.clock,
    )
    world.ledger.execute(
        "UPDATE run SET state = 'stage2_running', branch = ?, worktree = ?, no_merge = 1 "
        "WHERE run_id = ?",
        (world.branch, str(world.worktree), run.run_id),
    )
    record_spawn(
        world.ledger,
        run_id=run.run_id,
        stage=2,
        attempt=1,
        agent_kind="implementer",
        model=None,
        session_id="ses_i1",
        pid=4242,  # not planted in the fake proc tree: dead
        boot_id="boot-w",
        startticks=777,
        clock=world.clock,
    )
    world.agent.playbooks[("implementer", 2)] = AgentPlaybook(
        final_text=stage_report_text(
            9,
            2,
            gates_rows='    - {cmd: "uv run pytest .", exit: 0, passed: 2, failed: 0}\n',
        ),
        session_id="ses_i2",
    )
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = resume_run(world.seams, run.run_id)
    assert outcome.state is RunState.READY_FOR_MERGE
    # The resume (not a fresh spawn) carried the session and the
    # LANDED_STATE part (docs/agent_dispatch.org §4).
    resumes = [call for call in world.agent.calls if call.verb == "resume"]
    assert len(resumes) == 1
    assert resumes[0].session_id == "ses_i1"
    assert "<<<LANDED_STATE" in resumes[0].prompt
    # The resumed stage 2 spilled the evidence too: stage 3's §3 handoff
    # is data on disk, not process memory — the reviewer prompt carries
    # the spilled text verbatim.
    stage2 = latest_stage_run(world.ledger, run.run_id, 2)
    assert stage2 is not None
    assert stage2.report_path is not None
    spill = Path(stage2.report_path).read_text(encoding="utf-8")
    reviewers = world.agent.calls_of("reviewer")
    assert len(reviewers) == 1
    assert "<<<EVIDENCE" in reviewers[0].prompt
    assert spill in reviewers[0].prompt


def test_resume_from_watch_timeout_reenters_watching(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    run_id = _parked_run(world)
    world.ledger.execute(
        "UPDATE run SET state = 'failed', error_reason = 'watch_timeout' WHERE run_id = ?",
        (run_id,),
    )
    _gh_pulls(world, 1)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = resume_run(world.seams, run_id)
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED


def test_from_pr_open_supervised_entry(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    world.create_worktree()
    world.push_branch()
    _gh_pulls(world, 3)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = run_dispatch(world.seams, _spec(world, from_state=RunState.PR_OPEN))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.worktree == str(world.worktree)
    assert row.pr == ISSUE
    assert row.verified_sha == world.head()


def test_from_terminal_state_refuses(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    with pytest.raises(Usage):
        run_dispatch(world.seams, _spec(world, from_state=RunState.DONE))


def test_merge_guard_refusal_other_than_unclean_fails(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _refusal_children(world)
    _reeval_status_children(world)  # the re-evaluation's fresh snapshot
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.FAILED
    assert outcome.error_reason is not None
    assert outcome.error_reason.startswith("merge_refused:")
    # The D2 bound (#2465): one re-issue, each attempt preceded by a
    # fresh read — then the typed refusal. A real refusal is terminal,
    # never a park.
    assert _merge_argv_count(world) == 2


def test_merge_dirty_base_becomes_fixup(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    world.agent.playbooks[("fixer", 1)] = AgentPlaybook(final_text="rebased by hand")
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    # The merge snapshot says BEHIND (main moved) — the guard refuses
    # before any merge call; the re-entry reconcile's status read then
    # reports DIRTY and the fixup round takes over (D5 + the 2027-01-01
    # conflict-only reconcile).
    world.script_status(merge_state="BEHIND")
    _merge_guard_children(world)
    world.script_reconcile_dirty()
    # The fixup round: pr_status (no failed checks → the rebase task).
    world.script_status()
    world.script_pull()  # the fixer prompt's pull read
    # The fixup pushed: the second watch is green and the merge runs
    # for real — through the guards to the finish.
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    # The first attempt's guard refused pre-call: exactly one merge
    # argv ran, and only after the fixup.
    assert _merge_argv_count(world) == 1
    assert world.agent.spawn_count("fixer") == 1
    assert _rebase_children(world) == []
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.fixup_attempts == 1


# --- the transport park (#2465 D4; the plan's E1-E12) ---


def _park_notes(world: World) -> list[Event]:
    """The walk's dispatch.park NOTE events (one per park)."""
    return [
        event
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.park"
    ]


def _merge_guard_children(world: World) -> None:
    """The merge guard's queued ``gh`` children: the draft/labels read
    and the main-CI listing. The ruleset read is the world's standing
    answer (``World.answer_rulesets``), not a queued child."""
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"isDraft": False}).encode()),
        FakeResult(returncode=0, stdout=json.dumps([world.green_main_run()]).encode()),
    )


def test_transport_blip_is_invisible(tmp_path: Path) -> None:
    # E1: ONE transport failure at each of three layers in sequence —
    # a watch follow-up read exit 6 once (the wrapper retries), a
    # pull_get read failing once (the client retries), a merge snapshot
    # exit 6 once (the wrapper retries) — and the full happy-path merge
    # run is DONE with zero park notes. Written first to pin the
    # invisible-blip acceptance as one test (RED only in composition:
    # the layers went green with Phases B-D).
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    # layer 1: the watch child is green; the follow-up read's first
    # attempt exits 6, the second serves green.
    world.script_bash(FakeResult(returncode=0, stdout=b"all green\n"))
    world.script_bash(FakeResult(returncode=6, stdout=b""))
    world.script_status()
    # layer 2: the merge snapshot's first attempt exits 6.
    world.script_bash(FakeResult(returncode=6, stdout=b""))
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    # layer 3: one pull_get read fails once before the finish flow's URL
    # read — the client's bounded retry absorbs it.
    world.script_gh(FakeResult(returncode=1, stdout=b""))
    world.script_pull()
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    assert _park_notes(world) == []


def test_watch_transport_exhaustion_parks_and_resume_completes(tmp_path: Path) -> None:
    # E2: the watch follow-up read exits 6 five times -> the run PARKS
    # at WATCHING (verdict pending, error_reason NULL, one dispatch.park
    # note — touch watch, attempts 5); the resume then completes to DONE
    # over green rows. Today: crash:Transport FAILED (verdict failed).
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_bash(FakeResult(returncode=0, stdout=b"all green\n"))
    for _ in range(5):
        world.script_bash(FakeResult(returncode=6, stdout=b""))
    world.script_pull()  # the park's lenient URL read
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.verdict is Verdict.PENDING
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.WATCHING
    assert row.error_reason is None
    notes = _park_notes(world)
    assert len(notes) == 1
    assert notes[0].data["reason"] == "transport"
    assert notes[0].data["touch"] == "watch"
    assert notes[0].data["attempts"] == 5
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    resumed = resume_run(world.seams, outcome.run_id)
    assert resumed.state is RunState.DONE
    assert resumed.verdict is Verdict.COMPLETED


def test_merge_child_failure_with_merged_readback_never_reissues(tmp_path: Path) -> None:
    # E3: at the MERGING arm the merge child fails and the read-back
    # says MERGED — the walk proceeds through MERGED to DONE with
    # exactly one merge argv (the arm-level twin of the merge verb's
    # C1; today: merge_refused:guard FAILED).
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_guard_children(world)
    world.script_gh(
        FakeResult(returncode=1, stderr=b"refused"),  # the merge child
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": _MERGE_SHA}}).encode(),
        ),  # the read-back: MERGED
    )
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": _MERGE_SHA}}).encode(),
        ),  # the finish flow's confirmation
    )
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    assert _merge_argv_count(world) == 1


def test_merge_guard_refusal_after_reevaluation_is_typed_failure(tmp_path: Path) -> None:
    # E4: the merge child fails, the read-back says OPEN, the fresh
    # bounded attempt's snapshot carries a failing check — the TYPED
    # guard's name reaches the row (merge_refused:ChecksFailing, not
    # the generic merge_refused:guard), and it is a failure, never a
    # park.
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_guard_children(world)
    world.script_gh(
        FakeResult(returncode=1, stderr=b"refused"),  # the merge child
        FakeResult(returncode=0, stdout=json.dumps({"state": "OPEN"}).encode()),  # read-back
    )
    world.script_status(check="FAIL")  # the re-evaluation's fresh snapshot
    _merge_guard_children(world)
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.FAILED
    assert outcome.error_reason == "merge_refused:ChecksFailing"
    assert _park_notes(world) == []


def test_finish_tail_transport_parks_at_merged_and_resume_closes(tmp_path: Path) -> None:
    # E5: the walk reaches MERGED; the finish flow's first read
    # transports persistently -> parked at MERGED (touch finish); the
    # resume runs closures + teardown to DONE with zero duplicate
    # closure writes (the park interrupted before any write).
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    for _ in range(5):
        world.script_gh(FakeResult(returncode=1, stdout=b""))
    world.script_pull()  # the park's lenient URL read
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.verdict is Verdict.PENDING
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.MERGED
    assert row.error_reason is None
    notes = _park_notes(world)
    assert len(notes) == 1
    assert notes[0].data["touch"] == "finish"
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps({"state": "MERGED", "mergeCommit": {"oid": _MERGE_SHA}}).encode(),
        ),  # the resume's confirmation
    )
    world.script_pull()
    _closure_children(world, body=f"Closes #{ISSUE}")
    resumed = resume_run(world.seams, outcome.run_id)
    assert resumed.state is RunState.DONE
    posts = [argv for argv in world.runner.calls if "POST" in argv]
    assert len(posts) == 1


def test_ship_transport_parks_and_resume_ships_idempotently(tmp_path: Path) -> None:
    # E6: the ship's push exits 128 five times -> parked at the verified
    # state (the row unchanged); the resume's detection finds the PR
    # (scripted present) -> ExistingPr, zero second create, zero second
    # push. Today: ship:Tooling FAILED.
    world = make_world(tmp_path, playbooks={})
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-ship-park",
        chunk_id=9,
        clock=world.clock,
    )
    world.ledger.execute(
        "UPDATE run SET state = 'stage3_verified', branch = ?, worktree = ?, no_merge = 1 "
        "WHERE run_id = ?",
        (world.branch, str(world.worktree), run.run_id),
    )
    world.script_gh(FakeResult(returncode=0, stdout=b"[]"))  # the detection read
    world.runner.append_script("git", FakeResult(returncode=1))  # push_mode_of: no tracking ref
    world.runner.append_script(
        "git", FakeResult(returncode=0, stdout=f"{world.branch}\n".encode())
    )  # the branch read
    for _ in range(5):
        world.runner.append_script("git", FakeResult(returncode=128))  # the push attempts
    outcome = resume_run(world.seams, run.run_id)
    assert outcome.verdict is Verdict.PENDING
    row = get_run(world.ledger, run.run_id)
    assert row is not None
    assert row.state is RunState.STAGE3_VERIFIED
    assert row.error_reason is None
    notes = _park_notes(world)
    assert len(notes) == 1
    assert notes[0].data["touch"] == "ship"
    # The resume: the PR-list detection finds the PR -> ExistingPr.
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps([{"number": ISSUE, "url": f"https://x/pr/{ISSUE}"}]).encode(),
        )
    )
    world.script_pull()  # verify_pr_facts' pull_get
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": f"Closes #{ISSUE}"}).encode())
    )
    world.script_pull()  # _record_pr_facts' pull_get
    world.runner.append_script("git", FakeResult(returncode=1))  # the resume's push_mode_of
    world.runner.append_script(
        "git", FakeResult(returncode=0, stdout=f"{world.branch}\n".encode())
    )  # the resume's branch read
    for _ in range(2):
        world.runner.append_script(
            "git", FakeResult(returncode=0, stdout=f"{world.head()}\n".encode())
        )  # the resume's rev-parse HEAD reads (verify + record)
    for _ in range(2):
        world.runner.append_script(
            "git", FakeResult(returncode=0, stdout=f"{world.head()}\n".encode())
        )  # the entry reconcile's before/after head reads (uptodate)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    resumed = resume_run(world.seams, run.run_id)
    assert resumed.state is RunState.READY_FOR_MERGE
    assert resumed.verdict is Verdict.PARKED
    assert not [argv for argv in world.runner.calls if "create" in argv]
    pushes = [argv for argv in world.runner.calls if "push" in argv]
    assert len(pushes) == 5  # the five failed attempts; zero after
    ships = [
        event
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.ship"
    ]
    assert ships[-1].data["outcome"] == "ExistingPr"


def test_compressed_ship_transport_parks_and_resume_ships_idempotently(tmp_path: Path) -> None:
    # E15 (T1): the trial's exact shape — a COMPRESSED row parked at
    # stage2_verified (compressed=1) whose ship push transports parks
    # through the same _ship arm and the same except Transport (the
    # walk's ship arm routes STAGE2_VERIFIED+compressed into the same
    # call as STAGE3_VERIFIED), and the resume ships idempotently to the
    # park end. The trial run 9788e1224a8e4be6b8ef3f40bfd3b53f depends
    # on exactly this path.
    world = make_world(tmp_path, plan_text=PLAN_TEXT_DOCS_ONLY, playbooks={})
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-compressed-ship-park",
        chunk_id=9,
        clock=world.clock,
    )
    _compressed_row_at_stage2_verified(world, run.run_id)
    world.script_gh(FakeResult(returncode=0, stdout=b"[]"))  # the detection read
    world.runner.append_script("git", FakeResult(returncode=1))  # push_mode_of: no tracking ref
    world.runner.append_script(
        "git", FakeResult(returncode=0, stdout=f"{world.branch}\n".encode())
    )  # the branch read
    for _ in range(5):
        world.runner.append_script("git", FakeResult(returncode=128))  # the push attempts
    outcome = resume_run(world.seams, run.run_id)
    assert outcome.verdict is Verdict.PENDING
    row = get_run(world.ledger, run.run_id)
    assert row is not None
    assert row.state is RunState.STAGE2_VERIFIED
    assert row.compressed is True
    assert row.error_reason is None
    notes = _park_notes(world)
    assert len(notes) == 1
    assert notes[0].data["touch"] == "ship"
    assert notes[0].data["attempts"] == 5
    # The resume: the detection finds the PR -> ExistingPr, zero second
    # create, zero second push.
    world.script_gh(
        FakeResult(
            returncode=0,
            stdout=json.dumps([{"number": ISSUE, "url": f"https://x/pr/{ISSUE}"}]).encode(),
        )
    )
    world.script_pull()  # verify_pr_facts' pull_get
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"body": f"Closes #{ISSUE}"}).encode())
    )
    world.script_pull()  # _record_pr_facts' pull_get
    world.runner.append_script("git", FakeResult(returncode=1))  # the resume's push_mode_of
    world.runner.append_script(
        "git", FakeResult(returncode=0, stdout=f"{world.branch}\n".encode())
    )  # the resume's branch read
    for _ in range(2):
        world.runner.append_script(
            "git", FakeResult(returncode=0, stdout=f"{world.head()}\n".encode())
        )  # the resume's rev-parse HEAD reads (verify + record)
    for _ in range(2):
        world.runner.append_script(
            "git", FakeResult(returncode=0, stdout=f"{world.head()}\n".encode())
        )  # the entry reconcile's before/after head reads (uptodate)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    resumed = resume_run(world.seams, run.run_id)
    assert resumed.state is RunState.READY_FOR_MERGE
    assert resumed.verdict is Verdict.PARKED
    assert not [argv for argv in world.runner.calls if "create" in argv]
    pushes = [argv for argv in world.runner.calls if "push" in argv]
    assert len(pushes) == 5  # the five failed attempts; zero after
    ships = [
        event
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.ship"
    ]
    assert ships[-1].data["outcome"] == "ExistingPr"


def test_record_pr_facts_transport_parks_at_pr_open(tmp_path: Path) -> None:
    # E7: pull_get exhausts at the PR_OPEN arm -> parked at PR_OPEN (the
    # crash guard's transport arm — the E10 posture: the PR_OPEN arm
    # carries no except of its own); the resume pins pr/verified_sha and
    # continues. Today: crash:Transport FAILED.
    world = make_world(tmp_path)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    run = get_or_create_run(
        world.ledger,
        plan_path=str(world.plan_path),
        plan_sha256="sha-record-park",
        chunk_id=9,
        clock=world.clock,
    )
    world.ledger.execute(
        "UPDATE run SET state = 'pr_open', branch = ?, worktree = ?, no_merge = 1 WHERE run_id = ?",
        (world.branch, str(world.worktree), run.run_id),
    )
    for _ in range(5):
        world.script_gh(FakeResult(returncode=1, stdout=b""))
    outcome = resume_run(world.seams, run.run_id)
    assert outcome.verdict is Verdict.PENDING
    row = get_run(world.ledger, run.run_id)
    assert row is not None
    assert row.state is RunState.PR_OPEN
    assert row.error_reason is None
    notes = _park_notes(world)
    assert len(notes) == 1
    assert notes[0].data["touch"] == "unguarded"
    world.script_pull()  # the record read
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    resumed = resume_run(world.seams, run.run_id)
    assert resumed.state is RunState.READY_FOR_MERGE
    assert resumed.verdict is Verdict.PARKED
    row = get_run(world.ledger, run.run_id)
    assert row is not None
    assert row.pr == ISSUE
    assert row.verified_sha == world.head()


def test_conflict_reconcile_transport_parks_at_watching(tmp_path: Path) -> None:
    # E8 (chunk-14 D6, restated for the non-strict policy): the
    # mid-watch conflict re-enters, and the re-entry reconcile's status
    # read exits 6 persistently -> parked at WATCHING with error_reason
    # NULL (NOT reconcile_failed), touch "reconcile" — one token for
    # the one mechanism; the resume with a non-conflicting reconcile and
    # a green watch continues.
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_bash(FakeResult(returncode=3, stdout=b"behind\n"))
    world.script_status()
    for _ in range(5):
        world.script_bash(FakeResult(returncode=6, stdout=b""))
    world.script_pull()  # the park's lenient URL read
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.PENDING
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.WATCHING
    assert row.error_reason is None
    notes = _park_notes(world)
    assert len(notes) == 1
    assert notes[0].data["touch"] == "reconcile"
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    resumed = resume_run(world.seams, outcome.run_id)
    assert resumed.state is RunState.READY_FOR_MERGE
    assert resumed.verdict is Verdict.PARKED


def test_fixup_push_transport_parks_and_consumes_the_attempt(tmp_path: Path) -> None:
    # E9: the fixup round's push exits 128 persistently -> parked at
    # FIXUP_RUNNING with fixup_attempts == 1 (D7's pin: the round DID
    # spawn and re-run the gates — the attempt is consumed honestly);
    # the resume re-enters the round and the push lands. Today:
    # fixup:Transport FAILED.
    world = make_world(tmp_path)

    def fixer_exit_arms_push_failures() -> None:
        # The on_exit hook (the world's own idiom) arms the push rows at
        # the moment the fixer exits — a git queue armed before
        # run_dispatch would be consumed by the admission/prepare git
        # children instead of the round's push.
        for _ in range(5):
            world.runner.append_script("git", FakeResult(returncode=128))

    def fixer_exit_arms_push_success() -> None:
        world.runner.append_script("git", FakeResult(returncode=0))

    world.agent.playbooks[("fixer", 1)] = AgentPlaybook(
        final_text="fixed", session_id="ses_f1", on_exit=fixer_exit_arms_push_failures
    )
    world.agent.playbooks[("fixer", 2)] = AgentPlaybook(
        final_text="fixed", session_id="ses_f2", on_exit=fixer_exit_arms_push_success
    )
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_failing()  # wait(1) + the failing status read
    world.script_status(check="FAIL")  # the fixup task's pr_status read
    world.script_status(check="FAIL")  # the bundle's status child
    world.script_diffstat()
    world.script_pull()  # the fixer prompt's pull read
    world.script_pull()  # the park's lenient URL read (pr is pinned)
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.PENDING
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.FIXUP_RUNNING
    assert row.error_reason is None
    assert row.fixup_attempts == 1
    notes = _park_notes(world)
    assert len(notes) == 1
    assert notes[0].data["touch"] == "fixup"
    world.script_status(check="FAIL")  # the fixup task's read
    world.script_status(check="FAIL")  # the bundle's status child
    world.script_diffstat()
    world.script_pull()  # the fixer prompt's pull read
    for _ in range(3):
        world.runner.append_script(
            "git", FakeResult(returncode=0, stdout=f"{world.head()}\n".encode())
        )  # the D11 re-pin's head read + the entry reconcile's
        # before/after reads (the fixer committed nothing, so the head
        # stays the pinned one)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    resumed = resume_run(world.seams, outcome.run_id)
    assert resumed.state is RunState.READY_FOR_MERGE
    assert resumed.verdict is Verdict.PARKED
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.fixup_attempts == 2


def test_unguarded_transport_parks_via_crash_guard(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # E10: fault injection at a seam (the recorded posture — a stand-in
    # for a touch point this chunk missed, not a stateful mock):
    # _record_pr_facts raises Transport mid-drive -> the crash guard's
    # transport arm parks (touch unguarded); the row is NOT failed.
    # Today: crash:Transport FAILED.
    from harness.dispatch import orchestrator

    def _raise_transport(*args: object, **kwargs: object) -> None:
        raise Transport("injected at the seam")

    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    monkeypatch.setattr(orchestrator, "_record_pr_facts", _raise_transport)
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.PENDING
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.PR_OPEN
    assert row.error_reason is None
    notes = _park_notes(world)
    assert len(notes) == 1
    assert notes[0].data["touch"] == "unguarded"


def test_parked_outcome_url_read_is_lenient(tmp_path: Path) -> None:
    # E12: a park whose URL read would transport still returns, with
    # pr_url None (row 18's leniency — the park's URL is garnish).
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_bash(FakeResult(returncode=0, stdout=b"all green\n"))
    for _ in range(5):
        world.script_bash(FakeResult(returncode=6, stdout=b""))
    for _ in range(5):
        world.script_gh(FakeResult(returncode=1, stdout=b""))
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.PENDING
    assert outcome.pr_url is None
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.WATCHING
    assert row.error_reason is None
    assert len(_park_notes(world)) == 1


def test_transport_park_keeps_status_and_resume_report_shape(tmp_path: Path) -> None:
    # F1 (D4's rendering pin): after an E2-shaped park, dispatch_status
    # shows the parked run exactly as it shows any in-flight run (the
    # state, error_reason NULL — no schema or render change; the park
    # trail is the NOTE event), and the parked outcome's payload is the
    # pending rendering (verdict "pending", error_reason None).
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_bash(FakeResult(returncode=0, stdout=b"all green\n"))
    for _ in range(5):
        world.script_bash(FakeResult(returncode=6, stdout=b""))
    world.script_pull()  # the park's lenient URL read
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict.value == "pending"
    assert outcome.error_reason is None
    rows = dispatch_status(world.ledger)
    assert rows[0].run_id == outcome.run_id
    assert rows[0].state is RunState.WATCHING
    assert rows[0].error_reason is None
    assert len(_park_notes(world)) == 1


# --- chunk 14 (#2472): the entry reconcile and the walk-own re-pin ---


def test_reconcile_precedes_the_first_watch_and_rebases_nothing(tmp_path: Path) -> None:
    # A1 (chunk-14 D1, restated for the 2027-01-01 non-strict policy,
    # plan §5.2): the entry reconcile runs BEFORE any watch child and
    # is one status read — the walk rebases NOTHING, re-pins nothing
    # (the reconcile is no longer a pin producer), and the merge runs
    # at the pinned head. The operator's instruction as a child order:
    # the first bash child after the ship's children is the reconcile's
    # status child.
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    assert outcome.error_reason is None
    bash_children = [argv for argv in world.runner.calls if argv[0] == "bash"]
    assert "status" in bash_children[0]
    rebases = _rebase_children(world)
    waits = _wait_children(world)
    assert rebases == []
    assert len(waits) == 1
    assert world.runner.calls.index(bash_children[0]) < world.runner.calls.index(waits[0])
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    # The merge verified at the ship's pushed head: the walk (no rebase,
    # no fixup here) never moved the lane after the pin.
    assert row.verified_sha == _pushed_head(world)
    rebase_notes = _notes_of(world, "dispatch.rebase")
    assert len(rebase_notes) == 1
    assert rebase_notes[0].data["outcome"] == "skipped_non_strict"
    assert _notes_of(world, "dispatch.repin") == []


def test_reconcile_without_conflict_skips_the_rebase_and_watches_once(tmp_path: Path) -> None:
    # A2 (chunk-14 D2/D4, restated for the non-strict policy): the
    # reconcile's status read found no conflict — one status child, one
    # watch child, no rebase child, no re-pin, the verified head
    # unchanged, the trail NOTE recording the skipped rebase.
    world = make_world(tmp_path)
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    assert _rebase_children(world) == []
    assert len(_wait_children(world)) == 1
    assert _notes_of(world, "dispatch.repin") == []
    rebase_notes = _notes_of(world, "dispatch.rebase")
    assert len(rebase_notes) == 1
    assert rebase_notes[0].data["outcome"] == "skipped_non_strict"
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.verified_sha == world.head()


def test_reconcile_conflict_moves_to_fixup_without_a_watch(tmp_path: Path) -> None:
    # A3 (chunk-14 D1, restated): the ENTRY reconcile's DIRTY status
    # read routes to the fixup round through the table's conflict row —
    # zero watch children before the fixer spawn, one watch after the
    # round, no rebase child.
    world = make_world(tmp_path)
    world.agent.playbooks[("fixer", 1)] = AgentPlaybook(final_text="fixed", session_id="ses_f1")
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_dirty()
    world.script_status()  # the fixup task's pr_status read
    world.script_pull()  # the fixer prompt's pull read
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.fixup_attempts == 1
    assert world.agent.spawn_count("fixer") == 1
    bash_children = [argv for argv in world.runner.calls if argv[0] == "bash"]
    assert "status" in bash_children[0]
    assert _rebase_children(world) == []
    assert len(_wait_children(world)) == 1


def test_reconcile_transport_parks_at_watching(tmp_path: Path) -> None:
    # A4 (chunk-14 D2, the chunk-13 D4 park inherited): the entry
    # reconcile's transport exhaustion parks at WATCHING with touch
    # "reconcile" — the row unchanged, error_reason NULL; the resume
    # reconciles and completes.
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    for _ in range(5):
        world.script_bash(FakeResult(returncode=6, stdout=b""))
    world.script_pull()  # the park's lenient URL read
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.PENDING
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.WATCHING
    assert row.error_reason is None
    notes = _park_notes(world)
    assert len(notes) == 1
    assert notes[0].data["touch"] == "reconcile"
    assert notes[0].data["attempts"] == 5
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    resumed = resume_run(world.seams, outcome.run_id)
    assert resumed.state is RunState.READY_FOR_MERGE
    assert resumed.verdict is Verdict.PARKED


def test_foreign_head_drift_still_refuses_at_the_merge(tmp_path: Path) -> None:
    # A5 (chunk-14 D3): a lane head that differs from the row's last
    # walk-own pin for any OTHER reason is foreign drift — the
    # reconcile re-pins nothing (since the 2027-01-01 policy it is a
    # status read and cannot launder anything) and HeadDrifted keeps
    # refusing it at the merge. The stale verified_sha hand-set is the
    # --from-entry equivalent of a lane moved by hand.
    world = make_world(tmp_path)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    world.push_branch()
    run_id = _watching_row(world, verified_sha="f" * 40)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the failed outcome's URL read
    outcome = resume_run(world.seams, run_id)
    assert outcome.state is RunState.FAILED
    assert outcome.verdict is Verdict.FAILED
    assert outcome.error_reason == "merge_refused:HeadDrifted"
    assert _notes_of(world, "dispatch.repin") == []


def _amending_fixer(world: World, token: str, heads: dict[str, str]) -> AgentPlaybook:
    """The B-phase fixer: lands the round's commit (an amend, a distinct
    token) and captures the lane head before and after — the head the
    walk's own push will carry and the PR-open pin it moves from."""
    from fixtures.git_repo import git

    def _amend() -> None:
        fixture = world.worktree / "harness" / "src" / "fixture.py"
        heads["before"] = world.head()
        fixture.write_text(token, encoding="utf-8")
        git("add", "--", "harness/src/fixture.py", cwd=world.worktree)
        git(
            "commit",
            "-q",
            "--amend",
            "-m",
            "feat(harness): the fixture fix (#2399)",
            cwd=world.worktree,
        )
        heads["after"] = world.head()

    return AgentPlaybook(final_text="fixed", session_id="ses_f1", on_exit=_amend)


def test_fixup_push_repins_and_merges_when_up_to_date(tmp_path: Path) -> None:
    # B1 (chunk-14 D11): the fixup round's push is a walk-own push — it
    # re-pins the verified head to the fixer's head right after the
    # push's success, so the merge runs at the pushed head with no
    # HeadDrifted. The fixup push argv pin survives verbatim.
    world = make_world(tmp_path)
    heads: dict[str, str] = {}
    world.agent.playbooks[("fixer", 1)] = _amending_fixer(world, "x = 4\n", heads)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_failing()
    world.script_status(check="FAIL")  # the fixup task's pr_status read
    world.script_status(check="FAIL")  # the bundle's status child
    world.script_diffstat()
    world.script_pull()  # the fixer prompt's pull read
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.fixup_attempts == 1
    assert row.verified_sha == heads["after"]
    repins = _notes_of(world, "dispatch.repin")
    assert len(repins) == 1
    assert repins[0].data["source"] == "fixup"
    assert repins[0].data["from"] == heads["before"]
    assert repins[0].data["to"] == heads["after"]
    pushes = _git_pushes(world)
    assert len(pushes) == 2
    ship_push, fixup_push = pushes
    assert fixup_push == [
        "git",
        "-C",
        str(world.worktree),
        "push",
        "--force-with-lease",
        "origin",
        world.branch,
    ]
    assert "--force-with-lease" not in ship_push


def test_fixup_push_then_a_clean_reconcile_merges_at_the_fixup_head(tmp_path: Path) -> None:
    # B2 (chunk-14 D11, restated): the fixup re-pin is the walk's LAST
    # pin — the re-entry reconcile is a status read (the 2027-01-01
    # non-strict policy: no rebase, no second re-pin), so the merge runs
    # at the fixer's head and no HeadDrifted ever surfaces.
    world = make_world(tmp_path)
    heads: dict[str, str] = {}
    world.agent.playbooks[("fixer", 1)] = _amending_fixer(world, "x = 6\n", heads)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_failing()
    world.script_status(check="FAIL")  # the fixup task's pr_status read
    world.script_status(check="FAIL")  # the bundle's status child
    world.script_diffstat()
    world.script_pull()  # the fixer prompt's pull read
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.fixup_attempts == 1
    assert row.verified_sha == heads["after"]
    repins = _notes_of(world, "dispatch.repin")
    assert [note.data["source"] for note in repins] == ["fixup"]
    assert repins[0].data["from"] == heads["before"]
    assert repins[0].data["to"] == heads["after"]
    assert len(_wait_children(world)) == 2


def test_foreign_drift_after_a_fixup_round_still_refuses(tmp_path: Path) -> None:
    # B3 (chunk-14 D3/D11): after the fixup re-pin, a lane head that
    # moved for any OTHER reason is still foreign drift — no second
    # re-pin, and HeadDrifted refuses it at the merge. The foreign
    # commit rides the watch child's lazy factory (a human's unpushed
    # commit landing while the watch runs), never the walk's own rebase
    # child, whose movement D3 adopts.
    from fixtures.git_repo import git

    world = make_world(tmp_path)
    heads: dict[str, str] = {}
    world.agent.playbooks[("fixer", 1)] = _amending_fixer(world, "x = 7\n", heads)

    def foreign_commit_child() -> FakeResult:
        fixture = world.worktree / "harness" / "src" / "fixture.py"
        fixture.write_text("x = 8\n", encoding="utf-8")
        git("add", "--", "harness/src/fixture.py", cwd=world.worktree)
        git("commit", "-q", "-m", "chore(harness): a human's unpushed commit", cwd=world.worktree)
        return FakeResult(returncode=0, stdout=b"all green\n")

    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_failing()
    world.script_status(check="FAIL")  # the fixup task's pr_status read
    world.script_status(check="FAIL")  # the bundle's status child
    world.script_diffstat()
    world.script_pull()  # the fixer prompt's pull read
    world.script_reconcile_uptodate()
    world.runner.append_lazy("bash", foreign_commit_child)
    world.script_status()  # the watch's follow-up read
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the failed outcome's URL read
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.FAILED
    assert outcome.verdict is Verdict.FAILED
    assert outcome.error_reason == "merge_refused:HeadDrifted"
    repins = _notes_of(world, "dispatch.repin")
    assert len(repins) == 1
    assert repins[0].data["source"] == "fixup"


def test_midwatch_conflict_reenters_and_watches_again_without_a_rebase(tmp_path: Path) -> None:
    # C1 (chunk-14 D6, restated for the non-strict policy): a mid-watch
    # move (BehindOrDirty) leaves the trail NOTE and re-enters — the
    # re-entry's reconcile is one status read (no conflict → no rebase,
    # no re-pin), and only then the second watch runs. No un-pinned
    # head move survives a watch; the merge runs at the pinned head.
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_bash(FakeResult(returncode=3, stdout=b"behind\n"))
    world.script_status(merge_state="BEHIND")
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    watch_notes = _notes_of(world, "dispatch.watch_event")
    assert len(watch_notes) == 1
    assert watch_notes[0].data["outcome"] == "conflict"
    assert watch_notes[0].data["merge_state"] == "BEHIND"
    waits = _wait_children(world)
    assert _rebase_children(world) == []
    assert len(waits) == 2
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    # The merge verified at the ship's pushed head: the walk (no rebase,
    # no fixup here) never moved the lane after the pin.
    assert row.verified_sha == _pushed_head(world)
    assert _notes_of(world, "dispatch.repin") == []


def test_merge_late_behind_reenters_and_merges_at_the_pinned_head(tmp_path: Path) -> None:
    # D1t (chunk-14 D5): THE REGRESSION TEST for the latent bug — the
    # merge guard's BEHIND refusal re-enters watching, the reconcile
    # re-reads the base (conflict-only since 2027-01-01), and the second
    # merge runs at the pinned head: the stale-verified_sha bug cannot
    # recur, and no HeadDrifted ever surfaces in the row's trail.
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    # The merge snapshot says BEHIND (main moved) — the guard refuses
    # before any merge call; the re-entry reconcile then re-reads the
    # base (D5: _merge never rebases inline).
    world.script_status(merge_state="BEHIND")
    _merge_guard_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    assert outcome.error_reason is None
    assert _merge_argv_count(world) == 1
    assert len(_wait_children(world)) == 2
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    # The merge verified at the ship's pushed head: the walk (no rebase,
    # no fixup here) never moved the lane after the pin.
    assert row.verified_sha == _pushed_head(world)
    assert _notes_of(world, "dispatch.repin") == []


def test_resume_into_watching_reconciles_first(tmp_path: Path) -> None:
    # D2t (chunk-14 D1/D3, restated for the non-strict policy): the
    # trial's exact shape — a row at watching with verified_sha == the
    # lane head resumes, and the FIRST child of the resume is the
    # reconcile's status child (the operator's order: reconcile first,
    # then ONE watch), the merge runs at the pinned head, and the walk
    # ends DONE.
    world = make_world(tmp_path)
    world.create_worktree()
    world.commit_plan()
    world.commit_change()
    world.push_branch()
    pinned = world.head()
    run_id = _watching_row(world, verified_sha=pinned)
    before = len(world.runner.calls)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = resume_run(world.seams, run_id)
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    resume_calls = world.runner.calls[before:]
    resume_bash = [argv for argv in resume_calls if argv[0] == "bash"]
    assert "status" in resume_bash[0]
    assert _rebase_children(world) == []
    assert len(_wait_children(world)) == 1
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.verified_sha == pinned
    assert _notes_of(world, "dispatch.repin") == []


def test_conflict_lag_parks_after_a_bound_and_resume_completes(tmp_path: Path) -> None:
    # The conflict-lag bound (chunk 14, review): GitHub's mergeStateStatus
    # lags its own refs after the walk's own push — a watch that keeps
    # reporting conflict while the reconcile finds the lane up to date
    # makes NO progress. After the bound the walk PARKS at WATCHING
    # (resumable, honest reason in the NOTE) instead of spinning on the
    # API unbounded; the resume, with the world caught up, completes.
    # The VALUE 20 is pinned literally on purpose: silently widening the
    # module constant would re-open the unbounded spin this park closes.
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    for _ in range(20):
        world.script_reconcile_uptodate()
        world.script_bash(FakeResult(returncode=3, stdout=b"behind\n"))
        world.script_status(merge_state="BEHIND")
    world.script_pull()  # the park's lenient URL read
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.PENDING
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.WATCHING
    assert row.error_reason is None
    parks = _park_notes(world)
    assert len(parks) == 1
    assert parks[0].data["reason"] == "merge_state_lag"
    assert parks[0].data["touch"] == "watch"
    assert parks[0].data["attempts"] == 20
    # One reconcile status child and one watch child per cycle, then
    # the park — and no rebase child anywhere (the non-strict walk).
    assert _rebase_children(world) == []
    assert len(_wait_children(world)) == 20
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    resumed = resume_run(world.seams, outcome.run_id)
    assert resumed.state is RunState.READY_FOR_MERGE
    assert resumed.verdict is Verdict.PARKED


def test_conflict_lag_count_restarts_when_the_reconcile_finds_a_conflict(tmp_path: Path) -> None:
    # The bound counts the NO-progress cycle only: a cycle whose
    # reconcile DID find a conflict (DIRTY — the fixup round took over)
    # is the progress cycle and restarts the count — so progress cycles
    # interleaved with lag cycles never reach the park.
    world = make_world(tmp_path)
    world.agent.playbooks[("fixer", 1)] = AgentPlaybook(final_text="fixed", session_id="ses_f1")
    _ship_children(world, trailing_pulls=0)
    for _ in range(_CONFLICT_LAG_PARK - 1):  # lag cycles, below the bound
        world.script_reconcile_uptodate()
        world.script_bash(FakeResult(returncode=3, stdout=b"behind\n"))
        world.script_status(merge_state="BEHIND")
    # One PROGRESS cycle: the reconcile's status read reports DIRTY and
    # the fixup round runs (no failed checks → the rebase task).
    world.script_reconcile_dirty()
    world.script_status()  # the fixup task's pr_status read
    world.script_pull()  # the fixer prompt's pull read
    for _ in range(_CONFLICT_LAG_PARK - 1):  # the restart lets these pass
        world.script_reconcile_uptodate()
        world.script_bash(FakeResult(returncode=3, stdout=b"behind\n"))
        world.script_status(merge_state="BEHIND")
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_pull()  # the parked outcome's URL read
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert outcome.verdict is Verdict.PARKED
    assert _park_notes(world) == []
    assert world.agent.spawn_count("fixer") == 1
    assert _rebase_children(world) == []
    assert _notes_of(world, "dispatch.repin") == []


# --- the red-main wait (2027-01-01 non-strict policy, plan §5.3) ---


def test_main_red_waits_then_parks_after_the_limit(tmp_path: Path) -> None:
    # The bound: each MainRed refusal is one poll — the NOTE naming the
    # deciding run, one 300 s sleep through the injected sleeper, the
    # re-enter into the watch — and the LIMIT-th consecutive poll ends
    # in the existing pending park at MERGING (error_reason NULL) so
    # `dispatch resume` continues the walk. NO _fail, NO merge argv, and
    # the VALUE 24 is pinned literally on purpose: silently widening the
    # constant would re-open an unbounded API spin.
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    for _ in range(MAIN_RED_POLL_LIMIT):
        world.script_reconcile_uptodate()
        world.script_watch_green()
        world.script_status()  # the merge snapshot
        world.script_gh(
            FakeResult(returncode=0, stdout=json.dumps({"isDraft": False}).encode()),
            FakeResult(returncode=0, stdout=json.dumps([world.red_main_run()]).encode()),
        )
    world.script_pull()  # the park's lenient URL read
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.verdict is Verdict.PENDING
    assert outcome.state is RunState.MERGING
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.MERGING
    assert row.error_reason is None
    notes = _notes_of(world, "dispatch.main_red")
    assert len(notes) == MAIN_RED_POLL_LIMIT
    assert notes[0].data["run"] == 4999
    assert notes[0].data["conclusion"] == "failure"
    assert notes[0].data["poll"] == 1
    assert notes[-1].data["poll"] == MAIN_RED_POLL_LIMIT
    parks = _park_notes(world)
    assert len(parks) == 1
    assert parks[0].data["reason"] == "main_red"
    assert parks[0].data["touch"] == "merge"
    assert parks[0].data["attempts"] == MAIN_RED_POLL_LIMIT
    assert world.sleeper.requested == [MAIN_RED_POLL_SECONDS] * MAIN_RED_POLL_LIMIT
    assert _merge_argv_count(world) == 0


def test_main_red_single_wait_then_a_green_run_merges(tmp_path: Path) -> None:
    # The wait works: one red poll (note + sleep + re-enter), then the
    # run listing turns green and the walk merges through the guards to
    # DONE — no park, exactly one merge argv (the second attempt's).
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_status()  # the merge snapshot
    world.script_gh(
        FakeResult(returncode=0, stdout=json.dumps({"isDraft": False}).encode()),
        FakeResult(returncode=0, stdout=json.dumps([world.red_main_run()]).encode()),
    )
    # The re-entered pass: reconcile, watch, and a green run listing.
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world)
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    notes = _notes_of(world, "dispatch.main_red")
    assert len(notes) == 1
    assert notes[0].data["run"] == 4999
    assert world.sleeper.requested == [MAIN_RED_POLL_SECONDS]
    assert _merge_argv_count(world) == 1
    assert _park_notes(world) == []


def test_main_red_ci_fix_label_merges_through(tmp_path: Path) -> None:
    # The fix-forward path: a ci-fix-labelled PR never waits — the red
    # listing is on main and the PR IS the fix, so the guard bypasses
    # and the merge lands on the first attempt (zero sleeps, zero
    # main_red notes).
    world = make_world(tmp_path)
    _ship_children(world, trailing_pulls=0)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    world.script_merge_children(_MERGE_SHA)
    _merge_children(world, labels=("ci-fix",), main_run=world.red_main_run())
    world.script_pull()  # the finish flow's URL read
    _closure_children(world, body=f"Closes #{ISSUE}")
    outcome = run_dispatch(world.seams, _spec(world, no_merge=False))
    assert outcome.state is RunState.DONE
    assert outcome.verdict is Verdict.COMPLETED
    assert world.sleeper.requested == []
    assert _notes_of(world, "dispatch.main_red") == []
    assert _merge_argv_count(world) == 1


# --- the filing step (chunk 11, stage-1 plan D7) ---


_STAGE_REPORTS = Path(__file__).resolve().parent / "fixtures" / "stage-reports"


def _report_text_with_one_finding() -> str:
    """The world's report shape carrying one out_of_scope item (the
    mapping form the parser accepts)."""
    return stage_report_text(9, 2).replace(
        "  out_of_scope: []\n",
        "  out_of_scope:\n"
        '    - title: "backlog: the fixture finding rides the block"\n'
        '      body: "The finding body text."\n',
    )


def _filing_children(world: World, *, number: int = 3001) -> None:
    """The gh children of one create-path filing: the step's search, the
    create's internal search-before-create, the POST."""
    world.script_gh(
        FakeResult(returncode=0, stdout=b"[]"),
        FakeResult(returncode=0, stdout=b"[]"),
        api_ok(json.dumps({"number": number}).encode()),
    )


def _filing_notes(world: World) -> list[dict[str, object]]:
    return [
        dict(event.data)
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.filing"
    ]


def test_verified_stage_report_files_out_of_scope_entries(tmp_path: Path) -> None:
    world = make_world(tmp_path)

    def implementer_exit() -> None:
        world.commit_change()

    world.agent.playbooks[("implementer", 1)] = AgentPlaybook(
        final_text=_report_text_with_one_finding(),
        session_id="ses_i1",
        on_exit=implementer_exit,
    )
    _filing_children(world)
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    # Search-then-create: the first three gh children are the two
    # corpus reads and the POST (the create's own search-before-create
    # rides between them).
    gh_calls = [argv for argv in world.runner.calls if argv and argv[0] == "gh"]
    assert len(gh_calls) >= 3
    assert "list" in gh_calls[0]
    assert "list" in gh_calls[1]
    assert "POST" in gh_calls[2]
    notes = _filing_notes(world)
    assert len(notes) == 1
    assert notes[0]["outcome"] == "created"
    assert notes[0]["issue"] == 3001


def test_empty_out_of_scope_list_makes_no_filing_calls(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert _filing_notes(world) == []
    # Zero corpus searches anywhere in the run's gh children (the
    # `gh issue list` carrier is the filing step's alone on this path).
    assert [argv for argv in world.runner.calls if argv[:3] == ["gh", "issue", "list"]] == []


def test_malformed_out_of_scope_files_nothing(tmp_path: Path) -> None:
    # The REAL string-entry corpus block (chunk 9's first stage-3
    # attempt): the block is ReportMalformed, the stage fails before any
    # filing seam, and zero gh children run for filing.
    world = make_world(tmp_path)

    def implementer_exit() -> None:
        world.commit_change()

    world.agent.playbooks[("implementer", 1)] = AgentPlaybook(
        final_text=(_STAGE_REPORTS / "chunk-9-stage-3.md").read_text(encoding="utf-8"),
        session_id="ses_i1",
        on_exit=implementer_exit,
    )
    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.FAILED
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.error_reason == "verify:ReportMalformed"
    assert [argv for argv in world.runner.calls if argv and argv[0] == "gh"] == []
    assert _filing_notes(world) == []


def test_compressed_walk_files_once(tmp_path: Path) -> None:
    # The compressed walk's single filing call site: the stage-2
    # transition files; the walk's stage-3 re-verification re-reads the
    # same report and must not re-file.
    world = make_world(tmp_path, plan_text=PLAN_TEXT_DOCS_ONLY)

    def compressed_implementer_exit() -> None:
        world.commit_change()

    world.agent.playbooks[("implementer", 1)] = AgentPlaybook(
        final_text=_report_text_with_one_finding(),
        session_id="ses_i1",
        on_exit=compressed_implementer_exit,
    )
    _filing_children(world)
    _ship_children(world)  # the park's URL read rides too
    world.script_reconcile_uptodate()
    world.script_watch_green()
    outcome = run_dispatch(world.seams, _spec(world, compressed=True))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert _filing_notes(world) == [
        {
            "verb": "dispatch.filing",
            "outcome": "created",
            "issue": 3001,
            "title": "backlog: the fixture finding rides the block",
        }
    ]


# --- bounded stage retry (stage-retry plan D1-D9, §5; #2514) ---


def _retry_notes(world: World) -> list[dict[str, object]]:
    return [
        dict(event.data)
        for event in show_events(world.home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.stage_retry"
    ]


def _gate_calls(world: World) -> list[list[str]]:
    prefixes = tuple(list(argv) for argv in package_gate_argv())
    return [
        argv
        for argv in world.runner.calls
        if any(argv[: len(prefix)] == prefix for prefix in prefixes)
    ]


def _script_dead_stages_then_ship(
    world: World,
    *,
    stage: int,
    death_kind: AgentDeathKind,
) -> None:
    """Script ``stage``'s attempt 1 to die without a report, leaving
    attempt 2 (and any later stages) on the default green playbooks."""

    def commit_plan() -> None:
        world.commit_plan()

    def commit_change() -> None:
        world.commit_change()

    if stage == 1:
        world.agent.playbooks[("planner", 1)] = AgentPlaybook(
            exit_code=0 if death_kind is AgentDeathKind.OUTPUT_CAP else 1,
            final_text="",
            session_id="ses_p1_dead",
            death=AgentDeath(kind=death_kind, detail="death-p1"),
        )
        world.agent.playbooks[("planner", 2)] = AgentPlaybook(
            final_text=stage_report_text(9, 1),
            session_id="ses_p2",
            on_exit=commit_plan,
        )
    elif stage == 2:
        world.agent.playbooks[("implementer", 1)] = AgentPlaybook(
            exit_code=0 if death_kind is AgentDeathKind.OUTPUT_CAP else 1,
            final_text="",
            session_id="ses_i1_dead",
            death=AgentDeath(kind=death_kind, detail="death-i1"),
        )
        world.agent.playbooks[("implementer", 2)] = AgentPlaybook(
            final_text=stage_report_text(9, 2),
            session_id="ses_i2",
            on_exit=commit_change,
        )
    else:
        world.agent.playbooks[("reviewer", 1)] = AgentPlaybook(
            exit_code=0 if death_kind is AgentDeathKind.OUTPUT_CAP else 1,
            final_text="",
            session_id="ses_r1_dead",
            death=AgentDeath(kind=death_kind, detail="death-r1"),
        )
        world.agent.playbooks[("reviewer", 2)] = AgentPlaybook(
            final_text=stage_report_text(9, 3),
            session_id="ses_r2",
        )
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()


@pytest.mark.parametrize("death_kind", [AgentDeathKind.OUTPUT_CAP, AgentDeathKind.PROVIDER])
@pytest.mark.parametrize("stage", [1, 2, 3])
def test_classified_death_is_retried_then_verifies(
    tmp_path: Path, stage: int, death_kind: AgentDeathKind
) -> None:
    world = make_world(tmp_path)
    kind = {1: "planner", 2: "implementer", 3: "reviewer"}[stage]
    _script_dead_stages_then_ship(world, stage=stage, death_kind=death_kind)

    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE

    stage_calls = world.agent.calls_of(kind)
    assert len(stage_calls) == 2
    assert [call.verb for call in stage_calls] == ["spawn", "spawn"]
    assert [call.attempt for call in stage_calls] == [1, 2]
    assert "<<<STAGE_RETRY\n" not in stage_calls[0].prompt
    assert "<<<STAGE_RETRY\n" in stage_calls[1].prompt
    if stage == 3:
        assert "<<<EVIDENCE\n" in stage_calls[1].prompt

    notes = _retry_notes(world)
    assert len(notes) == 1
    assert notes[0]["verb"] == "dispatch.stage_retry"
    assert notes[0]["outcome"] == "respawn"
    assert notes[0]["stage"] == stage
    assert notes[0]["attempt"] == 1
    assert notes[0]["next_attempt"] == 2
    assert notes[0]["death"] == death_kind.value
    assert notes[0]["max_retries"] == STAGE_RETRY_MAX


def test_retry_exhaustion_fails_typed(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    death = AgentDeath(kind=AgentDeathKind.OUTPUT_CAP, detail="finish=length output=0")
    for attempt in (1, 2, 3):
        world.agent.playbooks[("planner", attempt)] = AgentPlaybook(
            exit_code=0,
            final_text="",
            session_id=f"ses_p{attempt}",
            death=death,
        )

    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.FAILED
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.state is RunState.FAILED
    assert row.error_reason == "agent_death:output_cap"

    planner_calls = world.agent.calls_of("planner")
    assert len(planner_calls) == 1 + STAGE_RETRY_MAX == 3
    assert [call.verb for call in planner_calls] == ["spawn", "spawn", "spawn"]
    assert [call.attempt for call in planner_calls] == [1, 2, 3]

    notes = _retry_notes(world)
    assert len(notes) == 3
    assert [note["outcome"] for note in notes] == ["respawn", "respawn", "exhausted"]
    assert notes[2]["stage"] == 1
    assert notes[2]["attempt"] == 3
    assert notes[2]["death"] == AgentDeathKind.OUTPUT_CAP.value
    assert notes[2]["retries"] == STAGE_RETRY_MAX
    assert notes[2]["max_retries"] == STAGE_RETRY_MAX


def test_a_died_stage_runs_no_gate(tmp_path: Path) -> None:
    # Stage 2 dies three times: verification (and therefore
    # run_package_gates) must never execute for the dead attempts.
    world = make_world(tmp_path)
    death = AgentDeath(kind=AgentDeathKind.OUTPUT_CAP, detail="finish=length output=0")
    for attempt in (1, 2, 3):
        world.agent.playbooks[("implementer", attempt)] = AgentPlaybook(
            exit_code=0,
            final_text="",
            session_id=f"ses_i{attempt}",
            death=death,
        )

    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.FAILED
    assert _gate_calls(world) == []


def test_unclassified_death_is_not_retried(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    world.agent.playbooks[("reviewer", 1)] = AgentPlaybook(
        exit_code=1,
        final_text="",
        session_id="ses_r1",
        death=None,
    )

    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.FAILED
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.error_reason == "verify:ReportMissing"
    assert len(world.agent.calls_of("reviewer")) == 1
    assert _retry_notes(world) == []


def test_a_death_with_a_report_is_judged(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    malformed = (_STAGE_REPORTS / "chunk-9-stage-3.md").read_text(encoding="utf-8")
    world.agent.playbooks[("reviewer", 1)] = AgentPlaybook(
        exit_code=0,
        final_text=malformed,
        session_id="ses_r1",
        death=AgentDeath(kind=AgentDeathKind.OUTPUT_CAP, detail="finish=length output=0"),
    )

    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.verdict is Verdict.FAILED
    row = get_run(world.ledger, outcome.run_id)
    assert row is not None
    assert row.error_reason == "verify:ReportMalformed"
    assert len(world.agent.calls_of("reviewer")) == 1
    assert _retry_notes(world) == []


def test_retry_sleeps_through_the_seam(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    _script_dead_stages_then_ship(world, stage=1, death_kind=AgentDeathKind.PROVIDER)

    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE
    assert world.sleeper.requested == [STAGE_RETRY_DELAY_SECONDS]


def test_retry_prompt_carries_the_landed_digest(tmp_path: Path) -> None:
    world = make_world(tmp_path)

    def commit_change() -> None:
        world.commit_change()

    world.agent.playbooks[("implementer", 1)] = AgentPlaybook(
        exit_code=0,
        final_text="",
        session_id="ses_i1_dead",
        on_exit=commit_change,
        death=AgentDeath(kind=AgentDeathKind.OUTPUT_CAP, detail="finish=length output=0"),
    )
    world.agent.playbooks[("implementer", 2)] = AgentPlaybook(
        final_text=stage_report_text(9, 2),
        session_id="ses_i2",
    )
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()

    outcome = run_dispatch(world.seams, _spec(world))
    assert outcome.state is RunState.READY_FOR_MERGE

    impl_calls = world.agent.calls_of("implementer")
    assert len(impl_calls) == 2
    assert impl_calls[1].verb == "spawn"
    assert "<<<LANDED_STATE\n" in impl_calls[1].prompt
    assert "<<<STAGE_RETRY\n" in impl_calls[1].prompt
    assert impl_calls[1].prompt.index("LANDED_STATE>>>") < impl_calls[1].prompt.index(
        "<<<STAGE_RETRY\n"
    )


def test_compressed_walk_retries_a_dead_stage(tmp_path: Path) -> None:
    world = make_world(tmp_path, plan_text=PLAN_TEXT_DOCS_ONLY)
    world.agent.playbooks[("implementer", 1)] = AgentPlaybook(
        exit_code=0,
        final_text="",
        session_id="ses_c1_dead",
        death=AgentDeath(kind=AgentDeathKind.OUTPUT_CAP, detail="finish=length output=0"),
    )

    def compressed_ok() -> None:
        world.commit_plan()
        world.commit_change()

    world.agent.playbooks[("implementer", 2)] = AgentPlaybook(
        final_text=stage_report_text(9, 2),
        session_id="ses_c2",
        on_exit=compressed_ok,
    )
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()

    outcome = run_dispatch(world.seams, _spec(world, compressed=True))
    assert outcome.state is RunState.READY_FOR_MERGE
    impl_calls = world.agent.calls_of("implementer")
    assert len(impl_calls) == 2
    assert [call.verb for call in impl_calls] == ["spawn", "spawn"]
    assert "<<<COMPRESSED\n" in impl_calls[1].prompt
    assert "<<<STAGE_RETRY\n" in impl_calls[1].prompt


def test_a_re_entered_walk_counts_its_retries_afresh(tmp_path: Path) -> None:
    world = make_world(tmp_path)
    death = AgentDeath(kind=AgentDeathKind.OUTPUT_CAP, detail="finish=length output=0")
    for attempt in (1, 2, 3):
        world.agent.playbooks[("planner", attempt)] = AgentPlaybook(
            exit_code=0,
            final_text="",
            session_id=f"ses_p{attempt}",
            death=death,
        )

    first = run_dispatch(world.seams, _spec(world))
    assert first.verdict is Verdict.FAILED
    row = get_run(world.ledger, first.run_id)
    assert row is not None
    assert row.error_reason == "agent_death:output_cap"

    def commit_plan() -> None:
        world.commit_plan()

    world.agent.playbooks[("planner", 4)] = AgentPlaybook(
        exit_code=0,
        final_text="",
        session_id="ses_p4",
        death=death,
    )
    world.agent.playbooks[("planner", 5)] = AgentPlaybook(
        final_text=stage_report_text(9, 1),
        session_id="ses_p5",
        on_exit=commit_plan,
    )
    _ship_children(world)
    world.script_reconcile_uptodate()
    world.script_watch_green()

    second = run_dispatch(world.seams, _spec(world, from_state=RunState.PREPARED))
    assert second.state is RunState.READY_FOR_MERGE
    planner_calls = world.agent.calls_of("planner")
    assert [call.attempt for call in planner_calls] == [1, 2, 3, 4, 5]
    assert [call.verb for call in planner_calls] == ["spawn"] * 5
