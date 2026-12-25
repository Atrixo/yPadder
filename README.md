[![yPadder — Controller mapping for Windows](https://raw.githubusercontent.com/Atrixo/yPadder/main/docs/media/banner.png)](https://atrixo.github.io/yPadder/)

[![Latest release](https://img.shields.io/github/v/release/Atrixo/yPadder?color=7057e6&label=release)](https://github.com/Atrixo/yPadder/releases/latest)
[![Windows CI](https://github.com/Atrixo/yPadder/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Atrixo/yPadder/actions/workflows/ci.yml)
[![Downloads](https://img.shields.io/github/downloads/Atrixo/yPadder/total?label=downloads&color=19667c)](https://github.com/Atrixo/yPadder/releases)
[![License choice](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-484080)](#license)

# yPadder

Play a keyboard-only game with your controller. Map the left stick to **WASD**, the right stick to **mouse movement** and **A** to **Space**. Switch back to a desktop layout when you leave the game, or let yPadder switch automatically when a different window takes focus.

[User guide](docs/Guide.md) · [Controller compatibility](docs/Compatibility.md) · [30-second demo](#see-it-in-action) · [Website](https://atrixo.github.io/yPadder/) · [Deutsch](README.de.md)

## Download v2.1.0 for Windows x64

| Package | Choose this if you want to… |
| --- | --- |
| **[EXE installer](https://github.com/Atrixo/yPadder/releases/download/v2.1.0/yPadder_2.1.0_x64-setup.exe)** | Install yPadder on your PC. Recommended for most users. |
| [MSI](https://github.com/Atrixo/yPadder/releases/download/v2.1.0/yPadder_2.1.0_x64_en-US.msi) | Manage deployment with Windows Installer. |
| [Portable ZIP](https://github.com/Atrixo/yPadder/releases/download/v2.1.0/yPadder_2.1.0_x64-portable.zip) | Run from a writable folder. Extract everything and keep `yPadder.portable` next to `yPadder.exe`. |

Requires the Microsoft Edge WebView2 Runtime. **These packages are unsigned.** Windows may warn on first launch. [Check the SHA-256 hash](docs/Guide.md#setup) against [SHA256SUMS.txt](https://github.com/Atrixo/yPadder/releases/download/v2.1.0/SHA256SUMS.txt) before opening the file. Checksums identify matching files but cannot verify the publisher.

[Install with Scoop](https://github.com/Atrixo/scoop-bucket) · [Release notes](https://github.com/Atrixo/yPadder/releases/tag/v2.1.0) · [Latest release](https://github.com/Atrixo/yPadder/releases/latest) · [Dependency inventory](https://github.com/Atrixo/yPadder/releases/download/v2.1.0/yPadder_2.1.0.cdx.json)

## Get started

1. Connect your controller and open yPadder. Leave **Mapping** off while editing.
2. Select **Templates → First-person shooter → Create my profile** for the example above. To bring your existing layout, choose **Import Xpadder** and review the compatibility report.
3. Open **Settings → Diagnostics → Input tester** and press A. Look for Space in the preview. With mapping off, yPadder sends nothing to the game.
4. Return to the editor and turn **Mapping** on. If an action fires twice, check [other mappers and native controller input](docs/Guide.md#troubleshooting).

**To stop output**, press **Ctrl+Alt+Pause** or hold **View + Menu** for one second. Repeating the shortcut turns mapping back on. Check the switch first.

The interface starts in English by default. Choose **Settings → General → Appearance → Language** to switch to Deutsch or follow Windows. The on-screen keyboard layout is saved separately. **Settings → About** shows release highlights and licenses.

## See it in action

[Watch the 30-second demo (MP4)](https://atrixo.github.io/yPadder/yPadder-demo.mp4) to see how to create a profile, check the WASD and Space bindings and fine-tune the right stick.

Select **Right stick → Fine-tuning** to compare Linear, Soft and Very soft. Watch the dot on the graph as the stick moves. A softer curve slows the pointer near the center while keeping full speed at the edge.

![Right stick response changing as the user selects Soft, Very soft and Linear in yPadder](https://raw.githubusercontent.com/Atrixo/yPadder/main/docs/media/curves.gif)

The video, animation and screenshots use simulated input in the English browser demo.

<details>
<summary>View the full editor, template preview and diagnostics</summary>

![Profile editor with the right stick configured for mouse movement](https://raw.githubusercontent.com/Atrixo/yPadder/main/docs/media/editor.png)

![Racing template showing keyboard controls for steering, brakes and acceleration](https://raw.githubusercontent.com/Atrixo/yPadder/main/docs/media/templates.png)

![Diagnostics with raw stick and trigger values for the active controller](https://raw.githubusercontent.com/Atrixo/yPadder/main/docs/media/diagnostics.png)

</details>

## What you can do

| Task | Where to start |
| --- | --- |
| Identify controllers, calibrate sticks and map extra buttons | [Controllers and calibration](docs/Guide.md#controllers-and-calibration) |
| Use separate profiles for games, desktop apps or different windows of one program | [Automatic profile switching](docs/Guide.md#automatic-profile-switching) |
| Assign chords, taps, holds, turbo, layers, macros and radial menus | [Bindings and activations](docs/Guide.md#bindings-and-activations) |
| Combine latched and held layers or use sequential modifiers | [One-handed controls](docs/Guide.md#new-in-140) |
| Import Xpadder files or arrange controls on your own image | [Layouts and Xpadder](docs/Guide.md#custom-layouts-and-xpadder) |
| Compare profiles and backups, restore a revision or share a reviewed copy | [Backups and migration](docs/Guide.md#backups-and-migration) |
| Assign several controllers or navigate Steam games from the couch | [Multiplayer](docs/Guide.md#multiplayer) · [Steam and couch mode](docs/Guide.md#steam-and-couch-mode) |
| Investigate double input or missing output | [Troubleshooting](docs/Guide.md#troubleshooting) |

The [game library](https://github.com/Atrixo/yPadder/blob/main/library/games.json) includes 20 offline profiles. Each entry describes its control scheme, layout and test status. Technical validation is complete. In-game verification is pending for all 20 profiles. Saving a copy keeps your edits separate from library updates.

### Experimental features

Gyro aiming, Flick Stick, touch gestures and DualSense effects still need hands-on testing. DualSense effects are off by default. See the [compatibility table](docs/Compatibility.md) and [hardware measurements](docs/Hardware.md).

Under **Settings → Virtual pads**, one or two virtual Xbox 360 controllers can receive analog stick and trigger input. Several devices can share one player slot. This feature requires SDL3 and an existing ViGEmBus installation. [ViGEmBus is no longer maintained](https://docs.nefarius.at/projects/ViGEm/End-of-Life/). yPadder does not install drivers or hide controllers. Keyboard and mouse mapping works without ViGEmBus.

## Comparing controller mappers

All three tools map a gamepad to keyboard and mouse controls. The links below point to each project's documentation.

| Project | Platform | Example workflow |
| --- | --- | --- |
| [yPadder](docs/Guide.md) | Windows x64 | Import an Xpadder layout, preview output in a 30-second input history and restore a previous profile revision. |
| [Xpadder](https://xpadder.com/?c=US&x=hi) | Windows | Set up mouse movement on a stick, button sequences and shift sets across multiple controllers. |
| [AntiMicroX](https://github.com/AntiMicroX/antimicrox#description) | Windows and Linux | Bind scripts or macros and assign profiles by active window. The project lists a Wayland limitation for auto profiles. |

yPadder is independent of both projects. [Check the import and export report](docs/Guide.md#custom-layouts-and-xpadder) before moving a profile between yPadder and Xpadder. Keep the original file.

## Updates and privacy

Open **Settings → General → Updates → Check now**. Public releases and the profile catalog need no GitHub account. Automatic checks are off by default. If enabled, they run at startup and every 24 hours. Review any available release notes before confirming installation. The catalog updates separately on request. If you previously used private releases, turn off the optional GitHub CLI setting under **Updates → Advanced** for public downloads.

Back up the whole data folder before upgrading. Installed builds use `%APPDATA%\yPadder`. Portable builds use `Data` next to the executable. Restore the matching backup if you roll back. Profiles, device preferences and backups stay on your computer. Read the [privacy notes](docs/Guide.md#privacy) before sharing a profile or diagnostic report.

## Build and test

Use Rust 1.92 or later, Node.js 22.12 or later in the 22.x series, CMake 3.24 or later, MSVC C++ build tools and WebView2. The first build compiles SDL3 from source. Run these commands from the repository root.

```powershell
npm ci --prefix app
npm run tauri --prefix app -- dev
```

For the Windows checks, run the following commands.

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm run check --prefix app
npm run build --prefix app
Set-Location app
npx playwright install chromium --only-shell
npm run test:ui
```

The [test guide](TESTING.md) separates browser simulations, virtual devices and physical tests. The [command-line guide](docs/Guide.md#command-line) covers running a profile without the desktop interface.

### Repository map

| Location | Responsibility |
| --- | --- |
| `app/src` | Svelte and TypeScript interface, language preferences and English translations |
| `app/src-tauri` | Windows desktop integration, profiles, runtime, update checks and optional virtual output |
| `crates/yp-model`, `crates/yp-engine` | Shared types and input-to-output mapping |
| `crates/yp-input`, `crates/yp-output` | SDL3, XInput and Windows SendInput |
| `crates/yp-formats`, `crates/yp-autoprofile` | Native and Xpadder file formats, window rules |
| `crates/yp-cli` | Command-line profile runner |

### Release process

Run `npm run tauri --prefix app -- build` for local Windows installers. For a release, update the workspace, Tauri and npm versions and their lockfiles together. Add notes under `docs/releases/vX.Y.Z.md` and update versioned links. Push the matching tag after merging. The [release workflow](https://github.com/Atrixo/yPadder/actions/workflows/release.yml) prepares a draft with the tested packages, dependency inventory and SHA-256 checksums. Review the draft and verify the downloads before publishing. See [Windows signing](docs/Signing.md).

## License

Use yPadder under either the [MIT license](https://github.com/Atrixo/yPadder/blob/main/LICENSE-MIT) or [Apache License 2.0](https://github.com/Atrixo/yPadder/blob/main/LICENSE-APACHE). See [third-party notices](https://github.com/Atrixo/yPadder/blob/main/THIRD-PARTY-NOTICES.txt).

[Contribute](https://github.com/Atrixo/yPadder/blob/main/CONTRIBUTING.md) · [Report a bug](https://github.com/Atrixo/yPadder/issues/new/choose) · [Security](https://github.com/Atrixo/yPadder/blob/main/SECURITY.md) · [Project direction](VISION.md) · [German user guide](docs/Handbuch.md)
