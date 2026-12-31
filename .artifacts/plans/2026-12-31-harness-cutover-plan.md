# [Plan] Harness Cutover — Enforcement, Filing, Law Edits, Trial (Chunk 11)

- **Date**: 2026-12-31
- **Kind**: stage-1 chunk plan for chunk 11 of the pipeline-harness
  implementation dispatch plan. No code in this commit.
- **Branch**: `dx/harness-cutover` (worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-cutover`)
- **Issue**: #2395; milestone `pipeline-harness`
- **Origin (normative, by section)**: design plan
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` §3
  (P1–P10), §12 (the hand-off block), §14 (enforcement — THE chunk's
  design), §16 (safety posture), §17 rulings Q5 and Q9, §20 (what chunk
  11 retires), §1 facts 25 and 26; dispatch plan
  `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
  §1 (shared execution model) and §12 (this chunk's Covers list,
  non-goals, Acceptance checklist, and the verbatim stage prompts —
  **this plan does not rewrite them; it cites them**). House law:
  `AGENTS.md` §7 and §10; `docs/agent_dispatch.org` §2 and §5; the
  three stage digests (their backlog-duty lines are what this chunk
  re-rules).
- **Status**: READY. All ten decisions below are settled with recorded
  rationale; every deviation from the origin is recorded in §9.

## 1. Goal & non-goals

Goal: make Q5 and Q9 real. After this chunk, a stage session rooted in
this checkout cannot invoke `gh`, a bare `cargo`, or `git push` (ZCode
`PreToolUse` hook; opencode deny rules on the harness roster agents),
a stage's out-of-scope findings reach the tracker without the agent
calling `gh` (the harness files the hand-off block's `out_of_scope`),
and the commit-message hook is live. One trial run under the pipeline
(exercised per the verbatim prompt 11.3) plus a dispatcher re-run after
the merge provide the Q5 evidence.

Non-goals (dispatch plan §12, binding): no change to what `pr merge`'s
guards accept; no new gate; no edit to a law text not listed in §5
below; no weakening or widening of the deny list to make a test or the
trial pass — a wrong verdict is fixed in the classifier with a new
decision-table row. No zcode-runner enablement (zcode is not logged in,
dispatcher fact 4). No MCP server. No classifier work beyond §3/D2's
covered spellings (the gaps are recorded in D2 and filed to the
backlog, §8).

## 2. Facts read (anchored; do not re-derive)

### 2.1 The ZCode hook stdin payload (read from the source, with citations)

The hook process receives ONE JSON object on stdin followed by `\n`,
built by `createCompatibleHookStdin` in
`/home/viktoria/src/ZCode/apps/zcode-cli/packages/core/src/hooks/configured-runner-input.ts`:

- `:18-24` — the payload spreads the full typed input and adds the
  snake_case compat aliases: `agent_type` (← `agentName`, :20),
  `hook_event_name` (← `hookEventName`, :21), `permission_mode`
  (← `mode`, :22), `session_id` (← `sessionId`, :23).
- `:25-29` — `transcript_path`/`transcriptPath`: a temp transcript file.
- `:31-37` — when the event carries tool fields: `tool_name`
  (← `toolName`, :34), `tool_input` (← `toolInput`, :35), `tool_use_id`
  (← `toolCallId`, :36).
- `:63` — serialization: `` `${JSON.stringify(compatible)}\n` ``.

The typed input's shape
(`/home/viktoria/src/ZCode/apps/zcode-cli/packages/contracts/src/hooks/index.ts`):

- `BaseHookInput` `:81-90`: `agentName?`, `cwd`, `hookEventName`,
  `mode`, `sessionId`, `timestamp`, `traceId`, `turnId?`.
- `PreToolUseHookInput` `:92-98`: adds `riskLevel`,
  `sideEffectScope?`, `toolCallId`, `toolInput: unknown`,
  `toolName: string`.

So a `Bash` PreToolUse payload carries the command at
`tool_input.command` — the Bash tool's schema declares
`command: z.string()` at
`/home/viktoria/src/ZCode/apps/zcode-cli/packages/contracts/src/tools/bash.ts:36`.
Compat fields may appear in both spellings (docs
`apps/zcode-cli/docs/usage/09-hooks.md:76`: "兼容字段可能同时包含
camelCase 和 snake_case").

Exit-code contract of the hook consumer:
`packages/core/src/hooks/configured-runner-callback.ts:127-128` —
`exitCode === 2` maps to `createExitCodeBlockOutput`, which for
PreToolUse emits `permissionDecision: "deny"` with the reason taken
from **stderr first, then stdout** (`:195-210`). Exit 0 with no JSON
stdout is not a decision (the tool call proceeds). The config shape is
`hooks.enabled` + `hooks.events.PreToolUse[]` entries with a `matcher`
and `hooks[]` of `type: "process"` carrying `command` + `args`
(`09-hooks.md:9-30`; design doc
`apps/zcode-cli/docs/design/v2/hooks.md:84-101`, `:107-112`: process
hooks use `command + args[]`, stdin JSON in, stdout JSON out). The
matcher `Bash` is an exact tool-name match (`09-hooks.md:82`:
alternations of plain names walk an exact-name list; only other regex
syntax triggers regex matching).

**Workspace hook trust** (`09-hooks.md:53-72`): a hook from the
project run config is UNTRUSTED by default — `hooks.enabled: true`,
opening the project, and yolo do not trust it. One-time ceremony:
`zcode hooks trust review --workspace <repo> --json` then
`zcode hooks trust grant --workspace <repo> --hook-digest <sha>`.
Trust binds the workspace identity and the declaration's digest; any
edit of `.zcode/config.json` changes the digest and un-trusts the hook
until re-granted. The source repo and its managed worktrees share the
trust revision key (design doc `hooks.md:361`). Until trust is granted
the hook silently does not run (fail-open) — the law texts in §5
describe what the hook DOES, and `harness/README.md` records the trust
step as an operator action.

### 2.2 The opencode counterpart (installed binary 1.18.32, `opencode --version` verified)

- Agent frontmatter supports the ordered list form
  `permissions: [{action, resource, effect}]` — design plan fact 23
  (measured on this box) and `https://opencode.ai/docs/agents/` (YAML
  frontmatter example with `action: shell`).
- `https://opencode.ai/docs/permissions/`: each rule requires the three
  string fields; `effect` is `allow | ask | deny`; the V2 action for
  shell commands is `shell` ("In V2, use `permissions`, `shell`, and
  `subagent` instead of `permission`, `bash`, and `task`");
  unmatched requests default to `ask`; `*` matches zero or more
  characters including `/`, and a pattern ending in ` *` also matches
  the bare command (`git push *` matches `git push` too); matching is
  whole-value on scanner-produced command strings, and compound
  commands may produce SEVERAL strings (so a chain segment can match a
  deny pattern on its own); rules evaluate in order, last match wins;
  agent rules append after global rules; custom agents use their own
  permissions, not a subset of the parent's.
- The roster agents from chunk 8
  (`.opencode/agents/harness-{planner,implementer,reviewer,fixer}.md`)
  currently carry the legacy map form `permissions: {edit: allow,
  bash: allow}`.

### 2.3 The seams this chunk extends (all read on this tree)

- `.githooks/pre-commit:56-59` — the NOTE: no comment line may START
  with the word "shellcheck" (SC1072); `:72-75` — the hook self-lints
  `.githooks/*` with the pinned wheel, so the moved commit-msg shim is
  linted by the very hook that installs nothing; `:105-122` — the
  harness ruff block stages-guard on `harness/**.py`.
- `harness/hooks/commit-msg` — chunk 6's shim, header says it "moves
  into .githooks/commit-msg only at cutover, #2395" (`:3`). Exit
  contract: uv absent → 0 with notice; lint exit 1 → 1; any other
  nonzero → 0 with notice (`:12-28`).
- `tests/scripts/harness-commit-msg-shim-test.sh` — the fixture test;
  row 0 currently pins the shim OUTSIDE `.githooks/` (`:62-68`).
- `harness/src/harness/dispatch/report_block.py` — `OutOfScopeItem`
  (`:102-108`, `title`/`body` only), the parser's out-of-scope grammar
  `_out_of_scope_of` (`:221-233`, a non-mapping entry or a string
  entry ⇒ `ReportMalformed(bad_type, field=out_of_scope)`), and
  `parse_stage_report` (`:419-438`).
- `harness/src/harness/dispatch/verify.py` — `_parsed_report`
  (`:112-125`) turns a malformed block into `FindingKind.REPORT_MALFORMED`
  and a verified report; `_verify_stage1/2/3` return
  `Verification.report` (`:242-261`).
- `harness/src/harness/dispatch/orchestrator.py` — `_run_stage`
  (`:451-496`) and `_run_compressed_stage` (`:499-560`) hold the
  verified `StageReport` right after the `STAGE_VERIFIED` transition
  (`:487-496`, `:530-560`) — the filing seam; `_admit_and_prepare`
  (`:566-643`) is where lanes are created and pre-warmed (dispatcher
  fact 2); `_finish_flow` (`:864-907`) runs the at-merge closures; the
  prewarm-failure NOTE idiom (`:623-634`) is the precedent for
  best-effort sub-steps; `Seams.client` (`:132`) carries the GhClient.
- `harness/src/harness/dispatch/closures.py` — the at-merge closure
  loop (`run_closures`, `:65-80`), marker-idempotent.
- `harness/src/harness/gh/issues.py` — `issue_create` (`:483-531`,
  label validator first, search-before-create with
  `rank_candidates`/`PossibleDuplicate`, `confirm_not_duplicate`
  bypass), `issue_comment` (`:534-541`, marker-idempotent),
  `issue_corpus_argv` (`:279-294`), `rank_candidates` (`:70-83`),
  `ISSUE_ORIGIN` (`:407`).
- `harness/src/harness/gh/labels.py` — `LABEL_KINDS` (`:17-45`),
  `validate_labels` (`:105-130`): a valid set has exactly one label of
  each required kind (queue/category/priority/effort/scope).
- `harness/src/harness/config.py` — `REPOSITORY_SLUG` (`:19`), the
  numeric-facts block (`:64-108`), `ROSTER` (`:130-151`).
- `harness/src/harness/cli.py` — the declarative verb table
  (`VerbSpec`, `:266`; the assembled `VERBS`, `:3044-3057` in-waiting
  — the dict literal that merges the per-chunk tables), `main`
  (`:3095-3113`), `_emit`/`_emit_error`.
- `harness/src/harness/errors.py` — `ExitCode` (`:13-21`): OK=0,
  RED=1, PENDING=2, REFUSED=3, USAGE=4, TOOLING=5.
- `harness/src/harness/logstore.py` — `EventKind` (`:31-42`), the nine
  kinds; NOTE is the verb-receipt kind.
- Test idioms: `fixtures/dispatch_world.py` (the whole fake world),
  `fixtures/intercept.py` (script-by-prefix gh children; an UNSCRIPTED
  `gh` child is refused loudly — dispatcher fact 6), 
  `fixtures/capturing.py` (`CapturingRunner` parses each `--input`
  request file mid-flight — the surface for label/body assertions),
  `tests/test_roster_agents.py` (frontmatter parse over
  `parents[2]/.opencode/agents`), `tests/test_harness_read_skill.py`
  (`_REPO_ROOT = Path(__file__).resolve().parents[2]` — the
  repo-shape-drift test precedent), `tests/test_gh_issues.py` and
  `tests/test_dispatch_orchestrator.py` (typed assertions,
  `show_events`).
- `.gitignore:35` is the ignore rule `.zcode/` that the new
  `.zcode/config.json` must be force-added past
  (`git check-ignore -v .zcode/config.json` → `.gitignore:35`).
- `scripts/stage-digest-check.sh` — the digests' drift gate: 3,584-byte
  cap per digest and every `[src: <file> §<n>]` citation must resolve.
  Current sizes: `planner.md` 3,484 B (100 B headroom), 
  `implementer.md` 3,048 B, `reviewer.md` 2,578 B. The §5 digest edits
  are sized to fit; stage 2 verifies with
  `scripts/stage-digest-check.sh --self-test && scripts/stage-digest-check.sh`
  after the edit.

## 3. Decisions

### D1 — Payload schema and how `enforce check` reads it

New module `harness/src/harness/enforce.py`; new verb
`harness enforce check` in `cli.py` with flag
`--payload-file <path>` (optional; stdin is the hook's real input and
the default; the flag is the test and dry-run seam — no stdin
monkeypatching in tests).

Parsing (a carrier, not a schema police — mirrors `report_block.py`'s
philosophy; `09-hooks.md:76` "read only the fields the event needs"):

- Read stdin (or the flag's file) as bytes; `json.loads` on the text.
  Invalid JSON ⇒ typed `PayloadError(reason="json_syntax")`.
- `tool_name` = payload.get("tool_name") or payload.get("toolName");
  missing or not a `str` ⇒ `PayloadError(reason="missing_tool_name")`.
- `tool_input` = payload.get("tool_input") or payload.get("toolInput");
  if it is a `str`, attempt `json.loads` on it (some tools serialize
  input as a JSON string); a non-dict ⇒
  `PayloadError(reason="tool_input_not_object")`.
- `command` = tool_input.get("command"); not a `str` ⇒
  `PayloadError(reason="missing_command")`.
- Neither spelling is required exclusively: both ride the real payload
  (§2.1). `hook_event_name` is NOT required — the matcher already
  scoped the call, and requiring it would couple the verb to a field
  the payload may legally vary.

Typed shapes:

```python
@dataclass(frozen=True)
class HookPayload:  # the fields the decision needs
    tool_name: str
    command: str

@dataclass(frozen=True)
class PayloadError:
    reason: str  # a typed variant name, asserted structurally

def parse_payload(text: str) -> HookPayload | PayloadError: ...
```

Decision mapping: non-`Bash` tool ⇒ allow (the verb stays correct if
invoked outside the matcher; `Bash` is case-sensitive, as the matcher
is). Otherwise `classify(command)` (D2).

Exit contract (recorded — this verb serves TWO contracts):

- The hook protocol owns the exit code: deny ⇒ **2** (ZCode maps 2 to
  `permissionDecision: "deny"`, §2.1); allow ⇒ **0** with no output;
  payload error ⇒ **5** (could-not-check, the `ExitCode.TOOLING`
  slot). The harness CLI's six-slot contract notes PENDING=2; this
  verb's caller is ZCode's hook runner, not a CLI consumer — the
  collision is intentional, documented at the verb, and pinned by the
  CLI test asserting exit 2 on a deny.
- The deny reason goes to **stderr** (the hook consumer reads the
  reason from stderr first, `configured-runner-callback.ts:195-210`).
  This is human/agent-facing text — never asserted in tests.
- Fail-open posture: a payload error exits 5; ZCode's default
  `onError: allow` then lets the call through. Recorded rationale: a
  payload this verb cannot parse is a schema evolution or a non-hook
  caller, and a deny-everything loop would brick every Bash call in
  the session; enforcement is a guardrail against accidents (design
  §14/Q5's "see if everything still works"), not an adversarial
  boundary — and design §16's redactor/no-secret law is unaffected (the
  verb never echoes the payload, only its verdict).

### D2 — The classifier (segmentation + the deny rule)

Pure function over the command string:

```python
class DenyRule(enum.StrEnum):
    GH = "gh"
    CARGO = "cargo"
    GIT_PUSH = "git push"

@dataclass(frozen=True)
class Allowed:
    pass

@dataclass(frozen=True)
class Denied:
    rule: DenyRule
    segment: str   # the segment that matched

Verdict = Allowed | Denied

def classify(command: str) -> Verdict: ...
```

Segmentation (a small quote-aware scanner, no shell dependency):

1. Split the command into segments at top-level `&&`, `||`, `;`, `|`,
   `&`, and newlines — never inside single or double quotes; backslash
   escapes the next character outside quotes and `$ " \` \newline`
   inside double quotes. Trailing/leading whitespace is dropped per
   segment; an empty segment is skipped (e.g. `;;`).
2. Per segment, strip leading `NAME=value` assignment tokens
   (`NAME` = `[A-Za-z_][A-Za-z0-9_]*`) — the env-prefix spelling.
   Then the first remaining token is the invoked program (quotes
   stripped); the rest are its arguments.
3. `sh -c` / `bash -c` bodies: if the program is `sh` or `bash` and an
   argument equal to `-c` exists, the argument immediately after it
   (one layer of matching quotes stripped) is classified recursively
   as its own command line.
4. The `env` binary: if the program is `env`, skip it, its assignment
   arguments, `-i`/`--ignore-environment`, and `-u VAR` pairs, then
   classify the remaining first token as the program.
5. Command substitution `$( )`/backticks, `sudo`, process substitution
   and leading redirects are NOT expanded — recorded limitation, filed
   to the backlog (§8). A `echo $(gh issue list)` line classifies on
   `echo` and is allowed; the gap is named here and in
   `harness/README.md`, never silently.

The deny rule — a segment denies iff the INVOKED program matches one
of exactly three rules:

- `GH`: the program token's basename is `gh` — plain `gh`,
  path-qualified `/usr/bin/gh`, `./bin/gh` all deny (the acceptance
  list's "path-qualified" row).
- `CARGO`: the program token's basename is `cargo`. Design §14 says
  "a bare `cargo`"; this plan reads "bare" as *directly invoked* —
  contrasted with the sanctioned gate wrappers
  (`scripts/memory-gate.sh cargo …`, `scripts/run-quality-gates.sh
  cargo …`), which are allowed because their segment's invoked program
  is the wrapper script, not cargo. A path-qualified cargo
  (`/usr/local/bin/cargo build`) therefore denies too — recorded
  reading, not a list change.
- `GIT_PUSH`: the program's basename is `git` AND, walking its
  arguments with the value-taking global options consumed
  (`-C V`, `--git-dir V`, `--work-tree V`, `-c NAME=VALUE`; the `=`
  forms are self-contained; `--no-pager`, `--bare`, `--version`,
  `--exec-path[=V]` skip themselves), the first remaining non-flag
  token equals `push`.

Everything else allows — every `harness …` verb, `uv run …`,
`git status`/`commit`/`add`, `scripts/memory-gate.sh …`,
`scripts/run-quality-gates.sh …`, and any line that merely mentions
the words without invoking them (`echo "do not run gh"` classifies on
`echo`). A mention inside a segment does not leak: the segment's
program decides, never a substring scan.

### D3 — The decision table (pinned row by row; typed assertions only)

| # | Command line | Verdict (rule) |
|---|---|---|
| 1 | `gh issue list` | Denied(GH) |
| 2 | `/usr/bin/gh issue list` | Denied(GH) |
| 3 | `./bin/gh pr checks` | Denied(GH) |
| 4 | `FOO=1 gh issue list` | Denied(GH) |
| 5 | `FOO=1 BAR=2 gh api repos/x/y` | Denied(GH) |
| 6 | `env FOO=1 gh issue list` | Denied(GH) |
| 7 | `cd /repo && gh pr checks` | Denied(GH) |
| 8 | `true; gh issue list` | Denied(GH) |
| 9 | `echo x | gh issue view 1` | Denied(GH) |
| 10 | `sh -c "gh issue list"` | Denied(GH) |
| 11 | `bash -c 'gh pr merge 1 --rebase'` | Denied(GH) |
| 12 | `cd a\ngh issue list` (multiline) | Denied(GH) |
| 13 | `git push origin main` | Denied(GIT_PUSH) |
| 14 | `git -C /repo push` | Denied(GIT_PUSH) |
| 15 | `git --git-dir=/x push` | Denied(GIT_PUSH) |
| 16 | `sh -c "git push"` | Denied(GIT_PUSH) |
| 17 | `cargo build` | Denied(CARGO) |
| 18 | `/usr/local/bin/cargo test` | Denied(CARGO) |
| 19 | `sh -c 'cargo nextest run'` | Denied(CARGO) |
| 20 | `scripts/memory-gate.sh cargo clippy --workspace` | Allowed |
| 21 | `scripts/run-quality-gates.sh cargo nextest run --workspace` | Allowed |
| 22 | `harness issue rank` | Allowed |
| 23 | `uv run harness enforce check` | Allowed |
| 24 | `uv run pytest .` | Allowed |
| 25 | `git status` / `git commit -m x` / `git add -A` | Allowed |
| 26 | `echo "do not run gh"` | Allowed |
| 27 | `grep -r gh logfile` | Allowed |
| 28 | `echo $(gh issue list)` | Allowed — recorded D2 limitation (backlog) |
| 29 | `` (empty / whitespace) | Allowed |

Rows 28's allowance is the documented gap, not a licence: the backlog
issue (§8) owns extending the classifier.

### D4 — The exact workspace config block

New file `.zcode/config.json` (force-added past `.gitignore:35`, as
the agent definitions were — design fact 26), exactly:

```json
{
  "hooks": {
    "enabled": true,
    "events": {
      "PreToolUse": [
        {
          "matcher": "Bash",
          "hooks": [
            {
              "type": "process",
              "command": "uv",
              "args": ["run", "--directory", "harness", "harness", "enforce", "check"],
              "timeoutMs": 10000
            }
          ]
        }
      ]
    }
  }
}
```

Shape citations: `09-hooks.md:9-30` (the config example) and design
doc `hooks.md:84-112` (`process` = `command` + `args[]`; stdin JSON;
`timeoutMs`). The command is the harness package's own spelling —
`uv run --directory harness harness enforce check` — resolved from the
session working directory. Recorded limitations: (i) a session rooted
deeper than the checkout root resolves `harness/` against its own cwd;
`uv` then fails with a nonzero (non-2) exit and ZCode's default
fail-open applies — sessions in this repo root at the checkout, so
this is the degenerate case; (ii) `uv` absent ⇒ same fail-open path
(the posture of every hook in this repo: cannot-check never masquerades
as red); (iii) the hook requires the one-time trust grant (§2.1) — an
operator step at merge time, recorded in `harness/README.md`; a
re-edit of the config re-binds the digest and needs a re-grant.

What the hook does to THIS checkout's sessions, stated plainly for the
law texts (dispatcher fact 5): every ZCode session rooted in this
checkout — the dispatcher's included — gets `gh`/bare-`cargo`/`git
push` Bash calls denied. No dispatcher exemption exists or is
implemented; the dispatcher's duties all have harness verbs (`pr
wait`, `pr merge`, `dispatch finish`, the `issue` verbs), whose Bash
spellings invoke `uv`/`harness` and classify allowed.

### D5 — The opencode counterpart: real rules, plus the recorded limitation

The four roster agents
(`.opencode/agents/harness-{planner,implementer,reviewer,fixer}.md`)
switch from the legacy map form to the V2 list form, each carrying
exactly:

```yaml
permissions:
  - action: edit
    resource: "*"
    effect: allow
  - action: shell
    resource: "*"
    effect: allow
  - action: shell
    resource: "gh *"
    effect: deny
  - action: shell
    resource: "cargo *"
    effect: deny
  - action: shell
    resource: "git push *"
    effect: deny
```

Ordering is load-bearing (last match wins, broad rules first —
`docs/permissions/`): `gh issue list` matches `*` (allow) then `gh *`
(deny) ⇒ denied; `scripts/memory-gate.sh cargo test` matches `*` only
⇒ allowed; `git status` ⇒ allowed; bare `git push` matches
(`git push *` also matches the bare command) ⇒ denied. Citations:
`https://opencode.ai/docs/agents/` (frontmatter list form), 
`https://opencode.ai/docs/permissions/` (V2 `shell` action, three
required fields, glob semantics incl. trailing-` *` bare-command
matching, scanner-split compound commands, last-match-wins, agent
rules appended after global rules), design plan fact 23 (the list form
measured on this box's installed 1.18.32).

Recorded limitation (goes into `harness/README.md`): opencode's
scanner matches command strings; whether it normalizes env-prefixed
(`FOO=1 gh …`) and path-qualified (`/usr/bin/gh …`) spellings on
1.18.32 is UNVERIFIED — the ZCode classifier covers those spellings,
the opencode rules cover the plain and scanner-split compound
spellings, and the gap is a follow-up issue (§8). "Unanalyzable"
commands fail closed when a deny applies (docs) — conservative,
accepted.

### D6 — The commit-msg hook's installation

`git mv harness/hooks/commit-msg .githooks/commit-msg` (one file; no
drift copy), plus:

- The moved shim's header comment updates to past-tense live state,
  citing ruling Q9 and #2395 (and keeps the "could not check is never
  conflated with red" posture text).
- `tests/scripts/harness-commit-msg-shim-test.sh`: row 0 flips — the
  shim must exist at `.githooks/commit-msg` and `harness/hooks/`
  must NOT carry it (installed exactly once); the run path points at
  the new location; all other rows keep their law (refuse on lint
  exit 1, skip-when-uv-absent, could-not-run skips). CI keeps running
  the file from the `check` job unchanged (#1675: every
  `tests/scripts/*-test.sh` runs there).
- ShellCheck: `.githooks/*` is in the hook's own pinned lint set
  (`pre-commit:72-75`) and in CI's spelling
  (`uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
  tests/scripts/*.sh .githooks/*`); the shim contains no comment line
  starting with the word "shellcheck" (the `.githooks/pre-commit:56-59`
  NOTE's law), and no comment line may gain one.
- Activation mechanics: `core.hooksPath` already points at
  `.githooks` (the pre-commit hook runs today); the file's existence
  switches commit lint on for every commit in every worktree. From
  the installation commit onward stage 2's own subjects are linted —
  all are conforming `<type>(harness): …` subjects.

### D7 — The filing step (search-first, full label set, run events)

New module `harness/src/harness/dispatch/filing.py`, composed of the
GitHub layer (it re-implements nothing — the stage-3 SRP line):

```python
@dataclass(frozen=True)
class FiledNew:
    item: OutOfScopeItem
    issue: IssueRef

@dataclass(frozen=True)
class FiledComment:
    item: OutOfScopeItem
    issue: int
    comment: CommentRef

FilingOutcome = FiledNew | FiledComment

def file_out_of_scope(client, *, report, run_id, chunk, stage, pr) -> tuple[FilingOutcome, ...]
```

Per `OutOfScopeItem` of a VERIFIED stage report:

1. Search first (AGENTS §7's law doing double duty — it is also what
   makes a resumed run idempotent): the open-issue corpus via
   `issue_corpus_argv` + `rank_candidates(item.title, corpus,
   threshold=client.policy.similarity_threshold)` (0.5, `gh/client.py:72`).
2. Hit ⇒ `issue_comment(client, hit.number, body)` where body is the
   finding's body plus the origin line `Filed by the taskboard
   pipeline harness from run <run_id> (chunk <n>, stage <m>[, PR
   <pr>]).` — the marker scan makes a replay a zero-write no-op.
3. No hit ⇒ `issue_create(client, title=item.title, body=<same body>,
   labels=FILED_OUT_OF_SCOPE_LABELS, confirm_not_duplicate=True)` —
   the step already searched, so the guard's refusal is bypassed
   deliberately; the label validator still runs first and its refusal
   is impossible for the constant set (drift-pinned, below).
4. The label constant lives in `config.py` beside the project's other
   facts:

   ```python
   FILED_OUT_OF_SCOPE_LABELS = ("backlog", "dx", "p3", "effort:low", "scope:existing")
   ```

   Recorded rationale: the uniform-categorisation law (AGENTS §7)
   requires a complete set AT FILING TIME, and the block's grammar is
   `{title, body}` (design §12) — the harness cannot judge
   category/effort honestly, so it files the conservative default
   (the finding rode pipeline work ⇒ `dx`; deferred-from-chunk ⇒
   `p3`/`effort:low`; an improvement of an existing surface ⇒
   `scope:existing`) with the origin run/chunk/stage in the body so
   triage re-categorises with full context (the law's own correction
   path). A drift test pins the set against `LABEL_KINDS` (exactly one
   label per required kind).
5. Receipts: one NOTE run event per item —
   `{"verb": "dispatch.filing", "outcome": "created"|"commented",
   "issue": <n>, "title": <t>}` with `run_id` attached (the prewarm
   NOTE idiom, `orchestrator.py:627-634`). The gh layer's own
   `gh.read`/`gh.write` events ride `GhClient` as for any verb.
6. Failure posture: a filing failure (transport, refusal) is best-effort
   — a NOTE with `"outcome": "failed"` and the typed error class name,
   never an exception out of `file_out_of_scope`. Rationale and
   precedent: the stage is already verified; prewarm failures record
   and never block (`orchestrator.py:623-634`); the gh events and the
   closure comment keep the trail.
7. Empty list ⇒ zero gh calls and zero filing events (the acceptance's
   "an empty list makes zero calls").
8. A REFUSED (malformed) block files nothing: a string-entry
   `out_of_scope` is `ReportMalformed` (`report_block.py:221-233`),
   which fails the stage via `verify.py:112-125` before any filing
   seam is reached; the fixup loop carries the finding. Filing is
   defined only for verified reports (dispatcher fact 3 resolved).

Wiring: `_run_stage` calls it after the `STAGE_VERIFIED` transition
when `verification.report` is not None (stages 1–3);
`_run_compressed_stage` calls it ONCE after the stage-2 transition
(the compressed walk's stage-3 re-verification re-reads the same
report and must not re-file; the comment path's marker scan would
absorb an accidental double-file as a replay, and a re-created issue
is prevented by search-first finding the just-filed issue at
similarity 1.0 — but the single call site is the contract).

### D8 — The law edits (exact texts; each edit names its ruling)

The dispatch plan §12 item 5 names the set; stage 3's checklist
requires `git diff origin/main…HEAD -- AGENTS.md docs/agent_dispatch.org
.artifacts/templates/` to show ONLY these. Findings recorded first:
`docs/agent_dispatch.org` carries NO per-stage backlog bullet today
(grepped — the standing authorization lives in AGENTS.md §7 and the
dispatch-plan template), so its edit lands as one appended sentence in
§10 (the harness section, the natural home); AGENTS.md §10 contains no
matching text at all (it is the gates section), so it is NOT edited —
recorded deviation from §12 item 5's "and §10" reading, §9. AGENTS.md
§8's cross-reference sentence ("Creating or commenting on GitHub
issues … always permitted and expected (see §7's standing
authorization)") stays true under the §7 edit and is not touched.

1. **AGENTS.md §7** (ruling Q5): the standing-authorization bullet
   gains, after "Report the issue numbers in the final report.":

   > **Harness-dispatched stage sessions (ruling Q5, 2026-12-29;
   > enforced since #2395):** these agents do not call `gh` — the
   > workspace hook denies it (`.zcode/config.json`, a `PreToolUse`
   > `Bash` matcher over `harness enforce check`, also denying a bare
   > `cargo` and `git push`), and opencode roster agents carry the
   > same deny rules. Their findings travel in the hand-off block's
   > `out_of_scope` field (`{title, body}` per finding), and the
   > dispatch pipeline files each one — search-first, full label set —
   > through the GitHub layer. The duty for the dispatcher,
   > interactive sessions, and the harness itself is unchanged.

2. **`docs/agent_dispatch.org` §10** (ruling Q5): append one sentence:

   > From the cutover (#2395, ruling Q5) dispatched stage sessions
   > lose `gh`: the workspace `PreToolUse` hook denies `gh`, a bare
   > `cargo`, and `git push` in every session rooted in this checkout,
   > the dispatcher's included (its duties have harness verbs — `pr
   > wait`, `pr merge`, `dispatch finish`, the `issue` verbs), and a
   > stage's out-of-scope findings ride the hand-off block's
   > `out_of_scope`, which the pipeline files search-first with the
   > full label set.

3. **The dispatch-plan template** (`.artifacts/templates/dispatch-plan.md`,
   ruling Q5): item 0 of the shared execution model becomes:

   > 0. **Every stage, every agent**: out-of-scope findings reach the
   >    tracker the moment they are discovered, without asking (AGENTS
   >    §7 standing authorization): interactive sessions open
   >    `backlog:` GitHub issues (or comment on existing ones);
   >    harness-dispatched stage sessions put them in the hand-off
   >    block's `out_of_scope` and the pipeline files them (ruling Q5,
   >    #2395). "No push / no PR" governs git refs only — never issues.

   and each of the three prompt templates' backlog step (1.1/6, 1.2/6,
   1.3/7) becomes:

   > Backlog duty: see every out-of-scope finding reach the tracker
   > autonomously (AGENTS §7 standing authorization) — open/comment on
   > `backlog:` GitHub issues when your session can call `gh`; a
   > harness-dispatched stage puts it in the report block's
   > `out_of_scope` instead (ruling Q5, #2395). "No push" never means
   > "no issues"; report the numbers where filing happened.

4. **The three stage digests** (ruling Q5; each keeps its
   `[src: AGENTS.md §7]` citation and the size cap):
   - `planner.md` / `implementer.md` rules line becomes:
     > - Out-of-scope findings ride the hand-off block's
     >   `out_of_scope` (harness-dispatched stages; the harness files
     >   them); otherwise open `backlog:` issues (search first).
     >   [src: AGENTS.md §7]

     (`planner.md` has 100 bytes of headroom; this edit adds ~50 —
     stage 2 re-runs the drift gate and `wc -c` after the edit.)
   - `reviewer.md`'s read-on-demand line becomes:
     > - `AGENTS.md` §7 — when an out-of-scope finding must reach the
     >   tracker interactively; harness stages ride the hand-off block
     >   instead.

5. **The commit-msg activation** is itself a §20 law retirement
   (ruling Q9): the row "The disabled `commit-msg` shim (Q9) |
   switched on" is discharged by D6; the shim's own header comment
   names Q9. No further law text names the disabled shim.

### D9 — The trial run (two runs: the started one and the enforcement-observed one)

The trial target is a real docs-only chunk the dispatcher names
(prompt 11.3's TRIAL markers carry its dispatch-plan path and chunk
id). Constraints the naming must satisfy (recorded so the dispatcher
can pick): docs-only — the compressed walk refuses anything else
(`NotDocsOnly`, `orchestrator.py:223-238`); a chunk heading the
dispatch-plan parser accepts; its issue number under milestone
`pipeline-harness` (the `--milestone` flag assigns it). The runner is
opencode (dispatcher fact 4: `llm probe` ok; zcode not logged in).

Run 1 — started by stage 3, per the verbatim prompt 11.3 ship step:
`uv run harness dispatch run --plan <named plan> --chunk <id>
--compressed --milestone pipeline-harness` from `harness/`, in the
background; stage 3 records the run id and ends. Recorded limitation
(dispatcher fact 1): at trial time this chunk's PR is unmerged, so the
run's lane — created off the fetched `origin/main`
(`worktrees/lifecycle.py:415`; the stage agent spawns with the lane as
cwd, `dispatch/agents.py:461`/`:733`) — carries NEITHER
`.zcode/config.json` NOR the amended `.opencode/agents` deny rules.
**No enforcement reaches that run's agent.** What run 1 then proves:
the pipeline end-to-end under the real runner (spawn, gates, report
parsing, the filing step against live GitHub, PR, closures-prep) —
Q5's "see if everything still works" for the machinery; enforcement
itself is proven in-lab (the decision-table tests, the config dry-run
test, the by-hand dry runs quoted in commit bodies). The lane pre-warm
costs ~460+ s and 27–33 G under the gate lock (dispatcher fact 2); no
other cargo work overlaps it.

Run 2 — the enforcement-observed trial, owned by the dispatcher after
the merge: re-run the same command on the merged base. A fresh lane
off the NEW `origin/main` then carries the committed
`.zcode/config.json` and the deny-rule roster agents, so the trial's
opencode agent meets the deny rules directly; any `gh`/`cargo`/`git
push` attempt it makes is denied by its own runner's permission
system, and the harness-side hook additionally stands guard for any
zcode session rooted in the checkout. Run 2's record (run id, denials
observed, issues filed from the hand-off blocks) lands in the at-merge
closure comment on #2395 together with run 1's. The two runs are
serialized by construction (the second starts only after the merge);
each pays its own pre-warm — accepted cost, recorded here.

Also recorded (fact 5): from the merge, the dispatcher's own session
in this checkout is under the hook — direct `gh …` Bash calls are
denied; the dispatcher's duties ride the harness verbs, and interactive
`gh` needs escape only via the operator's own judgment (none is
built).

## 4. TDD plan — behaviours, tests, RED→GREEN order

Rules in force (design §15; AGENTS §5 applied to Python): typed
assertions only (variants, exit codes, structure — never message
text); no network; no sleeps; fakes over mocks; every `gh` child in
the orchestrator/filing tests is scripted (`intercept.py` refuses
unscripted `gh` children — dispatcher fact 6); fixtures embed real
corpus shapes. Order of work = the RED→GREEN order below (prompt
11.2 step 5). TDD: the test is written first and fails for the named
reason, then the module lands.

### Phase A — the classifier and the payload (D1/D2/D3)

New `harness/tests/test_enforce_classify.py` — one test per row of
the D3 table, `test_row<NN>_<slug>` (e.g. `test_row04_env_prefixed_gh_denied`,
`test_row20_memory_gate_wrapper_allowed`), each asserting the typed
verdict (`isinstance(v, Denied) and v.rule is DenyRule.GH`, or
`isinstance(v, Allowed)`). RED: module missing ⇒ ImportError.
GREEN: `enforce.py` lands with the scanner.

New `harness/tests/test_enforce_payload.py`:

- `test_payload_reads_both_field_spellings` — snake and camel payloads
  both yield `HookPayload(tool_name="Bash", command=…)`.
- `test_payload_string_tool_input_is_decoded` — `tool_input` as a JSON
  string decodes.
- `test_payload_errors_are_typed` — invalid JSON / missing tool name /
  non-object tool_input / missing command each yield `PayloadError`
  with the D1 reason values (structural assert on the field, not text
  matching of a message).
- Fixtures: sample payloads as module-level dicts built in-test (the
  §2.1 field set) — plus one REAL-shaped fixture
  `harness/tests/fixtures/hook_payloads.py` providing
  `pretooluse_bash(command)` and `pretooluse_other(tool="Read")`
  builders carrying the full field set (both spellings) so the CLI and
  dry-run tests share one corpus.

New `harness/tests/test_enforce_cli.py` (the verb wiring; extends the
`test_cli.py` table-driven idiom):

- `test_enforce_check_denies_gh_payload_exit_2` — `--payload-file`
  with a `gh` payload; exit code 2; `--json` payload's verdict field
  is the typed deny name.
- `test_enforce_check_allows_harness_payload_exit_0` — exit 0.
- `test_enforce_check_payload_error_is_tooling_exit_5` — exit 5; the
  JSON error document's typed error kind is the payload-error name.
- `test_enforce_check_reads_stdin_without_flag` — `monkeypatch` of
  `sys.stdin` with the fixture payload; exit codes as above.
- RED: unknown verb ⇒ the table lookup fails (typed Usage). GREEN:
  the `("enforce", "check")` `VerbSpec` lands in `cli.py` (no logic —
  parse, call `enforce`, render).

### Phase B — the workspace hook config (D4)

New `harness/tests/test_workspace_hook_config.py`
(`_REPO_ROOT = Path(__file__).resolve().parents[2]`, the
`test_harness_read_skill.py` idiom):

- `test_workspace_hook_config_parses` — the file exists at
  `<repo>/.zcode/config.json`, is valid JSON, `hooks.enabled is True`.
- `test_matcher_is_exactly_bash_and_process_hook_calls_enforce` — one
  PreToolUse entry, `matcher == "Bash"`, its hook is
  `type == "process"` with `command == "uv"` and
  `args == ["run", "--directory", "harness", "harness", "enforce",
  "check"]` and a `timeoutMs` present.
- `test_hook_dry_run_denies_gh_and_allows_harness` — the REAL dry run
  the acceptance asks for: `subprocess.run` of exactly the config's
  `[command, *args]` with cwd = repo root, stdin = the fixture gh
  payload ⇒ exit 2; again with a `harness issue rank` payload ⇒ exit
  0. No network, no sleep; `uv` resolves the pinned venv (warm after
  the lint steps; CI's harness steps provision uv). RED: config file
  missing ⇒ the first two fail; the dry run fails on the missing
  verb. GREEN: config lands, force-added (`git add -f`); the dry run
  passes through the real CLI.

### Phase C — the opencode rules (D5)

Extend `harness/tests/test_roster_agents.py`:

- `test_roster_permissions_carry_the_deny_rules` — each of the four
  agents: `permissions` is a list of `{action, resource, effect}`
  dicts containing, for each of `gh *`, `cargo *`, `git push *`, a
  rule `action == "shell"` / `effect == "deny"`, plus one
  `("shell", "*", "allow")` and one `("edit", "*", "allow")` rule,
  with the allow-`*` rule's index BEFORE every deny rule's index
  (last-match-wins correctness is an ordering fact — structural).
- `test_no_legacy_permission_map_remains` — `permissions` is a list
  (the legacy `bash:`/`edit:` map form is gone).
- RED: the current map form fails the list-shape assertions. GREEN:
  the four frontmatters land (D5's exact block).
- If any existing row pins the map form, it is UPDATED with the change
  (the new assertions are strictly stronger — not a weakening).

### Phase D — the filing step and its wiring (D7)

New `harness/tests/test_dispatch_filing.py` (GhClient over
`InterceptRunner`, the `test_gh_issues.py` idiom; request payloads
captured with `CapturingRunner`):

- `test_files_new_issue_with_full_label_set_when_no_hit` — corpus
  search returns `[]`; the POST is scripted; the captured request
  payload's `labels` equals `FILED_OUT_OF_SCOPE_LABELS` exactly; the
  typed outcome is `FiledNew`; one NOTE event
  (`verb=dispatch.filing, outcome=created`).
- `test_comments_on_search_hit_instead_of_creating` — corpus contains
  a same-title issue; only the comment POST is scripted (a create
  would run dry and fail loudly); typed `FiledComment` carries the
  existing issue's number.
- `test_search_first_makes_resume_idempotent` — corpus contains the
  just-filed issue (similarity 1.0); outcome is `FiledComment` on it
  (the re-run path files nothing twice).
- `test_empty_out_of_scope_makes_zero_calls` — empty tuple in,
  `()` out, zero scripted-consumption (the runner records no gh
  children).
- `test_filing_failure_is_a_note_never_an_exception` — the scripted
  gh child fails (F3 shape, `fixtures/gh_json.py`); the call returns
  outcomes with the failure recorded as the NOTE's
  `outcome == "failed"`; no raise.
- `test_filed_labels_satisfy_the_schema` — `validate_labels(
  FILED_OUT_OF_SCOPE_LABELS) == []` and the set has exactly one label
  of each `LABEL_KINDS` kind (the D7 drift pin; pure, no client).

Extend `harness/tests/test_dispatch_orchestrator.py` (the
`dispatch_world` idiom; script every gh child — fact 6):

- `test_verified_stage_report_files_out_of_scope_entries` — the
  fixture stage report (the world's `on_exit` hook produces the
  final message) carries one `out_of_scope` item; the corpus and POST
  children are scripted; the run's gh children show
  search-then-create; the filing NOTE event is in the event stream
  (`show_events`).
- `test_empty_out_of_scope_list_makes_no_filing_calls` — empty list;
  no filing events; the gh-child argv list shows no corpus search
  beyond the run's own scripted reads.
- `test_malformed_out_of_scope_files_nothing` — the stage agent's
  final message carries the REAL string-entry corpus block (fixture
  below); the run fails typed (`verify:ReportMalformed` — the
  existing finding name); zero filing gh children.
- Fixtures: copy the dispatcher's preserved corpus files UNCHANGED
  into `harness/tests/fixtures/stage-reports/`:
  `chunk-9-stage-3.md` (the string-entry block; parses into
  `ReportMalformed`) and `chunk-9-stage-3-RESUMED.md` (the mapping
  form; parses — the positive fixture). Real corpus, both directions
  of the drift gate (the `test_collect_status_fixtures.py` precedent).
  RED: the filing module/wiring missing ⇒ the first two tests fail on
  the missing call; the third already passes (the finding exists
  since chunk 8) and stays as the regression pin. GREEN: `filing.py`
  + the two orchestrator call sites.

### Phase E — the commit-msg installation (D6)

- `tests/scripts/harness-commit-msg-shim-test.sh` row 0 flips FIRST
  (RED: `.githooks/commit-msg` missing): "the shim is installed at
  `.githooks/commit-msg` exactly once (and `harness/hooks/` no longer
  carries it)". GREEN: the `git mv` + header comment update + the
  run-path flip. Rows 1–6 keep their law unchanged (refuse/skip
  semantics are the shim's, not the path's).
- ShellCheck cleanliness of the moved file is enforced by the
  pre-commit hook itself (`.githooks/*` lint block) at the very commit
  that moves it — the hook is its own gate here; CI's pinned spelling
  is the oracle (quoted in prompt 11.3d).

### Phase F — the law edits (D8), each its own commit

No tests observe prose; the gates that observe them:
`scripts/stage-digest-check.sh --self-test && scripts/stage-digest-check.sh`
(the digests' size caps and citation resolution — run after every
digest edit), the `test_gh_labels.py` drift gate (AGENTS §7's label
table must stay intact — the §7 edit touches prose BELOW the table
and must not disturb `| Kind | Labels | Rule |` parsing), and stage
3's diff-shape check (`git diff origin/main…HEAD -- AGENTS.md
docs/agent_dispatch.org .artifacts/templates/` shows exactly the D8
list). Commit order: (1) AGENTS.md §7; (2) agent_dispatch.org §10;
(3) the dispatch-plan template; (4) the three digests (one commit;
body cites Q5 and lists the three files). Every commit body names
ruling Q5 (or Q9 for D6's activation commit).

### Phase G — the by-hand dry runs (acceptance evidence, quoted in commit bodies)

Stage 2 runs, and quotes command + exit code in the body of the
commit that lands the config (acceptance item 3):

```sh
printf '%s' '{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"gh issue list"},"cwd":"/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-cutover"}' \
  | (cd <repo-root> && uv run --directory harness harness enforce check); echo exit=$?
printf '%s' '{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"harness issue rank"},"cwd":"…"}' \
  | (cd <repo-root> && uv run --directory harness harness enforce check); echo exit=$?
```

Expected: `exit=2` (deny, reason on stderr) and `exit=0`. The payload
shape is §2.1's, not a guess.

## 5. File-by-file change list (stage 2's diff shape)

| File | Change |
|---|---|
| `harness/src/harness/enforce.py` | NEW: payload parse, classifier, verdicts (~200 lines) |
| `harness/src/harness/dispatch/filing.py` | NEW: `file_out_of_scope` + typed outcomes (~120) |
| `harness/src/harness/cli.py` | `("enforce", "check")` VerbSpec + `_run_enforce_check` (~45) |
| `harness/src/harness/config.py` | `FILED_OUT_OF_SCOPE_LABELS` + comment (~8) |
| `harness/src/harness/dispatch/orchestrator.py` | two filing call sites + import (~20) |
| `.zcode/config.json` | NEW, force-added (~20) |
| `.opencode/agents/harness-{planner,implementer,reviewer,fixer}.md` | permissions list form (4 × ~10) |
| `.githooks/commit-msg` | moved from `harness/hooks/commit-msg`, header updated (~30) |
| `tests/scripts/harness-commit-msg-shim-test.sh` | row 0 + path flip (~15 changed) |
| `harness/tests/test_enforce_classify.py` | NEW (~180) |
| `harness/tests/test_enforce_payload.py` | NEW (~90) |
| `harness/tests/test_enforce_cli.py` | NEW (~80) |
| `harness/tests/test_workspace_hook_config.py` | NEW (~90) |
| `harness/tests/fixtures/hook_payloads.py` | NEW (~60) |
| `harness/tests/fixtures/stage-reports/chunk-9-stage-3.md`, `-RESUMED.md` | NEW, copied unchanged (~80) |
| `harness/tests/test_dispatch_filing.py` | NEW (~200) |
| `harness/tests/test_dispatch_orchestrator.py` | 3 tests + scripting helpers (~120) |
| `harness/tests/test_roster_agents.py` | 2 tests + shape updates (~60) |
| `AGENTS.md`, `docs/agent_dispatch.org`, `.artifacts/templates/dispatch-plan.md`, 3 digests | D8 texts (~45) |
| `harness/README.md` | enforcement section: the hook, trust, opencode limitation, fail-open posture (~30) |

Estimated total: **≈1,200–1,400 lines**, about half tests. Goldens
touched: none (no UI/golden surface). Rust-relevant paths staged:
none (the hook's clippy admission stays `preflight`/`skip`; prompt
11.2's hard rule).

## 6. Risks

1. **Digest cap**: `planner.md` sits at 3,484/3,584 B; the D8 edit
   adds ~50 B. Mitigated: sized here; stage 2 verifies with the drift
   gate and shrinks the line (never the citation) if needed.
2. **opencode version drift**: the deny-rule shape is documented for
   V2 and measured on this box (fact 23), but 1.18.32's exact scanner
   normalization of env-prefixed/path-qualified spellings is
   unverified — recorded as D5's limitation and a backlog issue; run 2
   (post-merge) is the live observation point.
3. **Hook trust not granted** ⇒ the hook silently fails open: the law
   texts describe what the hook does; the README names the grant
   ceremony as the operator step; the closure comment on #2395 records
   whether it was granted before run 2.
4. **Exit-2 collision** with the CLI's PENDING slot: documented at the
   verb (D1); the CLI test pins the hook contract's 2.
5. **`uv` unavailable in a hook context** ⇒ fail-open: same posture as
   every skip-with-notice hook in this repo; recorded in README.
6. **Filing against live GitHub in the trial**: best-effort by D7;
   failures are NOTEs, and the trial's filings are visible in the
   closure comment either way.
7. **Two trial runs' pre-warm cost** (fact 2): serialized by
   construction; the dispatcher schedules run 2 after the merge with
   no cargo work overlapping.

## 7. Open questions — all resolved

Every open question the dispatch message and §12 posed is settled by
D1–D9 above; each carries its rationale in place. The three
prompt-mandated resolutions called out explicitly:

- Payload schema: D1 (with §2.1's file:line citations).
- Filing behaviour on a refused block: D7.8 — files nothing; the typed
  finding fails the stage; the fixup loop carries it.
- Enforcement reaching the trial agent: D9 — it does not, in run 1
  (recorded limitation with the acceptance evidence substitution); it
  does in run 2, which the dispatcher owns post-merge.

## 8. Backlog findings (filed during planning; numbers in the report)

1. Classifier coverage gaps: command substitution `$(…)`/backticks,
   `sudo`, leading redirects, process substitution — a deny evaded by
   those spellings is possible today; the row set is extensible by
   design.
2. opencode scanner normalization verification (env-prefixed and
   path-qualified program spellings) on the installed 1.18.32.

Both are searched first and filed as `backlog:` issues with the full
label set per AGENTS §7; the final report carries the numbers.

## 9. Deviations from the origin (each with a recorded reason)

1. §12 item 5's "AGENTS.md … §10": AGENTS.md §10 (gates) carries no
   rule text this chunk re-rules; it is not edited (D8's finding).
   The substantive edit set is unchanged: the standing authorization,
   the corresponding law prose, the template's backlog lines, and the
   digests.
2. §12 item 5's "docs/agent_dispatch.org's corresponding bullets": no
   per-stage backlog bullet exists in that file; the edit lands as one
   appended sentence in §10 (D8.2) — the section that already records
   what the harness owns.
3. Design §14's "a trial run under enforcement": run 1 (the
   prompt-mandated, stage-3-started run) cannot carry in-lane
   enforcement pre-merge (dispatcher fact 1); the enforcement-
   observed evidence moves to run 2, owned by the dispatcher
   post-merge (D9). Q5's intent — "see if everything still works" —
   is answered by run 1's end-to-end machinery proof plus run 2.
4. Design §14's "a bare `cargo`": read as *directly invoked* (basename
   match), not *exactly the token* `cargo` — path-qualified cargo
   denies. Reason: the contrast in the origin is with the gate
   wrappers (which remain allowed because their segment's program is
   the wrapper), and a path-qualified cargo is cargo invoked directly
   (D2).
5. The dispatch-plan template's generic prompt blocks (1.1/6, 1.2/6,
   1.3/7) are edited so they teach BOTH worlds (gh-capable interactive
   sessions and enforced harness stages) — §12 item 5 names "the
   template's 'Backlog duty' lines" without enumeration; all four
   backlog-duty lines (item 0 + three prompts) are in D8.3.

## 10. Acceptance cross-walk (stage 3 reviews against dispatch §12's checklist)

| Checklist item | Where this plan settles it |
|---|---|
| commit-msg installed once; refuse/skip proven; ShellCheck clean | D6, Phase E |
| decision table pinned row by row, typed | D3, Phase A |
| payload schema from ZCode source with file:line; dry run quoted in a commit body | §2.1, Phase G |
| workspace config parses; enabled; matcher exactly `Bash`; dry run denies/allows | D4, Phase B |
| every law edit traces to Q5/Q9; digest check green | D8, Phase F |
| filing step search-then-create via the wrapper; zero calls on empty | D7, Phase D |
| trial run started by stage 3, observed by the dispatcher; record in the closure comment | D9 |

The stage prompts themselves are dispatch plan §12's Prompts 11.1–11.3
verbatim — this plan adds none.
