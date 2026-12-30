# [Plan] Harness chunk 7 — LLM layer, proposals, prompt assembly, hand-off block (`dx/harness-llm-prompts`, #2389)

Stage-1 plan for dispatch chunk 7 of the pipeline-harness implementation
plan (`.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
§8 — the stage prompts live there verbatim and are cited, not rewritten;
§1 carries the shared execution model and the hand-off-block law).
Normative origin: design plan
`.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` §12 (this
chunk, under P10), §1 facts 5, 6, 15, 22, 24, §3 (P1–P9), §4 (layout,
module law, D2's dependency law), §15 (testing strategy), §16 (secrets),
§17 Q3 (the documentation check). Worktree:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-llm-prompts`,
branched off fetched `origin/main` (chunks 1–6's modules present; chunk 3's
store and ranking are the dossier's source).

## 0. Scope and deliverable

Chunk 7 delivers, per dispatch §8 "Covers":

1. `harness/src/harness/llm/` — `providers.py` (the provider
   configuration seam), `client.py` (the `ChatClient` protocol and its
   types), `http_backend.py` (standard-library HTTP, LMStudio),
   `runner_backend.py` (zcode-cli / opencode run), `structured.py`
   (`ask_typed`).
2. The capability probe (`harness llm probe`; spike S3) and its report.
3. `harness/src/harness/planning/` — `proposal.py` (the proposal
   dataclasses and the structural validator), `propose.py` (the dossier,
   the loop, the verb's library half).
4. `harness/src/harness/prompts/` — `dispatch_plan.py` (the parser),
   `discipline.py` (the template loader and citation check),
   `assemble.py` (`build_prompt`); `templates/prompts/discipline.md`,
   `templates/prompts/propose.md`, `templates/prompts/fixup.md`.
5. `harness/src/harness/dispatch/report_block.py` — the stage hand-off
   block parser.
6. The package's single runtime dependency: PyYAML, landed here and only
   here; `uv.lock` refreshed in the same commit.
7. CLI wiring for `llm probe`, `plan propose`, `prompt build`, and one
   added verb `prompt parse-report` (D16).

**Explicit non-goals** (dispatch §8): no agent is spawned (chunk 8); a
proposal never becomes a dispatch plan and never writes to GitHub; no
credential is read from any store; no unbounded retry; no
credential-store path appears anywhere in `src/`; the harness never
holds or sends the z.ai Coding Plan key (design fact 22, P10).

## 1. Recorded facts (anchored, read on this worktree)

- **Seams already exist**: `SubprocessRunner`
  (`harness/src/harness/runner.py:36`, `RealRunner`/`FakeRunner`),
  `Clock` (`clock.py:13`, `FrozenClock`), `Sleeper` (`sleep.py:15`,
  `RecordingSleeper` in `tests/conftest.py:33`), `EventStore`/`append`
  (`logstore.py:118`, `logstore.py:154` — the >4 KiB payload spill at
  `logstore.py:28`), the redaction table (`output.py:24`), the exit-code
  contract (`errors.py:14`), the retry idiom (`gh/client.py:263`
  `_retry`, policy `gh/client.py:66`), the declarative verb table
  (`cli.py:124` `VerbSpec`, merged at `cli.py:1231`), the template
  loader idiom (`gh/templates.py:18` `load`).
- **The dossier's source**: `issues/store.py:398`
  `open_issues_with_look` (yields `StoredIssue` + next-look), the pure
  ranking `issues/rank.py:120` `rank` with `TIER_ORDER` (`rank.py:30`)
  and `sort_key` (`rank.py:130`), the due listing `issues/due.py`
  `due_rows` (used by `cli.py:595`).
- **Tests that must not break**: every file under `harness/tests/`. Two
  pins extend in place, never weaken: the exact-set verb-table pin
  (`tests/test_cli.py::test_verb_table_covers_foundation_and_chunk2_verbs`)
  and the module-law AST scan
  (`tests/test_cli.py:119`
  `test_cli_module_imports_no_subprocess` — `cli.py` must never import
  `subprocess` directly; importing `harness.runner` through the llm
  factory is the existing pattern, `cli.py:70`).
- **The hand-off-block law**: dispatch plan §1 lines 212–219 — the
  block is data, chunk 7's parser is tested against the real blocks of
  chunks 1–6. The dispatcher placed 14 real message files under
  `/var/tmp/harness-stage-reports/` with a README recording provenance
  and two corpus facts: `tests_added` renders as an integer in every
  block where it is a count (stage 1: `0`, stage 2: `103`, stage 3:
  `4`), and `passed`/`failed` are `null` for non-test gates. Commit
  list entries carry trailing ` # comment` annotations (chunk-6 stage 2
  and 3), which YAML itself drops as comments.
- **The parser fixtures are the template and the live plan**:
  `.artifacts/templates/dispatch-plan.md` carries 2 chunk headings
  (`## 2. Chunk 1 — <name> (`` `<branch>` ``)` and the `## 3. Chunk 2`
  stub with no body), 3 prompts (1.1–1.3), 0 evidence markers, and
  guidance comments at the top. The repository's own dispatch plan has
  11 chunk headings (`## 8. Chunk 7 — … (dx/harness-llm-prompts, #2389)`
  form: branch in backticks, issue optional), 33 prompts
  (`**Prompt N.M (role):**` in ```text fences), 11
  `<<<EVIDENCE`/`EVIDENCE>>>` pairs.
- **Two stale sentences in the dispatch plan** (recorded here so stage 3
  does not count them as findings): §1 line 210 says "chunk 7 adds the
  two the design names" of runtime dependencies, but design §4 D2 and
  dispatch §8 item 7 both say ONE (PyYAML; the HTTP backend is standard
  library) — one it is. §8's acceptance list says the parser asserts
  "ten chunks, thirty prompts" while stage-3 trap (g) (line 1159) says
  "eleven chunks and thirty-three prompts" — the live plan measures 11
  and 33, so 11/33 is the assertion.
- **z.ai endpoints** (design fact 22): Coding Plan endpoints are
  `https://api.z.ai/api/coding/paas/v4`, `https://api.z.ai/api/anthropic`,
  `https://api.z.ai/api/v1`; the terms limit the plan to supported
  tools. Design §12 names exactly two refused forms for the HTTP
  backend: `/api/coding/` and `/api/anthropic` (the `/api/v1` Responses
  endpoint is deliberately not refused — a plain `/v1` suffix is the
  local LMStudio spelling; recorded in D6).
- **This box** (design fact 24): opencode has a configured `lmstudio`
  provider and no z.ai provider; the LMStudio server is expected at
  `http://127.0.0.1:1234/v1` (design §12). A runner configured for GLM
  is an operator action inside the supported tool (`opencode auth
  login`), never a reason to take a key.

## 2. Decisions (each binding; a stage-2 deviation needs a recorded reason)

### D1 — Module layout (new files only, no existing module moves)

```
harness/src/harness/llm/__init__.py        (empty)
harness/src/harness/llm/providers.py       config load + client factory (the llm seam)
harness/src/harness/llm/client.py          Message, TokenUsage, Completion, ChatClient, LlmPolicy
harness/src/harness/llm/http_backend.py    HttpBackend + HttpPoster seam + RealHttpPoster
harness/src/harness/llm/runner_backend.py  RunnerBackend + RunnerSpec
harness/src/harness/llm/structured.py      extract_json, ask_typed, render_violations
harness/src/harness/planning/__init__.py
harness/src/harness/planning/proposal.py   ProposedChunk, ChunkProposal, from_mapping, validate_proposal
harness/src/harness/planning/propose.py    build_dossier, plan_propose, the .md/.json renderers
harness/src/harness/prompts/__init__.py
harness/src/harness/prompts/dispatch_plan.py  parse_dispatch_plan + types
harness/src/harness/prompts/discipline.py  render_discipline + the citation check
harness/src/harness/prompts/assemble.py    build_prompt + Prompt/PromptPart
harness/src/harness/dispatch/__init__.py
harness/src/harness/dispatch/report_block.py  parse_stage_report + StageReport + ReportBlockError
harness/src/harness/templates/prompts/discipline.md
harness/src/harness/templates/prompts/propose.md
harness/src/harness/templates/prompts/fixup.md
harness/tests/fixtures/stage-reports/chunk-*.md   (14 files, copied byte-identical)
```

`templates/prompts/` sits beside chunk 2's `templates/gh/` and is loaded
the same way (`gh/templates.py:18` idiom: a missing file fails loudly).
Module law (design §4): the parsers and the validator are pure; the
backends never import `gh/` or `issues/`; `cli.py` constructs clients
only through `llm.providers` (the factory), so the AST pin
(`tests/test_cli.py:119`) keeps holding.

### D2 — The `ChatClient` protocol and its types

Design §12's signature, extended by one keyword-only parameter so the
`json_schema` rung is reachable (recorded extension; the design
two-keyword spelling keeps working unchanged):

```python
@dataclass(frozen=True)
class Message:
    role: str   # "system" | "user" | "assistant"
    content: str

@dataclass(frozen=True)
class TokenUsage:
    prompt_tokens: int | None       # None = the backend did not return it
    completion_tokens: int | None
    total_tokens: int | None

@dataclass(frozen=True)
class Completion:
    text: str
    usage: TokenUsage | None        # None = the backend returned no usage object
    finish_reason: str | None

class ChatClient(Protocol):
    def complete(self, messages: Sequence[Message], *, model: str,
                 json_mode: bool = False,
                 response_schema: Mapping[str, object] | None = None) -> Completion: ...

@dataclass(frozen=True)
class LlmPolicy:                    # the gh/client.py:66 shape, llm-tuned
    max_attempts: int = 5
    base_seconds: float = 2.0
    timeout_seconds: float = 120.0
```

`json_mode=True` maps to the `json_object` rung; `response_schema` given
maps to the `json_schema` rung and implies `json_mode`. The fake lives in
`tests/fixtures/chat_client.py` (`FakeChatClient`: replays scripted
`Completion`/error values in order, records every `(messages, model,
json_mode, response_schema)` call — the `FakeRunner` pattern,
`runner.py:62`).

### D3 — The HTTP backend and the standard-library request

`HttpPoster` seam (Protocol): `post(url, body_bytes, headers,
timeout_seconds) -> HttpReply(status, body_bytes)`; `RealHttpPoster`
uses `urllib.request` (stdlib — the D2 dependency law; the only network
code in the package). `HttpBackend(poster, config, clock, sleeper,
store, policy=LlmPolicy(), run_id=None)`:

- **The Coding Plan refusal is construction-time**: the constructor
  raises `CodingPlanEndpointRefused(HarnessError, exit 3)` when
  `base_url` contains `/api/coding/` or `/api/anthropic` (D6), before
  any transport object is created — refusal by construction, pinned per
  form.
- Request: `POST {base_url}/chat/completions`, `Content-Type:
  application/json`, body `{"model", "messages": [{"role",
  "content"}, …]}` plus `{"response_format": {"type": "json_object"}}`
  when `json_mode`, or `{"response_format": {"type": "json_schema",
  "json_schema": {"name": <schema name>, "schema": <mapping>}}}` when
  `response_schema` is given. No tool-call request is built by the
  client — the tool rung is probe-only evidence (D16), the client uses
  the highest verified *response-format* rung.
- Auth: `Authorization: Bearer <key>` only when the configured key is
  non-empty (LMStudio needs none). The key comes from `config.toml`'s
  `key_file` (D7), read by `providers.py` only, never logged (the
  redaction table `output.py:24` is the backstop; the event payload
  never carries it).
- Retry: transport errors (`OSError`, timeout) and HTTP 5xx back off
  `base * 2**(attempt-1)` through the injected `Sleeper`, `max_attempts`
  total, then `Transport` (the `gh/client.py:263` idiom); 4xx is typed
  `LlmHttpError(status)` and never retried; unparsable response JSON is
  `Transport`.
- Parse: `choices[0].message.content` → `text`;
  `choices[0].finish_reason` → `finish_reason`; `usage` present →
  `TokenUsage` with only the integer fields the object carries
  (`prompt_tokens`/`completion_tokens`/`total_tokens`; absent or null →
  `None`); no `usage` key → `usage=None`.
- Logging: every attempt appends one `EventKind.LLM_CALL` event
  (`logstore.py:31`, actor `"harness"`, data: `backend`, `model`,
  `attempt`, `json_mode`, `outcome`, `finish_reason`, `usage` object or
  `null`) with the `{"messages", "response_text"}` payload — over 4 KiB
  it spills to a file automatically (`logstore.py:28,172-180`), which
  satisfies design §12's "prompt and output files" without a second
  write path.

### D4 — The runner backend (the supported tools)

`RunnerBackend(runner: SubprocessRunner, spec: RunnerSpec, clock,
sleeper, store, policy, run_id)`:

```python
@dataclass(frozen=True)
class RunnerSpec:
    command: str                      # e.g. "opencode", "zcode-cli"
    argv_prefix: tuple[str, ...]      # e.g. ("run", "--format", "json")
    argv_suffix: tuple[str, ...]      # e.g. ("--output-format", "json")
    text_key: str                     # top-level key carrying the final text
    usage_key: str | None             # top-level key carrying usage, if any
    models: tuple[str, ...]           # the models this spec may serve
```

- argv = `[command, *argv_prefix, prompt, *argv_suffix]` — a list, one
  element per token (the runner seam's law, `runner.py:1`); opencode
  takes the prompt as its trailing positional (design fact 5),
  zcode-cli takes it after `--prompt` (design fact 6). Never a shell
  string.
- Output parse: stdout must parse as one JSON object (zcode-cli's
  documented `--output-format json` shape, fact 6) or as JSON-lines (the
  last parsable line wins — opencode emits event lines; the exact shape
  is S2/S3 evidence, the parser is tolerant by configuration, not by
  guessing); `text_key` extracts the final text, `usage_key` the usage
  object (same lenient field mapping as D3). Nonzero exit, unparsable
  stdout, or a missing `text_key` → typed `RunnerFailure` (a `Transport`
  subclass); `text_key` absent from the document → `RunnerFailure`.
- `OSError` from the runner (binary not startable) →
  `ProviderUnavailable` (D15), never retried, no network call.
- The shipped default specs (in `providers.py`, overridable from
  `config.toml`) carry the argv shapes from design facts 5/6 and
  `text_key`/`usage_key` values marked documented-contract defaults; the
  live probe report is their verification, and a corrected spelling is
  a `config.toml` edit, never a code edit.

### D5 — PyYAML, the single runtime dependency

`pyproject.toml` `[project] dependencies` gains exactly
`pyyaml==<version resolved by uv at implementation time>` (exact pin,
parity with the dev pins of chunk 1 — `harness/pyproject.toml` dev
group precedent), via `uv add` in the same commit that first imports it
(`dispatch/report_block.py`), `uv.lock` refreshed in that commit.
Nothing else joins the dependency set: config parsing is stdlib
`tomllib` (3.12 floor), HTTP is stdlib `urllib`, rendering is
`str.format` (the `gh/templates.py` precedent). The dispatch §1 line
210 "the two the design names" is stale (§1, recorded fact); one it is.

### D6 — The Coding Plan endpoint rule

`CodingPlanEndpointRefused(HarnessError, exit_code = ExitCode.REFUSED)`
carries `detail = {"base_url": <the refused url>}`. The check is a
substring test over `base_url` for the two design-named markers
(`/api/coding/`, `/api/anthropic`), applied in the `HttpBackend`
constructor and in the `providers.py` factory (so a misconfigured
`config.toml` fails at load, not at first call). The z.ai Responses
endpoint `/api/v1` is deliberately not refused: `/v1` is also the
LMStudio suffix, and the design names exactly two refused forms
(design §12; fact 22's third endpoint recorded as considered-and-excluded).
No other z.ai host knowledge exists in the package; no code path reads
a z.ai credential (grep-clean per stage-3 trap (a)).

### D7 — The provider configuration file

`<harness_home>/config.toml` (never committed; `harness_home` is
`config.py:46`), parsed with stdlib `tomllib`:

```toml
version = 1

[http]
base_url = "http://127.0.0.1:1234/v1"   # LMStudio; no key needed
model  = "qwen/qwen3-coder-30b"          # the client's default model
key_file = ""                            # optional; absolute path, mode 0600
timeout_seconds = 120

[[http.models]]                          # repeated: the probe's HTTP targets
name = "qwen/qwen3-coder-30b"

[runner.opencode]                        # table per runner backend
argv_prefix = ["run", "--format", "json"]
argv_suffix = []
text_key  = "text"                       # documented-contract default; probe verifies
usage_key = ""
models    = ["lmstudio/qwen/qwen3-coder-30b"]

[runner.zcode-cli]
argv_prefix = ["--prompt"]
argv_suffix = ["--output-format", "json"]
text_key  = "result"
usage_key = "usage"
models    = []
```

`load_provider_config(env) -> ProviderConfig` (over `harness_home`):
absent file → empty config (every backend unconfigured); `version != 1`
→ typed `ConfigUnsupported`; a malformed table → `ConfigInvalid` (both
`HarnessError`, exit 5). `key_file` non-empty → the file must exist
with mode 0600, else `Refused` (design §16's "mode 0600" as a guard);
content is stripped and passed to the backend only. The format is
documented in `providers.py`'s docstring; no example file is committed.

### D8 — `ask_typed`: extraction, construction, feedback, bound

`llm/structured.py`, pure over an injected `ChatClient`:

```python
def extract_json(text: str) -> object          # raises ExtractionFailed (typed)
def ask_typed(client, prompt, *, model, construct, validator,
              attempts: int = 2,
              response_schema: Mapping[str, object] | None = None
              ) -> object | Rejected           # typed at the call site via construct
@dataclass(frozen=True)
class AttemptRecord:
    attempt: int
    violations: tuple[str, ...]      # violation kind names, in validator order
    construction_failed: bool
@dataclass(frozen=True)
class Rejected:
    attempts: tuple[AttemptRecord, ...]
```

- **Extraction order**: a fenced block whose info string is `json`;
  else the first fenced block of ≥3 backticks; else the first balanced
  `{…}` object (brace counting that honours string literals and
  escapes); `json.loads` the captured span; failure →
  `ExtractionFailed` (a `Transport` subclass — the model produced no
  structured artifact).
- **Typed construction**: `construct` is the caller's
  `Mapping -> T` constructor (`proposal.py`'s `from_mapping` for this
  chunk); any exception it raises becomes `ConstructionFailed` recorded
  on the attempt — never an escape.
- **Validation**: `validator(T) -> Sequence[<violation>]` (typed
  dataclasses, `kind`-named); violations render through
  `render_violations(violations) -> str` — one numbered line per
  violation, `"<kind>: <field>=<value>"` fields from the dataclass
  (`dataclasses.asdict`), the same document shape the CLI renders
  (`cli.py:198` `_finding_document` idiom).
- **Feedback format** (the retry contract): the second and later user
  messages are the original prompt, then a fixed
  `<<<VIOLATIONS`/`VIOLATIONS>>>` marker pair containing
  `render_violations` output, then the fixed sentence directing a
  JSON-only reply. `ask_typed` tests assert the second call's prompt
  equals first prompt + this composed block (equality against the same
  pure functions — no hand-written strings in tests).
- **Bound**: `DEFAULT_ATTEMPTS = 2`, `MAX_ATTEMPTS = 4`; `attempts`
  outside `1..MAX_ATTEMPTS` → `Usage` before any client call (there is
  no unbounded loop; the fake-client test pins calls ≤ attempts).
- Logging: the client logs each `llm.call` (D3/D4); `ask_typed` adds
  nothing — the `Rejected` result carries every attempt and the caller
  logs the give-up as a `refusal` event (the `gh/client.py:250`
  `log_refusal` idiom) at the verb layer.

### D9 — The proposal dataclasses, the validator, the bounds

`planning/proposal.py` — frozen dataclasses:

```python
@dataclass(frozen=True)
class ProposedChunk:
    id: str
    title: str
    kind: str                       # one of the seven commit types (docs/coding_guidelines.org §7)
    issues: tuple[int, ...]
    depends_on: tuple[str, ...]
    effort: str                     # low | medium | high
    risks: str
    acceptance: tuple[str, ...]
    ux_journey: str | None          # path of the accepted journey plan, or None

@dataclass(frozen=True)
class ChunkProposal:
    chunks: tuple[ProposedChunk, ...]
    notes: str
```

`from_mapping(mapping) -> ChunkProposal` raises `TypeError`/`ValueError`
naturally (D8's construction failure path); a chunk whose `kind` is
outside the seven types or whose `effort` is outside the three is a
construction error, not a validator violation (shape vs semantics).

`validate_proposal(proposal, *, known: Mapping[int, IssueFacts]) ->
tuple[<violation>, ...]` where `IssueFacts(number, labels)` — one
variant per design §12 row:

| Variant | Fields | Fires when |
|---|---|---|
| `UnknownIssue` | number | a proposed issue is not in `known` |
| `IssueReuse` | number, chunk_ids | one issue in ≥ 2 chunks |
| `EmptyChunk` | chunk_id | `issues` empty |
| `ChunkTooLarge` | chunk_id, count, limit | `len(issues) > MAX_CHUNK_ISSUES` |
| `UnknownDependency` | chunk_id, dependency | `depends_on` names no listed chunk id |
| `DependencyCycle` | chunk_ids | the dependency graph is not a DAG (reported cycle members) |
| `RuledOutIssue` | number, label | the issue carries `needs-design` or `blocked-upstream` |
| `MissingUxJourney` | chunk_id | `kind == "feat"` and `ux_journey` is None (AGENTS §7's law: user-visible work needs an accepted journey; `feat` is the user-visible kind — the recorded mapping) |
| `OrderNotTopological` | position, chunk_id, depends_on | a listed chunk depends on a chunk listed after it (a valid DAG in the wrong order) |

Bounds (the "dossier's size bounds", recorded): input side
`MAX_DOSSIER_ISSUES = 60`, `MAX_DOSSIER_BODY_CHARS = 2000` (excerpts
truncate with a recorded `body_truncated` flag); output side
`MAX_PROPOSED_CHUNKS = 15` (more proposed chunks than the bound is
`ProposalTooLarge(chunk_count, limit)` — a tenth variant),
`MAX_CHUNK_ISSUES = 8`. All five are module constants in
`proposal.py`, pinned by tests, tuned by editing the constant only.

### D10 — The dossier and the propose loop

`planning/propose.py`:

- `build_dossier(conn, *, now, milestone_order, limit=MAX_DOSSIER_ISSUES)
  -> Dossier(entries)`: rank every open row via
  `issues/rank.py:120` over `issues/store.py:398`, take actionable
  entries first in rank order, then the remaining tiers, then
  `issues/due.py` `due_rows` entries not already included (dedupe by
  number); each entry carries number, title, labels, tier, due flag,
  next_look_at, and the body excerpt (`MAX_DOSSIER_BODY_CHARS`,
  `body_truncated` flag). Pure over the store connection + injected
  `now` — no `gh` call (P6: the store is the cache; the operator syncs
  first; `--refresh` is not offered here — reading live would add a
  network path to a verb whose contract is local judgement support;
  recorded).
- `plan_propose(client, conn, *, now, milestone_order, out_json, out_md,
  config, store_home, run_id=None) -> ProposeResult(proposal,
  written_json, written_md)`: build dossier → render the prompt from
  `templates/prompts/propose.md` (`str.format` over the dossier's
  sections, `gh/templates.py` idiom) → `ask_typed` with
  `ChunkProposal.from_mapping` and `validate_proposal` over the
  dossier's own issue facts → on `Rejected` return it (the verb maps it
  to exit 5) → on success write `<out>.json` (envelope
  `harness/plan/propose`, `v: 1`, the proposal document + the dossier
  summary it was built from) and `<out>.md` (the chunk table + numbered
  ruling questions, D17).
- **Never a dispatch plan**: an `--out` path whose basename ends
  `-dispatch-plan.md` is `Usage`-refused before anything runs (the
  acceptance clause as a guard); the function takes no `GhClient` at
  all — its signature cannot call a write verb.
- Numbered ruling questions: one per proposed chunk, rendered from the
  proposal's own fields (`id`, `title`, `risks`, `issues`) by the pure
  renderer — the operator answers them; the proposal is input to
  acceptance, never a dispatch plan (AGENTS §7; design §12).

### D11 — The dispatch-plan parser grammar

`prompts/dispatch_plan.py` — `parse_dispatch_plan(text) ->
ParsedDispatchPlan | PlanParseError` (a typed union return, no
exceptions for input shape — the `markers.py`/report-block posture):

- **Chunk heading**: `^## (\d+)\. Chunk (\d+) — (.+)$` (em-dash
  required; the section number `\d+` is captured but unused). The tail
  must contain a backticked branch token `` `<branch>` `` (first
  backtick group); an optional trailing `#(\d+)` is the issue number.
  A `## N. Chunk` line whose tail has no backticked branch →
  `MalformedHeading(line)`.
- **Prompt label**: `^\*\*Prompt (\d+)\.(\d+) \(([a-z][a-z-]*)\):\*\*$`
  — chunk number, stage number, role word (planning/implementation/
  review today; the role is captured, not enumerated — the template's
  own header line allows execution/research plans).
- **Fences of three or four backticks**: the prompt body is the first
  fence line after its label matching `^(`{3,})([a-z]*)\s*$`; the body
  ends at the next line matching `^(`{3,})\s*$` whose run is **at
  least as long** as the opener's — so a ```` ```` ```` outer fence
  wraps a body containing ``` inner fences (the escape hatch for
  prompts that embed fenced code; the current corpus has none, the
  grammar carries it, and a synthetic fixture pins it). An opener with
  no closer before EOF → `UnclosedFence(label)`. The body is the
  between-lines joined verbatim (no dedent, no strip beyond the
  trailing newline of the last body line).
- **Covers / Acceptance**: within a chunk's section (its heading up to
  the next `## ` heading), the `- **Covers**…` and `- **Acceptance**…`
  bullets' blocks are captured as raw line tuples (continuation lines
  until the next top-level bullet, `**Prompt` label, or heading). The
  parser does not interpret their items; the drift gate uses counts.
- **Evidence markers**: lines exactly `<<<EVIDENCE` and `EVIDENCE>>>`;
  each opener pairs with the next closer; the inner text is captured
  (stripped). Unclosed opener or closer without opener →
  `MalformedEvidenceMarker(line)`.
- **Document**: `ParsedDispatchPlan(title, chunks, prompts,
  evidence_slots)` with `ParsedChunk(number, branch, issue_number,
  covers_lines, acceptance_lines)` and `ParsedPrompt(chunk, stage,
  role, body)`; prompts sort by (chunk, stage). Duplicate
  `(chunk, stage)` label → `DuplicatePromptLabel(label)`; a document
  with zero chunk headings → `NoChunkHeadings`.
- **Fixtures are live files** (the drift gate works in both
  directions): the test reads `.artifacts/templates/dispatch-plan.md`
  and `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
  from the repo root (`Path(__file__).resolve().parents[2]`), both
  committed — when Q1's extraction round moves the harness, this test
  moves its fixture paths with it (recorded here so stage 3 does not
  read it as a defect). Template counts pinned: 2 chunk headings, 3
  prompts (1.1/1.2/1.3, roles planning/implementation/review), 0
  evidence markers, chunk 1 carries Covers and Acceptance, the `## 3.
  Chunk 2` stub parses with empty covers/acceptance/prompts. Real-plan
  counts pinned: **11 chunks, 33 prompts, 11 evidence markers** (the
  stage-3 trap (g) wording and the measured truth; §8 acceptance's
  "ten chunks, thirty prompts" is the stale sentence recorded in §1).

### D12 — The discipline template and its citation test

`templates/prompts/discipline.md` is the single source of the
restated discipline (design §12; §20 row 7 — chunk 7 retires "stage
prompts restate this discipline verbatim" as a hand-written duty).
Skeleton (sections in order; each carries `[src: …]` annotations in the
`stage-digest-check.sh` idiom):

1. `## Where you work` — the worktree/branch line + the cwd-trap and
   scratch-in-/var/tmp rules. `[src: docs/agent_dispatch.org §6]`
2. `## Long-command discipline` — the dispatch plan §1's seven items,
   copied verbatim from §1 lines 107–146 (they are the shared execution
   model's own words, adapted only where item 7 already spells the
   harness gates). `[src: docs/agent_dispatch.org §2]`
3. `## Scope split` — stage 2 does not push/open a PR; stage 3's scope
   ends at PR-open; the dispatcher owns CI watch, merge on green,
   teardown, closures. `[src: docs/agent_dispatch.org §2]` `[src:
   AGENTS.md §8]`
4. `## Backlog duty` — the standing authorization, "no push" governs
   git refs only. `[src: AGENTS.md §7]`
5. `## Report contract` — the hand-off block's field list, verbatim
   from design §12 / dispatch §1 lines 212–219. `[src:
   docs/agent_dispatch.org §3]` (the evidence-handoff law the block
   feeds).

`render_discipline() -> str` loads and returns the template text (no
substitution — the assembler wraps it in markers). The citation test
(`tests/test_prompts_discipline.py`) ports `stage-digest-check.sh:46-63`
to Python: every `[src: <file> §<n>]` annotation must name an existing
file and an existing top-level section (`.org` files `* n. `; `.md`
files `## n. `); additionally every `## ` section of the template must
carry at least one annotation, and the seven-item list must number
exactly 7 — the template carries no rule the law files do not state
(stage-3 trap (h)).

### D13 — The assembled prompt and its section markers

`prompts/assemble.py`:

```python
def build_prompt(plan: ParsedDispatchPlan, *, chunk: int, stage: int,
                 evidence: str | None = None, landed: str | None = None,
                 bundle: str | None = None,
                 discipline: str | None = None) -> Prompt
@dataclass(frozen=True)
class PromptPart:
    kind: str          # DISCIPLINE | CHUNK_PROMPT | EVIDENCE | LANDED_STATE | FAILURE_BUNDLE
    text: str
@dataclass(frozen=True)
class Prompt:
    text: str
    parts: tuple[PromptPart, ...]
```

- Part order is fixed: DISCIPLINE, CHUNK_PROMPT, then the dynamic
  sections in the fixed order EVIDENCE, LANDED_STATE, FAILURE_BUNDLE —
  each only when its content was given (design §12's three dynamic
  cases: the stage-2 hand-off, a resume's landed state, a fixup's
  failure bundle).
- **Section markers** mirror the marker idiom the dispatch plan's own
  prompts already use (stage-3 prompts carry `<<<EVIDENCE`/
  `EVIDENCE>>>`): each part is wrapped as
  `<<<<KIND>` newline, the part text, newline, `<KIND>>>`. The joined
  `Prompt.text` is the parts' wrapped blocks joined by one blank line.
- The CHUNK_PROMPT part's text is the parsed prompt body
  **byte-for-byte** (the acceptance clause; pinned by test against the
  live plan's slice).
- `discipline=None` renders the template (D12); a caller may inject a
  test string. A `(chunk, stage)` with no prompt →
  `PromptNotFound(HarnessError, exit 3)`.
- `fixup.md` (templates/prompts/) is the fixup scope line template the
  design §13 fixup loop names ("fix only what the bundle names; re-run
  the gates; `git push --force-with-lease`; no PR-description edits, no
  issue writes, no merge") — provided as the template file with its
  `.format` fields documented in its header comment; chunk 8's loop
  consumes it through `assemble.build_prompt(bundle=…)`. Its content is
  data now so the file exists when chunk 8 lands (the file, not the
  loop, is this chunk's deliverable — dispatch §8 item 5).

### D14 — The report-block grammar and typed errors

`dispatch/report_block.py` — `parse_stage_report(text: str) ->
StageReport | ReportBlockError` (union return; never raises):

- **Candidate selection**: collect every fenced block (the same fence
  run-length rule as D11); the candidate is the **last** one; earlier
  fenced blocks are prose (a report may embed yaml snippets). The
  candidate must have info string `yaml` → else `ReportMissing`; no
  fenced block at all → `ReportMissing`.
- Parse the candidate's body with `yaml.safe_load`; non-mapping →
  `ReportMalformed(NotMapping)`; the mapping must carry the key
  `harness_stage_report` mapping → else `ReportMissing` (a yaml fence
  that is not a stage report is prose, not a malformed report).
- **Field grammar** (types after normalization; every mismatch is
  `ReportMalformed(<variant>, field)`):
  - `v` must be `1` → else `BadVersion`; missing → `MissingField(v)`.
  - `chunk`, `stage`: positive ints → `BadType`; missing →
    `MissingField`.
  - `status` ∈ {done, blocked, deferred} → else `BadStatus`; missing →
    `MissingField`.
  - `commits`: list of strings (YAML drops the ` # comment` tails the
    real corpus carries); missing → `MissingField`; empty list allowed
    (a blocked stage may have landed nothing — the *dispatcher's*
    verification, chunk 8, judges emptiness).
  - `gates`: list of mappings `{cmd: str, exit: int, passed: int|null,
    failed: int|null}` → `GateReport`; a `null` passed/failed is the
    corpus's normal non-test spelling; a gate without `cmd` or with a
    non-int `exit` → `BadType(gates)`.
  - `tests_added`: **int or list of strings** — the recorded tolerance
    for the real corpus (README fact; design §12's example shows a
    list); an int stays an int (a count), a list becomes a tuple.
  - `goldens_touched`, `deviations`: lists of strings; absent → empty
    tuples.
  - `out_of_scope`: list of mappings `{title, body}` (strings) →
    `OutOfScopeItem`; absent → empty tuple; a non-str title/body →
    `BadType(out_of_scope)`.
  - `blocker`: string or `null`; absent → `None`.
  - Unknown extra keys are **kept** (the parser is a carrier, not a
    schema police — the evidence handoff forwards verbatim, and a
    future field must not be dropped); they surface in
    `StageReport.extra`.
- `StageReport` is a frozen dataclass with exactly the design §12 field
  names; `ReportBlockError(frozen)` carries `variant` (an enum) and
  `detail: Mapping[str, object]` (field name / line). `ReportMissing`
  and `ReportMalformed` are the chunk-8 verification findings by those
  names (design §12/§13) — the parser returns them; chunk 8 maps them.

### D15 — The capability probe (spike S3) — the chunk's first task

`harness llm probe` (noun `llm`, verb `probe`; actor: operator — design
§5). Under P10 the probe never holds, takes, reads, or prints a Coding
Plan key: the LMStudio server needs none, and the runner backends make
their model calls inside the supported tool with that tool's own
credentials (design fact 22; ruling Q3). The probe's library half:

- `probe(config, *, clock, http_poster, runner, store_home, out_path,
  run_id) -> ProbeResult(rows, report_path | None)` — pure over the
  seams; **no test touches the network** (the fake poster/runner do).
- **HTTP rungs** (per configured `[[http.models]]` name, in order): 
  `plain` (no response_format), `json_object`, `json_schema` (a tiny
  canonical schema the probe carries: an object with `answer: string`),
  `tool_call` (a `tools` + forced `tool_choice` request — evidence
  only; the client never builds one, D3). Per rung the row records:
  the exact request body (the row carries the request JSON — the
  report appends them verbatim), HTTP status, whether
  `extract_json` retrieves an object from the reply text, which usage
  fields returned (names + values, `None` where absent), and latency
  measured as the difference of two `clock.now()` reads around the
  call (the injected clock — tests see zero latency; the live run sees
  real milliseconds; no wall-clock read outside the seam).
- **Runner probes** (per configured runner table × model): one call
  with a JSON-only prompt ("reply with exactly {\"ok\": true}"); the
  row records: the tool's argv (redacted — argv carries no key by
  construction), whether the extracted text yields `extract_json`
  object `{"ok": true}`-shaped (extractable or not), the sorted
  top-level keys of the tool's parsed output document
  (`observed_fields` — the "which usage fields the tool's output
  carries" evidence, structural and schema-agnostic; a field that does
  not exist is recorded as absent, design §13's S2 posture), and the
  same clock-difference latency.
- **`ProviderUnavailable`** (`HarnessError`, exit 5 as an error, but as
  a *row* it is data): an `OSError` from the poster/runner, a refused
  connection, or an unconfigured backend becomes a row with status
  `unavailable` and the cause kind — the probe continues with the
  remaining backends. **Zero verified rows overall → the verb exits
  2** (PENDING: neither green nor red — the lane-watch law,
  `errors.py:14`); any verified row → exit 0. The plan says so as an
  operator action (dispatch §8 acceptance): configuring LMStudio's
  URL/model, or configuring a runner for GLM inside the supported tool
  (`opencode auth login`), never a key handover.
- **The report**: `render_probe_report(result, *, date) -> str` (pure,
  golden-pinned) writes one markdown line per backend × model × rung
  with the command/request reference and the observed outcome, plus an
  appendix with each rung's exact request JSON — the acceptance
  clause's report, written to `--out` (default
  `<main_checkout>/.artifacts/reports/<date>-harness-llm-probe-report.md`,
  `config.py:71` for the checkout path). Stage 2 runs the probe live
  and commits the report (dispatch §8 order-of-work item 5); where
  neither server nor runner is reachable, stage 2 commits the
  `unavailable` report and names the operator action in the commit
  body.
- **Never a key**: the probe passes no auth header (test pins zero
  Authorization headers across all rungs), reads no credential store
  (no such path exists in `src/`), and the report renderer never sees
  one (the redaction table is the belt-and-braces backstop).

### D16 — CLI wiring

Four verbs join the declarative table (`cli.py:1231`), handlers
constructed through `llm.providers` / `prompts` / `planning` / `dispatch`
factories so `cli.py` never imports a subprocess or a backend module
directly (module law; the AST pin `tests/test_cli.py:119`):

| Verb | Flags | Exit codes |
|---|---|---|
| `harness llm probe` | `--out <path>`, `--config <path>` (default `<home>/config.toml`) | 0 any verified rung; 2 all unavailable; 4 usage; 5 transport |
| `harness plan propose` | `--top <n>` (default 15), `--out <path>` (required), `--now <iso>` | 0 written; 3 no provider configured; 5 `Rejected`; 4 usage |
| `harness prompt build` | `--plan <p> --chunk <n> --stage <n> --evidence-file/--landed-file/--bundle-file <f> --log` | 0; 3 `PromptNotFound`; 4 usage; 5 plan unreadable |
| `harness prompt parse-report` | `--file <f>` | 0 valid; 1 `ReportMissing`/`ReportMalformed`; 4 file missing |

`prompt parse-report` is a surface addition beyond design §5's table —
recorded reason: stage-3 trap (i) requires running the parser on the
reviewer's own evidence block ("whatever CLI spelling the stage-1 plan
gave it"); a verb beats a `python -m` side-door (it rides the
declarative table, the tri-mode envelope, and the exit contract for
free).

`VerbOutput` gains one optional field `raw_text: str | None = None`
(`cli.py:91`): when set, human mode writes it verbatim instead of a
table — recorded deviation from "human output is a table" (design §4
D3), required by design §5's own `prompt build` row ("the complete
stage prompt on stdout"); JSON mode is unchanged (envelope
`harness/prompt/build` with `prompt`, `parts`, `chars`). The `--log`
flag appends the assembled prompt as a `note` event (spill handles the
size). The exact-set verb pin extends to the four new keys, strictly
stronger.

### D17 — The propose `.md` and probe report renderers (goldens)

Two new golden files pin the two new human renderers byte-for-byte
(design §15's golden rule): `tests/goldens/plan_propose_report.md` and
`tests/goldens/llm_probe_report.md` — both rendered from frozen
fixture inputs (fixture rows, `FrozenClock`, a fixed date argument), so
the bytes are deterministic. These are **new** goldens (added with the
behaviour, same commit — the rebase-merge hygiene rule); no existing
golden changes, so `goldens_touched` stays empty in every stage report.

## 3. Behaviours and RED→GREEN order

Stage 2 works in this order (dispatch §8 order-of-work item 5 with the
TDD pair per behaviour — write/flip the test, see it fail for the
expected reason, implement, commit per behaviour, no WIP subjects).
Each behaviour names its lowest observing layer.

**B1 — the probe's typed pieces (fake seams only).**
1. RED `tests/test_llm_probe.py::test_unconfigured_backend_rows_are_unavailable`
   (empty config → every row `unavailable`, `ProbeResult` carries no
   verified row, verb exit 2 — wire the exit at the CLI in B7).
   GREEN: `providers.load_provider_config` absent-file path + the
   probe skeleton.
2. RED `test_http_rungs_recorded`: scripted fake poster (one reply per
   rung) → four rows in plain/json_object/json_schema/tool_call order,
   each with request reference, status, extractable flag, usage fields,
   latency 0 (FrozenClock). GREEN: the rung loop + row type.
3. RED `test_usage_fields_recorded_from_response` and
   `test_latency_from_injected_clock` (the clock-difference is exactly
   the two frozen reads' difference — zero). GREEN inside the same
   loop.
4. RED `test_runner_probe_records_observed_fields`: fake runner with a
   canned documented-shape JSON-lines output → extractable-JSON row +
   sorted `observed_fields`. GREEN: the runner probe path (shares D4's
   parse).
5. RED `test_unreachable_server_is_provider_unavailable_row_and_exit_pending`:
   fake poster raises `OSError` → row unavailable, remaining rows still
   probed. GREEN: the typed row path.
6. RED `test_probe_never_passes_a_key`: across all rungs the fake
   poster records zero Authorization headers. GREEN: the header rule
   (already D3's; the probe pins it end-to-end).
7. RED `test_report_rows_cover_every_backend_model_rung` +
   `test_probe_writes_report_file` (golden): GREEN
   `render_probe_report` + the write.

**B2 — the HTTP backend.**
1. RED `tests/test_llm_http_backend.py::test_refuses_coding_plan_base_url`
   (parametrized: `/api/coding/` form, `/api/anthropic` form) and
   `test_refusal_precedes_any_transport_call` (fake poster records zero
   calls). GREEN: the constructor check.
2. RED `test_sends_openai_chat_completions_body` (url join, model,
   messages; `json_mode` → `json_object`; `response_schema` →
   `json_schema` — assert the parsed request body structure). GREEN:
   request building.
3. RED `test_parses_text_usage_finish_reason` /
   `test_usage_absent_reads_as_none`. GREEN: response mapping.
4. RED `test_transport_error_retries_with_backoff` (sleeper records
   [2.0, 4.0, 8.0, 16.0], fifth attempt succeeds) and
   `test_http_500_retries_and_exhausts_to_transport`. GREEN: the
   bounded loop.
5. RED `test_http_4xx_is_typed_and_never_retried` (sleeper records
   nothing). GREEN: the classifier.
6. RED `test_every_attempt_logs_llm_call_with_usage` +
   `test_prompt_and_output_spill_to_payload_files`. GREEN: the event
   wiring.
7. RED `test_key_from_config_is_sent_as_bearer_and_never_logged`. GREEN:
   the key-file read + header rule.

**B3 — the runner backend.**
RED→GREEN in `tests/test_llm_runner_backend.py`:
`test_builds_argv_from_spec`, `test_extracts_text_by_configured_key`,
`test_usage_key_maps_to_token_usage`,
`test_nonzero_exit_or_unparsable_stdout_is_typed_runner_failure`,
`test_missing_binary_is_provider_unavailable`,
`test_runner_call_logs_llm_call_event`.

**B4 — structured extraction and `ask_typed`.**
1. RED `tests/test_llm_structured.py::test_extracts_fenced_json_block`
   and `test_extracts_first_balanced_object_with_trailing_prose`. GREEN:
   `extract_json`.
2. RED the three property tests (§4). GREEN: string-aware brace
   counting (the properties force it — naive counting fails on `"a}b"`).
3. RED `test_ask_typed_first_attempt_valid`. GREEN: the happy path.
4. RED `test_ask_typed_second_attempt_carries_violations` (second
   prompt == prompt + the composed feedback block). GREEN: the retry.
5. RED `test_ask_typed_exhausts_to_rejected_listing_every_attempt` and
   `test_ask_typed_attempt_bound_enforced` and
   `test_construction_failure_is_a_violation_and_retrying`. GREEN: the
   bound + construction capture.
6. RED `test_render_violations_lines_are_typed` (one line per
   violation, kind-first, field=value from the dataclass). GREEN:
   `render_violations`.

**B5 — the proposal validator and the propose loop.**
1. RED one test per validator variant in
   `tests/test_planning_proposal.py` (D9's table — ten tests). GREEN:
   `validate_proposal` variant by variant.
2. RED the two hypothesis properties (§4). GREEN: cycle detection that
   actually rejects every cycle (and the acyclic property keeps it from
   rejecting valid proposals — the non-vacuity guard).
3. RED `tests/test_planning_propose.py::test_builds_dossier_from_rank_and_due`
   and `test_dossier_body_truncated_at_bound`. GREEN: `build_dossier`.
4. RED `test_propose_writes_json_and_md`,
   `test_propose_md_carries_numbered_ruling_questions`,
   `test_propose_calls_no_write_verb`,
   `test_propose_refuses_dispatch_plan_out_name`,
   `test_propose_rejected_surfaces_exit5`,
   `test_propose_no_provider_refused`,
   `test_propose_log_event`. GREEN: `plan_propose` + renderers (golden).

**B6 — the report-block parser (real fixtures first).**
1. Copy the 14 files from `/var/tmp/harness-stage-reports/chunk-*.md`
   into `harness/tests/fixtures/stage-reports/` **unchanged** (the
   dispatcher's fixture set; later blocks are additional real samples —
   the copy is whatever exists at stage-2 time, the test globs the
   directory).
2. RED `tests/test_dispatch_report_block.py::test_parses_each_real_stage_report_fixture`
   (parametrized: every fixture parses to `StageReport`, `v == 1`,
   chunk/stage match the filename, `status == "done"`, commits
   non-empty, blocker `None`). GREEN: the parser happy path (PyYAML
   enters here — same commit as D5's dependency).
3. RED `test_tests_added_integer_tolerance` (chunk-3-stage-1 → `0`;
   chunk-5-stage-1 → empty tuple; chunk-6-stage-2 → tuple of ids) and
   `test_passed_failed_null_accepted` (chunk-2-stage-3). GREEN: the
   normalization.
4. RED the malformed corpus (§5's fixture file
   `tests/fixtures/stage-reports-malformed/*.md`, ~10 files, one error
   variant each) → `test_missing_block_is_report_missing`,
   `test_non_yaml_last_block_is_report_missing`,
   `test_malformed_yaml_is_report_malformed`,
   `test_missing_field_is_report_malformed`,
   `test_bad_status_value_is_report_malformed`,
   `test_bad_version_is_report_malformed`,
   `test_gate_without_cmd_is_report_malformed`,
   `test_block_is_required_last`. GREEN: the typed variants.
5. RED `test_parser_cli_verb` (`harness --json prompt parse-report`:
   exit 0 + document / 1 / 4). GREEN: the verb (D16).
6. RED the totality property (§4). GREEN: no-raise guarantee.

**B7 — the dispatch-plan parser.**
1. RED `tests/test_prompts_dispatch_plan.py::test_parses_template_fixture_counts`
   (2/3/0 + stub-chunk totality). GREEN: heading + label + fence
   grammar.
2. RED `test_parses_real_plan_counts` (**11 chunks, 33 prompts, 11
   evidence markers**) and `test_real_plan_prompt_roles`. GREEN: the
   same grammar over the bigger corpus (the 4-backtick rule is inert
   here; the synthetic fixture proves it).
3. RED `test_four_backtick_fence_wraps_three_backtick_body`,
   `test_unclosed_fence_is_typed_error`,
   `test_duplicate_prompt_label_is_typed_error`,
   `test_malformed_heading_is_typed_error`,
   `test_unclosed_evidence_marker_is_typed_error`,
   `test_no_chunk_headings_is_typed_error`,
   `test_prompt_body_byte_identical_to_fence_content`. GREEN: error
   variants + the verbatim-body guarantee.

**B8 — the discipline template, the assembler, the fixup template.**
1. RED `tests/test_prompts_discipline.py::test_discipline_template_citations_resolve`,
   `test_discipline_template_has_no_unsourced_rule`,
   `test_discipline_template_carries_the_seven_items`. GREEN: the
   template file + `discipline.py` (write the template text from
   dispatch §1 lines 107–146 verbatim).
2. RED `tests/test_prompts_assemble.py::test_assembles_discipline_plus_verbatim_prompt`
   (real plan, chunk 7 stage 1: parts in order, CHUNK_PROMPT
   byte-identical to the parsed body), `test_markers_preserved_byte_for_byte`,
   `test_dynamic_sections_included_only_when_given`,
   `test_unknown_chunk_or_stage_is_typed_prompt_not_found`,
   `test_build_prompt_logs_when_asked`. GREEN: `assemble.py`.
3. RED `tests/test_cli.py`-adjacent wiring tests (B9). GREEN: the verb
   table + `raw_text` emission.

**B9 — CLI wiring.**
RED `tests/test_cli_llm.py::test_verb_table_extends_exact_set` (flip
the existing exact-set pin in `test_cli.py` first — extend, never
weaken), then `test_cli_prompt_build_human_mode_raw_text`,
`test_cli_prompt_build_json_envelope`, `test_cli_plan_propose_happy_path`,
`test_cli_llm_probe_exit_pending_on_unavailable`,
`test_cli_prompt_parse_report_exit_codes`. GREEN: D16's table rows.

**B10 — the live probe run (not a test; the spike's evidence).**
Stage 2 runs `uv run harness llm probe --out
.artifacts/reports/2026-12-30-harness-llm-probe-report.md` against the
local LMStudio server (if up) and the configured runners; commits the
report (or the all-unavailable report with the operator action named in
the commit body — dispatch §8 acceptance clause 1). The run needs no
cargo, no network beyond localhost, and writes only the report file.

## 4. Property tests (strategies, none vacuous)

All in the hypothesis style already in the tree
(`tests/test_issues_markers.py:59`, exact-pin floats off).

1. **Extraction round-trip** (`test_extraction_round_trip_property`):
   `st.recursive(base=st.none() | st.booleans() | st.integers() |
   st.floats(allow_nan=False) | st.text(max_size=40), extend=st.lists
   | st.dictionaries)` → JSON object; serialize `json.dumps`; embed
   each of {bare, in ```json fence, in a plain fence, with leading and
   trailing prose, inside a larger prose paragraph containing braces in
   text}. Assert `extract_json(embedded) == original`. This pins
   first-balanced-object correctness and fence preference together.
2. **Extraction totality** (`test_extraction_total_on_garbage_property`):
   `st.text(max_size=500)` → `extract_json` returns `object` or raises
   exactly `ExtractionFailed` — any other exception fails the property.
   Unbalances braces (`"{"*k`), unterminated strings, and
   `json`-lookalikes come free from the text strategy.
3. **Validator soundness** (`test_every_generated_cycle_rejected`):
   strategy draws chunk ids from a fixed small alphabet (`a`..`e`),
   a subset of dependency edges over them, and a guaranteed cycle
   (rotate a random non-empty id subset); assert the validator returns
   `DependencyCycle` naming exactly the cycle's members (order-insensitive).
4. **Validator non-vacuity**
   (`test_valid_acyclic_topological_proposal_passes`): strategy builds
   chunks in topological order over an acyclic edge set, distinct
   issues drawn per chunk from a known-issue pool, kinds/efforts drawn
   from the legal sets, `ux_journey` set on every `feat`; assert zero
   violations. Without this property a validator that rejects
   everything would pass property 3.
5. **Issue-reuse soundness** (`test_every_issue_reuse_rejected`):
   duplicate one issue across two random chunks of a valid proposal;
   assert `IssueReuse` with both chunk ids.
6. **Report-block totality**
   (`test_stage_report_parser_is_total_on_arbitrary_text`):
   `st.text(max_size=800)` → `parse_stage_report` returns
   `StageReport` or `ReportBlockError`, never raises. Fence-shaped
   garbage arrives free from the text strategy.

## 5. Test inventory (files × names; typed assertions; tmp_path stores; no network; no sleeps)

| File (under `harness/tests/`) | Tests | Notes |
|---|---|---|
| `fixtures/chat_client.py` | — (new fake) | `FakeChatClient` per D2 |
| `fixtures/stage-reports/chunk-*.md` | — (14 copied files) | byte-identical, never edited |
| `fixtures/stage-reports-malformed/*.md` | ~10 files | one error variant each |
| `test_llm_probe.py` | 9 (B1) | fake poster/runner; golden for the report |
| `test_llm_http_backend.py` | 10 (B2) | fake poster; sleeper recorder |
| `test_llm_runner_backend.py` | 6 (B3) | FakeRunner |
| `test_llm_structured.py` | 11 (B4) | 3 properties |
| `test_planning_proposal.py` | 13 (B5) | 1 variant × 10 + 3 properties |
| `test_planning_propose.py` | 8 (B5) | tmp store; golden `.md` |
| `test_dispatch_report_block.py` | 13 (B6) | real + malformed corpora; 1 property |
| `test_prompts_dispatch_plan.py` | 10 (B7) | two live fixtures + synthetic |
| `test_prompts_discipline.py` | 3 (B8) | the citation gate |
| `test_prompts_assemble.py` | 6 (B8) | live plan chunk 7 |
| `test_cli_llm.py` | 5 (B9) | wiring at the CLI layer |
| `test_cli.py` | 2 extended in place | exact-set pin + new-verb rows |
| `goldens/plan_propose_report.md`, `goldens/llm_probe_report.md` | 2 goldens | new, frozen inputs |

No test sleeps (the sleeper recorder exists, `conftest.py:33`); no wall
clock (the probe's latency is a FrozenClock difference); no network
(every transport is a fake); assertions are typed variants, exit codes,
counts, and structure — the two deliberate exceptions are the secret
leak pins (asserting a key string is absent from log bytes), which are
security properties, not message-text assertions, and follow chunk 1's
redaction-test precedent (`tests/test_logstore.py::test_spilled_payload_is_redacted_before_the_write`).

## 6. Law compliance checklist for stage 2 (self-check before every commit)

- [ ] No Rust-relevant path staged (`git diff --cached --name-only`
      has no `.rs`/`Cargo.*`/`.cargo/`).
- [ ] `pyproject.toml` gains exactly `pyyaml` (one line) and
      `uv.lock` is refreshed in the same commit (D5).
- [ ] No path under `~/.zcode`, `~/.config/gh`, or any credential
      store appears in `src/` (grep `.zcode`, `.config/gh`,
      `credentials`, `hosts.yml` — stage-3 trap (a)).
- [ ] The attempt bound is a parameter with a ceiling; no `while True`
      in `llm/` or `planning/` (stage-3 trap (b)).
- [ ] Every client call logs `llm.call` with usage or explicit null
      (stage-3 trap (c)).
- [ ] The proposal path writes only the two `--out` files, refuses
      `-dispatch-plan.md` names, and constructs no `GhClient`
      (stage-3 trap (e)).
- [ ] The four D11/D14/D16 error grammars assert typed variants only.
- [ ] Gates after every change, from `harness/`: `uv run ruff check .`,
      `uv run ruff format --check .`, `uv run mypy .`,
      `uv run pytest .` — foreground (dispatch §1 item 7).

## 7. Existing-test impact (named; no assertion weakened)

- `tests/test_cli.py::test_verb_table_covers_foundation_and_chunk2_verbs`:
  the exact set gains `("llm","probe")`, `("plan","propose")`,
  `("prompt","build")`, `("prompt","parse-report")` — strictly
  stronger, in place.
- `tests/test_cli.py:119` AST pin: still passes (D16's factory rule).
- The golden set grows by two files; no existing golden changes.
- Every other file under `harness/tests/` is untouched.

## 8. Open questions → resolved decisions (index into §2)

| Open question (dispatch §8 / design §12) | Decision |
|---|---|
| Backends behind `ChatClient` | D2/D3/D4: HttpBackend (LMStudio) + RunnerBackend (opencode run / zcode-cli) |
| The standard-library HTTP request | D3: `urllib` POST over the `HttpPoster` seam; OpenAI chat-completions shape |
| PyYAML as the single runtime dependency | D5: exact pin, `uv add`, lock in the same commit |
| `CodingPlanEndpointRefused` rule | D6: two markers, constructor + factory, per-form tests |
| Provider configuration file format | D7: `<home>/config.toml`, `tomllib`, typed errors, key file 0600 |
| `ask_typed` extraction / construction / feedback / bound | D8: fence→balanced-object extraction, `from_mapping`, marker-wrapped `render_violations`, 1..4 attempts |
| Proposal dataclasses / validator variants / dossier bounds | D9/D10: nine + one variants, 60/2000/15/8 bounds |
| Dispatch-plan parser grammar | D11: headings, labels, 3-or-4-backtick fences, Covers/Acceptance raw lines, evidence markers |
| Discipline template text + citation test | D12: five sections, dispatch §1 verbatim, `[src:]` resolution ported from `stage-digest-check.sh` |
| Assembled prompt section markers | D13: `<<<KIND`/`KIND>>>`, fixed order, byte-for-byte chunk prompt |
| Report-block grammar + typed errors | D14: last-fence candidate, `ReportMissing`/`ReportMalformed`, corpus tolerances |
| CLI wiring | D16: four verbs, `raw_text`, exit codes per row |

## 9. Deviations from the design plan (each with its reason)

1. `ChatClient.complete` gains keyword-only `response_schema` (design
   §12's signature has `json_mode` only) — the `json_schema` rung the
   probe verifies must be reachable by the structured layer ("uses the
   highest verified rung"); default `None` keeps the design spelling
   valid.
2. `harness prompt parse-report` joins the CLI surface (design §5's
   table lacks it) — stage-3 trap (i) requires a runnable parser
   spelling; the verb rides the existing table.
3. `VerbOutput.raw_text` (human mode is not a table for `prompt build`)
   — design §5's own row demands raw stdout; recorded against D3's
   table rule.
4. The tool-call rung is probe-only evidence; the client sends
   response-format rungs only — design §12 lists the rungs as probe
   discoveries, and building a forced-tool-call path into the client
   would be speculative generality before S3's evidence exists.
5. Template counts pinned for the template fixture (2 chunk headings /
   3 prompts / 0 markers) are this plan's own definition — the design
   names the template as a fixture without counts; the real-plan counts
   are 11/33/11 per stage-3 trap (g) (dispatch §8 acceptance's
   "ten chunks, thirty prompts" is stale — §1, recorded).
6. `tests_added` keeps the integer spelling as a recorded tolerance —
   design §12's example shows a list; the real corpus (the parser's own
   fixtures) uses ints for counts, and the parser is a carrier for
   reality, not a reformulator.

## 10. Out of scope here (recorded; no action in this chunk)

- Agent spawning, sessions, transcripts — chunk 8 (design §13); the
  runner backend here makes single completion calls only.
- The evidence-block forwarding into stage-3 prompts at dispatch time —
  chunk 8's `verify.py` consumes `parse_stage_report`; this chunk
  delivers the parser and the CLI verb.
- `harness usage report` aggregation over `llm.call` events — chunk 9.
- The opencode/zcode agent roster files (`.opencode/agents/harness-*.md`)
  — chunk 8 (dispatch §1 "Roster").
- A pay-as-you-go z.ai key flow beyond the `key_file` read (D3/D7) —
  the operator may never configure it; no test depends on it.

## 11. Estimated diff size and risks

- `src/`: ~2,100 lines across 15 new module files + 3 templates;
  `cli.py` grows ~120 lines (four handlers + `raw_text`).
- `tests/`: ~1,700 lines, ~90 tests, 3 new fixture groups, 2 goldens,
  plus the 14 copied real fixtures (~2,300 lines of committed data).
- `pyproject.toml` +1 dependency line; `uv.lock` refreshed.
- ~14 commits (one per B1–B9 behaviour cluster + the probe report).

Risks:
1. **LMStudio may be down at stage-2 time** — the probe degrades to the
   typed all-unavailable report (B10's fallback is the acceptance
   clause's own alternative, not a failure).
2. **Runner output shapes are unverified until the probe runs** — the
   backend's keys are configuration (D4); a wrong default is a
   `config.toml` fix, and the probe report records the truth; the unit
   tests pin extraction over documented shapes, not live claims.
3. **The live dispatch plan may gain a chunk/prompt before stage 3
   runs** — the 11/33/11 counts are drift-gate pins by design: an
   amended plan flips the test, and the fix is updating the pin with
   the new measured counts (the drift gate working as intended), never
   loosening the assertion.
4. **PyYAML safe_load tolerances** — the real corpus's `# comment`
   commit tails and `null` gate counts ride YAML's own semantics; if a
   future block carries a YAML construct safe_load rejects, the parser
   returns `ReportMalformed` (typed), and the fix is a normalization
   rule with a fixture — never a `yaml.load` without safe_load.
5. **The propose `.md` golden locks presentation early** — accepted:
   the renderer is pure over fixture rows; re-baselining a new golden
   rides the same commit as the change that moves it (house rule).

## 12. Hand-off notes for stages 2 and 3

- The stage prompts for this chunk are dispatch §8's prompts 7.1–7.3
  verbatim — this plan does not rewrite them; it supplies the
  decisions they defer to stage 1 (their words: "its probe design,
  grammars, test catalogue, decisions and RED→GREEN order are
  binding").
- Stage 3's trap list (dispatch §8 prompt 7.3 item 3 (a)–(j)) maps to
  this plan as: (a)→D3/D6/D7/D15, (b)→D8, (c)→D3/D4, (d)→D5,
  (e)→D10, (f)→D9+§4, (g)→D11, (h)→D12, (i)→D14+D16, (j)→D13.
- The malformed-corpus fixtures are stage 2's to write (one file per
  error variant); the real fixtures are copied, never edited — if the
  glob finds fewer than 14 files, the set is whatever the dispatcher
  had saved (README's snapshot note), and the parametrized test stays
  glob-driven.
- Chunk 8's consumers of this chunk: `parse_stage_report` (verify.py's
  `ReportMissing`/`ReportMalformed`), `build_prompt` (the loop's stage
  and fixup prompts), the roster-neutral `ChatClient` (the agents'
  summary calls), `render_probe_report` (the operator's evidence).
