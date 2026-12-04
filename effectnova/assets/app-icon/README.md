# EffectNova app icon

**Creature:** a unicorn, as an engraved head-and-shoulders bust looking out of the tile.

**Style:** an ink engraving portrait in the Nova Apps' owl-template framing (the FilmNova owl):
full-bleed colour field, tight head-and-shoulders crop, the body running off the bottom and right edges.

**Tile:** 512 × 512 viewBox, rounded square `rx=112`, clipped; no border or roundel.

**Palette** (exactly three colours):

| Colour | Hex | Used for |
|---|---|---|
| App colour (EffectNova pink) | `#e0368f` | the full-bleed field |
| Paper | `#efe9dc` | the figure |
| Ink | `#0b0b0c` | line work and contour |

**Provenance:** the project owner drew it in NovaApps (a 2880 px engraving-style image, kept in
novarules at `assets/app-icons/effectnova/source.png`). It was vectorised with novarules
`assets/logo-options/_tools/vectorize_tile.py`, which keys out the field and traces the ink with potrace.
Licence: see [LICENSE.txt](LICENSE.txt) (MIT OR Apache-2.0, like the repo).

## Files

| File | What |
|---|---|
| `effectnova.svg` | master vector, traced at 2048 px (canonical) |
| `effectnova-small.svg` | lighter vector (~350 KB), traced at 1024 px; also the web favicon |
| `effectnova-1024.png` | 1024 px render |
| `effectnova-macos-512.png` | runtime Dock icon on macOS, on Apple's 824/1024 grid |
| `effectnova.icns` | macOS icon (Apple grid) |
| `effectnova.ico` | Windows icon, 16–256 px; embedded in `effectnova.exe` by `apps/effectnova/build.rs` |
| `hicolor/<n>x<n>/apps/io.github.gorgogito.effectnova.png` | Linux icon theme, 16–512 px; the 256 px one is the runtime icon on Windows and Linux |
| `hicolor/scalable/apps/io.github.gorgogito.effectnova.svg` | Linux scalable icon |

App ID: `io.github.gorgogito.effectnova` (Wayland app ID, `packaging/linux/io.github.gorgogito.effectnova.desktop`).

## Regenerate

Copy a new `icon-master.svg` / `icon.svg` from novarules `assets/app-icons/effectnova/` over
`effectnova.svg` / `effectnova-small.svg`, then run `packaging/icons.sh` (needs `resvg`; `iconutil`
on macOS for the `.icns`). Copy `effectnova-small.svg` to `apps/effectnova-web/web/favicon.svg` too.
