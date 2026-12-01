# [Plan] UX Journey Plan — fixture (gate self-test, #1684 UNNOMINATED path)

<!-- Self-test data for scripts/ux-coverage.sh --self-test; never a real
plan. Identical to plan.md plus one extra §4 step (US-1/S3) whose
wiring row lists US-1/S3 in Journey steps but nominates NO test for it
in §6 Test, with no bound-test line and no ambient fn in tree/tests —
the exact multi-step §6 omission #1684 names. US-1/S3 must read
UNNOMINATED (not MISSING), poison US-1's matrix citations (all four
cites US-1 rows read MISSING), and fail --gate (exit 1). -->

- **Date**: 2026-12-01
- **Kind**: UX journey plan fixture.
- **Origin**: scripts/ux-coverage.sh self-test (#1684).
- **Status**: ACCEPTED (fixture).

Test-root: tests

## 1. Scope & goals

Fixture scope: an un-nominated journey step is diagnosed UNNOMINATED,
not MISSING.

## 2. Capability × surface matrix

| Capability | Board | TaskDetail | Today | Review | Settings | Capture | CLI |
|---|---|---|---|---|---|---|---|
| fixture.create | C US-1 | — | C US-1 | — | — | — | C US-1 |
| fixture.remove | — | X US-1 | — | — | — | — | — |

**Rulings** (every deliberate absence):

| ID | Ruling | Reason | Home |
|---|---|---|---|
| R-1 | fixture.remove absent from Board | creation-first slice; removal ships in P2 | #999 |

## 3. User stories

### US-1 — create a fixture
- **Story**: As a desktop user I want fixture creation so that the gate passes.
- **Platforms**: desktop
- **Entry points**: fixture button; ActionId::FixtureTap
- **Priority**: P1
- **Acceptance**:
  - AC-1: Given the fixture view When the user taps Then StateCommand::DoFixtureThing — verified by journey test.

### US-2 — auxiliary story (uncited by the matrix)
- **Story**: As a desktop user I want a passive badge so that display-only wiring is covered.
- **Platforms**: desktop
- **Entry points**: fixture badge
- **Priority**: P2
- **Acceptance**:
  - AC-1: Given the fixture view When the badge renders Then no command — verified by fold test.

## 4. Journey specs

### US-1 — create a fixture

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-1/S1 | fixture view, tap button | click / ActionId::FixtureTap | StateCommand::DoFixtureThing | fixture list gains a row | Escape cancels |
| US-1/S2 | fixture view, list row | keyboard activate | UiRequest::ShowFixtureToast | toast caption | typed error banner |
| US-1/S3 | fixture view, confirm strip | keyboard Escape | — | strip disarms without dispatch | — |

### US-2 — auxiliary story (uncited by the matrix)

| Step | Surface & affordance | User action | Dispatches | System response | Escape / failure |
|---|---|---|---|---|---|
| US-2/S1 | fixture view, badge | passive | — display only | badge renders | — |

## 5. Interaction flows

Fixture flow omitted (fixture).

## 6. Wiring inventory

| ID | Surface file | Widget | Callback | Adapter seam | ActionId | Commands | Row addressing | Journey steps | Test |
|---|---|---|---|---|---|---|---|---|---|
| W-1 | fixture-view.slint | FixtureButton | fixture_tap | on_fixture_tap | FixtureTap | DoFixtureThing; ShowFixtureToast | — | US-1/S1; US-1/S2; US-1/S3 | fixture_journeys.rs::us1_s1_fixture_create |
| W-2 | fixture-view.slint | FixtureBadge | — | — | — | — | — | US-2/S1: display-only badge, no dispatch | fixture_journeys.rs::us2_s1_badge |

## 7. Command-contract delta

| Kind | Name | Payload sketch | Journeys |
|---|---|---|---|
| StateCommand | DoFixtureThing | { title: String } | US-1/S1 |
| UiRequest | ShowFixtureToast | { caption: ToastCaption } | US-1/S2 |
| ActionId | FixtureTap | — | US-1/S1 |

## 8. Verification plan

- **Journey tests** (step-ID-named): us1_s1, us1_s2, us2_s1 (tree/tests).
- **Bound tests** (retro cohort mapping, #768):
  bound-test: US-1/S2 -> fixture_journeys.rs::us1_s2_toast_shown

## 9. Definition of done

- [ ] `scripts/ux-coverage.sh <this file> --gate` exits 0
