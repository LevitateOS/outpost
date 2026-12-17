# Gate 5.3 — Minesweeper

## Source

Project-owner direction in the Outpost application-planning conversation.

## Goal

Deliver a polished, native Outpost Minesweeper application that is fully playable,
restores unfinished games, records local best times, and defaults to boards that
can be completed through logic without guessing.

## Approved scope

- Build the game from scratch as a native GTK 4 application.
- Beginner 9x9/10, Intermediate 16x16/40, and Expert 30x16/99 presets.
- First-click safety, reveal, flag, chord, restart, timer, mine counter, win, loss.
- Default logic-solvable generation and an explicit Classic Random toggle.
- Automatic unfinished-game restoration and local best times.
- Original Outpost visual treatment, mine artwork, mouse and keyboard access,
  responsive square cells, preset-specific window sizing, a compact visual scale,
  and reduced-motion compatibility.
- Outpost Applications, Workspace launch, desktop-entry, icon, build, deployment,
  and regression integration.
- Deterministic model, generator, persistence, integration, Rocky build, and live
  QEMU interaction evidence.

## Non-goals

- Daily boards, networking, online scores, accounts, telemetry, or cloud state.
- Imported game code, copied game assets, Microsoft visual identity, or upstream
  package patches.
- Release, publication, branch push, or pull-request creation without separate
  project-owner authorization.

## Completed work

- [x] Product behavior, modes, presets, persistence, integration, and review
  boundary approved by the project owner.
- [x] Dedicated branch and isolated worktree created from current `origin/main`.

## Remaining work

- [ ] Implement and verify the deterministic game model and generators.
- [ ] Implement and verify persistence and local best times.
- [ ] Implement and visually refine the native GTK application.
- [ ] Integrate the application with Outpost launch and Rocky deployment paths.
- [ ] Run all automated checks and optimized builds.
- [ ] Deploy and interactively verify the complete game in Rocky QEMU.
- [ ] Present the passed gate for project-owner review.

## Acceptance criteria

- Every preset has the correct geometry and mine count; the first reveal never
  loses; reveal, flood, flag, chord, win, loss, restart, timer, and mine counter
  behave deterministically.
- Logic mode accepts only boards completed by the bundled deterministic solver;
  Classic Random remains explicitly selectable and never claims that guarantee.
- Unfinished play restores after restart, corrupt state fails safely, and best
  times update only for legitimate completed preset games.
- Every cell is operable by mouse and keyboard with a visible focus position and
  meaningful accessible labels; reduced-motion settings do not hide state.
- The UI is responsive, visually coherent with Outpost, and complete at all three
  preset sizes in the target 1280x800 Rocky session. Switching presets resizes
  the window to fit the field without retaining unnecessary empty space.
- Applications can discover and launch Minesweeper inside the current Workspace.
- Host source checks, deterministic tests, formatting, strict Clippy, optimized
  ARM64 build, deployment, restart, and live interaction all pass.

## Verification plan

- `make minesweeper-check` -> source audit, unit tests, formatting, strict Clippy.
- Seeded generator tests across every preset -> first-click safety and solver
  completion for every logic-mode board.
- Persistence round-trip and corruption tests -> exact restore or safe fallback.
- `make architecture-check runtime-check qemu-check` -> existing regressions pass.
- `make qemu-redeploy` -> optimized ARM64 build and installation succeed.
- Live Rocky QEMU mouse/keyboard journeys -> all presets, modes, restoration,
  win/loss, restart, and appearance are visibly correct.

## Evidence

- Pending implementation.

## Decisions and limitations

- Logic-solvable means the bundled constraint solver can finish from the safe
  opening without guessing. This is the default mode.
- Classic Random guarantees only first-click safety and may require guessing.
- Best times are local and per preset; no daily board or network identity exists.
- Formal trademark clearance remains a release concern; implementation is an
  original clone with original Outpost presentation.

## Delivery strategy

- Working branch: `hdae/5.3-minesweeper`
- Intended base: `origin/main`
- Pull request: intended after explicit authorization; not authorized now
- Planned commits: gate/model; native UI/persistence; Outpost integration;
  verification evidence and refinement
- Actual commits: pending

## Review policy and outcome

Human checkpoint. The project owner authorized autonomous implementation and
iteration through a complete Rocky QEMU build, then reviews the runnable result.
The gate remains open until that review.
