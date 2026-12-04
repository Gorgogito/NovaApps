# Attribution

Every asset bundled with or committed to SoundCraft is listed here with its author, source and
license. `cargo xtask assets` fails CI when a tracked asset file has no row.

**Rule:** no Avid, Pro Tools, Adobe or other proprietary icons, images, sounds or presets — ever.
Assets must be original, public domain (CC0) or permissively licensed. See `AGENTS.md`.

## Icons

All UI icons (tools, transport, track buttons) are drawn procedurally in
`crates/ui-egui/src/icons.rs` by the SoundCraft contributors (MIT OR Apache-2.0). No UI icon image
files are used. The app icon (`assets/app-icon/`, a singing nightingale drawn as original SVG by
the SoundCraft contributors) is listed under Files below.

## Audio

The demo session's audio (drums, bass, pad) and its MIDI parts are synthesised in code in
`crates/engine/src/demo.rs` by the SoundCraft contributors (MIT OR Apache-2.0). No sample files
are bundled.

## Fonts

SoundCraft bundles no font files. It uses the default fonts shipped inside the `egui` crate
(Ubuntu-Light: Ubuntu Font Licence 1.0; Hack: MIT; Noto Emoji: OFL-1.1; emoji-icon-font: OFL-1.1/MIT)
and, at runtime, the operating system's own UI fonts when available (never redistributed).

## Files

| Path | Author | Source | License |
|---|---|---|---|
| `docs/brand/novaapps-logo.svg` | NovaApps project | NovaApps logo supplied by the project owner, redrawn as vectors | All rights reserved (`docs/brand/LICENSE-brand.txt`) |
| `docs/brand/novaapps-logo.png` | NovaApps project | NovaApps logo supplied by the project owner, redrawn as vectors | All rights reserved (`docs/brand/LICENSE-brand.txt`) |
| `docs/brand/novaapps-logo-white.svg` | NovaApps project | NovaApps logo supplied by the project owner, redrawn as vectors | All rights reserved (`docs/brand/LICENSE-brand.txt`) |
| `docs/brand/novaapps-logo-white.png` | NovaApps project | NovaApps logo supplied by the project owner, redrawn as vectors | All rights reserved (`docs/brand/LICENSE-brand.txt`) |
| `docs/brand/novaapps-mark.svg` | NovaApps project | NovaApps logo supplied by the project owner, redrawn as vectors | All rights reserved (`docs/brand/LICENSE-brand.txt`) |
| `docs/brand/novaapps-mark.png` | NovaApps project | NovaApps logo supplied by the project owner, redrawn as vectors | All rights reserved (`docs/brand/LICENSE-brand.txt`) |
| `docs/brand/novaapps-mark-black.svg` | NovaApps project | NovaApps logo supplied by the project owner, redrawn as vectors | All rights reserved (`docs/brand/LICENSE-brand.txt`) |
| `docs/brand/novaapps-mark-black.png` | NovaApps project | NovaApps logo supplied by the project owner, redrawn as vectors | All rights reserved (`docs/brand/LICENSE-brand.txt`) |
| `assets/app-icon/icon.svg` | NovaApps project | Original work drawn for NovaApps as hand-written SVG shapes (an audio waveform) | MIT OR Apache-2.0 |
| `packaging/macos/dmg/` (all files) | @XusBadia | original (macOS DMG window background and layout, from the app icon; see `packaging/macos/dmg/README.md`) | MIT OR Apache-2.0 |
| `assets/app-icon/soundnova-1024.png` | NovaApps project | Original work drawn for NovaApps as hand-written SVG shapes (an audio waveform) | MIT OR Apache-2.0 |
| `assets/app-icon/soundnova-macos-512.png` | NovaApps project | Original work drawn for NovaApps as hand-written SVG shapes (an audio waveform) | MIT OR Apache-2.0 |
| `assets/app-icon/soundnova.icns` | NovaApps project | Original work drawn for NovaApps as hand-written SVG shapes (an audio waveform) | MIT OR Apache-2.0 |
| `assets/app-icon/soundnova.ico` | NovaApps project | Original work drawn for NovaApps as hand-written SVG shapes (an audio waveform) | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/` | NovaApps project | Original work drawn for NovaApps as hand-written SVG shapes (an audio waveform) | MIT OR Apache-2.0 |
| `docs/images/` | SoundCraft contributors | screenshots of SoundCraft rendered from the synthesised demo session | MIT OR Apache-2.0 |
