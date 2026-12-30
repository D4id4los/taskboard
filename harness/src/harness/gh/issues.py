"""The issue verbs: typed reads and guarded writes (design §7).

Writes are guarded before any ``gh`` call: the label validator first
(zero calls on a violation), search-before-create for
``issue_create``, the idempotency marker replay scan for the
comment-family writes. Bodies ride files, never argv elements. The gh
field spellings never leak past this module (D2.15).
"""

from __future__ import annotations

import re
from collections.abc import Iterable, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path

from harness.config import REPOSITORY_SLUG
from harness.errors import ExitCode, HarnessError, Tooling, Usage
from harness.gh.client import (
    GhClient,
    Transport,
    marker_key,
    marker_line,
    optional_bool,
    optional_str,
    request_file,
    required_int,
    required_str,
    rows_of,
    unlink_quietly,
)
from harness.gh.labels import (
    FLAKY_EXCEPTION_SET,
    LABEL_KINDS,
    OPTIONAL_LABELS,
    LabelSchemaViolation,
    UnknownLabel,
    validate_labels,
)
from harness.gh.templates import (
    render_evidence_comment,
    render_flaky_issue_body,
    render_flaky_observation,
    render_issue_body,
)


@dataclass(frozen=True)
class DuplicateCandidate:
    """One search-before-create hit."""

    number: int
    title: str
    similarity: float


def title_similarity(a: str, b: str) -> float:
    """Jaccard similarity of the normalized title token sets (D2.5):
    lowercase, split on non-alphanumeric runs, no stop-word removal.
    Symmetric; 1.0 iff identical after normalization (empty == empty)."""
    tokens_a = frozenset(token for token in re.split(r"[^0-9a-z]+", a.lower()) if token)
    tokens_b = frozenset(token for token in re.split(r"[^0-9a-z]+", b.lower()) if token)
    if not tokens_a and not tokens_b:
        return 1.0
    if not tokens_a or not tokens_b:
        return 0.0
    return len(tokens_a & tokens_b) / len(tokens_a | tokens_b)


def rank_candidates(
    proposed_title: str, corpus: Iterable[tuple[int, str]], *, threshold: float
) -> tuple[DuplicateCandidate, ...]:
    """All corpus issues at or above the threshold, ordered by
    ``(-similarity, number)`` — a total order independent of corpus
    order (D2.5)."""
    scored = [
        DuplicateCandidate(
            number=number, title=title, similarity=title_similarity(proposed_title, title)
        )
        for number, title in corpus
    ]
    hits = [candidate for candidate in scored if candidate.similarity >= threshold]
    return tuple(sorted(hits, key=lambda candidate: (-candidate.similarity, candidate.number)))


class PossibleDuplicate(HarnessError):
    """``issue_create`` refused: similar open titles exist (exit 3)."""

    exit_code = ExitCode.REFUSED

    def __init__(self, candidates: tuple[DuplicateCandidate, ...]) -> None:
        super().__init__("possible duplicate issue")
        self.candidates = candidates


# --- typed rows (D2.15) ---


def _label_names(row: Mapping[str, object]) -> tuple[str, ...]:
    raw = row.get("labels", ())
    if not isinstance(raw, list):
        return ()
    names: list[str] = []
    for label in raw:
        if isinstance(label, dict):
            name = label.get("name")
            if isinstance(name, str):
                names.append(name)
    return tuple(names)


def _milestone_title(row: Mapping[str, object]) -> str | None:
    milestone = row.get("milestone")
    if isinstance(milestone, dict):
        title = milestone.get("title")
        if isinstance(title, str):
            return title
    return None


@dataclass(frozen=True)
class Issue:
    """One issue across both wire shapes (F1 CLI / F6 REST)."""

    number: int
    title: str
    state: str
    created_at: str | None = None
    updated_at: str | None = None
    closed_at: str | None = None
    labels: tuple[str, ...] = ()
    milestone: str | None = None
    body: str | None = None
    state_reason: str | None = None
    url: str | None = None

    @classmethod
    def from_cli_json(cls, row: Mapping[str, object]) -> Issue:
        """F1 field names (camelCase; ``url`` absent from list rows)."""
        return cls(
            number=required_int(row, "number"),
            title=required_str(row, "title"),
            state=required_str(row, "state"),
            created_at=optional_str(row, "createdAt"),
            updated_at=optional_str(row, "updatedAt"),
            closed_at=optional_str(row, "closedAt"),
            labels=_label_names(row),
            milestone=_milestone_title(row),
            body=optional_str(row, "body"),
            state_reason=optional_str(row, "stateReason"),
            url=optional_str(row, "url"),
        )

    @classmethod
    def from_rest_json(cls, row: Mapping[str, object]) -> Issue:
        """F6 field names (snake_case; ``html_url`` is the browsable URL)."""
        return cls(
            number=required_int(row, "number"),
            title=required_str(row, "title"),
            state=required_str(row, "state"),
            created_at=optional_str(row, "created_at"),
            updated_at=optional_str(row, "updated_at"),
            closed_at=optional_str(row, "closed_at"),
            labels=_label_names(row),
            milestone=_milestone_title(row),
            body=optional_str(row, "body"),
            state_reason=optional_str(row, "state_reason"),
            url=optional_str(row, "html_url"),
        )


@dataclass(frozen=True)
class Label:
    """One repository label row (F1's ``gh label list`` shape)."""

    name: str
    color: str | None = None
    description: str | None = None
    is_default: bool | None = None

    @classmethod
    def from_cli_json(cls, row: Mapping[str, object]) -> Label:
        return cls(
            name=required_str(row, "name"),
            color=optional_str(row, "color"),
            description=optional_str(row, "description"),
            is_default=optional_bool(row, "isDefault"),
        )


# --- read-argv builders (pure; D2.1's carrier table) ---


def issue_list_argv(*, state: str, limit: int) -> list[str]:
    return [
        "gh",
        "issue",
        "list",
        "--repo",
        REPOSITORY_SLUG,
        "--state",
        state,
        "--limit",
        str(limit),
        "--json",
        "number,title,state,createdAt,updatedAt,closedAt,labels,milestone",
    ]


def issue_search_argv(query: str, *, limit: int) -> list[str]:
    return [
        "gh",
        "search",
        "issues",
        "--repo",
        REPOSITORY_SLUG,
        query,
        "--limit",
        str(limit),
        "--json",
        "number,title,state,updatedAt",
    ]


def issue_get_argv(number: int) -> list[str]:
    return ["gh", "api", "--include", f"repos/{REPOSITORY_SLUG}/issues/{number}"]


def label_list_argv() -> list[str]:
    return [
        "gh",
        "label",
        "list",
        "--repo",
        REPOSITORY_SLUG,
        "--limit",
        "200",
        "--json",
        "name,color,description,isDefault",
    ]


def comments_page_argv(number: int, page: int, *, per_page: int) -> list[str]:
    return [
        "gh",
        "api",
        "--include",
        f"repos/{REPOSITORY_SLUG}/issues/{number}/comments?per_page={per_page}&page={page}",
    ]


# --- read verbs (D2.1) ---


def issue_list(client: GhClient, *, state: str = "open", limit: int = 30) -> tuple[Issue, ...]:
    rows = rows_of(
        client.call_json(issue_list_argv(state=state, limit=limit), write=False),
        "gh issue list stdout was not a JSON array of objects",
    )
    return tuple(Issue.from_cli_json(row) for row in rows)


def issue_search(client: GhClient, query: str, *, limit: int = 30) -> tuple[Issue, ...]:
    rows = rows_of(
        client.call_json(issue_search_argv(query, limit=limit), write=False),
        "gh search issues stdout was not a JSON array of objects",
    )
    return tuple(Issue.from_cli_json(row) for row in rows)


def issue_get(client: GhClient, number: int) -> Issue:
    response = client.call(issue_get_argv(number), write=False)
    body = response.json_body
    if not isinstance(body, dict):
        raise Transport("gh api issue body was not a JSON object")
    return Issue.from_rest_json(body)


def issue_corpus_argv(*, limit: int) -> list[str]:
    """The search-before-create corpus carrier (D2.5): open issues,
    ``number``+``title`` only, capped by the configured corpus limit."""
    return [
        "gh",
        "issue",
        "list",
        "--repo",
        REPOSITORY_SLUG,
        "--state",
        "open",
        "--limit",
        str(limit),
        "--json",
        "number,title",
    ]


def label_list(client: GhClient) -> tuple[Label, ...]:
    rows = rows_of(
        client.call_json(label_list_argv(), write=False),
        "gh label list stdout was not a JSON array of objects",
    )
    return tuple(Label.from_cli_json(row) for row in rows)


def issues_labels_scan(client: GhClient) -> tuple[Issue, ...]:
    """``issue labels check --all``'s corpus: the open issues at the
    configured cap. Hitting the cap means the scan would be partial —
    typed Tooling (exit 5), never a silent partial green (D2.5's floor
    law; the lane-watch could-not-check)."""
    issues = issue_list(client, state="open", limit=client.policy.corpus_limit)
    if len(issues) >= client.policy.corpus_limit:
        raise Tooling("open-issue corpus hit the limit; the labels scan would be partial")
    return issues


# --- write-verb argv builders (pure; D2.1's carrier table) ---


def issue_create_argv(request_path: Path) -> list[str]:
    """POST the rendered request file to the pinned repository's issues."""
    return [
        "gh",
        "api",
        "--include",
        "--method",
        "POST",
        f"repos/{REPOSITORY_SLUG}/issues",
        "--input",
        str(request_path),
    ]


def issue_comment_argv(number: int, request_path: Path) -> list[str]:
    """POST the rendered comment file to issue ``number``."""
    return [
        "gh",
        "api",
        "--include",
        "--method",
        "POST",
        f"repos/{REPOSITORY_SLUG}/issues/{number}/comments",
        "--input",
        str(request_path),
    ]


def issue_patch_argv(number: int, request_path: Path) -> list[str]:
    """PATCH issue ``number`` (title/body edits, close, reopen)."""
    return [
        "gh",
        "api",
        "--include",
        "--method",
        "PATCH",
        f"repos/{REPOSITORY_SLUG}/issues/{number}",
        "--input",
        str(request_path),
    ]


def label_set_argv(number: int, request_path: Path) -> list[str]:
    """PUT the absolute label set on issue ``number`` (set semantics)."""
    return [
        "gh",
        "api",
        "--include",
        "--method",
        "PUT",
        f"repos/{REPOSITORY_SLUG}/issues/{number}/labels",
        "--input",
        str(request_path),
    ]


def issue_milestone_set_argv(number: int, milestone_name: str) -> list[str]:
    """Assign the resolved milestone name to issue ``number`` (F7: gh's
    ``--milestone`` takes a name; the name is resolved before the call)."""
    return [
        "gh",
        "issue",
        "edit",
        str(number),
        "--repo",
        REPOSITORY_SLUG,
        "--milestone",
        milestone_name,
    ]


def issue_milestone_clear_argv(number: int) -> list[str]:
    """Clear issue ``number``'s milestone."""
    return [
        "gh",
        "issue",
        "edit",
        str(number),
        "--repo",
        REPOSITORY_SLUG,
        "--remove-milestone",
    ]


# --- guarded write verbs (D2.1/D2.5/D2.6/D2.12) ---

#: The origin line every harness-filed issue body carries (the template's
#: Origin section).
ISSUE_ORIGIN = "Filed by the taskboard pipeline harness."

#: The structured link lines (D2.1's fact-20 contract; chunk 3's store
#: parses these back).
LINK_LINE_FORMATS: dict[str, str] = {
    "related": "Related: #{number}",
    "blocked-by": "Blocked by: #{number}",
    "blocks": "Blocks: #{number}",
}
LINK_KINDS = frozenset(LINK_LINE_FORMATS)


@dataclass(frozen=True)
class CommentRef:
    """The typed receipt of one comment write (or replay hit)."""

    id: int
    url: str | None = None


@dataclass(frozen=True)
class IssueRef:
    """The typed receipt of one issue create."""

    number: int
    url: str | None = None


def _known_labels(labels: Iterable[str]) -> bool:
    known = OPTIONAL_LABELS | frozenset().union(*LABEL_KINDS.values())
    return all(label in known for label in labels)


def _comment_ref_of(payload_row: object) -> CommentRef:
    if not isinstance(payload_row, dict):
        raise Transport("comment response was not a JSON object")
    return CommentRef(id=required_int(payload_row, "id"), url=optional_str(payload_row, "html_url"))


def _post_marked_comment(
    client: GhClient, number: int, *, verb: str, key: str, body: str
) -> CommentRef:
    """The marked comment carrier: request file, POST, unlink, typed ref."""
    marked = f"{marker_line(key)}\n\n{body}"
    request_path = request_file(client, {"body": marked})
    try:
        response = client.call(issue_comment_argv(number, request_path), write=True)
    finally:
        unlink_quietly(request_path)
    return _comment_ref_of(response.json_body)


def _scan_marker(client: GhClient, number: int, key: str) -> CommentRef | None:
    """Search the issue's comments (REST, count-paged per F8) for the
    idempotency marker; a hit returns the existing comment and the
    caller makes zero write calls (D2.6)."""
    marker = marker_line(key)
    page = 1
    while True:
        response = client.call(
            comments_page_argv(number, page, per_page=client.policy.per_page), write=False
        )
        rows = response.json_body
        if not isinstance(rows, list):
            raise Transport("comments page was not a JSON array")
        for row in rows:
            if not isinstance(row, dict):
                raise Transport("comments page row was not a JSON object")
            body = row.get("body")
            if isinstance(body, str) and marker in body:
                return CommentRef(id=required_int(row, "id"), url=optional_str(row, "html_url"))
        if len(rows) < client.policy.per_page:
            return None
        page += 1


def issue_create(
    client: GhClient,
    *,
    title: str,
    body: str,
    labels: Sequence[str] = (),
    confirm_not_duplicate: bool = False,
) -> IssueRef:
    """Create one issue: the full label validator first (design §7's
    letter — it runs before every create, so an incomplete or unknown
    set is a refusal with zero ``gh`` calls), then search-before-create
    (D2.5), then the marked POST. A refusal logs one ``refusal`` event
    (D2.12)."""
    given = tuple(labels)
    violations = validate_labels(given)
    if violations:
        client.log_refusal("issue_create", "LabelSchemaViolation", {"labels": sorted(given)})
        raise LabelSchemaViolation(tuple(violations))
    corpus_rows = rows_of(
        client.call_json(issue_corpus_argv(limit=client.policy.corpus_limit), write=False),
        "gh issue list stdout was not a JSON array of objects",
    )
    if len(corpus_rows) >= client.policy.corpus_limit:
        raise Tooling("open-issue corpus hit the limit; the similarity scan would be partial")
    corpus = [(required_int(row, "number"), required_str(row, "title")) for row in corpus_rows]
    candidates = rank_candidates(title, corpus, threshold=client.policy.similarity_threshold)
    if candidates and not confirm_not_duplicate:
        client.log_refusal(
            "issue_create", "PossibleDuplicate", {"candidates_count": len(candidates)}
        )
        raise PossibleDuplicate(candidates)
    key = marker_key("issue_create", None, {"title": title, "body": body, "labels": sorted(given)})
    rendered = render_issue_body(
        marker=key, summary=title, proposed_change=body, origin=ISSUE_ORIGIN
    )
    payload: dict[str, object] = {
        "title": title,
        "body": rendered,
        "labels": sorted(given),
    }
    request_path = request_file(client, payload)
    try:
        response = client.call(issue_create_argv(request_path), write=True)
    finally:
        unlink_quietly(request_path)
    row = response.json_body
    if not isinstance(row, dict):
        raise Transport("issue create response was not a JSON object")
    return IssueRef(number=required_int(row, "number"), url=optional_str(row, "html_url"))


def issue_comment(client: GhClient, number: int, body: str) -> CommentRef:
    """Post one comment; a replay (the marker already present) returns
    the existing comment with zero write calls (D2.6)."""
    key = marker_key("issue_comment", number, {"body": body})
    existing = _scan_marker(client, number, key)
    if existing is not None:
        return existing
    return _post_marked_comment(client, number, verb="issue_comment", key=key, body=body)


def issue_close(client: GhClient, number: int, evidence: str) -> CommentRef:
    """Close with evidence first (design §7): the evidence comment posts
    before the state change; a replay of the marked evidence comment is
    a no-op returning the existing comment (zero writes)."""
    key = marker_key("issue_close", number, {"evidence": evidence})
    existing = _scan_marker(client, number, key)
    if existing is not None:
        return existing
    marked = render_evidence_comment(marker=key, evidence=evidence)
    request_path = request_file(client, {"body": marked})
    try:
        response = client.call(issue_comment_argv(number, request_path), write=True)
    finally:
        unlink_quietly(request_path)
    ref = _comment_ref_of(response.json_body)
    close_path = request_file(client, {"state": "closed", "state_reason": "completed"})
    try:
        client.call(issue_patch_argv(number, close_path), write=True)
    finally:
        unlink_quietly(close_path)
    return ref


def issue_reopen(client: GhClient, number: int, new_information: str) -> CommentRef:
    """Reopen requires new information (design §7): without it the verb
    is usage (exit 4) before any ``gh`` call."""
    if not new_information.strip():
        raise Usage("issue reopen requires new information")
    key = marker_key("issue_reopen", number, {"new_information": new_information})
    existing = _scan_marker(client, number, key)
    if existing is not None:
        return existing
    ref = _post_marked_comment(client, number, verb="issue_reopen", key=key, body=new_information)
    reopen_path = request_file(client, {"state": "open"})
    try:
        client.call(issue_patch_argv(number, reopen_path), write=True)
    finally:
        unlink_quietly(reopen_path)
    return ref


def issue_edit(
    client: GhClient, number: int, *, title: str | None = None, body: str | None = None
) -> Issue:
    """Edit title and/or body. A body edit scans the current body for
    its marker first: present means the edit already landed and the
    verb is a no-op returning the current issue (zero writes)."""
    if title is None and body is None:
        raise Usage("issue edit requires a title or a body")
    payload: dict[str, object] = {}
    if title is not None:
        payload["title"] = title
    if body is not None:
        key = marker_key("issue_edit", number, {"body": body})
        current = issue_get(client, number)
        if current.body is not None and marker_line(key) in current.body:
            return current
        payload["body"] = f"{marker_line(key)}\n\n{body}"
    request_path = request_file(client, payload)
    try:
        response = client.call(issue_patch_argv(number, request_path), write=True)
    finally:
        unlink_quietly(request_path)
    row = response.json_body
    if not isinstance(row, dict):
        raise Transport("issue edit response was not a JSON object")
    return Issue.from_rest_json(row)


def _put_labels(
    client: GhClient, number: int, target: Sequence[str], *, verb: str
) -> tuple[Label, ...]:
    violations = validate_labels(target)
    if violations:
        client.log_refusal(verb, "LabelSchemaViolation", {"labels": sorted(target)})
        raise LabelSchemaViolation(tuple(violations))
    request_path = request_file(client, {"labels": sorted(target)})
    try:
        response = client.call(label_set_argv(number, request_path), write=True)
    finally:
        unlink_quietly(request_path)
    rows = response.json_body
    if not isinstance(rows, list):
        raise Transport("label put response was not a JSON array")
    parsed: list[Label] = []
    for row in rows:
        if not isinstance(row, dict):
            raise Transport("label put response row was not a JSON object")
        parsed.append(Label(name=required_str(row, "name")))
    return tuple(parsed)


def label_add(client: GhClient, number: int, labels: Sequence[str]) -> tuple[Label, ...]:
    """Add labels by absolute set semantics (D2.1): the delta is
    pre-checked before the read, the computed target validated before
    the PUT — an unknown delta label makes zero ``gh`` calls."""
    if not _known_labels(labels):
        client.log_refusal("label_add", "LabelSchemaViolation", {"labels": sorted(labels)})
        raise LabelSchemaViolation(
            (UnknownLabel(next(label for label in labels if not _known_labels([label]))),)
        )
    current = issue_get(client, number).labels
    return _put_labels(client, number, sorted(set(current) | set(labels)), verb="label_add")


def label_remove(client: GhClient, number: int, labels: Sequence[str]) -> tuple[Label, ...]:
    """Remove labels by absolute set semantics; the delta is
    pre-checked before the read (zero calls on an unknown label)."""
    if not _known_labels(labels):
        client.log_refusal("label_remove", "LabelSchemaViolation", {"labels": sorted(labels)})
        raise LabelSchemaViolation(
            (UnknownLabel(next(label for label in labels if not _known_labels([label]))),)
        )
    current = issue_get(client, number).labels
    return _put_labels(client, number, sorted(set(current) - set(labels)), verb="label_remove")


def label_set(client: GhClient, number: int, labels: Sequence[str]) -> tuple[Label, ...]:
    """Replace the issue's label set wholesale (the design's absolute
    set semantics); the given set IS the target, so the validator runs
    before any ``gh`` call (zero calls on a violation)."""
    return _put_labels(client, number, sorted(set(labels)), verb="label_set")


def issue_link(client: GhClient, a: int, b: int, *, kind: str) -> CommentRef:
    """Post one structured link line on issue ``a`` (D2.1's fact-20
    contract); the replay scan keeps it idempotent."""
    if kind not in LINK_KINDS:
        raise Usage("issue link kind must be related, blocked-by, or blocks")
    key = marker_key("issue_link", a, {"kind": kind, "target": b})
    existing = _scan_marker(client, a, key)
    if existing is not None:
        return existing
    line = LINK_LINE_FORMATS[kind].format(number=b)
    return _post_marked_comment(client, a, verb="issue_link", key=key, body=line)


# --- the flaky-test bookkeeping (D14-D18): search first, then one
# --- idempotent observation on the existing issue or exactly one new
# --- issue carrying exactly the validator's exception set. A flaky
# --- record is bookkeeping around a judgement that stays human: no
# --- test is fixed, no product file changes. ---


#: The search-first scan's cap (D15): hitting it means the scan would
#: be partial and could file a duplicate — typed Tooling, never a
#: silent partial record (the ``issues_labels_scan`` floor law).
FLAKY_SEARCH_LIMIT = 30


def flaky_title(binary: str, test: str, context: str) -> str:
    """The recorded title grammar (D14): ``flaky-test: <binary> <test>
    (<context>)`` — design §7's grammar, the watchlist pass's house
    convention; ``context`` is the Why-filed slot."""
    return f"flaky-test: {binary} {test} ({context})"


def flaky_search_argv(test: str, *, limit: int) -> list[str]:
    """The search-first carrier (D15): open ``flaky-test`` issues only —
    closed flaky issues are archived (AGENTS §7) and the recorder never
    reopens, so both paths agree on the corpus."""
    return [
        "gh",
        "search",
        "issues",
        "--repo",
        REPOSITORY_SLUG,
        test,
        "--label",
        "flaky-test",
        "--state",
        "open",
        "--limit",
        str(limit),
        "--json",
        "number,title,state,updatedAt",
    ]


def match_flaky_issue(test: str, issues: Iterable[Issue]) -> Issue | None:
    """The first issue (number ascending — a total order independent of
    gh's relevance order) whose title contains ``test`` (case-sensitive:
    test ids are code identifiers); ``None`` otherwise (D15)."""
    for issue in sorted(issues, key=lambda row: row.number):
        if test in issue.title:
            return issue
    return None


@dataclass(frozen=True)
class Appended:
    """The observation landed on the existing flaky issue."""

    issue: int
    title: str
    comment: CommentRef


@dataclass(frozen=True)
class Recorded:
    """A new flaky issue was filed."""

    title: str
    issue: IssueRef


FlakyOutcome = Appended | Recorded


def issue_flaky_record(
    client: GhClient,
    *,
    test: str,
    observation: str,
    binary: str | None = None,
    context: str | None = None,
) -> FlakyOutcome:
    """Search first (D15); a hit appends one marked observation comment
    (D16 — a replay returns the existing comment with zero writes); no
    hit files exactly one issue with exactly ``{flaky-test, watchlist,
    testing}`` (D17 — ``issue_create``'s full validator and duplicate
    guard stay in force). ``binary``/``context`` are required only on
    the create path, after the search and before any write (D18)."""
    rows = rows_of(
        client.call_json(flaky_search_argv(test, limit=FLAKY_SEARCH_LIMIT), write=False),
        "gh search issues stdout was not a JSON array of objects",
    )
    if len(rows) >= FLAKY_SEARCH_LIMIT:
        raise Tooling("flaky-issue search hit the limit; the scan would be partial")
    hit = match_flaky_issue(test, (Issue.from_cli_json(row) for row in rows))
    if hit is not None:
        comment = issue_comment(
            client, hit.number, render_flaky_observation(test=test, observation=observation)
        )
        return Appended(issue=hit.number, title=hit.title, comment=comment)
    if binary is None or context is None:
        raise Usage("flaky-record needs --binary and --context to file a new issue")
    title = flaky_title(binary, test, context)
    ref = issue_create(
        client,
        title=title,
        body=render_flaky_issue_body(test=test, observation=observation, context=context),
        labels=sorted(FLAKY_EXCEPTION_SET),
    )
    return Recorded(title=title, issue=ref)
