# Outpost workflows and application platform

## Source
Consolidates legacy Gates 10 through 13.

## Goal
Design and implement the first complete Outpost workflows and native platform
surfaces through the accepted design system without one-off UI or privileged
shell coupling.

## Approved scope
- Design then implement distinct Applications, Files, Search, and Settings
  surfaces plus core Write, Meet, Browse, and Create journeys.
- Use a real terminal and web browser as initial representative applications;
  add small example clients only for deterministic protocol, lifecycle, failure,
  and interaction cases that real applications cannot reliably reproduce.
- Implement notifications, portals, permissions, accessibility preferences,
  supported GTK integration, and extension lifecycle/isolation.
- Define small versioned application and extension contracts.
- Cover launch, focus, restore, interruption, crash, offline, denial, and recovery.
- Enforce shared tokens and components across every first-party surface.

## Non-goals
- Copying excluded legacy Settings/dialog mockups.
- Styling unsupported third-party toolkit internals.
- Ambient extension authority or in-process privileged plugins.
- Agent, managed-policy, or system-care implementation.

## Completed work
- [ ] None.

## Remaining work
- [ ] Approve workflow and platform designs.
- [ ] Implement contracts and native surfaces.
- [ ] Validate real GTK applications, failures, accessibility, and performance.

## Acceptance criteria
- Applications, Files, Search, and Settings are distinct, discoverable, compact,
  and visually coherent.
- Core workflows complete with representative real applications.
- All first-party UI resolves through shared tokens and components.
- Portals, permissions, notifications, and extensions fail closed and recover
  without collapsing unrelated work.
- Supported GTK behavior and unsupported limits are documented honestly.
- Input, visual, accessibility, startup, and resource budgets from prior gates pass.

## Verification plan
- Design/state audit -> every workflow and failure state has an accepted reference.
- Component conformance -> no one-off token/control implementation.
- Contract and integration tests -> portals, permissions, notifications, and extensions pass.
- Rocky QEMU real-application matrix -> success, crash, denial, offline, restart, recovery pass.
- Runnable QEMU demonstration -> terminal, browser, and any bounded example
  clients complete the accepted workflows and failure/recovery journeys.
- Human review -> workflow quality and visual conformance accepted.

## Evidence
- Not run.

## Decisions and limitations
- Design checkpoint occurs before implementation within this gate; implementation
  may not begin until the project owner accepts the references.

## Delivery strategy
- Working branch: must be confirmed before execution
- Intended base: must be confirmed before execution
- Pull request: not authorized
- Planned commits: design/contract, shared components, workflows, platform, evidence
- Actual commits: pending

## Review policy and outcome
Human checkpoint at design and final implementation. Neither checkpoint is delegated.
