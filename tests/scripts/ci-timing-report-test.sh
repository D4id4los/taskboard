#!/usr/bin/env bash
# Fixture test for scripts/ci-timing-report.py (the CI cycle-time plan's
# phase 4 item 1).
#
# The pure core runs through --self-test (the tool's own fixture weeks:
# lanes, nearest-rank percentiles, queue delay, the verdict table). This
# script drives the CLI: the exit-code contract (0 ok, 1 slow without
# --verdict-out, 0 with it, 2 could-not-check), the verdict rows the
# lane-watch wrapper consumes, the --json document's shape, --out, and
# the "could not check never reads green" law over a fake gh (the GH env
# seam) that serves the fixture weeks, fails, or drifts. Typed outcomes
# only: exit codes, the verdict rows' columns, the document's structure.
#
# Usage: bash tests/scripts/ci-timing-report-test.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
tool="$root/scripts/ci-timing-report.py"

scratch="$(mktemp -d -p /var/tmp)"  # #1043: scratch never on the tmpfs /tmp
trap 'rm -rf "$scratch"' EXIT

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

# A Wednesday inside ISO week 2026-W53: the judged weeks are 2026-W51
# and 2026-W52 (the tool's own fixture clock).
NOW="2026-12-30T06:00:00Z"

# gen.py: the fake gh's fixture server — the tool's own `_fixture` over
# the fixed clock, served as `gh run list` and `gh api …/jobs` documents.
cat >"$scratch/gen.py" <<'PY'
import importlib.util, json, os, sys
spec = importlib.util.spec_from_file_location("tool", os.environ["TOOL"])
tool = importlib.util.module_from_spec(spec)
sys.modules["tool"] = tool  # dataclasses resolve their module through sys.modules
spec.loader.exec_module(tool)
from datetime import datetime, timezone
now = datetime(2026, 12, 30, 6, 0, tzinfo=timezone.utc)
mode = sys.argv[1]
if mode == "runs":
    # gh filters by --event; so does the fake (an unfiltered listing would
    # count every run twice and hide it behind unchanged p50s).
    event = sys.argv[sys.argv.index("--event") + 1]
    runs, _ = tool._fixture(now)
    print(json.dumps([run for run in runs if run["event"] == event]))
elif mode == "jobs":
    _, jobs = tool._fixture(now)
    run_id = int(sys.argv[2].rsplit("/", 2)[1].split("?")[0])
    # The endpoint's envelope, as gh api prints it.
    rows = jobs.get(run_id, [])
    print(json.dumps({"total_count": len(rows), "jobs": rows}))
PY
export TOOL="$tool"
export CI_TIMING_BACKOFF=0  # the gh retry never sleeps in the fixture

# The fake gh counts its api calls (the sampling case reads the count).
cat >"$scratch/gh-ok" <<SH
#!/usr/bin/env bash
case "\$1" in
  run) exec python3 "$scratch/gen.py" runs "\${@:2}" ;;
  api) echo "\$2" >> "$scratch/api-calls"; exec python3 "$scratch/gen.py" jobs "\$2" ;;
esac
exit 64
SH
cat >"$scratch/gh-fail" <<SH
#!/usr/bin/env bash
echo "gh: network trouble" >&2
exit 1
SH
cat >"$scratch/gh-drift" <<SH
#!/usr/bin/env bash
echo '{}'
SH
cat >"$scratch/gh-empty" <<SH
#!/usr/bin/env bash
echo '[]'
SH
chmod +x "$scratch"/gh-*

code=0
run() { # run <gh> <args…>: prints the exit code, captures stdout
  GH="$scratch/$1" python3 "$tool" "${@:2}" >"$scratch/out" 2>"$scratch/err" || code=$?
  echo "$code"
}

# 1. The pure core.
python3 "$tool" --self-test >/dev/null || fail "self-test"

# 2. Slow without --verdict-out: exit 1; the document's verdicts.
c="$(run gh-ok --now "$NOW" --json)" || true
[ "$c" = "1" ] || fail "slow without --verdict-out exits 1 (got $c: $(cat "$scratch/err"))"
python3 - "$scratch/out" <<'PY' || fail "the json document's shape"
import json, sys
doc = json.load(open(sys.argv[1]))
assert doc["schema"] == "ci/timing-report" and doc["v"] == 1
assert doc["verdicts"] == {"pr": "slow", "main": "ok"}, doc["verdicts"]
weeks = sorted({row["week"] for row in doc["rows"]})
assert weeks == ["2026-W51", "2026-W52", "2026-W53"], weeks
pr = {(row["week"]): row for row in doc["rows"] if row["lane"] == "pr"}
assert pr["2026-W51"]["wall_p50"] == 40.0 and pr["2026-W52"]["wall_p50"] == 30.0
PY

# 3. With --verdict-out: exit 0 on a slow lane (the wrapper reads the rows).
c="$(run gh-ok --now "$NOW" --verdict-out "$scratch/verdict" --out "$scratch/report.md")" || true
[ "$c" = "0" ] || fail "verdict-out exits 0 on slow (got $c)"
[ -s "$scratch/report.md" ] || fail "--out wrote the report"
[ "$(awk '{print $1, $2}' "$scratch/verdict" | tr '\n' ';')" = "pr slow;main ok;" ] || fail "verdict rows: $(cat "$scratch/verdict")"

# 4. The markdown goes to stdout when --json is absent.
c="$(run gh-ok --now "$NOW")" || true
[ "$c" = "1" ] || fail "markdown path exits 1 on slow (got $c)"
grep -q '^| pr | 2026-W52 |' "$scratch/out" || fail "markdown carries the pr week row"

# 5. Could-not-check never reads green — with and without --verdict-out.
for gh in gh-fail gh-drift; do
  rm -f "$scratch/verdict"
  c="$(run "$gh" --now "$NOW" --verdict-out "$scratch/verdict")" || true
  [ "$c" = "2" ] || fail "$gh with --verdict-out exits 2 (got $c)"
  [ ! -e "$scratch/verdict" ] || fail "$gh wrote a verdict file"
  c="$(run "$gh" --now "$NOW")" || true
  [ "$c" = "2" ] || fail "$gh exits 2 (got $c)"
done
c="$(GH=/nonexistent/gh python3 "$tool" --now "$NOW" >/dev/null 2>&1 || echo $?)" || true
[ "$c" = "2" ] || fail "a missing gh exits 2 (got $c)"

# 6. An empty listing is a delivered report with nothing to judge.
rm -f "$scratch/verdict"
c="$(run gh-empty --now "$NOW" --verdict-out "$scratch/verdict")" || true
[ "$c" = "0" ] || fail "empty listing exits 0 (got $c)"
[ ! -s "$scratch/verdict" ] || fail "empty listing wrote verdict rows"

# 7. The job-level reads are a sample: --jobs-limit N reads at most N
#    runs' jobs per event (the listing order is newest first).
rm -f "$scratch/api-calls"
c="$(run gh-ok --now "$NOW" --json --jobs-limit 2)" || true
[ "$c" = "1" ] || fail "--jobs-limit keeps the verdict (got $c)"
[ "$(wc -l <"$scratch/api-calls")" = "4" ] || fail "--jobs-limit 2 read $(wc -l <"$scratch/api-calls") job documents, expected 4"
python3 - "$scratch/out" <<'PY'
import json, sys
doc = json.load(open(sys.argv[1]))
judged = [row for row in doc["rows"] if row["week"] != "2026-W53"]
# Two sampled per EVENT in total — the fixture serves the runs in id
# order, so the two oldest PR runs (the older judged week) carry the
# sample, and likewise the two oldest main runs.
assert sum(row["sampled"] for row in judged if row["lane"] == "pr") == 2, doc["rows"]
assert sum(row["sampled"] for row in judged if row["lane"] == "main") == 2, doc["rows"]
PY

# 8. Usage guards.
c="$(run gh-ok --weeks 0)" || true
[ "$c" = "2" ] || fail "--weeks 0 exits 2 (got $c)"

echo "ci-timing-report-test: ok"
