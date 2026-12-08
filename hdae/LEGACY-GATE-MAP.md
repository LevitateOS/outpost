# Legacy gate consolidation

This is the complete disposition of the legacy HDAE ledger reviewed during the
restart. Legacy acceptance remains historical evidence; it does not cause a new
gate to pass. Rejected implementation paths, patches, and runtime code are not
carried forward.

| Legacy gate | Legacy lifecycle | New gate | Disposition |
|---|---|---:|---|
| 1 Project foundation | done | 1 | Re-established cleanly; no implementation inherited. |
| 2 Rocky QEMU lab | done | 1 | Reuse requirements and provenance concepts; rebuild tooling cleanly. |
| 3 Language architecture | done | 3 | Re-evaluate current pristine upstream stack and record fresh evidence. |
| 4 Experience foundation | done | 2 | Preserve product principles and measurable experience review. |
| 5 Desktop concepts | done | 2 | Retain only the basic visual references moved into `design/`. |
| 6 Interactive prototype | deferred | 2 | Replace with focused interactive journey prototypes where uncertainty warrants. |
| 7 Architecture feasibility | done | 3 | Re-run against the new single-scene architecture and budgets. |
| 8 Shell foundation design | done | 2 | Consolidate into the shared design system and core journeys. |
| 9 Shell implementation | done | 4 | Rewrite; no production code inherited. |
| 9.1 Shell conformance | done | 4 | Convert lessons into automated and human conformance checks. |
| 9.2 Interaction usability | done | 4 | Preserve required behavior, not the corrective code paths. |
| 9.3 Desktop Field design | done | 2 | Retain composition references; reject reconstructed/perspective preview architecture. |
| 9.4 Desktop Field implementation | done | 4 | Replace with the one-framebuffer Overview contract. |
| 9.4.1 Field visual conformance | deferred | 2 | Preserve as rejected historical direction only. |
| 9.4.2 Floating overview | done | 4 | Preserve truthful full-Workspace intent; reimplement from the authoritative framebuffer. |
| 9.4.3 Runtime simplification | done | 3, 4 | Its simplicity lesson becomes an architecture invariant and runtime criterion. |
| 9.44 Workspace isolation design | done | 6 | Consolidate Workspace/application authority with policy and agents. |
| 9.45 Shell polish design | todo | 2 | Restart visual system from tokens/components; settings mockups excluded. |
| 9.46 Workspace foundation implementation | todo | 4, 6 | Split rendering/input into Gate 4 and process/policy isolation into Gate 6. |
| 9.461 Authoritative framebuffers | todo | 3, 4 | Make one scene/framebuffer a feasibility proof and runtime invariant, not a corrective patch. |
| 9.47 Shell polish implementation | todo | 4 | Implement only after Gate 2 acceptance. |
| 9.5 Hardware performance | todo | 8 | Final hardware qualification, with budgets established earlier in Gate 3. |
| 9.25 Multi-monitor design | deferred | 8 | Return only after the single-display core passes and representative hardware exists. |
| 10 Core workflows design | todo | 5 | Consolidated with platform workflow design. |
| 11 Core workflows implementation | todo | 5 | Implement after the Gate 5 design checkpoint. |
| 12 App/settings/extension design | todo | 5 | Redesign through the shared design system; no old settings mockups retained. |
| 13 App/extension platform | todo | 5 | One platform gate for portals, notifications, extensions, and accessibility. |
| 14 Agent trust design | todo | 6 | Consolidated with capabilities and policy. |
| 15 Agent foundation | todo | 6 | Implement only after authority and off-state acceptance. |
| 16 Personal/managed policy design | todo | 6 | One effective-policy model with visible authority. |
| 17 Policy/security management | todo | 6 | Shared enforcement, audit, revocation, and recovery. |
| 18 System care design | todo | 7, 7.3 | Experience, health, diagnostics, safe mode, and recovery are separate checkpoints. |
| 19 System care implementation | todo | 7.1, 7.2 | Narrow broker proof precedes update and rollback implementation. |
| 20 Distribution/recovery design | todo | 7, 7.2, 7.3, 7.4 | Experience, update/rollback, recovery, and reproducible distribution have independent demonstrations. |
| 21 Rocky integrated alpha | todo | 8 | Final integration, hardware, reproducibility, and release-readiness evidence. |

## Coverage audit

- **Functional and failure behavior:** Gates 4 through 8.
- **Design and accessibility:** Gates 2, 4, and 5.
- **Architecture, performance, and compatibility:** Gates 3, 4, and 8.
- **Security, privacy, agents, and management:** Gate 6.
- **Operations, maintenance, recovery, and distribution:** Gates 7 through 7.4
  and Gate 8.
- **Migration:** legacy code migration is not applicable; the restart imports
  only selected design assets. User-data migration is designed before Gate 8.
- **Deferred multi-monitor:** retained explicitly in Gate 8 rather than lost.

No legacy gate is orphaned. Where one old gate crossed independent boundaries,
the table names both new owners.
