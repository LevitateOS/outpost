# Outpost documentation

Outpost documentation is organized by audience. Product and operational guides
come first. HDAE gates and engineering evidence remain available as project
records, but users and administrators do not need to understand the gate ledger
to understand Outpost.

## Using Outpost

- [Using Outpost](USING-OUTPOST.md) introduces Overview, Workspaces, window
  management, appearance, settings, applications, locking, and recovery.
- [Settings ownership](SETTINGS-SCOPE.md) explains which choices belong to a
  Workspace and which apply to the complete session.
- [Settings usability review](SETTINGS-REVIEW.md) records current settings
  behavior and verification.
- Application guides cover the [Editor](../applications/editor/README.md),
  [Pinball](../applications/pinball/README.md), and
  [Solitaire](../applications/solitaire/README.md).

## Managing Outpost

- [Managing Outpost](MANAGING-OUTPOST.md) covers policy precedence, Workspace
  isolation, SELinux, STIG-hardened qualification, auditing, and compliance
  boundaries.
- [Desktop capability checklist](DESKTOP-CHECKLIST.md) records the complete
  user and administrator capability target. Blank status cells mean a
  capability has not been assessed.
- [Workspace isolation contract](GATE-6-ISOLATION.md) is the detailed threat
  model and implementation contract.

## Developing Outpost

- [Contributing to Outpost](../CONTRIBUTING.md) explains why issues and RFEs
  are preferred, when pull requests are appropriate, and how to sign off work.
- [Developing Outpost](DEVELOPING-OUTPOST.md) is the contributor entry point.
- [Engineering contract](ENGINEERING-CONTRACT.md) defines implementation
  boundaries that changes must preserve.
- [Design-system contract](DESIGN-SYSTEM.md) defines the shared native visual
  and interaction system.
- [Architecture and performance feasibility](GATE-3-ARCHITECTURE.md),
  [core runtime](GATE-4-RUNTIME.md), and
  [application platform](GATE-5-PLATFORM.md) preserve detailed subsystem
  contracts.
- [QEMU laboratory](../tools/qemu/README.md) and
  [RPM builds](../packaging/README.md) provide reproducible build and test
  workflows.

## Project internals and evidence

The HDAE control plane is durable engineering state, not the public product
manual:

- [Product intent](../hdae/PROJECT.md)
- [Architecture and invariants](../hdae/ARCHITECTURE.md)
- [Gate plan](../hdae/PLAN.md)
- [Current resumable status](../hdae/STATUS.md)
- [Accepted gate evidence](../hdae/gates-done/)
- [Open gate work](../hdae/gates-todo/)
- [Deferred work](../hdae/gates-deferred/)
