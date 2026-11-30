# UI Tooling & Platform Gating Chunk Plan (2026-11-30)

Chunk: `chore/ui-tooling-and-platform-gating` — one PR, one commit per
issue. Issues: #1664 (foreign-target gating), #1640 (slint-viewer
wrapper), #1641 (view-level demo probes), #1642 (gallery example).
Run by the three-stage protocol with all stages in one session
(single-agent dispatch per the operator's stage brief); UX journey
plans not required (nothing user-visible ships — developer tooling and
compile gating only).

## 1. #1664 — gate the Unix-only APIs in `taskboard-app`

Facts (issue + #1593 smoke job comments): `cargo check -p
taskboard-app --target x86_64-pc-windows-gnu` fails on ungated
`nix::` surface (masked_read core, signals SavedTty restore — already
partially gated, status_remediation pid/term legs, repl tty guard —
already gated) and the `notify_rust` server APIs (notifications
`NotifyRustBackend`/`ToastHandle`, bootstrap `DesktopServerProbe`).
Several seams already carry `#[cfg(unix)]` arms (signals.rs,
TtyStateGuard, ipc harden, file-mode helpers); the remaining ungated
surface is what this chunk gates.

Changes:

1. `crates/taskboard-app/Cargo.toml`: move `nix` and `notify-rust`
   into `[target.'cfg(unix)'.dependencies]` (both are unix-only
   surfaces; the non-unix arms are typed stubs in the crate).
2. `masked_read.rs`: `#[cfg(unix)]` the core (poll/termios/raise),
   the `UnixStream` wake types, and the tty read; non-unix arms:
   inert wake plumbing (documented) and a typed
   `io::ErrorKind::Unsupported` refusal from `read_secret_tty` — no
   silent success. Test module gated `#[cfg(all(test, unix))]`.
3. `notifications.rs`: `PlatformToast` type alias (unix =
   `notify_rust::NotificationHandle`, else `Infallible`, never
   constructed); `NotifyRustBackend` gated unix; new
   `UnsupportedBackend` (not-unix): log-once warn + the port's typed
   `NotifyError`; `platform_backend()` chooser replaces both direct
   constructions.
4. `bootstrap.rs`: `DesktopServerProbe::server_info` cfg-split —
   unix body unchanged (byte-identical effect on Linux), non-unix
   returns a typed `Err` so the boot diagnosis says toasts are
   unavailable.
5. `status_remediation.rs`: `pid_alive_real` / `signal_term_real`
   cfg-split; non-unix: log-once stance + conservative-dead /
   `io::ErrorKind::Unsupported`.
6. CI (`.github/workflows/ci.yml` `foreign-target-smoke`): add the
   `x86_64-pc-windows-gnu` leg (mingw-w64 cross toolchain — measured
   working in #1663's runs; ring compiles its C with the mingw
   cross-gcc). msvc and both darwin triples stay out: ring compiles
   C with the *target* C compiler even under `cargo check`, and no
   MSVC/osxcross is installable on ubuntu from apt (the measured
   ruling already recorded in the job comment). Update the stale
   comment that says taskboard-app does not compile.

Verification: `scripts/memory-gate.sh cargo check -p taskboard-app
--target x86_64-pc-windows-gnu` locally (rustup target added to the
pinned toolchain). Linux behaviour byte-identical in effect: every
unix arm keeps its exact body; only attributes and non-unix stubs
are added. `#![forbid(unsafe_code)]` untouched; no new deps.

## 2. #1640 — slint-viewer wrapper

`scripts/ui-preview.sh` (the accepted design's name, §12 item 2):
version-pinned (`SLINT_VIEWER_VERSION=1.18.1`, matching the
workspace's slint pin — moves with every slint bump), subcommands
`check [file]` / `shot <file> <WxH> <out.png>` / `live [file]`,
default file the crate's real `ui/app-window.slint`. Missing viewer ⇒
explicit install guidance (prebuilt release asset or `cargo install
slint-viewer --version <pin> --locked` behind the memory gate), never
a silent fallback. Version mismatch with the pin ⇒ loud warning.
Docs note added to `docs/ui_testing_instrumentation.org` (where the
instrumentation tiers live): the Tier-0 loop + the font caveat from
report §3.3 (viewer registers no fonts; JetBrains Mono falls back to
Noto Sans; Inter resolves via fontconfig; install the bundled TTFs
from `crates/taskboard-ui-slint/assets/fonts/` into
`~/.local/share/fonts` + `fc-cache` to close it). Gate-free (not in
the §10 suite); no workspace dependency changes; viewer PNGs are
session artifacts, never committed.

## 3. #1641 — view-level demo probes

Per-view probes under `crates/taskboard-ui-slint/tests/`:
`today_demo_probe.slint`, `board_demo_probe.slint`,
`stack_demo_probe.slint`, `settings_demo_probe.slint` — one Window,
one real view, `.slint`-resident inline fake models in the
established probe style (mirroring the window-max probes' structure
but with populated demo content). No production `.slint` or golden
changes; if a production file would need a seam, STOP. Registration
follows whatever mechanism the existing probes use (they are
built by the test harness; verify how probes are discovered — if
registration is a build-side list, add the probe rows there; that is
test-side, not production). Demo content is a presentation fixture:
never asserted against the adapter derive; the goldens stay the
contract (drift risk noted in the probes' header comments).

## 4. #1642 — gallery example

`crates/taskboard-ui-slint/examples/gallery.rs`: mounts the real
`AppWindow` through the public `mount()` with channel halves +
`ArcSwap<AppState>` fake seed state and a small inline fake engine
(never touches `tests/support/`, no config/db readers — in-memory
only). Boundary check: the UI crate's manifest already carries tokio
sync-only + domain + slint; the example needs nothing beyond that
(the "inline-fake seam decision" in the issue). `dev-only` doc on the
target; clippy-clean (examples ride `--all-targets`).

## 5. Gates & shipping

Targeted gates through `scripts/memory-gate.sh` (incl. the foreign
`cargo check`); fast suite `scripts/run-quality-gates.sh cargo
nextest run --workspace` (flock deferral per docs/agent_dispatch.org
§2 if contended). No full §10 coverage suite (dispatcher/CI lane).
One commit per issue + plan commit; rebase onto `origin/main` before
push; PR with per-issue summary and per-target smoke coverage.
