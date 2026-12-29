# [Plan] Harness GitHub layer — dispatch chunk 2 (`dx/harness-github`, #2384)

- **Date**: 2026-12-29
- **Stage**: 1 (planning) of chunk 2 of
  `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
  ("GitHub layer"). Stage prompts are **not** reproduced here — the
  dispatch plan §3 carries prompts 2.1/2.2/2.3 verbatim (lines 423–503);
  this plan is the stage-2 binding detail those prompts cite.
- **Design authority**: `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`
  §3 (principles), §4 (package layout, module law), §6 (log store), §7
  (GitHub layer — normative), §16 (safety posture), §17 (rulings Q7/A2),
  §18 (slicing), §20 (retirement). Deviations from it are recorded below
  with reasons; none is silent.

## 0. Summary

Chunk 2 adds the repo-pinned `gh` layer to the chunk-1 package: the
transport client with the typed retry/classification policy
(`gh/client.py`), the label schema and its validator plus the
`AGENTS.md` §7 drift gate (`gh/labels.py`), the issue read/write verbs
(`gh/issues.py`), the milestone verbs (operator amendment A2;
`gh/milestones.py`), the two PR read verbs that chunk 5 will build on
(`gh/pulls.py`), the three `templates/gh/` body templates, and the CLI
wiring for the chunk's verbs. Everything is a pure function over the
injected `SubprocessRunner`/`Clock`/`Sleeper` seams; the recording fake
`gh` (chunk 1's `FakeRunner` plus canned-JSON builders) backs every
test; no test touches the network (the `HARNESS_SMOKE=1` live tier is
skipped by default, per design §15).

Estimated diff: ~1,300 lines of source, ~1,700 lines of tests, 3
template files, ~60 lines of docs; ~11 commits.

## 1. Verified facts (measured 2026-12-29, gh 2.102.0; read-only calls)

Every classification rule below rests on these measured facts. The fake
canned-JSON builders reproduce exactly these wire shapes.

- **F1 — `--json` field sets** (probed via `--json bogus`, which lists
  the available fields): `gh issue list` and `gh issue view` offer
  `assignees, author, blockedBy, blocking, body, closed, closedAt,
  closedByPullRequestsReferences, comments, createdAt, id, isPinned,
  issueType, labels, milestone, number, parent, projectCards,
  projectItems, reactionGroups, state, stateReason, subIssues,
  subIssuesSummary, title, updatedAt, url`. `gh search issues` offers
  `number, title, state, updatedAt, labels, body, url, …`. `gh label
  list` offers `name, color, description, isDefault, id, createdAt,
  updatedAt, url`. The dispatch prompt's list (body, closedAt, createdAt,
  labels, milestone, number, state, title, updatedAt) is confirmed.
- **F2 — `gh` exit codes are flat**: bad flag, unknown command, unknown
  JSON field, HTTP 404 and transport failure ALL exit 1. Exit codes
  cannot classify anything; streams can (F4–F6).
- **F3 — transport failure**: `GH_HOST=<bogus> gh api … --include` →
  exit 1, **stdout empty**, stderr human text.
- **F4 — HTTP error**: `gh api repos/D4id4los/taskboard/<bogus> --include`
  → exit 1, **stdout = status line + header block + blank line** (the
  JSON error body follows), stderr carries gh's human text
  (`gh: Not Found (HTTP 404)`). The status line `HTTP/2.0 404 Not Found`
  and all headers — including `X-Ratelimit-Remaining` /
  `X-Ratelimit-Reset` — are on stdout.
- **F5 — success**: `gh api … --include` → exit 0, stdout = status line
  (`HTTP/2.0 200 OK`) + header block + blank line + JSON body; stderr
  empty. The body is split from the headers at the **first empty line**.
  Header names are spelled `X-Ratelimit-…` (mixed case) → header lookup
  is case-insensitive.
- **F6 — milestones**: there is **no `gh milestone` subcommand**
  ("unknown command" measured). The REST payload
  `GET repos/D4id4los/taskboard/milestones` is an array with
  `number, title, description, state, due_on, open_issues,
  closed_issues, created_at, updated_at` (the `pipeline-harness`
  milestone is number 8). Design §7's REST carrier confirmed.
- **F7 — write-verb flags** (from `--help`): `gh issue edit` has
  `-m/--milestone <name>` ("by name"), `--remove-milestone`,
  `-t/--title`, `-F/--body-file`, `--add-label`/`--remove-label`; it
  ALSO has native relationships `--add-blocked-by <n>` /
  `--add-blocking <n>` (see §8, backlog #2403). `gh issue close` has
  `-c/--comment` (inline string only — no comment file flag) and
  `--reason`; `gh issue reopen` likewise `-c/--comment`. `gh issue
  create` has `-t`, `-F/--body-file`, repeatable `-l/--label`. `gh issue
  comment` has `-F/--body-file`. `gh api` has `--method`, `--input <file>`
  (request body from file), `-i/--include`.
- **F8 — comments via the typed field**: `gh issue view --json comments`
  returns full comment objects (`body`, `author`, `id`, `createdAt`,
  `url`, …), but through GraphQL without documented paging — the marker
  scan uses the REST comments endpoint with count-based paging instead.
- **F9 — open-issue population**: `gh issue list --state open --limit
  1000 --json number` → 189 issues; one corpus fetch for
  search-before-create is two page requests at most.
- **F10 — search flags**: `gh search issues` supports `--repo`, `--state
  {open|closed}`, `--limit`, `--match {title|body|comments}`, `--sort`
  (default best-match).

Chunk-1 seams this chunk builds on (all read in the worktree):
`harness/src/harness/runner.py` (`RunResult`, `FakeResult`,
`SubprocessRunner`, `FakeRunner` positional replay + call recording),
`errors.py` (`ExitCode` 0–5, `HarnessError`/`Usage`/`Refused`/`Tooling`,
`exit_code_for`), `logstore.py` (`EventKind.GH_READ/GH_WRITE/REFUSAL`,
`make_event(clock=…)`, `append` with the redactor and 4 KiB spill),
`output.py` (`envelope`, `render_json`, `error_document`, `redact`,
`render_table`), `config.py` (`REPOSITORY_SLUG = "D4id4los/taskboard"`,
`harness_home(env)`), `clock.py` (`Clock`, `SystemClock`,
`FrozenClock`), `cli.py` (`Seams(runner, env, isatty)`, `VerbSpec`/
`FlagSpec` declarative table, `_Parser.error` → exit 4, `main`).
`tests/conftest.py` already provides `fake_runner`, `fake_clock`,
`sleeper_recorder` (`RecordingSleeper`) and declares the `Sleeper`
protocol "what wait-bearing library code will inject from chunk 2 on".

## 2. Scope and non-goals

Covers (dispatch §3 items 1–6): `gh/client.py`, `gh/labels.py`,
`gh/issues.py`, `gh/milestones.py`, `gh/pulls.py` (`pull_get`,
`pull_checks` only), the chunk's CLI verbs
(`issue search · show · labels check · create · close · reopen ·
comment · edit · label-add · label-remove · label-set · link ·
milestone-set`, `milestone list · create · edit · close`),
`templates/gh/` (issue body, evidence comment, closure comment), live
reads (no cache).

Non-goals (dispatch §3): no SQLite cache, no ranking, no due looks, no
outbox (chunk 3); no PR orchestration verbs (chunk 5); no wait loop on a
rate limit (typed `RateLimited`, no sleep-until-reset). Also out:
`issue sync/rank/due/snooze/look` CLI verbs (chunk 3),
`issue flaky-record` (design §18 puts it in chunk 10 — decision D2.13),
`pr` CLI verbs (chunk 5), `issue labels list` CLI verb (not in dispatch
§3 item 5).

## 3. Recorded decisions

### D2.1 — Per-verb carrier and field sets (the table)

Criterion (dispatch prompt 2.1 step 4): a verb needing the HTTP status
or the rate-limit headers rides `gh api --include` (F4/F5 make the
classification structural); verbs whose value is gh's typed `--json`
output with gh-managed paging ride the plain CLI subcommand. **All**
`gh api` calls — read or write — pass `--include` so the failure
classification is one uniform path. **Every write rides `gh api`** so
"5xx retry / 4xx no retry / rate-limit typed" (design §7) is
implementable without matching message text. Reads that can 404 ride
`gh api` too (typed, no-retry 4xx); enumeration-style reads ride the CLI
verbs (a failure there is honestly "could not check").

| Verb (library) | Carrier + exact argv shape | Fields / payload | Failure classification |
|---|---|---|---|
| `issue_list(state, limit)` | `gh issue list --repo <slug> --state <s> --limit <n> --json number,title,state,createdAt,updatedAt,closedAt,labels,milestone` | F1 field names | nonzero → retryable `Transport` (bounded) |
| `issue_search(query, limit)` | `gh search issues --repo <slug> "<q>" --limit <n> --json number,title,state,updatedAt` | F1 | nonzero → retryable `Transport` |
| `issue_get(n)` | `gh api --include repos/D4id4los/taskboard/issues/<n>` | REST JSON (F6-shape) → typed `Issue` | 404 → `HttpError(404)`, no retry; 5xx → retry; transport → retry |
| `label_list()` | `gh label list --repo <slug> --limit 200 --json name,color,description,isDefault` | F1 | nonzero → retryable `Transport` |
| `comments_list(n)` | `gh api --include repos/D4id4los/taskboard/issues/<n>/comments?per_page=100&page=<k>` | REST array; repeat until a short page (F8 rationale) | as `issue_get` |
| `issue_create` | `gh api --include --method POST repos/D4id4los/taskboard/issues --input <file>` | request file: `{"title", "body", "labels"}`; response JSON → `IssueRef(number, url)` | full policy |
| `issue_comment(n, body)` | `gh api --include --method POST repos/D4id4los/taskboard/issues/<n>/comments --input <file>` | `{"body"}`; response → `CommentRef(id, url)` | full policy |
| `issue_close(n, evidence)` | evidence comment via the comment carrier, then `gh api --include --method PATCH repos/D4id4los/taskboard/issues/<n> --input <file>` with `{"state": "closed", "state_reason": "completed"}` | response → typed | full policy; order pinned by test |
| `issue_reopen(n, info)` | new-information comment via the comment carrier, then PATCH `{"state": "open"}` | as close | full policy |
| `issue_edit(n, title?, body?)` | `gh api --include --method PATCH repos/D4id4los/taskboard/issues/<n> --input <file>` with `{"title"?}` / `{"body"?}` (body from rendered template file) | response → typed | full policy |
| `label_add/remove/set(n, labels)` | read current labels (`issue_get`), compute the absolute target set, then `gh api --include --method PUT repos/D4id4los/taskboard/issues/<n>/labels --input <file>` with `{"labels": [names]}` (PUT = replace-whole-set = the design's absolute set semantics; `gh issue edit --add-label` is a non-idempotent delta) | response → typed | validator first (zero calls on violation); then full policy |
| `issue_link(a, b, kind)` | comment carrier on `a`; body = marker + one structured line (`Related: #<b>` / `Blocked by: #<b>` / `Blocks: #<b>`) — the design's fact-20 contract; line formats are module constants in `gh/issues.py` for chunk 3's parser | response → `CommentRef` | full policy |
| `pull_get(n)` | `gh pr view <n> --repo <slug> --json number,title,state,headRefName,baseRefName,headRefOid,mergeStateStatus,mergeable,url` | field list = `scripts/pr-watch.sh:101-102`'s set | nonzero → retryable `Transport` |
| `pull_checks(n)` | `gh pr checks <n> --repo <slug> --json name,state,link,startedAt,completedAt` | field list = `scripts/pr-watch.sh:104-106`'s set | nonzero → retryable `Transport` (no pr-watch-style empty-list conflation) |
| `milestone_list(state)` | `gh api --include "repos/D4id4los/taskboard/milestones?state=<s>&per_page=100&page=<k>"` | REST (F6); count-based paging | full policy |
| `milestone_create(title, description?, due_on?)` | `milestone_list` first; title absent → `gh api --include --method POST repos/D4id4los/taskboard/milestones --input <file>` with `{"title", "description"?, "due_on"?}`; title present → return it, zero writes (D2.2) | REST response → typed `Milestone` | full policy |
| `milestone_edit(number, …)` | `gh api --include --method PATCH repos/D4id4los/taskboard/milestones/<n> --input <file>` with the changed fields | REST response | full policy |
| `milestone_close(number)` | PATCH `{"state": "closed"}` | REST response | full policy |
| `issue_milestone_set(n, title\|None)` | resolve title → number/name via `milestone_list` (read), then `gh issue edit <n> --repo <slug> --milestone "<name>"` / `--remove-milestone` (design §7 names this carrier; measured `-m` takes a name, F7) | no JSON output; success = exit 0 | nonzero → retryable `Transport`; unknown title → `MilestoneNotFound` BEFORE any write (zero write calls) |

Repository pinning (design §7, §16): reads take `--repo` (or the REST
path) with the pinned default from `harness.config.REPOSITORY_SLUG`;
**write functions take no repository parameter at all** and their argv
builders splice the pinned slug — the acceptance's property test and an
`inspect.signature` test pin both sides (§5, T-1.12, T-1.13).

### D2.2 — Milestone verbs (operator amendment 2026-12-29, A2; design §7)

REST for the milestone lifecycle (F6: no gh subcommand exists);
`gh issue edit --milestone <name>` for assignment (design names the
carrier; the name is resolved first by `milestone_list` so gh never sees
a title we have not verified). `milestone_create` is **idempotent by
title**: exact match after `.strip()` (case-sensitive — GitHub titles
are display strings; "pipeline-harness" ≠ "Pipeline-Harness" is the
conservative reading, recorded here); a match returns the existing
milestone with zero write calls; no match → one POST. Clearing is the
literal CLI token `none` (lowercase) → `--remove-milestone`. Unknown
title → typed `MilestoneNotFound(title)` raised before any write call
(the resolution read has happened; **zero write calls**, which is what
the acceptance's "zero calls" pins — the test asserts no recorded argv
carries a write method).

### D2.3 — Error classification (structural only; no stderr text matching, ever)

One classifier over `RunResult` for every `gh api` call:

1. `returncode == 0` → split stdout at the first empty line (F5) →
   headers block + JSON body → parse.
2. `returncode != 0` and stdout's first line matches the status-line
   pattern `^HTTP/<digits.digits> <3 digits>` (F4) → parse the status;
   if any header line (case-insensitive) is
   `x-ratelimit-remaining: 0` → typed `RateLimited(reset_at)` with
   `reset_at = datetime.fromtimestamp(int(x-ratelimit-reset), tz=UTC)`;
   else `HttpError(status)`.
3. `returncode != 0` and stdout empty (F3) → `Transport`-class
   (retryable). This class also swallows gh's own usage-class failures
   (bad flag → F2 exit 1, empty stdout): our argv is built by tested
   code, so a gh usage error is a harness bug; it surfaces as a bounded
   retry then typed `Transport`/exit 5 — honest "could not check", and
   the harness's own `Usage` (exit 4) stays reserved for OUR CLI's
   argument validation (chunk-1 `_Parser.error` law).
4. The status-line regex and header-name parsing target the HTTP wire
   artifacts that `--include` exists to expose — structured output, not
   message text (the dispatch prompt's criterion). gh's stderr is never
   parsed by anything in the package.

Exit mapping: `RateLimited`, `HttpError`, `Transport` → exit 5
(TOOLING, "could not check"); `PossibleDuplicate`, `MilestoneNotFound`,
`LabelSchemaViolation` → exit 3 (REFUSED); gh-side usage-class → exit 5
(D2.3.3).

### D2.4 — Retry and backoff constants as configuration

```
@dataclass(frozen=True)
class GhPolicy:
    max_attempts: int = 5          # design §7: five attempts
    base_seconds: float = 2.0      # design §7: exponential, base 2 s
    corpus_limit: int = 1000       # search-before-create open-issue corpus cap
    similarity_threshold: float = 0.5   # D2.5
    per_page: int = 100            # REST page size (F6 paging)
```

`GhClient(runner, clock, sleeper, store, policy=GhPolicy())` — all
injected. Retryable classes: `Transport` and `HttpError(status ≥ 500)`.
Sleep between attempts: `base_seconds * 2**(attempt-1)` → with the
defaults, sleeps `[2, 4, 8, 16]` and five calls worst-case. `RateLimited`
and other 4xx: raised immediately, never retried (design §7). The
production `Sleeper` lands in this chunk as `harness/sleep.py`
(`Sleeper` protocol + `SystemSleeper(time.sleep)`) — conftest's
docstring reserves exactly this ("the production Sleeper lands with the
first chunk that needs one"); the test `RecordingSleeper` stays.

### D2.5 — Similarity metric and threshold (search-before-create)

Metric: **Jaccard similarity of normalized title token sets** —
lowercase, split on non-alphanumeric runs, no stop-word removal (title
tokens are few; simplicity beats recall tuning and is
property-testable). `title_similarity(a, b) -> float` in
`gh/issues.py`; symmetric, 1.0 iff identical after normalization.
Threshold: `policy.similarity_threshold = 0.5`. Corpus: `issue_list`
open issues, `number`+`title` only, `--limit policy.corpus_limit`
(F9: 189 open issues, the cap is not approached); hitting the cap exactly means
the guard could not scan everything → typed `Tooling` (exit 5, the
existing chunk-1 variant) rather than a silent partial search (a floor
law, not a ceiling). Candidates = all open issues with similarity ≥ threshold,
sorted by `(-similarity, number)` (a total order; hypothesis-pinned).
`issue_create` runs the guard first and raises
`PossibleDuplicate(candidates)` (exit 3, zero write calls, a `refusal`
event logged) unless `--confirm-not-duplicate` was passed. The design's
letter (§7 "title-similarity search over open issues") is followed
exactly; closed-issue duplicates are out of scope by that letter.

### D2.6 — Idempotency marker: format, placement, which writes, replay scans

- Key: `uuid5(uuid.NAMESPACE_DNS, "taskboard-harness.local")` as the
  namespace; `key = uuid5(NS, f"{verb}:{number}:{canonical_payload}")`
  where `canonical_payload = json.dumps(payload, sort_keys=True,
  separators=(",", ":"))` (the design's `uuid5(verb, number, canonical
  payload)` made runnable; the fixed namespace is the missing constant
  and is recorded here).
- Marker text: `<!-- harness:<key> -->`, **first line** of the rendered
  body, then a blank line, then the template content — first-line
  placement survives body edits above/below and is trivially scannable.
- Marked writes: `issue_create` (issue body), `issue_comment`,
  `issue_link` (a comment), the evidence comment of `issue_close`, the
  new-information comment of `issue_reopen`, and `closure` comments
  (chunk 8's consumer). Label writes need none (absolute set semantics,
  design §7); title edits need none (no body); `milestone_*` need none
  (idempotent by title / by number).
- Replay scan: before a comment-family write on issue n, `comments_list`
  (REST, count-paged, F8) is searched for the marker key; found → the
  existing `CommentRef` is returned and **zero write calls** are made.
  Before a body edit, `issue_get`'s current body is scanned. Create's
  replay guard IS search-before-create (D2.5) — the marker does not
  re-scan the corpus (search API does not index HTML comments
  reliably); recorded here so stage 3 reads the create replay path
  correctly.

### D2.7 — Label schema table, validator semantics, and the AGENTS.md parser

`gh/labels.py` is the one data table (design §4 extraction seam):

```
LABEL_KINDS: dict[str, frozenset[str]] = {
  "queue": {"backlog"},
  "category": {"architecture", "refactoring", "testing", "performance",
               "ui", "dx", "ci", "security", "documentation", "bug",
               "enhancement", "accessibility", "storage", "sync",
               "reliability", "observability", "scaling", "design",
               "chore"},                      # 19 labels, AGENTS §7
  "priority": {"p1", "p2", "p3"},
  "effort": {"effort:low", "effort:medium", "effort:high"},
  "scope": {"scope:existing", "scope:new"},
}
OPTIONAL_LABELS = {"needs-design", "under-watch", "watchlist"}
FLAKY_EXCEPTION_SET = {"flaky-test", "watchlist", "testing"}
```

Validator `validate_labels(labels) -> list[LabelViolation]` (pure,
ordered deterministically by kind order then label): exact flaky triple
→ `[]`; any set containing `flaky-test` that is not exactly the triple →
`FlakyLabelSet(labels)`; otherwise per kind — zero labels of a kind →
`MissingKind(kind)`, two or more → `MultipleOfKind(kind, present)` —
plus labels in no table → `UnknownLabel(label)`. Violations are frozen
dataclasses (not exceptions); the write verbs turn a non-empty list into
typed `LabelSchemaViolation(violations)` (exit 3, zero gh calls, refusal
event). `ForbiddenCombination(labels)` — the design names it — is
defined here as: `needs-design` together with `under-watch` (an item
needing a design ruling is not an accepted end state); every other
optional-on-complete combination passes. This is the one design
semantic the design text left open; pinned by test.

Drift gate (`stage-digest-check.sh` move, design §7): a test parses the
**real** `AGENTS.md` at the repo root
(`Path(__file__).resolve().parents[2] / "AGENTS.md"`; missing file →
fail loudly) and compares (anchors verified against the file on
2026-12-29; the table header `| Kind | Labels | Rule |` is unique at
AGENTS.md:278, and the table/prose lines are indented — every line is
lstripped before matching):
  - the markdown table under the header row `| Kind | Labels | Rule |`
    (rows until the first line not starting with `|`; labels cell split
    on `,` and `/`, backticks and whitespace stripped; the `one or more
    of` prefix on the category row stripped) — must equal `LABEL_KINDS`
    exactly, both directions;
  - the flaky exception set: the section text is whitespace-normalized
    (newlines → spaces), the span between the anchor
    "Flaky tests are the one exception: exactly" and the next "(" is
    taken, and its backticked tokens — must equal
    `FLAKY_EXCEPTION_SET` (the prose wraps across lines 286–288, hence
    span-based, not line-based extraction);
  - the optional set: the span between "Three optional labels sit on
    top of a complete set:" (line 288, wrapped) and the sentence start
    "Use existing labels" (line 294) — its backticked tokens must equal
    `OPTIONAL_LABELS`. The end anchor matters: `under-watch` and
    `watchlist` reappear later in the same bullet (lines 296) beside
    `scope:new`, and a whole-block extraction would over-collect.
A one-word edit of the table turns it red (stage 2 demonstrates this in
the commit body — acceptance item 2). AGENTS.md is binding prose; the
test reads it, never edits it.

### D2.8 — The fake `gh`: chunk 1's FakeRunner plus canned-JSON builders

No new runner abstraction: the recording fake IS chunk 1's
`FakeRunner` (positional scripted `FakeResult` queue + `calls` log —
`harness/src/harness/runner.py:62-81`), fed by typed canned-JSON
builders that reproduce the measured wire shapes (F1–F8):

- `harness/tests/fixtures/__init__.py`, `harness/tests/fixtures/gh_json.py`:
  pure builders — `issue_cli_json(...)`, `issue_rest_json(...)`,
  `search_json(...)`, `comments_json(...)`, `milestones_json(...)`,
  `label_list_json(...)`, `pr_view_json(...)`, `pr_checks_json(...)`,
  and the wire-format wrappers `api_ok(body, headers)` and
  `api_error(status, headers)` producing the exact `--include` stdout
  bytes (`HTTP/2.0 <status> …\n\n<body>`, F4/F5) — one place that
  would break loudly if gh's wire layout ever changed and our parser
  with it.
- Retry flows: a helper `failures(n, result_factory)` scripting n
  identical failures before a success. Milestone-idempotency
  ("one create for two calls") and marker-replay flows work positionally:
  the script encodes the state the previous call produced, and the
  assertion counts the POST/PATCH argvs across invocations. A stateful
  route-keyed fake is deliberately NOT built in this chunk — positional
  scripting keeps the fake trivial; if a later chunk's flows outgrow
  it, that chunk adds `fixtures/stateful_gh.py` (recorded here so the
  choice is visible).
- No test constructs a `RealRunner` against `gh`; `gh` is never on
  PATH for the suite. The `HARNESS_SMOKE=1` live tier
  (`harness/tests/smoke/test_live_gh.py`, module-level skip when the
  env var is unset) is the design §15 exception and never runs in CI:
  `harness issue search "worktree" --json` and
  `harness issue labels check --all` against the real repository.

### D2.9 — Templates: exact text and rendering mechanism

Files `harness/src/harness/templates/gh/` (plain files, design §4;
rendering = `str.format` over a typed fields dataclass — no templating
dependency, `[project] dependencies` stays empty):

`issue-body.md`:
```
<!-- harness:{marker} -->
## Summary
{summary}

## Proposed change
{proposed_change}

## Origin
{origin}
```

`evidence-comment.md`:
```
<!-- harness:{marker} -->
## Evidence
{evidence}
```

`closure-comment.md`:
```
<!-- harness:{marker} -->
Closed at merge: PR #{pr_number} merged (head {head_sha}); required checks green.

{notes}
```

Loader/renderer `gh/templates.py` (a small addition to design §4's
`gh/` module list — recorded deviation: one home for
`load(name) -> Template` + typed `render_*` functions keeps bodies as
files and the marker placement law in one module). Call sites render to
a temp file under `<harness_home>/tmp/<event_id>.json` / `.md`
(outside the checkout, Q6), pass `--input <file>` / the file path, and
unlink best-effort after the call. No body string is ever an argv
element. Tests assert the rendered artifact structurally (marker line
first, injected values present) — never heading text as such.

### D2.10 — CLI wiring (the declarative table grows)

`cli.py` stays parse-and-render (module law; the AST scan pins it).
Additions:

- `VerbSpec` gains `positionals: tuple[PositionalSpec, ...] = ()`;
  `FlagSpec` gains `action: str | None = None` (for `append`/`store_true`),
  both with defaults so chunk-1 construction sites and tests are
  untouched.
- `Seams` gains `clock: Clock = field(default_factory=SystemClock)` and
  `sleeper: Sleeper = field(default_factory=SystemSleeper)` (defaulted —
  chunk-1 keyword constructions keep working).
- New verbs (noun, verb, schema, positionals, flags):

| noun.verb | schema | positionals / flags |
|---|---|---|
| `issue search` | `harness/issue/search` | pos `query`; `--limit` (int, default 30) |
| `issue show` | `harness/issue/show` | pos `number` (int) |
| `issue labels check` | `harness/issue/labels-check` | pos `number` (int, optional); `--all` (store_true); neither → `Usage` |
| `issue create` | `harness/issue/create` | `--title` (req), `--body-file` (req), `--label` (append), `--confirm-not-duplicate` |
| `issue close` | `harness/issue/close` | pos `number`; `--evidence-file` (req) |
| `issue reopen` | `harness/issue/reopen` | pos `number`; `--new-information` (req) |
| `issue comment` | `harness/issue/comment` | pos `number`; `--body-file` (req) |
| `issue edit` | `harness/issue/edit` | pos `number`; `--title`, `--body-file` (at least one → else `Usage`) |
| `issue label-add` / `label-remove` / `label-set` | `harness/issue/label-add` / `-remove` / `-set` | pos `number`; `--label` (append, req) |
| `issue link` | `harness/issue/link` | pos `a`, `b` (int); `--kind` (req, `{related,blocked-by,blocks}` → else `Usage`) |
| `issue milestone-set` | `harness/issue/milestone-set` | pos `number`, `milestone` (`none` = clear) |
| `milestone list` | `harness/milestone/list` | `--state` (default `open`) |
| `milestone create` | `harness/milestone/create` | `--title` (req), `--description`, `--due-on` |
| `milestone edit` | `harness/milestone/edit` | pos `number`; `--title`, `--description`, `--due-on` |
| `milestone close` | `harness/milestone/close` | pos `number` |

Handlers construct `GhClient` from the seams and call the library
functions; each maps the typed result to `VerbOutput` (JSON payload rows
+ human table). There is no `issue labels list` CLI verb in this chunk
(dispatch §3 item 5 does not list one).

### D2.11 — Typed error additions and their homes

`errors.py` is NOT extended (its three base variants + exit mapping are
chunk-1 law; `exit_code_for` maps any `HarnessError` subclass via the
`exit_code` attribute — `harness/src/harness/errors.py:68-79`). The
gh-layer variants live in the modules that raise them (one home per
concept; recorded deviation from "all errors in errors.py" reading):

- `gh/client.py`: `Transport(cause: str)` (exit 5), `HttpError(status:
  int)` (exit 5), `RateLimited(reset_at: datetime)` (exit 5, no retry).
- `gh/labels.py`: violation dataclasses + `LabelSchemaViolation(violations)`
  (exit 3).
- `gh/issues.py`: `PossibleDuplicate(candidates: tuple[DuplicateCandidate,
  ...])` (exit 3), `DuplicateCandidate(number, title, similarity)` frozen
  dataclass.
- `gh/milestones.py`: `MilestoneNotFound(title: str)` (exit 3).
- `harness/tests/test_errors.py` gains a parametrized extension pinning
  the new variants' exit codes (the contract table grows; nothing
  existing weakens).

### D2.12 — Logging: one `gh.read`/`gh.write` event per attempt, refusals logged

Design §7's "Every attempt is a `gh.read`/`gh.write` event" is the
specific law for this layer and wins over P5's general before+after
letter for gh calls: ONE event per attempt, written after the attempt
returns, carrying `{"argv": [...], "write": bool, "attempt": n,
"returncode": rc, "outcome": "<ok|Transport|HttpError:404|RateLimited|…>"}`
— the payload-before/outcome-after split is answered by the marker:
a crash between effect and log is healed by the replay scan (D2.6), so
the unlogged-effect window is idempotent. Guard refusals (validator
violation, `PossibleDuplicate`, `MilestoneNotFound`) write a
`refusal`-kind event (`{"verb", "reason_kind", "labels"/"candidates_count"/"title"}`)
before raising — no argv, no payload. The redactor runs on everything
via `logstore.append` (chunk-1 law); the acceptance's token-redaction
test rides the argv through it.

### D2.13 — `issue flaky-record` is NOT in this chunk

Dispatch §3 item 3 enumerates `gh/issues.py`'s write verbs and item 5
the CLI verbs — `flaky-record` is in neither — and design §18 row 10
assigns it to chunk 10 ("`issue flaky-record` (flaky-test
bookkeeping)", deps 2+5). Chunk 2 lands the machinery it needs
(`issue_search`, the marker comment carrier, the validator's exception
set) and chunk 10 composes it. Recorded so stage 3 does not read its
absence as a miss.

### D2.14 — `pull_get`/`pull_checks` are library-only here

Dispatch §3 item 3 names the two functions; item 5's CLI list has no
`pr` verbs. Chunk 5 wires `harness pr status/watch/…`. Same
unused-until-next-chunk status as `label_list` (D2.10 note): both are
dispatch-normative seams for the next chunk, recorded so the no-dead-code
mandate reads them as landed-by-plan, not speculative.

### D2.15 — Typed issue normalization across the two JSON shapes

`gh/issues.py` defines one frozen `Issue` dataclass
(`number, title, state, created_at, updated_at, closed_at, labels:
tuple[str, ...], milestone: str | None, body: str | None,
state_reason: str | None, url: str | None`) with `from_cli_json` (F1
field names, list/search) and `from_rest_json` (F6 field names,
`issue_get`/comments) constructors — the gh field spellings never leak
past `gh/`.

### D2.16 — The chunk-1 verb-table test is updated, not weakened

`harness/tests/test_cli.py:43-46`
(`test_verb_table_covers_the_three_foundation_verbs`) pins
`set(VERBS)` exactly. Adding the chunk's verbs necessarily changes the
set; the test is extended to pin the full new set (foundation three +
15 new verbs) — the assertion stays an exact-set pin, strictly stronger.
No other chunk-1 test changes; every test under `harness/tests/` must
stay green at every commit.

### D2.17 — Goldens: none added, none changed

The human tables of this chunk reuse chunk-1's pinned `render_table`
(`tests/test_output.py` + `tests/goldens/`); per "one behavior, one
test, lowest layer", re-pinning every new table byte-for-byte would
duplicate the renderer test. The plan therefore expects **no golden
changes** (cause: renderer unchanged; new verbs' human output exercised
as structure via `VerbOutput` rows in the CLI tests). Chunk 7's parser
sees no golden churn from this chunk.

### D2.18 — `Sleeper` home and clock use

Production `Sleeper` in `harness/sleep.py` (D2.4). No module reads the
wall clock except through the injected `Clock` (log timestamps); the
rate-limit `reset_at` is derived from the response header, not from any
clock. The client never sleeps without the injected sleeper; tests
always inject `RecordingSleeper` and assert the requested sleep
sequence.

### D2.19 — Request/temp files live under the harness home

`<harness_home>/tmp/` (Q6: mutable state outside the checkout) for
rendered bodies and `--input` request files; names keyed by the log
event id so a log line names its payload exactly; best-effort unlink
after the call; no system-temp usage (the box's TMPDIR discipline is a
cargo law, but the harness avoids /tmp regardless).

### D2.20 — Retirement bookkeeping (design §20 row 2)

Chunk 2's mechanism retires "milestone assignment as a hand edit". The
law texts that touch milestones (AGENTS §7's milestone paragraph) are
binding prose — retirement needs the operator's ruling (design §20
header), so this chunk edits no law text and notes the retirement in
the PR body; the cutover chunk (11) re-rules AGENTS §7 wholesale.

## 4. Module design (file-by-file)

```
harness/
├── src/harness/
│   ├── sleep.py                    NEW  Sleeper protocol + SystemSleeper
│   ├── errors.py                   untouched (D2.11)
│   ├── cli.py                      verb/flag/positional table + Seams fields
│   └── gh/
│       ├── __init__.py             NEW
│       ├── client.py               NEW  GhClient, classifier, retry, GhPolicy, Transport/HttpError/RateLimited
│       ├── labels.py               NEW  schema tables, validate_labels, violations, LabelSchemaViolation, AGENTS.md parser
│       ├── templates.py            NEW  template load + typed render (D2.9)
│       ├── issues.py               NEW  Issue, reads, guarded writes, similarity, marker, PossibleDuplicate
│       ├── milestones.py           NEW  Milestone, REST verbs, issue_milestone_set, MilestoneNotFound
│       └── pulls.py                NEW  Pull, Check, pull_get, pull_checks
├── src/harness/templates/gh/
│   ├── issue-body.md               NEW
│   ├── evidence-comment.md         NEW
│   └── closure-comment.md          NEW
└── tests/
    ├── conftest.py                 untouched (fixtures reused as-is)
    ├── test_errors.py              +exit codes for the new variants
    ├── test_cli.py                 verb-table test extended (D2.16)
    ├── test_sleep.py               NEW
    ├── test_gh_client.py           NEW  classification, retry, logging, redaction, properties
    ├── test_gh_labels.py           NEW  schema, validator, drift gate
    ├── test_gh_issues.py           NEW  reads + guarded writes + marker + similarity
    ├── test_gh_milestones.py       NEW  REST verbs, idempotency, assignment
    ├── test_gh_pulls.py            NEW  two typed reads
    ├── test_templates_gh.py        NEW  template rendering
    ├── test_cli_gh.py              NEW  CLI routing for the new verbs
    ├── fixtures/{__init__.py,gh_json.py}          NEW  canned wire shapes (D2.8)
    └── smoke/test_live_gh.py       NEW  HARNESS_SMOKE=1 tier
```

GhClient sketch (signatures stage 2 implements; the classifier is the
only place that looks at a `RunResult`'s streams):

```python
@dataclass(frozen=True)
class GhPolicy: ...                      # D2.4

class GhClient:
    def __init__(self, *, runner, clock, sleeper, store, policy=GhPolicy(), run_id=None): ...
    def _call(self, argv: list[str], *, write: bool) -> ParsedSuccess:   # retry loop, D2.3
    def _scan_marker(self, number: int, key: str) -> CommentRef | None   # REST comments, D2.6
```

Each gh module takes a `GhClient` and exposes pure-guarded verbs;
argv-building helpers (`*_argv(...)`) are module-level pure functions so
the property test can drive them without a client (T-1.12).

## 5. Test inventory — every behaviour, lowest layer, RED→GREEN

Conventions (binding, from AGENTS §5 / design §15): typed assertions
(`pytest.raises(ExactClass)`, dataclass field equality, exit-code
ints, `runner.calls` argv structure); no message/log/label text
assertions; the fake gh only; `fake_clock`/`RecordingSleeper` injected;
no sleeps; no wall clock. RED = the named test fails for the named
expected reason (missing module/function/variant); GREEN = minimal
implementation, then the commit. Tests are listed in implementation
order; commit boundaries in §6.

### Stage A — sleep seam
- `tests/test_sleep.py::test_system_sleeper_routes_through_injected_sink` —
  `SystemSleeper(sink)` records `sink(2.0)`; no real sleep. RED:
  `harness.sleep` missing.

### Stage B — typed error variants
- `tests/test_errors.py::test_gh_layer_variants_map_to_their_exit_codes`
  (parametrized: Transport→5, HttpError(404)→5, RateLimited→5,
  LabelSchemaViolation→3, PossibleDuplicate→3, MilestoneNotFound→3).
  RED: variants missing. (Implementation: the variants are minted
  alongside their modules; this test may be added first against stubs —
  the failing import IS the red.)

### Stage C — client core (`tests/test_gh_client.py`, fixtures first)
Fixtures: `gh_json.py` builders per D2.8; wire wrappers from F4/F5.
- T-1.1 `test_api_success_splits_headers_and_body` — `api_ok(b'{"n":1}')`
  → parsed body `{"n": 1}`, one `gh.read` event in a tmp home.
  RED: client missing.
- T-1.2 `test_http_error_is_typed_with_status_and_not_retried` —
  `api_error(404)` + rc 1 → `HttpError(404)`; exactly 1 call; 0 sleeps.
- T-1.3 `test_rate_limit_is_typed_and_not_retried` —
  `api_error(403, headers={"X-Ratelimit-Remaining": "0", "X-Ratelimit-Reset": "1798579660"})`
  → `RateLimited` with `reset_at` epoch-matching; 1 call; 0 sleeps
  (case-insensitive header lookup per F5).
- T-1.4 `test_transport_retries_bounded_then_succeeds` — 4 empties + ok →
  5 calls, sleeps `[2.0, 4.0, 8.0, 16.0]`, typed result.
- T-1.5 `test_transport_after_bound_is_typed_transport` — 5 empties →
  `Transport`, 5 calls, sleeps `[2,4,8,16]`.
- T-1.6 `test_http_5xx_retries_then_is_typed_transport` — 5×
  `api_error(502)` → `Transport`, 5 calls (retryable-then-exhausted).
- T-1.7 `test_other_4xx_is_not_retried` — `api_error(422)` →
  `HttpError(422)`, 1 call.
- T-1.8 `test_policy_constants_are_injected` — `GhPolicy(max_attempts=2,
  base_seconds=3.0)` → 2 calls, sleeps `[3.0]`.
- T-1.9 `test_every_attempt_logs_one_read_or_write_event` — write call →
  `gh.write` events only, `attempt` fields `1..n`; read call → `gh.read`.
- T-1.10 `test_logged_argv_is_redacted` — argv element containing
  `ghp_` + 30 chars → log line shows `ghp_***` (acceptance).
- T-1.11 `test_marker_key_is_deterministic_uuid5` — same
  (verb, number, payload) → same key; differing verb/number/payload →
  differing keys (D2.6).
- T-1.12 `test_every_write_argv_carries_the_pinned_repository` (hypothesis,
  the acceptance property): draws a write-verb argv builder from the
  registry + randomized number/title/labels/path inputs →
  `REPOSITORY_SLUG in argv` and no argv element equal to an alternate
  repo spelling. RED with T-1.13's registry missing.
- T-1.13 `test_no_write_function_has_a_repository_parameter` —
  `inspect.signature` over the write-verb callables registry: no
  `repo`/`repository` parameter (acceptance).
- T-1.14 `test_body_content_never_appears_in_argv` — a comment write
  whose rendered body carries a unique token: no argv element contains
  the token (bodies ride files, D2.9/D2.19).

### Stage D — label schema + drift gate (`tests/test_gh_labels.py`)
Fixtures: an embedded sample table string for parser unit cases; the
real `AGENTS.md` read for the drift pair.
- T-2.1 `test_schema_tables_match_the_design` — kind sets, optionals,
  flaky triple exactly as D2.7 (pins the code table itself). RED: module
  missing.
- T-2.2 `test_conforming_set_validates_clean` — complete five-kind set +
  both optionals → `[]`.
- T-2.3 `test_missing_and_multiple_kinds_are_typed` — drop priority →
  `MissingKind("priority")`; two category labels →
  `MultipleOfKind("category", ...)` (typed variants, acceptance).
- T-2.4 `test_unknown_label_is_typed` — `UnknownLabel("typo")`.
- T-2.5 `test_flaky_exception_is_exact` — exact triple → `[]`;
  `flaky-test` + `testing` + `p2` → `FlakyLabelSet`; bare `flaky-test` →
  `FlakyLabelSet`.
- T-2.6 `test_forbidden_combination_is_typed` — `needs-design` +
  `under-watch` → `ForbiddenCombination`.
- T-2.7 `test_agents_md_table_parser_reads_the_sample` — the embedded
  sample table parses to the five kinds with exact label sets (parser
  unit).
- T-2.8 `test_agents_md_drift_gate` — real `AGENTS.md` table ==
  `LABEL_KINDS`, prose optionals == `OPTIONAL_LABELS`, prose flaky set ==
  `FLAKY_EXCEPTION_SET`. RED first run: parser exists but MUST be shown
  red on drift — stage 2 demonstrates by temporarily editing the
  working tree's AGENTS.md table (one word, e.g. `observability` →
  `observabilityx`), running pytest (red), reverting (green), and
  quoting both runs in the commit body (acceptance item 2).

### Stage E — issue reads (`tests/test_gh_issues.py` part 1)
- T-3.1 `test_issue_list_returns_typed_issues` — canned CLI JSON →
  `Issue.from_cli_json` rows (D2.15). RED: issues module missing.
- T-3.2 `test_issue_list_failure_after_retries_is_transport`.
- T-3.3 `test_issue_search_returns_typed_issues` — canned search JSON.
- T-3.4 `test_issue_get_rest_returns_typed_issue` — canned REST JSON →
  `Issue.from_rest_json`.
- T-3.5 `test_issue_get_404_is_typed_and_not_retried` — `HttpError(404)`,
  1 call, 0 sleeps.
- T-3.6 `test_label_list_returns_typed_labels` (library verb, D2.14
  note).

### Stage F — issue writes with guards (`tests/test_gh_issues.py` part 2)
- T-3.7 `test_issue_create_refuses_on_similar_open_title` — FIXTURE:
  corpus JSON `[{"number":101,"title":"backlog: log rotation for the
  harness home"},{"number":102,"title":"backlog: log retention for the
  harness home"}]`; proposed title "backlog: log rotation in the
  harness home" → `PossibleDuplicate` with candidates `[(101, 0.75),
  (102, 0.625)]` in that order (typed, computed expectations); ZERO
  write calls (call log has the one corpus read only); one `refusal`
  event. RED: guard missing.
- T-3.8 `test_issue_create_below_threshold_creates` — dissimilar title →
  POST argv with `--input` file; created `number` parsed from canned
  response; the test reads the request file the client wrote under
  `<home>/tmp` (D2.19) and finds the marker as its first line.
- T-3.9 `test_issue_create_confirmed_proceeds` — same corpus +
  `confirm_not_duplicate=True` → 1 write call.
- T-3.10 `test_issue_create_body_is_rendered_from_template_file` —
  template file loaded from `templates/gh/issue-body.md`; rendered
  request file has the marker as line 1 and the injected values (T-1.14
  covers argv).
- T-3.11 `test_issue_close_posts_evidence_before_closing` — FIXTURE:
  script `[comments empty page, POST comment ok, PATCH close ok]`;
  assert `runner.calls` argv sequence: (1) GET `…/issues/<n>/comments`,
  (2) POST `…/issues/<n>/comments` with `--input`, (3) PATCH
  `…/issues/<n>` — order pinned exactly (acceptance). The evidence body
  file contains the marker + evidence value.
- T-3.12 `test_issue_close_replay_is_noop` — first canned comments page
  contains a body with the marker → result is the existing
  `CommentRef`; call count == 1 (the scan read); ZERO write calls
  (acceptance replay pin).
- T-3.13 `test_issue_reopen_refuses_without_new_information` — `Usage`
  (exit 4 per D2.10's guard) — library guard, no gh call at all.
- T-3.14 `test_issue_reopen_posts_information_then_reopens` — order
  pinned like T-3.11 (scan, POST comment, PATCH open).
- T-3.15 `test_issue_comment_posts_marked_body` — scan empty → POST;
  typed `CommentRef`.
- T-3.16 `test_issue_comment_replay_is_noop` — marker present → 1 read,
  0 writes.
- T-3.17 `test_issue_edit_title_only_patches_title` — PATCH file carries
  only the title.
- T-3.18 `test_issue_edit_body_replay_is_noop` — canned current body has
  the marker → 1 read (`issue_get`), 0 writes.
- T-3.19 `test_label_writes_compute_the_absolute_set` — canned current
  labels `{a,b}`: add `{c}` → PUT payload labels `{a,b,c}`; remove `{a}`
  → `{b}`; set `{x}` → `{x}`; PUT argv repo-pinned (absolute set
  semantics, design §7).
- T-3.20 `test_label_write_refuses_on_violation_with_zero_calls` —
  target set with an unknown label → `LabelSchemaViolation`; zero calls
  in `runner.calls`; refusal event (stage-3 trap (b)).
- T-3.21 `test_issue_link_posts_structured_line` — kind `blocked-by` →
  body file contains `Blocked by: #7`; POST targets issue `a` only.
- T-3.22 `test_issue_link_kind_is_closed_enum` — other kind → `Usage`.
- T-3.23 property (`hypothesis`)
  `test_similarity_is_symmetric_bounded_and_orders_candidates` —
  `0.0 ≤ sim ≤ 1.0`, symmetry, identical → 1.0, candidate sort is a
  total order independent of corpus order (design §15's pure-core
  property list).

### Stage G — milestones (`tests/test_gh_milestones.py`)
- T-4.1 `test_milestone_list_parses_and_pages` — page 1 full (per_page
  asserted in argv) + short page 2 → typed rows; paging stops at the
  short page.
- T-4.2 `test_milestone_create_is_idempotent_by_title` — THE acceptance
  fixture: scripted `[list without "pipeline-harness", POST create ok]`
  then `[list with it]` — two `milestone_create("pipeline-harness")`
  calls → exactly ONE POST argv across `runner.calls` (the fake counts
  one create for two calls); second call returns the existing number.
- T-4.3 `test_milestone_create_title_match_is_exact_after_strip` —
  `" pipeline-harness "` matches; `"Pipeline-Harness"` does not (→ POST).
- T-4.4 `test_milestone_create_argv_is_repo_pinned_rest` — POST argv
  carries the slug in the path; body file fields typed.
- T-4.5 `test_milestone_edit_patches_typed_fields` / T-4.6
  `test_milestone_close_patches_state_closed` — PATCH argv + payload.
- T-4.7 `test_issue_milestone_set_produces_edit_milestone_argv` — canned
  milestone list; assert argv ==
  `["gh","issue","edit","7","--repo","D4id4los/taskboard","--milestone","pipeline-harness"]`
  (acceptance's exact-argv pin; the name, F7).
- T-4.8 `test_issue_milestone_set_none_removes` — `--remove-milestone`.
- T-4.9 `test_issue_milestone_set_unknown_title_refuses_with_zero_writes`
  — canned list without the title → `MilestoneNotFound`; NO recorded
  argv carries a write method (zero WRITE calls, D2.2); refusal event.

### Stage H — pulls (`tests/test_gh_pulls.py`)
- T-5.1 `test_pull_get_returns_typed_pull` — canned `pr view` JSON with
  the pr-watch field set.
- T-5.2 `test_pull_checks_returns_typed_checks` — canned checks JSON.
- T-5.3 `test_pull_read_failure_after_retries_is_transport` — no
  empty-list conflation (deliberate divergence from pr-watch.sh's
  treat-failure-as-empty-`[]` at scripts/pr-watch.sh:104-106, recorded:
  the harness reports could-not-check instead of an empty check set,
  per the lane-watch law).

### Stage I — templates (`tests/test_templates_gh.py`)
- T-6.1 `test_issue_body_template_renders_marker_and_fields` — rendered
  file: line 1 is the marker, injected summary/proposed/origin values
  present (structural; not heading-text assertions).
- T-6.2 `test_evidence_template_renders_marker_and_evidence`.
- T-6.3 `test_closure_template_renders_pr_fields`.

### Stage J — CLI wiring (`tests/test_cli_gh.py`; `test_cli.py` update)
- T-7.1 `test_verb_table_covers_foundation_and_chunk2_verbs` — the
  extended exact-set pin (D2.16; edits the chunk-1 test in place).
- T-7.2 `test_issue_search_json_envelope_and_rows` — schema
  `harness/issue/search`, `v` 1, typed rows; query positional.
- T-7.3 `test_issue_show_json_envelope` — canned REST; `harness/issue/show`.
- T-7.4 `test_labels_check_exit_trio` (parametrized 0/1/5, acceptance) —
  conforming scripted issue → 0; violating issue → 1; transport script →
  5. Seams carry the injected sleeper (no sleep in the 5 case —
  `max_attempts=1` is not injectable at CLI level; the retry script is
  five transport results so the sleeps are recorded, not slept).
- T-7.5 `test_issue_write_verbs_route_and_render` (parametrized over
  create/close/reopen/comment/edit/label-add/label-remove/label-set/
  link/milestone-set with minimal scripts) — exit 0 + schema envelope
  per verb; guards surface as exit 3/4 through `main`.
- T-7.6 `test_milestone_verbs_route` — list/create/edit/close parse and
  render (create twice over the idempotent script → exit 0 twice).
- T-7.7 `test_milestone_set_none_token_clears` — positional `none`.
- T-7.8 `test_missing_required_flags_are_usage_exit_4` — create without
  `--title`, edit without `--title/--body-file`, link without `--kind`,
  labels check without number/`--all` (D2.10 guards).

### Stage K — live smoke tier (never CI)
- `tests/smoke/test_live_gh.py::test_live_issue_search_returns_rows`,
  `::test_live_labels_check_runs` — module skips unless
  `HARNESS_SMOKE=1` (design §15; acceptance's live smoke). Asserts
  structure only (JSON envelope key present; exit code in {0,1}).

### RED→GREEN ordering rule
Each stage runs before the next: the named test is written first, fails
for the missing-seam reason, then the module/behaviour lands and the
whole suite is green before the commit (every commit stands alone —
rebase-merge hygiene). No test is weakened at any step; the two
chunk-1-adjacent edits (T-7.1's extension, T-B's table growth in
`test_errors.py`) are strengthenings recorded in D2.16/D2.11.

## 6. Commit sequence (stage 2; `<type>(harness): … (#2384)` + body)

1. `feat(harness): the sleeper seam` — sleep.py + T-0.
2. `feat(harness): gh-layer typed errors and their exit codes` —
   variant stubs + T-B.
3. `feat(harness): the gh client: carrier, classification, retry, logging` —
   client.py + GhPolicy + fixtures/gh_json.py + T-1.1–1.11.
4. `test(harness): the write argv property and repo-pinning pins` —
   T-1.12–1.14 (property + registry + signatures; the registry lands
   with the write verbs' argv builders, so this commit lands the
   builders' pure layer).
5. `feat(harness): the label schema, validator, and the AGENTS.md drift gate` —
   labels.py + T-2.1–2.8; body quotes the red-on-one-word-edit
   demonstration (acceptance).
6. `feat(harness): issue read verbs` — issues.py reads + T-3.1–3.6.
7. `feat(harness): issue write verbs with guards and markers` —
   writes + templates.py + T-3.7–3.23.
8. `feat(harness): the milestone verbs` — milestones.py + T-4.1–4.9.
9. `feat(harness): pull read verbs` — pulls.py + T-5.1–5.3.
10. `feat(harness): the gh body templates` — templates/gh/*.md + T-6.1–6.3.
11. `feat(harness): the chunk-2 CLI verbs` — cli.py wiring +
    test_cli.py extension + T-7.1–7.8 + smoke tier.
12. `docs(harness): the GitHub layer README section` — README.md.

Gates between commits, from `harness/`: `uv run ruff check .`,
`uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`
(dispatch §1 shared execution model item 7 — foreground is fine). No
Rust-relevant path is ever staged; no cargo command is needed at all
in this chunk.

## 7. Risks

- **R1 — gh wire-format drift**: the classifier parses `--include`'s
  status-line/header layout (F4/F5). A future gh changing the layout
  breaks classification loudly (tests pin our parser against the
  canned wire shapes, and the smoke tier exercises the real gh).
  Accepted: it is the design's chosen structural seam.
- **R2 — auth failures**: unmeasured (cannot be probed without
  touching credentials); expected exit ≠ 0 with empty stdout →
  Transport → 5 retries → exit 5. Honest but slow (~30 s); the operator
  sees could-not-check, never a misclassification.
- **R3 — `--milestone <name>` semantics**: gh matches the name its own
  way (F7 documents "by name"); we resolve exact-after-strip first, so
  gh only ever sees a verified name. A gh-side name mismatch after our
  match is theoretically possible (Unicode normalization); typed
  failure surfaces, no silent wrong assignment.
- **R4 — corpus growth**: >1000 open issues would trip the corpus cap
  and refuse create (exit 5) rather than search partially. The cap is
  configuration; recorded consequence (D2.5).
- **R5 — positional fake scripting couples tests to call order**: the
  marker-replay and idempotency tests encode state transitions
  positionally. If chunk 3's flows need shared mutable fake state, that
  chunk adds `stateful_gh.py` (D2.8).
- **R6 — live smoke exits 1 legitimately** (`labels check --all` on a
  repo with violations): the smoke test asserts the envelope, not green.
  The operator's post-merge check reads the violations, which is the
  verb working.

## 8. Out-of-scope findings (backlog)

- **#2403** — `backlog: harness issue_link — also set native
  blocked-by/blocking relationships beside the comment-line contract`
  (labels: backlog, dx, p3, effort:low, scope:existing). Measured F7:
  gh 2.102 ships native relationship flags and `blockedBy`/`blocking`
  JSON fields; the design's comment-line contract stands for chunk 2/3
  (fact-20 fallback), the issue records the structured alternative for
  a later round. No pre-existing issue found (searches for
  "blocked-by relationship", "native issue relationships harness",
  "duplicate detection title similarity" all empty).

## 9. Bookkeeping

- Design §20 row 2 (this chunk): mechanism = the milestone verbs; law
  text retirement deferred to the operator's cutover re-rule (D2.20).
- Stage prompts: dispatch plan §3, prompts 2.1–2.3 (lines 423–503) —
  verbatim, unchanged by this plan.
- This plan binds stage 2; deviations need a recorded reason in the
  stage-2 report per prompt 2.2 item 1.
