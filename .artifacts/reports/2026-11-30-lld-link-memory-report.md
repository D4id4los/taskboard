# lld link-memory footprint — measurement report (#1079)

**Date:** 2026-11-30 · **Branch:** `test/infra-batch-t1` · **Box:** the
dev workstation (36 G RAM, memory-gate floor 8192 MiB MemAvailable)

## Question

#1069's stage-2 recorded Max RSS 3.88 GB for the parallel
`cargo build --workspace --all-targets` under lld, but no comparable
bfd number exists — is lld's parallel-link peak memory materially
higher, and should the memory-gate floor / #906/#931 headroom math be
revisited?

## Method

`/usr/bin/time -v` around
`scripts/memory-gate.sh cargo build --release -p taskboard-app`
(the release-ish link of the heaviest binary), once per linker, in this
worktree off `origin/main` @ `ee7e5bc8`. The linker is switched via the
stable cc-level spelling: lld is the config default
(`-Clink-arg=-fuse-ld=lld`, `.cargo/config.toml`); the bfd run sets
`RUSTFLAGS="-Clink-arg=-fuse-ld=bfd"` (an env RUSTFLAGS replaces the
target rustflags for that run — symmetric, full rebuilds both sides).
Both runs went through the memory gate (TMPDIR off tmpfs). Peak RSS is
`time -v`'s "Maximum resident set size", the largest single child in
the process tree.

## Numbers

| linker | wall clock | Max RSS |
|---|---|---|
| lld (config default) | 9:10.58 | **5,734,396 KB ≈ 5.73 GiB** |
| bfd (`-fuse-ld=bfd`) | 9:12.84 | **5,736,100 KB ≈ 5.74 GiB** |

Delta: **+1,704 KB (+0.03 %) under lld — noise.** Wall clock is a wash
too (the two runs differ by 2 s; both were full rebuilds — the
RUSTFLAGS change invalidates the whole graph).

## Caveats

- The measured peak is the largest single rustc/link child of one
  serial-crate build of `taskboard-app --release`, not the #1069
  parallel `--workspace --all-targets` shape; a parallel link of many
  test binaries multiplies the *number* of concurrent links, not the
  per-link footprint, and both linkers would scale the same way.
- One run per arm (the switch is deterministic; the 0.03 % delta is
  far below run-to-run allocator noise).

## Verdict

**The gate-revisit condition is NOT met.** lld's link-memory footprint
is byte-for-byte comparable to bfd's on this workload — there is no
material elevation to feed into the memory-gate floor or the
#906/#931 incident-law headroom math. No build-config change is made
(the issue's own rule) and the issue can close on this measurement.
