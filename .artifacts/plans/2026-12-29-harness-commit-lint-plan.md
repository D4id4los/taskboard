# [Plan] Harness commit lint — chunk 6 (`dx/harness-commit-lint`, #2388)

Stage-1 plan for dispatch chunk 6 of the pipeline-harness implementation
plan (`.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
§7 — the stage prompts live there verbatim and are cited, not rewritten).
Normative origin: design plan
`.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` §11 (this
chunk), §3 (P1–P9), §4 (package layout, module law, exit codes), §15
(testing strategy), §17 Q9 (the shim is built disabled). Worktree:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-commit-lint`,
branched off fetched `origin/main` @ `bbd338637` (chunk 5 landed).

## 0. Scope and deliverable

Chunk 6 delivers, per dispatch §7 "Covers":

1. `harness/src/harness/commitlint/lint.py` — the pure message lint
   (measured subject rules, `MissingBody`) and the pure diff lint (the
   SPDX tier of a new `.rs` file by crate; the `forbid(unsafe_code)`
   warning).
2. `harness/src/harness/commitlint/range.py` — enumerating a commit
   range and reading each commit's message and added files through the
   injected runner.
3. Verbs: `harness commit lint --message-file <f>`,
   `harness commit lint --range <base>..<head>`, `harness commit make
   --message-file <f> -- <paths…>` (plus `--all`).
4. `harness/hooks/commit-msg` — the shim, built and tested, living
   OUTSIDE `.githooks/` until ruling Q9 (cutover chunk #2395).

**Explicit non-goals** (dispatch §7): no enabling of the hook; no
change to `.githooks/`; no rule below the measured 99 % conformance; no
body-length or case rules. Size S; no runtime dependencies added
(`[project] dependencies` stays empty); no log-store writes (decision
D13).

## 1. Measured conformance data (recorded before any rule)

Design §11: subject rules are data-driven — a rule is admitted only at
≥ 99 % conformance over landed subjects. Measured 2026-12-29 on this
worktree's fetched `origin/main` @ `bbd338637` (`git log
--format=%H%x00%s%x00%b origin/main`, 4,302 commits; scratch analysis
under `/var/tmp/commit-lint-measure/`, not committed). Parse: split the
subject at the first `": "`; the header must be `<type>` or
`<type>(<scope>)`; type set = {feat, fix, refactor, test, docs, ci,
chore}.

| Candidate rule | Conforming | Total | Rate | ≥ 99 % | Admission |
|---|---|---|---|---|---|
| Type token in the seven (`BadType` outliers) | 4288 | 4302 | 99.67 % | yes | **violation** |
| Non-empty scope (`MissingScope` outliers) | 4274 | 4302 | 99.35 % | yes | **violation** |
| Empty scope (`EmptyScope` outliers) | 4302 | 4302 | 100.00 % | yes | **violation** |
| `": "` separator present, header well-formed (`MissingSeparator` outliers) | 4299 | 4302 | 99.93 % | yes | **violation** |
| No WIP marker, case-insensitive word token (`WipSubject` outliers) | 4302 | 4302 | 100.00 % | yes | **violation** |
| Subject ≤ 72 chars | 2732 | 4302 | 63.51 % | **no** | **warning only** (design §11 fixes the threshold; a violation would reject 36.49 % of real history) |
| Body present (`MissingBody` outliers) | 3980 | 4302 | 92.52 % | — | **violation, law-derived** (not a subject rule; decision D2) |
| Distinct duplicated subjects (`DuplicateSubject`) | 4294 | 4302 | 99.81 % | yes | **violation**, range-scope only |

### The outliers (the evidence behind each rule)

- **BadType (14).** 5 × dependabot `build(deps): bump …`, 2 ×
  `build(ui-slint)`, `build(profile)`, 2 × `style(…)`, 2 ×
  `revert(ui)`, `review(ui)`, `perf(ui-slint)`, and the typo subject
  `doc(plan): Analysis & Viability Reports …:` (`6512f8315`). All
  predate or fall outside the house grammar of
  `docs/coding_guidelines.org` §7; none is a shape a weaker rule could
  keep (a "type hint" rule would still reject `build(deps)` bumps that
  are legitimate dependabot output — the rule rejects them as
  non-conforming to *this* repository's law, which is the point).
- **MissingScope (28).** All `docs:` (25), `test:` (1), `ci:` (2),
  `refactor:` (1) commits — the pre-law style. A weaker "scope
  optional" rule would admit them and gut the grammar; the law
  (`<type>(<module/workspace-scope>): <short-desc>`) requires the
  scope, and 99.35 % of history carries it.
- **MissingSeparator (3).** The compound headers
  `docs(plan)+refactor(ui): …` (`57d85bdd1`),
  `docs(plan)+test(ui): …` (`a26453450`),
  `test(sync-files-nextcloud),docs(changelog): …` (`05dbced3a`). No
  subject lacks `": "` entirely. The compound shape is outside the
  single-pair grammar; classified `MissingSeparator` (D3).
- **WipSubject (0).** No landed subject contains the token `wip`
  (case-insensitive), so the rule is free: it rejects only the WIP
  noise AGENTS §8 already forbids.
- **Length (1570 over 72).** The heavy tail includes recent harness
  commits (`bbd338637`, `57e4a3a0c`, `ac53b14d1`). A violation would
  reject over a third of real history — the design already ruled:
  warning, not violation.
- **MissingBody (322 empty).** Overwhelmingly subject-only historical
  `docs(plan):` stage-1 plan commits — the artefact class whose whole
  content was the plan file itself. Decision D2 records why the rule
  still enters as a violation.
- **DuplicateSubject (4 distinct, 8 commits).** E.g. two
  `docs(agents): the uniform issue-label standard …` and two
  `fix(ui): re-land the board columns Flickable wrap …`. Rare, real,
  and detectable only within a range — the rule fires per range, so it
  can never reject landed history.

No case rule (fact 12: real subjects start upper and lower case —
`fix(ui): Tab walks into the staged track-entry calendar (#2277)` is a
conforming subject and the fixture for every subject-rule test).

## 2. Decisions

### D1 — The admitted rule set

Violations: `BadType`, `MissingScope`, `EmptyScope`,
`MissingSeparator`, `WipSubject`, `MissingBody` (message scope);
`DuplicateSubject` (range scope); `MissingSpdx` (diff scope).
Warnings: `SubjectTooLong` (> 72), `UnsafeRootMissing`. Nothing else
enters — stage 2 adds no rule this plan does not admit (dispatch §7
prompt 6.2 law).

### D2 — `MissingBody` is a violation, admitted as law-derived

Design §11 scopes the ≥ 99 % gate to **subject rules** ("Subject rules
are data-driven … admits a rule only when ≥ 99 % of landed subjects
conform. … **Body rule**: `MissingBody` (`AGENTS.md` §8: 'plus a
body')"). The dispatch's measurement list is subject-only (type, scope,
separator, WIP, length) — body presence was never inside the gated
set. The 92.52 % body-presence rate is recorded as evidence, not as a
gate: the 322 outliers are historical subject-only plan commits, and
the lint's supported ranges (`origin/main..HEAD`, `--message-file`)
never re-lint that history, so no real history is rejected. Consequence
recorded as risk R1: a full-history range run would flood
`MissingBody`; chunk 11 (#2395) must keep the documented spellings
branch-local. Stage 2's own commits need bodies (the dispatch already
mandates them) or the branch fails its own stage-3 lint.

### D3 — The subject parse and the classification mapping

1. Subject = the message's first line, stripped. No `": "` in the
   subject → `MissingSeparator`.
2. Header = everything before the first `": "`. Header matches
   `^<type>\(<scope>\)$` with a non-empty scope → check the type (not
   in the seven → `BadType`). Header matches `^<type>$` → `BadType` if
   the token is outside the seven, else `MissingScope`. Header matches
   `^<type>\(\)$` → `EmptyScope` (after the type check). Header
   matches neither shape (the compound form, 3 outliers) →
   `MissingSeparator` — the `<type>(<scope>): ` separator structure is
   malformed. No invented `BadHeader` variant: the design's candidate
   list has none, and the compound rate (99.93 % conforming) shows the
   strict grammar is affordable.
3. Rules evaluate independently — a malformed separator does not
   suppress `WipSubject`, `MissingBody` or `SubjectTooLong`; every
   independent violation is reported.

### D4 — `WipSubject` definition

The subject contains the word token `wip` case-insensitively
(`\bwip\b`). Measured 0 outliers under both the substring and the word
form; the word form is chosen so a legitimate word containing "wip"
inside a larger token can never false-positive. "WIP:" prefixes and
mid-subject markers both fire.

### D5 — The violation and warning types, and the findings shape

`commitlint/lint.py` mirrors the `gh/labels.py` idiom: one frozen
dataclass per kind, union aliases.

```python
@dataclass(frozen=True)
class BadType:            type: str
@dataclass(frozen=True)
class MissingScope:       type: str
@dataclass(frozen=True)
class EmptyScope:         type: str
@dataclass(frozen=True)
class MissingSeparator:   pass
@dataclass(frozen=True)
class WipSubject:         pass
@dataclass(frozen=True)
class MissingBody:        pass
@dataclass(frozen=True)
class DuplicateSubject:   subject: str; commits: tuple[str, ...]
@dataclass(frozen=True)
class MissingSpdx:        crate: str; tier: str   # tier: "agpl" | "lib"
@dataclass(frozen=True)
class SubjectTooLong:     length: int
@dataclass(frozen=True)
class UnsafeRootMissing:  crate: str

CommitViolation = BadType | MissingScope | EmptyScope | MissingSeparator | WipSubject | MissingBody | DuplicateSubject | MissingSpdx
CommitWarning   = SubjectTooLong | UnsafeRootMissing

@dataclass(frozen=True)
class MessageFindings:  violations: tuple[CommitViolation, ...]; warnings: tuple[CommitWarning, ...]
@dataclass(frozen=True)
class DiffFindings:     violations: tuple[CommitViolation, ...]; warnings: tuple[CommitWarning, ...]
```

Pure entry points:

- `lint_commit_message(text: str) -> MessageFindings`
- `lint_commit_diff(files: Sequence[AddedFile]) -> DiffFindings`
  (design §11 sketches `lint_commit_diff(tree)`; the parameter is the
  already-fetched added-file listing — subprocess IO stays in
  `range.py` per the module law. Recorded as a signature
  clarification, not a behavioural deviation.)

**Recorded deviation from the design's sketched return type**
(`list[CommitViolation]`): the lints return the findings dataclasses
above, not a bare list. Reason: warnings need their own typed channel
("warnings never change the exit code" — dispatch §7 acceptance), and
three callers (the two `commit lint` modes and `commit make`) would
otherwise each isinstance-partition a mixed list; a findings dataclass
makes a forgotten warning channel unrepresentable (P9: typing over
text).

### D6 — The crate-to-SPDX table and the two exact header strings

Per AGENTS §6, the two exact strings:

- AGPL tier: `SPDX-License-Identifier: AGPL-3.0-only` — the header line
  is exactly `// SPDX-License-Identifier: AGPL-3.0-only`
- Library tier: `SPDX-License-Identifier: MIT OR Apache-2.0` — the
  header line is exactly `// SPDX-License-Identifier: MIT OR Apache-2.0`

| Path prefix | Crate | Tier | Required first line |
|---|---|---|---|
| `crates/taskboard-app/…` | taskboard-app | `agpl` | `// SPDX-License-Identifier: AGPL-3.0-only` |
| `crates/taskboard-ui-slint/…` | taskboard-ui-slint | `agpl` | `// SPDX-License-Identifier: AGPL-3.0-only` |
| `crates/taskboard-<other>/…` (domain, state, storage-sqlite, sync-files, sync-files-nextcloud, sync-nextcloud) | that crate | `lib` | `// SPDX-License-Identifier: MIT OR Apache-2.0` |

Convention verified on `origin/main`: every `.rs` under `crates/`
carries the header as **line 1, exact bytes** (`head -1` over
main.rs/lib.rs of both tiers; `grep -rL` finds zero files without the
line). The lint checks `content.split("\n", 1)[0]` for exact equality —
"at the top" reads as line 1, and line-1-exact is what the tree
already satisfies. A new `.rs` outside `crates/<crate>/…` is not
linted (no crate to derive a tier from; the `scripts/fixtures/`
fixture trees are outside `crates/` and stay outside the lint).

### D7 — The `forbid(unsafe_code)` warning scope

Fires when an **added** file is `crates/<crate>/src/lib.rs` or
`crates/<crate>/src/main.rs` (crate roots), `<crate>` is not
`taskboard-ui-slint`, and the file does not contain the exact line
`#![forbid(unsafe_code)]` (line membership in `content.splitlines()`).
Reason for `main.rs` inclusion: design §11 says "library-crate root",
but AGENTS §6's law is "every crate except `taskboard-ui-slint`" — the
app crate's root carries it too. Warning only; never changes an exit
code.

### D8 — How the diff lint obtains a commit's added files and body

Through the injected runner (argv lists, never shell strings), exactly
the dispatch-mandated spellings:

- Message: `["git", "show", "-s", "--format=%B", <sha>]`
- Added files: `["git", "diff-tree", "--no-commit-id",
  "--name-status", "--diff-filter=A", "-r", "--root", <sha>]` — the
  mandated spelling plus one flag: `--root` (recorded reason: a root
  commit's added files are invisible without it, and fixture
  repositories' first commits would silently pass the SPDX lint).
  `--root` is appended after the mandated flags so the mandated
  substring stays contiguous.
- New `.rs` content: `["git", "show", <sha>:<path>]`

`name-status` lines are parsed defensively: only lines whose first
tab-separated field is exactly `A` become `AddedFile(path, content)`;
contents are fetched only for `.rs` paths under `crates/`.

### D9 — Range enumeration and merge-commit skipping

`["git", "rev-list", "--reverse", "--no-merges", <range>]` —
chronological order (deterministic findings), merges excluded at the
source (a merge commit's subject like `Merge branch '…'` would be a
synthetic `BadType`; the acceptance requires merges skipped). An
unresolvable range (rev-list nonzero) → `Tooling` (exit 5): the cause
cannot be typed without parsing git's stderr, which the package never
does (D2.3); a missing flag is `Usage` (exit 4). `DuplicateSubject`
groups the range's enumerated subjects; one violation per duplicated
subject carrying all its shas in enumeration order.

### D10 — Exit-code mapping

| Situation | Exit | Typed as |
|---|---|---|
| `commit lint`, no violations (warnings allowed) | 0 | `Outcome.OK` payload |
| `commit lint`, any violation (incl. `DuplicateSubject`) | 1 | payload carries the findings |
| `commit lint`, neither `--message-file` nor `--range`, or both | 4 | `Usage` |
| `commit lint`, unresolvable range / git OSError | 5 | `Tooling` |
| `commit make`, success | 0 | payload `{"committed": true, …}` |
| `commit make`, lint findings (nothing run against git) | 3 | payload `{"committed": false, "violations": […], "warnings": […]}` |
| `commit make`, `git add` nonzero, or `git commit` nonzero (hooks on) | 3 | payload `{"committed": false, "stage": …, "returncode": n}` |
| `commit make`, no paths and no `--all`, or no `--message-file` | 4 | `Usage` |

Reasons: guard failures inside the action verb are refusals (exit
3 — "a precondition or guard did not hold"); the refusal payloads
carry the typed findings because the `_emit_error` channel renders
only an error kind, and a refused commit-make that hides its
violations forces a second call. `Tooling` on a missing binary: the
handlers wrap runner `OSError` into `Tooling` (exit 5, "could not
check") — the runner protocol never raises for nonzero children, but
`subprocess.run` raises `FileNotFoundError` for an absent binary.

### D11 — `commit make` path handling

- `--message-file <f>` required (file-read via the chunk-1
  `_required_file_text` idiom — bodies come from files, never inline
  strings).
- Paths come positionally after `--`, captured with
  `nargs=argparse.REMAINDER`; one leading literal `"--"` token is
  stripped if argparse preserved it (REMAINDER's `--` handling differs
  across the 3.12 floor and the 3.14 dev interpreter — the strip
  normalises both; only the first leading token, so a path named `--`
  is never silently dropped).
- Explicit paths → `["git", "add", "--", *paths]`.
- `--all` → `["git", "add", "--all"]`, paths must be absent (both →
  `Usage`); no argv the package builds ever contains `-A` or
  `--no-verify`.
- Order: lint the message first (refusal leaves git untouched), then
  add, then `["git", "commit", "-F", <message-file>]` — hooks on (no
  flag suppresses them).

### D12 — The shim: location, exact text, skip behaviours

Location `harness/hooks/commit-msg` (dispatch §7; design §11's
`.githooks/commit-msg` spelling is the **cutover** state — ruling Q9:
built disabled here, wired and switched on in #2395; `.githooks/` is
byte-unchanged this chunk, pinned by stage 3's
`git diff origin/main...HEAD --stat -- .githooks/` being empty).
Committed with the executable bit; the fixture test invokes it via
`bash` so a lost exec bit cannot mask behaviour.

Exact text:

```bash
#!/usr/bin/env bash
# The commit-message lint shim (design §11; ruling Q9: built DISABLED —
# this file moves into .githooks/commit-msg only at cutover, #2395).
# Posture = the pre-commit hook's pinned-shellcheck block: uv absent
# skips with a notice and never blocks; a lint finding (exit 1) blocks;
# a lint that cannot run (any other nonzero exit) skips with a notice
# and never blocks — "could not check" is never conflated with "red".
set -euo pipefail

msg_file="${1:?usage: commit-msg <message-file>}"

if ! command -v uv >/dev/null 2>&1; then
  echo "[commit-msg] uv not installed - commit lint skipped (stage 3 and CI run it)" >&2
  exit 0
fi

root="$(git rev-parse --show-toplevel)"
rc=0
(cd "$root/harness" && uv run harness commit lint --message-file "$msg_file") || rc=$?

case "$rc" in
  0) exit 0 ;;
  1) exit 1 ;;
  *)
    echo "[commit-msg] commit lint could not run (exit $rc) - skipped (stage 3 and CI run it)" >&2
    exit 0
    ;;
esac
```

Behaviour mapping: lint exit 0 → hook exit 0; lint exit 1 (red) → hook
exit 1 (git rejects the commit); any other lint exit (5 = tooling) →
notice + hook exit 0 (the pinned-shellcheck block's "a failed attempt
never blocks"); uv absent → notice + exit 0 with zero uv invocations.
The `(cd harness && uv run …)` shape is the pre-commit harness-ruff
block's exact posture; git hooks run at the worktree root, and the
`git rev-parse --show-toplevel` resolution keeps the shim correct when
invoked from elsewhere (the fixture test exercises that).

Known gap, filed not fixed: `harness/hooks/*.sh` matches none of CI's
pinned-shellcheck globs (`scripts/*.sh`, `tests/scripts/*.sh`,
`.githooks/*`), and extending them is a `.githooks/` change this chunk
may not make — backlog #2407 carries the cutover fix.

### D13 — No log-store writes in chunk 6

P5's list ("a GitHub write, a removal, a push, an agent spawn, a gate
run") does not name local commits, and design §5's verb table gives
`commit lint`/`commit make` the write-targets "—" and "git" — no log
column. The `EventKind` vocabulary is law (nine kinds, design §6);
minting a tenth kind or stretching `note` is out of scope. The
orchestrator (chunk 8) wraps these verbs and owns the audit trail.

### D14 — CLI wiring

- `PositionalSpec` gains one field, `remainder: bool = False` —
  additive; every chunk-1/2 spec is unchanged (no `nargs` behaviour
  when False).
- The exact-set verb-table pin
  (`test_verb_table_covers_foundation_and_chunk2_verbs`,
  `harness/tests/test_cli.py:43`) is extended **in place** — the test
  stays exact-set, strictly stronger (the chunk-2 precedent in that
  test's comment): `("commit", "lint")` and `("commit", "make")` join
  with schemas `harness/commit/lint` and `harness/commit/make`.
- `cli.py` imports `commitlint` and stays free of subprocess imports
  (the AST law scan `test_cli_module_imports_no_subprocess` keeps
  pinning it).
- JSON payload shapes (envelope `schema` + `v: 1` via
  `output.render_json`):
  - `harness/commit/lint`, `--message-file` mode:
    `{"violations": [<kind>+asdict documents], "warnings": […]}`
  - `harness/commit/lint`, `--range` mode: the same two lists plus,
    on every finding document from a commit, a `"commit": <sha>`
    field; `DuplicateSubject` documents carry `"subject"` and
    `"commits"`. Flat and uniform across modes — chunk 8's
    `dispatch verify` consumes one shape.
  - `harness/commit/make`: `{"committed": bool, …}` per D10.
  Documents are rendered like `_validate_issue_labels`
  (`harness/src/harness/cli.py:283`): `kind` + `dataclasses.asdict`.

### D15 — Test infrastructure

- **`RecordingRunner`** (new, `harness/tests/fixtures/recording.py`):
  wraps `RealRunner`, records every argv list, delegates. The machine
  interface for "no `--no-verify` anywhere" and for pinning the
  mandated argv shapes against **real git**; `FakeRunner` (scripted)
  pins argv shapes where the child's answer is scripted, and an empty
  `FakeRunner([])` proves zero subprocess calls (any call raises
  `Tooling` — `harness/src/harness/runner.py:73`).
- **Fixture repositories**: real `git init` under `tmp_path` +
  `monkeypatch.chdir` (design §15: "real git in throwaway repos"). No
  network, no sleeps, no wall-clock reads — the verbs carry no clock
  seam at all.
- The shim's test is a **bash fixture** at
  `tests/scripts/harness-commit-msg-shim-test.sh`, the
  `pre-commit-shellcheck-test.sh` idiom: a stub `uv` on PATH logs argv
  and exits per scenario; rows run in subshells and a failing row
  reports and continues; assertions on stub log shapes and exit codes
  only — the machine interface, never notice text (the notice's
  presence is asserted structurally: stderr non-empty).
- CI: one new step after "Pre-Commit Harness Ruff Fixture Test" —
  `Commit-Msg Shim Fixture Test`, `run: bash
  tests/scripts/harness-commit-msg-shim-test.sh` (the #1675 rule:
  every `tests/scripts/*-test.sh` runs in CI; step name carries no
  ` #`, fact 13). The step needs no uv — the stub is the uv.

### D16 — Stage prompts

This plan does not restate them: dispatch §7 carries prompts 6.1/6.2/6.3
verbatim (including the long-command discipline and the hand-off block
contract), and the dispatcher pastes them. Stage 2 also reads this
plan; its binding constraints are §1's table (add no unadmitted rule),
D1–D15, and the test catalogue's RED→GREEN order.

## 3. Design

### 3.1 `commitlint/lint.py` (pure; no runner import)

```python
@dataclass(frozen=True)
class AddedFile:
    path: str
    content: str

def lint_commit_message(text: str) -> MessageFindings: ...
def lint_commit_diff(files: Sequence[AddedFile]) -> DiffFindings: ...
```

Message path: subject = first line stripped; body = the text after the
first blank line, stripped; rules per D1/D3/D4; body rule per D2;
length rule per the measured table. Diff path: per `AddedFile`, tier by
D6, header check by D6, forbid check by D7; non-`.rs` and
non-`crates/<crate>/…` paths skipped.

### 3.2 `commitlint/range.py` (orchestrates named git operations)

```python
@dataclass(frozen=True)
class CommitFindings:
    sha: str
    violations: tuple[CommitViolation, ...]
    warnings: tuple[CommitWarning, ...]

@dataclass(frozen=True)
class RangeFindings:
    commits: tuple[CommitFindings, ...]      # enumerated, in order
    duplicates: tuple[DuplicateSubject, ...]

def lint_range(runner: SubprocessRunner, range_spec: str) -> RangeFindings: ...
```

Per D8/D9. `AddedFile` contents fetched lazily (only `.rs` under
`crates/`), so a message-only commit costs exactly two git calls
(rev-list + show).

### 3.3 `cli.py` additions

Two `VerbSpec` entries (`commit lint` flags: `--message-file`,
`--range`; `commit make` flags: `--message-file`, `--all` +
remainder positional `paths`); handlers `_run_commit_lint` /
`_run_commit_make` wiring the pure modules over `seams.runner` per
D10/D11/D14 — parsing and rendering only, no logic beyond the
findings-to-documents mapping.

### 3.4 `harness/hooks/commit-msg`

D12 verbatim. No other file under `harness/hooks/`.

### 3.5 README (`harness/README.md`)

A "The commit verbs" section: the two verbs' spellings, the exit-code
table of D10, the shim's location and its DISABLED status (ruling Q9;
cutover #2395), and the branch-range-only guidance (risk R1). Chunk 2
set the precedent (`34cd70d32`).

## 4. Test catalogue (TDD-first; RED → GREEN per behaviour)

Every test: typed assertions only (dataclass fields, union variant via
`isinstance`, exit codes, JSON document structure); no message/log
text assertions; no sleeps; no network; fixture repos under `tmp_path`.
Tests you must not break: everything already under `harness/tests/`
(the exact-set verb pin is extended in place, never weakened).

Ordering below is the implementation order; each behaviour lands one
commit (§5).

### B1 — The subject rules (`BadType`, `MissingScope`, `EmptyScope`, `MissingSeparator`, `WipSubject`)

File `harness/tests/test_commitlint_lint.py`:

- `test_conforming_subject_is_clean` —
  `lint_commit_message("fix(ui): Tab walks into the staged track-entry calendar (#2277)\n\nBody.\n")`:
  violations and warnings both empty (the acceptance fixture; also
  pins the no-case-rule).
- `test_bad_type_reports_the_token` — `build(deps): bump notify` →
  one `BadType` with `type == "build"`.
- `test_missing_scope_reports_the_type` — `docs: the runbook` → one
  `MissingScope` with `type == "docs"`.
- `test_empty_scope_reports_the_type` — `chore(): x` → one
  `EmptyScope` with `type == "chore"`.
- `test_missing_separator_when_no_colon_space` — `feat(ui) walks the
  board` → one `MissingSeparator`.
- `test_compound_header_is_missing_separator` —
  `docs(plan)+refactor(ui): the rows` → one `MissingSeparator` (the
  measured historical shape, D3).
- `test_wip_subject_reported` — `WIP: stash before the walk` and
  `fix(ui): the WIP marker mid-subject` → one `WipSubject` each.

RED: the module import fails (`commitlint` absent) — the expected
failure reason. GREEN: `lint.py`'s subject half (types of D5, parse of
D3).

### B2 — `MissingBody`

- `test_missing_body_reported` — `"feat(ui): x\n"` → one
  `MissingBody`.
- `test_body_present_is_clean` — `"feat(ui): x\n\nwhy\n"` → no
  violations (and `test_conforming_subject_is_clean` pins the
  trailing-newline tolerance of a `git commit -F` file).

RED: new assertion fails on the B1 build (findings lack the variant).
GREEN: the body rule in `lint_commit_message`.

### B3 — `SubjectTooLong` warning

- `test_overlong_subject_warns_but_does_not_violate` — a conforming
  73-char subject + body → warnings == one `SubjectTooLong`
  (`length == 73`), violations empty.
- `test_body_length_never_warns` — a 100-char body line under a short
  subject → warnings empty (the rule is subject-only).

RED: no warning channel exists yet. GREEN: the length rule + the
findings shape of D5 (introduces `MessageFindings`).

### B4 — The SPDX diff lint

- `test_new_app_rs_without_header_is_missing_spdx_agpl` —
  `AddedFile("crates/taskboard-app/src/main.rs", "fn main() {}\n")` →
  one `MissingSpdx(crate="taskboard-app", tier="agpl")` (the
  acceptance case).
- `test_new_domain_rs_with_lib_header_is_clean` —
  `AddedFile("crates/taskboard-domain/src/lib.rs", "// SPDX-License-Identifier: MIT OR Apache-2.0\n#![forbid(unsafe_code)]\n")`
  → clean (the acceptance case).
- `test_ui_slint_maps_to_agpl_tier` — a ui-slint `.rs` with the lib
  header → `MissingSpdx(crate="taskboard-ui-slint", tier="agpl")`.
- `test_wrong_tier_on_lib_crate_reported` — a domain `.rs` carrying
  the AGPL line → `MissingSpdx(crate="taskboard-domain", tier="lib")`
  (the crate's own tier is required, not any SPDX line).
- `test_non_rs_added_files_are_ignored` — `AddedFile("docs/x.org", …)`
  → clean.
- `test_rs_outside_crates_is_ignored` — `AddedFile("misc/x.rs", …)` →
  clean (D6: no crate to derive).

RED: `lint_commit_diff` absent. GREEN: the diff half + `AddedFile` +
`DiffFindings`.

### B5 — The `UnsafeRootMissing` warning

- `test_lib_root_without_forbid_warns` — a state `lib.rs` with the
  SPDX line only → warnings == one `UnsafeRootMissing(crate=
  "taskboard-state")`, violations empty (warnings never fail).
- `test_ui_slint_root_is_carved_out` — a ui-slint `lib.rs` without
  the attribute → warnings empty (D7's carve-out).
- `test_app_main_root_without_forbid_warns` — an app `main.rs` with
  the header only → one `UnsafeRootMissing` (D7: AGENTS §6 covers the
  app crate).

RED: variant absent. GREEN: D7's rule.

### B6 — `range.py`'s mandated argv shapes (`FakeRunner` pins)

File `harness/tests/test_commitlint_range.py`:

- `test_range_pins_the_mandated_git_argv` — `FakeRunner` scripted with
  rev-list stdout (two shas), per-commit `show -s --format=%B`
  (conforming message+body) and empty diff-tree; assert
  `runner.calls[0] == ["git", "rev-list", "--reverse", "--no-merges",
  "origin/main..HEAD"]`, the `show` calls ==
  `["git", "show", "-s", "--format=%B", sha]`, the diff-tree calls ==
  `["git", "diff-tree", "--no-commit-id", "--name-status",
  "--diff-filter=A", "-r", "--root", sha]` (D8/D9's machine interface,
  dispatch-mandated spellings).
- `test_rs_added_file_content_is_fetched_per_path` — diff-tree stdout
  `A\tcrates/taskboard-domain/src/lib.rs` → a follow-up
  `["git", "show", f"{sha}:crates/taskboard-domain/src/lib.rs"]`
  call, and the SPDX verdict reflects the scripted content.

RED: `range` module absent. GREEN: `range.py`'s enumeration and
fetching.

### B7 — Range behaviour on real fixture repositories

Same file; fixture helper `_init_repo(tmp_path, monkeypatch)` (git
init, user config, chdir) + commit helpers via `subprocess.run`:

- `test_range_lints_each_commit` — a good commit then a `build(deps):
  …` commit → `RangeFindings.commits` has two entries and exactly the
  second carries `BadType`; via `main(["--json", "commit", "lint",
  "--range", f"{base}..HEAD"], …)` exit code 1 and the JSON payload's
  violation document carries `commit == <bad sha>`.
- `test_range_skips_merge_commits` — base, branch commit with a
  violating subject, `git merge --no-ff -m "Merge branch 'b'"` → no
  finding document references the merge sha (D9: excluded at
  rev-list).
- `test_duplicate_subject_reported_once_with_both_shas` — two commits
  with the identical subject → one `DuplicateSubject` document,
  `commits == (sha1, sha2)` in enumeration order; exit 1.
- `test_unresolvable_range_exits_5` — `--range no-such-ref..HEAD` →
  exit 5 (D9).
- `test_clean_range_exits_0` — all-conforming range → exit 0, empty
  violation lists.
- `test_missing_binary_is_tooling` — a stub runner whose `run` raises
  `OSError` → `Tooling` → exit 5 (D10's OSError mapping).

RED: B6's green build fails these (real-git paths, merge logic,
duplicates). GREEN: complete `range.py`.

### B8 — The `commit lint` verb (CLI layer)

File `harness/tests/test_cli_commit.py`:

- Extend `test_verb_table_covers_foundation_and_chunk2_verbs`
  (in place, `harness/tests/test_cli.py:43`) — the two new keys and
  schemas (D14). RED at the first CLI commit (the exact-set pin fails
  on the added verbs), GREEN when the table carries them.
- `test_commit_lint_message_file_json_is_typed` — a violating message
  file under `tmp_path` → exit 1; document: schema
  `harness/commit/lint`, `v == 1`, violation documents carry
  `kind` + fields (D14).
- `test_commit_lint_message_mode_never_spawns_a_process` —
  `FakeRunner([])`: any call raises → the passing test proves the
  pure mode costs zero subprocesses (D15).
- `test_warnings_only_exits_zero` — overlong subject, otherwise
  clean → exit 0 with a non-empty `warnings` list (the acceptance
  pin: warnings never change the exit code).
- `test_commit_lint_flag_combinations_are_usage` — neither flag → 4;
  both flags → 4; missing file path → 4.
- `test_commit_lint_human_table_matches_golden` — one fixed violating
  message → byte-for-byte
  `harness/tests/goldens/commit_lint_table.txt` (new golden; cause:
  pins the human lint table; deterministic — every cell derives from
  the fixture file content).

RED: verbs absent (exit 4 today). GREEN: `_run_commit_lint` + table
entries.

### B9 — `commit make` success and argv pins

- `test_commit_make_commits_explicit_paths_with_file_message` —
  fixture repo, staged-content file, message file → exit 0; `git log
  -1 --format=%B` equals the file's bytes (pins `-F` over `-m`);
  `RecordingRunner` recorded `["git", "add", "--", <path>]` then
  `["git", "commit", "-F", <msgfile>]` in that order (D11's machine
  interface, hooks on).
- `test_commit_make_paths_with_spaces_stay_one_argv` — a file named
  `a b.txt` → the add call carries it as one list element (never a
  shell string).
- `test_commit_make_all_flag_uses_add_all` — `--all` (no paths) →
  recorded `["git", "add", "--all"]`, commit succeeds.
- `test_commit_make_requires_message_file_and_paths_or_all` — no
  `--message-file` → 4; no paths and no `--all` → 4; `--all` with
  paths → 4; all with zero git calls recorded.
- `test_commit_make_leading_ddash_is_normalised` — explicit `--`
  before the paths under the dev interpreter's REMAINDER → same add
  argv as without (D11's strip).

RED: verb absent. GREEN: `_run_commit_make`.

### B10 — `commit make` refusals

- `test_commit_make_refuses_before_git_when_lint_fails` — violating
  message file → exit 3; payload `committed == false` with the typed
  violation documents; `RecordingRunner.calls` contains no
  `git add`/`git commit` (nothing ran against git, D10).
- `test_commit_make_hook_failure_is_refused_exit_3` — fixture repo
  with `core.hooksPath` pointed at a failing executable pre-commit
  hook → exit 3; no new commit (`git rev-list --count HEAD`
  unchanged); the staged file is still in the index
  (`git diff --cached --name-only` — pins the add-before-commit
  order); payload carries `stage == "git-commit"` and the child's
  returncode.
- `test_commit_make_add_failure_is_refused_exit_3` — a pathspec that
  matches nothing → exit 3, `stage == "git-add"`, no commit.
- `test_no_no_verify_anywhere_in_recorded_argv` — the shared
  assertion over every recorded argv of every B9/B10 fixture run:
  the flattened call lists contain neither `--no-verify` nor `-A`
  (the acceptance's machine-interface pin; a source-level AST scan
  would false-positive on this plan's docstrings, so the recording
  runner is the oracle).

RED: partial build fails the refusal payloads/codes. GREEN: D10's
mapping in `_run_commit_make`.

### B11 — The shim and its bash fixture test

New `tests/scripts/harness-commit-msg-shim-test.sh`
(`pre-commit-shellcheck-test.sh` idiom; shellcheck-clean — it is in
CI's lint glob):

- Row 0 (structural): `harness/hooks/commit-msg` exists in the repo;
  `git status --porcelain -- .githooks/` is empty in a fixture
  checkout of the real tree — actually pinned by stage 3's diff
  check; the script pins the file's existence only.
- Row 1: stub `uv` exits 0 → shim exit 0; the stub log's single line
  carries `commit lint` and `--message-file <path>` (the passthrough
  of `$1`).
- Row 2: stub `uv` exits 1 → shim exit 1 (git would reject).
- Row 3: stub `uv` exits 5 → shim exit 0; stderr non-empty (the
  notice's presence, structural).
- Row 4: no `uv` on PATH → shim exit 0; the stub log absent/empty;
  stderr non-empty.
- Row 5: the shim resolves the fixture repo's root — the stub log's
  invocation happens with cwd inside `<fixture>/harness` (the shim
  cd's before `uv run`; asserted by having the stub record its cwd).

CI: the `Commit-Msg Shim Fixture Test` step (D15). RED: the script
fails on the missing shim. GREEN: D12's text lands.

### B12 — README section (docs commit)

`harness/README.md` §3.5 content. No test (prose), but stage 2 runs
the final self-lint: `uv run harness commit lint --range
origin/main..HEAD` on this branch must exit 0 — every commit above
carries a conforming subject and a body (D2's consequence).

## 5. Commit sequence for stage 2

Every commit: `<type>(harness): <short-desc> (#2388)` + a body,
standalone, hooks on, never `--no-verify`; no Rust-relevant path ever
staged (the dispatch's shared execution model; `.github/workflows/ci.yml`
and `tests/scripts/*.sh` are not Rust-relevant).

1. `feat(harness): the commit-message lint's measured subject rules (#2388)` — B1–B3
2. `feat(harness): the SPDX diff lint and the unsafe-root warning (#2388)` — B4–B5
3. `feat(harness): the commit-range enumerator over the injected runner (#2388)` — B6–B7
4. `feat(harness): the commit lint verb (#2388)` — B8
5. `feat(harness): the commit make verb (#2388)` — B9–B10
6. `feat(harness): the disabled commit-msg hook shim (#2388)` — B11 (+ ci.yml step)
7. `docs(harness): the commit verbs README section (#2388)` — B12

Gates after every change, from `harness/`: `uv run ruff check .`,
`uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` —
foreground (dispatch §1 shared model). The pre-commit hook runs on
every commit (the harness-ruff block covers staged `harness/**.py`).

## 6. Acceptance mapping (dispatch §7)

| Acceptance item | Where |
|---|---|
| Plan + first implementation commit quote the conformance table | this plan §1; the plan commit's body carries it |
| One test per violation variant and per warning; warnings never change the exit code; the `fix(ui): Tab walks…` fixture passes | B1–B5, B8 (`test_warnings_only_exits_zero`) |
| `lint_commit_diff` fixture trees: app without AGPL → `MissingSpdx(taskboard-app, agpl)`; domain with `MIT OR Apache-2.0` → clean | B4 (the two acceptance cases verbatim) |
| `--range` duplicate subject → `DuplicateSubject`; merges skipped | B7 |
| `commit make` hooks on; failing-hook fixture refused, exit propagates; no `--no-verify` argv | B10 |
| Shim skips with notice when uv absent (stub-uv fixture idiom); not installed | B11 rows 4, 0; D12 |
| Stage 3 runs `uv run harness commit lint --range origin/main..HEAD`, exits 0 | B12's self-lint; every planned commit body conforms |

## 7. Risks

- **R1 — MissingBody floods a full-history run** (D2). The verb's
  documented spellings stay branch-local; the README records it;
  #2395 must not advertise a full-history lint.
- **R2 — argparse REMAINDER's `--` handling differs between the 3.12
  floor and the 3.14 dev interpreter.** The one-leading-`--` strip
  (D11) normalises both; B9 pins the outcome on the dev interpreter
  and CI runs the same test at its resolved floor.
- **R3 — cold-venv `uv run` in the shim** is slow on first use; the
  shim's exit-5 skip (D12) means a cold venv never blocks a commit —
  matching the harness-ruff block's posture.
- **R4 — the verbs inherit the caller's cwd for git** (no `--repo`
  flag on the design surface). Documented in the README; the agent
  runs `uv run harness commit lint` from inside the worktree —
  chunk 8's `dispatch verify` does the same.
- **R5 — the compound-header classification** (`MissingSeparator`)
  could surprise an operator who considers `docs(plan)+refactor(ui):`
  legitimate. Three commits in 4,302; if the operator ever rules the
  compound form legal, the grammar widens behind a new measurement —
  the rule's evidence stays in §1.

## 8. Out-of-scope findings / backlog

- **#2407** (filed this stage): `harness/hooks/commit-msg` escapes
  CI's pinned-shellcheck globs until cutover; #2395 extends
  `run_pinned_lint` when it wires `.githooks/commit-msg`. Search
  first found no existing issue (#2145 covered the tests/scripts glob
  era and is closed).
- The MissingBody full-history caveat is a risk of this chunk's own
  rule, recorded as R1 — not a backlog item; it rides #2395's
  planning via this plan.

## 9. Estimated diff size

≈ 1,300 lines, ~60 % tests: `commitlint/lint.py` (~200),
`commitlint/range.py` (~130), `commitlint/__init__.py` (~5), `cli.py`
(+~130), `harness/hooks/commit-msg` (~30), `tests/test_commitlint_lint.py`
(~260), `tests/test_commitlint_range.py` (~230),
`tests/test_cli_commit.py` (~240), `tests/fixtures/recording.py`
(~30), `tests/goldens/commit_lint_table.txt` (~10),
`tests/scripts/harness-commit-msg-shim-test.sh` (~150), `ci.yml`
(+~10), README (+~35). No golden is regenerated; one new golden is
created (cause: pins the human lint table, §4 B8).
