"""The workspace PreToolUse hook config (stage-1 plan D4, Phase B).

The committed ``.zcode/config.json`` is data: the tests pin the shape
the design names (``hooks.enabled`` true, a ``PreToolUse`` entry whose
matcher is exactly ``Bash``, one ``process`` hook calling the enforce
verb) and run the REAL dry run the acceptance asks for — the config's
own ``[command, *args]`` over the fixture payloads. The file sits past
the ``.gitignore`` ``.zcode/`` rule by force-add (design fact 26), and
the test pins that too.
"""

import json
import subprocess
from pathlib import Path
from typing import Any

from fixtures.hook_payloads import payload_bytes, pretooluse_bash, pretooluse_other

_REPO_ROOT = Path(__file__).resolve().parents[2]
_CONFIG_PATH = _REPO_ROOT / ".zcode" / "config.json"
_EXPECTED_ARGS = ["run", "--directory", "harness", "harness", "enforce", "check"]


def _config() -> dict[str, Any]:
    document: object = json.loads(_CONFIG_PATH.read_text(encoding="utf-8"))
    assert isinstance(document, dict)
    return document


def _hook_entry() -> dict[str, Any]:
    hooks = _config()["hooks"]
    entries = hooks["events"]["PreToolUse"]
    assert isinstance(entries, list) and len(entries) == 1
    entry = entries[0]
    assert isinstance(entry, dict)
    return entry


def test_workspace_hook_config_parses() -> None:
    assert _CONFIG_PATH.is_file(), f"{_CONFIG_PATH} is missing"
    hooks = _config()["hooks"]
    assert hooks["enabled"] is True


def test_matcher_is_exactly_bash_and_process_hook_calls_enforce() -> None:
    entry = _hook_entry()
    assert entry["matcher"] == "Bash"
    process_hooks = entry["hooks"]
    assert len(process_hooks) == 1
    hook = process_hooks[0]
    assert hook["type"] == "process"
    assert hook["command"] == "uv"
    assert hook["args"] == _EXPECTED_ARGS
    assert isinstance(hook["timeoutMs"], int)


def test_hook_config_is_force_added_past_the_ignore_rule() -> None:
    # --no-index because the file IS tracked (the force-add's whole
    # point): plain check-ignore never reports a tracked path, while
    # --no-index shows the ignore rule it was force-added past
    # (.gitignore's .zcode/ rule, design fact 26).
    result = subprocess.run(
        ["git", "check-ignore", "-v", "--no-index", ".zcode/config.json"],
        capture_output=True,
        cwd=_REPO_ROOT,
    )
    assert result.returncode == 0
    assert b".gitignore" in result.stdout
    assert b".zcode/" in result.stdout


def test_hook_dry_run_denies_gh_and_allows_harness() -> None:
    # The acceptance's real dry run: exactly the config's own
    # [command, *args], cwd = the repo root, stdin = the payload. No
    # network, no sleep; uv resolves the pinned venv.
    hook = _hook_entry()["hooks"][0]
    argv = [str(hook["command"]), *[str(arg) for arg in hook["args"]]]
    denied = subprocess.run(
        argv,
        input=payload_bytes(pretooluse_bash("gh issue list")),
        capture_output=True,
        cwd=_REPO_ROOT,
    )
    assert denied.returncode == 2
    allowed = subprocess.run(
        argv,
        input=payload_bytes(pretooluse_bash("harness issue rank")),
        capture_output=True,
        cwd=_REPO_ROOT,
    )
    assert allowed.returncode == 0


def test_hook_dry_run_allows_non_bash_tool() -> None:
    hook = _hook_entry()["hooks"][0]
    argv = [str(hook["command"]), *[str(arg) for arg in hook["args"]]]
    allowed = subprocess.run(
        argv,
        input=payload_bytes(pretooluse_other(tool="Read")),
        capture_output=True,
        cwd=_REPO_ROOT,
    )
    assert allowed.returncode == 0
