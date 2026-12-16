// SPDX-License-Identifier: AGPL-3.0-only
//! O-series: the `--json` output contract (plan §6). Structural
//! assertions only — parse with `serde_json::Value`, check kinds,
//! fields, and types; never message text (AGENTS §5).

#![allow(clippy::shadow_unrelated)]

use chrono::{TimeZone, Utc};
use serde_json::{Value, json};

use taskboard_app::bootstrap::BootstrapError;
use taskboard_app::commands::CommandError;
use taskboard_app::commands::output::{
    BoardsListEntry, ConnectReceipt, ErrorEnvelope, MutationReceipt, SelectReceipt, SyncStatusView,
    TaskList, TaskRow,
};
use taskboard_app::config::ConfigError;
use taskboard_app::secrets::CredentialError;
use taskboard_domain::{SyncCounters, SyncErrorKind};
use taskboard_state::ExecuteError;
use taskboard_sync_nextcloud::DeckError;

fn task_row(id: &str, title: &str, done: bool, order: i64, stack: &str) -> TaskRow {
    TaskRow {
        id: id.to_owned(),
        title: title.to_owned(),
        done,
        order,
        duedate: None,
        due_marker: None,
        stack_id: stack.to_owned(),
        stack_title: "col".to_owned(),
        labels: vec![],
        scheduled: None,
        effort: None,
        importance: None,
        urgency: None,
    }
}

/// O1: the task list payload nests stack groups with their tasks and a
/// sync footer; uuid fields are uuid-shaped, timestamps ISO-8601.
#[test]
fn o1_task_list_payload_is_structurally_correct() {
    let ts = Utc.timestamp_opt(1_700_000_000, 0).single().unwrap();
    let mut row = task_row(
        "0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e4f",
        "write the docs",
        false,
        3,
        "0193a1a2-0000-7000-8000-000000000001",
    );
    row.duedate = Some(ts);
    let list = TaskList {
        stacks: vec![taskboard_app::commands::output::StackGroup {
            id: "0193a1a2-0000-7000-8000-000000000001".to_owned(),
            title: "col".to_owned(),
            order: 0,
            tasks: vec![row],
        }],
        sync: SyncStatusView::new(&taskboard_domain::SyncStatus::default()),
    };

    let v: Value = serde_json::to_value(&list).unwrap();
    let stack = &v["stacks"][0];
    assert_eq!(stack["title"], "col");
    assert_eq!(stack["order"], 0);
    let task = &stack["tasks"][0];
    assert_eq!(task["title"], "write the docs");
    assert_eq!(task["done"], false);
    assert_eq!(task["order"], 3);
    // uuid-shaped ids
    uuid::Uuid::parse_str(task["id"].as_str().unwrap()).expect("task id is a uuid");
    uuid::Uuid::parse_str(task["stack_id"].as_str().unwrap()).expect("stack id is a uuid");
    // ISO-8601 due date (serde chrono default format)
    let due = task["duedate"].as_str().unwrap();
    let parsed = chrono::DateTime::parse_from_rfc3339(due).expect("ISO-8601 due date");
    assert_eq!(parsed.timestamp(), 1_700_000_000);
    // The marker field is always present (null when neither overdue nor
    // due soon) — `TaskRow` never skips fields.
    assert!(task["due_marker"].is_null());
    // The field-family projections: absent = null, present = typed.
    assert!(task["scheduled"].is_null());
    assert!(task["effort"].is_null());
    assert!(task["importance"].is_null());
    assert!(task["urgency"].is_null());

    let start = Utc.timestamp_opt(1_700_000_500, 0).single().unwrap();
    let mut row = task_row(
        "0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e50",
        "decorated",
        false,
        4,
        "0193a1a2-0000-7000-8000-000000000001",
    );
    row.scheduled = Some(start);
    row.effort = Some(5400);
    row.importance = Some("high".to_owned());
    row.urgency = Some("very-low".to_owned());
    let v: Value = serde_json::to_value(&TaskList {
        stacks: vec![taskboard_app::commands::output::StackGroup {
            id: "0193a1a2-0000-7000-8000-000000000001".to_owned(),
            title: "col".to_owned(),
            order: 0,
            tasks: vec![row],
        }],
        sync: SyncStatusView::new(&taskboard_domain::SyncStatus::default()),
    })
    .unwrap();
    let task = &v["stacks"][0]["tasks"][0];
    let parsed = chrono::DateTime::parse_from_rfc3339(task["scheduled"].as_str().unwrap())
        .expect("ISO-8601 scheduled");
    assert_eq!(parsed.timestamp(), 1_700_000_500);
    assert_eq!(task["effort"], 5400, "effort is whole seconds");
    assert_eq!(task["importance"], "high", "the canonical level name");
    assert_eq!(task["urgency"], "very-low", "the canonical level name");
}

/// The human list render carries the field segments in the canonical
/// text forms (the spellings are the contract); absent fields stay
/// silent.
#[test]
fn render_text_list_carries_the_field_segments() {
    use taskboard_app::commands::tasks::render_text_list;

    let start = Utc.timestamp_opt(1_700_000_500, 0).single().unwrap();
    let mut row = task_row(
        "0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e51",
        "decorated",
        false,
        0,
        "s",
    );
    row.duedate = Some(start);
    row.scheduled = Some(start);
    row.effort = Some(5400);
    row.importance = Some("very-high".to_owned());
    row.urgency = Some("low".to_owned());
    let bare = task_row(
        "0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e52",
        "bare",
        false,
        1,
        "s",
    );
    let list = TaskList {
        stacks: vec![taskboard_app::commands::output::StackGroup {
            id: "s".to_owned(),
            title: "col".to_owned(),
            order: 0,
            tasks: vec![row, bare],
        }],
        sync: SyncStatusView::new(&taskboard_domain::SyncStatus::default()),
    };
    let text = render_text_list(&list, false);
    let decorated = text
        .lines()
        .find(|l| l.contains("decorated"))
        .expect("row line");
    assert!(decorated.contains("1h30m"), "the canonical effort form");
    assert!(decorated.contains("very-high") && decorated.contains("low"));
    assert!(
        decorated.contains("(starts "),
        "mirrors the (due …) segment"
    );
    let bare_line = text
        .lines()
        .find(|l| l.contains("bare"))
        .expect("bare line");
    assert!(!bare_line.contains("1h30m") && !bare_line.contains("starts"));
}

/// US-2/S1 (AC-1): the stack headers carry each stack's live count in
/// canonical digit form — 2 and 0 (the honest empty stack renders 0).
/// Pure render-fn test: no engine, no clock (the rendered-text
/// exception — canonical data forms in a render fn).
#[test]
fn us2_s1_stack_headers_carry_the_live_count() {
    use taskboard_app::commands::tasks::render_text_list;

    let list = TaskList {
        stacks: vec![
            taskboard_app::commands::output::StackGroup {
                id: "a".to_owned(),
                title: "A".to_owned(),
                order: 0,
                tasks: vec![
                    task_row("0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e61", "one", false, 0, "a"),
                    task_row("0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e62", "two", false, 1, "a"),
                ],
            },
            taskboard_app::commands::output::StackGroup {
                id: "b".to_owned(),
                title: "B".to_owned(),
                order: 1,
                tasks: vec![],
            },
        ],
        sync: SyncStatusView::new(&taskboard_domain::SyncStatus::default()),
    };
    let text = render_text_list(&list, false);
    assert!(
        text.contains("== A (2) =="),
        "the live count rides the header in digit form: {text:?}"
    );
    assert!(
        text.contains("== B (0) =="),
        "the empty stack renders its count honestly: {text:?}"
    );
}

/// The `tasks show` human lane's decorated shape (chunk-1 D7): one
/// `field: value` line per present field, in `TaskShowView` field
/// order, canonical domain text forms only (the repeat receipt's
/// spellings, the effort and tracked-total phrase glue). Pure render-fn
/// test: no engine, no clock (the rendered-text exception — canonical
/// data forms in a render fn).
#[test]
fn render_text_show_carries_the_field_segments() {
    use taskboard_app::commands::output::{DueMarker, RecurRuleReceipt, TaskShowView};
    use taskboard_app::commands::tasks::render_text_show;

    let start = Utc.timestamp_opt(1_700_000_500, 0).single().unwrap();
    let decorated = TaskShowView {
        id: "0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e71".to_owned(),
        title: "decorated".to_owned(),
        done: false,
        order: 0,
        stack_id: "0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e72".to_owned(),
        stack_title: "col".to_owned(),
        labels: vec!["urgent".to_owned(), "ops".to_owned()],
        description: "# Note\nbody text".to_owned(),
        duedate: Some(start),
        due_marker: Some(DueMarker::Overdue),
        scheduled: Some(start),
        effort: Some(5400),
        importance: Some("very-high".to_owned()),
        urgency: Some("low".to_owned()),
        rule: Some(RecurRuleReceipt {
            series: "0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e73".to_owned(),
            anchor: start.date_naive(),
            pattern: "daily".to_owned(),
            bound: "count 5".to_owned(),
            next: Some(start.date_naive()),
            paused_until: None,
            pause_span: None,
        }),
        reminders_muted: true,
        tracked_total_seconds: 3_661,
    };
    let text = render_text_show(&decorated);

    // The field-order law: one line per present field, TaskShowView
    // order (a representative chain over every rendered family).
    let order_chain = [
        "task: ",
        "title: ",
        "state: ",
        "stack: ",
        "order: ",
        "labels: ",
        "description:",
        "due: ",
        "starts: ",
        "effort: ",
        "importance: ",
        "urgency: ",
        "repeats: ",
        "bound: ",
        "next: ",
        "reminders: ",
        "tracked: ",
    ];
    let positions: Vec<usize> = order_chain
        .iter()
        .map(|prefix| {
            text.lines()
                .position(|l| l.starts_with(prefix))
                .unwrap_or_else(|| panic!("a `{prefix}` line must render: {text:?}"))
        })
        .collect();
    let mut sorted = positions.clone();
    sorted.sort_unstable();
    assert_eq!(positions, sorted, "fields render in TaskShowView order");

    assert!(text.contains("state: open"), "the open spelling: {text:?}");
    assert!(text.contains("labels: urgent, ops"), "the joined label set");
    assert!(
        text.contains("# Note") && text.contains("body text"),
        "the Markdown rides verbatim on its own lines"
    );
    let due_line = text
        .lines()
        .find(|l| l.starts_with("due: "))
        .expect("due line");
    assert!(
        due_line.ends_with(" !"),
        "the overdue glyph rides the due line: {due_line:?}"
    );
    assert!(text.contains("effort: 1h30m"), "the canonical effort form");
    assert!(text.contains("importance: very-high") && text.contains("urgency: low"));
    assert!(
        text.contains("repeats: daily"),
        "the receipt's pattern form"
    );
    assert!(text.contains("bound: count 5"), "the receipt's bound form");
    assert!(
        text.contains("next: 2023-11-14"),
        "the rule's next member in the ISO date form"
    );
    assert!(
        !text.contains("paused:"),
        "an unpaused series stays silent: {text:?}"
    );
    assert!(text.contains("reminders: muted"), "the muted spelling");
    assert!(
        text.contains("tracked: 1h 1m 1s"),
        "the phrase glue keeps every non-zero segment"
    );
}

/// The `tasks show` human lane's honest-nulls shape (chunk-1 D7): a
/// bare task's absent optionals stay silent; the two-arm spellings
/// (done, unmuted, the all-zero phrase) render. Pure render-fn test.
#[test]
fn render_text_show_of_a_bare_task_renders_only_its_identity_and_defaults() {
    use taskboard_app::commands::output::TaskShowView;
    use taskboard_app::commands::tasks::render_text_show;

    let bare = TaskShowView {
        id: "0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e74".to_owned(),
        title: "bare".to_owned(),
        done: true,
        order: 1,
        stack_id: "0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e72".to_owned(),
        stack_title: "col".to_owned(),
        labels: vec![],
        description: String::new(),
        duedate: None,
        due_marker: None,
        scheduled: None,
        effort: None,
        importance: None,
        urgency: None,
        rule: None,
        reminders_muted: false,
        tracked_total_seconds: 0,
    };
    let bare_text = render_text_show(&bare);
    for absent in [
        "labels:",
        "description:",
        "due:",
        "starts:",
        "effort:",
        "importance:",
        "urgency:",
        "repeats:",
        "bound:",
        "next:",
        "paused:",
    ] {
        assert!(
            !bare_text.contains(absent),
            "an absent optional stays silent: {absent:?}: {bare_text:?}"
        );
    }
    assert!(bare_text.contains("state: done"), "the done spelling");
    assert!(bare_text.contains("reminders: on"), "the unmuted spelling");
    assert!(
        bare_text.contains("tracked: 0s"),
        "the all-zero canonical phrase"
    );
}

/// O1b: boards/mutation/login receipts serialize their documented
/// fields, with no extra secret-bearing surface.
#[test]
fn o1b_receipt_payloads_expose_documented_fields() {
    let entry = BoardsListEntry {
        id: 3,
        title: "board".to_owned(),
        archived: false,
        deleted: false,
    };
    let v = serde_json::to_value(&entry).unwrap();
    assert_eq!(
        v,
        json!({"id": 3, "title": "board", "archived": false, "deleted": false})
    );

    let mutation = MutationReceipt {
        labels: vec![],
        id: "0193a1a2-7b3f-7cc2-9c31-4f8a1c2d3e4f".to_owned(),
        title: "t".to_owned(),
        stack_id: "0193a1a2-0000-7000-8000-000000000001".to_owned(),
        stack_title: "col".to_owned(),
        order: 0,
        done: false,
    };
    let v = serde_json::to_value(&mutation).unwrap();
    for key in [
        "id",
        "title",
        "stack_id",
        "stack_title",
        "order",
        "done",
        "labels",
    ] {
        assert!(v.get(key).is_some(), "mutation receipt has {key}");
    }

    let connect = ConnectReceipt {
        server_url: "https://cloud.example.com".to_owned(),
        username: "alice".to_owned(),
        verified: true,
        stored: "keyring".to_owned(),
        backend_switched: false,
        repointed: false,
        attached: None,
        daemon_connector: None,
        cleartext_transport: false,
    };
    let v = serde_json::to_value(&connect).unwrap();
    assert_eq!(
        v,
        json!({
            "server_url": "https://cloud.example.com",
            "username": "alice",
            "verified": true,
            "stored": "keyring",
            "backend_switched": false,
            "repointed": false,
            "cleartext_transport": false
        })
    );

    let select = SelectReceipt {
        board: entry,
        sync: SyncStatusView::new(&taskboard_domain::SyncStatus::default()),
        wiped_refs: None,
    };
    let v = serde_json::to_value(&select).unwrap();
    assert_eq!(v["board"]["id"], 3);
    assert_eq!(v["sync"]["phase"], "idle");
}

/// O2: the `SyncStatusView` phase/error-kind casing table.
#[test]
fn o2_sync_status_view_phase_table() {
    fn view(phase: taskboard_domain::SyncPhase) -> Value {
        serde_json::to_value(SyncStatusView::new(&taskboard_domain::SyncStatus {
            counters: SyncCounters::default(),
            phase,
            last_success: None,
            pending_ops: 0,
            ..taskboard_domain::SyncStatus::default()
        }))
        .unwrap()
    }
    assert_eq!(view(taskboard_domain::SyncPhase::Idle)["phase"], "idle");
    assert_eq!(
        view(taskboard_domain::SyncPhase::Syncing)["phase"],
        "syncing"
    );
    assert_eq!(
        view(taskboard_domain::SyncPhase::Offline)["phase"],
        "offline"
    );
    let failed = view(taskboard_domain::SyncPhase::Failed {
        last_error: SyncErrorKind::BadRequest,
    });
    assert_eq!(failed["phase"], "failed");
    assert_eq!(failed["error_kind"], "bad-request");
    assert_eq!(
        view(taskboard_domain::SyncPhase::Idle)["error_kind"],
        Value::Null
    );
    for (kind, expected) in [
        (SyncErrorKind::Network, "network"),
        (SyncErrorKind::Auth, "auth"),
        (SyncErrorKind::Forbidden, "forbidden"),
        (SyncErrorKind::Server, "server"),
        (SyncErrorKind::BadRequest, "bad-request"),
        (SyncErrorKind::LocalData, "local-data"),
        (SyncErrorKind::NoBoard, "no-board"),
    ] {
        let v = view(taskboard_domain::SyncPhase::Failed { last_error: kind });
        assert_eq!(v["error_kind"], expected, "{expected} casing");
    }
}

/// O3: `CommandError::error_kind()` covers every variant (the match
/// below is exhaustive — the compiler forces new variants into the
/// table) and the stderr envelope carries kind + optional detail.
#[test]
#[allow(clippy::too_many_lines)] // one sample per variant; the list IS the table
fn o3_error_kinds_cover_every_variant() {
    fn expected(err: &CommandError) -> &'static str {
        match err {
            CommandError::Config(c) => c.kind(),
            CommandError::Bootstrap(b) if matches!(**b, BootstrapError::InstanceLocked { .. }) => {
                "instance-locked"
            }
            CommandError::Bootstrap(_) => "bootstrap",
            CommandError::Credential(_) => "credential",
            CommandError::Engine(e) => match &**e {
                ExecuteError::Rejected(
                    taskboard_domain::CommandError::UnknownBoard(_)
                    | taskboard_domain::CommandError::BoardDeleted(_),
                ) => "unknown-board",
                ExecuteError::Rejected(
                    taskboard_domain::CommandError::UnknownTask(_)
                    | taskboard_domain::CommandError::TaskDeleted(_),
                ) => "unknown-task",
                ExecuteError::Rejected(
                    taskboard_domain::CommandError::UnknownStack(_)
                    | taskboard_domain::CommandError::StackDeleted(_),
                ) => "unknown-stack",
                ExecuteError::Rejected(
                    taskboard_domain::CommandError::UnknownLabel(_)
                    | taskboard_domain::CommandError::LabelDeleted(_),
                ) => "unknown-label",
                _ => "engine",
            },
            CommandError::AnchorTaskReserved => "anchor-task-reserved",
            CommandError::MoveNeighbourMismatch { .. } => "move-neighbour-mismatch",
            CommandError::TaskDone { .. } => "task-done",
            CommandError::TaskNotRecurring { .. } => "task-not-recurring",
            CommandError::InvalidCredentials => "invalid-credentials",
            CommandError::Unreachable => "unreachable",
            CommandError::UnknownJournalEntry { .. } => "unknown-journal-entry",
            CommandError::AmbiguousJournalEntry { .. } => "ambiguous-journal-entry",
            CommandError::UnknownBoard(_) | CommandError::UnknownBoardSelector { .. } => {
                "unknown-board"
            }
            CommandError::BoardArchived { .. } => "board-archived",
            CommandError::BoardAlreadyBound { .. } => "board-already-bound",
            CommandError::UnknownTask(_) => "unknown-task",
            CommandError::AmbiguousTask { .. } => "ambiguous-task",
            CommandError::UnknownStack(_) => "unknown-stack",
            CommandError::AmbiguousStack { .. } => "ambiguous-stack",
            CommandError::UnknownLabel(_) => "unknown-label",
            CommandError::AmbiguousLabel { .. } => "ambiguous-label",
            CommandError::UnknownReminderRule(_) => "unknown-reminder-rule",
            CommandError::AmbiguousReminderRule { .. } => "ambiguous-reminder-rule",
            CommandError::UnknownAdhocAlarm(_) => "unknown-adhoc-alarm",
            CommandError::UnknownBreakRule(_) => "unknown-break-rule",
            CommandError::AmbiguousAdhocAlarm { .. } => "ambiguous-adhoc-alarm",
            CommandError::UnknownTimeEntry { .. } => "unknown-time-entry",
            CommandError::AmbiguousTimeEntry { .. } => "ambiguous-time-entry",
            CommandError::UnknownReflectionEntry { .. } => "unknown-reflection-entry",
            CommandError::AmbiguousReflectionEntry { .. } => "ambiguous-reflection-entry",
            CommandError::UnknownJournalTarget { .. } => "unknown-journal-target",
            CommandError::AmbiguousJournalTarget { .. } => "ambiguous-journal-target",
            CommandError::ExportFiltersNotApplicable => "filters-not-applicable",
            #[cfg(feature = "pdf-export")]
            CommandError::ExportOptionsNotApplicable => "options-not-applicable",
            #[cfg(feature = "pdf-export")]
            CommandError::ExportPdfPath(_) => "pdf-path",
            #[cfg(feature = "pdf-export")]
            CommandError::UnknownPdfLayout => "unknown-pdf-layout",
            #[cfg(feature = "pdf-export")]
            CommandError::ExportPdfRender => "pdf-render",
            #[cfg(feature = "pdf-export")]
            CommandError::ExportSandboxedHome { .. } => "pdf-sandboxed-home",
            CommandError::HabitDayKindMismatch => "habit-day-kind-mismatch",
            CommandError::UnknownHabit { .. } => "unknown-habit",
            CommandError::AmbiguousHabit { .. } => "ambiguous-habit",
            CommandError::NoStacks => "no-stacks",
            CommandError::AmbiguousBoard { .. } => "ambiguous-board",
            CommandError::SyncFailed(_) => "sync-failed",
            CommandError::SyncTimedOut => "sync-timed-out",
            CommandError::ConfigWrite(_) => "config-write",
            CommandError::Prompt(_) => "prompt",
            CommandError::Deck(_) => "deck",
            CommandError::SyncDisabled => "sync-disabled",
            CommandError::SyncUnavailable => "sync-unavailable",
            CommandError::LocalBoardExists => "local-board-exists",
            CommandError::NotConfigured => "not-configured",
            CommandError::NoDaemon => "no-daemon",
            CommandError::Attach(_) => "attach-failed",
            CommandError::BackendExplicitStandalone => "backend-explicit-standalone",
            CommandError::ConnectionExists => "connection-exists",
            CommandError::ConfirmationRequired { .. } => "confirmation-required",
            CommandError::UnbindConfirmationRequired { .. } => "unbind-confirmation-required",
            CommandError::BoardMove(err) => err.kind(),
            CommandError::ReconcileConfirmationRequired { .. } => "reconcile-confirmation-required",
            CommandError::IpcTransport => "ipc-transport",
            CommandError::IpcTimeout => "ipc-timeout",
            CommandError::IpcVersion { .. } => "ipc-version",
            CommandError::UnknownConnector { .. } => "unknown-connector",
            CommandError::RebindTargetNotDeck { .. } => "rebind-target-not-deck",
            CommandError::RebindRefused => "rebind-refused",
            CommandError::SessionOnly => "session-only",
            CommandError::Cancelled => "cancelled",
            CommandError::ConfigSet(_) => "config-set-refused",
            CommandError::ConfigBatch(_) => "config-batch-refused",
        }
    }

    let samples: Vec<CommandError> = vec![
        CommandError::from(ConfigError::InvalidServerUrl),
        CommandError::from(BootstrapError::InstanceLocked {
            db: "/tmp/x.db".into(),
            holder_pid: Some(1),
        }),
        CommandError::from(BootstrapError::StorageDir(std::io::Error::other("x"))),
        CommandError::from(CredentialError::NotFound),
        CommandError::from(ExecuteError::Rejected(
            taskboard_domain::CommandError::UnknownBoard(taskboard_domain::BoardId::from_uuid(
                uuid::Uuid::from_u128(0xB0A0),
            )),
        )),
        CommandError::from(ExecuteError::EngineGone),
        CommandError::AmbiguousBoard {
            candidates: vec!["b".to_owned()],
        },
        CommandError::InvalidCredentials,
        CommandError::Unreachable,
        CommandError::UnknownBoard(7),
        CommandError::BoardAlreadyBound {
            board: "b".to_owned(),
            current: 7,
        },
        CommandError::UnknownTask("abc".to_owned()),
        CommandError::AmbiguousTask {
            candidates: vec![
                taskboard_app::commands::AmbiguousCandidate {
                    title: "x".to_owned(),
                    id: "00000000-0000-7000-8000-000000000001".to_owned(),
                },
                taskboard_app::commands::AmbiguousCandidate {
                    title: "y".to_owned(),
                    id: "00000000-0000-7000-8000-000000000002".to_owned(),
                },
            ],
        },
        CommandError::UnknownReflectionEntry {
            selector: "abc123".to_owned(),
        },
        CommandError::AmbiguousReflectionEntry {
            candidates: vec!["e1".to_owned(), "e2".to_owned()],
        },
        CommandError::ExportFiltersNotApplicable,
        #[cfg(feature = "pdf-export")]
        CommandError::ExportOptionsNotApplicable,
        // ExportPdfPath needs the private pdf module's types — its
        // kind string is pinned by the integration journey instead.
        #[cfg(feature = "pdf-export")]
        CommandError::UnknownPdfLayout,
        #[cfg(feature = "pdf-export")]
        CommandError::ExportPdfRender,
        #[cfg(feature = "pdf-export")]
        CommandError::ExportSandboxedHome {
            path: "/home/operator/Documents/taskboard/x.pdf".into(),
        },
        CommandError::UnknownLabel("lab".to_owned()),
        CommandError::AmbiguousLabel {
            candidates: vec![
                taskboard_app::commands::AmbiguousCandidate {
                    title: "l1".to_owned(),
                    id: "00000000-0000-7000-8000-000000000003".to_owned(),
                },
                taskboard_app::commands::AmbiguousCandidate {
                    title: "l2".to_owned(),
                    id: "00000000-0000-7000-8000-000000000004".to_owned(),
                },
            ],
        },
        CommandError::UnknownStack("col".to_owned()),
        CommandError::AmbiguousStack {
            candidates: vec![
                taskboard_app::commands::AmbiguousCandidate {
                    title: "a".to_owned(),
                    id: "00000000-0000-7000-8000-000000000005".to_owned(),
                },
                taskboard_app::commands::AmbiguousCandidate {
                    title: "b".to_owned(),
                    id: "00000000-0000-7000-8000-000000000006".to_owned(),
                },
            ],
        },
        CommandError::UnknownReminderRule("30m".to_owned()),
        CommandError::AmbiguousReminderRule {
            candidates: vec!["r1".to_owned(), "r2".to_owned()],
        },
        CommandError::NoStacks,
        CommandError::SyncFailed(SyncErrorKind::Server),
        CommandError::SyncTimedOut,
        CommandError::ConfigWrite(std::io::Error::other("x")),
        CommandError::Prompt(std::io::Error::other("x")),
        CommandError::from(DeckError::BadRequest),
        CommandError::NotConfigured,
        CommandError::NoDaemon,
        CommandError::Attach(taskboard_app::bootstrap::AttachError::ConnectorNameInUse(
            taskboard_domain::ConnectorId::from("nextcloud"),
        )),
        CommandError::BackendExplicitStandalone,
        CommandError::ConnectionExists,
        CommandError::IpcTransport,
        CommandError::IpcVersion { server_v: 2 },
        CommandError::UnknownConnector {
            name: "gama".to_owned(),
        },
        CommandError::SessionOnly,
        CommandError::UnknownTimeEntry {
            selector: "fff0".to_owned(),
        },
        CommandError::AmbiguousTimeEntry {
            candidates: vec!["a".to_owned(), "b".to_owned()],
        },
        // (#1597) the habit/journal-target uuid lists join into the
        // detail like their sibling arms.
        CommandError::AmbiguousHabit {
            candidates: vec![
                "00000000-0000-7000-8000-000000000007".to_owned(),
                "00000000-0000-7000-8000-000000000008".to_owned(),
            ],
        },
        CommandError::AmbiguousJournalTarget {
            candidates: vec![
                "00000000-0000-7000-8000-000000000009".to_owned(),
                "00000000-0000-7000-8000-00000000000a".to_owned(),
            ],
        },
    ];
    for err in &samples {
        assert_eq!(err.error_kind(), expected(err), "{err}");
    }
    // Structural details on the stderr envelope.
    let bound = CommandError::BoardAlreadyBound {
        board: "local-board".to_owned(),
        current: 9,
    };
    let envelope = ErrorEnvelope {
        error: taskboard_app::commands::output::ErrorBody {
            kind: bound.error_kind().to_owned(),
            detail: bound.error_detail(),
        },
    };
    let v = serde_json::to_value(&envelope).unwrap();
    assert_eq!(v["error"]["kind"], "board-already-bound");
    assert_eq!(v["error"]["detail"], "local-board (bound remote 9)");
    let version_err = CommandError::IpcVersion { server_v: 2 };
    assert_eq!(
        version_err.error_detail().as_deref(),
        Some("2"),
        "the mismatched protocol version rides the detail field"
    );
    let sync_err = CommandError::SyncFailed(SyncErrorKind::Server);
    let envelope = ErrorEnvelope {
        error: taskboard_app::commands::output::ErrorBody {
            kind: sync_err.error_kind().to_owned(),
            detail: sync_err.error_detail(),
        },
    };
    let v = serde_json::to_value(&envelope).unwrap();
    assert_eq!(v["error"]["kind"], "sync-failed");
    assert_eq!(v["error"]["detail"], "server");
}

/// O4: leak floor — no projection of a login carrying a known password
/// ever formats the password (the sanctioned redaction-test class).
#[test]
fn o4_login_projection_never_carries_the_secret() {
    const SECRET: &str = "s3cret-app-password-o4";
    // The receipt is built from verified, non-secret values only; the
    // type has no secret field, so the floor holds by construction —
    // format everything a caller could see and assert absence.
    let receipt = ConnectReceipt {
        server_url: "https://cloud.example.com".to_owned(),
        username: "alice".to_owned(),
        verified: true,
        stored: "keyring".to_owned(),
        backend_switched: false,
        repointed: false,
        attached: None,
        daemon_connector: None,
        cleartext_transport: false,
    };
    let json = serde_json::to_string(&receipt).unwrap();
    assert!(!json.contains(SECRET));
    assert!(!format!("{receipt:?}").contains(SECRET));
    // And the payload type itself carries no secret-bearing field:
    // `stored` is only ever "keyring" | "env".
    assert!(receipt.stored == "keyring" || receipt.stored == "env");
}

/// O5: the Config error class rides the same envelope — a missing
/// config file keeps its kind and names the path in `detail` (#198);
/// the payload is parsed fields, not grepped prose.
#[test]
fn o5_config_file_errors_carry_the_path_in_detail() {
    let err = CommandError::Config(Box::new(ConfigError::FileNotFound(
        std::path::PathBuf::from("/var/tmp/taskboard-o5.toml"),
    )));
    let envelope = ErrorEnvelope {
        error: taskboard_app::commands::output::ErrorBody {
            kind: err.error_kind().to_owned(),
            detail: err.error_detail(),
        },
    };
    let v = serde_json::to_value(&envelope).unwrap();
    assert_eq!(v["error"]["kind"], "file-not-found");
    assert_eq!(v["error"]["detail"], "/var/tmp/taskboard-o5.toml");
}
