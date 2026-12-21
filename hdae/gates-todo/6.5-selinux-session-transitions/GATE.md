# SELinux session transitions

## Source
Deferred from Gate 6 when policy-transparent inherited SELinux context was
selected as the initial contract. Reactivated by the project owner on
2026-12-20 after accepting Gate 6.97, with explicit targeted, full-MLS,
RHEL 10 DISA STIG, and RHEL 10 DISA STIG with GUI coverage.

## Goal
Run OLM, its unprivileged greeter, authenticated Outpost sessions, and Workspace
children correctly under SELinux targeted and full MLS policies and under
disposable RHEL 10 STIG-hardened environments, without Outpost owning
organizational labels, weakening policy, or claiming whole-system compliance.

## Approved scope
- Ship auditable SELinux reference-policy source and packaging inputs for the
  minimum OLM, greeter, authenticated-session, and privileged-helper domains
  required by the installed architecture. Policy installation remains an
  administrator/package transaction, never a runtime response to AVC denials.
- Integrate PAM SELinux session setup and teardown in the authenticated login
  lifecycle, using OS/administrator SELinux user mappings, roles, types, levels,
  and categories rather than allocating Outpost labels.
- Support inherited administrator defaults and optional validated named
  transition configuration without shell interpretation or user-controlled
  policy paths.
- Fail closed when an assigned context is missing, invalid, unavailable, or
  denied; never fall back to permissive mode or a more privileged context.
- Report the effective policy, process context, requested transition source,
  and generic failure class without exposing credentials or sensitive policy
  details to the greeter.
- Verify the complete login, logout, cancellation, denial, restart, recovery,
  Workspace, and network-broker paths with SELinux targeted enforcing.
- Verify the same lifecycle under a disposable Rocky Linux 10 full MLS policy
  with administrator-provided user mappings and levels.
- Create disposable hardened VM clones using the minor-release-matched RHEL 10
  SCAP Security Guide `stig` and `stig_gui` profiles; run post-remediation SCAP
  scans and the full OLM lifecycle without changing the retained review VM.
- Exercise STIG-relevant PAM account lockout, audit, password, session,
  filesystem, service-hardening, and reboot behavior that can affect OLM.
- Retain AVC, audit, OLM journal, SCAP ARF/results/report, serial, QEMU, and exit
  evidence for every matrix member.

## Non-goals
- Runtime allow rules, relabeling organizational data, or permissive fallback.
- Outpost-defined classification levels or categories.
- Treating a Workspace as an MLS level or using a user namespace as a security
  label substitute.
- Automatically remediating or changing the retained Gate 6.97 review VM.
- Claiming that a passing Outpost matrix makes the complete operating system
  STIG compliant; unrelated residual SCAP findings remain operating-system or
  deployment evidence.
- RHEL/Rocky releases other than the current Rocky Linux 10.3 AArch64 QEMU
  target, multi-seat, or multi-display qualification.
- Pushing, opening, merging, or closing a pull request without separate
  authorization.

## Completed work
- [x] Establish policy-transparent inheritance and effective-context reporting
  in Gate 6.
- [x] Confirm the retained VM runs targeted enforcing with no current AVC
  denials and identify that OLM/greeter currently inherit
  `unconfined_service_t`, which is insufficient hardened evidence.
- [x] Confirm RHEL 10.3 provides `stig` and `stig_gui` profiles and that the
  installed Rocky VM does not yet contain OpenSCAP/SSG content.
- [x] Accept Gate 6.97 and create the dedicated
  `hdae/6.5-selinux-stig-login` branch stacked on its accepted head.
- [x] Establish the targeted-policy confinement contract on a disposable Rocky
  10.3 VM: OLM and its greeter reuse the distribution `xdm_t` domain, PAM owns
  the administrator-mapped user transition, and Outpost adds no allow rules.
- [x] Add root-owned, bounded optional SELinux role/level/current-range
  requests with strict syntax, mutual-exclusion checks, generic failure, and no
  user-controlled policy path or shell interpretation.

## Remaining work
- [x] Record the exact targeted/MLS type, role, user-mapping, PAM-order, policy
  packaging, and fail-closed contract with deterministic tests.
- [x] Implement the minimum administrator-installed policy and PAM/OLM
  integration without runtime policy mutation.
- [x] Add disposable targeted, full-MLS, `stig`, and `stig_gui` QEMU matrix
  tooling with retained audit/SCAP evidence.
- [x] Pass unit, contract, strict Clippy, targeted, MLS, STIG, denial, recovery,
  reboot, and regression matrices.
- [x] Deploy the exact passing security build to an appropriate disposable VM
  and present the gate for project-owner review.

## Acceptance criteria
- The OS and organization remain authoritative for roles, types, levels, and
  categories.
- Missing, invalid, unavailable, or denied transitions fail closed without
  relabeling or permissive fallback.
- Effective context and policy source are truthful and attributable.
- OLM and its greeter do not rely on `unconfined_service_t` in the qualified
  targeted or MLS matrices; every privileged permission is explicit and
  justified by the existing lifecycle boundary.
- PAM establishes and closes the administrator-assigned SELinux context in the
  same bounded login lifecycle as credentials and logind ownership. A child
  cannot start before successful context setup or outlive context/session
  teardown.
- Targeted enforcing completes valid login, session startup, Workspace launch,
  logout, and clean greeter return with zero unexpected AVC/USER_AVC denials.
- A disposable full-MLS-policy boot completes the same matrix at an
  administrator-mapped level, and a disallowed level/context is generically
  denied without starting a graphical session.
- Disposable RHEL 10.3 `stig` and `stig_gui` remediated clones boot to OLM,
  accept an eligible account, enforce PAM lockout/audit policy, start the
  correctly owned desktop, exercise a Workspace, log out, recover from a
  forced child failure, and reboot to a usable greeter.
- Post-remediation SCAP scans and Outpost tests retain exact profile/content
  versions and distinguish Outpost regressions from unrelated residual system
  findings; no whole-system compliance claim is inferred.
- Credentials, PAM data, selected contexts, and audit evidence remain bounded,
  secret-free, and attributable across denial and recovery.
- Existing OLM, compositor, Shell, Workspace, application, architecture, and
  QEMU contracts remain green.

## Verification plan
- Policy-source build/lint and deterministic contract tests -> only declared
  domains, files, transitions, capabilities, and administrator inputs exist.
- PAM/OLM unit and Linux integration tests -> context open/close ordering,
  inherited and named mappings, generic denial, cleanup, and secret handling.
- Targeted-enforcing QEMU matrix plus `ausearch -m AVC,USER_AVC` -> exact
  contexts, complete lifecycle, and zero unexpected denials.
- Full-MLS QEMU matrix -> exact mapped role/type/level, allowed login, denied
  level/context, Workspace lifecycle, logout, restart, and recovery.
- Minor-release-matched OpenSCAP remediation and rescan for `stig` and
  `stig_gui` on separate disposable clones -> retained ARF/results/reports,
  documented residuals, and passing OLM lifecycle after reboot.
- PAM lockout, password-expiry, audit, filesystem-mount, service-hardening,
  failure-injection, and reboot probes -> bounded behavior under hardened state.
- Existing host and Rocky component suites, strict Clippy, formatting,
  architecture, and QEMU harness contracts -> no regression.
- Human QEMU review -> targeted, MLS, STIG login, failure, and recovery states
  are visible and understandable.

## Evidence
- Gate 6 targeted-enforcing evidence records the inherited session context and
  proves trusted root policy can require an SELinux policy name.
- Retained Gate 6.97 VM baseline on 2026-12-20 -> SELinux targeted enforcing,
  policy MLS support enabled, no boot AVC/USER_AVC records, and OLM/greeter
  inherited `system_u:system_r:unconfined_service_t:s0`. Installed packages
  include the targeted policy but not OpenSCAP, SCAP Security Guide, or the full
  MLS policy.
- Disposable targeted baseline on 2026-12-20 -> assigning `xdm_exec_t`,
  `xdm_var_run_t`, and `xdm_var_lib_t` transitioned OLM and its greeter from
  `unconfined_service_t` to `xdm_t`. The first authentication attempt exposed
  Rocky's standard `chkpwd_t` requirement for `CAP_DAC_READ_SEARCH` against a
  mode-000 `/etc/shadow`; adding that capability to OLM's existing bounded set
  allowed authentication without a custom allow rule. With `pam_selinux.so
  close` first and `pam_selinux.so open env_params` last in the session stack,
  the administrator default mapping transitioned the compositor, Shell,
  Workspace supervisor, and network broker to
  `unconfined_u:unconfined_r:unconfined_t:s0-s0:c0.c1023`. OLM and its greeter
  remained `system_u:system_r:xdm_t:s0-s0:c0.c1023`; no new AVC or USER_AVC
  denial was present after the corrected login.
- Disposable targeted final matrix on 2026-12-20 -> evidence directory
  `.cache/outpost-qemu/security-evidence/20261220-targeted-exact-head` records
  targeted enforcing, the complete login/Workspace/logout/greeter lifecycle,
  recovery, and zero unexpected AVC/USER_AVC denials.
- Disposable full-MLS final matrix on 2026-12-20 -> evidence directory
  `.cache/outpost-qemu/security-evidence/20261220-mls-signull-final` records a
  successful administrator-mapped session, complete lifecycle and recovery,
  and fail-closed rejection of an unavailable level. The only Outpost policy
  addition discovered by the audit evidence is `xdm_t` permission to probe
  session-process existence with `signull`; signal delivery remains denied.
- Disposable `stig` and `stig_gui` final matrices on 2026-12-20 -> evidence
  directories
  `.cache/outpost-qemu/security-evidence/20261220-stig-graphical-boot` and
  `.cache/outpost-qemu/security-evidence/20261220-stig-gui-final` retain the
  OpenSCAP inputs and post-remediation outputs plus password-expiry, PAM
  lockout, audit, filesystem, service-hardening, login, Workspace, logout,
  forced-child recovery, and reboot probes. Both matrices returned to a usable
  OLM greeter and passed.
- Qualified package versions were OpenSCAP `1:1.4.6-1.el10_3`, SCAP Security
  Guide `0.1.83-1.el10_3.rocky.0.1`, and MLS policy
  `42.1.27-2.el10_3.2` on Rocky Linux 10.3 AArch64.
- Final Rocky regression on the branch head passed the production setuid
  Workspace namespace probe, architecture 6/6, compositor 100/100, Shell
  41/41, OLM 18/18, Greeter 3/3, formatting, and strict Clippy. Core, tokens,
  platform, and Workspace unit and strict-Clippy suites also passed. Host
  editor, Minesweeper, Pinball, architecture, experience, OLM, Greeter, and
  QEMU harness checks passed before the clean Rocky run.
- Current `origin/main` `04684fe` was merged after that matrix to include PR
  #17, Solitaire, and the merged game/statistics fixes. Post-merge host checks
  passed Solitaire 44/44, Minesweeper 18/18, Shell 44/44, OLM 14/14, Greeter
  3/3, architecture 6/6, strict Clippy, formatting, and the QEMU harness
  contract. Pinball passed 49 tests with two ignored probes, while
  `open_bank_feeds_the_side_bat_and_returns_to_the_inlane` reproducibly failed
  its `8 playable feeds` assertion. The Pinball files are unchanged from
  `origin/main`, so the upstream-main failure is recorded rather than repaired
  within this security gate.

## Decisions and limitations
- The project owner directly reactivated this gate on 2026-12-20 and selected
  both RHEL 10 `stig` and `stig_gui` as the initial hardened baselines.
- Targeted policy reporting “MLS enabled” does not qualify the full MLS matrix;
  a separate disposable boot with the `mls` policy is mandatory.
- OpenSCAP remediation is consequential and lacks automatic rollback. It runs
  only on disposable clones; the accepted Gate 6.97 review VM remains intact.
- Outpost may ship policy source and packaging inputs, but installation and
  organizational label assignment remain administrator/package authority.
- Rocky's existing display-manager policy is sufficient for the targeted
  baseline. Outpost therefore ships auditable file-context integration and PAM
  configuration rather than a redundant custom domain or generated allow rule.
- The exact targeted build accepted the default administrator mapping and
  started the desktop in `unconfined_t`. A syntactically valid but unavailable
  `Role=missing_r` request authenticated the credential but failed before an
  active desktop record or user compositor appeared, then returned to an
  `xdm_t` greeter. A malformed `Role=staff_r;bad` configuration prevented OLM
  from starting. The startup path now removes any preserved manager socket
  before trusted-configuration validation so a failed configuration cannot
  leave a stale endpoint that appears usable.
- SCAP remediation changes the system default to `multi-user.target`. The
  disposable harness retains the post-remediation scan first, then explicitly
  restores the product's `graphical.target` boot contract before lifecycle and
  reboot testing.
- The disposable STIG build is not RPM-installed, so the harness adds the
  copied test binaries to `fapolicyd` trust. A packaged deployment instead uses
  the package manager trust database.
- Passing Outpost lifecycle probes do not claim complete-system STIG
  compliance. Residual SCAP findings remain deployment evidence outside this
  gate's product scope.
- The host foundation aggregate still reports the pre-existing open Gate 5.6
  record without a `## Source` heading. That unrelated gate-layout failure was
  not changed as part of Gate 6.5.
- The security matrices predate the `04684fe` main merge. A refreshed targeted
  lifecycle is required before final Gate 6.5 review because main changed the
  compositor and Shell, even though it did not alter the OLM, Greeter, PAM, or
  SELinux policy sources.

## Delivery strategy
- Working branch: `hdae/6.5-selinux-stig-login`
- Intended base: accepted Gate 6.97 head `0d0fc3d`, updated by merging current
  `origin/main` `04684fe` after PR #17 added Solitaire and game fixes
- Pull request: [#18](https://github.com/gmkurtzer/outpost/pull/18), published
  after explicit project-owner authorization
- Planned commits: reactivated gate and security contract; SELinux policy and
  PAM lifecycle; targeted/MLS harness; STIG disposable-matrix harness; verified
  corrections; final evidence
- Actual commits: `094c3ed` through `5e54dc4`, covering the administrator-owned
  SELinux contract and policy source, PAM lifecycle, targeted/MLS/STIG matrix
  harness, hardened audit collection, fail-closed corrections, and regression
  assertions; `4e2c3ac` records final security evidence; and `e9b37ac` merges
  current main with Solitaire and the game fixes before publication.

## Review policy and outcome
Human checkpoint. The complete targeted, full-MLS, `stig`, and `stig_gui`
batch and final Rocky regression are complete. Stop for project-owner review
of the retained login, denial, recovery, reboot, residual-finding, and
documentation evidence. Gate closure and publication remain separate explicit
decisions.
