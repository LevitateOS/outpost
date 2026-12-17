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
  responsive square cells, grid-derived preset-specific window sizing, a compact
  visual scale, and reduced-motion compatibility.
- Outpost Applications, Workspace launch, desktop-entry, icon, build, deployment,
  and regression integration.
- Readable surrounding typography and controls without enlarging the compact game
  cells, plus Applications-catalog refresh whenever its panel is opened.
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
- [x] Final grid-fitting refinement implemented: larger cells, 6-pixel field
  padding, grid-derived window sizes, and compositor-synchronized focus borders.
- [x] Enlarged title, toolbar, metrics, status, footer, and controls while keeping
  preset cell sizes unchanged; Applications now reloads installed first-party
  desktop entries on every panel opening without restarting the Shell.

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
  the client surface and compositor-owned focus border together, with the field
  frame following the grid and only 5–10 pixels of internal surround.
- Applications can discover and launch Minesweeper inside the current Workspace.
- Applications rereads installed Outpost desktop-entry metadata whenever the
  panel opens, so newly installed applications appear without a Shell restart.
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
- Final PR-state verification on 2026-12-17 -> current `origin/main` merged with
  sign-off; `make minesweeper-check architecture-check` passed 14 Minesweeper
  tests, strict Clippy and formatting, plus 6 architecture tests; Rocky
  `make qemu-redeploy` installed the exact updated branch and restarted the
  active Outpost session. The installed binary, desktop entry, icon, and running
  Shell were verified in the guest.
- Applications-catalog redeploy correction on 2026-12-17 -> the guest source
  contained Minesweeper while Cargo had reused an older Shell release artifact
  whose preserved timestamp was newer than the copied branch source. The QEMU
  harness now refreshes project-owned crate, application, and prototype inputs
  after rsync while retaining dependency caches. A fresh redeploy visibly
  recompiled every Outpost-owned crate; the running Shell executable matches the
  installed executable and contains the Minesweeper catalog entry, and the
  restored game is running in the live Workspace.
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
- Final sizing refinement -> host `make minesweeper-check` passed 14/14 tests and
  strict Clippy; `make architecture-check qemu-check` passed 6/6 architecture
  tests and the host QEMU contract. Rocky rebuilt the optimized compositor and
  Minesweeper binaries, compositor tests passed 94/94, Minesweeper tests passed
  14/14, and strict all-target Clippy passed for both changed crates.
- Live Rocky preset transition journey -> Intermediate to Beginner shrank the
  client and orange focus border together; Beginner to Expert expanded both
  together. Every field frame followed its grid with 6-pixel internal padding
  and no retained empty field area. Captures:
  `/private/tmp/minesweeper-beginner-resized.png`,
  `/private/tmp/minesweeper-intermediate-full.png`, and
  `/private/tmp/minesweeper-expert-resized.png`.
- Readability and live-catalog refinement -> title, controls, metrics, status,
  and footer typography were enlarged while 34/26/22-pixel game cells remained
  unchanged. Host `make minesweeper-check` passed 14/14 tests, formatting, and
  strict Clippy; the exact branch rebuilt and redeployed successfully in Rocky.
  Shell catalog tests passed 41/41, Workspace library tests passed 23/23, and
  Rocky validation passed Shell 41/41, Workspace library 28/28 plus binary
  suites, compositor 94/94, and strict all-target Clippy. A temporary installed
  desktop entry was discovered from live configuration; installing and removing
  it left the same running Shell PID (`18790`), confirming no restart dependency.

## Decisions and limitations

- Logic-solvable means the bundled constraint solver can finish from the safe
  opening without guessing. This is the default mode.
- Classic Random guarantees only first-click safety and may require guessing.
- Best times are local and per preset; no daily board or network identity exists.
- Final cell sizes are 34 pixels for Beginner, 26 for Intermediate, and 22 for
  Expert, increases of roughly 6–10 percent. Derived window sizes are 344x524,
  468x648, and 740x584 respectively. Fixed-size GTK clients now communicate
  exact size constraints through the standard XDG toplevel state; Outpost
  updates authoritative floating geometry so rendering, hit testing, and the
  compositor-owned focus border remain one geometry path.
- Formal trademark clearance remains a release concern; implementation is an
  original clone with original Outpost presentation.

## Delivery strategy

- Working branch: `hdae/5.3-minesweeper`
- Intended base: `origin/main`
- Pull request: authorized by the project owner and opened as
  <https://github.com/gmkurtzer/outpost/pull/14>
- Planned commits: gate/model; native UI/persistence; Outpost integration;
  verification evidence and refinement
- Actual commits: `8fce452` (foundation), `402134f` (interaction, tests, and
  responsive layout), `452537b` (compact controls and focused keyboard input),
  `8f66bf7` (verification evidence), and `3dfc170` (grid-fitting window and
  compositor geometry refinement), `c471292` (resize evidence), and `ecdc8f1`
  (signed merge of current `origin/main`), plus the signed PR-delivery checkpoint
  update containing this manifest.

## Review policy and outcome

Human checkpoint. The revised technical gate passed on 2026-12-16 after fresh
host, Rocky, and live preset-transition verification. It remains in
`gates-todo/` until the project owner accepts the revised runnable result. The
project owner authorized delivery on 2026-12-17, and pull request #14 was merged
into `main` as `239ee69`. The project owner explicitly accepted the runnable
result on 2026-12-17, closing Gate 5.3. The subsequently observed fixed-size
window snapping defect is compositor-wide and belongs to corrective Gate 5.4.
