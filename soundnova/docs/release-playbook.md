# Release playbook

The release playbook shared by every crafting app lives in novarules:
[`../novarules/release/playbook.md`](../../novarules/release/playbook.md)
(`Gorgogito/NovaApps`). It is the canonical copy; don't duplicate it here.

SoundNova's implementation (`.github/workflows/release.yml`, `packaging/`,
`cargo xtask version`) was copied from DesignNova/PhotoNova and renamed. SoundNova-specific
details are in [releasing.md](releasing.md).
