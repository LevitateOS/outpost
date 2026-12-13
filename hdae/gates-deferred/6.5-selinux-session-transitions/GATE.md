# SELinux session transitions

## Source
Deferred from Gate 6 when policy-transparent inherited SELinux context was
selected as the initial contract.

## Goal
Integrate administrator-defined login or Workspace SELinux transitions without
Outpost owning organizational labels or weakening policy.

## Approved scope
- Define optional named transitions backed by administrator-installed policy.
- Integrate future login-manager context selection and truthful effective-state
  reporting.
- Verify targeted and MLS environments without inventing MLS/MCS allocation.

## Non-goals
- Runtime allow rules, relabeling organizational data, or permissive fallback.
- Outpost-defined classification levels or categories.
- Blocking the current Gate 6 checkpoint.

## Completed work
- [x] Establish policy-transparent inheritance and effective-context reporting
  in Gate 6.

## Remaining work
- [ ] Align transition ownership, login integration, MLS test environment, and
  administrator policy prerequisites.
- [ ] Implement and verify approved transitions.

## Acceptance criteria
- The OS and organization remain authoritative for roles, types, levels, and
  categories.
- Missing, invalid, unavailable, or denied transitions fail closed without
  relabeling or permissive fallback.
- Effective context and policy source are truthful and attributable.

## Verification plan
- Targeted and MLS login/session matrices -> exact inherited or named context.
- Denial, missing-policy, restart, and tamper tests -> approved fail-closed state.
- Human QEMU review -> context and failure are visible and understandable.

## Evidence
- Gate 6 targeted-enforcing evidence records the inherited session context and
  proves trusted root policy can require an SELinux policy name.

## Decisions and limitations
- Return condition: direct project-owner reactivation when login-manager work
  or an administrator-defined transition becomes in scope.

## Delivery strategy
- Working branch: to be selected on reactivation
- Intended base: to be selected on reactivation
- Pull request: not intended while deferred
- Planned commits: transition contract; login integration; policy evidence
- Actual commits: none

## Review policy and outcome
Deferred by the project owner. A future implementation remains a human SELinux
and login checkpoint.
