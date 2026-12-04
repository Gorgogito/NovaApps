---
title: Install LightNova
description: Download LightNova for Windows 11, macOS or Linux, install it, and open your photo library.
order: 10
verified: 0.7.1
---

Download the file for your system from the [latest release](https://github.com/Gorgogito/NovaApps/releases/latest) and install it. In the file names, `<version>` stands for the version number, for example `0.7.1`. The [LightNova page on github.com/Gorgogito/NovaApps](https://github.com/Gorgogito/NovaApps) also links the download.

## Windows 11

1. Open the [latest release](https://github.com/Gorgogito/NovaApps/releases/latest).
2. Download `lightnova-<version>-windows-x64.msi`. It fits most PCs (Intel and AMD, 64-bit).
3. Run the file. The installer asks where to install. The default is `C:\Program Files\LightNova`, and upgrades stay in the folder you chose.
4. At the end, choose the option to start LightNova.

For a Snapdragon or other Arm PC, download `lightnova-<version>-windows-arm64.msi` instead. For a 32-bit Windows, download `lightnova-<version>-windows-x86.msi`.

Upgrading from an installer older than 0.6.0 also keeps LightNova in the folder it was installed in. If that folder was deleted, the upgrade installs to `C:\Program Files\LightNova`.

To run it without installing, download `lightnova-<version>-windows-x64-portable.zip`. Portable builds for `arm64` and `x86` are on the release page too.

## macOS

1. Download `lightnova-<version>-macos-universal.dmg`. It works on Apple silicon and Intel Macs, and is signed and notarized.
2. Open the file and install LightNova.

## Linux

The release has these files for `x86_64` and `aarch64` (Arm). Replace `x86_64` with `aarch64` on Arm.

| File                                         | Notes                                                    |
|----------------------------------------------|----------------------------------------------------------|
| `lightnova-<version>-linux-x86_64.AppImage` | Runs anywhere.                                           |
| `lightnova-<version>-linux-x86_64.flatpak`  | Sandboxed. Install with `flatpak install --user <file>`. |
| `lightnova-<version>-linux-x86_64.deb`      | For Debian and Ubuntu.                                   |
| `lightnova-<version>-linux-x86_64.rpm`      | For Fedora, RHEL and openSUSE.                           |
| `lightnova-<version>-linux-x86_64.tar.gz`   | Unpack anywhere.                                         |

RISC-V and FreeBSD builds are on the release page too. On a Wayland desktop, LightNova runs through XWayland when it is available, because only X11 gives it file drag-and-drop.

## Install with NovaApps Launcher

[NovaApps Launcher](https://github.com/Gorgogito/NovaApps) lists LightNova and can install and update it for you. On Windows it installs the release `.msi`.

## In a web browser

The release also has `lightnova-web-<version>.zip`, a static site that runs LightNova in a modern browser. Host it on any static web server.

## First run

1. Start LightNova. It opens your library at `~/Pictures/LightNova Library`. A new library starts with demo photos.
2. To bring in your own photos, see [Import photos](../guides/import-photos.md).

## Still stuck?

Ask in [Discord](https://github.com/Gorgogito/NovaApps) or open an issue in the [issue tracker](https://github.com/Gorgogito/NovaApps/issues).
