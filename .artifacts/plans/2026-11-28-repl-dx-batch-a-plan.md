# The REPL / CLI Developer-Experience Batch A Chunk Plan (#224, #225, #191, #198, #180)

- **Date**: 2026-11-28
- **Kind**: chunk plan (stage-1 deliverable) for dispatch chunk
  "REPL / CLI developer-experience batch A" — five p3 `dx` backlog
  issues, one branch, one PR, one commit per issue.
- **Branch**: `feat/repl-dx-batch-a` (worktree
  `/home/viktoria/src/taskboard-WT-feat-repl-dx-batch-a`, cut from
  fetched `origin/main` `2d2eaf46` by the dispatcher per AGENTS §8
  #1185 spelling).
- **Origin**: GitHub issues #224, #225, #191, #198, #180 (bodies
  normative; read in full 2026-11-28 — no comments on any of them).
  Prior plans cited by the issues:
  `.artifacts/plans/2026-10-15-app-repl-history-uuid-completion-plan.md`
  (#224/#225 origin, §7 backlog field),
  `.artifacts/plans/2026-10-12-app-repl-completion-plan.md` (#191 §7),
  `.artifacts/plans/2026-10-12-app-config-dx-followups-plan.md`
  (#198 §8 decision D2-b).
- **Status**: READY. All five are small, independent, and land in one
  PR; no human gate. Deliberately **not** dispatched here: #167
  (versioned `--json` payloads — its own issue, its own trigger), the
  `AmbiguousHabit`/`AmbiguousJournalTarget` `error_detail` gap
  (backlog #1597, opened during this planning stage).
- **Long-command discipline** *(binding for every stage — restated
  verbatim in the stage prompts below)*.

## 0. UX-plan decision (per issue, rule cited)

The framework's trigger (`docs/ux_planning.org`, AGENTS §7): a UX
journey plan is mandatory for work that "adds or changes a
user-visible capability — **any new verb, badge, view, or setting a
human can perceive or act on**". None of the five adds a verb, badge,
view, or setting: all five enrich **existing** surfaces (the
completion menu's candidate rows, the `Ambiguous*` error payloads, the
`--json` error envelope's `detail` field, the stack/label selector
grammar's accepted inputs). House precedent for exactly this class:

- `.artifacts/plans/2026-11-25-severing-geometry-completions-plan.md`
  §"Chunk class": "bug fixes riding existing surfaces — **no UX
  journey plan** (dispatch plan §1 table: 'no UX plan (bug fixes)')".
- `.artifacts/plans/2026-11-22-cli-tier-mutation-kills-plan.md`: "No
  UX journey plan in origin (no surface delta … UX planning exempt)".
- `.artifacts/plans/2026-11-18-cli-verb-grammar-hygiene-plan.md`: "no
  UX journey plan in origin (dispatch plan §4)".

Per issue:

| Issue | Surface delta | UX-plan decision |
|---|---|---|
| #224 | New candidate *rows* in an existing completion menu (uuid rows for uuid-shaped stems) | No journey plan — no new verb/view; completion rows are affordances on the existing REPL surface (2026-11-25 precedent) |
| #225 | Error payload carries uuids alongside titles | No journey plan — the error text/`detail` of an existing verb, not a new capability |
| #191 | New candidate *source* (remote board ids) for the existing `boards select` positional | No journey plan — same class as #224; `boards select` itself exists |
| #198 | `detail` payload for an existing envelope kind class | No journey plan — pure payload enrichment (#167 explicitly leaves payloads unversioned) |
| #180 | Selector grammar accepts more inputs on existing flags/positionals | No journey plan — no new verb; the two-tier uuid-or-title grammar already ships, the prefix tier is a lifted restriction (WI-3's own framing: "lift the tier if users ask") |

The judgment call is #180/#191 (a user could *act* differently). The
ruling recorded here: the trigger enumerates **verbs, badges, views,
settings** — an added input form on an existing verb is none of those.
Recorded as Ruling R-1 in §"Rulings requested"; the dispatcher may
override and demand a mini journey plan before stage 2 without
re-planning (stage 2's commit order below keeps #180/#191 last
precisely so such a ruling costs nothing).

## 1. Recorded reality & decisions, per issue

### 1.1 #224 — Uuid-fragment stem completion in the REPL

**Reality (file:line, worktree @ `2d2eaf46`):**
- The completion core is `crates/taskboard-app/src/completion.rs`:
  `live_entries` (line 725) prefix-matches the stem against **titles
  only** (`title.starts_with(stem)`, case-sensitive — line 729);
  hard title collisions emit `"{title} - {uuid}"` rows whose
  replacement is the full uuid (lines 744–751). A stem that is not a
  title prefix yields nothing even when it is a uuid prefix.
- The task selector's runtime counterpart already accepts ≥8-char
  uuid prefixes (`resolve_task`, `crates/taskboard-app/src/commands/tasks.rs:684`,
  prefix tier at 697–713, case-insensitive via `to_lowercase`) —
  completion only offers uuid rows on hard collisions, so a user who
  pasted a uuid prefix today cannot Tab it forward (the #224 gap).
- Issue's own caution: "UUIDv7 prefixes collide within about a
  minute" — the ambiguity rule must be explicit.

**Decision D-224:** inside `live_entries` (all four live kinds —
Stacks/Tasks/Labels/Boards share it), branch on the stem's shape:
- **Uuid-shaped stem** = `stem.len() >= 8` and every char is
  `[0-9a-fA-F-]` (a uuid prefix has no other characters). In that
  mode: case-insensitive prefix match against
  `uuid.to_string()` (uuids render lowercase), one **plain uuid row**
  per hit (display = replacement = the full uuid, quoted, trailing
  space), in ascending uuid order; **zero title rows** in this mode
  (a title that happens to look hex — e.g. "deadbeef duty" — is not
  offered from a uuid-shaped stem; the user can Tab titles by typing
  a non-hex character).
- **No collision refusal**: full uuids are unique by construction, so
  several prefix hits are simply several rows (this is the recorded
  answer to the issue's "collision rule for prefix tiers" — the
  tiers do not collapse because the *replacement* is the complete
  uuid, never the prefix).
- **Otherwise**: today's behavior verbatim (title rows; collision
  groups replaced by `title - uuid` rows). The collision branch and
  the new stem branch are independent — the stem branch never mixes
  with title rows.
- Not in scope: changing `resolve_*` runtime selectors (that is
  #180's business for stacks/labels; tasks already prefix-match).

**Tests:** unit tests in `completion.rs`'s existing `mod tests`
(helpers `stack`/`task`/`label`/`board`, `replacements`, `titles_of`
already exist): uuid-shaped stem on each of the four kinds; mixed
uuid/title stems stay title-only; ≤7-char hex stem stays title-only
(below the `resolve_task` floor too); uppercase stem matches
lowercase uuids; multiple prefix hits → multiple full-uuid rows;
existing collision tests (`candidate_prefixes_are_case_sensitive…`,
`colliding_stack_and_label_titles_offer_uuid_rows…`) pass unchanged.

### 1.2 #225 — `Ambiguous*` payloads listing uuids

**Reality:**
- The `Ambiguous*` variants live on the **app-crate**
  `CommandError` (`crates/taskboard-app/src/commands/mod.rs:199–408`),
  not the domain — the domain's `CommandError` has no such variants
  (grep: domain `resolve_label` in `merge.rs` is an unrelated merge
  helper). So the payload type belongs in the app crate too.
- Issue scope is exact: "`AmbiguousTask`/`AmbiguousStack`/
  `AmbiguousLabel` … list titles only". Confirmed: those three carry
  `candidates: Vec<String>` of **titles** (`mod.rs:202–205`,
  `:241–244`, `:248–251`). The other `Ambiguous*` variants already
  carry full uuids (`ReminderRule`, `AdhocAlarm`, `JournalEntry`,
  `TimeEntry`, `ReflectionEntry`, `JournalTarget`, `Habit`,
  `Board`) — **not in scope**.
- Consumers of the three payloads today (exhaustive):
  1. The `thiserror` `Display` strings (`mod.rs:201/240/247`) —
     human text on stderr, "never asserted" per house rule.
  2. `error_detail()` (`mod.rs:800–807`): joins candidates into the
     `--json` envelope's `detail` string. **Latent gap found**:
     `AmbiguousLabel` is absent from that join arm — its envelope
     carries `detail: null` today. Folded into this issue (it is
     impossible to touch the payload without deciding the detail).
     `AmbiguousHabit`/`AmbiguousJournalTarget` are also absent →
     out of scope here, **backlog #1597** opened.
  3. Tests matching `Ambiguous* { ref candidates }` by
     `candidates.len()` (`labels.rs:417, :470`,
     `tasks.rs` ambiguity tests) — they keep compiling if the field
     keeps its name and only the element type changes; the
     `len()` assertions survive verbatim.
  4. The kind table (`mod.rs:656–690`) keys off the variant, not the
     payload — `kind()` vocabulary untouched.
  5. No GUI/adapter consumer: `taskboard-ui-slint`'s `Ambiguous`
     hits are timezone ambiguity (`due_edit.rs:45` et al.),
     unrelated.
- Producers to update: `tasks.rs` (`AmbiguousStack` at :80, :99,
  :421, :431; `AmbiguousTask` at :707, :722), `labels.rs`
  (`AmbiguousLabel` at :38, :307).
- Wire policy: the `--json` payload shapes are explicitly
  unversioned (#167's recorded status: "payload shapes inside `out`
  stay explicitly unversioned; when an external consumer appears,
  payload versioning copies the envelope pattern"). The issue itself
  flags "a wire-shape change — protocol policy applies" — the
  policy answer is: the `detail` string format changes, the envelope
  shape (`{"error":{"kind","detail"}}`) does not, no version bump is
  required under #167's recorded ruling.

**Decision D-225:** introduce, in `crates/taskboard-app/src/commands/mod.rs`
(beside `CommandError`):

```rust
/// One ambiguous-selector candidate: the human title plus the uuid
/// that disambiguates it (rendered `title - uuid` everywhere).
pub(crate) struct AmbiguousCandidate {
    title: String,
    id: String, // the entity uuid, `as_uuid().to_string()` form
}
```

- Retype `AmbiguousTask`/`AmbiguousStack`/`AmbiguousLabel`'s
  `candidates` field to `Vec<AmbiguousCandidate>` (field name kept —
  the `len()` tests survive; the compiler walks every producer).
- `Display` for the three variants renders rows `"{title} - {id}"`
  joined `" | "` (the same visual grammar the completion menu uses,
  `completion.rs:747` — one disambiguation idiom across surfaces).
- `error_detail()` returns `Some(rows.join(", "))` of the same
  rendered rows for all three (closing the `AmbiguousLabel`
  `detail: null` gap; the existing join arm's per-variant arm
  membership changes accordingly).
- Ordering: producers keep today's canonical order (board order for
  stacks; label-id order for labels; stack/order/id for tasks) —
  only the element shape changes.

**Tests:** unit tests on the rendered candidate rows (typed:
fields of a parsed `serde_json::Value` envelope — `kind` unchanged,
`detail` is an array-free string whose rows parse back into
(title, uuid) pairs via a small test-side split, or better: assert
`detail` contains both uuid strings via structural facts — see the
no-text-assertions carve-out discussion in §3); the `matches!(…,
AmbiguousLabel { ref candidates } if candidates.len() == 2)` tests
keep passing unweakened; one `--json` journey in
`crates/taskboard-app/tests/cli/cli_output.rs` precedent style: two
same-titled labels → `labels` verb error envelope has
`error.kind == "ambiguous-label"` and `error.detail` carrying both
uuids (parse, don't grep).

### 1.3 #191 — REPL completion: remote board ids for `boards select`

**Reality:**
- `boards select <ID>` takes a remote Deck board `u64`
  (`crates/taskboard-app/src/cli.rs`, `boards select` positional;
  `crates/taskboard-app/src/commands/boards.rs:1073` `select`).
- Resolution is **by exact remote id only**, against a **fresh
  listing fetched inside the verb** (`select_prelude`,
  `boards.rs:1109` — `client.boards()` then
  `validated_listing_entry`, `UnknownBoard` otherwise). No prefix,
  no name matching — and deliberately so (a remote id is a number,
  not a selector; #191 asks for completion, not resolution changes).
- Completion today: the `remote_board` positional's kind is
  `Kind::None` by documented design — `completion.rs:276–277`:
  "`remote_board` (`boards select`'s positional — a remote u64,
  server state) completes nothing locally, `boards list` is its
  discoverability floor" (`flag_value_kind`/`positional_kind`, :279).
- The REPL session (`crates/taskboard-app/src/repl.rs`,
  `ReplSession` :509) routes `boards list` as a "per-line
  client-building verb" (:505) — the listing rows never touch
  session state today, so there is genuinely no local source (the
  issue's "needs a small cache design" is still accurate — **not
  stale**).
- The completion helper reads shared state lock-free
  (`ReplHelper`, `completion.rs:785`: one `load_full()` per Tab, no
  channels/awaits/mutation).

**Decision D-191 (the cache design):**
- Session-side cache: `ReplSession` gains
  `remote_boards: Arc<arc_swap::ArcSwap<Vec<RemoteBoardRow>>>` where
  `RemoteBoardRow { remote_id: u64, title: String }` lives beside
  `ReplSession` in `repl.rs`. `ArcSwap` — the AGENTS §3 read
  primitive, same pattern as `AppState`; no `Mutex` (the §3 lock
  ban), no channels: the cache is session bookkeeping, written
  once per successful `boards list` line by the session thread and
  read per Tab by the editor thread, exactly the `AppState` shared-
  state discipline.
- Write seam: where the session dispatcher completes a
  `boards list` line successfully (the same point `boards_use_line`'s
  siblings inspect results), store the rows (`id`, `title`) from the
  listing. Failures leave the previous cache untouched (stale is
  better than empty; the ids are server-stable in practice).
- Read seam: `ReplHelper::new` (:801) gains the cache handle
  (alongside the `AppState` handle); `candidates()` gains
  `Kind::RemoteBoards`: prefix-match the stem against the decimal
  `remote_id.to_string()` **and** the title (both are useful
  discovery keys — ruling R-2 default: match both, ids first in
  ascending-id order, then title matches); candidate rows: display
  `"{id} - {title}"`, replacement the quoted bare id (what the verb
  parses). `positional_kind` maps `"remote_board"` →
  `Kind::RemoteBoards` (replacing the `Kind::None` comment block at
  :276 — the comment's rationale moves to the cache's doc comment).
- **Not connected / never listed / one-shot CLI**: cache empty →
  zero candidates (the `Kind::None`→empty-vec path already renders
  nothing). The one-shot CLI never constructs a `ReplHelper` — its
  behavior is unchanged by construction.

**Tests:** unit tests on the new `candidates` arm (seeded rows,
prefix by id, prefix by title, empty cache → empty); a REPL session
journey in `repl.rs`'s existing in-process session test module
(`run_session` harness with injected editor I/O — no pty needed):
run `boards list` (fake connector/fixture listing), then assert the
helper's `complete()` on `boards select ` yields the listed id row —
typed: replacement strings compared, no text-matching of rendered
menus beyond the candidate strings the pure function returns (those
are the contract).

### 1.4 #198 — `error_detail` payload for `CommandError::Config`

**Reality:**
- `CommandError::Config(Box<ConfigError>)` (`mod.rs`, `From` at
  :577). `error_kind()` already delegates to `err.kind()` (D2 done —
  `mod.rs:610`). `error_detail()` (:722) has **no `Config` arm** →
  `detail: null` for every config failure today. The issue is
  **accurate, not stale**.
- `ConfigError` (`crates/taskboard-app/src/config.rs:1082`) carries
  natural payloads on: `FileNotFound(PathBuf)`, `UnreadableFile { path, .. }`,
  `InvalidDuration { field }`, `InvalidScale { field }`,
  `InvalidTheme { field }`, `DuplicateConnectorName { .. }`,
  `UnknownFixedBoard { .. }`, and the kiosk/web/connector entry
  variants' field names.
- `config print` remains the path-bearing diagnostic surface (issue).
- #167 ruling: envelope versioned (`"v": 1` on the *IPC* wire),
  `--json` payload shapes unversioned — an added `detail` string is
  additive, no schema gate exists to update; the kind-pinning tests
  (`cli_output.rs` O3 `error_kinds_cover_every_variant`) key on
  `error_kind()`, untouched.

**Decision D-198:** one new arm in `error_detail()` mirroring the
existing variants' precedent (a single structural string, no new
kind):
- `FileNotFound(path)` / `UnreadableFile { path, .. }` →
  `Some(path.display().to_string())` (the issue names
  `FileNotFound`; `UnreadableFile` is the same path-payload class —
  included, it is the same one-liner).
- `InvalidDuration { field }` / `InvalidScale { field }` /
  `InvalidTheme { field }` → `Some(field.to_owned())` (the issue
  names `InvalidDuration`; the sibling `field`-payload variants are
  the same class).
- Everything else (Decode, shape-mix variants, connector-entry
  payloads) stays `None` via the existing `_ => None` fall-through —
  **not** speculative: the issue's own trigger law is "when the
  first consumer actually needs the detail", and the field/path/name
  classes are the ones its §"Proposed Approach" names plus their
  immediate siblings sharing the identical payload shape. Anything
  more (structured detail objects) is #167's business.
- This issue lands **first** in the commit order: smallest diff, and
  its arm is independent of #225's.

**Tests:** extend `mod error_detail_tests` (`mod.rs:3411`) with the
typed mapping table (`matches!`/`as_deref()` equality on the
payload strings — precedent assertions already there at :3425–:3438);
one `--json` envelope test: a bad `--config` path yields
`error.kind == "file-not-found"`, `error.detail == <path>` (parsed
fields, not text grep).

### 1.5 #180 — Prefix selectors for stacks/labels

**Reality:**
- The task selector's cascading prefix is **task-only** by recorded
  WI-3 scope decision: `resolve_task` (`tasks.rs:684`) = exact uuid →
  unique ≥8-char case-insensitive uuid prefix → exact live title.
- `resolve_stack` (`tasks.rs:69`) and `resolve_label`
  (`labels.rs:20`) are two-tier: exact uuid → exact live title.
  `labels.rs:19` documents the exclusion ("prefixes stay a task-only
  affordance") — the lift is the issue's ask.
- Every call site that resolves a stack/label by name (complete
  list — none needs a signature change):
  - `resolve_stack`: `commands/stacks.rs:83` (the stacks family's
    selector), `commands/tasks.rs:110` (`resolve_target`),
    `commands/tasks.rs:123` (`stack_groups`), plus the in-file
    triage producers at `tasks.rs:421/:431` and the unit tests at
    `tasks.rs:1159–1234`.
  - `resolve_label`: `commands/labels.rs:173`, `:223`
    (the `or_else` uuid-fallback path), `:307`, and
    `commands/tasks.rs:547` (label assignment).
- Completion parity: `completion.rs` tests at :1580/:1596 assert the
  offered candidates resolve through the very same resolvers —
  prefix acceptance deepens both sides consistently, parity holds.
- GUI sharing: **no shared resolver**. `taskboard-ui-slint` has no
  stack/label name resolver (its only `Ambiguous` hits are timezone
  ambiguity in `due_edit.rs`); the domain's `resolve_label`
  (`merge.rs`) is a different, merge-time function over remote
  labels. Per the stage-3 code-quality mandate's SRP line: the
  resolvers are app-layer CLI policy → they stay in
  `taskboard-app`, one implementation each, app-crate only.

**Decision D-180:** lift `resolve_task`'s prefix tier verbatim into
both resolvers, between the exact-uuid and exact-title tiers:
- Gate: `selector.len() >= 8` (same floor as tasks — a shorter
  prefix over a whole id universe is noise; consistency with the
  shipped tier wins over a shorter floor).
- Needle: `selector.to_lowercase()`; match
  `id.as_uuid().to_string().starts_with(&needle)` — case-
  **insensitive**, same as tasks.
- One prefix hit → that id. Several → `AmbiguousStack`/`AmbiguousLabel`
  with the **matched subset** as candidates (post-D-225 these carry
  title–uuid pairs, so a prefix collision is resolvable from the
  error alone — the composition the dispatcher flagged). Zero →
  fall through to the exact-title tier; a total miss stays
  `UnknownStack`/`UnknownLabel` with the selector verbatim.
- Exact-uuid tier stays first (scripts keep working — the
  `resolve_task` doc-comment law applies verbatim).
- Both resolvers gain the same doc-comment sentence recording the
  lifted tier and deleting `labels.rs:19`'s "task-only" note.

**Tests:** mirror `resolve_task`'s prefix tests into
`tasks.rs`'s `resolve_stack` test block and `labels.rs`'s test
module: unique prefix resolves; two prefixes → `matches!(…,
Ambiguous* { .. })` with `candidates.len() == 2`; <8-char prefix
falls to title tier; uppercase prefix matches; exact uuid still
first; the dead/tombstone exclusion unchanged. Existing
`candidate_prefixes_are_case_sensitive…` completion parity tests
stay green unweakened.

## 2. Commit order & chunk split

One branch, one PR, five commits (rebase-merge hygiene: each stands
alone — build clean, hooks green, meaningful subject):

| # | Commit | Issue | Size |
|---|---|---|---|
| 1 | `feat(app): error_detail payloads for the Config error class (#198)` | #198 | S |
| 2 | `feat(app): Ambiguous* selector payloads carry title-uuid pairs (#225)` | #225 | M |
| 3 | `feat(app): prefix selectors for stacks and labels (#180)` | #180 | M |
| 4 | `feat(app): uuid-shaped stems complete to uuid rows in the REPL (#224)` | #224 | S |
| 5 | `feat(app): REPL completion offers remote board ids for boards select (#191)` | #191 | M |

Rationale: #198 first (smallest, independent); #225 before #180 so
the prefix tier's ambiguity errors land already uuid-carrying (the
composition rule); #224 independent; #191 last (touches the session
struct and the helper constructor — the widest blast radius, and the
commit a possible R-1 journey-plan ruling would delay).

Estimated total: ~400–600 lines including tests; no crate-boundary
crossings (all of `taskboard-app`); no new dependencies.

## 3. Verification at the lowest layer

- **Pure-function unit tests** (the bulk): `live_entries`/`candidates`
  (#224, #191's read side), `resolve_stack`/`resolve_label`
  (#180), `error_detail` (#198, #225's detail side) — `matches!`/
  field equality only.
- **`--json` envelope tests**: parse with `serde_json::Value`
  (`cli_output.rs` house style, its header: "parse with
  `serde_json::Value`, check kinds"); assert `error.kind` equals the
  unchanged kebab kinds and `error.detail`'s structural facts
  (non-null, contains both expected uuid substrings for #225 —
  uuids are generated fixture data, not error *message* text; the
  AGENTS §5 text-assertion ban covers error message/status/log/label
  prose, and the `detail` field's payload content is the contract
  under test here, asserted as parsed fields).
- **REPL session journeys**: #191 through `repl.rs`'s in-process
  session harness (injected editor I/O — the existing pattern; no
  pty/`script` needed, no wall clock). #224 needs no journey: the
  `complete()` glue is already covered end-to-end by
  `complete_routes_live_titles_end_to_end`; the new rows ride the
  same glue, pinned by unit tests + that existing journey staying
  green.
- **Existing journeys unchanged**: every test under
  `crates/taskboard-app/tests/cli/` must pass unmodified; if one
  fails, that is a bug in the change, not a test to weaken (AGENTS
  §5).

## 4. Invariants

1. `--json` envelope stays **additive**: `{"error":{"kind","detail"}}`
   shape frozen; only `detail` gains values where it was `null`.
2. `error_kind()`/`kind()` vocabulary **unchanged** — #198 adds a
   field payload, never a kind; the O3 covers-every-variant test
   passes untouched.
3. Existing REPL journeys and CLI tests unchanged and green; no
   weakened test (AGENTS §5).
4. AGENTS §2: every change lands in `taskboard-app`; the domain and
   `taskboard-ui-slint` are untouched; no network/IO in pure
   functions (`live_entries`, resolvers stay pure over `&AppState`).
5. AGENTS §3: the #191 cache is an `ArcSwap` read primitive — no
   `Mutex`/`RwLock`, no orchestrator, no channels.
6. A1 type policy: `AmbiguousCandidate` is a plain payload struct
   (not a trust-boundary newtype — no minting constructor applies);
   uuids ride the existing `ids::*Id::as_uuid()` accessors.
7. No text assertions on error/log/label prose; the only asserted
   strings are the completion candidate replacement strings and the
   parsed `detail` payload fields — those are the surface contract.
8. `#![forbid(unsafe_code)]` untouched; licensing headers unchanged
   (all edited files are existing `taskboard-app` files).
9. SonarCloud duplicate gate: five commits touch mostly disjoint
   functions; the #180 lift reuses the `resolve_task` tier shape —
   keep the shared logic small and idiomatic per resolver (no
   macro/generalization speculative machinery); if review sees >3 %
   new duplication, extract a tiny shared helper in `commands/`
   (one function, not a framework).

## 5. Stage prompts

### 5.1 Stage 2 — IMPLEMENTATION (paste verbatim)

You are the STAGE 2 (IMPLEMENTATION) agent for the chunk "REPL / CLI
developer-experience batch A" in the taskboard repo (GitHub:
D4id4los/taskboard). Work ONLY inside
`/home/viktoria/src/taskboard-WT-feat-repl-dx-batch-a` (branch
`feat/repl-dx-batch-a`), by absolute path. The main checkout
(`/home/viktoria/src/taskboard`) must not be modified; do not touch
any other `taskboard-WT-*` directory. No push, no PR — your stage
ends at committed work + green fast gate + report.

**Discipline (binding — docs/agent_dispatch.org; restated verbatim)**:
A subagent is killed after ~600s without observable activity.
**Long-command discipline**: (1) *The coverage trio never runs inside
a subagent*: a stage-2/stage-3 agent's gate is the pre-commit hooks
(automatic) plus `scripts/run-quality-gates.sh cargo nextest run
--workspace` (flock-safe; background + poll with useful work between
polls if needed); the dispatcher runs the full AGENTS §10 suite
between stage 2's landing and stage 3's ship. *Flock-deferral rule:
when the gate lock is contended and no other useful work remains,
never block — commit all landed work, report "gate deferred: lock
held by <holder>", and end the stage; the dispatcher runs the gate.*
(2) *Stage 3's scope ends at PR-open*: push, open the PR, report —
the dispatcher owns `gh pr checks --watch`, `mergeStateStatus CLEAN`,
teardown, and at-merge issue closures. (3) *Any command expected over
~5 minutes runs backgrounded* with short interleaved polls and useful
work between polls — commit all landed work BEFORE any wait. Large
scratch under /var/tmp, never /tmp. (4) **Every agent-launched cargo
invocation routes through `scripts/memory-gate.sh`** — nothing bare.
(5) *Stage prompts restate this discipline verbatim.* **Never commit
with `--no-verify` or any hook bypass.** Never let a test or binary
you run touch the user's real taskboard data (isolated config/data
dir under /var/tmp; the helpers plant `TASKBOARD_TEST_SANDBOX`).
**The required SonarCloud quality gate fails a PR whose NEW code has
more than 3 % duplicated lines** (it blocked five PRs in this run).
If you run `scripts/ux-coverage.sh`, pass `--root <your worktree>`.

**Normative origin**: the chunk plan
`.artifacts/plans/2026-11-28-repl-dx-batch-a-plan.md` in this
worktree — its §1 decisions D-198/D-225/D-180/D-224/D-191 are
binding (file:line realities, payload shapes, grammars, ordering);
its §2 commit order and subjects are binding; §3 verification and
§4 invariants are binding. The five issue bodies (#198, #225, #180,
#224, #191) are the user-need record; where the plan is more
specific, the plan wins. TDD per AGENTS §5: write the failing test
first per feature, then the production change.

Execute in order, one standalone commit per feature (subjects in
plan §2):

1. **#198** — `error_detail` arm for `CommandError::Config` in
   `crates/taskboard-app/src/commands/mod.rs` (`error_detail`,
   ~line 722; tests in `mod error_detail_tests` ~line 3411): map
   `FileNotFound`/`UnreadableFile` → path, `InvalidDuration`/
   `InvalidScale`/`InvalidTheme` → field; all else stays `None`.
   Plus one parsed-envelope test (`error.kind == "file-not-found"`,
   `error.detail == path`).
2. **#225** — `AmbiguousCandidate { title, id }` (app crate,
   `commands/mod.rs` beside `CommandError`); retype the
   `candidates` field of `AmbiguousTask`/`AmbiguousStack`/
   `AmbiguousLabel` to `Vec<AmbiguousCandidate>`; Display renders
   `"{title} - {id}"` rows joined `" | "`; `error_detail()` joins
   the same rows for all three (closing the `AmbiguousLabel`
   detail-null gap). Update every producer: `tasks.rs:80/99/421/431`
   (stacks), `tasks.rs:707/722` (tasks), `labels.rs:38/307`
   (labels). The `candidates.len()` assertions in `labels.rs:417/
   :470` and `tasks.rs` must survive **unweakened**. `kind()`
   vocabulary unchanged.
3. **#180** — lift the `resolve_task` prefix tier (exact uuid →
   ≥8-char case-insensitive uuid prefix → exact title) into
   `resolve_stack` (`tasks.rs:69`) and `resolve_label`
   (`labels.rs:20`); ambiguity errors carry the matched subset (now
   uuid-paired via #225). Mirror `resolve_task`'s prefix tests into
   both modules. No signature changes; call sites
   (`stacks.rs:83`, `tasks.rs:110/123/547`, `labels.rs:173/223/307`)
   untouched.
4. **#224** — in `crates/taskboard-app/src/completion.rs`
   `live_entries` (~line 725): a uuid-shaped stem (≥8 chars, only
   `[0-9a-fA-F-]`) switches the mode to case-insensitive
   prefix-match against the uuid strings, emitting one plain
   full-uuid row per hit (no title rows in that mode); otherwise
   today's behavior verbatim. Unit tests per plan §1.1; the
   existing collision tests stay green.
5. **#191** — `ReplSession` gains
   `remote_boards: Arc<arc_swap::ArcSwap<Vec<RemoteBoardRow>>>`
   (`RemoteBoardRow { remote_id: u64, title: String }` in
   `repl.rs`), filled on a successful `boards list` session line;
   `ReplHelper::new` gains the handle; `candidates()` gains
   `Kind::RemoteBoards` (prefix by decimal id and by title, id rows
   `"{id} - {title}"`, replacement the bare id);
   `positional_kind("remote_board")` routes `Kind::RemoteBoards`
   (replacing the `Kind::None` rationale at `completion.rs:276`).
   Empty cache → no candidates; one-shot CLI unchanged. Session
   journey test via the existing in-process harness.

**Gate**: pre-commit hooks run automatically per commit. Then
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(background + poll; flock-deferral rule above). Targeted iteration
during development: `scripts/memory-gate.sh cargo nextest run -p
taskboard-app <filters>`.

**Tests that must not have been weakened** (verify by diffing test
bodies, not just filenames): the `Ambiguous*` `candidates.len()`
matches in `labels.rs`/`tasks.rs`; `completion.rs` collision/parity
tests (`candidate_prefixes_are_case_sensitive_and_collisions_offer_uuid_rows`,
`colliding_stack_and_label_titles_offer_uuid_rows_with_the_same_parity`,
`a_colliding_group_replaces_only_its_title_row_and_keeps_canonical_order`,
`live_candidates_parity_the_selector_filters_and_orderings`);
`cli_output.rs` O3 `error_kinds_cover_every_variant`; every test
under `crates/taskboard-app/tests/cli/`.

**Diff-shape rules**: all changes inside `crates/taskboard-app`
(anything else needs a recorded reason in your report); no new
dependencies; no `Cargo.toml` edits expected; comments state
constraints, not narration; no dead code or speculative generality;
single level of abstraction per function body; every commit
standalone (builds, hooks green, meaningful subject — rebase-merge
hygiene, AGENTS §8).

**Out-of-scope findings → `backlog:` issues immediately** (search
first with `gh issue list --search`); report numbers. Known and
deliberately out of scope: `AmbiguousHabit`/`AmbiguousJournalTarget`
error_detail gap (**#1597** — do not fix here), #167 payload
versioning.

Report: per-commit summary, gate evidence (or "gate deferred: lock
held by <holder>"), deviations, issue numbers.

### 5.2 Stage 3 — REVIEW (paste verbatim)

You are the STAGE 3 (REVIEW) agent for the chunk "REPL / CLI
developer-experience batch A" in the taskboard repo (GitHub:
D4id4los/taskboard). Work ONLY inside
`/home/viktoria/src/taskboard-WT-feat-repl-dx-batch-a` (branch
`feat/repl-dx-batch-a`), by absolute path. The main checkout
(`/home/viktoria/src/taskboard`) must not be modified except the
sanctioned absolute-anchored worktree teardown at the very end
**(do not remove the worktree — the dispatcher owns teardown per the
long-command discipline)**; do not touch any other `taskboard-WT-*`
directory. **Your scope ends at PR-open**: push, open the PR,
report — the dispatcher owns `gh pr checks --watch`,
`mergeStateStatus CLEAN`, teardown, and at-merge issue closures.

**Discipline (binding — docs/agent_dispatch.org; restated verbatim)**:
A subagent is killed after ~600s without observable activity.
**Long-command discipline**: (1) *The coverage trio never runs inside
a subagent*: a stage-2/stage-3 agent's gate is the pre-commit hooks
(automatic) plus `scripts/run-quality-gates.sh cargo nextest run
--workspace` (flock-safe; background + poll with useful work between
polls if needed); the dispatcher runs the full AGENTS §10 suite
between stage 2's landing and stage 3's ship. *Flock-deferral rule:
when the gate lock is contended and no other useful work remains,
never block — commit all landed work, report "gate deferred: lock
held by <holder>", and end the stage; the dispatcher runs the gate.*
(2) *Stage 3's scope ends at PR-open*: push, open the PR, report —
the dispatcher owns `gh pr checks --watch`, `mergeStateStatus CLEAN`,
teardown, and at-merge issue closures. (3) *Any command expected over
~5 minutes runs backgrounded* with short interleaved polls and useful
work between polls — commit all landed work BEFORE any wait. Large
scratch under /var/tmp, never /tmp. (4) **Every agent-launched cargo
invocation routes through `scripts/memory-gate.sh`** — nothing bare.
(5) *Stage prompts restate this discipline verbatim.* **Never commit
with `--no-verify` or any hook bypass.** Never let a test or binary
you run touch the user's real taskboard data (isolated config/data
dir under /var/tmp; the helpers plant `TASKBOARD_TEST_SANDBOX`).
**The required SonarCloud quality gate fails a PR whose NEW code has
more than 3 % duplicated lines** (it blocked five PRs in this run).
If you run `scripts/ux-coverage.sh`, pass `--root <your worktree>`.

Begin by rebasing onto `main`: `git fetch origin --prune`; rebase
`feat/repl-dx-batch-a` onto `origin/main` (AGENTS §8 rebase dance —
drop already-merged duplicates, resolve only real conflicts); push
`--force-with-lease` if history was rewritten. Then review the
entire branch diff versus the post-rebase base against the chunk
plan `.artifacts/plans/2026-11-28-repl-dx-batch-a-plan.md` (§1
decisions D-198/D-225/D-180/D-224/D-191 normative; §4 invariants
binding) + AGENTS rules, implement every finding on the branch
(amend/reword, never duplicate-subject fixups), re-run the fast
gate, then push and open the PR to `main` with `gh` (body: per-issue
summary + test plan) and report the URL. Nothing landed may bypass
hooks.

**Code-quality mandate** (stage 3): beyond functional review,
evaluate (a) code quality: naming, comment discipline (comments
state constraints, not narration), idiomatic use of the approved
stack, no dead code or speculative generality, test quality per
AGENTS §5; (b) the Single Responsibility Principle: the crate-role
boundaries of AGENTS §2 are the SRP line — pure resolvers/completion
live in the domain crate when the GUI shares them, otherwise in the
app crate; (c) a single level of abstraction per function body.
Findings are fixed on the branch.

Specific review checks for this chunk:
- **Envelope additivity** (plan §4.1–4.2): `error_kind()` vocabulary
  byte-identical to `origin/main`'s; only `detail` gained values
  where it was `null`. Diff the kind table specifically.
- **Unweakened tests**: the `Ambiguous*` `candidates.len()` matches
  (`labels.rs:417/:470`, `tasks.rs`), the completion collision/
  parity quartet (`completion.rs` ~1516–1641), `cli_output.rs` O3,
  all of `tests/cli/` — bodies compared against the base, not just
  present.
- **Purity** (plan §4.4): `live_entries`, `resolve_stack`,
  `resolve_label` take `&AppState`/plain data, no IO, no async;
  the #191 cache writes happen only in the session thread.
- **AGENTS §3**: the cache is `ArcSwap`, no `Mutex`/`RwLock`.
- **SonarCloud duplication**: eyeball the #180 lift for copy-paste
  bulk; if the two lifted tiers + the task tier read as >3 %
  duplication, a single small shared helper in `commands/` is the
  fix — not a macro, not a framework.
- **No text assertions** beyond the sanctioned contract strings
  (candidate replacement strings; parsed `detail` fields).

Out-of-scope findings → `backlog:` issues (search first); report
numbers. **Do not remove the worktree** — the dispatcher owns
teardown. Report: PR URL, findings fixed, gate evidence (or "gate
deferred: lock held by <holder>"), issue numbers.

## 6. Rulings requested

- **R-1 — UX journey plans for #180/#191** (§0): default = no
  journey plan (no new verb/badge/view/setting; completion rows and
  selector inputs are affordances on existing surfaces; three
  post-activation CLI precedents cited). Alternative: dispatcher
  demands a mini journey plan from `.artifacts/templates/
  ux-journey-plan.md` before stage 2 — costless, #180/#191 are the
  last two commits.
- **R-2 — #191 completion match keys** (§1.3): default = prefix-match
  both the decimal remote id and the board title (ids offered
  first). Alternative: ids only (stricter, matches the issue's
  letter but hides the discovery value `boards list` provides).
- **R-3 — #224 uuid-stem mode exclusivity** (§1.1): default = a
  uuid-shaped stem offers uuid rows *only* (no title rows that Tab).
  Alternative: union title + uuid rows (noisier menu; a hex-looking
  title pollutes the uuid mode).
- **R-4 — #225 payload shape** (§1.2): default = typed
  `AmbiguousCandidate { title, id }` in the app crate, rendered
  `title - uuid` in both Display and `detail`. Alternative: keep
  `Vec<String>` with pre-rendered entries (less typed, loses the
  structured pair for a future `--json` consumer).
- **R-5 — one PR for all five** (§2): default = one branch/PR, five
  commits (AGENTS §8 "one PR per plan"; the features share the
  completion/error surfaces and #180 composes with #225, so per-issue
  PRs would stack needlessly). Alternative: split #191 (the only
  commit touching the session struct) into its own PR if the
  dispatcher wants a smaller review surface.

All defaults proceed unless the dispatcher overrides before stage 2.
