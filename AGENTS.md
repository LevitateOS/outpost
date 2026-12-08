<!-- hdae:context-recovery:start -->
## HDAE context recovery

For every task that uses HDAE, and after any context compaction, reset, resume,
or handoff, read `.agents/skills/hdae-development/SKILL.md` completely before
continuing. Then read its required references and `hdae/PROJECT.md`,
`hdae/ARCHITECTURE.md`, `hdae/PLAN.md`, `hdae/STATUS.md`, and the active gate.
Do not rely on chat history as the project record.
<!-- hdae:context-recovery:end -->

## Project rules

- Keep the implementation native, small, and dependency-light.
- Never introduce a second rendering, preview, hit-testing, or design-token path.
- Do not patch upstream packages for product behavior.
- Do not copy implementation code from the legacy desktop.
- Add deterministic tests with every behavior.
- Commit coherent work with `git commit -s`.
- Never push, merge, close, release, or publish without explicit authorization.
