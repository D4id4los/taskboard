"""The stage verification (design §13, stage-1 plan §9, decisions D10,
D11): the typed findings per stage and the harness's own gate re-runs.

The verifier never trusts the stage agent's report: the package gates
are re-run by the harness itself at HEAD (design §13 — "seconds, so it
always re-runs instead of trusting the report"), the agent's own gate
rows are evidence only. When a chunk touched Rust-relevant paths the
workspace suite gate additionally runs through
``scripts/run-quality-gates.sh`` (P2; counted as a slot toward the
cap). Under ruling Q5/#2461 the stage-3 verification splits: the LOCAL
facts (clean tree, the hand-off block) verify before the orchestrator
ships, and :func:`verify_pr_facts` verifies the PR facts after — its
``verified_sha`` (the worktree HEAD) is what ``pr merge``'s
``HeadDrifted`` guard later consumes.

The verification result carries the parsed hand-off block; the
evidence block forwarded to stage 3 is that block's ``gates``,
``tests_added``, ``goldens_touched`` and ``deviations`` verbatim
(docs/agent_dispatch.org §3).
"""

from __future__ import annotations

import enum
from dataclasses import dataclass
from pathlib import Path

from harness.clock import Clock
from harness.dispatch.report_block import (
    ReportBlockError,
    ReportBlockVariant,
    StageReport,
    parse_stage_report,
)
from harness.gates.quality import (
    GateOutcome,
    run_package_gates,
    run_rust_gate,
    rust_relevant,
)
from harness.gh.client import GhClient, Transport
from harness.gh.pulls import pull_body, pull_get
from harness.logstore import EventStore
from harness.runner import SubprocessRunner


class FindingKind(enum.StrEnum):
    """The typed finding variants of design §13 (the names are the
    design's; tests assert the enum member, never message text)."""

    NO_COMMITS = "NoCommits"
    DIRTY_TREE = "DirtyTree"
    PLAN_FILE_MISSING = "PlanFileMissing"
    REPORT_MISSING = "ReportMissing"
    REPORT_MALFORMED = "ReportMalformed"
    GATES_FAILED = "GatesFailed"
    BRANCH_NOT_PUSHED = "BranchNotPushed"
    PR_MISSING = "PrMissing"
    PR_BODY_EMPTY = "PrBodyEmpty"


@dataclass(frozen=True)
class Finding:
    """One typed verification finding (design §13's variant list)."""

    kind: FindingKind
    files: tuple[str, ...] = ()
    cmd: str | None = None
    exit_code: int | None = None


@dataclass(frozen=True)
class StageFacts:
    """The per-stage facts the verifier reads over: the run's worktree,
    its branch, and the stage agent's final message (the hand-off
    block's carrier)."""

    worktree: Path
    branch: str | None
    final_text: str | None


@dataclass(frozen=True)
class Verification:
    """The typed result: the findings, the parsed hand-off block (when
    one parsed), and stage 3's verified HEAD."""

    findings: tuple[Finding, ...]
    report: StageReport | None
    verified_sha: str | None = None

    @property
    def ok(self) -> bool:
        return not self.findings


def _git_out(runner: SubprocessRunner, worktree: Path, args: list[str]) -> str:
    result = runner.run(["git", "-C", str(worktree), *args])
    if result.returncode != 0:
        raise Transport(f"git {' '.join(args[:2])} failed in the worktree")
    return result.stdout.decode(errors="replace").strip()


def _dirty_files(runner: SubprocessRunner, worktree: Path) -> tuple[str, ...]:
    result = runner.run(["git", "-C", str(worktree), "status", "--porcelain"])
    if result.returncode != 0:
        # An unreadable tree is not clean (fail-safe): the finding
        # carries no file names — the tree could not be read at all.
        return ("<unreadable>",)
    return tuple(
        line[3:].strip() for line in result.stdout.decode(errors="replace").splitlines() if line
    )


def report_is_missing(final_text: str | None) -> bool:
    """True iff ``final_text`` lacks a hand-off report block — the exact
    predicate of ``_parsed_report``'s ``REPORT_MISSING`` finding, derived
    from it so the two cannot drift (stage-retry plan D2: a malformed
    block IS present and is judged by verification, never retried)."""
    finding, _ = _parsed_report(final_text)
    return finding is not None and finding.kind is FindingKind.REPORT_MISSING


def _parsed_report(final_text: str | None) -> tuple[Finding | None, StageReport | None]:
    """The hand-off block's fate: the typed finding (missing or
    malformed) or the parsed report."""
    if final_text is None:
        return Finding(kind=FindingKind.REPORT_MISSING), None
    parsed: StageReport | ReportBlockError = parse_stage_report(final_text)
    if isinstance(parsed, ReportBlockError):
        finding = (
            Finding(kind=FindingKind.REPORT_MISSING)
            if parsed.variant is ReportBlockVariant.MISSING
            else Finding(kind=FindingKind.REPORT_MALFORMED)
        )
        return finding, None
    return None, parsed


def _verify_stage1(
    runner: SubprocessRunner, facts: StageFacts
) -> tuple[list[Finding], StageReport | None]:
    """Stage 1 (design §13): the chunk plan exists and is committed."""
    findings: list[Finding] = []
    dirty = _dirty_files(runner, facts.worktree)
    if dirty:
        findings.append(Finding(kind=FindingKind.DIRTY_TREE, files=dirty))
    added = _git_out(
        runner,
        facts.worktree,
        ["diff", "--name-only", "--diff-filter=A", "origin/main..HEAD"],
    )
    if not any(path.startswith(".artifacts/plans/") for path in added.splitlines()):
        findings.append(Finding(kind=FindingKind.PLAN_FILE_MISSING))
    report_finding, report = _parsed_report(facts.final_text)
    if report_finding is not None:
        findings.append(report_finding)
    return findings, report


def _verify_stage2(
    runner: SubprocessRunner,
    facts: StageFacts,
    *,
    store: EventStore,
    clock: Clock,
) -> tuple[list[Finding], StageReport | None]:
    """Stage 2 (design §13): commits, clean tree (checked twice), the
    parsed block, and the package gates re-run at HEAD."""
    findings: list[Finding] = []
    commits = _git_out(runner, facts.worktree, ["log", "--format=%H", "origin/main..HEAD"])
    if not commits:
        findings.append(Finding(kind=FindingKind.NO_COMMITS))
    dirty = _dirty_files(runner, facts.worktree)
    if dirty:
        findings.append(Finding(kind=FindingKind.DIRTY_TREE, files=dirty))
    report_finding, report = _parsed_report(facts.final_text)
    if report_finding is not None:
        findings.append(report_finding)
    # The harness re-runs the package gates at HEAD itself (D10) — the
    # agent's own gate rows are evidence, never the oracle.
    harness_dir = facts.worktree / "harness"
    outcomes: tuple[GateOutcome, ...] = run_package_gates(
        runner, harness_dir=harness_dir, store=store, clock=clock
    )
    findings.extend(
        Finding(kind=FindingKind.GATES_FAILED, cmd=outcome.command, exit_code=outcome.exit_code)
        for outcome in outcomes
        if not outcome.ok
    )
    # The tree is checked twice (the teardown guards' own discipline):
    # once at entry, once after the gates.
    dirty_after = _dirty_files(runner, facts.worktree)
    if dirty_after:
        findings.append(Finding(kind=FindingKind.DIRTY_TREE, files=dirty_after))
    if rust_relevant(
        _git_out(runner, facts.worktree, ["diff", "--name-only", "origin/main...HEAD"]).splitlines()
    ):
        suite = run_rust_gate(runner, worktree=facts.worktree, store=store, clock=clock)
        if not suite.ok:
            findings.append(
                Finding(
                    kind=FindingKind.GATES_FAILED,
                    cmd=suite.command,
                    exit_code=suite.exit_code,
                )
            )
    return findings, report


def _verify_stage3_local(
    runner: SubprocessRunner,
    facts: StageFacts,
) -> tuple[list[Finding], StageReport | None, str | None]:
    """Stage 3's LOCAL facts (D3, ruling Q5/#2461): a clean tree (the
    orchestrator pushes what is COMMITTED — uncommitted work would
    silently vanish at the push) and the parsed hand-off block. The PR
    facts are a separate, later check (:func:`verify_pr_facts`) — the
    orchestrator ships between the two, so this layer never touches
    ``gh``. Gates are not re-run at stage 3 (the reviewer's evidence
    block covers them, docs/agent_dispatch.org §3)."""
    findings: list[Finding] = []
    dirty = _dirty_files(runner, facts.worktree)
    if dirty:
        findings.append(Finding(kind=FindingKind.DIRTY_TREE, files=dirty))
    report_finding, report = _parsed_report(facts.final_text)
    if report_finding is not None:
        findings.append(report_finding)
    head = _git_out(runner, facts.worktree, ["rev-parse", "HEAD"])
    return findings, report, head


def verify_pr_facts(
    runner: SubprocessRunner,
    *,
    facts: StageFacts,
    client: GhClient,
) -> Verification:
    """The PR facts after the orchestrator's ship (D3, used only by
    ``_ship``): the PR exists for the branch, its remote head IS the
    worktree tip (GitHub's view is the P6-authoritative one, and it is
    the value ``pr merge``'s ``HeadDrifted`` guard later consumes), its
    body is non-empty; ``verified_sha`` pins the worktree HEAD. A
    transport failure PROPAGATES (the parkable class, #2465 D5.4 — it
    is never typed as the PR_MISSING verdict; that finding survives
    only for the branch-None fact below)."""
    findings: list[Finding] = []
    head = _git_out(runner, facts.worktree, ["rev-parse", "HEAD"])
    if facts.branch is None:
        findings.append(Finding(kind=FindingKind.PR_MISSING))
        return Verification(findings=tuple(findings), report=None, verified_sha=head)
    pull = pull_get(client, facts.branch)
    if pull.head_ref_oid != head:
        findings.append(Finding(kind=FindingKind.BRANCH_NOT_PUSHED))
    body = pull_body(client, pull.number)
    if not body.strip():
        findings.append(Finding(kind=FindingKind.PR_BODY_EMPTY))
    return Verification(findings=tuple(findings), report=None, verified_sha=head)


def verify_stage(
    runner: SubprocessRunner,
    *,
    stage: int,
    facts: StageFacts,
    store: EventStore,
    clock: Clock,
) -> Verification:
    """The typed stage verification (design §13's per-stage lists; the
    stage-3 list is the LOCAL half of D3's split)."""
    if stage == 1:
        findings, report = _verify_stage1(runner, facts)
        return Verification(findings=tuple(findings), report=report)
    if stage == 2:
        findings, report = _verify_stage2(runner, facts, store=store, clock=clock)
        return Verification(findings=tuple(findings), report=report)
    if stage == 3:
        findings, report, head = _verify_stage3_local(runner, facts)
        return Verification(findings=tuple(findings), report=report, verified_sha=head)
    raise ValueError(f"unknown stage {stage}")
