#!/usr/bin/env python3
"""Content-matched line carry for scripts/mutation-accepted.txt (#2055).

After a code range moves the lines a pin points at, the accept list's
line numbers must be carried — the lane's checker
(scripts/mutation-accepted-check.sh) matches the full
``path:line:col: name`` row, so an uncarried shifted pin reads as a
loud NEW-SURVIVOR. This tool renumbers ONLY rows it can prove: the
pinned source line at the old revision is found BYTE-IDENTICAL at the
mapped coordinate at the new revision (a -U0 hunk walk provides the
candidate offset, the content match proves it). Anything it cannot
prove is REFUSED with a nonzero exit — a real content change needs a
mutation-lane ruling, never a silent renumber.

Who runs it, when (docs/testing_strategy.org §13, #2055): after a
stage-3 review opens the PR and BEFORE it lands, the DISPATCHER
carries rows whose files the chunk touched — never a stage agent
(stage agents never edit scripts/mutation-accepted.txt either; rule
home: AGENTS.md §10). Report mode (no --apply) is the pre-flight
check; verify each carried file with
``scripts/mutants-gate.sh --file <path> --list`` (a listing, not a
run — the tool never runs cargo itself, it only prints the hints).

Revisions are EXPLICIT HEX SHAs — anything symbolic (HEAD, main,
origin/main, branch names) is rejected with exit 64: a symbolic HEAD
once resolved in the wrong checkout produced a bogus rewrite (the
#2055 lesson). A hex-syntax string that resolves (e.g. a branch
literally named ``deadbee``) is accepted — the hex syntax is the
contract; both resolved full SHAs are printed on every run.

Refusal contract (each leaves the accept list byte-identical):
  missing-in-old / file-gone     the pinned file is absent at a rev
  past-eof / empty-content       the pin's old coordinate is corrupt
  changed-in-range               the pinned line itself changed —
                                 needs a mutation-lane ruling
  content-mismatch               the mapped coordinate does not hold
                                 the pinned content (defensive
                                 post-condition: when hunk arithmetic
                                 and both revs are consistent the
                                 coordinate always holds the content,
                                 so this branch has NO constructible
                                 fixture case — it exists as the
                                 tripwire for future tool bugs; the
                                 constructible refusals are pinned by
                                 tests/scripts/mutation-accepted-carry-test.sh
                                 cases 3, 4, 6, 7)

Exit codes:
  0   report found no REFUSED pin / apply wrote the carry
  1   at least one REFUSED pin (apply writes nothing), or the
      post-write self-check failed
  2   malformed input: duplicate rows, a missing/unreadable accept
      list, a dirty working-tree accept list in apply mode (a carry
      never mixes with uncommitted edits), or a git plumbing error
      (the command is named on stderr)
  64  usage: symbolic/unresolvable revision or bad flags

Byte preservation: apply rebuilds the file from its exact bytes,
substituting only the line-number span of each shifted row and
appending ``; <note>`` inside the row's trailing comment (or a fresh
``# <note>`` when the row has none — the checker strips comments at a
whitespace-``#``, so the mutant-name portion stays byte-identical and
the lane's match is unchanged). A dated note is the caller's duty; the
§13 rule says the dispatcher passes one (e.g. ``2026-12-21 carry to
<sha>``). Pass --repo to point at a fixture repo (the tests do); it
defaults to the checkout containing this script.

Usage:
  scripts/mutation-accepted-carry.py <old-rev> <new-rev>
      [--repo <path>] [--apply <note>]
"""

import re
import subprocess
import sys
from pathlib import Path

EXIT_OK = 0
EXIT_REFUSED = 1
EXIT_MALFORMED = 2
EXIT_USAGE = 64

ROW_RE = re.compile(r"^\s*(crates/[^\s:]+):(\d+):(\d+):\s*(.+?)\s*$")
HEX_RE = re.compile(r"^[0-9a-fA-F]{7,64}$")
HUNK_RE = re.compile(rb"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@")
COMMENT_START_RE = re.compile(r"\s#")  # the lane checker's comment start
ACCEPT_REL = ("scripts", "mutation-accepted.txt")

USAGE = """usage: scripts/mutation-accepted-carry.py <old-rev> <new-rev>
           [--repo <path>] [--apply <note>]"""


class UsageError(Exception):
    """Bad invocation — exit 64."""


class MalformedError(Exception):
    """Broken input state — exit 2."""


class GitError(Exception):
    """A git plumbing command failed mid-run — exit 2, command named."""

    def __init__(self, cmd):
        super().__init__(cmd)
        self.cmd = cmd


def run_git(repo, args, check=True):
    """Run `git -C <repo> <args...>`; returns the CompletedProcess.
    A checked nonzero rc raises GitError (typed exit 2)."""
    proc = subprocess.run(
        ["git", "-C", str(repo), *args],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    if check and proc.returncode != 0:
        raise GitError(f"git -C {repo} {' '.join(args)}")
    return proc


def resolve_rev(repo, arg):
    """Hex-syntax + resolvable-or-usage-error (exit 64)."""
    if not HEX_RE.match(arg):
        raise UsageError(
            f"{arg!r} is not a hex commit SHA — symbolic revisions are "
            "rejected (a symbolic HEAD once resolved in the wrong "
            "checkout produced a bogus rewrite)"
        )
    proc = run_git(
        repo, ["rev-parse", "--verify", f"{arg}^{{commit}}"], check=False
    )
    if proc.returncode != 0:
        raise UsageError(f"revision does not resolve to a commit: {arg}")
    return proc.stdout.decode().strip()


def strip_eol(line):
    """(body, terminator) for a keepends line: terminator is b'\\n',
    b'\\r\\n', b'\\r' (an unterminated last line), or b''."""
    if line.endswith(b"\n"):
        if line.endswith(b"\r\n"):
            return line[:-2], b"\r\n"
        return line[:-1], b"\n"
    if line.endswith(b"\r"):
        return line[:-1], b"\r"
    return line, b""


def split_keepends(data):
    """Split on LF, keeping each line's terminator."""
    out = []
    start = 0
    while True:
        idx = data.find(b"\n", start)
        if idx == -1:
            if start < len(data):
                out.append(data[start:])
            break
        out.append(data[start : idx + 1])
        start = idx + 1
    return out


def split_bodies(blob):
    """Line bodies (no terminators) of a blob."""
    return [strip_eol(line)[0] for line in split_keepends(blob)]


def split_comment(desc):
    """(mutant name, had_comment) — the comment starts at the first
    whitespace-``#`` (the lane checker's rule)."""
    cstart = COMMENT_START_RE.search(desc)
    if cstart is not None:
        return desc[: cstart.start()].rstrip(), True
    return desc, False


def parse_rows(text):
    """Parse accept-list bytes -> row dicts (path, line, col, name,
    has_comment, index). MalformedError on any non-blank, non-comment
    line that is not a row, any row without a mutant name, and any
    duplicate row. A duplicate is TWO ROWS IDENTICAL INCLUDING THE
    LINE NUMBER (the same shape the lane checker's `uniq -d` fires
    on) — rows sharing path/col/name at DIFFERENT lines are
    legitimate: the live list records e.g. presentation.rs :793:14:
    and :799:14: as two distinct `replace < with <= in hsl_to_hex`
    instances with different per-coordinate reasons."""
    rows = []
    seen = {}
    for lineno, line in enumerate(split_keepends(text), start=1):
        body, _ = strip_eol(line)
        s = body.decode("latin-1")
        stripped = s.lstrip()
        if stripped == "" or stripped.startswith("#"):
            continue  # blank or comment line (the checker skips these too)
        m = ROW_RE.match(s)
        if m is None:
            raise MalformedError(f"line {lineno}: not a row, comment, or blank: {s!r}")
        name, has_comment = split_comment(m.group(4))
        if name == "":
            raise MalformedError(f"line {lineno}: row without a mutant name: {s!r}")
        row = {
            "path": m.group(1),
            "line": int(m.group(2)),
            "col": int(m.group(3)),
            "name": name,
            "has_comment": has_comment,
            "index": lineno,
        }
        key = (row["path"], row["line"], row["col"], row["name"])
        if key in seen:
            raise MalformedError(
                f"line {lineno}: duplicate row (first at line {seen[key]}): {s!r}"
            )
        seen[key] = lineno
        rows.append(row)
    return rows


def list_keys_at(repo, rev):
    """(path, line, col, name) rows recorded by the accept list at
    <rev> (leniently: unparsable lines are skipped — this set only
    feeds the already-carried OK classification)."""
    blob = read_blob(repo, rev, "/".join(ACCEPT_REL))
    if blob is None:
        return set()
    keys = set()
    for line in split_keepends(blob):
        body, _ = strip_eol(line)
        s = body.decode("latin-1")
        stripped = s.lstrip()
        if stripped == "" or stripped.startswith("#"):
            continue
        m = ROW_RE.match(s)
        if m is None:
            continue
        name, _ = split_comment(m.group(4))
        keys.add((m.group(1), int(m.group(2)), int(m.group(3)), name))
    return keys


def read_blob(repo, rev, path):
    """Blob bytes of <path> at <rev>, or None when absent there."""
    proc = run_git(repo, ["show", f"{rev}:{path}"], check=False)
    if proc.returncode != 0:
        return None
    return proc.stdout


def changed_files(repo, old, new):
    # --no-renames: a detected rename lists only the NEW path, which
    # would silently drop every pin on the renamed-away path from the
    # affected set (a false clean); with detection off the rename is a
    # delete+add pair and the old path reaches the file-gone refusal.
    out = run_git(repo, ["diff", "--name-only", "--no-renames", old, new])
    return {line for line in out.stdout.decode("utf-8").splitlines() if line}


def hunks_for(repo, old, new, path):
    """(old_start, old_count, new_count) tuples of the -U0 diff."""
    out = run_git(repo, ["diff", "--unified=0", old, new, "--", path])
    hunks = []
    for line in out.stdout.splitlines():
        m = HUNK_RE.match(line)
        if m is None:
            continue
        oc = int(m.group(2)) if m.group(2) is not None else 1
        nc = int(m.group(4)) if m.group(4) is not None else 1
        hunks.append((int(m.group(1)), oc, nc))
    return hunks


def classify_row(repo, old, new, row, new_keys):
    """-> (decision, cand, reason); decision in OK / SHIFT / REFUSED."""
    blob = read_blob(repo, old, row["path"])
    if blob is None:
        return ("REFUSED", None, "missing-in-old")
    old_bodies = split_bodies(blob)
    if row["line"] > len(old_bodies):
        return ("REFUSED", None, "past-eof")
    base = old_bodies[row["line"] - 1]
    if base.strip() == b"":
        return ("REFUSED", None, "empty-content")
    new_blob = read_blob(repo, new, row["path"])
    if new_blob is None:
        return ("REFUSED", None, "file-gone")
    offset = 0
    for old_start, old_count, new_count in hunks_for(repo, old, new, row["path"]):
        if old_count > 0 and old_start <= row["line"] <= old_start + old_count - 1:
            return ("REFUSED", None, "changed-in-range")
        if old_count == 0 and old_start < row["line"]:
            offset += new_count  # insertion strictly above the pin
        elif old_count > 0 and old_start + old_count - 1 < row["line"]:
            offset += new_count - old_count
    cand = row["line"] + offset
    new_bodies = split_bodies(new_blob)
    if cand < 1 or cand > len(new_bodies) or new_bodies[cand - 1] != base:
        return ("REFUSED", None, "content-mismatch")
    if offset == 0:
        return ("OK", cand, "")
    if (row["path"], cand, row["col"], row["name"]) in new_keys:
        return ("OK", cand, "already carried")
    return ("SHIFT", cand, "")


def rewrite_row(line, row, cand, note):
    """One rewritten keepends line: the line-number span substituted,
    the note appended inside the trailing comment; every other byte
    preserved (CRLF and missing-final-newline included)."""
    body, eol = strip_eol(line)
    s = body.decode("latin-1")
    m = ROW_RE.match(s)
    ls, le = m.span(2)
    out = s[:ls] + str(cand) + s[le:]
    if row["has_comment"]:
        out += "; " + note
    else:
        out += " # " + note
    return out.encode("latin-1") + eol


def parse_args(argv):
    positional = []
    repo = None
    apply_note = None
    i = 0
    while i < len(argv):
        arg = argv[i]
        if arg == "--repo":
            i += 1
            if i >= len(argv):
                raise UsageError("--repo needs a path")
            repo = argv[i]
        elif arg.startswith("--repo="):
            repo = arg.split("=", 1)[1]
        elif arg == "--apply":
            i += 1
            if i >= len(argv):
                raise UsageError("--apply needs a note")
            apply_note = argv[i]
        elif arg.startswith("--apply="):
            apply_note = arg.split("=", 1)[1]
        elif arg.startswith("--"):
            raise UsageError(f"unknown option: {arg}")
        else:
            positional.append(arg)
        i += 1
    if len(positional) != 2:
        raise UsageError("expected exactly <old-rev> <new-rev>")
    return positional[0], positional[1], repo, apply_note


def run(old_arg, new_arg, repo_arg, apply_note):
    repo = Path(repo_arg) if repo_arg else Path(__file__).resolve().parents[1]
    list_path = repo.joinpath(*ACCEPT_REL)
    old = resolve_rev(repo, old_arg)
    new = resolve_rev(repo, new_arg)
    print(f"carry: old={old}")
    print(f"carry: new={new}")

    if apply_note is not None:
        status = run_git(repo, ["status", "--porcelain", "--", str(list_path)])
        if status.stdout.strip():
            raise MalformedError(
                "working-tree accept list is dirty — a carry never mixes "
                "with uncommitted edits"
            )

    try:
        text = list_path.read_bytes()
    except OSError as exc:
        raise MalformedError(f"accept list unreadable: {list_path} ({exc})")
    rows = parse_rows(text)

    affected = [r for r in rows if r["path"] in changed_files(repo, old, new)]
    new_keys = list_keys_at(repo, new)
    results = [classify_row(repo, old, new, r, new_keys) for r in affected]

    refused = shifted = ok = 0
    for row, (decision, cand, note) in zip(affected, results):
        where = f"{row['path']}:{row['line']}:{row['col']}: {row['name']}"
        if decision == "REFUSED":
            refused += 1
            print(f"REFUSED {where} ({note})")
        elif decision == "SHIFT":
            shifted += 1
            print(f"SHIFT   {where} -> {cand}")
        elif note:
            ok += 1
            print(f"OK      {where} ({note})")
        else:
            ok += 1
            print(f"OK      {where}")
    files = sorted({r["path"] for r in affected})
    print(
        f"carry: {len(affected)} pin(s) in {len(files)} file(s) affected: "
        f"{ok} OK, {shifted} SHIFT, {refused} REFUSED"
    )
    for path in files:
        print(f"verify with: scripts/mutants-gate.sh --file {path} --list")

    if apply_note is None:
        return EXIT_REFUSED if refused else EXIT_OK
    if refused:
        print(
            "carry: refused pin(s) present — nothing written "
            "(a real content change needs a mutation-lane ruling)",
            file=sys.stderr,
        )
        return EXIT_REFUSED

    # Apply: rewrite exactly the SHIFT rows' line numbers, append the
    # note inside each rewritten row's comment, write once, then
    # self-check the written bytes against the planned carry.
    by_index = {}
    for row, (decision, cand, _note) in zip(affected, results):
        if decision == "SHIFT":
            by_index[row["index"]] = (row, cand)
    lines = split_keepends(text)
    out_lines = []
    for lineno, line in enumerate(lines, start=1):
        if lineno in by_index:
            row, cand = by_index[lineno]
            out_lines.append(rewrite_row(line, row, cand, apply_note))
        else:
            out_lines.append(line)
    expected = b"".join(out_lines)
    list_path.write_bytes(expected)
    written = list_path.read_bytes()
    if written != expected:
        print(
            "carry: self-check failed — the written bytes are not the "
            "planned carry",
            file=sys.stderr,
        )
        return EXIT_REFUSED
    written_lines = split_keepends(written)
    if len(written_lines) != len(lines):
        print("carry: self-check failed — line count changed", file=sys.stderr)
        return EXIT_REFUSED
    for lineno, (before, after) in enumerate(zip(lines, written_lines), start=1):
        if before == after:
            if lineno in by_index:
                print(
                    "carry: self-check failed — a shifted row was not rewritten",
                    file=sys.stderr,
                )
                return EXIT_REFUSED
            continue
        if lineno not in by_index:
            print(
                "carry: self-check failed — an untouched line changed",
                file=sys.stderr,
            )
            return EXIT_REFUSED
        row, cand = by_index[lineno]
        body, _ = strip_eol(after)
        m = ROW_RE.match(body.decode("latin-1"))
        if (
            m is None
            or m.group(1) != row["path"]
            or int(m.group(2)) != cand
            or int(m.group(3)) != row["col"]
        ):
            print(
                "carry: self-check failed — a rewritten row lost its identity",
                file=sys.stderr,
            )
            return EXIT_REFUSED
    print(f"carry: wrote {len(by_index)} rewritten row(s); note: {apply_note}")
    return EXIT_OK


def main(argv):
    if "-h" in argv or "--help" in argv:
        print(__doc__)
        return EXIT_OK
    try:
        old_arg, new_arg, repo_arg, apply_note = parse_args(argv)
    except UsageError as exc:
        print(f"scripts/mutation-accepted-carry.py: {exc}", file=sys.stderr)
        print(USAGE, file=sys.stderr)
        return EXIT_USAGE
    try:
        return run(old_arg, new_arg, repo_arg, apply_note)
    except UsageError as exc:
        print(f"carry: {exc}", file=sys.stderr)
        print(USAGE, file=sys.stderr)
        return EXIT_USAGE
    except MalformedError as exc:
        print(f"carry: malformed input: {exc}", file=sys.stderr)
        return EXIT_MALFORMED
    except GitError as exc:
        print(f"carry: git command failed: {exc.cmd}", file=sys.stderr)
        return EXIT_MALFORMED


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
