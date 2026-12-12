# Local editor image previews

## Source
Deferred from the accepted Gate 5.1 native editor checkpoint on 2026-12-12.

## Goal
Display actual local-image bitmap previews in Document mode without changing
the authoritative Markdown source or enabling implicit network access.

## Deferred scope
- Decode supported local images referenced by Markdown.
- Present a bounded derived preview without inserting replacement characters
  into the source buffer.
- Preserve literal source editing, missing-file fallback, and remote-URL denial.
- Add deterministic model, source-integrity, and Rocky interaction evidence.

## Non-goals
- Remote image fetching.
- Rich-document storage or source mutation.
- Blocking Gate 6 isolation and policy work.

## Return condition
Reconsider after Gate 6 reaches its human checkpoint, or earlier only by direct
project-owner request.

## Status
Deferred by the project owner when accepting Gate 5.1. No implementation is
authorized by this record.
