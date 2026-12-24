#!/usr/bin/env bash
# Fixture test for scripts/nextcloud_it_setup.sh (#2361).
#
# Pins the `up` path's stream contract at the shell boundary, docker-free:
#   1. the version report (the gap #2361 closes) — stderr carries
#      `it-setup: resolved Nextcloud <versionstring> (version <version>)`
#      and `it-setup: resolved Deck <version>` with the injected values;
#   2. the eval contract — stdout is EXACTLY the three-line export block
#      (URL/USER/TOKEN under EXPORT_PREFIX), eval-able to the seam values,
#      and never carries version text (a version line on stdout would be
#      eval'd by every consumer);
#   3. the whole `up` run exits 0.
#
# The stub docker answers only the invocations cmd_up makes (compose up,
# occ app:list/app:install/user:info/user:add/list/user:add-app-password,
# dispatched on the args after the `occ` marker); the deck app shows up in
# app:list only after a stubbed app:install (a scratch state file flips
# it). The status.php stand-in is a loopback python http.server serving
# the injected version pair — the fixture's oracle for row 1.
#
# Rows do not abort the run: the RED-first oracle needs one run showing
# which rows hold and which fail; the summary still exits nonzero on any
# failed row, so CI goes red all the same.
#
# Usage: tests/scripts/nextcloud-it-setup-test.sh  (repo root or anywhere)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
script="$root/scripts/nextcloud_it_setup.sh"

scratch="$(mktemp -d)"
rm_scratch() { rm -rf "$scratch"; }
# Set before anything can exit: kills the stand-in once started, always
# removes the scratch dir.
http_pid=""
trap 'kill "$http_pid" 2>/dev/null || true; rm_scratch' EXIT

fail() {
  echo "FAIL: $1" >&2
}

[[ -f "$script" ]] || { fail "scripts/nextcloud_it_setup.sh does not exist"; exit 1; }

fakebin="$scratch/fakebin"
mkdir -p "$fakebin"

# Stub docker: `compose ... up` exits 0; the occ legs dispatch on the
# args after the `occ` marker.
cat > "$fakebin/docker" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
args=("$@")
occ_args=""
for i in "${!args[@]}"; do
  if [[ "${args[$i]}" == "occ" ]]; then
    occ_args=("${args[@]:$((i + 1))}")
    break
  fi
done
if [[ -z "${occ_args[*]:-}" ]]; then
  # compose up -d --wait: the instance comes up healthy.
  exit 0
fi
case "${occ_args[0]}" in
  app:list)
    if [[ -f "${DECK_STATE:?}" ]]; then
      printf 'Enabled:\n  - photos: 2.0.0\n  - deck: 1.19.3\n'
    else
      printf 'Enabled:\n  - photos: 2.0.0\n'
    fi
    ;;
  app:install)
    [[ "${occ_args[1]:-}" == "deck" ]] || exit 1
    printf 'deck installed\n'
    : > "${DECK_STATE:?}"
    ;;
  user:info)
    # occ user:info exits 0 even for a missing account; the body must not
    # carry the bare uid (create_it_user greps for it).
    printf '  - user_id: someone-else\n'
    ;;
  user:add)
    exit 0
    ;;
  list)
    printf 'Available commands:\n'
    printf '  user:add-app-password     Write remote server passwords\n'
    printf '  user:info                 Show user info\n'
    printf '  user:add                  Add a user\n'
    printf '  app:list                  List apps\n'
    printf '  app:install               Install an app\n'
    ;;
  user:add-app-password)
    cat >/dev/null # the account password arrives on stdin
    printf 'app password:\nStubAppPasswordToken0123456789abcdefghij\n'
    ;;
  *)
    exit 1
    ;;
esac
EOF
chmod +x "$fakebin/docker"

# Loopback status.php stand-in serving the injected version pair; binds
# port 0 and records the chosen port so the fixture never races a fixed
# one. The server must not log into the fixture's own output.
port_file="$scratch/port"
python3 - "$port_file" <<'PY' &
import http.server, json, sys

port_path = sys.argv[1]
payload = json.dumps({
    "installed": True,
    "versionstring": "35.0.1",
    "version": "35.0.1.1",
}).encode()

class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(payload)

    def log_message(self, *args):
        pass

server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
with open(port_path, "w") as fh:
    fh.write(str(server.server_address[1]))
server.serve_forever()
PY
http_pid=$!

# Poll the stand-in alive with a deadline before the setup script runs.
deadline=$((SECONDS + 15))
until [[ -s "$port_file" ]]; do
  (( SECONDS < deadline )) || { fail "status.php stand-in never reported a port"; exit 1; }
  sleep 0.1
done
port="$(cat "$port_file")"
deadline=$((SECONDS + 10))
until python3 -c "import urllib.request; urllib.request.urlopen('http://127.0.0.1:$port/status.php', timeout=2).read()" 2>/dev/null; do
  (( SECONDS < deadline )) || { fail "status.php stand-in never answered"; exit 1; }
  sleep 0.1
done

# One `up` run feeds all three rows (one behaviour, one run). The env
# seams: the stand-in's port, a fixture export prefix, a throwaway user
# password, DECK_VERSION empty (the stable-leg shape).
out="$scratch/out.txt"
err="$scratch/err.txt"
rc=0
(
  export PATH="$fakebin:$PATH"
  export TASKBOARD_IT_PORT="$port"
  export EXPORT_PREFIX="TASKBOARD_IT_TEST"
  export TASKBOARD_IT_USER_PASSWORD="taskboard-it-fixture-throwaway"
  export DECK_VERSION=""
  export DECK_STATE="$scratch/deck.state"
  bash "$script" up
) >"$out" 2>"$err" || rc=$?

fails=0

# Row 1 — the version report is the machine interface: asserted exactly.
if grep -qF 'it-setup: resolved Nextcloud 35.0.1 (version 35.0.1.1)' "$err" \
  && grep -qF 'it-setup: resolved Deck 1.19.3' "$err"; then
  echo "ok 1 - stderr carries the resolved Nextcloud and Deck version lines"
else
  fail "1: stderr lacks 'it-setup: resolved Nextcloud 35.0.1 (version 35.0.1.1)' and/or 'it-setup: resolved Deck 1.19.3'"
  fails=$((fails + 1))
fi

# Row 2 — the eval contract: exactly three export lines, eval-able to
# the seam values, and no version text on the eval'd stream.
if [[ "$(wc -l < "$out")" -eq 3 ]] \
  && [[ "$(grep -cE '^export TASKBOARD_IT_TEST_(URL|USER|TOKEN)=' "$out")" -eq 3 ]] \
  && ! grep -qF '35.0.1' "$out" \
  && ! grep -qF '1.19.3' "$out"; then
  if (
    eval "$(cat "$out")"
    [[ "$TASKBOARD_IT_TEST_URL" == "http://127.0.0.1:$port" ]] \
      && [[ "$TASKBOARD_IT_TEST_USER" == "taskboard-it" ]] \
      && [[ "$TASKBOARD_IT_TEST_TOKEN" =~ ^[A-Za-z0-9]{20,}$ ]]
  ); then
    echo "ok 2 - stdout is exactly the eval-able three-line export block"
  else
    fail "2: eval'ing the export block does not reproduce the seam values"
    fails=$((fails + 1))
  fi
else
  fail "2: stdout is not exactly the three TASKBOARD_IT_TEST_ export lines (or carries version text)"
  fails=$((fails + 1))
fi

# Row 3 — the whole up run exits 0.
if [[ "$rc" -eq 0 ]]; then
  echo "ok 3 - the up run exits 0"
else
  fail "3: the up run exited $rc"
  fails=$((fails + 1))
fi

if (( fails > 0 )); then
  echo "nextcloud-it-setup fixture: $fails/3 failed" >&2
  exit 1
fi
echo "nextcloud-it-setup fixture: 3/3 ok"
