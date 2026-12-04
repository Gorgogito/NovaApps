# DesignNova app icon

**A calico cat wearing a polka-dot scarf**, as an engraving-style head-and-shoulders portrait in the
Nova Apps' owl-template framing: a full-bleed colour field, the cat in three-quarter view, its
shoulders running off the bottom edge.

## Palette

Exactly three colours:

| Colour | Hex | Used for |
|---|---|---|
| Ink | `#0b0b0c` | Line work and contour |
| Paper | `#efe9dc` | The figure (the cat and its scarf) |
| DesignNova green (app colour) | `#7bb51c` | The full-bleed background field |

## Geometry

A 512 × 512 viewBox, clipped to a rounded square with `rx=112`. Windows and Linux use the full tile. The
macOS icons (`.icns`, `designnova-macos-512.png`) sit on Apple's grid: an 824/1024 body with a
transparent margin.

## Provenance

The owner drew the cat in NovaApps. The 2880 px drawing, keyed to the three-colour palette, lives
outside this repo in novarules at `assets/app-icons/designnova/source.png`. It was vectorised with
novarules' `assets/logo-options/_tools/vectorize_tile.py`: `designnova.svg` is traced at 2048 px and
`designnova-small.svg` at 1024 px. Design rules: novarules `standards/icon-design.md`.

## Files

| File | Use |
|---|---|
| `designnova.svg` | Canonical artwork (about 680 KB) |
| `designnova-small.svg` | Lighter vector (about 350 KB); also `hicolor/scalable` |
| `designnova-1024.png` | 1024 px render of the full tile |
| `designnova-macos-512.png` | Runtime Dock icon on macOS (embedded by `apps/designnova`) |
| `designnova.icns` | macOS bundle icon (`CFBundleIconFile`) |
| `designnova.ico` | Windows exe icon, 16–256 px (embedded by `apps/designnova/build.rs`) |
| `hicolor/<size>/apps/io.github.gorgogito.designnova.png` | Linux icon theme, 16–512 px; the 256 px one is also the runtime window icon on Windows and Linux |
| `hicolor/scalable/apps/io.github.gorgogito.designnova.svg` | Linux scalable icon |
| `LICENSE.txt` | MIT OR Apache-2.0 |

The app ID is `io.github.gorgogito.designnova`. It's used for the hicolor icon names, the Wayland app ID and
`packaging/linux/io.github.gorgogito.designnova.desktop`.

## Regenerate

Edit `designnova.svg` (or `designnova-small.svg`), then run `packaging/icons.sh`. It needs `resvg`, and
`iconutil` for the `.icns` (macOS only). It packs the `.ico` with `cargo xtask ico`.
