"""The repo-pinned GitHub layer (design §7).

Every module here rides the :class:`harness.runner.SubprocessRunner`
seam with ``gh`` argv lists; write verbs take no repository parameter —
the pinned slug is spliced by construction (design §16). Errors are
typed variants, never strings; ``gh``'s stderr is never parsed.

``WRITE_ARGV_BUILDERS`` is the registry the property test (T-1.12) and
the signature test (T-1.13) drive: every write verb's argv builder,
mapped from the verb name. The guarded write functions join the
registry as their chunks land them (D2.1/D2.8).
"""

from collections.abc import Callable

from harness.gh.issues import (
    issue_comment_argv,
    issue_create_argv,
    issue_milestone_clear_argv,
    issue_milestone_set_argv,
    issue_patch_argv,
    label_set_argv,
)
from harness.gh.milestones import milestone_create_argv, milestone_patch_argv
from harness.pr.merge import merge_argv

#: Verb name → the pure argv builder that verb's write rides.
WRITE_ARGV_BUILDERS: dict[str, Callable[..., list[str]]] = {
    "issue_create": issue_create_argv,
    "issue_comment": issue_comment_argv,
    "issue_close": issue_patch_argv,
    "issue_reopen": issue_patch_argv,
    "issue_edit": issue_patch_argv,
    "issue_link": issue_comment_argv,
    "label_add": label_set_argv,
    "label_remove": label_set_argv,
    "label_set": label_set_argv,
    "issue_milestone_set": issue_milestone_set_argv,
    "issue_milestone_set(none)": issue_milestone_clear_argv,
    "milestone_create": milestone_create_argv,
    "milestone_edit": milestone_patch_argv,
    "milestone_close": milestone_patch_argv,
    # D13: the merge argv builder — the package's only merge — joins
    # the registry so the pinned-repository and no-repo-parameter
    # property tests cover it with the rest.
    "pr_merge": merge_argv,
}
