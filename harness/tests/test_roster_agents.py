"""The committed roster files and the config table (stage-1 plan §10,
§13 phase I; design fact 23, ruling Q4).

The files are data: the tests pin presence, the frontmatter parse, the
Q4 models and the non-gitignored status — never the body prose beyond
the digest pointer's presence.
"""

import subprocess
from pathlib import Path

import yaml

from harness.config import ROSTER

_ROSTER_DIR = Path(__file__).resolve().parents[2] / ".opencode" / "agents"

_Q4_MODELS: dict[str, str] = {
    "planner": "zai-coding-plan/glm-5.4",
    "reviewer": "zai-coding-plan/glm-5.4",
    "implementer": "zai-coding-plan/glm-5.3-flash",
    "fixer": "zai-coding-plan/glm-5.3-flash",
}


def _frontmatter_of(path: Path) -> dict[str, object]:
    text = path.read_text(encoding="utf-8")
    assert text.startswith("---\n"), f"{path.name} carries no frontmatter"
    body = text.split("---\n", 2)[1]
    document = yaml.safe_load(body)
    assert isinstance(document, dict)
    return document


def test_roster_files_present_and_parse() -> None:
    for kind in ("planner", "implementer", "reviewer", "fixer"):
        path = _ROSTER_DIR / f"harness-{kind}.md"
        assert path.is_file(), f"{path} is missing"
        frontmatter = _frontmatter_of(path)
        for key in ("name", "description", "mode", "model", "permissions"):
            assert key in frontmatter, f"{path.name} misses {key}"
        assert frontmatter["mode"] == "primary"
        assert frontmatter["name"] == f"harness-{kind}"
        # The body points at the stage digest (the fact-23 idiom).
        body = path.read_text(encoding="utf-8").split("---\n", 2)[2]
        assert "stage-digests" in body


def test_roster_files_name_q4_models() -> None:
    for kind, model in _Q4_MODELS.items():
        path = _ROSTER_DIR / f"harness-{kind}.md"
        frontmatter = _frontmatter_of(path)
        assert frontmatter["model"] == model


def test_roster_files_are_not_gitignored() -> None:
    for kind in ("planner", "implementer", "reviewer", "fixer"):
        path = _ROSTER_DIR / f"harness-{kind}.md"
        result = subprocess.run(
            ["git", "check-ignore", str(path)],
            capture_output=True,
            cwd=_ROSTER_DIR.parents[1],
        )
        # git check-ignore exits 1 when the path is NOT ignored
        # (dispatch §9 acceptance).
        assert result.returncode == 1, f"{path.name} is gitignored"


def test_roster_table_maps_kinds() -> None:
    assert set(ROSTER) == {"planner", "implementer", "reviewer", "fixer"}
    for kind, entry in ROSTER.items():
        assert entry.agent_id == f"harness-{kind}"
        assert entry.model == _Q4_MODELS[kind]
        assert entry.variant == "high"


def _permissions_of(kind: str) -> list[object]:
    frontmatter = _frontmatter_of(_ROSTER_DIR / f"harness-{kind}.md")
    permissions = frontmatter["permissions"]
    assert isinstance(permissions, list)
    return permissions


def _rule_of(rule: object) -> tuple[str, str, str]:
    assert isinstance(rule, dict)
    action = rule["action"]
    resource = rule["resource"]
    effect = rule["effect"]
    assert isinstance(action, str) and isinstance(resource, str) and isinstance(effect, str)
    return action, resource, effect


def test_no_legacy_permission_map_remains() -> None:
    # The chunk-11 cutover (stage-1 plan D5): the legacy map form
    # (`edit: allow` / `bash: allow`) is replaced by the V2 list form —
    # the deny rules need the ordered list.
    for kind in ("planner", "implementer", "reviewer", "fixer"):
        frontmatter = _frontmatter_of(_ROSTER_DIR / f"harness-{kind}.md")
        assert isinstance(frontmatter["permissions"], list), f"{kind}: legacy map form"


def test_roster_permissions_carry_the_deny_rules() -> None:
    # Ruling Q5 (stage-1 plan D5): the roster agents deny `gh *`,
    # `cargo *` and `git push *` on the shell action. Last match wins,
    # so the broad allow-`*` rules must precede every deny rule —
    # asserted as index facts, not prose.
    for kind in ("planner", "implementer", "reviewer", "fixer"):
        rules = [_rule_of(rule) for rule in _permissions_of(kind)]
        assert ("edit", "*", "allow") in rules, f"{kind}: no edit allow"
        assert ("shell", "*", "allow") in rules, f"{kind}: no shell allow"
        for pattern in ("gh *", "cargo *", "git push *"):
            assert ("shell", pattern, "deny") in rules, f"{kind}: no deny for {pattern}"
        allow_star_index = rules.index(("shell", "*", "allow"))
        for pattern in ("gh *", "cargo *", "git push *"):
            deny_index = rules.index(("shell", pattern, "deny"))
            assert allow_star_index < deny_index, f"{kind}: {pattern} deny precedes the allow"
