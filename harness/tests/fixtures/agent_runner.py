"""The scripted agent runner (stage-1 plan D19): plays per (kind,
attempt) a playbook of exit facts, records every spawn/resume call,
and mints deterministic pids for the ledger's pid-before-wait law.

Its final texts carry real hand-off blocks built from the chunk-1-6
corpus shapes (the parser's own fixtures). No process is spawned; no
wall clock is read. A playbook's ``on_exit`` hook runs at the moment
the scripted child finishes — the fixture stand-in for the work the
real agent's process did (landing commits, pushing the branch).
"""

from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

from harness.dispatch.agents import AgentDeath, AgentExit, AgentHandle
from harness.llm.client import TokenUsage


@dataclass(frozen=True)
class AgentPlaybook:
    """One scripted agent exit: the exit code, the final text (the
    hand-off block's carrier), the session id, the usage, the optional
    classified death, and the fixture world's stand-in for the child's
    own work."""

    exit_code: int = 0
    final_text: str = ""
    session_id: str | None = None
    usage: TokenUsage | None = None
    on_exit: Callable[[], None] | None = None
    death: AgentDeath | None = None


@dataclass(frozen=True)
class AgentCall:
    """One recorded spawn or resume call."""

    verb: str  # "spawn" | "resume"
    kind: str
    prompt: str
    worktree: Path
    model: str
    variant: str | None
    stage: int
    attempt: int
    run_id: str
    session_id: str | None = None


@dataclass
class ScriptedAgentRunner:
    """The AgentRunner fake: ``playbooks`` maps ``(kind, attempt)`` to
    the scripted exit; every call is recorded."""

    playbooks: dict[tuple[str, int], AgentPlaybook] = field(default_factory=dict)
    calls: list[AgentCall] = field(default_factory=list)
    _next_pid: int = 4242

    def _handle(self, call: AgentCall) -> AgentHandle:
        playbook = self.playbooks.get((call.kind, call.attempt), AgentPlaybook())
        pid = self._next_pid
        self._next_pid += 1
        if playbook.on_exit is not None:
            playbook.on_exit()
        exit_ = AgentExit(
            exit_code=playbook.exit_code,
            final_text=playbook.final_text,
            session_id=playbook.session_id,
            usage=playbook.usage,
            transcript_path=None,
            death=playbook.death,
        )
        return AgentHandle(pid=pid, identity=None, _wait=lambda: exit_)

    def _record(
        self,
        verb: str,
        *,
        kind: str,
        prompt: str,
        worktree: Path,
        model: str,
        variant: str | None,
        stage: int,
        attempt: int,
        run_id: str,
        session_id: str | None,
    ) -> AgentHandle:
        call = AgentCall(
            verb=verb,
            kind=kind,
            prompt=prompt,
            worktree=worktree,
            model=model,
            variant=variant,
            stage=stage,
            attempt=attempt,
            run_id=run_id,
            session_id=session_id,
        )
        self.calls.append(call)
        return self._handle(call)

    def spawn(
        self,
        prompt: str,
        worktree: Path,
        *,
        stage: int,
        attempt: int,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
    ) -> AgentHandle:
        return self._record(
            "spawn",
            kind=kind,
            prompt=prompt,
            worktree=worktree,
            model=model,
            variant=variant,
            stage=stage,
            attempt=attempt,
            run_id=run_id,
            session_id=None,
        )

    def resume(
        self,
        session_id: str,
        message: str,
        worktree: Path,
        *,
        stage: int,
        attempt: int,
        kind: str,
        model: str,
        variant: str | None,
        run_id: str,
    ) -> AgentHandle:
        return self._record(
            "resume",
            kind=kind,
            prompt=message,
            worktree=worktree,
            model=model,
            variant=variant,
            stage=stage,
            attempt=attempt,
            run_id=run_id,
            session_id=session_id,
        )

    def calls_of(self, kind: str) -> list[AgentCall]:
        return [call for call in self.calls if call.kind == kind]

    def spawn_count(self, kind: str) -> int:
        return len([call for call in self.calls_of(kind) if call.verb == "spawn"])
