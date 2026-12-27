# Login animation frames

Transparent PNG exports of the native `four_square_mark()` and greeter CSS.
Order: top-right, bottom-right, bottom-left, top-left. Do not independently redraw
these assets; regenerate from the shared native widget when its appearance changes.

On the Rocky build VM, build the greeter tests, then run:

```sh
OUTPOST_LOGO_EXPORT_DIR=/tmp/outpost-logo-frames tools/test-login-splash.sh \
  /path/to/outpost_greeter-test-binary startup::asset_tests::export_logo_frames
```

Copy `01.png` through `04.png` into this directory. The executable embeds them;
optional administrator replacements are documented in `docs/MANAGING-OUTPOST.md`.
