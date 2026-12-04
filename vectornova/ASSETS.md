# Asset attribution

Every non-code asset in this repository (icons, images, fonts, example art, colour profiles, presets) is listed here with its author, source and licence. `cargo xtask assets` (part of `cargo xtask ci`) fails if an asset file is missing from this table.

**Policy (mandatory):** VectorNova contains **no Adobe iconography, images, artwork, presets, swatch/brush/symbol/pattern libraries or ICC profiles**. Every asset is either original work by VectorNova contributors, or third-party material under an open licence (OSI open source, public domain / CC0, or Creative Commons that allows redistribution), and it is attributed below. Screenshots of Adobe software are never committed. The one exception is the NovaApps name, wordmark and logos in `docs/brand/`: NovaApps trademarks, not open source, usable only under [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt).

Generated-in-code art is original and has no file to list. This covers the default swatches, brushes, symbols, patterns, graphic styles, image-trace presets and the vector tool cursors (`crates/ui-egui/src/cursors.rs`).

**Font files are never committed here.** Fonts shared by the Nova Apps live in [Gorgogito/NovaApps](https://github.com/Gorgogito/NovaApps) (rules: novarules [`standards/fonts.md`](https://github.com/Gorgogito/NovaApps/blob/main/standards/fonts.md)). The small Latin UI/document fonts below predate that rule and stay.

**Optional build input: nova-fonts.** Builds made with `NOVA_FONTS_DIR=<nova-fonts checkout>` (all official releases) embed the Japanese fonts listed in its [`ATTRIBUTION.md`](https://github.com/Gorgogito/NovaApps/blob/main/nova-fonts/ATTRIBUTION.md): BIZ UDPGothic Regular and Bold, Shippori Mincho Regular and BIZ UDMincho Regular (web builds: BIZ UDPGothic Regular only), all under the SIL Open Font License 1.1. They are not files in this repository; release packages carry each one's `OFL-<family>.txt`. Builds without `NOVA_FONTS_DIR` embed none of them.

| Asset | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `docs/brand/novaapps-logo-white.png` | NovaApps team (project owner) | https://github.com/Gorgogito/NovaApps/ | NovaApps trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/novaapps-logo-white.svg` | NovaApps team (project owner) | https://github.com/Gorgogito/NovaApps/ | NovaApps trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/novaapps-logo.png` | NovaApps team (project owner) | https://github.com/Gorgogito/NovaApps/ | NovaApps trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/novaapps-logo.svg` | NovaApps team (project owner) | https://github.com/Gorgogito/NovaApps/ | NovaApps trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/novaapps-mark-black.png` | NovaApps team (project owner) | https://github.com/Gorgogito/NovaApps/ | NovaApps trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/novaapps-mark-black.svg` | NovaApps team (project owner) | https://github.com/Gorgogito/NovaApps/ | NovaApps trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/novaapps-mark.png` | NovaApps team (project owner) | https://github.com/Gorgogito/NovaApps/ | NovaApps trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/novaapps-mark.svg` | NovaApps team (project owner) | https://github.com/Gorgogito/NovaApps/ | NovaApps trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `assets/app-icon/LICENSE.txt` | (licence/readme text) | VectorNova | MIT OR Apache-2.0 |  |
| `assets/app-icon/README.md` | (licence/readme text) | VectorNova | MIT OR Apache-2.0 |  |
| `assets/app-icon/hicolor/128x128/apps/io.github.gorgogito.vectornova.png` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/16x16/apps/io.github.gorgogito.vectornova.png` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/24x24/apps/io.github.gorgogito.vectornova.png` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/256x256/apps/io.github.gorgogito.vectornova.png` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/32x32/apps/io.github.gorgogito.vectornova.png` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/48x48/apps/io.github.gorgogito.vectornova.png` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/512x512/apps/io.github.gorgogito.vectornova.png` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/64x64/apps/io.github.gorgogito.vectornova.png` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/scalable/apps/io.github.gorgogito.vectornova.svg` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/vectornova-1024.png` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/vectornova-macos-512.png` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/vectornova-small.svg` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/vectornova.icns` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/vectornova.ico` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/vectornova.svg` | Project owner (NovaApps team) | Original artwork drawn in NovaApps for VectorNova, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `packaging/macos/dmg/background.svg` | Xus Badia (contributed in #493) | Original artwork for VectorNova's DMG window; links the app icon `assets/app-icon/vectornova-small.svg` | MIT OR Apache-2.0 (licensed by the contributor under the project licence) | DMG background source. Text in Inter and JetBrains Mono (OFL-1.1, `assets/fonts`), not embedded; paper grain generated by an SVG `feTurbulence` filter |
| `packaging/macos/dmg/background.tiff` | Xus Badia (contributed in #493) | Rendered from `packaging/macos/dmg/background.svg` by `packaging/macos/dmg/generate.py` | MIT OR Apache-2.0 | 1x + 2x DMG background; includes the app icon (see its rows), text rendered from OFL-1.1 fonts and LittleCMS's built-in sRGB profile ("No copyright, use freely") |
| `packaging/macos/dmg/DS_Store` | Xus Badia (layout, #493) | Written by `packaging/macos/dmg/generate.py` | MIT OR Apache-2.0 | Finder view settings for the DMG (window, icon size and positions, background alias); no machine data |
| `assets/fonts/Inter-Medium.ttf` | Rasmus Andersson / The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/Inter-Regular.ttf` | Rasmus Andersson / The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/Inter-SemiBold.ttf` | Rasmus Andersson / The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/JetBrainsMono-Regular.ttf` | The JetBrains Mono Project Authors | https://github.com/JetBrains/JetBrainsMono | OFL-1.1 (`assets/fonts/OFL-JetBrainsMono.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/SourceSans3-Bold.ttf` | Paul D. Hunt / Adobe (released as open source) | https://github.com/adobe-fonts/source-sans | OFL-1.1 (`assets/fonts/OFL-SourceSans3.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/SourceSans3-It.ttf` | Paul D. Hunt / Adobe (released as open source) | https://github.com/adobe-fonts/source-sans | OFL-1.1 (`assets/fonts/OFL-SourceSans3.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/SourceSans3-Regular.ttf` | Paul D. Hunt / Adobe (released as open source) | https://github.com/adobe-fonts/source-sans | OFL-1.1 (`assets/fonts/OFL-SourceSans3.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/SourceSans3-Semibold.ttf` | Paul D. Hunt / Adobe (released as open source) | https://github.com/adobe-fonts/source-sans | OFL-1.1 (`assets/fonts/OFL-SourceSans3.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/SourceSerif4-Regular.ttf` | Frank Grießhammer / Adobe (released as open source) | https://github.com/adobe-fonts/source-serif | OFL-1.1 (`assets/fonts/OFL-SourceSerif4.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/OFL-Inter.txt` | (licence text) | upstream project | — |  |
| `assets/fonts/OFL-JetBrainsMono.txt` | (licence text) | upstream project | — |  |
| `assets/fonts/OFL-SourceSans3.txt` | (licence text) | upstream project | — |  |
| `assets/fonts/OFL-SourceSerif4.txt` | (licence text) | upstream project | — |  |
| `assets/icons/LICENSE-lucide.txt` | (licence text) | upstream project | — |  |
| `assets/icons/align-center-horizontal.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-center-vertical.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-end-horizontal.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-end-vertical.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-horizontal-justify-center.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-horizontal-justify-end.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-horizontal-justify-start.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-start-horizontal.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-start-vertical.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-vertical-justify-center.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-vertical-justify-end.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-vertical-justify-start.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/arrow-left-right.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/arrow-up-down.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/blend.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/brush.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chart-column.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chevron-down.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chevron-left.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chevron-right.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chevrons-left.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chevrons-right.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/circle.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/clipboard-paste.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/cloud.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/combine.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/copy.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/dc-actions.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-bottom.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-center.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-hcenter.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-left.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-right.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-top.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-vcenter.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-align.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-alignto-artboard.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-alignto-key.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-alignto-selection.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-anchor.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-anchor-smooth.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-appearance.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arc.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arrow-down.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arrow-extend.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arrow-fill.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 | The Selection and Direct Selection arrows' fill, painted black or white under their outline |
| `assets/icons/dc-arrow-tip.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arrow-up.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-artboard-options.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-artboards.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-blend.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-bloat.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-cap-butt.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-cap-round.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-cap-square.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-center-hide.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-center-show.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-clear.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-color-guide.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-crystallize.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-cube.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dash-align.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dash-exact.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dimension.svg` | Osama Amin | Original work, drawn for VectorNova: a dimension line with arrowheads between two extension lines | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dir-off.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dir-on.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-direct.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-bottom.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-hcenter.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-hspace.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-left.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-right.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-top.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-vcenter.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-vspace.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-draw-behind.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-draw-inside.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-draw-normal.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-ellipse.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-fill-none.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-filter.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-flare.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-folder.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-free-transform.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-fx.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-gamut.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-freeform.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-linear.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-radial.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-stroke-across.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-stroke-along.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-stroke-within.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-gradient.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graphic-styles.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grid-view.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-group-select.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-join-bevel.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-join-miter.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-join-round.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-join.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-knife.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-line-cut.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-line.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-list-view.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-live-bucket.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-live-select.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-mask-none.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-measure.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-mesh.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-mirror-cut.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-new-fill.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-new-item.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-new-stroke.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-options.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-center.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-justify-all.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-justify-center.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-justify-left.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-justify-right.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-left.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-ltr.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-right.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-rtl.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-path-eraser.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pathfinder.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-perspective.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-crop.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-divide.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-exclude.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-intersect.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-merge.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-minus-back.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-minus-front.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-outline.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-trim.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-unite.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-place-symbol.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-polar-grid.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-polygon.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pucker.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-puppet.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rearrange.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rect-cut.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rect-grid.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-reference-point.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-remove-brush.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-reshape.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-reverse.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rotate-view.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rounded-rect.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rule-evenodd.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rule-nonzero.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-scallop.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-screen-mode.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-selection.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-shape-builder.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-shear.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-smooth.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-stroke-center.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-stroke-inside.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-stroke-outside.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-stroke.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-swap.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-swatch-kinds.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-symbol-sprayer.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-touch-type.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-transform-panel.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-transparency.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-twirl.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-type-area.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-type-path.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-type-vertical.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-width-profile.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-width.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-wrinkle.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-zoom-large.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/dc-zoom-small.svg` | VectorNova contributors | Original work, drawn for VectorNova | MIT OR Apache-2.0 |  |
| `assets/icons/ellipsis.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/eraser.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/eye-off.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/eye.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/file-plus.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/flip-horizontal-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/flip-vertical-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/folder-open.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/frame.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/grid-3x3.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/group.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/hand.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/hexagon.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/history.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/house.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/image.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/info.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/lasso.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/layers.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/layout-grid.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/library.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/link-2-off.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/link.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/external-link.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) | Help → app page link |
| `assets/icons/git-branch.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Help → GitHub link |
| `assets/icons/globe.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Help → website link |
| `assets/icons/message-circle.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Discord button and Help → Discord link |
| `assets/icons/lock-open.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/lock.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/map.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/maximize-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/menu.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/minus.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/monitor.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/move-diagonal-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/move.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/paint-bucket.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/paintbrush.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/palette.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/pen-tool.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/pen-tool-add.svg` | Lucide Icons and Contributors; badge by VectorNova contributors | https://lucide.dev (lucide-static v1.49.0 `pen-tool`; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Lucide's pen-tool with a plus badge |
| `assets/icons/pen-tool-delete.svg` | Lucide Icons and Contributors; badge by VectorNova contributors | https://lucide.dev (lucide-static v1.49.0 `pen-tool`; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Lucide's pen-tool with a minus badge |
| `assets/icons/pencil.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/pilcrow.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/pin.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/pipette.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/plus.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/printer.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/redo-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/rotate-3d.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/rotate-ccw.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/rotate-cw.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/ruler.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/save.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/scaling.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/scissors.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/search.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/settings.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/shapes.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/share-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/slice.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/sparkles.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/spline-pointer.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/spline.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/spray-can.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/square-dashed.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/square.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/squares-exclude.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/squares-intersect.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/squares-subtract.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/squares-unite.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/squircle.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/star.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/sun.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/swatch-book.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/text-cursor-input.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/tornado.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/trash-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/triangle.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/type.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/undo-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/ungroup.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/wand-sparkles.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/waves.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/x.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/zoom-in.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `docs/images/dusk-poster.png` | VectorNova contributors | Rendered by VectorNova from `examples/dusk-poster.vectornova` | MIT OR Apache-2.0 |  |
| `examples/dusk-poster.vectornova` | VectorNova contributors | Original artwork built through the VectorNova command API | MIT OR Apache-2.0 |  |
| `examples/dusk-poster.svg` | VectorNova contributors | SVG export of the above | MIT OR Apache-2.0 |  |
| `docs/images/shot-1-neon.png` | VectorNova contributors | Screenshot of VectorNova itself (VectorNova/Lucide UI icons only), editing `examples/neon-drive.vectornova` | MIT OR Apache-2.0 |  |
| `docs/images/shot-2-ribbons.png` | VectorNova contributors | Screenshot of VectorNova itself, editing `examples/ribbons.vectornova` | MIT OR Apache-2.0 |  |
| `docs/images/shot-3-sheet.png` | VectorNova contributors | Screenshot of VectorNova itself, editing `examples/feature-sheet.vectornova` | MIT OR Apache-2.0 |  |
| `docs/images/shot-4-bezier.png` | VectorNova contributors | Screenshot of VectorNova itself, editing `examples/feature-sheet.vectornova` | MIT OR Apache-2.0 |  |
| `docs/images/shot-5-perspective.png` | VectorNova contributors | Screenshot of VectorNova itself, editing `examples/perspective-city.vectornova` | MIT OR Apache-2.0 |  |
| `docs/images/shot-6-revolve.png` | VectorNova contributors | Screenshot of VectorNova itself, editing `examples/still-life.vectornova` | MIT OR Apache-2.0 |  |
| `docs/images/shot-7-dimensions.png` | VectorNova contributors | Screenshot of VectorNova itself, editing `examples/bracket-drawing.vectornova` | MIT OR Apache-2.0 |  |
| `docs/images/art-still-life.png` | VectorNova contributors | Rendered by VectorNova from `examples/still-life.vectornova` | MIT OR Apache-2.0 |  |
| `examples/still-life.vectornova` | VectorNova contributors | Original artwork built through the VectorNova command API | MIT OR Apache-2.0 |  |
| `examples/bracket-drawing.vectornova` | VectorNova contributors | Original drawing built through the VectorNova command API | MIT OR Apache-2.0 |  |
| `docs/images/art-neon-drive.png` | VectorNova contributors | Rendered by VectorNova from `examples/neon-drive.vectornova` | MIT OR Apache-2.0 |  |
| `docs/images/art-ribbons.png` | VectorNova contributors | Rendered by VectorNova from `examples/ribbons.vectornova` | MIT OR Apache-2.0 |  |
| `docs/images/art-pathfinder.png` | VectorNova contributors | Rendered by VectorNova from `examples/feature-sheet.vectornova` (artboard 1) | MIT OR Apache-2.0 |  |
| `docs/images/art-mesh.png` | VectorNova contributors | Rendered by VectorNova from `examples/feature-sheet.vectornova` (artboard 2) | MIT OR Apache-2.0 |  |
| `docs/images/art-repeat.png` | VectorNova contributors | Rendered by VectorNova from `examples/feature-sheet.vectornova` (artboard 3) | MIT OR Apache-2.0 |  |
| `docs/images/art-envelope.png` | VectorNova contributors | Rendered by VectorNova from `examples/feature-sheet.vectornova` (artboard 4) | MIT OR Apache-2.0 |  |
| `examples/neon-drive.vectornova` | VectorNova contributors | Original artwork built through the VectorNova command API | MIT OR Apache-2.0 |  |
| `examples/ribbons.vectornova` | VectorNova contributors | Original artwork built through the VectorNova command API | MIT OR Apache-2.0 |  |
| `examples/feature-sheet.vectornova` | VectorNova contributors | Original artwork built through the VectorNova command API | MIT OR Apache-2.0 |  |
| `examples/perspective-city.vectornova` | VectorNova contributors | Original artwork built through the VectorNova command API | MIT OR Apache-2.0 |  |

## Assets embedded by the PDF backend

The shared PDF backend keeps the existing standard-font and CMap features. These files remain in dependency sources; no font files are copied into this repository. Hashes identify the pinned dependency contents.

| Crate / file | Author | Source | Licence | SHA-256 | Use |
| --- | --- | --- | --- | --- | --- |
| `hayro-interpret 0.7.0 / assets/FoxitDingbats.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitDingbats.pfb | BSD-3-Clause | `845c752392b6c914fb989c75a08b7792b88f542d2499042ef2889f8c814a16ed` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitFixed.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitFixed.pfb | BSD-3-Clause | `b6c8fe53f134b8b6d4578cd2d544df4cee9624c4efa8d51a560fb40ea296101b` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitFixedBold.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitFixedBold.pfb | BSD-3-Clause | `f1b7159702973f54fc86254ea38bcf3712b2a736eb3a0995751e9f4bb45ad603` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitFixedBoldItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitFixedBoldItalic.pfb | BSD-3-Clause | `8a000945843bd31add06aee63bf9fd41b7578b4f3242a4b7cd46349ad9d24d4d` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitFixedItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitFixedItalic.pfb | BSD-3-Clause | `5007faf8320fa1fcc08b8894b356ad976f60b992ba29ee5272578bbdebaf3876` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSans.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitSans.pfb | BSD-3-Clause | `a02339e95d20db14cbdfc1c6baf359cd36a091d5434925c3a4040f60e1a1af9e` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSansBold.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitSansBold.pfb | BSD-3-Clause | `7bdfa36de1d5757dcfaf8b8a4be95c6e41c40fa70dbed9d78bf979a7b9959054` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSansBoldItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitSansBoldItalic.pfb | BSD-3-Clause | `555ce45924338e2e4b32821910221ce85da691fd59a9723c4c971a7c5627fc8b` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSansItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitSansItalic.pfb | BSD-3-Clause | `7751cbefeda351708dae8c4a88db043411bc39ab2ae2097685da845d4d16f307` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSerif.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitSerif.pfb | BSD-3-Clause | `4f57d2b9d884af8f907bf22df6019b52d86cbf6214fdbd02b1ae05472a543f35` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSerifBold.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitSerifBold.pfb | BSD-3-Clause | `0bdf4b04e964139818d51eda03d566ba999fc3ba2421b1c6c51f9dc969022e80` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSerifBoldItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitSerifBoldItalic.pfb | BSD-3-Clause | `a406cac82583bf98175cb62c87ed5e95c45fbb34eece63a10b0a13e793cb2e10` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSerifItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitSerifItalic.pfb | BSD-3-Clause | `610ae0687198045c4db5d1a6650fd5e92536631706382eb8b72e38df578d0ae9` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSymbol.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/FoxitSymbol.pfb | BSD-3-Clause | `47967d055530e7357088a08403115425643ec2cdfd6201ba8af0fbd7116c1539` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/CGATS001Compat-v2-micro.icc` | Clinton Ingram (saucecontrol/Compact-ICC-Profiles) | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/assets/CGATS001Compat-v2-micro.icc | CC0-1.0 | `73e1ba37d2bad5bab2a964f40a9eed96209666efc067c3322626214bbef234a0` | Default CMYK colour conversion (pinned hayro-interpret) |
| `hayro-cmap 0.1.0 / assets/cmaps.brotli` | Adobe | https://crates.io/crates/hayro-cmap/0.1.0 | BSD-3-Clause | `ddf37af521d904d5646c2fc37b2b7e912dc1b56f0d210190b61f598154758e46` | Character-code mapping tables required to read CJK PDFs. Non-visual dependency data; existing embedding unchanged |
| `hayro-interpret 0.7.0 / src/font/generated/metrics.rs` | Adobe (Core 14 AFM metrics, PDF specification encodings); tables by The Hayro Authors | https://github.com/Gorgogito/NovaApps/blob/main/nova-libs/vendor/hayro-interpret/src/font/generated/metrics.rs | MIT OR Apache-2.0 | `2ec9e608573eda459de1e1d9bda3bb494315e36bee885acc88912a11fe0caa41` | Glyph widths and encodings for non-embedded standard fonts. Non-visual dependency data; existing embedding unchanged |
