# Contributing to Outpost

The best way to contribute to Outpost is to open an issue or request for
enhancement before writing code. Describe the problem, the desired observable
behavior, relevant constraints, and how success can be demonstrated.

Issues and RFEs let maintainers align product intent, architecture, security,
user experience, packaging, and validation before implementation begins. An
unsolicited pull request often takes more maintainer time to understand and
validate than a well-scoped issue, even when the code is good. Please coordinate
before preparing a substantial patch.

Small fixes and previously agreed work may be submitted as focused pull
requests. Keep unrelated changes separate and include deterministic tests plus
the commands and runtime evidence used for verification.

For setup and commands, see [Developing Outpost](docs/DEVELOPING-OUTPOST.md)
and [Building Outpost RPMs](packaging/README.md). Run `make help` from the
repository root for the packaging targets.

All commits must include a Developer Certificate of Origin sign-off:

```sh
git commit -s
```

By contributing, you agree that your contribution is licensed under the
Apache License, Version 2.0, as described in [`LICENSE`](LICENSE).
