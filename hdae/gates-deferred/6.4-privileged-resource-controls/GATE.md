# Privileged resource controls

## Source
Deferred from Gate 6 after a live Rocky cgroup feasibility probe rejected
best-effort same-user grouping as a security boundary.

## Goal
Provide tamper-resistant Workspace cgroup membership, teardown, and optional
administrator-enforced CPU, memory, and process ceilings.

## Approved scope
- Design the narrowest privileged mechanism that retains control-file ownership
  outside application authority.
- Enforce complete Workspace-tree membership, cleanup, limits, and audit.

## Non-goals
- Per-Workspace systemd services.
- User-writable or best-effort cgroups represented as security enforcement.
- Blocking the current Gate 6 checkpoint.

## Completed work
- [x] Prove the ordinary unprivileged Outpost process cannot honestly enforce
  the required cgroup boundary under the current PAM/logind topology.

## Remaining work
- [ ] Align the privileged design, administrator policy, failure model, and
  limit UX before implementation.
- [ ] Implement and verify tamper-resistant membership and cleanup.

## Acceptance criteria
- Applications cannot leave, alter, or admit processes to their Workspace
  cgroup.
- Forked, daemonized, and crashing descendants remain covered.
- Limit and cleanup failures are visible and fail according to approved policy.

## Verification plan
- Rocky membership and tamper probes -> every descendant remains attributable.
- CPU, memory, process, crash, and restart probes -> exact limits and cleanup.
- Human QEMU review -> limits and failures are visible and understandable.

## Evidence
- Existing Rocky topology probe found Outpost in a root-owned login-session
  scope outside the user-manager delegated subtree; no cgroup code was added.

## Decisions and limitations
- Return condition: direct project-owner approval of a narrow privileged
  architecture after Gate 6. The supervisor process tree remains authoritative
  until then.

## Delivery strategy
- Working branch: to be selected on reactivation
- Intended base: to be selected on reactivation
- Pull request: not intended while deferred
- Planned commits: privileged contract; enforcement; policy UX; hostile evidence
- Actual commits: none

## Review policy and outcome
Deferred by the project owner. A future implementation remains a human security
and operations checkpoint.
