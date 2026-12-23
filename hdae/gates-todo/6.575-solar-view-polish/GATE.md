# Solar Journey shadow and viewing polish

## Source and approved scope
Owner follow-up on accepted Gate 6.57 and open PR #22. Antialias shadows,
continue departure turns in the viewing direction, and prefer illuminated
planet/moon views. Owner authorizes pushing the verified changes to that PR.
Use existing branch `hdae/6.57-secure-screensavers`, base `main`; no merge.
Keep the accepted gate record unchanged.

## Implementation
- Filter Saturn's shadow on its rings using the projected pixel footprint;
  filter ring-opacity samples for shadows on the planet.
- Choose clearance flanks and camera heading arcs in the current turn direction.
  Cache dated departure geometry; retain direct flights after acquisition.
- Give illuminated orbital angles more viewing time with an integrated positive
  daylight weight. Require daylight context before ending a planet viewing arc.
- Eight-second departure turns preserve the turn-rate bound; flight durations
  remain twenty seconds for planets and six for moons. Adjust lunar exit bridge
  to meet the departure smoothly. No new assets or rendering paths.

## Acceptance and verification
- Fractional, monotonic shadow boundary coverage; inspect native Saturn frames.
- No departure heading reversal across three epochs; continuous velocity/heading,
  bounded turns, collision clearance and direct-flight regression checks.
- Daylight weighting spends a majority of a full orbit on the lit hemisphere;
  preserve single Earth lap, shared oval framing and parent/Sun context.
- Full Rocky tests, strict Clippy, release build, source/binary identity and
  retained-VM deployment before pushing. Final subjective review remains with
  the owner; no claim of sustained FPS or perpetual daylight at all geometries.

## Checkpoint
Active skill `.agents/skills/hdae-development/SKILL.md`; reload after context
shifts. Host native Saturn frames inspected at 700/712/728 seconds. Initial
checks caught turn-rate and lunar exit-join regressions; corrected before final
verification.

## Final evidence
- Host: 76 renderer tests passed; one manual probe excluded. Native Saturn
  frames at 700/712/728 seconds inspected; sampled render costs 13.8–21.8ms.
- Rocky release tests: 215 passed, zero failed, three manual probes excluded.
  Strict Clippy and release build passed. Logs: `/tmp/polish-final-tests.log`,
  `/tmp/polish-clippy.log`, `/tmp/polish-build.log` in retained VM.
- Host and guest source SHA-256 match. Installed, release and running executable
  match `b2d16d8f05d3568860e79d16fc9e0c763855cb19636ace0298674af7d314feab`.
  OLM restarted successfully in the retained VM.
- Automated checks passed; deployed for owner visual review and included in
  authorized PR #22 update. No merge or gate closure.
