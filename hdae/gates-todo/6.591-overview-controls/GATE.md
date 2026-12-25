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
