"""The committed roster files and the config table (stage-1 plan §10,
§13 phase I; design fact 23, ruling Q4; the classic permission map:
#2477).

The files are data: the tests pin presence, the frontmatter parse, the
Q4 models, the non-gitignored status and the classic `permission:` map
— the only form opencode reads (1.18.32 ignores the V2 `permissions:`
list in agent frontmatter, #2477) — including its never-`ask` contract:
a headless ask is auto-rejected and ends the session (#2488). Never the
body prose beyond the
digest pointer's presence; the frontmatter descriptions are prose too
and stay unpinned — the #2481 corrections (no retired pre-Option-A
duty claims) are reviewed content, and a substring pin would fail on
any correct future rewording.
"""

import subprocess
from pathlib import Path

import yaml

from harness.config import ROSTER, roster_for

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
        for key in ("name", "description", "mode", "model"):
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


def test_roster_for_without_an_override_is_the_committed_entry() -> None:
    # No table, an empty table, a table naming only other kinds: the
    # ruling's entry itself, for every kind.
    for kind, entry in ROSTER.items():
        assert roster_for(kind) == entry
        assert roster_for(kind, None) == entry
        others = {other: "low" for other in ROSTER if other != kind}
        assert roster_for(kind, others) == entry


def test_roster_for_replaces_only_the_variant() -> None:
    # The local override (#2518) moves the reasoning variant and nothing
    # else: the agent file and the model stay the ruling's, and the
    # committed table is not mutated.
    lowered = roster_for("implementer", {"implementer": "medium"})
    assert lowered.variant == "medium"
    assert lowered.agent_id == ROSTER["implementer"].agent_id
    assert lowered.model == ROSTER["implementer"].model
    assert ROSTER["implementer"].variant == "high"


def test_roster_permission_is_the_classic_map_opencode_reads() -> None:
    # opencode 1.18.32 ignores the V2 `permissions:` list in agent
    # frontmatter (#2477): a roster carrying it resolves to the
    # built-in permission set with no `bash` entries at all. The files
    # therefore carry the classic `permission:` map — the form the
    # runner reads. Key order is the contract, not prose: the broad
    # allow must come first so the three denies shadow it (last match
    # wins).
    for kind in ("planner", "implementer", "reviewer", "fixer"):
        frontmatter = _frontmatter_of(_ROSTER_DIR / f"harness-{kind}.md")
        assert "permission" in frontmatter, f"{kind}: no classic permission map"
        assert "permissions" not in frontmatter, f"{kind}: the ignored V2 list remains"
        permission = frontmatter["permission"]
        assert isinstance(permission, dict), f"{kind}: permission is not a map"
        assert permission["edit"] == "allow", f"{kind}: edit is not allowed"
        bash = permission["bash"]
        assert isinstance(bash, dict), f"{kind}: permission.bash is not a map"
        assert list(bash) == ["*", "gh *", "cargo *", "git push *"], (
            f"{kind}: bash key order is {list(bash)}"
        )
        assert [bash[key] for key in ("*", "gh *", "cargo *", "git push *")] == [
            "allow",
            "deny",
            "deny",
            "deny",
        ], f"{kind}: bash effects are not allow/deny/deny/deny"


def test_roster_permission_map_never_asks() -> None:
    # A headless `opencode run` auto-rejects every permission ask, and
    # under opencode >= 1.18 a rejected ask ends the whole session
    # (#2488). Every rule the roster writes is therefore an explicit
    # allow or deny, and the one built-in default that is `ask` and
    # reachable from a lane — external_directory, which covers every
    # path a tool call names outside the lane, bash redirects included —
    # is settled: the discipline's scratch dir stays writable, any other
    # path outside the lane is an ordinary tool error the agent can work
    # around. Key order is the contract, as in the bash map: opencode
    # takes the LAST matching rule and `"*"` matches everything, so the
    # broad deny comes first and the /var/tmp exception last.
    for kind in ("planner", "implementer", "reviewer", "fixer"):
        permission = _frontmatter_of(_ROSTER_DIR / f"harness-{kind}.md")["permission"]
        assert isinstance(permission, dict)
        for name, rule in permission.items():
            effects = [rule] if isinstance(rule, str) else list(rule.values())
            assert "ask" not in effects, f"{kind}: permission.{name} asks"
        external = permission["external_directory"]
        assert isinstance(external, dict), f"{kind}: permission.external_directory is not a map"
        assert list(external) == ["*", "/var/tmp/*"], (
            f"{kind}: external_directory key order is {list(external)}"
        )
        assert [external[key] for key in ("*", "/var/tmp/*")] == ["deny", "allow"], (
            f"{kind}: external_directory effects are not deny/allow"
        )
