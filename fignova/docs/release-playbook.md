# Release playbook

The release playbook shared by every crafting app lives in novarules:
[`../novarules/release/playbook.md`](../../../novarules/release/playbook.md)
(`Gorgogito/NovaApps`, checked out next to `craft-apps/`; the repository is not public). It is
the canonical copy; don't duplicate it here. Cutting a release step by step:
`novarules/release/cut-a-release.md`.

FigNova copies PhotoNova's reference implementation (`.github/workflows/release.yml`,
`packaging/`, the `xtask version` command) with FigNova's names. FigNova-specific details are in
[releasing.md](releasing.md).
