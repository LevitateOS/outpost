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
- [x] Deterministic game model, no-guess generator, classic-random generator,
  persistence, best times, and regression tests implemented.
- [x] Compact native GTK application implemented with preset-specific window
  geometry, mouse and keyboard control, accessible cell descriptions, original
  styling, and explicit generation-mode labeling.
- [x] Shell catalog, Workspace protocol/supervisor, compositor protocol,
  desktop-entry, icon, build, and QEMU deployment paths integrated.
- [x] Host and Rocky checks, optimized ARM64 build, and complete live interaction
  and restoration journeys passed.

## Remaining work

- [ ] Project-owner review and acceptance of the passed runnable checkpoint.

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

- `make minesweeper-check` -> passed source and dependency audits, formatting,
  strict Clippy, 11 model/storage tests, and 3 UI tests. The deterministic
  generation contract exercised 24 seeds for each of the three presets (72
  logic-solvable fields); the Expert classic-random safety test exercised 32
  additional seeds.
- Host `cargo test` integration runs -> Shell 40/40 and Workspace library 22/22
  passed. `make architecture-check qemu-check` -> 6/6 architecture-model tests
  and the macOS ARM64 QEMU prerequisite contract passed.
- Rocky `make qemu-redeploy` -> optimized locked builds completed for the
  compositor, Shell, platform, Workspace, Editor, and Minesweeper; the binary,
  desktop entry, and original icon installed and the Outpost session restarted.
- Rocky focused validation -> Minesweeper 14/14 and strict all-target Clippy,
  compositor 93/93, Workspace library 27/27, and Shell 40/40 passed.
- Rocky `make runtime-check` -> core 18/18, tokens 22/22, platform 18/18,
  Workspace 44/44 across library and binaries, and strict Clippy passed. The
  namespace stage was rerun through the required temporary root-owned mode-4755
  debug launcher and reported `Outpost Workspace namespace probe passed`; the
  exact temporary binary was removed afterward.
- Live Rocky 1280x800 journey -> Applications launched Minesweeper in Workspace
  2; `1`, `2`, and `3` selected the three presets and changed the window/field
  geometry; Beginner, Intermediate, and Expert remained complete and readable;
  `L` changed between visibly named Logic-solvable and Classic random modes;
  Tab/Enter revealed safely, arrow keys moved visible focus, and `F` flagged a
  covered cell and changed the counter from 99 to 98.
- Live restart journey -> terminating the active Expert process and launching it
  again restored the revealed field, flag, 98-mine counter, mode, preset, and
  running timer. Captured final review image:
  `/private/tmp/minesweeper-restored.png`.

## Decisions and limitations

- Logic-solvable means the bundled constraint solver can finish from the safe
  opening without guessing. This is the default mode.
- Classic Random guarantees only first-click safety and may require guessing.
- Best times are local and per preset; no daily board or network identity exists.
- Window defaults are intentionally compact: Beginner 680x520 with 32-pixel
  cells, Intermediate 680x600 with 24-pixel cells, and Expert 760x540 with
  20-pixel cells. Preset changes update the window default immediately.
- Formal trademark clearance remains a release concern; implementation is an
  original clone with original Outpost presentation.

## Delivery strategy

- Working branch: `hdae/5.3-minesweeper`
- Intended base: `origin/main`
- Pull request: intended after explicit authorization; not authorized now
- Planned commits: gate/model; native UI/persistence; Outpost integration;
  verification evidence and refinement
- Actual commits: `8fce452` (foundation), `402134f` (interaction, tests, and
  responsive layout), `452537b` (compact controls and focused keyboard input),
  plus the signed verification-evidence commit containing this manifest.

## Review policy and outcome

Human checkpoint. The technical gate passed on 2026-12-16 after complete host
and Rocky verification. The project owner now reviews the runnable result. The
gate remains in `gates-todo/` and is not accepted or closed until that review.
