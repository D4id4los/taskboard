#!/usr/bin/env bash
# The atlas golden regeneration's single citable spelling (#2171).
#
# Regenerates the layout-atlas golden cells of EXACTLY the named
# capture job(s): each run sets TASKBOARD_REGEN_GOLDENS=1 and
# TASKBOARD_REGEN_JOB=<job> and filters nextest to that one job. The
# atlas harness refuses any other regen spelling before it renders or
# writes (the single-job contract; the refusal's homes are
# tests/atlas/common.rs `regen_job_contract` + `run_capture_job`), so
# an unfiltered or wrong-named run damages zero corpus bytes.
#
# This script is ATLAS-ONLY by design (never a generic "regen all
# goldens"): the journeys tier's protocol is whole-corpus PNG-only
# re-recording (#2182), and the icon probes carry per-site flags.
#
# The named job's run FAILS at its marker BY DESIGN — a regen run can
# never pass (the corpus's protocol). The working-tree PNG + sidecar
# diff is the review artefact; follow with an unfiltered compare-only
# run (no env vars) before landing. Normative home:
# docs/testing_strategy.org §7 Tier 3.
#
# The multi-arg form — every job of the atlas binary, one run each —
# is the atlas half of an encoder-bump whole-corpus regen commit
# (tests/support/golden_compare.rs's protocol).
#
# Find the job names (each is its capture test's fn name):
#   grep -rn 'run_capture_job(' crates/taskboard-ui-slint/tests/atlas/
#
# Usage:
#   scripts/regen-atlas-goldens.sh <job> [<job> ...]
set -uo pipefail

usage() {
  cat >&2 <<'EOF'
usage: scripts/regen-atlas-goldens.sh <capture-job> [<capture-job> ...]

Re-records the atlas golden cells of exactly the named capture job(s),
one gated nextest run per job (TASKBOARD_REGEN_GOLDENS=1 +
TASKBOARD_REGEN_JOB=<job>, filtered to <job>). There is no "all jobs"
default: per-job targeting is the contract (#2171).

Each job's run fails at its marker by design (a regen run can never
pass) — the PNG + sidecar diff is the review artefact. Normative home:
docs/testing_strategy.org §7 Tier 3. Job names (the capture tests' fn
names):
  grep -rn 'run_capture_job(' crates/taskboard-ui-slint/tests/atlas/
EOF
}

if (( $# == 0 )); then
  usage
  exit 2
fi

# No cd magic: the relative script paths below are the repo root's, so
# refuse to run from anywhere else.
if [[ ! -f scripts/memory-gate.sh ]]; then
  echo "regen-atlas-goldens: not at the repository root (scripts/memory-gate.sh not found) — run from the checkout/worktree root" >&2
  exit 2
fi

echo "regen-atlas-goldens: each job's run fails at its marker by design (a regen run can never pass); the PNG + sidecar diff is the review artefact"

status=0
for job in "$@"; do
  echo "regen-atlas-goldens: running capture job: $job"
  TASKBOARD_REGEN_GOLDENS=1 TASKBOARD_REGEN_JOB="$job" \
    scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test atlas_suites "$job"
  run_status=$?
  echo "regen-atlas-goldens: job $job exited ${run_status}"
  if (( run_status > status )); then
    status=$run_status
  fi
done

if (( status == 0 )); then
  echo "regen-atlas-goldens: WARNING: every requested job exited 0 — that is NOT the regen protocol's expected shape (a regen run fails at its marker); investigate before trusting this output" >&2
fi

exit "$status"
