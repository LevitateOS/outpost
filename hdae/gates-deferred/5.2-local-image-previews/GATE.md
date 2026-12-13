# Local editor image previews

## Source
Deferred from the accepted Gate 5.1 native editor checkpoint on 2026-12-12.

## Goal
Display actual local-image bitmap previews in Document mode without changing
the authoritative Markdown source or enabling implicit network access.

## Approved scope
- Decode supported local images referenced by Markdown.
- Present a bounded derived preview without inserting replacement characters
  into the source buffer.
- Preserve literal source editing, missing-file fallback, and remote-URL denial.
- Add deterministic model, source-integrity, and Rocky interaction evidence.

## Non-goals
- Remote image fetching.
- Rich-document storage or source mutation.
- Blocking Gate 6 isolation and policy work.

## Completed work
- [x] Preserve the accepted Gate 5.1 source-authoritative rendering boundary.
- [x] Defer bitmap preview implementation without blocking Gate 6.

## Remaining work
- [ ] Align exact image formats, bounds, failure presentation, and verification
  before implementation.
- [ ] Implement and verify the approved local-preview path.

## Acceptance criteria
- Supported local bitmap references show a bounded derived preview in Document
  mode without changing the authoritative Markdown bytes.
- Missing, invalid, oversized, unsupported, and remote references fail safely.
- Literal source editing and existing rendering behavior do not regress.

## Verification plan
- Model and source-integrity tests -> source bytes remain authoritative.
- Invalid, missing, oversized, unsupported, and remote fixtures -> exact safe
  fallback with no network request.
- Human Rocky interaction review -> previews and literal editing are clear.

## Evidence
- Not run; the gate is deferred.

## Decisions and limitations
- Return condition: reconsider after Gate 6 reaches its human checkpoint, or
  earlier only by direct project-owner request.
- This gate may not introduce a second document model or implicit network path.

## Delivery strategy
- Working branch: to be selected on reactivation
- Intended base: to be selected on reactivation
- Pull request: not intended while deferred
- Planned commits: model and bounds; rendering; failure and interaction evidence
- Actual commits: none

## Review policy and outcome
Deferred by the project owner when accepting Gate 5.1. No implementation is
authorized by this record; future work remains a human Rocky visual and source-
integrity checkpoint.
