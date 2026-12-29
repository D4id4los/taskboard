"""Tri-mode output: the schema/v envelope, colour gating, ascii mode, redaction."""

import json

from hypothesis import given
from hypothesis import strategies as st

from harness.errors import Tooling, exit_code_for
from harness.output import (
    REDACTIONS,
    colour_enabled,
    envelope,
    error_document,
    redact,
    render_json,
    render_table,
)


def test_json_document_carries_schema_and_v() -> None:
    for schema in ("harness/version", "harness/log/show", "harness/log/tail"):
        document = envelope(schema)
        assert document["schema"] == schema
        assert document["v"] == 1


def test_json_render_merges_the_payload_under_the_envelope() -> None:
    parsed = json.loads(render_json("harness/version", {"version": "0.1.0"}))
    assert parsed["schema"] == "harness/version"
    assert parsed["v"] == 1
    assert parsed["version"] == "0.1.0"


def test_error_document_is_json_on_stdout_with_mapped_exit() -> None:
    # The machine contract for every failure: a JSON document carrying
    # the envelope and a typed error kind, with the exit code coming
    # from the same contract — never a traceback.
    document = error_document("harness/log/show", Tooling("store unwritable"))
    parsed = json.loads(json.dumps(document))
    assert parsed["schema"] == "harness/log/show"
    assert parsed["v"] == 1
    assert parsed["error"]["kind"] == "Tooling"
    assert exit_code_for(Tooling("store unwritable")) == 5


def test_colour_enabled_only_when_injected_isatty_true_and_no_color_unset() -> None:
    assert colour_enabled(True, {}) is True
    assert colour_enabled(False, {}) is False


def test_no_color_env_disables_colour() -> None:
    assert colour_enabled(True, {"NO_COLOR": "1"}) is False


def test_ascii_mode_emits_only_ascii() -> None:
    table = render_table(
        ["field", "value"],
        [["kind", "note"], ["run", "abc"]],
        ascii_mode=True,
        colour=False,
    )
    assert table.isascii()


def test_redaction_of_every_secret_pattern() -> None:
    assert len(REDACTIONS) == 4
    samples = [
        "ghp_" + "a" * 30,
        "github_pat_" + "b" * 30,
        "sk-" + "c" * 30,
        "Bearer " + "d" * 40,
    ]
    masked = ["ghp_***", "github_pat_***", "sk-***", "Bearer ***"]
    for sample, expected in zip(samples, masked, strict=True):
        assert redact(f"secret={sample};") == f"secret={expected};"


# One secret per occurrence: a token that itself embeds another secret
# prefix is a nested secret, out of scope for the single-pass table
# (D7) — the filter keeps the property on the table's actual contract.
_SECRET_PREFIXES = ("ghp_", "github_pat_", "sk-", "Bearer ")

_GH_ALPHABET = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_"
_BEARER_ALPHABET = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._~+/=-"


def _token_strategy(alphabet: str) -> st.SearchStrategy[str]:
    return st.text(alphabet=alphabet, min_size=20, max_size=60).filter(
        lambda token: all(prefix not in token for prefix in _SECRET_PREFIXES)
    )


@st.composite
def _secrets(draw: st.DrawFn) -> list[str]:
    gh_token = draw(_token_strategy(_GH_ALPHABET))
    sk_token = draw(_token_strategy(_GH_ALPHABET + "-"))
    bearer_token = draw(_token_strategy(_BEARER_ALPHABET))
    return [
        f"ghp_{gh_token}",
        f"github_pat_{gh_token}",
        f"sk-{sk_token}",
        f"Bearer {bearer_token}",
    ]


@given(secrets=_secrets())
def test_redactor_masks_any_generated_secret(secrets: list[str]) -> None:
    for secret in secrets:
        redacted = redact(f"secret={secret};")
        assert secret[len(secret) // 2 :] not in redacted
