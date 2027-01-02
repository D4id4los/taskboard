"""The orchestrator's fixture world (stage-1 plan §12, D19).

One builder assembles the whole fake world the orchestrator acts
through: the fixture repository pair (real git, the fake doctor, the
real target-dir helper), the ledger, the scripted agent runner, the
intercepting runner (real git; scripted ``gh``/``uv``/``bash``
children), and the seams.

The world does NOT pre-create the run worktree — the orchestrator's
forward ``wt create`` owns that (the chunk-4 branch-exists refusal is
the #1185 law, and the full-loop tests exercise it). Instead the
default playbooks carry ``on_exit`` hooks: the fixture stand-in for the
work a real stage agent's process does, so the staged facts (the plan
commit, the harness change) land at the moment the faked child
finishes — no stage ships (ruling Q5, #2461; the orchestrator ships).
The resume/finish tests that hand-shape the ledger call
``create_worktree()`` explicitly — their world models a
crash after the worktree existed.

No test touches the network; no wall clock is read; nothing sleeps for
real.
"""

import json
import sqlite3
from collections.abc import Callable
from dataclasses import dataclass
from datetime import UTC, datetime
from pathlib import Path

from conftest import RecordingSleeper

from fixtures.agent_runner import AgentPlaybook, ScriptedAgentRunner
from fixtures.gh_json import api_ok, ruleset_detail_json, ruleset_list_json, ruleset_list_row
from fixtures.git_repo import git, git_out, make_repo_pair
from fixtures.intercept import InterceptRunner
from harness.cache.target_dir import resolve_slug, resolve_target_dir
from harness.clock import FrozenClock
from harness.dispatch.ledger import connect, migrate
from harness.dispatch.orchestrator import Seams
from harness.gh.client import GhClient
from harness.gh.pulls import merged_pulls_argv
from harness.gh.rulesets import ruleset_detail_argv, ruleset_list_argv
from harness.gh.runs import ci_pull_runs_argv
from harness.issues import store as issues_store
from harness.logstore import EventStore
from harness.runner import FakeResult
from harness.worktrees.lifecycle import create

_NOW = datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC)

#: One FAILed ADVISORY check row (#2521): the ruleset does not require
#: it; the script lists it and tallies it under ``advisory``.
ADVISORY_FAIL_ROW = (
    '{"class": "FAIL", "name": "Code Coverage", "durationSeconds": 10,'
    ' "url": null, "required": false}'
)

#: The fixture dispatch plan: one chunk heading (the branch the world
#: runs on), the prompts the stage loop assembles from.
PLAN_TEXT = """# [Plan] Fixture dispatch plan

A minimal house dispatch plan for the orchestrator fixtures.

## 9. Chunk 9 — the fixture chunk (`dx/fixture-chunk`, #2399)

- **Covers** (normative): the fixture chunk covers nothing real; it
  exists so the loop has a parsed heading, branch and issue number.
- **Acceptance**:
  - [ ] the loop runs it end to end in fixtures.

**Prompt 9.1 (planning):**

```text
You are the stage-1 PLANNING agent for the fixture chunk.
Write the plan; report with the hand-off block.
```

**Prompt 9.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for the fixture chunk.
Implement; report with the hand-off block.
```

**Prompt 9.3 (review):**

```text
You are the stage-3 REVIEW agent for the fixture chunk.
Review, rebase, report with the hand-off block; do not push and do
not open a PR - the orchestrator ships after your report verifies.
```
"""

#: The docs-only variant (stage-1 chunk-9 plan D8): the same chunk with
#: the dispatcher's explicit ``- **docs-only**`` marker in the Covers
#: block — the compressed walk's plan.
PLAN_TEXT_DOCS_ONLY = """# [Plan] Fixture dispatch plan (docs-only)

A minimal house dispatch plan for the orchestrator fixtures; the chunk
carries the dispatcher's explicit docs-only marker.

## 9. Chunk 9 — the fixture chunk (`dx/fixture-chunk`, #2399)

- **Covers** (normative): the fixture chunk covers nothing real; it
  exists so the loop has a parsed heading, branch and issue number.
- **docs-only**: the fixture chunk edits documentation only (the
  dispatcher's explicit marker; never inferred).
- **Acceptance**:
  - [ ] the loop runs it end to end in fixtures.

**Prompt 9.1 (planning):**

```text
You are the stage-1 PLANNING agent for the fixture chunk.
Write the plan; report with the hand-off block.
```

**Prompt 9.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for the fixture chunk.
Implement; report with the hand-off block.
```

**Prompt 9.3 (review):**

```text
You are the stage-3 REVIEW agent for the fixture chunk.
Review, rebase, report with the hand-off block; do not push and do
not open a PR - the orchestrator ships after your report verifies.
```
"""

BRANCH = "dx/fixture-chunk"
ISSUE = 2399

GREEN_GATE_ROWS = '    - {cmd: "uv run pytest .", exit: 0, passed: 2, failed: 0}\n'


def stage_report_text(chunk: int, stage: int, *, gates_rows: str = GREEN_GATE_ROWS) -> str:
    """A valid hand-off block in the corpus shape (the parser's own
    grammar); the gate rows are the caller's data."""
    return (
        "Verdict line for the fixture stage.\n\n"
        "```yaml\n"
        "harness_stage_report:\n"
        f"  v: 1\n  chunk: {chunk}\n  stage: {stage}\n  status: done\n"
        '  commits: ["0123456789abcdef0123456789abcdef01234567"]\n'
        f"  gates:\n{gates_rows}"
        "  tests_added: 2\n"
        "  goldens_touched: []\n"
        "  deviations: []\n"
        "  out_of_scope: []\n"
        "  blocker: null\n"
        "```\n"
    )


class _Hooks:
    """The mutable world reference the playbook closures resolve at
    call time (the world does not exist when the playbooks are built)."""

    def __init__(self) -> None:
        self.world: World | None = None


class RecordingKiller:
    """The abort seam's test double: records every (pid, signal)
    instead of touching the real process table — the fixture pids are
    never sent to the box (a live pid collision would signal an
    innocent process). ``on_signal`` is the hook a test arms to model
    the child's death at signal time."""

    def __init__(self) -> None:
        self.signals: list[tuple[int, int]] = []
        self.on_signal: Callable[[int, int], None] | None = None

    def __call__(self, pid: int, sig: int) -> None:
        self.signals.append((pid, sig))
        if self.on_signal is not None:
            self.on_signal(pid, sig)


def default_playbooks(hooks: _Hooks) -> dict[tuple[str, int], AgentPlaybook]:
    """The three stage agents' green playbooks whose on_exit hooks land
    the facts the hand-off blocks promise (the plan commit, the harness
    change). No stage ships: under harness dispatch the orchestrator
    pushes and opens the PR after a stage's report verifies (ruling
    Q5, #2461) — the reviewer's on_exit is gone."""

    def _planner_exit() -> None:
        if hooks.world is not None:
            hooks.world.commit_plan()

    def _implementer_exit() -> None:
        if hooks.world is not None:
            hooks.world.commit_change()

    return {
        ("planner", 1): AgentPlaybook(
            final_text=stage_report_text(9, 1), session_id="ses_p1", on_exit=_planner_exit
        ),
        ("implementer", 1): AgentPlaybook(
            final_text=stage_report_text(9, 2), session_id="ses_i1", on_exit=_implementer_exit
        ),
        ("reviewer", 1): AgentPlaybook(final_text=stage_report_text(9, 3), session_id="ses_r1"),
    }


@dataclass
class World:
    """The assembled fixture world plus the helpers the tests shape it
    with (commits, pushes, scripts)."""

    tmp: Path
    upstream: Path
    main: Path
    worktree: Path
    branch: str
    plan_path: Path
    ledger: sqlite3.Connection
    store: EventStore
    home: Path
    clock: FrozenClock
    sleeper: RecordingSleeper
    runner: InterceptRunner
    agent: ScriptedAgentRunner
    client: GhClient
    seams: Seams
    proc: Path
    killer: RecordingKiller

    @property
    def issues_conn(self) -> sqlite3.Connection | None:
        """The issues store connection behind the seams (the
        chunk_link rows' sink)."""
        return self.seams.issues_conn

    # --- world shaping helpers (real git in the fixture repos) ---

    def create_worktree(self) -> Path:
        """The orchestrator's own ``wt create``, for the hand-shaped
        worlds (a crash resume models a world where the worktree
        existed)."""
        created = create(
            self.main,
            self.branch,
            parent=self.main.parent,
            runner=self.runner,
            leases_home=self.home,
            clock=self.clock,
            store=self.store,
            scratch_dir=self.tmp / "doctor-scratch",
            target_env=self.seams.target_env,
        )
        return created.path

    def head(self) -> str:
        return git_out("rev-parse", "HEAD", cwd=self.worktree)

    def commit_plan(self) -> str:
        """The stage-1 agent's landed fact: the chunk plan committed."""
        target = self.worktree / ".artifacts" / "plans" / "2026-12-30-fixture-plan.md"
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(PLAN_TEXT, encoding="utf-8")
        git("add", "--", ".artifacts/plans/2026-12-30-fixture-plan.md", cwd=self.worktree)
        git("commit", "-q", "-m", "docs(plan): the fixture chunk plan (#2399)", cwd=self.worktree)
        return self.head()

    def commit_change(self) -> str:
        """The stage-2 agent's landed fact: a harness-only commit."""
        target = self.worktree / "harness" / "src" / "fixture.py"
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text("x = 1\n", encoding="utf-8")
        git("add", "--", "harness/src/fixture.py", cwd=self.worktree)
        git("commit", "-q", "-m", "feat(harness): the fixture change (#2399)", cwd=self.worktree)
        return self.head()

    def push(self) -> None:
        """Move the branch's remote-tracking ref to the branch head —
        the fixture idiom for the fetched tip moving."""
        git("update-ref", f"refs/remotes/origin/{self.branch}", self.head(), cwd=self.main)

    def push_branch(self) -> None:
        """Push the fixture branch itself: the remote-tracking ref the
        stage-3 verification reads (upstream == HEAD)."""
        git("push", "-q", "origin", self.branch, cwd=self.worktree)

    def mark_dirty(self) -> None:
        (self.worktree / "scratch.txt").write_text("dirty\n", encoding="utf-8")

    # --- child scripting helpers (append — never resets the queue;
    # --- the lazy spellings resolve the worktree HEAD at consumption
    # --- time, since the full-loop run creates the worktree itself) ---

    def script_gh(self, *results: FakeResult) -> None:
        for result in results:
            self.runner.append_script("gh", result)

    def script_bash(self, *results: FakeResult) -> None:
        for result in results:
            self.runner.append_script("bash", result)

    def _current_head(self) -> str:
        """The worktree head, or a placeholder when the full-loop run
        has not created the worktree yet (a hand-shaped world)."""
        try:
            return self.head()
        except AssertionError:
            return "0" * 40

    def script_status(
        self,
        *,
        check: str = "PASS",
        merge_state: str = "CLEAN",
        advisory: str = "",
    ) -> None:
        """One green/failed status read, resolved lazily (optionally
        with a non-CLEAN merge state — the merge guard's BEHIND path;
        ``advisory`` appends advisory check rows beside the required
        ``CI`` one — ``ADVISORY_FAIL_ROW`` models a red advisory
        check)."""
        rows = f'{{"class": "{check}", "name": "CI", "durationSeconds": 10, "url": null}}'
        if advisory:
            rows = f"{rows}, {advisory}"
        self.runner.append_lazy(
            "bash",
            lambda: FakeResult(
                returncode=0,
                stdout=self.status_document(rows, self._current_head(), merge_state=merge_state),
            ),
        )

    def script_diffstat(self) -> None:
        """The bundle's diffstat read (the gh ``pr view`` carrier),
        resolved lazily against the run's head."""
        self.runner.append_lazy(
            "gh",
            lambda: FakeResult(
                returncode=0,
                stdout=json.dumps(
                    {
                        "commits": [],
                        "changedFiles": 1,
                        "additions": 1,
                        "deletions": 0,
                        "baseRefOid": self._current_head(),
                    }
                ).encode(),
            ),
        )

    def script_pull(self) -> None:
        """One pull-row read (the gh ``pr view`` carrier), resolved
        lazily against the run's head."""
        self.runner.append_lazy(
            "gh",
            lambda: FakeResult(returncode=0, stdout=self.pull_row(ISSUE, self._current_head())),
        )

    def status_document(
        self, checks: str, head_oid: str, failed_excerpts: str = "", merge_state: str = "CLEAN"
    ) -> bytes:
        """The pr-watch.sh wire shape (fixtures.pr_watch_json's layout),
        with the counts derived from the check rows exactly as the
        script's tally loops derive them: the REQUIRED rows under
        ``counts``, the advisory ones (``"required": false``) under
        ``advisory`` (#2521)."""

        def tally(rows: list[str]) -> str:
            counts = ", ".join(
                f'"{key}": {sum(f'"class":"{cls}"' in row.replace(" ", "") for row in rows)}'
                for key, cls in (("pass", "PASS"), ("fail", "FAIL"), ("pending", "PENDING"))
            )
            return "{" + counts + ', "skip": 0}'

        rows = [row for row in checks.split("}, {") if row]
        required = [row for row in rows if '"required": false' not in row]
        advisory = [row for row in rows if '"required": false' in row]
        doc = (
            '{"pr": "2399", "state": "OPEN", "mergeStateStatus": "' + merge_state + '",'
            ' "behind": false, "headRefName": "dx/fixture-chunk",'
            ' "baseRefName": "main", "headRefOid": "' + head_oid + '",'
            f' "counts": {tally(required)}, "advisory": {tally(advisory)},'
            f' "checks": [{checks}], "failedExcerpts": [{failed_excerpts}]}}'
        )
        return doc.encode()

    def answer_rulesets(self, *contexts: str) -> None:
        """The fake repository's ruleset — a standing answer, not a
        queued child: the watch's required-contexts filter and the merge
        verb's guard read it wherever the walk stands (D11; the watch
        since #2521), so it must not depend on the ``gh`` queue's
        order. ``*contexts`` are the required check contexts (empty: an
        active ruleset requiring nothing — every check advisory)."""
        self.runner.standing(
            list(ruleset_list_argv()),
            api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))),
        )
        self.runner.standing(
            list(ruleset_detail_argv(1)),
            api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(contexts))),
        )

    def script_watch_green(self, *, advisory: str = "") -> None:
        """The wait child exits 0 (its tallies are the required checks'
        — an advisory PENDING does not hold it, a FAILed one does not
        fail it, #2521); the status read is green, optionally beside
        advisory rows."""
        self.script_bash(FakeResult(returncode=0, stdout=b"all green\n"))
        self.script_status(advisory=advisory)

    def script_watch_failing(self) -> None:
        """The wait child exits 1 (a check failed); the status read
        carries the FAIL row and its excerpt."""
        self.script_bash(FakeResult(returncode=1, stdout=b"failing\n"))
        self.script_status(check="FAIL")

    def script_reconcile_uptodate(self) -> None:
        """The entry reconcile's status read reporting a non-conflicting
        base (the 2027-01-01 non-strict policy, plan §5.2): one green
        status child, NO rebase child — a merely-behind base needs no
        rebase and no re-run, so the walk proceeds to the watch (the
        name keeps the old "the reconcile found nothing to do" reading;
        the child is a status read since the policy landed)."""
        self.script_status()

    def script_reconcile_dirty(self) -> None:
        """The entry reconcile's status read reporting ``DIRTY`` — the
        one conflicting-base shape the non-strict reconcile routes to
        the fixup round (the old ``RebaseConflict`` route)."""
        self.script_status(merge_state="DIRTY")

    def script_main_runs(self, *runs: dict[str, object]) -> None:
        """One ``gh run list`` child (the main-CI verdict read, 2027-01-01
        plan §5.3) carrying the given run rows; ``*()`` is the no-run
        shape (the verdict's unknown)."""
        self.script_gh(FakeResult(returncode=0, stdout=json.dumps(list(runs)).encode()))

    def green_main_run(self) -> dict[str, object]:
        """One completed, successful CI push run row on ``main``."""
        return {"databaseId": 5001, "status": "completed", "conclusion": "success"}

    def red_main_run(
        self, *, database_id: int = 4999, conclusion: str = "failure"
    ) -> dict[str, object]:
        """One completed, failed CI push run row on ``main`` (the
        deciding run a ``MainRed`` wait names)."""
        return {"databaseId": database_id, "status": "completed", "conclusion": conclusion}

    def script_merge_children(self, merge_sha: str) -> None:
        """pr_merge's status snapshot (green, CLEAN, at the verified
        head); the merge call itself is a gh child."""
        self.script_status()

    def pull_row(self, number: int, head_oid: str) -> bytes:
        return json.dumps(
            {
                "number": number,
                "title": "the fixture PR",
                "state": "OPEN",
                "headRefName": self.branch,
                "baseRefName": "main",
                "headRefOid": head_oid,
                "mergeStateStatus": "CLEAN",
                "mergeable": "MERGEABLE",
                "url": f"https://github.com/D4id4los/taskboard/pull/{number}",
            }
        ).encode()


def make_world(
    tmp_path: Path,
    *,
    playbooks: dict[tuple[str, int], AgentPlaybook] | None = None,
    doctor_exit: int = 0,
    plan_text: str = PLAN_TEXT,
) -> World:
    """Build the world. With the default playbooks the staged facts land
    through the on_exit hooks as the faked stages complete; ``plan_text``
    swaps the dispatch plan (the docs-only variant drives the compressed
    walk)."""
    upstream, main = make_repo_pair(tmp_path, doctor_exit=doctor_exit)
    home = tmp_path / "harness-home"
    home.mkdir()
    ledger = connect(home / "ledger.db")
    migrate(ledger)
    issues_conn = issues_store.connect(home / "issues.db")
    issues_store.migrate(issues_conn)
    clock = FrozenClock(_NOW)
    sleeper = RecordingSleeper()
    runner = InterceptRunner()
    store = EventStore(home=home)

    plan_path = tmp_path / "dispatch-plan.md"
    plan_path.write_text(plan_text, encoding="utf-8")

    target_env = {"TASKBOARD_TARGET_ROOT": str(tmp_path / "targets")}
    # The fake suite-gate status script (the admission slot read runs it
    # for real, from the main checkout's working tree).
    suite_script = main / "scripts" / "run-quality-gates.sh"
    suite_script.write_text(
        "#!/usr/bin/env bash\necho 'lock is FREE: /var/tmp/lock'\n", encoding="utf-8"
    )
    suite_script.chmod(0o755)

    # The expected worktree path — the one the orchestrator's forward
    # ``wt create`` will produce (the same slug rule, the same parent).
    slug = resolve_slug(main, BRANCH, runner, env=target_env)
    worktree = main.parent / f"taskboard-WT-{slug}"
    # The warm mark: prewarm then takes the AlreadyWarm path — no child.
    target = resolve_target_dir(main, BRANCH, runner, env=target_env)
    (target / "debug" / ".fingerprint").mkdir(parents=True, exist_ok=True)
    (target / "debug" / ".fingerprint" / "marker").write_text("warm\n", encoding="utf-8")

    # The scripted package-gate children.
    runner.script("uv", [FakeResult(returncode=0) for _ in range(24)])

    proc = tmp_path / "proc"
    (proc / "sys" / "kernel" / "random").mkdir(parents=True)
    (proc / "sys" / "kernel" / "random" / "boot_id").write_text("boot-w\n", encoding="utf-8")

    hooks = _Hooks()
    resolved_playbooks = playbooks if playbooks is not None else default_playbooks(hooks)
    agent = ScriptedAgentRunner(playbooks=resolved_playbooks)
    client = GhClient(runner=runner, clock=clock, sleeper=sleeper, store=store)
    script = main / "scripts" / "pr-watch.sh"
    killer = RecordingKiller()
    world = World(
        tmp=tmp_path,
        upstream=upstream,
        main=main,
        worktree=worktree,
        branch=BRANCH,
        plan_path=plan_path,
        ledger=ledger,
        store=store,
        home=home,
        clock=clock,
        sleeper=sleeper,
        runner=runner,
        agent=agent,
        client=client,
        seams=Seams(
            runner=runner,
            client=client,
            agent_runner=agent,
            store=store,
            ledger=ledger,
            clock=clock,
            sleeper=sleeper,
            home=home,
            main_checkout=main,
            scratch_dir=tmp_path / "doctor-scratch",
            meminfo_path=tmp_path / "meminfo",
            proc_root=proc,
            script=script,
            target_env=target_env,
            issues_conn=issues_conn,
            signal_pid=killer,
        ),
        proc=proc,
        killer=killer,
    )
    world.seams.meminfo_path.write_text("MemAvailable:       16777216 kB\n", encoding="utf-8")
    world.answer_rulesets("CI")
    # Standing queue-read facts (stage-1 chunk-4 plan D19): the queue
    # step reads both on every MERGING pass even in shadow; serving them
    # as standing answers keeps every existing test's gh FIFO untouched.
    # The queue-step tests override these per test.
    runner.standing(ci_pull_runs_argv(BRANCH), FakeResult(returncode=0, stdout=b"[]"))
    runner.standing(merged_pulls_argv(100), FakeResult(returncode=0, stdout=b"[]"))
    hooks.world = world
    return world
