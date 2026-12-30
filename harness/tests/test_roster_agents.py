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
