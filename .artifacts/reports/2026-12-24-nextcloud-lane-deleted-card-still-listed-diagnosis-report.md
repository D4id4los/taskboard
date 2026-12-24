# Diagnosis report — #2358: the lane red is the publish-created app-data anchor card, not a lost delete

- **Date**: 2026-12-24 (stage-2 reproduction round on the lane branch
  `fix/nextcloud-lane-deleted-card-listed-2026-12-24`, worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-nextcloud-lane-deleted-card-listed-2026-12-24`,
  at origin/main = `70f0b9340` + plan commit `00de979ac`; times CET from `date`).
- **Chunk**: the plan
  `.artifacts/plans/2026-12-24-nextcloud-lane-deleted-card-still-listed-plan.md`
  §6 reproduction protocol, executed 07:27–07:40 CET. This report is the
  B-arm artefact: **no product byte and no test byte changes land with
  this round**; stage 2 stops at the ruling point (§5).
- **Verdict in one sentence**: `it_nextcloud_docker_cli_editing_push`
  fails deterministically because the publish ceremony (since #1770's
  `upload_local: true`, 2026-12-22) uploads the board's app-data sidecar,
  whose flush ladder creates the `[taskboard] app-data` anchor card on
  the remote board — so the server legitimately holds **2** cards where
  the journey's server-truth assertion still demands exactly **1**; the
  doomed card itself was deleted server-side successfully.

## 1. Environment and reproduction (plan §6 steps 1–2)

Resolved server pair on the local tier (the evidence CI's logs lack —
#2361): Nextcloud **35.0.1** (`curl -s http://127.0.0.1:8370/status.php`,
`versionstring: 35.0.1`, `version: 35.0.1.1`), Deck **1.19.0** (the
setup's echo `deck 1.19.0 installed`, confirmed `occ app:list`
`- deck: 1.19.0`), image `nextcloud:35-apache` (local image
`f4e0ee28ac9e`, created 2026-10-06). CI's green (49829783958) and red
(51318943076) runs both resolved Deck **1.19.3** (plan P4) — the
app-store pointer has since moved *down* to 1.19.0; a version delta is
therefore real but **not causal**: the extra card is created by the
app's own `POST boards/7/stacks/10/cards` (traced below), not by any
server-side behaviour change.

Reproduction: **5/5 runs failed** with the exact CI shape —
`it_docker.rs:632:5: assertion left == right failed: the doomed card is
gone, left: 2, right: 1` (journey durations 9.170s / 7.437s / 6.032s /
5.996s / 5.962s; full outputs under `/var/tmp/tbdisp-2358-impl/run1.log`
… `run5.log`, box idle otherwise, MemAvailable 22.7 GB at tier-up). The
failure is deterministic on this tier, not a sporadic race.

## 2. Discrimination (plan §6 step 3): neither arm A nor the literal arm B

Method: one diagnostic run with a temporary, since-removed byte-exact
test edit — a tracing subscriber init at the top of the journey (the
journey process has no subscriber; only `main.rs:49-63` installs one) —
plus the plan's bounded-poll probe inserted between the first listing
read and the assertion block: poll
`client.stacks(remote_board_id, StackFilter::Active)` every 500 ms up to
30 s, printing each poll's card count. The probe is pure observation and
never changed the test's verdict; the run still failed at `:632`.
Deviation note: the capture ran with
`RUST_LOG=taskboard_app=trace,taskboard_state=trace,taskboard_domain=trace,taskboard_sync_nextcloud=trace`
(the brief said `debug`) because the push-group evidence line is a
`trace!` event (`push_exec/execute.rs:67`), invisible at debug. Tracing
evidence was read before the probe result, per the plan's order. Full
capture: `/var/tmp/tbdisp-2358-impl/diag1.log`.

**The delete applied (candidate B's literal mechanism is disproven):**

- `diag1.log:843` — `executing push group group=PushGroup { target:
  Task(TaskId(01a2a6c2-edf3-…)), materialized: DeleteTask { task:
  TaskId(01a2a6c2-edf3-…) }, primary: OpId(01a2a6c3-013a-…) }` — the
  final cycle's push executed the `DeleteTask` group.
- `diag1.log:846` — `deck card deleted card_id=22` (the doomed card was
  created as card 22 at `diag1.log:161`). No 404, no re-resolve, no
  silent-apply arm (`push_exec/execute.rs:88-91,1037-1135` not taken).
- `diag1.log:872-874` — `pushed task delete finalized rule="R9"`; the
  fold landed; the cycle completed (`diag1.log:934`,
  `duration_ms=358`).

**The listing does not lag (candidate A's mechanism is disproven):**

- Probe first read: 2 cards — `"taskboard-it-e2c9249a-edited"` (the
  survivor) and `"[taskboard] app-data"`.
- `diag1.log:1191` — `PROBE NEVER SETTLED within 30 s (55 polls)`: the
  listing held 2 cards on every one of 55 polls across 30 s. The
  doomed card is gone and never returns; the predicate "exactly one
  card, the survivor's identity" is simply not the server's steady
  state. An event-driven wait with that same predicate (the Q1=1a fix)
  would be a guaranteed-red slow failure, not a fix — so arm A was
  **not** taken.

**What the extra card is** (`diag1.log:171-177`, timestamps 06:35:23):

1. `flush work gate … verdict=true clause="group queued"`
   (`crates/taskboard-sync-nextcloud/src/flush.rs:249`).
2. `flush ladder resolved board=7 action=Create ladder=Create`
   (`flush.rs:574`).
3. `creating deck card board_id=7 stack_id=10 title=[taskboard]
   app-data` → `deck card created card_id=23`
   (`crates/taskboard-domain/src/appdata.rs:37`,
   `ANCHOR_CARD_TITLE`).
4. `flush ladder step landed board=7 card=23 step="create_card"`, then
   `uploading deck attachment … file_name=taskboard-appdata.json
   bytes=36` — the sidecar document rides the anchor card's attachment.

This happened in the **publish cycle** (06:35:22–23), before any edit
verb or the delete (06:35:27) — the board has held 2 cards since the
moment the journey bound it.

## 3. The mechanism chain, file:line per step

1. `crates/taskboard-app/src/commands/boards.rs:826` — `publish_on`
   builds `BindBoard` with `upload_local: true`. Commit `043111cc9`
   (`fix(app): publish_on uploads local content (#1770)`, 2026-12-22) —
   inside the green→red window `f1d61fa58..e2e39548a`, one day before
   the red run (plan P8).
2. `crates/taskboard-domain/src/command.rs:1558-1559` — the bind
   fan-out enqueues `LocalOp::FlushBoardAppData(board_id)` when the
   board holds a live task or habit (`command.rs:1485` documents the
   board-carried sidecar trigger; the journey's board has two live
   tasks at publish time). Commit `4b3c7be46`
   (`fix(domain): publish upload enqueues the unbound descendants
   (#1770)`, 2026-12-22). Verified NEW in the window:
   `git show f1d61fa58:crates/taskboard-domain/src/command.rs` contains
   `FlushBoardAppData` (21 mentions — the op existed) but neither
   `plan_bind_upload_population` nor `upload_local` (both greps empty),
   so at green the publish ceremony enqueued no sidecar flush and the
   board stayed at 1 card — which is why the same journey passed on
   2026-12-16.
3. The next cycle's flush ladder resolves `action=Create`
   (`flush.rs:574`; the ladder and `flush.rs` are unchanged in the
   window, plan P6) and creates the anchor card
   (`appdata.rs:37`) + uploads `taskboard-appdata.json`.
4. The journey's server-truth read (`it_docker.rs:625-628`) sees the
   listing; `it_docker.rs:632`
   `assert_eq!(server_stacks[0].cards.len(), 1, "the doomed card is
   gone")` fails on the count. The assertion's message is misleading:
   the doomed card IS gone; the second card is the product-created
   anchor.

So the lane red is the drift detector working: the **test's premise**
("a published board holds exactly one card") went stale the day #1770's
publish posture started uploading the sidecar document. The product
behaviour is the designed app-data lane (the anchor card is the
sidecar's carrier), not a defect in the delete path — the plan's
candidate B sub-mechanisms (B1 unbound-arm race, B2 silent-apply arms,
B3 create-echo fold gap) are all disproven by the trace: the delete op
was enqueued (bound arm), executed, applied, and folded.

## 4. Box context for the timings (agent_dispatch.org §6 measurement hygiene)

Runs 07:28–07:40 CET on the dev box; MemAvailable 22.7 GB at tier-up;
no other compiling agent ran (the memory gate's lock was uncontended;
`memory-gate:` banner confirms the branch target dir
`/var/tmp/taskboard-target/fix-nextcloud-lane-deleted-card-listed-2026-12-24`,
pre-warmed by the dispatcher). First run paid a 43.97s test-profile
re-link; later runs were warm. The container named `competent_cerf` on
this box is another project's and was never touched.

## 5. The ruling point (stage 2 stops here — nothing product-side is decided)

The reproduction confirms **neither** the plan's candidate A (listing
lag; the listing never settles under the same predicate) **nor** its
literal candidate B (the delete applied cleanly). The ruling the
operator needs before any fix chunk is cut:

1. **What should the journey assert?** The server truth after the
   journey is now "the survivor card (`{run}-edited`, duedate set) plus
   the `[taskboard] app-data` anchor card". The fix shape is a
   test-side re-derivation of `it_docker.rs:629-662`: assert the
   survivor's card by identity, assert the anchor card's presence
   (title `ANCHOR_CARD_TITLE`), and re-derive the card-detail reads
   (`:633-:648` index `cards[0]`) for the new 2-card shape. Whether the
   anchor card belongs in the *active-stack* assertion (vs being
   tolerated anywhere on the board) is part of that ruling. Nothing a
   user can see changes in a test-side fix — but the test's asserted
   semantics about user-visible board content are being re-derived,
   which is why this stops for the ruling instead of landing one.
2. **UX-facing fact for the operator**: since `043111cc9`, publishing a
   board to Deck creates a visible `[taskboard] app-data` card on the
   user's board during the publish cycle. If that surface is intended
   (it is the documented sidecar carrier), no product action; if not,
   that is a product design question outside this chunk's scope.
3. **The assertion message** at `it_docker.rs:632` ("the doomed card is
   gone") no longer describes the failure it guards; a fix chunk should
   restate it.
4. **#2362's premise** (the sibling single-read sites `:158`/`:397`
   share the lane red's race shape) does not hold for THIS red — there
   was no race; the single-read-oracle fragility remains a separate,
   real concern for those sites, unaffected by this diagnosis.

## 6. Evidence inventory

- Reproduction runs: `/var/tmp/tbdisp-2358-impl/run{1..5}.log` (5/5
  failed at `it_docker.rs:632`, `left: 2, right: 1`).
- Diagnostic capture (temporary subscriber + probe, restored byte-exact,
  sha256-verified): `/var/tmp/tbdisp-2358-impl/diag1.log`;
  the pre-edit snapshot: `/var/tmp/tbdisp-2358-impl/it_docker.rs.snapshot`.
- Version evidence: `status.php` + `occ app:list` readings in §1.
- No token or credential value appears in this report or any capture
  quoted here.
