# Hardware sleep/wake — first validation

Host 192.168.0.151, ProArt P14 H7407BA, aarch64, NVIDIA RTX Spark N1X.
Installed RPM fe8610f36af5; user authenticated in session 187.

Display sleep: passed. User selected 60 seconds, reported display dark at one
minute and normal wake on input. DRM crtc-0 active changed 1 -> 0 -> 1, with
compositor PID 234975 unchanged. Restored display timeout to 1800 seconds.

System sleep: failed session preservation. User selected AC timeout 60 seconds.
Journal 2026-12-26 UTC:
- 03:49:59.335: session lock started.
- 03:49:59.421: authenticated lock surface mapped.
- 03:50:01: kernel entered s2idle; GPU operation returned EACCES.
- Existing render wrapper attempted CPU fallback during lost DRM access.
- 03:50:31: kernel resumed after user pressed power; DRM state restore EINVAL.
- 03:50:34: compositor exited with PermissionDenied; OLM recorded session-exited
  status 1 and launched a new greeter. No coredump.

User correctly observed login, not the lock screen. Captured diagnostic journal
in /tmp/outpost-hardware-sleep-failure.log. No RTC wakealarm is exposed; user must
wake hardware for subsequent suspend tests. Existing system sleep configuration
has SYSTEMD_SLEEP_FREEZE_USER_SESSIONS=false; not modified by this work.
Restored AC timeout to Never in the logged-out user's preferences to avoid another
unintended one-minute suspend. Battery timeout remains 600 seconds.

Bounded fix: transient io permission/busy/interrupted errors defer scanout recovery
and retain session and GPU resources. Existing one-second scanout retry restores
rendering when DRM returns; unrelated renderer failures retain CPU fallback.
Seven resume scheduling tests and strict release all-target Clippy pass in Rocky
VM. This does not establish hardware recovery: deploy the signed fix and repeat
with the user present, verifying same compositor/session and PAM unlock required.

## Owner retest of fb10ada
Owner reports installed recovery fix now returns to lock screen after wake and
restores the existing Workspace on authentication. This resolves the observed
session-loss reproduction. Owner requested smoothing the visible lock-before-sleep
transition; fade follow-up needs its own hardware visual review.
