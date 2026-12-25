# Testing yPadder on Windows

[Deutsch](TESTING.de.md) · [User guide](docs/Guide.md) · [Hardware results](docs/Hardware.md) · [Controller compatibility](docs/Compatibility.md)

## Automated checks

Run these commands from the repository root on Windows x64 after installing the [build prerequisites](README.md#build-and-test).

```powershell
npm ci --prefix app
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm run check --prefix app
npm run build --prefix app
Set-Location app
npx playwright install chromium --only-shell
npm run test:ui
```

Rust tests cover file formats, mapping, controller state, simulated outputs and desktop commands. Playwright runs the browser demo and mocked desktop calls in Chromium. To run just the language checks, use `npm run test:ui -- language.spec.ts` from `app`. Set `YPADDER_TEST_PORT` to an unused port if another server occupies 5187.

## Manual setup

Back up the data folder. Start with a separate test profile and mapping off. Open a blank text editor and keep a keyboard available. Run `npm run tauri dev` from `app` for desktop checks. Record the build, Windows version, controller, transport, driver, keyboard layout and any Steam Input settings. Mark untested cases as pending.

### Language and first launch

- [ ] In a fresh user account on German Windows, check that the app, tray, demo profile, settings, overlay, import warnings and on-screen keyboard open in English. The initial keyboard layout should be US QWERTY.
- [ ] Select **Settings → General → Appearance → Language → Deutsch**. Restart and confirm that the choice persists. Switch to **Wie Windows** and verify that the interface follows Windows after another restart.
- [ ] Choose **English** again. Check translated key names, decimal separators, dates and the macro editor. Profile names, custom labels and a manually selected German keyboard layout should stay intact.
- [ ] Upgrade a copy of an earlier installation. Explicit English and German choices should survive. Earlier versions stored no preference for **Like Windows**, so select it again to keep following Windows.

### Mapping and recovery

- [ ] Map a button to a letter, enable mapping and verify a single press and a hold. Try tap, hold, double tap, chords, toggle, turbo and a recorded macro. Check undo, redo, copy, paste and keyboard navigation.
- [ ] Latch a vehicle layer, hold a map layer, then release it. Confirm the vehicle controls return. Test sticky modifiers and text entry with US and German keyboards.
- [ ] During a held key and a repeating macro, press **Ctrl+Alt+Pause**. All outputs should stop. Enable mapping again and repeat with **View + Menu** held for one second. Test disconnect, sleep and resume with the sticks off center. Verify a neutral position is required before output resumes.
- [ ] Check dead zones, calibration, response curves, mouse acceleration and spring return. Test the overlay and on-screen keyboard at different display scales. Check focus, tray restore, second launch, startup, quit and an elevated target window.
- [ ] Compare the input tester with actual output. Distinguish an overridden binding, a missing player profile, disabled mapping and an output rejected by Windows. Check for duplicate input with Steam Input both enabled and disabled.

### Devices, profiles and updates

- [ ] Reconnect two identical controllers in reverse order. Verify ambiguous devices require assignment. Learn, save and reset an axis, hat and extra button. Test a mirrored button conflict and shared keys held by both players.
- [ ] Import a legacy profile, controller image and a file with unsupported options. Check warnings and compare the saved result after reloading. Open the v1 fixtures under `crates/yp-formats/tests/v1`.
- [ ] Create rules for two windows of one executable. Test priority, a pinned profile and unsaved edits. Compare backups, apply two changes together and undo. A stale preview or failed write must leave the active profile intact.
- [ ] Check the exported profile and diagnostic preview against the files on disk. Review names, identifiers, private notes and text snippets before sharing.
- [ ] Check the offline library, search by executable and Steam app ID, save a copy, then test a newer revision, an older one and corrupt data. Verify that local edits survive.
- [ ] Check manual and scheduled update checks, cancellation, offline errors and checksum mismatch. Test installation only on a disposable copy. Verify portable updates preserve `Data` and that rollback uses a matching backup.

### Hardware and game acceptance

| Area | Evidence required |
| --- | --- |
| Gyro and touch | Check drift, gestures, unsupported devices, standby and profile changes. With acceleration off, measure 90° and 180° turns in Portal 2 and Half-Life 2 at fixed sensitivity. Target ±5%. |
| Game library | Validate all 20 profiles, then record game version, device, keyboard layout, settings and actions tested for each in-game pass. All 20 in-game checks remain pending. |
| DualSense | Check USB and Bluetooth separately. Verify light, trigger resistance, release, disconnect and recovery after errors on the physical controller. |
| Virtual Xbox pads | With an existing ViGEmBus setup, test two independent slots and shared control. Verify analog steering and throttle, local multiplayer, reconnect, single input per press, physical vibration, emergency stop and cleanup. Record any use of HidHide. |

Record physical results separately from simulated input and driver acknowledgments. See [measurements](docs/Hardware.md) for completed checks.

## Release packages

Install the EXE and MSI separately in clean environments. Extract the entire portable ZIP into a writable folder and verify that the marker, English and German guides and test instructions are present. Check all three downloads against `SHA256SUMS.txt`. Verify the version, release notes, update flow and known limitations before publishing.
