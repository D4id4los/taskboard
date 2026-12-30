"""The repository rulesets read (D11): the merge verb's required check
contexts, read live from the API — never hard-coded (design §10).

F-P7: the list rows qualify by ``enforcement == "active"`` and
``target == "branch"`` (the ``state`` key is null in practice — the
active flag is ``enforcement``). F-P8: per qualifying ruleset one
detail read; the contexts are the union — deduplicated, first
occurrence in wire order — of the ``required_status_checks``
parameters' contexts. The union across active branch rulesets is
conservative: a check required by *any* of them must be green to
merge, so the merge verb can never pass a requirement it did not
check.
"""

from harness.config import REPOSITORY_SLUG
from harness.gh.client import GhClient, Transport, required_int, required_str, rows_of


def ruleset_list_argv() -> list[str]:
    """The rulesets list read (F-P7)."""
    return ["gh", "api", "--include", f"repos/{REPOSITORY_SLUG}/rulesets"]


def ruleset_detail_argv(ruleset_id: int) -> list[str]:
    """One ruleset's detail read (F-P8)."""
    return ["gh", "api", "--include", f"repos/{REPOSITORY_SLUG}/rulesets/{ruleset_id}"]


def _contexts_of(detail: object) -> list[str]:
    """The contexts of one ruleset detail, loud on wire drift."""
    if not isinstance(detail, dict):
        raise Transport("the ruleset detail was not a JSON object")
    rules = detail.get("rules")
    if not isinstance(rules, list):
        raise Transport("the ruleset detail rules field is not an array")
    contexts: list[str] = []
    for rule in rules:
        if not isinstance(rule, dict):
            raise Transport("a ruleset rule is not an object")
        if rule.get("type") != "required_status_checks":
            continue
        parameters = rule.get("parameters")
        if not isinstance(parameters, dict):
            raise Transport("the required_status_checks parameters are not an object")
        checks = parameters.get("required_status_checks")
        if not isinstance(checks, list):
            raise Transport("the required_status_checks list is not an array")
        for check in checks:
            if not isinstance(check, dict):
                raise Transport("a required status check is not an object")
            contexts.append(required_str(check, "context"))
    return contexts


def required_contexts(client: GhClient) -> tuple[str, ...]:
    """The union of the active branch rulesets' required check contexts.

    An empty union means the repository's requirements are unknown —
    the caller (``pr merge``) refuses rather than merges blind."""
    response = client.call(ruleset_list_argv(), write=False)
    rows = rows_of(response.json_body, "the rulesets list was not a JSON array of objects")
    contexts: list[str] = []
    seen: set[str] = set()
    for row in rows:
        if row.get("enforcement") != "active" or row.get("target") != "branch":
            continue
        ruleset_id = required_int(row, "id")
        for context in _contexts_of(
            client.call(ruleset_detail_argv(ruleset_id), write=False).json_body
        ):
            if context not in seen:
                seen.add(context)
                contexts.append(context)
    return tuple(contexts)
