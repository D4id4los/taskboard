"""The no-network audit fixture's non-vacuity proof (D10, #2465).

The session fixture ``no_network_audit`` (conftest) asserts at teardown
that no network-implying audit event was recorded. That zero-assert
could pass vacuously if the hook were never installed — this test
proves installation and recording with a SYNTHETIC event delivered
through ``sys.audit`` (every installed hook receives it; nothing
touches the network), then clears the deliberate record so the
teardown's zero-assert keeps covering real network reach only.
"""

import sys

from conftest import NetworkAuditRecorder

_PROBE_TEST_NAME = "test_no_network_audit_hook_is_installed_and_records"


def test_no_network_audit_hook_is_installed_and_records(
    no_network_audit: NetworkAuditRecorder,
) -> None:
    before = len(no_network_audit.events)
    sys.audit("socket.connect", ("127.0.0.1", 1))
    assert len(no_network_audit.events) == before + 1
    event, test_id = no_network_audit.events[-1]
    assert event == "socket.connect"
    assert test_id is not None
    # The stamp names the offender: the current test's id (pytest's
    # PYTEST_CURRENT_TEST spelling, with its phase suffix).
    assert _PROBE_TEST_NAME in test_id
    no_network_audit.events.clear()
