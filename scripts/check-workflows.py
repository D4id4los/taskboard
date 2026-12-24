#!/usr/bin/env python3
"""Static linter for GitHub Actions workflow and composite-action YAML files (#1735).

Guards every ``.github/workflows/*.yml`` (and ``.yaml``) and every
``.github/actions/*/action.yml`` (and ``.yaml``) against structural defects
that GitHub Actions rejects only when a workflow triggers — in particular
the #1682 dangling-step defect (a step object carrying neither ``uses`` nor
``run``).

Checks enforced:
- Valid YAML with a mapping root and no duplicate keys at the same level.
- Workflow top-level keys belong to the official GitHub Actions schema.
- ``on:`` trigger is present and is a known event string, a non-empty list of
  known events, or a non-empty mapping of known events (with ``schedule``
  items carrying a non-empty ``cron`` string). Handles PyYAML's YAML 1.1
  coercion of unquoted ``on:`` to ``True``.
- ``jobs:`` is a non-empty mapping; every job carries only known GitHub
  Actions job keys, either calls a reusable workflow (``uses:``, without
  ``runs-on``/``steps``) or specifies ``runs-on`` + a non-empty ``steps``
  list.
- Every workflow step carries only known step keys and has exactly one of
  non-empty ``uses`` or non-empty ``run``.
- Every composite-action step carries only known composite step keys, has
  exactly one of non-empty ``uses`` or non-empty ``run``, and requires a
  non-empty ``shell`` whenever ``run`` is present.
- Every local ``uses: ./…`` reference (workflow step, reusable-workflow job,
  or composite-action step) resolves inside the repository root to either a
  file or a directory containing ``action.yml``, ``action.yaml``, or
  ``Dockerfile``.
- Name-like values carry no plain `` #`` (``#2280``, ``#2324``, ``#2342``,
  ``#2345``): a space-hash starts a YAML comment, so the value is silently
  truncated — step/job ``name:`` values, workflow ``name:``/``run-name:`` and
  composite-action ``name:``/``description:`` and composite-action input/
  output ``description:`` values, and workflow-trigger input ``description:``
  values (under ``on.workflow_dispatch``/``on.workflow_call``); the evidence
  is the raw source line at the scalar's start mark, which still holds the
  text the parsed value has already lost.

Usage:
  python3 scripts/check-workflows.py              # lint this repository
  python3 scripts/check-workflows.py --self-test  # run synthetic fixtures

Exit codes: 0 = clean / all self-tests pass, 1 = violations or failure.
"""

from __future__ import annotations

import os
import sys
import tempfile
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Iterator

import yaml

REPO_ROOT = Path(__file__).resolve().parent.parent

WORKFLOW_TOP_LEVEL_KEYS: frozenset[Any] = frozenset(
    {
        "name",
        "run-name",
        "on",
        True,  # PyYAML 1.1 parses bare `on:` as boolean True
        "permissions",
        "env",
        "defaults",
        "concurrency",
        "jobs",
    }
)

KNOWN_EVENTS: frozenset[str] = frozenset(
    {
        "branch_protection_rule",
        "check_run",
        "check_suite",
        "create",
        "delete",
        "deployment",
        "deployment_status",
        "discussion",
        "discussion_comment",
        "fork",
        "gollum",
        "issue_comment",
        "issues",
        "label",
        "merge_group",
        "milestone",
        "page_build",
        "public",
        "pull_request",
        "pull_request_comment",
        "pull_request_review",
        "pull_request_review_comment",
        "pull_request_target",
        "push",
        "registry_package",
        "release",
        "repository_dispatch",
        "schedule",
        "status",
        "watch",
        "workflow_call",
        "workflow_dispatch",
        "workflow_run",
    }
)

JOB_KEYS: frozenset[str] = frozenset(
    {
        "name",
        "permissions",
        "needs",
        "if",
        "runs-on",
        "environment",
        "concurrency",
        "outputs",
        "env",
        "defaults",
        "steps",
        "timeout-minutes",
        "strategy",
        "continue-on-error",
        "container",
        "services",
        "uses",
        "with",
        "secrets",
        "snapshot",
    }
)

WORKFLOW_STEP_KEYS: frozenset[str] = frozenset(
    {
        "id",
        "if",
        "name",
        "uses",
        "run",
        "working-directory",
        "shell",
        "with",
        "env",
        "continue-on-error",
        "timeout-minutes",
    }
)

ACTION_TOP_LEVEL_KEYS: frozenset[str] = frozenset(
    {
        "name",
        "author",
        "description",
        "inputs",
        "outputs",
        "runs",
        "branding",
    }
)

COMPOSITE_STEP_KEYS: frozenset[str] = frozenset(
    {
        "id",
        "if",
        "name",
        "uses",
        "run",
        "working-directory",
        "shell",
        "with",
        "env",
        "continue-on-error",
    }
)


@dataclass(frozen=True)
class Violation:
    path: str
    code: str
    detail: str
    line: int | None = None

    def format(self) -> str:
        if self.line is not None:
            return f"{self.path}:{self.line} [{self.code}]: {self.detail}"
        return f"{self.path} [{self.code}]: {self.detail}"


class _DuplicateKeyError(yaml.YAMLError):
    def __init__(self, key: Any) -> None:
        super().__init__(f"duplicate mapping key {key!r}")
        self.key = key


class _UniqueKeySafeLoader(yaml.SafeLoader):
    """SafeLoader that rejects duplicate keys within the same YAML mapping."""


def _construct_unique_mapping(
    loader: _UniqueKeySafeLoader, node: yaml.MappingNode, deep: bool = False
) -> dict[Any, Any]:
    mapping: dict[Any, Any] = {}
    for key_node, value_node in node.value:
        key = loader.construct_object(key_node, deep=deep)
        # Distinguish bool True from int 1 while catching exact duplicate keys.
        norm_key = (type(key), key)
        if any((type(k), k) == norm_key for k in mapping):
            raise _DuplicateKeyError(key)
        mapping[key] = loader.construct_object(value_node, deep=deep)
    return mapping


_UniqueKeySafeLoader.add_constructor(
    yaml.resolver.BaseResolver.DEFAULT_MAPPING_TAG,
    _construct_unique_mapping,
)


def _load_yaml_mapping(
    file_path: Path, rel: str, violations: list[Violation]
) -> dict[Any, Any] | None:
    try:
        text = file_path.read_text(encoding="utf-8")
        doc = yaml.load(text, Loader=_UniqueKeySafeLoader)
    except _DuplicateKeyError as exc:
        violations.append(Violation(rel, "duplicate-key", str(exc)))
        return None
    except yaml.YAMLError as exc:
        violations.append(Violation(rel, "yaml-error", str(exc).splitlines()[0]))
        return None
    if not isinstance(doc, dict):
        violations.append(
            Violation(
                rel,
                "root-not-mapping",
                f"expected YAML mapping at root, got {type(doc).__name__}",
            )
        )
        return None
    return doc


def _is_non_empty_str(value: Any) -> bool:
    return isinstance(value, str) and bool(value.strip())


def _check_local_uses(
    repo_root: Path, rel: str, location: str, uses_value: str, violations: list[Violation]
) -> None:
    if not uses_value.startswith("./"):
        return
    # Strip any @ref suffix if a caller accidentally appends one; local uses
    # paths never take @ref, and resolving the literal path will catch it too.
    rel_target = uses_value[2:]
    if not rel_target:
        violations.append(
            Violation(rel, "missing-local-uses", f"{location}: empty local uses path {uses_value!r}")
        )
        return
    root_resolved = repo_root.resolve()
    target = (root_resolved / rel_target).resolve()
    try:
        target.relative_to(root_resolved)
    except ValueError:
        violations.append(
            Violation(
                rel,
                "missing-local-uses",
                f"{location}: local uses path escapes repository root: {uses_value!r}",
            )
        )
        return
    if target.is_dir():
        has_manifest = any(
            (target / name).is_file() for name in ("action.yml", "action.yaml", "Dockerfile")
        )
        if not has_manifest:
            violations.append(
                Violation(
                    rel,
                    "missing-local-uses",
                    f"{location}: local action directory lacks action.yml/action.yaml/Dockerfile: {uses_value!r}",
                )
            )
        return
    if not target.is_file():
        violations.append(
            Violation(
                rel,
                "missing-local-uses",
                f"{location}: local uses target does not exist: {uses_value!r}",
            )
        )


def _check_on_trigger(doc: dict[Any, Any], rel: str, violations: list[Violation]) -> None:
    has_str_on = "on" in doc
    has_bool_on = any(type(k) is bool and k is True for k in doc)
    if has_str_on and has_bool_on:
        violations.append(Violation(rel, "duplicate-on", "both 'on' and unquoted on: present"))
        return
    if not has_str_on and not has_bool_on:
        violations.append(Violation(rel, "missing-on", "workflow is missing top-level 'on:' trigger"))
        return

    on_val = doc["on"] if has_str_on else doc[True]
    if isinstance(on_val, str):
        if on_val not in KNOWN_EVENTS:
            violations.append(
                Violation(rel, "unknown-on-event", f"unknown event in 'on:': {on_val!r}")
            )
        return
    if isinstance(on_val, list):
        if not on_val:
            violations.append(Violation(rel, "invalid-on", "'on:' event list must not be empty"))
            return
        for item in on_val:
            if not isinstance(item, str) or item not in KNOWN_EVENTS:
                violations.append(
                    Violation(rel, "unknown-on-event", f"unknown event in 'on:' list: {item!r}")
                )
        return
    if isinstance(on_val, dict):
        if not on_val:
            violations.append(Violation(rel, "invalid-on", "'on:' mapping must not be empty"))
            return
        for event, cfg in on_val.items():
            if not isinstance(event, str) or event not in KNOWN_EVENTS:
                violations.append(
                    Violation(rel, "unknown-on-event", f"unknown event in 'on:' mapping: {event!r}")
                )
                continue
            if event == "schedule":
                if not isinstance(cfg, list) or not cfg:
                    violations.append(
                        Violation(
                            rel,
                            "invalid-schedule",
                            "'on.schedule' must be a non-empty list of cron entries",
                        )
                    )
                    continue
                for idx, entry in enumerate(cfg):
                    if not isinstance(entry, dict) or not _is_non_empty_str(entry.get("cron")):
                        violations.append(
                            Violation(
                                rel,
                                "invalid-schedule",
                                f"'on.schedule[{idx}]' must be a mapping with a non-empty 'cron' string",
                            )
                        )
            elif cfg is not None and not isinstance(cfg, dict):
                violations.append(
                    Violation(
                        rel,
                        "invalid-on",
                        f"'on.{event}' must be null or a mapping, got {type(cfg).__name__}",
                    )
                )
        return

    violations.append(
        Violation(
            rel,
            "invalid-on",
            f"'on:' must be an event name, list, or mapping, got {type(on_val).__name__}",
        )
    )


def _check_steps(
    repo_root: Path,
    rel: str,
    owner: str,
    steps: Any,
    *,
    composite: bool,
    violations: list[Violation],
) -> None:
    if not isinstance(steps, list) or not steps:
        violations.append(
            Violation(rel, "invalid-steps", f"{owner}: 'steps' must be a non-empty list")
        )
        return
    allowed_keys = COMPOSITE_STEP_KEYS if composite else WORKFLOW_STEP_KEYS
    unknown_code = "unknown-composite-step-key" if composite else "unknown-step-key"
    for idx, step in enumerate(steps):
        loc = f"{owner}.steps[{idx}]"
        if not isinstance(step, dict):
            violations.append(
                Violation(
                    rel,
                    "step-not-mapping",
                    f"{loc}: step must be a mapping, got {type(step).__name__}",
                )
            )
            continue
        for key in step:
            if not isinstance(key, str) or key not in allowed_keys:
                violations.append(
                    Violation(rel, unknown_code, f"{loc}: unknown step key {key!r}")
                )
        has_uses = "uses" in step
        has_run = "run" in step
        if not has_uses and not has_run:
            violations.append(
                Violation(
                    rel,
                    "step-missing-uses-or-run",
                    f"{loc}: step carries neither 'uses' nor 'run' (dangling step)",
                )
            )
            continue
        if has_uses and has_run:
            violations.append(
                Violation(
                    rel,
                    "step-both-uses-and-run",
                    f"{loc}: step carries both 'uses' and 'run'",
                )
            )
            continue
        if has_uses:
            if not _is_non_empty_str(step["uses"]):
                violations.append(
                    Violation(
                        rel,
                        "step-missing-uses-or-run",
                        f"{loc}: 'uses' must be a non-empty string",
                    )
                )
            else:
                _check_local_uses(repo_root, rel, loc, step["uses"], violations)
        if has_run:
            if not _is_non_empty_str(step["run"]):
                violations.append(
                    Violation(
                        rel,
                        "step-missing-uses-or-run",
                        f"{loc}: 'run' must be a non-empty string",
                    )
                )
            if composite and not _is_non_empty_str(step.get("shell")):
                violations.append(
                    Violation(
                        rel,
                        "composite-run-missing-shell",
                        f"{loc}: composite action 'run' step requires a non-empty 'shell'",
                    )
                )


def _mapping_value_node(node: yaml.Node, key: str) -> yaml.Node | None:
    """Return the value node of a compose MappingNode for a scalar *key*."""
    if not isinstance(node, yaml.MappingNode):
        return None
    for key_node, value_node in node.value:
        if isinstance(key_node, yaml.ScalarNode) and key_node.value == key:
            return value_node
    return None


def _iter_step_name_nodes(steps_node: yaml.Node) -> Iterator[tuple[str, yaml.Node]]:
    if not isinstance(steps_node, yaml.SequenceNode):
        return
    for idx, step_node in enumerate(steps_node.value):
        name_node = _mapping_value_node(step_node, "name")
        if name_node is not None:
            yield f"steps[{idx}]", name_node


def _name_candidates(root: yaml.Node, *, composite: bool) -> Iterator[tuple[str, yaml.Node]]:
    """Yield (house location, name node) for every name-like candidate key.

    The walk runs over the compose node tree because the parsed document has
    already lost the tail of any name truncated by a plain `` #``. Candidates
    are the workflow top-level ``name:``/``run-name:`` keys, the composite
    top-level ``name:``/``description:`` keys, the step/job ``name:`` keys,
    the composite ``inputs.<id>.description``/``outputs.<id>.description``
    keys (#2342), and the workflow-trigger input ``description:`` keys under
    ``on.workflow_dispatch``/``on.workflow_call`` (#2345); ``with:``/``env:``
    values stay out of scope.
    """
    for key in ("name", "description") if composite else ("name", "run-name"):
        node = _mapping_value_node(root, key)
        if node is not None:
            yield key, node
    if composite:
        for section in ("inputs", "outputs"):
            section_node = _mapping_value_node(root, section)
            if not isinstance(section_node, yaml.MappingNode):
                continue  # absent, null, or a non-mapping section: nothing to descend
            for id_node, entry_node in section_node.value:
                if not (
                    isinstance(id_node, yaml.ScalarNode)
                    and isinstance(entry_node, yaml.MappingNode)
                ):
                    continue  # exotic key / non-mapping entry cannot carry a description
                description_node = _mapping_value_node(entry_node, "description")
                if description_node is not None:
                    yield f"{section}.{id_node.value}.description", description_node
        steps_node = _mapping_value_node(_mapping_value_node(root, "runs"), "steps")
        for loc, node in _iter_step_name_nodes(steps_node):
            yield f"runs.{loc}", node
        return
    on_node = _mapping_value_node(root, "on")
    if isinstance(on_node, yaml.MappingNode):
        for event in ("workflow_dispatch", "workflow_call"):
            event_node = _mapping_value_node(on_node, event)
            if not isinstance(event_node, yaml.MappingNode):
                continue  # absent, null, or a non-mapping trigger: nothing to descend
            inputs_node = _mapping_value_node(event_node, "inputs")
            if not isinstance(inputs_node, yaml.MappingNode):
                continue  # trigger without inputs: nothing to descend
            for id_node, entry_node in inputs_node.value:
                if not (
                    isinstance(id_node, yaml.ScalarNode)
                    and isinstance(entry_node, yaml.MappingNode)
                ):
                    continue  # exotic key / non-mapping entry cannot carry a description
                description_node = _mapping_value_node(entry_node, "description")
                if description_node is not None:
                    yield f"on.{event}.inputs.{id_node.value}.description", description_node
    jobs_node = _mapping_value_node(root, "jobs")
    if not isinstance(jobs_node, yaml.MappingNode):
        return
    for job_id_node, job_node in jobs_node.value:
        if not isinstance(job_id_node, yaml.ScalarNode):
            continue  # a compose-only exotic key cannot be a real job id
        owner = f"jobs.{job_id_node.value}"
        name_node = _mapping_value_node(job_node, "name")
        if name_node is not None:
            yield owner, name_node
        steps_node = _mapping_value_node(job_node, "steps")
        for loc, node in _iter_step_name_nodes(steps_node):
            yield f"{owner}.{loc}", node


def _scan_name_scalar(node: yaml.Node, lines: list[str]) -> tuple[int, str] | None:
    """Find the first raw `` #`` that truncates a plain name scalar.

    The parsed value has already lost everything from the space-hash on, so
    the evidence is the raw text: the first line from the scalar's start
    column, continuation lines from column 0 (a leading `` #`` there is a
    full-line comment swallowing the scalar's tail). Returns
    ``(1-based line, raw slice from the name's first character)`` or None.
    """
    if not isinstance(node, yaml.ScalarNode):
        return None  # compose resolves aliases to the anchored node; sequences/mappings are not names
    if node.style in ("|", ">"):
        return None  # block scalar: content is literal text
    if node.style in ("'", '"'):
        return None  # quoted scalar: no comment can truncate it
    if not node.value:
        return None  # empty value: nothing is being truncated (`name: #hashtag`)
    for offset, zero_based in enumerate(
        range(node.start_mark.line, node.end_mark.line + 1)
    ):
        column = node.start_mark.column if offset == 0 else 0
        segment = lines[zero_based][column:]
        if segment.find(" #") != -1 or (offset > 0 and segment.startswith("#")):
            return zero_based + 1, segment
    return None


def _check_name_space_hash(
    rel: str, file_path: Path, *, composite: bool, violations: list[Violation]
) -> None:
    """Reject a plain `` #`` inside a name-like scalar (#2280, #2324, #2342,
    #2345).

    A space-hash starts a YAML comment in a plain scalar, so the parsed name
    has silently lost its tail before any rule reads it; the raw line at the
    scalar's start mark still holds the full intended name. Candidates are
    the step/job ``name:`` keys, the workflow top-level
    ``name:``/``run-name:`` keys, the composite top-level
    ``name:``/``description:`` keys, the composite
    ``inputs.<id>.description``/``outputs.<id>.description`` keys (#2342),
    and the workflow-trigger input ``description:`` keys under
    ``on.workflow_dispatch``/``on.workflow_call`` (#2345).
    Files whose parse already failed are reported by yaml-error/duplicate-key,
    so compose failures return silently.
    """
    try:
        text = file_path.read_text(encoding="utf-8")
        root = yaml.compose(text, Loader=yaml.SafeLoader)
    except yaml.YAMLError:
        return
    if root is None:
        return
    lines = text.splitlines()
    for location, node in _name_candidates(root, composite=composite):
        hit = _scan_name_scalar(node, lines)
        if hit is not None:
            line, raw = hit
            violations.append(
                Violation(
                    rel,
                    "name-space-hash",
                    f"{location}: ' #' truncates name {node.value!r} (raw: {raw!r})",
                    line=line,
                )
            )


def lint_workflow(repo_root: Path, file_path: Path) -> list[Violation]:
    rel = file_path.relative_to(repo_root).as_posix()
    violations: list[Violation] = []
    doc = _load_yaml_mapping(file_path, rel, violations)
    if doc is None:
        return violations
    _check_name_space_hash(rel, file_path, composite=False, violations=violations)

    for key in doc:
        is_valid_bool_on = type(key) is bool and key is True
        if not is_valid_bool_on and (not isinstance(key, str) or key not in WORKFLOW_TOP_LEVEL_KEYS):
            violations.append(
                Violation(rel, "unknown-top-level-key", f"unknown workflow key {key!r}")
            )

    _check_on_trigger(doc, rel, violations)

    jobs = doc.get("jobs")
    if jobs is None:
        violations.append(Violation(rel, "missing-jobs", "workflow is missing top-level 'jobs:'"))
        return violations
    if not isinstance(jobs, dict) or not jobs:
        violations.append(
            Violation(rel, "invalid-jobs", "'jobs:' must be a non-empty mapping")
        )
        return violations

    for job_id, job in jobs.items():
        owner = f"jobs.{job_id}"
        if not isinstance(job, dict):
            violations.append(
                Violation(
                    rel,
                    "job-not-mapping",
                    f"{owner}: job must be a mapping, got {type(job).__name__}",
                )
            )
            continue
        for key in job:
            if not isinstance(key, str) or key not in JOB_KEYS:
                violations.append(
                    Violation(rel, "unknown-job-key", f"{owner}: unknown job key {key!r}")
                )
        if "uses" in job:
            if not _is_non_empty_str(job["uses"]):
                violations.append(
                    Violation(rel, "invalid-job-uses", f"{owner}: 'uses' must be a non-empty string")
                )
            else:
                _check_local_uses(repo_root, rel, owner, job["uses"], violations)
            if "steps" in job or "runs-on" in job:
                violations.append(
                    Violation(
                        rel,
                        "job-uses-and-steps",
                        f"{owner}: reusable workflow call ('uses:') must not also specify 'runs-on' or 'steps'",
                    )
                )
            continue
        if "runs-on" not in job:
            violations.append(
                Violation(rel, "missing-runs-on", f"{owner}: job is missing 'runs-on'")
            )
        if "steps" not in job:
            violations.append(
                Violation(rel, "missing-steps", f"{owner}: job is missing 'steps'")
            )
        else:
            _check_steps(repo_root, rel, owner, job["steps"], composite=False, violations=violations)

    return violations


def lint_action(repo_root: Path, file_path: Path) -> list[Violation]:
    rel = file_path.relative_to(repo_root).as_posix()
    violations: list[Violation] = []
    doc = _load_yaml_mapping(file_path, rel, violations)
    if doc is None:
        return violations
    _check_name_space_hash(rel, file_path, composite=True, violations=violations)

    for key in doc:
        if not isinstance(key, str) or key not in ACTION_TOP_LEVEL_KEYS:
            violations.append(
                Violation(rel, "unknown-action-top-level-key", f"unknown action key {key!r}")
            )

    runs = doc.get("runs")
    if not isinstance(runs, dict):
        violations.append(
            Violation(rel, "invalid-action-runs", "action is missing a 'runs:' mapping")
        )
        return violations

    if runs.get("using") == "composite":
        if "steps" not in runs:
            violations.append(
                Violation(rel, "missing-steps", "composite action 'runs:' is missing 'steps'")
            )
        else:
            _check_steps(
                repo_root, rel, "runs", runs["steps"], composite=True, violations=violations
            )

    return violations


def lint_repo(repo_root: Path) -> tuple[int, int, list[Violation]]:
    workflows = sorted(
        list((repo_root / ".github" / "workflows").glob("*.yml"))
        + list((repo_root / ".github" / "workflows").glob("*.yaml"))
    )
    actions = sorted(
        list((repo_root / ".github" / "actions").glob("*/action.yml"))
        + list((repo_root / ".github" / "actions").glob("*/action.yaml"))
    )
    violations: list[Violation] = []
    if not workflows:
        violations.append(
            Violation(".github/workflows", "no-workflows", "no workflow files found to lint")
        )
    for wf in workflows:
        violations.extend(lint_workflow(repo_root, wf))
    for act in actions:
        violations.extend(lint_action(repo_root, act))
    return len(workflows), len(actions), violations


def _self_test() -> int:
    base_tmp = "/var/tmp" if os.path.isdir("/var/tmp") and os.access("/var/tmp", os.W_OK) else None
    failures: list[str] = []
    suites = 0  # every fixture suite enters through run_case; ALL PASS counts these invocations (#2340)

    def run_case(
        name: str,
        files: dict[str, str],
        expected_codes: list[tuple[str, str]],
    ) -> None:
        nonlocal suites
        suites += 1
        with tempfile.TemporaryDirectory(prefix="check-workflows-test-", dir=base_tmp) as tmp:
            root = Path(tmp)
            (root / ".github" / "workflows").mkdir(parents=True, exist_ok=True)
            (root / ".github" / "actions").mkdir(parents=True, exist_ok=True)
            for rel, content in files.items():
                path = root / rel
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content, encoding="utf-8")
            _, _, got = lint_repo(root)
            got_counts = Counter((v.path, v.code) for v in got)
            exp_counts = Counter(expected_codes)
            if got_counts != exp_counts:
                failures.append(
                    f"{name}: expected {sorted(exp_counts.items())}, got {sorted(got_counts.items())} "
                    f"(details: {[v.format() for v in got]})"
                )

    valid_action = """\
name: Setup
description: Local composite action
runs:
  using: composite
  steps:
    - name: Greet
      shell: bash
      run: echo hi
    - uses: actions/checkout@v7
"""
    valid_wf = """\
name: CI
on:
  push:
    branches: ["main"]
  schedule:
    - cron: "0 4 * * 3"
  workflow_dispatch:
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: ./.github/actions/setup
      - name: Test
        run: echo ok
"""
    # 1. Valid workflow + valid composite action.
    run_case(
        "1-valid-workflow-and-action",
        {
            ".github/actions/setup/action.yml": valid_action,
            ".github/workflows/ci.yml": valid_wf,
        },
        [],
    )

    # 2. Exact #1682 dangling-step defect: name-only step with neither uses nor run.
    run_case(
        "2-dangling-step-neither-uses-nor-run",
        {
            ".github/workflows/broken.yml": """\
name: Broken
on: workflow_dispatch
jobs:
  it:
    runs-on: ubuntu-latest
    steps:
      - name: Leftover comment-only step
        # uses was accidentally stripped
      - run: echo still here
""",
        },
        [(".github/workflows/broken.yml", "step-missing-uses-or-run")],
    )

    # 3. Step carrying both uses and run.
    run_case(
        "3-step-both-uses-and-run",
        {
            ".github/workflows/both.yml": """\
name: Both
on: [push, pull_request]
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        run: echo nope
""",
        },
        [(".github/workflows/both.yml", "step-both-uses-and-run")],
    )

    # 4. Composite action run step missing shell + dangling composite step.
    run_case(
        "4-composite-missing-shell-and-dangling-step",
        {
            ".github/workflows/ok.yml": """\
name: Ok
on: push
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - uses: ./.github/actions/bad
""",
            ".github/actions/bad/action.yml": """\
name: Bad
description: Missing shell
runs:
  using: composite
  steps:
    - name: Run without shell
      run: echo oops
    - name: Dangling step
""",
        },
        [
            (".github/actions/bad/action.yml", "composite-run-missing-shell"),
            (".github/actions/bad/action.yml", "step-missing-uses-or-run"),
        ],
    )

    # 5. Unknown top-level workflow key and unknown job-level key.
    run_case(
        "5-unknown-top-level-and-job-keys",
        {
            ".github/workflows/keys.yml": """\
name: Keys
on: push
bogus-top: true
jobs:
  j:
    runs-on: ubuntu-latest
    bogus-job: 42
    steps:
      - run: echo hi
""",
        },
        [
            (".github/workflows/keys.yml", "unknown-top-level-key"),
            (".github/workflows/keys.yml", "unknown-job-key"),
        ],
    )

    # 6. Invalid `on:` forms: unknown event, non-mapping/list scalar, missing `on:`.
    run_case(
        "6-invalid-on-triggers",
        {
            ".github/workflows/unknown-event.yml": """\
name: BadEvent
on:
  not_a_real_event:
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
            ".github/workflows/scalar-on.yml": """\
name: ScalarOn
on: 123
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
            ".github/workflows/missing-on.yml": """\
name: MissingOn
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
        },
        [
            (".github/workflows/unknown-event.yml", "unknown-on-event"),
            (".github/workflows/scalar-on.yml", "invalid-on"),
            (".github/workflows/missing-on.yml", "missing-on"),
        ],
    )

    # 7. Missing local `uses: ./…` path, directory without action manifest, and missing reusable workflow.
    run_case(
        "7-missing-local-uses",
        {
            ".github/actions/empty/README.txt": "not an action",
            ".github/workflows/uses.yml": """\
name: LocalUses
on: push
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - uses: ./.github/actions/does-not-exist
      - uses: ./.github/actions/empty
  reusable:
    uses: ./.github/workflows/missing-reusable.yml
""",
        },
        [
            (".github/workflows/uses.yml", "missing-local-uses"),
            (".github/workflows/uses.yml", "missing-local-uses"),
            (".github/workflows/uses.yml", "missing-local-uses"),
        ],
    )

    # 8. Quoted "on":, list on:, single-string on:, and reusable local workflow that exists.
    run_case(
        "8-quoted-on-and-valid-reusable",
        {
            ".github/workflows/called.yml": """\
name: Called
"on":
  workflow_call:
jobs:
  inner:
    runs-on: ubuntu-latest
    steps:
      - run: echo ok
""",
            ".github/workflows/caller.yml": """\
name: Caller
on: [push, workflow_dispatch]
jobs:
  call:
    uses: ./.github/workflows/called.yml
""",
        },
        [],
    )

    # 9. Malformed YAML and duplicate keys.
    run_case(
        "9-yaml-error-and-duplicate-key",
        {
            ".github/workflows/syntax.yml": "name: [unterminated\n",
            ".github/workflows/dup.yml": """\
name: Dup
on: push
jobs:
  j:
    runs-on: ubuntu-latest
    runs-on: ubuntu-24.04
    steps:
      - run: echo hi
""",
        },
        [
            (".github/workflows/syntax.yml", "yaml-error"),
            (".github/workflows/dup.yml", "duplicate-key"),
        ],
    )

    # 10. A plain ` #` inside a step or job name: YAML starts a comment there,
    # so the parsed name has silently lost its tail (#2245 defect class, #2280).
    # Quoted, block, glued, trailing-comment and empty-value forms stay legal.
    run_case(
        "10-name-space-hash",
        {
            ".github/workflows/space-hash-wf.yml": """\
name: SpaceHash
on: push
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - name: Install python3-numpy + python3-pil (probe + #1671 retry)
        run: echo hi
      - name: ${{ format('v{0} #1', matrix.os) }}
        run: echo hi
""",
            ".github/workflows/space-hash-job.yml": """\
name: SpaceHashJob
on: push
jobs:
  j:
    name: Build (probe + #1671 retry)
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
            ".github/actions/space-hash-bad/action.yml": """\
name: Bad
description: Composite step name carries a space-hash
runs:
  using: composite
  steps:
    - name: Install python3-numpy + python3-pil (probe + #1671 retry)
      shell: bash
      run: echo hi
""",
            ".github/workflows/space-hash-negatives.yml": """\
name: Negatives
on: push
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - name: "Install (probe + #1671 retry)"
        run: echo hi
      - name: "#foo"
        run: echo hi
      - name: "Deploy ${{ format('v{0} #1', github.ref) }}"
        run: echo hi
      - name: a#b
        run: echo hi
      - name: |
          literal #1 keeps its hash
        run: echo hi
      - name: "Build" # trailing comment after a complete quoted value
        run: echo hi
      - name: #hashtag
        run: echo hi
""",
        },
        [
            (".github/workflows/space-hash-wf.yml", "name-space-hash"),
            (".github/workflows/space-hash-wf.yml", "name-space-hash"),
            (".github/workflows/space-hash-job.yml", "name-space-hash"),
            (".github/actions/space-hash-bad/action.yml", "name-space-hash"),
        ],
    )

    # 11. missing-jobs, invalid-jobs, job-not-mapping: jobs-structure shapes (#2323).
    run_case(
        "11-jobs-structure",
        {
            ".github/workflows/no-jobs.yml": """\
name: NoJobs
on: push
""",
            ".github/workflows/empty-jobs.yml": """\
name: EmptyJobs
on: push
jobs: []
""",
            ".github/workflows/job-not-mapping.yml": """\
name: JobNotMapping
on: push
jobs:
  j: just a string
""",
        },
        [
            (".github/workflows/no-jobs.yml", "missing-jobs"),
            (".github/workflows/empty-jobs.yml", "invalid-jobs"),
            (".github/workflows/job-not-mapping.yml", "job-not-mapping"),
        ],
    )

    # 12. invalid-job-uses, job-uses-and-steps, missing-runs-on, missing-steps (#2323).
    run_case(
        "12-job-uses-vs-steps",
        {
            ".github/workflows/empty-uses.yml": """\
on: push
jobs:
  j:
    uses: ""
""",
            ".github/workflows/uses-with-runs-on.yml": """\
on: push
jobs:
  j:
    uses: org/repo/.github/workflows/reusable.yml@v1
    runs-on: ubuntu-latest
""",
            ".github/workflows/idle-job.yml": """\
on: push
jobs:
  j: {}
""",
        },
        [
            (".github/workflows/empty-uses.yml", "invalid-job-uses"),
            (".github/workflows/uses-with-runs-on.yml", "job-uses-and-steps"),
            (".github/workflows/idle-job.yml", "missing-runs-on"),
            (".github/workflows/idle-job.yml", "missing-steps"),
        ],
    )

    # 13. invalid-steps, step-not-mapping, unknown-composite-step-key (composite branch) (#2323).
    run_case(
        "13-steps-shape",
        {
            ".github/workflows/empty-steps.yml": """\
on: push
jobs:
  j:
    runs-on: ubuntu-latest
    steps: []
""",
            ".github/workflows/step-not-mapping.yml": """\
on: push
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - echo hi
""",
            ".github/actions/unknown-composite-key/action.yml": """\
name: UnknownCompositeKey
description: Composite step carries an unknown key
runs:
  using: composite
  steps:
    - run: echo hi
      shell: bash
      bogus: 1
""",
        },
        [
            (".github/workflows/empty-steps.yml", "invalid-steps"),
            (".github/workflows/step-not-mapping.yml", "step-not-mapping"),
            (".github/actions/unknown-composite-key/action.yml", "unknown-composite-step-key"),
        ],
    )

    # 14. duplicate-on, invalid-schedule, root-not-mapping: trigger/root shapes (#2323).
    run_case(
        "14-trigger-and-root-shapes",
        {
            ".github/workflows/duplicate-on.yml": """\
name: DuplicateOn
on: push
"on": workflow_dispatch
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
            ".github/workflows/bad-schedule.yml": """\
name: BadSchedule
on:
  schedule:
    - remains: "*/5 * * * *"
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
            ".github/workflows/root-list.yml": """\
- just
- a list
""",
        },
        [
            (".github/workflows/duplicate-on.yml", "duplicate-on"),
            (".github/workflows/bad-schedule.yml", "invalid-schedule"),
            (".github/workflows/root-list.yml", "root-not-mapping"),
        ],
    )

    # 15. invalid-action-runs, unknown-action-top-level-key, repo-wide no-workflows (#2323).
    run_case(
        "15-action-structure-and-no-workflows",
        {
            ".github/actions/missing-runs/action.yml": """\
name: MissingRuns
description: Action manifest without a runs key
""",
            ".github/actions/unknown-top-key/action.yml": """\
name: UnknownTopKey
description: Valid composite with an unknown top-level key
runs:
  using: composite
  steps:
    - name: Greet
      shell: bash
      run: echo hi
bogus: true
""",
        },
        [
            (".github/actions/missing-runs/action.yml", "invalid-action-runs"),
            (".github/actions/unknown-top-key/action.yml", "unknown-action-top-level-key"),
            (".github/workflows", "no-workflows"),
        ],
    )

    # 16. Top-level name-like keys — workflow ``name:``/``run-name:`` and
    # composite-action ``name:``/``description:`` — enter the same walk and
    # share the code (#2324). Suite 10 pins the scan's skip-list at step
    # level; this suite pins the WALK: both new workflow keys flag, the
    # action description flags while its quoted name stays legal, and the
    # block-scalar and empty-value skips carry to the top level.
    run_case(
        "16-top-level-name-like-space-hash",
        {
            ".github/workflows/top-name-space-hash.yml": """\
name: Continuous Integration (probe + #1671 retry)
run-name: Deploy (probe + #1671 retry)
on: push
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
            ".github/actions/top-name-space-hash-bad/action.yml": """\
name: 'Setup (probe + #1671)'
description: Installs toolchains (probe + #1671 retry)
runs:
  using: composite
  steps:
    - name: Clean
      shell: bash
      run: echo hi
""",
            ".github/actions/top-neg-desc-block/action.yml": """\
name: Setup
description: >-
  Installs toolchains for the Rust builds (probe + #1671 retry).
  See #1671 and #2227 for the pinned versions.
runs:
  using: composite
  steps:
    - name: Clean
      shell: bash
      run: echo hi
""",
            ".github/workflows/top-neg-empty-name.yml": """\
name: #hashtag
on: push
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
        },
        [
            (".github/workflows/top-name-space-hash.yml", "name-space-hash"),
            (".github/workflows/top-name-space-hash.yml", "name-space-hash"),
            (".github/actions/top-name-space-hash-bad/action.yml", "name-space-hash"),
        ],
    )

    # 17. Composite-action input/output descriptions enter the same walk and
    # share the code (#2342). Suites 10 and 16 pin the scan's skip-list at
    # step and top level; this suite pins the WALK's descent into an
    # action's ``inputs:``/``outputs:`` mappings: plain nested descriptions
    # flag on both sides, while the quoted, block, empty-value and
    # non-candidate-key (``default:``/``value:``) shapes stay legal.
    run_case(
        "17-action-io-description-space-hash",
        {
            # A clean workflow keeps the repo-wide no-workflows violation out
            # of this fixture repo (it is not itself under test here).
            ".github/workflows/io-desc-space-hash-clean.yml": """\
name: Io Desc Space Hash Fixture
on: push
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
            ".github/actions/io-desc-space-hash-bad/action.yml": """\
name: 'Io Desc Space Hash Bad'
description: Exercises the nested input/output description candidates
inputs:
  probe:
    description: Optional probe command (see #1671 for the contract)
    required: false
    default: ''
outputs:
  channel:
    description: The resolved channel (probe + #1671 retry)
    value: ${{ steps.pinned.outputs.channel }}
runs:
  using: composite
  steps:
    - id: pinned
      shell: bash
      run: echo hi
""",
            ".github/actions/io-desc-neg-quoted-empty/action.yml": """\
name: Io Desc Neg Quoted Empty
description: Quoted and empty nested descriptions stay legal
inputs:
  components:
    description: 'Components to install (e.g. "rustfmt, clippy") (probe + #1671)'
    required: false
  probe:
    description: #hashtag
    required: false
runs:
  using: composite
  steps:
    - shell: bash
      run: echo hi
""",
            ".github/actions/io-desc-neg-block/action.yml": """\
name: Io Desc Neg Block
description: >-
  Block descriptions keep their hashes literal (probe + #1671).
inputs:
  probe:
    description: >-
      Optional probe command (see #1671 for the contract).
      See #2227 for the pinned versions.
    required: false
runs:
  using: composite
  steps:
    - shell: bash
      run: echo hi
""",
            ".github/actions/io-desc-default-not-scanned/action.yml": """\
name: Io Desc Default Not Scanned
description: Non-candidate keys never enter the walk
inputs:
  probe:
    description: Clean plain input description without a hash marker
    required: false
    default: echo hi # a trailing comment on a non-candidate key
outputs:
  channel:
    description: Clean plain output description without a hash marker
    value: echo hi # a trailing comment on a non-candidate key
runs:
  using: composite
  steps:
    - shell: bash
      run: echo hi
""",
        },
        [
            (".github/actions/io-desc-space-hash-bad/action.yml", "name-space-hash"),
            (".github/actions/io-desc-space-hash-bad/action.yml", "name-space-hash"),
        ],
    )

    # 18. Workflow-trigger input descriptions enter the same walk and share
    # the code (#2345). Suites 10, 16 and 17 pin the scan's skip-list at
    # step, top level and composite-nested level; this suite pins the
    # WORKFLOW branch's descent into the trigger subtree
    # (``on.workflow_dispatch``/``on.workflow_call`` ``inputs:``): plain
    # nested descriptions flag on both events, while the quoted, block,
    # empty-value and non-candidate-key (``required:``/``default:``/
    # ``type:``/``options:``) shapes stay legal, and composite-action
    # descriptions stay the composite descent's candidates only (#2342).
    run_case(
        "18-trigger-input-description-space-hash",
        {
            ".github/workflows/trigger-desc-space-hash.yml": """\
name: Trigger Desc Space Hash Fixture
on:
  workflow_dispatch:
    inputs:
      probe:
        description: Optional probe command (see #1671 for the contract)
        required: false
        default: probe
  workflow_call:
    inputs:
      scope:
        description: Sweep scope (probe + #1671 retry)
        required: false
        default: full
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
            ".github/workflows/trigger-desc-neg-quoted-empty.yml": """\
name: Trigger Desc Neg Quoted Empty
on:
  workflow_dispatch:
    inputs:
      components:
        description: "Packages to install (probe + #1671)"
        required: false
  workflow_call:
    inputs:
      hashtag:
        description: #hashtag
        required: false
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
            ".github/workflows/trigger-desc-neg-block-noncandidate.yml": """\
name: Trigger Desc Neg Block Noncandidate
on:
  workflow_dispatch:
    inputs:
      probe:
        description: >-
          Optional probe command (see #1671 for the contract).
          See #2227 for the pinned versions.
        required: true
        type: choice
        options:
          - probe
          - full
  workflow_call:
    inputs:
      scope:
        description: Clean plain call description without a hash marker
        required: false
        default: sweep everything # a trailing comment on a non-candidate key
jobs:
  j:
    runs-on: ubuntu-latest
    steps:
      - run: echo hi
""",
            ".github/actions/trigger-desc-neg-composite/action.yml": """\
name: Trigger Desc Neg Composite
description: Composite descriptions stay the composite descent's candidates
inputs:
  probe:
    description: Clean plain input description without a hash marker
    required: false
    default: ''
runs:
  using: composite
  steps:
    - shell: bash
      run: echo hi
""",
        },
        [
            (".github/workflows/trigger-desc-space-hash.yml", "name-space-hash"),
            (".github/workflows/trigger-desc-space-hash.yml", "name-space-hash"),
        ],
    )

    if failures:
        for failure in failures:
            print(f"check-workflows self-test FAIL: {failure}", file=sys.stderr)
        return 1
    print(f"check-workflows self-test: ALL PASS ({suites} fixture suites)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        return _self_test()
    wf_count, act_count, violations = lint_repo(REPO_ROOT)
    if violations:
        print(
            f"workflow lint: {len(violations)} violation(s) across "
            f"{wf_count} workflow(s) and {act_count} composite action(s):",
            file=sys.stderr,
        )
        for v in violations:
            print(f"  {v.format()}", file=sys.stderr)
        return 1
    print(
        f"workflow lint: clean ({wf_count} workflow(s), {act_count} composite action(s))"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
