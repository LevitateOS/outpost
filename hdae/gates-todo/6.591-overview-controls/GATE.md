# Login and Overview controls

## Approved scope and delivery
Owner confirmed grouping fixes on fix/login-settings-polish from main for one
subsequent PR. Move login Session selection into Login settings (9af8153).
Give Overview Power controls hover/pressed feedback, release-inside activation
and drag-away cancellation. Replace cycling System Settings rows with category
navigation and explicit controls, styled after Workspace Settings in a fixed
centered modal. Preserve existing preference persistence, policy and scene path.
No unrelated settings, renderer or session architecture changes.

## Verification and review
- Regressions: press/release matching, cancellation and no action on mouse-down;
  category/control hit geometry, centered fixed bounds and explicit values.
- Keyboard navigation and dismissal, settings persistence and policy protection.
- Formatting, strict Clippy and compositor tests on Rocky; greeter checks.
- Native VM visual review of layout/feedback is an owner checkpoint before PR.
- Known existing greeter background-catalog test expects old catalog index 7;
  unchanged in the Session move. Track separately from this behavior.

## Work plan
Signed commits for Power interaction, centered Settings controls and validation.
Gate remains open until owner review. No push/merge authorized for this branch.
Active skill .agents/skills/hdae-development/SKILL.md; reload after context shift.

## Implementation and evidence
- 9af8153: Session selector moved into Login settings; lock view unchanged.
- d291d48 and 3543350: shared press/release state, hover/pressed/focus feedback,
  keyboard activation and centered category settings with explicit controls.
- Rocky compositor full release suite: 204 passed, 4 ignored. After the final
  keyboard regression and test-only lint fix: 18 Overview tests passed and
  all-target strict Clippy passed. Host formatting and diff checks passed.
- Greeter strict Clippy passed; tests: 3 passed, one pre-existing catalog-index
  failure (old BACKGROUNDS[7] expectation). No unrelated catalog change made.
- Native rendered previews inspected for Appearance, Input, Screen Lock,
  Background and pressed Power controls. Evidence is local and ignored at
  .cache/outpost-rpm/overview-review/. Headless screensaver thumbnails use the
  safe fallback because the test executable cannot serve the renderer worker.
- Interactive VM pointer/keyboard and visual acceptance remain owner review;
  deterministic interaction tests do not substitute for that review.
- `make qemu-redeploy` succeeded. Installed and verified package:
  outpost-0.1.0-0.1.git35433504a9b3.worktree.071946f669e0.el10.aarch64.
  `rpm -V outpost` returned no differences; login manager active, greeter running.
- Next: owner signs in and reviews Session settings, Power press/drag/release,
  keyboard interaction and centered settings. Gate remains partial pending that
  live review and the separately tracked pre-existing greeter test failure.

## Owner-directed native settings revision
Owner reported lag and explicitly approved using the existing Workspace GTK
widgets, theme and design, including moving dialog rendering to the shell.
Replace the Cairo settings overlay with one native GTK surface composed above
Overview; preserve the compositor's policy, preference and lock authority.
Reuse Workspace row/navigation/background helpers and stylesheet. Remove the
old settings renderer/hit testing. Load image-heavy pages lazily; generate scene
thumbnails outside the compositor through the existing isolated renderer.
Verify native widget trees, dropdown/input routing, dismissal and failed-client
cleanup, plus native screenshots and strict checks. Keep the centered modal
and same branch; no publishing or merging. Owner VM review remains the boundary.

## Native implementation checkpoint
- 92dbe2d replaces the previous Cairo Settings UI with shared GTK controls.
  Native focus guards also preserve lock-screen ownership during child events.
- Host Shell: 49 passed, 1 ignored; Rocky compositor: 202 passed, 4 ignored.
  Strict all-target Clippy and formatting passed.
- Native widget snapshot test remains unverified: SSH clients correctly fail
  Workspace attribution, host GTK requires the main thread, and the CUA tool
  cannot select the QEMU window. No authorization boundary was relaxed.
- Final code 6ad8fa4 passed RPM build/install verification in the retained VM;
  login manager restarted to greeter. All six 320x180 thumbnail files generated
  successfully through the isolated renderer. Owner interaction/visual review
  remains outstanding.
  Do not interpret non-GUI tests as native visual acceptance or latency evidence.
