"""The agent-facing read skill's contract (stage-1 chunk-9 plan D9).

The skill is the read-only surface's documentation: frontmatter with
``name`` and ``description``, and a body that lists exactly the thirteen
read verbs — the exact-set assertion is the write-verb exclusion,
stated positively (a drifted verb fails in both directions). The
not-ignored check is the acceptance's own command against the real
checkout's ignore rules — the one sanctioned real-git use outside
throwaway repos.
"""

import re
import subprocess
from pathlib import Path

import yaml

_REPO_ROOT = Path(__file__).resolve().parents[2]
_SKILL = _REPO_ROOT / ".agents" / "skills" / "harness-read" / "SKILL.md"

#: The thirteen read verbs (D9): every actor-agent row of design §5's
#: verb table — no write verb appears anywhere in the file.
READ_VERBS: frozenset[tuple[str, str]] = frozenset(
    {
        ("version", ""),
        ("status", ""),
        ("milestone", "progress"),
        ("issue", "search"),
        ("issue", "show"),
        ("issue", "rank"),
        ("issue", "due"),
        ("wt", "status"),
        ("cache", "status"),
        ("gates", "status"),
        ("pr", "status"),
        ("log", "show"),
        ("log", "tail"),
    }
)

_SPAN = re.compile(r"`([^`]+)`")


def _verb_pairs(body: str) -> set[tuple[str, str]]:
    """Every ``harness …`` backticked span of the body, normalised to
    (noun, verb) pairs: the schema span (``harness/…``) and the
    ``--json`` spelling carry no verb; flags and placeholders are
    dropped."""
    pairs: set[tuple[str, str]] = set()
    for span in _SPAN.findall(body):
        if not span.startswith("harness ") or "/" in span:
            continue
        tokens = [
            token
            for token in span.split()[1:]
            if not token.startswith("-") and not token.startswith("<")
        ]
        if len(tokens) >= 2:
            pairs.add((tokens[0], tokens[1]))
        elif len(tokens) == 1:
            pairs.add((tokens[0], ""))
    return pairs


def test_skill_frontmatter() -> None:
    text = _SKILL.read_text(encoding="utf-8")
    assert text.startswith("---")
    closing = text.index("\n---", 3)
    frontmatter = yaml.safe_load(text[4:closing])
    assert isinstance(frontmatter, dict)
    assert frontmatter["name"] == "harness-read"
    description = frontmatter["description"]
    assert isinstance(description, str) and description != ""


def test_skill_lists_read_verbs_only() -> None:
    text = _SKILL.read_text(encoding="utf-8")
    body = text.split("\n---", 1)[1]
    assert _verb_pairs(body) == set(READ_VERBS)


def test_skill_is_not_gitignored() -> None:
    # The acceptance's exact command, anchored with -C for
    # cwd-independence; real read-only git against the actual checkout
    # (the acceptance names the real checkout's ignore rules).
    result = subprocess.run(
        [
            "git",
            "-C",
            str(_REPO_ROOT),
            "check-ignore",
            "--",
            ".agents/skills/harness-read/SKILL.md",
        ],
        capture_output=True,
        check=False,
    )
    assert result.returncode == 1
