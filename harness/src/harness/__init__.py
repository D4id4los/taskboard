"""The taskboard pipeline harness.

Chunk 1 (foundation): the typed seams every verb is a pure function
over (:mod:`harness.clock`, :mod:`harness.runner`, :mod:`harness.errors`,
:mod:`harness.config`), tri-mode rendering under the ``schema``/``v``
envelope (:mod:`harness.output`), the JSONL log store
(:mod:`harness.logstore`), and the declarative CLI
(:mod:`harness.cli`) exposing ``version``, ``log show`` and ``log tail``.
"""

from importlib.metadata import PackageNotFoundError, version

try:
    __version__ = version("taskboard-harness")
except PackageNotFoundError:
    # Only reachable when the source tree is imported without a uv
    # install (a raw editor/tools import); under `uv run` the project is
    # always installed in the venv.
    __version__ = "0.0.0"

__all__ = ["__version__"]
