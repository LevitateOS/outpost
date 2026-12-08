# Experience and design system

## Source
Consolidates legacy Gates 4, 5, 6, 8, 9.3, and 9.45 plus the visual portions
of later corrective gates.

## Goal
Approve a coherent core Outpost experience and reusable design system before
user-facing implementation begins.

## Approved scope
- Validate users, journeys, terminology, Workspace/Work/Overview mental model,
  tiled/floating behavior, rail, empty state, interruptions, and recovery.
- Use Workspace as the only user-visible name for an application environment;
  Outpost names only the complete product/session.
- Specify configurable tiled/floating and pointer-focus behavior. Tiled layouts
  must cover the full available work area whenever an application is present:
  one window at 100%, two at 50% each, three at 50% + 25% + 25%, and an accepted
  deterministic subdivision for every higher count.
- Review the retained mockups and backgrounds; revise or replace them as needed.
- Define semantic tokens, primitives, components, patterns, typography,
  iconography, spacing, motion, density, focus, accessibility, and reduced motion.
- Produce canonical normal, empty, active, error, offline, modal, and recovery
  references for the core Outpost experience only.
- Build focused interactive prototypes where static states cannot settle a
  consequential interaction decision.
- Demonstrate Overview as always-live Workspace views; no accepted reference may
  imply screenshots, cached previews, reconstruction, or independently rendered
  cards.

## Non-goals
- Production compositor or shell code.
- Detailed Settings, Applications, Files, or Search design owned by Gate 5.
- Recreating rejected perspective/reflection effects.
- Styling unsupported third-party application chrome.

## Completed work
- [x] Retained basic visual inputs and documented their non-authoritative status.
- [x] Project owner approved Gate 2 as the first gate in a sequential Gate 2/3
  batch with a human demonstration checkpoint after each gate.

## Remaining work
- [ ] Confirm the experience scorecard and terminology.
- [ ] Approve the core journey and state matrix.
- [ ] Approve design tokens and component gallery.
- [ ] Approve final core mockups and motion/reduced-motion storyboards.

## Acceptance criteria
- Representative novice journeys are predictable without explanatory narration.
- Every core surface uses the same semantic tokens and shared components.
- All required pointer, keyboard, screen-reader, contrast, scaling, focus, and
  reduced-motion states are specified.
- Beauty, hierarchy, typography, density, and motion pass human review.
- No design implies an independent Overview reconstruction path.
- The interactive prototype makes tiled/floating and pointer-focus settings
  discoverable and shows full-work-area tiling for representative window counts.
- Gate 4 can map each visible behavior to an accepted reference and component.

## Verification plan
- Design token linter -> no raw product color/spacing/type values outside tokens.
- Component/state matrix audit -> every applicable state and input mode covered.
- Journey walkthroughs -> success, interruption, failure, and recovery complete.
- Interactive demonstration -> project owner can exercise configuration,
  tiling, Workspace navigation, and live-Overview behavior and approve or reject
  the result.
- Human visual review -> explicit acceptance of canonical PNGs and motion.

## Evidence
- Not run.

## Decisions and limitations
- Retained mockups are inputs only.
- Settings and chooser design begins in Gate 5 to avoid importing rejected work.

## Delivery strategy
- Working branch: `hdae/2-experience-design-system`
- Intended base: `main`
- Pull request: intended, but creation and publication are not authorized
- Planned commits: approved gate alignment; experience contract and deterministic
  audits; native GTK 4 prototype; canonical references and evidence checkpoint
- Actual commits: pending

## Review policy and outcome
Human demonstration checkpoint confirmed by the project owner on 2026-12-07.
Gate 3 may not begin, and Gate 4 may not implement user-facing behavior, until
the project owner explicitly accepts the runnable interaction prototype and
canonical references.
