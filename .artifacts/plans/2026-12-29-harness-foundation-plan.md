# [Plan] Pipeline Harness — Chunk 1 "Foundation" Implementation Plan

- **Date**: 2026-12-29
- **Kind**: chunk implementation plan (stage 1 of the three-stage
  protocol). No code in this commit — it plans the code stage 2 writes
  and stage 3 reviews. Nothing a user of the app can see: developer
  tooling beside the product, never shipped with it.
- **Origin**: the accepted design round
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md`
  (normative: §3 principles, §4 layout and module law, §5 CLI surface
  and exit codes, §6 log store, §15 testing strategy, §17 rulings Q2,
  Q6, Q8, Q10) and its slicing,
  `.artifacts/plans/2026-12-29-pipeline-harness-implementation-dispatch-plan.md`
  §1–§2 (chunk 1 = #2383; the stage prompts live there verbatim and
  are cited, not repeated).
- **Target**: a new `harness/` package at the repository root (a uv
  project, *not* a Cargo workspace member), two-plus steps in the
  existing `check` job, one new `.githooks/pre-commit` block with its
  fixture test, and two docs edits. No crate is touched; no existing
  script's `--self-test` regime changes.
- **Branch / worktree**: `dx/harness-foundation` in
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-foundation`,
  off `origin/main` @ `09a7aa81b`.
- **Goal**: stage 2 implements the foundation exactly per this plan;
  every open question the design left at chunk level is settled here
  with a recorded decision, every test is named before it is written,
  and the RED→GREEN order is fixed.
- **Line citations**: read on `origin/main` @ `09a7aa81b` in this
  worktree, 2026-12-29. Reality rule: every claim about current
  behaviour carries a `file:line` read by this planner.

## 0. Summary

Chunk 1 creates the package skeleton the other ten chunks extend:
a uv project with pinned ruff/mypy/pytest/hypothesis and no runtime
dependency; the typed seams every later verb is a pure function over
(`Clock`, `SubprocessRunner`, the exit-code contract); tri-mode
rendering under the `schema`/`v` envelope; the JSONL log store with
its flock, spill and secret-redaction laws; the first three verbs
(`version`, `log show`, `log tail`); the CI provisioning plus the two
" Harness" steps in the `check` job; the Q10 ruff block in the
pre-commit hook with its stub-binary fixture test; and the two docs
edits (testing-strategy §16, the `dx/` branch category). Design §18
sizes it M (2–3 days). The stage prompts are dispatch-plan §2's
prompts 1.1–1.3 verbatim; this plan carries decisions, tests and
order, not prompts.

## 1. Deliverables (dispatch §2 Covers, mapped to files)

1. `harness/pyproject.toml` — uv project `taskboard-harness`,
   `requires-python = ">=3.12"`, entry point
   `harness = "harness.cli:main"`, dev deps ruff/mypy/pytest/hypothesis
   (exact pins, D14), `[tool.ruff]` (D1) and `[tool.mypy]` (D2) and
   `[tool.pytest.ini_options]` (D3); `harness/uv.lock` committed;
   `harness/.gitignore` (`.venv/`, `.mypy_cache/`, `.ruff_cache/`,
   `.pytest_cache/`).
2. `harness/src/harness/{__init__,cli,config,clock,errors,runner,output,logstore}.py`
   per design §4's layout and module law; the seams (D4–D8) and the
   log store (D5–D7, D15).
3. The verbs `harness version`, `harness log show --run <id>`,
   `harness log tail` (D4, D16), each in all three modes; `--json`
   errors are a JSON error document on stdout plus the mapped exit
   code — never a traceback (test `test_error_document_is_json_on_stdout_with_mapped_exit`).
4. CI: "Install uv (pipx)", "Harness lint", "Harness tests" at the
   tail of the `check` job (D10); `uv sync --locked`; the workflow
   lint stays green (no ` #` in any step name).
5. `.githooks/pre-commit`: the guarded harness-ruff block (D11) and
   its fixture test `tests/scripts/pre-commit-harness-ruff-test.sh`
   (D12) with its own CI step (#1675).
6. Docs: `harness/README.md` (verbs table = design §5 + the exit-code
   contract); `docs/testing_strategy.org` §16 (D13, draft text below);
   `docs/coding_guidelines.org` §7's category list gains `dx/` (D13).
   **No AGENTS.md edit** (dispatch §2 non-goal); the resulting §8
   drift is filed as #2400.

## 2. Decisions (each recorded, with its reason)

**D1 — ruff rule set and line length.** `target-version = "py312"`,
`line-length = 100` (rustfmt's house `max_width`; the codebase's
existing 100-col habit), `respect-gitignore = true` (default; keeps
`.venv` out). Lint select: `E,F,W` (pycodestyle/pyflakes), `I`
(import order), `UP` (pyupgrade — enforces the 3.12-idiom floor the
hard rules demand), `B` (bugbear), `SIM` (simplification), `RUF`
(ruff-native). `E501` stays active as the backstop for lines the
formatter cannot split. Formatter: `ruff format` is the style oracle
(`ruff format --check` is a gate); no per-file ignores beyond the
generated lock. Reason: strict-but-standard — every rule fires on
code a reviewer would flag anyway; nothing exotic to tune per chunk.

**D2 — mypy strict flags.** `[tool.mypy] strict = true`,
`python_version = "3.12"`, `mypy_path = "src"` (src-layout import
resolution so `uv run mypy .` checks `src/harness` *and* `tests`
together), `warn_unreachable = true`, and an explicit
`exclude = '(^|/)(\.venv|\.mypy_cache|\.pytest_cache|\.ruff_cache)/'`
as belt-and-braces beside mypy's hidden-dir crawl skip — the gate
spelling `uv run mypy .` is verbatim in dispatch prompts 1.2/1.3, so
the config must make `.` correct rather than rely on one default.
No per-module leniency; any `type: ignore` carries a justifying
comment (review prompt item c counts them).

**D3 — pytest layout and conftest seams.** `harness/tests/` mirrors
`src/harness/` (flat modules → flat test modules:
`test_errors.py`, `test_clock.py`, `test_runner.py`, `test_config.py`,
`test_output.py`, `test_logstore.py`, `test_cli.py`), plus
`tests/fixtures/` (canned payloads) and `tests/goldens/` (the two
human-table goldens, D16). `[tool.pytest.ini_options]
testpaths = ["tests"]` so `uv run pytest .` collects exactly the
suite (pytest's default `norecursedirs` already skips the dot-dirs).
`conftest.py` exposes the three mandated fixtures:
`fake_runner` (a `FakeRunner` scripted with `FakeResult` values),
`fake_clock` (a `FrozenClock` pinned per test),
`sleeper_recorder` (records requested sleeps instead of sleeping —
the design §15 `Sleeper` analogue, test infrastructure only; no
production `Sleeper` lands until the first chunk that needs one, so
the no-dead-code mandate is kept). Hypothesis is pinned from this
chunk (dispatch Covers item 1) and earns its keep immediately in
`test_redactor_masks_any_generated_secret` (D7) — no unused dep.

**D4 — the CLI verb table (cli.py without logic).** `cli.py` holds a
declarative `VERBS: dict[tuple[str, str], VerbSpec]` keyed on
`(noun, verb)` — `("version", "show")`? No: design §5 spells the
surface as `harness version` (noun-less), so the key is the noun
itself for it and `(noun, verb)` for `log show` / `log tail`;
`VerbSpec` carries the parser-construction data (flags, defaults)
and the handler callable *imported from the domain module*
(`version`'s handler lives in `config.py`, the two log readers in
`logstore.py`). `main(argv)` parses → looks up → calls the pure
handler with the injected seams → renders via `output.py` → maps the
outcome to the exit code. Argparse construction is data-driven from
`VerbSpec`, so `cli.py` contains no logic beyond parsing and
rendering. Proof test: `test_cli_module_imports_no_subprocess` walks
`src/harness/cli.py`'s AST (`ast.Import`/`ast.ImportFrom`) and fails
on any `subprocess` (or `os.system`) import — the module-law line
"cli.py never imports a subprocess" becomes a pinned fact, not a
review promise. Package version: `pyproject.toml` is the single
source (`version = "0.1.0"`); `__init__.py` resolves
`__version__` through `importlib.metadata` (stdlib). The version is
*not* coupled to the workspace semver — the harness never ships and
the workspace bump script must not learn about it (recorded; design
D1 leaves package metadata to the chunk).

**D5 — logstore event `kind` enum.** `class EventKind(enum.Enum)`
with exactly the nine design §6 members, string values verbatim:
`GH_READ` = `"gh.read"`, `GH_WRITE` = `"gh.write"`, `LLM_CALL` =
`"llm.call"`, `AGENT_SPAWN` = `"agent.spawn"`, `AGENT_EXIT` =
`"agent.exit"`, `GATE_RUN` = `"gate.run"`, `STATE_TRANSITION` =
`"state.transition"`, `REFUSAL` = `"refusal"`, `NOTE` = `"note"`.
Plain `Enum`, not `StrEnum` — mypy strict keeps the variants
exhaustive and the string values stay data. `test_kind_enum_has_the_nine_design_members`
pins the member set against the design (a drift gate in the
stage-digest-check.sh move). The envelope is a frozen dataclass
`Event(ts, v, event_id, kind, actor, data, run_id=None, chunk_id=None,
stage=None)`; `event_id` is `uuid4().hex`; `ts` is UTC ISO-8601 from
the injected clock.

**D6 — the flock seam.** `logstore.append(store, event, *,
lock=None)` takes a `FileLock` protocol (`acquire()`, `release()`)
defaulting to the real `fcntl.flock(LOCK_EX)` implementation; the
writer holds it around the single `os.write` of the whole JSON line
on an `O_APPEND` fd (design §6 "O_APPEND writes of whole lines; a
per-file flock; readers never lock"). The concurrent-writer test
injects a `RecordingLock` that serializes and logs acquire/release
pairs, runs two threads appending 50 events each, and asserts (a)
every written line parses as JSON — no torn or interleaved line, and
(b) the lock log shows acquire/release pairs strictly around each
append — the flock is actually taken, not merely tolerated. The fake
is the seam; no real multi-process dance is needed to pin the
behaviour.

**D7 — the redactor's pattern table.** Lives in `output.py` (design
§4: "output.py — tri-mode rendering; redaction helpers") as a
tuple-of-rules data table `REDACTIONS`, applied by `redact(text)`
before anything is written to the store (logstore imports it):

| pattern | replacement | design §6 anchor |
|---|---|---|
| `ghp_[0-9A-Za-z_]{20,}` | `ghp_***` | `ghp_…` |
| `github_pat_[0-9A-Za-z_]{20,}` | `github_pat_***` | `github_pat_…` |
| `sk-[0-9A-Za-z_-]{20,}` | `sk-***` | `sk-…` |
| `Bearer [0-9A-Za-z._~+/=-]+` | `Bearer ***` | `Bearer …` |

The `{20,}` length floors keep the masks off ordinary prose; the
property test generates tokens above the floor and asserts the
redacted output contains no suffix of the original token
(`test_redactor_masks_any_generated_secret`), one unit row per
pattern (`test_redaction_of_every_secret_pattern`, parametrized) —
acceptance item (j) is one test per pattern. "token prefixes" beyond
the four named are not invented ahead of need; the table is the
extension point.

**D8 — HARNESS_HOME resolution and the XDG default.** `config.py`
resolves `harness_home(env)` as
`${HARNESS_HOME:-${XDG_STATE_HOME:-$HOME/.local/state}/taskboard-harness}`
(design §6, Q6's outside-the-checkout ruling), reading an **injected
`env` mapping** (default `os.environ`) — no direct environment read
inside library code, so tests never mutate global state. The main
checkout resolves as `Path(git_root).resolve()` where `git_root`
comes from the injected runner's `git rev-parse --show-toplevel` —
`.resolve()` is the path-duality fact (design §1 fact 1:
`/home/viktoria/src/taskboard` → the nextcloud path); the worktree
parent is the resolved checkout's parent. The repository slug
`D4id4los/taskboard` is a `config.py` constant (design D1: the
project seam is `config.py` and nothing else).

**D9 — how CI obtains Python.** The runner's **system python3**
resolves it: today's ubuntu-26.04 image ships ≥ 3.12 (the image fact
the pinned-shellcheck comment records, ci.yml:133), which satisfies
`requires-python = ">=3.12"`, so `uv sync --locked` builds the venv
on the system interpreter and **downloads no managed Python**. The
floor is the contract; no interpreter pin (a pin would break loudly
on every image upgrade for nothing). The step prints the resolved
`uv run python --version` line — loud, not asserted (the shellcheck
step's version-line precedent, minus the hard grep: the floor is a
range, so a future assert would be stale on day one). uv itself is
installed through pipx exactly as the pinned shellcheck wheel is
(ci.yml:130–149): pipx is preinstalled, uv is not (design §1 fact 4),
and the `#1671` one-bounded-retry discipline rides the install.

**D10 — the exact CI steps.** Four new steps at the tail of the
`check` job, after "Quality-Gates Arrival-Order Fixture Test"
(ci.yml:326–337), before the `msrv:` job — grouped, because the
fixture test needs uv too and provisioning happens once:

```yaml
      - name: Install uv (pipx)
        # The harness package's toolchain (#2383): uv is not
        # preinstalled on the runner image (pipx is — the
        # pinned-shellcheck step's precedent, #2240). One bounded
        # retry carries the #1671 discipline over the PyPI fetch; the
        # version line keeps the resolution loud. The interpreter is
        # the runner's system python3: uv resolves it against the
        # package's requires-python floor (>= 3.12) and downloads
        # nothing.
        run: |
          pipx install uv \
            || { sleep 15; pipx install --force uv; }
          command -v uv
          uv --version

      - name: Harness lint
        # The harness package's own gates (design §4 D2, #2383):
        # ruff check, ruff format --check and mypy strict, resolved
        # from the committed uv.lock (uv sync --locked) so CI and dev
        # boxes run byte-identical tool versions. The python line
        # prints the interpreter uv resolved — loud, not asserted:
        # the floor is the contract, not a pin.
        run: |
          cd harness
          uv sync --locked
          uv run python --version
          uv run ruff check .
          uv run ruff format --check .
          uv run mypy .

      - name: Harness tests
        # The harness package's pytest suite (#2383): seams and fakes
        # only — no network, no sleeps (docs/testing_strategy.org
        # §16). uv sync --locked is idempotent and warm after the
        # lint step; repeated so the step stays self-contained.
        run: |
          cd harness
          uv sync --locked
          uv run pytest .

      - name: Pre-Commit Harness Ruff Fixture Test
        # Pins the pre-commit hook's harness-ruff block (Q10,
        # #2383): the guard runs only on staged harness/ paths, ruff
        # check and ruff format --check carry exactly the staged
        # files, findings abort, and the block skips with zero uv
        # invocations when nothing lintable is staged or uv is
        # absent — a stub uv in a throwaway fixture repo (the
        # pre-commit-shellcheck-test.sh pattern). Every
        # tests/scripts/*-test.sh must run here (#1675).
        run: bash tests/scripts/pre-commit-harness-ruff-test.sh
```

Step names carry no ` #` (check-workflows.py's name-like-value rule,
scripts/check-workflows.py:24–35) and `check-workflows.py --self-test
&& check-workflows.py` stays green. Comment style mirrors the
neighbouring steps: the law, the why, the cost.

**D11 — the hook block.** Inserted in `.githooks/pre-commit` between
the pinned-shellcheck block (ends :89) and the clippy comment
(:91) — fast feedback first, and the clippy-mode decision below it
reads only staged Rust paths (commit-clippy-mode.sh:72), so ordering
cannot interact. Guard **first**, probe second, run last:

```bash
# Q10 (operator ruling 2026-12-29): the harness package's ruff gates
# run on staged harness/ files. The guard is FIRST and costs one git
# call: a commit staging nothing under harness/ skips the whole block
# before any uv probe — commits elsewhere never pay for it (the #2211
# posture, generalized). Findings abort the commit exactly as CI's
# "Harness lint" step fails the job; the block skips with a notice
# only when no lintable file is staged, uv is absent, or the pinned
# tools cannot resolve (cold venv, no network) — CI is the oracle in
# every skip case. The probe doubles as the one-time self-provision:
# `uv run` syncs the pinned venv on first use (the shellcheck block's
# bootstrap-once posture); a failed sync never blocks the commit.
# ruff runs with cwd=harness/ so the package's own [tool.ruff]
# config applies, and --force-exclude keeps excluded files excluded
# even when named.
if git diff --cached --name-only --diff-filter=ACMR -- harness/ | grep -q .; then
  staged_py="$(git diff --cached --name-only --diff-filter=ACMR -- harness/ \
    | grep -E '\.py$' | sed 's|^harness/||' || true)"
  if [ -n "$staged_py" ]; then
    if command -v uv >/dev/null 2>&1; then
      if (cd harness && uv run ruff --version) >/dev/null 2>&1; then
        echo "[pre-commit] harness ruff check"
        (cd harness && printf '%s\n' "$staged_py" | xargs -d '\n' ruff check --force-exclude)
        echo "[pre-commit] harness ruff format --check"
        (cd harness && printf '%s\n' "$staged_py" | xargs -d '\n' ruff format --check --force-exclude)
      else
        echo "[pre-commit] harness ruff unavailable (the pinned tools did not resolve) — skipped (CI runs it)"
      fi
    else
      echo "[pre-commit] uv not installed — harness ruff skipped (CI runs it)"
    fi
  fi
fi
```

Settled details: `--diff-filter=ACMR` drops deleted paths (ruff would
error on a missing file); the `.py` filter keeps
`harness/pyproject.toml`-only commits on the zero-cost path; args are
harness-relative because the subshell cds into `harness/` (ruff's
config discovery is then unambiguous); `xargs -d '\n'` survives
spaces in paths (dev platform is Linux; the GNU flag is fine); the
block inherits `set -euo pipefail` from the hook header (:7) — the
`|| true` on the filter keeps an empty result from tripping `pipefail`,
and a ruff finding exits nonzero *inside the guarded subshell* … the
subshell's nonzero must propagate: the two run-lines are the hook's
last word in that branch — `set -e` aborts the hook with ruff's exit
code, which is the refuse contract. Note the SC1072 law (:56–59): no
comment line above starts with the word "shellcheck".

**D12 — the fixture test's design.**
`tests/scripts/pre-commit-harness-ruff-test.sh` imitates
`pre-commit-shellcheck-test.sh` exactly: `mktemp -d` scratch with an
EXIT trap; `new_fixture_repo` builds a throwaway git repo, copies the
hook plus its script dependencies (`commit-clippy-mode.sh`,
`memory-gate.sh`, `gate-lock-liveness.sh`, `check_slint_tokens.py` —
the shellcheck fixture's :41–45 set), creates
`harness/src/harness/tiny.py` + `harness/pyproject.toml`, commits;
a stub `uv` on PATH logs argv to `UV_STUB_LOG` and routes on shape
(`ruff --version` inside `run` → `UV_STUB_PROBE_EXIT`; `ruff check …`
→ `UV_STUB_CHECK_EXIT`; `ruff format --check …` →
`UV_STUB_FORMAT_EXIT`), plus the same cargo stub the shellcheck
fixture uses (:96–101) and the same PATH-scrubbing helper for the
uv-absent row (:278–283). Assertions sit on the stub log and exit
codes only — the machine interface, never notice text. One row per
subshell, failing rows recorded, run continues, closing `7/7 ok`:

- **row 1** staged `.py` + stub clean → hook 0; exactly two uv
  invocations; the first carries `ruff` + `check` + the staged path
  harness-relative + `--force-exclude`, the second `ruff` + `format`
  + `--check` + the same path.
- **row 2** stub `check` exits 1 → hook nonzero; `format` never
  invoked (check precedes format).
- **row 3** stub `format` exits 1 → hook nonzero.
- **row 4** nothing staged under `harness/` → hook 0; **zero** uv
  invocations (the "not measurably slower" acceptance row is a
  zero-invocation proof, not a timing claim).
- **row 5** only `harness/pyproject.toml` staged → hook 0; zero uv
  invocations (the `.py` filter's zero-cost path).
- **row 6** uv absent from PATH (scrubbed), `.py` staged → hook 0;
  zero uv invocations.
- **row 7** probe fails (`UV_STUB_PROBE_EXIT=1`), `.py` staged →
  hook 0; exactly one uv invocation (the probe), no lint run.

The shellcheck fixture keeps passing untouched: its repos stage
nothing after `git add -A` + commit (the hook runs by direct `bash`
invocation with an empty staged diff), so the new block's guard skips
before any probe — and row 6's scrubbed PATH there removes `uvx`,
which this block never consults.

**D13 — the docs texts.**

`docs/testing_strategy.org` gains §16 after §15 (line :1096's section
ends before the unnumbered cross-reference section), in §15's house
style (policy prose, the verbatim gate block, the posture):

```org
* 16. Harness Package Tests (Python)

The =harness/= package (#2383) is tested by pytest, not by the Rust
tiers, under the same laws (§9) mapped to Python: every test observes
one behaviour at the lowest layer that can see it, through the
package's seams — a =FakeRunner= standing in for subprocesses, a
=FrozenClock= pinning time, a recording sleeper instead of sleeps,
and a recording flock for the log store's writers. No test touches
the network: =gh= and the LLM are always fakes, git is real only in
throwaway fixture repositories under =tmp_path=. Assertions are
typed — dataclass fields, enum variants, exit codes, structure;
message, log and table text are never asserted (the two human tables
are pinned by golden files under =harness/tests/goldens/= compared
byte-for-byte instead). The dev-side gates, from =harness/=:

#+begin_src sh
uv run ruff check .
uv run ruff format --check .
uv run mypy .
uv run pytest .
#+end_src

CI's =Harness lint= and =Harness tests= steps run the same spells
against the committed =uv.lock= and are the oracle: a dev box that
cannot resolve the pinned tools skips with a notice (the pre-commit
harness-ruff block's posture), CI never does. Every verb is a pure
function over injected runners and a clock returning a frozen
dataclass or a typed error; Python 3.12 syntax is the floor
(=requires-python = ">=3.12"=). A live smoke tier against the real
repository (=HARNESS_SMOKE=1=, never in CI) arrives with the first
repo-reading verb; nothing in chunk 1 reads live state.
```

`docs/coding_guidelines.org` §7's category list gains, after the
`=ci/=` bullet (:247-ish list):

```org
- =dx/=: Developer tooling and repository harnesses (the
  pipeline-harness lanes; the #2286 lane precedent).
```

`harness/README.md`: the verbs table (design §5's chunk-1 rows) plus
the exit-code contract table (design §5) — the operator-facing
contract, written before the verbs exist (TDD for docs: the README's
table is the spec the CLI tests assert against).

**D14 — pins and the lock.** Dev dependencies pinned exact:
`ruff==0.15.19`, `mypy==2.5.0`, `pytest==9.0.2` (the dev box's
verified versions, design §1 fact 4) and `hypothesis==<pin>` — the
exact hypothesis pin is resolved at implementation time by
`uv add --dev hypothesis` and lands in the committed `uv.lock`
(this planner has no read-only way to fix the version and does not
guess). `[project] dependencies` stays **empty** until chunk 7 adds
PyYAML (design D2). Build backend: hatchling (uv's default), src
layout. Acceptance gate: `uv lock --check` exits 0 and
`uv sync --locked` succeeds from the fresh worktree.

**D15 — the payload spill dir (a chunk-1 accommodation, recorded).**
Design §6 spills >4 KiB payloads into `runs/<run_id>/…`, but no run
exists until chunk 8. `logstore.append` therefore takes an injected
`payload_dir` defaulting to `<home>/payloads/`; the orchestrator
chunk relocates the default without an API change (the parameter is
the seam). Recorded as a deliberate accommodation of the design's
layout, not a deviation from its law: payload, `bytes`, `sha256`
behave exactly as §6 specifies.

**D16 — the two goldens.** `tests/goldens/version_table.txt` and
`tests/goldens/log_show_table.txt` pin `harness version`'s human
table and `harness log show`'s human table byte-for-byte, rendered
with an injected `isatty=False` (no colour path), the frozen clock
supplying every `ts`, and `--ascii` NOT set (the ASCII variant is
covered structurally by `test_ascii_mode_emits_only_ascii`).
Human renderers are the one place text is the product; goldens are
the sanctioned pin (design §15).

## 3. Test catalogue (every test, lowest layer, typed) and RED→GREEN order

All paths relative to `harness/`. Every test: typed/structural
assertions, injected seams, no network, no sleeps, no wall-clock
reads in library code. The order below is stage 2's commit order;
each step's tests are written FIRST and seen to fail for the named
reason, then made green by the module they exercise.

**Phase A — skeleton (no tests yet; gates exist from the first
module commit).**

- A1 `feat(harness): the package skeleton (#2383)` — `pyproject.toml`
  (D1–D3, D14), `.gitignore`, `uv.lock` (from `uv sync`),
  `src/harness/__init__.py` (docstring, `__version__` via
  `importlib.metadata`). Evidence quoted: `uv sync --locked`,
  `uv lock --check`.

**Phase B — the seams (RED: `ModuleNotFoundError`/`ImportError` on
the not-yet-written module, then the assertion).**

1. `tests/test_errors.py::test_every_typed_error_maps_to_its_exit_code`
   — table-driven over `Usage`→4, `Refused`→3, `Tooling`→5 and the
   base `HarnessError`→5 (conservative default); asserts the mapping
   function's return, never a message. RED: `errors` missing.
2. `tests/test_errors.py::test_exit_contract_table_is_complete` —
   the mapping covers exactly {0,1,2,3,4,5} over (outcome ∪ error ∪
   success) fixtures; 0 and the 1/2 slots (red / pending) are
   exercised by outcome values, so the contract table in README/docs
   is proven by construction. RED: same import.
3. `tests/test_clock.py::test_frozen_clock_returns_the_injected_instant`
   — equality on the injected `datetime` (UTC-aware).
4. `tests/test_clock.py::test_system_clock_returns_utc_aware` —
   asserts `tzinfo == timezone.utc` (structure), never the value.
5. `tests/test_runner.py::test_real_runner_runs_argv_and_captures_streams`
   — `[sys.executable, "-c", "print('ok')"]` (a local subprocess,
   not a network touch); asserts returncode 0 and captured stdout
   payload field.
6. `tests/test_runner.py::test_real_runner_surfaces_nonzero_exit`
   — asserts the typed result's returncode, no raise.
7. `tests/test_runner.py::test_fake_runner_replays_scripted_results_in_order`
   — the fake is what every other test uses; its own contract pinned
   once here.
8. `tests/test_config.py::test_main_checkout_resolves_through_a_symlink`
   — fixture: `tmp_path/real-repo` + `tmp_path/link` → symlink; the
   resolved checkout equals the realpath (acceptance item: the path
   duality, design §1 fact 1).
9. `tests/test_config.py::test_worktree_parent_is_the_resolved_parent`.
10. `tests/test_config.py::test_harness_home_env_override_wins`.
11. `tests/test_config.py::test_harness_home_xdg_state_default`.
12. `tests/test_config.py::test_harness_home_falls_under_home_when_xdg_unset`.

Commit B: `feat(harness): typed errors, clock, runner and config seams (#2383)`.

**Phase C — output (RED: `ImportError: output`).**

13. `tests/test_output.py::test_json_document_carries_schema_and_v`
    — every envelope has `schema="harness/<noun>/<verb>"`, `v: 1`.
14. `tests/test_output.py::test_error_document_is_json_on_stdout_with_mapped_exit`
    — a handler raising `Tooling` renders a JSON error document
    (parses; carries schema/v and a typed `error.kind`) and `main`
    exits 5 — never a traceback (the review's trap (b)).
15. `tests/test_output.py::test_colour_enabled_only_when_injected_isatty_true_and_no_color_unset`
16. `tests/test_output.py::test_no_color_env_disables_colour` —
    injected env seam.
17. `tests/test_output.py::test_ascii_mode_emits_only_ascii` —
    structural: the rendered text is ASCII-clean.
18. `tests/test_output.py::test_redaction_of_every_secret_pattern`
    — parametrized over D7's four rows.
19. `tests/test_output.py::test_redactor_masks_any_generated_secret`
    — hypothesis: generated token above the floor → no token suffix
    survives in the output.

Commit C: `feat(harness): tri-mode output, envelope and the secret redactor (#2383)`.

**Phase D — the log store (RED: `ImportError: logstore`).**

20. `tests/test_logstore.py::test_event_envelope_fields` — ts from
    the injected clock, `v`, `event_id` present, kind, actor, data.
21. `tests/test_logstore.py::test_append_is_one_json_line_per_event`.
22. `tests/test_logstore.py::test_concurrent_writers_produce_whole_lines_under_the_flock_seam`
    — D6's RecordingLock; two threads × 50 events; every line parses;
    acquire/release pairs strictly interleave with appends.
23. `tests/test_logstore.py::test_large_payload_spills_to_a_file_with_size_and_sha256`
    — a >4 KiB payload becomes a file; the event carries `path`,
    `bytes`, `sha256` (the hash verified against the file).
24. `tests/test_logstore.py::test_show_filters_by_run_id`.
25. `tests/test_logstore.py::test_tail_returns_last_n_events`.
26. `tests/test_logstore.py::test_kind_enum_has_the_nine_design_members`
    — D5's drift gate.

Commit D: `feat(harness): the JSONL log store (#2383)`.

**Phase E — the verbs (RED: unknown-verb usage / missing handler).**

27. `tests/test_cli.py::test_verb_table_covers_the_three_foundation_verbs`
28. `tests/test_cli.py::test_unknown_verb_is_usage_exit_4`
29. `tests/test_cli.py::test_cli_module_imports_no_subprocess` —
    the AST scan (D4).
30. `tests/test_cli.py::test_version_json_envelope`
31. `tests/test_cli.py::test_version_human_matches_golden` (D16)
32. `tests/test_cli.py::test_log_show_json_carries_events`
33. `tests/test_cli.py::test_log_show_human_matches_golden` (D16)
34. `tests/test_cli.py::test_log_tail_json_matches_show_slice` —
    structural: tail's JSON payload equals show's filtered slice.

Commit E: `feat(harness): harness version and log verbs (#2383)`.

**Phase F — CI, hook, docs (order per dispatch prompt 1.2 item 4:
CI steps land once the gates they run are green on the branch).**

- F1 `ci(workflows): the harness lint and test steps (#2383)` — D10's
  three steps (Install uv / Harness lint / Harness tests).
- F2 `feat(harness): the pre-commit harness-ruff block and its fixture test (#2383)`
  — D11's hook block, D12's `tests/scripts/pre-commit-harness-ruff-test.sh`,
  and the fixture-test CI step (D10). RED for the fixture test: the
  block does not exist yet → the stub log stays empty → row 1 fails
  with "no uv invocation"; it goes green with the block. The
  hook-block RED is demonstrated the same way the shellcheck
  fixture's rows fail on a broken hook (machine interface).
- F3 `docs(testing): the harness package policy section; dx/ joins the branch categories (#2383)`
  — D13's §16 and the guidelines bullet, plus `harness/README.md`
  (verbs + exit-code tables; written against the implemented surface).

**Tests stage 2 must not break**: every `tests/scripts/*-test.sh`
(13 files). Analysis: the hook-consuming fixtures
(`pre-commit-shellcheck-test.sh`, `commit-clippy-mode-test.sh`) run
the hook with an empty staged diff (their repos commit in
`new_fixture_repo`), so the new guard skips them before any probe;
their row 6 scrubs only `uvx` from PATH, which the new block never
consults. No other fixture test touches the changed files.

## 4. Acceptance → proof mapping (dispatch §2's list, each item to its evidence)

| Acceptance item | Proof |
|---|---|
| `uv sync --locked` clean; `uv lock --check` 0 | Phase A evidence; CI runs both (`uv sync --locked`) |
| four gates exit 0 from `harness/` | Every phase commit's quoted evidence; CI's Harness lint/tests |
| envelope on success and on error; TTY gating via injected isatty; exit-code mapping per typed error; append; concurrent-writer under fake flock; redaction per pattern; >4 KiB spill with size+sha256; symlink path duality | Tests 13–23, 8 (named above) |
| two human tables golden-pinned | Tests 31, 33 (D16) |
| CI steps green; no ` #` in names; workflow lint green | D10 + `check-workflows.py` run |
| hook block: pinned-shellcheck clean at the pinned version; fixture proves the three named skips + refuse-on-finding; commits without staged `harness/` files not measurably slower | D11/D12 rows 1, 4, 5, 6, 7; CI's shellcheck steps lint the hook (`ci.yml:170`) |
| digest check and docs gates green; §16 in house style | `scripts/stage-digest-check.sh` (hook :35–38), F3 |

## 5. Non-goals (dispatch §2, restated as guards)

No `gh/`, no store, no git operation beyond reading paths; no change
to existing scripts' `--self-test` regime; no runtime dependency; no
AGENTS.md edit (#2400 owns the resulting §8 drift); no Rust-relevant
path staged by any commit (the hook's clippy step stays in
skip/preflight mode for this lane — if stage 2 finds the chunk needs
one, STOP and report). No coverage trio, no `cargo mutants` (the
standing rulings); no stage prompts written here (dispatch §2 owns
them verbatim).

## 6. Risks

- **uv.lock universality**: pins must resolve for every interpreter
  ≥ 3.12 (dev box 3.14, runner ≥ 3.12). ruff/mypy/pytest/hypothesis
  all ship wheels across that range; `uv lock --check` is the
  tripwire. Risk low.
- **mypy 2.5.0 strict first run** will surface annotation nits in
  test code — that is the TDD loop working, not a plan risk; the
  no-unjustified-`type: ignore` law holds.
- **Hook cold path**: the first harness commit in a fresh
  worktree/clone pays one bounded `uv run` sync (seconds, network
  once); the probe-failure posture skips with a notice offline. The
  zero-staged path costs one `git diff` call — row 4 pins it at zero
  uv invocations.
- **CI duration**: `uv sync` on an ephemeral runner downloads the
  four dev wheels per run (~tens of seconds); acceptable inside the
  check job, and `uv.lock` keeps it deterministic.
- **Runner image python drift** is safe by construction (floor
  `>=3.12`); a sub-3.12 image would fail `uv sync` loudly, not
  silently.

## 7. Backlog items surfaced during planning

- **#2400** (filed by this stage): AGENTS.md §8's branch-category
  list lacks `dx/` while coding_guidelines.org §7 gains it in this
  chunk — the dispatch plan's non-goal leaves the drift unowned.
  Search first was observed (`gh issue list --search "branch
  category dx"` → only #2383 itself; #2207 — the closest CI-provisioning
  issue — is closed/resolved by the apt composite, which does not
  cover pipx, so no comment was due there).
- The dispatch lane itself was missing at stage-1 start; this agent
  performed the dispatcher's documented bootstrap (see the hand-off
  block's deviations) — a dispatch-process observation for the
  dispatcher's report, not a backlog issue.
