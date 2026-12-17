# Current checkpoint

- Active skill: `hdae-development`
- Skill path: `.agents/skills/hdae-development/SKILL.md`
- Reload after context shift: required
- Active gate: Gate 5.4 Fixed-size window snapping — approved, implementation active
- Branch: `hdae/5.4-fixed-window-snapping`, based on current `origin/main` (`239ee69`)
- Outcome: fixed-size applications snap position at Workspace edges and corners
  without being expanded, clipped, or assigned false compositor geometry.
- Invariants: native GTK 4; dependency-light; original code and assets; classic
  presets; first-click safety; logic-solvable default; optional Classic Random;
  deterministic tests; no networking, daily board, copied identity, or release.
- Completed: native game/model/generators, persistence and best times, compact
  preset-specific UI, keyboard/mouse interaction, original assets, application
  discovery, Workspace launch, build, deployment, and regression integration.
  Surrounding game typography and controls are now larger without changing the
  compact cells, and Applications reloads installed Outpost desktop metadata on
  every panel opening without requiring a Shell restart.
- Last evidence: host Minesweeper 14 tests, strict Clippy, architecture 6, and
  QEMU checks passed. After merging current `origin/main`, the final
  `make minesweeper-check architecture-check` rerun passed 14 Minesweeper tests,
  formatting and strict Clippy, plus 6 architecture tests. The exact PR branch
  was redeployed successfully to Rocky. A stale cross-branch Cargo artifact was
  then found to omit Minesweeper from the running Applications catalog despite
  correct installed data. The QEMU copy path now refreshes project-owned inputs;
  the corrective redeploy recompiled the Shell, and the running executable now
  contains Minesweeper and matches the installed binary. Earlier live
  Intermediate-to-Beginner and
  Beginner-to-Expert transitions resized the client and compositor focus border
  together, with a 6-pixel field surround and no retained empty field area.
  The final readability build passed all 14 Minesweeper checks and redeployed to
  Rocky. Dynamic catalog validation passed Shell 41/41, Workspace 28/28 plus
  binary suites, compositor 94/94, and strict Clippy; installing and removing a
  temporary desktop entry kept the running Shell PID unchanged.
- Gate 5.3 outcome: project owner accepted Minesweeper on 2026-12-17; pull request
  #14 merged into `main` as `239ee69`.
- Remaining: implement, test, deploy, and deliver the separate compositor fix.
- Delivery: a dedicated Gate 5.4 pull request is intended after verification.
- Open decisions or limitations: fixed-size snapping is position-only; resizable
  window snapping must remain unchanged. Merge and release are not authorized.
- Exact next action: add deterministic geometry regressions, implement the narrow
  compositor policy, and verify it with Minesweeper in Rocky QEMU.
