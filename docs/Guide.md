# yPadder 2.1.0 for Windows

English · [Deutsches Handbuch](Handbuch.md)

Use a gamepad to control Windows applications that expect keyboard or mouse input. A **profile** defines what each control does. The **Mapping** switch determines whether yPadder sends those actions to Windows. You can edit a profile with mapping off and preview its actions in Diagnostics.

**To stop output immediately**, press **Ctrl+Alt+Pause** or hold **View + Menu** for one second with mapping on. These are the defaults. The panic switch turns mapping off and releases held outputs. Triggering it again turns mapping back on, so check the switch first if you are unsure. You can also right-click yPadder in the Windows notification area and uncheck **Mapping on**.

## Find a task

- [Setup](#setup) · [Quick start](#quick-start) · [Controllers and calibration](#controllers-and-calibration)
- [Profiles and templates](#profiles-and-templates) · [Bindings and activations](#bindings-and-activations) · [Layers and macros](#layers-and-macros)
- [Sticks and sensors](#sticks-and-sensors) · [On-screen keyboard and overlay](#on-screen-keyboard-and-overlay) · [Custom layouts and Xpadder](#custom-layouts-and-xpadder)
- [Automatic profile switching](#automatic-profile-switching) · [Multiplayer](#multiplayer) · [Steam and couch mode](#steam-and-couch-mode)
- [Backups and migration](#backups-and-migration) · [Updates](#updates) · [Privacy](#privacy)
- [Troubleshooting](#troubleshooting) · [Shortcuts](#shortcuts) · [Command line](#command-line)

## Setup

[Download the Windows packages](https://github.com/Atrixo/yPadder/releases/latest) and the matching `SHA256SUMS.txt`.

The desktop app requires Windows x64 and the Microsoft Edge WebView2 Runtime. Keep a mouse or keyboard available during setup. Before switching between installed and portable builds, right-click the yPadder tray icon and choose **Quit**. Launching the app a second time sends commands to the running instance.

The standard packages through v2.1.0 are unsigned. Windows may display a warning on first launch. Check the source of the download and compare its SHA-256 checksum with `SHA256SUMS.txt` from the same release. In PowerShell, use `Get-FileHash -Algorithm SHA256 -LiteralPath ".\Filename.zip"` with the actual file name. If the checksums differ, do not use the package.

| Edition | How to start | Data folder |
|---|---|---|
| Installed | Run the EXE setup or the MSI package, then launch yPadder from Windows. | `%APPDATA%\yPadder` |
| Portable | Extract the entire ZIP into a writable folder. Keep `yPadder.portable` beside `yPadder.exe` and run that executable. | `Data` beside the EXE |

Check for the portable mode notice under **Settings → General**. Portable mode leaves Windows startup settings unchanged. If the marker file is missing at startup, the app uses the installed edition’s data folder. This can make your profiles appear to be missing.

yPadder starts in English unless you have saved a language preference. Select **Settings → General → Appearance → Language** to choose English, Deutsch or **Like Windows**. Earlier versions stored no preference for **Like Windows**. Select it once after upgrading if you want to keep following Windows. Save any open drafts before changing the language because the interface reloads. **Closing minimizes to the tray** and **Turn mapping on at startup** are initially enabled. Decide whether you want the last profile to take effect at the next launch. **Start with Windows** starts the installed app minimized.

## Quick start

Examples use Xbox button names. A is the bottom face button and B is the right face button. On other controllers, use the button positions and the labels yPadder displays.

1. Connect the controller and press a button. Check which device is selected on the left. Turn **Mapping** off if it is already on.
2. Go to **Settings → Panic** and check the panic switch and registered shortcut. If your keyboard lacks a Pause key, choose **Record** and enter an available combination.
3. Choose **+ New profile**, enter `Typing test` and press Enter. On the welcome screen you can also start with **+ Empty profile**.
4. Select **A** on the controller diagram, click **+ Key** on the right and press `K` on your keyboard. The binding appears on the diagram. The editor saves changes automatically.
5. Open **Settings → Diagnostics → Input tester** and tap A. Look for the button press and K in the preview. Return to the editor.
6. Turn **Mapping** on. Open a blank text document and tap A again. You should see a `k`. Test the panic switch and confirm that A stops typing.

If the preview is correct but the document stays blank, see [Troubleshooting](#troubleshooting). Avoid testing in chat or password fields.

## Controllers and calibration

yPadder uses SDL3 with XInput as a fallback. Diagnostics shows the active input backend. Button support, sensors, vibration and battery information depend on the controller, connection and driver. Bluetooth battery readings may reflect an earlier Windows report.

By default, the most recently used controller takes control. Use the pin beside its name to keep a particular device selected. Unpin it to resume automatic selection. **Settings → Diagnostics → Overview → Vibrate briefly** helps identify identical devices if vibration is available. If the app identifies a controller by port or slot, verify the selection and calibration whenever you swap devices.

### Correcting drift

Select the device, then open **Settings → Calibration → Start hardware test**. Output and controller navigation pause for all players during measurement.

1. **Test buttons** – press each available button once. You can skip buttons that are missing or reserved by Windows.
2. **Measure at rest** – put the controller down for 1.5 seconds. Movement restarts the measurement.
3. **Measure range** – slowly move both sticks around their full outer edges and squeeze both triggers fully. Each direction and trigger must reach at least 65%.
4. **Preview** – compare raw and corrected values. Check the center and full range, then save or measure again.

The correction applies to every profile for that device. Profile deadzones apply on top of it. **Reset** removes the device correction. Release all controls after the test.

## Profiles and templates

**Templates** includes bindings for the desktop, media and browsers, five game genres and selected games. Choose a template, review the preview, name your copy and select **Create my profile**. Compare the expected keys with the game’s controls. Check letters and punctuation carefully if you use a different keyboard layout.

The star beside a profile marks it as a favorite. The star in the heading filters the list. Use the folder icon to group a profile with others. Clear the folder name to remove the grouping. Search matches both profile and folder names. **Profile actions** (···) includes rename, duplicate, open profile folder and delete.

### Profile library and sharing

The **Profile library** includes an offline catalog. Search for a game, review the bindings and choose **Save a copy**. You can give the copy a new name. Saving it leaves the current selection unchanged. Open the copy from the profile list when you want to use it. **Update online** fetches the catalog from GitHub on request. The public catalog needs no account. See [Updates](#updates) for optional authentication.

Use **Import profile** to open a native UTF-8 `.toml` file up to 1 MiB. Inspect the preview and acknowledge any warnings about macros, system keys or repeated input. Give the copy a name between 1 and 60 characters long.

Choose **Profile actions → Share profile…** to save a file for someone else. Leave **Keep custom names and labels** off to use generic names for the profile, layers, macros, menus and sectors. Macros still contain the recorded keystrokes, so choose **Show TOML** and check for private information. The file includes bindings, layers and stick and sensor settings. Device assignments, automatic switching rules and controller artwork stay local. You decide how to send the file.

## Bindings and activations

Select the layer, then the control. Use **+ Key** to capture a keyboard key. Esc is captured too, so click **Cancel** to stop recording. Additional keys in one binding normally play together. **Mouse, macro …** offers mouse buttons, the scroll wheel, special keys and other actions. **+ Activation** adds a condition to the same control.

| Activation | What happens |
|---|---|
| Press | Starts immediately and holds the output until release. |
| Tap | Responds to a short press. Waiting for additional taps may delay the output. |
| Hold | Starts after the configured hold time, such as 400 ms. |
| Double tap / Triple tap | Responds to two or three quick taps. |
| Release | Fires when you let go. |
| Press duration | The elapsed time at release determines the result. A 200–500 ms range includes 200 ms and ends immediately before 500 ms. |
| Trigger range | Uses LT or RT travel as a percentage. With ranges of 10–40 and 40–100%, the second range includes both 40% and 100%. |
| Button sequence | Press two to four buttons in order within the configured maximum gap. Add the sequence to its final button. Other bindings on these buttons remain active. |

**To distinguish short and long presses**, bind A to Q with **Tap** and to E with **Hold**. A long press then produces only E. If you keep **Press** for Q, Q starts immediately and E joins it later. **How this button behaves** explains the combination.

For **LB + A**, choose A and select the left bumper under **+ Activation → Combination: hold first**. Hold LB before pressing A. The combination replaces the normal A binding for that press. A separate **Press** binding on LB can still take effect.

- **Toggle** starts on the first press and stops on the next.
- **Turbo** repeats an action. The rate in Hz sets repetitions per second. The duty cycle sets how much of each interval the output stays down. Turbo and wheel actions can delay the first repeat.
- **Cycle** selects the next output on each activation.

Drag a bound button onto an empty one to move its bindings on the current layer. Drag onto an occupied target to swap bindings. Hold Ctrl to copy. Dragging between sticks transfers the four directional bindings. Mouse mode and sensor settings remain with the original control. Ctrl+Z reverses the transfer.

## Layers and macros

A profile holds up to eight layers including the base. Try creating a second binding that works while holding a bumper.

1. Create a layer called `Map` with **+ Layer**.
2. Under **Activated by**, choose LB, **hold (while pressed)** and **Set**.
3. Bind A on `Map` to M. Compare A alone with LB + A in Diagnostics.
4. Use **Unbound buttons from the base** to decide whether controls without a local binding retain their base action.

**Toggle** stays active until the next press. **Switch** stays on the destination layer. Assign a way back to the base on that layer. Inherited bindings can be overridden on the selected layer.

### Recording a sequence

Select a control, then **Mouse, macro … → + New macro …**. Name the macro. Start **Record**, type a short sequence in the editor and stop recording. The editor measures pauses too. Drag steps, move them with Alt+↑/↓ or insert waits and mouse actions. If you add separate down and up events, check that each press has a matching release.

**Test** previews the sequence without sending keys to Windows. Choose **Once**, **While held** or **On/Off** and save. Preview loops with mapping off first. Several controls can share one macro. Check those bindings before deleting it. A profile can hold up to 256 macros with up to 512 steps each.

## Sticks and sensors

- **Directions** – choose WASD or the arrow keys, for example. The diagonal setting controls whether two directions fire together.
- **Mouse → Move** – adjust speed in pixels per second and the time it takes to reach full speed. Hold a precision button to slow down.
- **Mouse → Spring** – stick position determines the pointer’s distance from the center of the screen or active window. After moving the stick, release it to return the pointer to the center. Range uses the shorter side of the selected area.
- **Fine-tuning** – the inner deadzone suppresses drift. The outer deadzone helps reach maximum output sooner. Anti-deadzone raises the minimum output just beyond the rest zone. Compare circular and per-axis deadzones and try response curves using the live marker. Mouse mode pauses stored directional bindings.
- **Gyro** – on supported controllers, rotation moves the pointer. Adjust sensitivity, deadzone, axes and an optional activation button. Any existing binding on that button can also fire.
- **Touchpad** – move the pointer with one finger. Enable tap-to-click and two-finger scrolling if needed. The physical click has a separate binding.

## On-screen keyboard and overlay

The **Desktop** template uses the left stick for pointer movement, A and B for clicks, the right stick for scrolling and View for the on-screen keyboard. Add **On-screen keyboard on/off** to your own profile to use it there. Focus the destination text field first. Navigate with the D-pad or left stick. A types, B deletes, X inserts a space, Y toggles Shift, Menu sends Enter and View closes the keyboard. **?** reveals more shortcuts. The keyboard initially uses US QWERTY in English and DE QWERTZ in German. The layout key in the last row switches between DE · QWERTZ and US · QWERTY. Your choice is saved locally.

Under **Settings → General → In game**, display the profile and layer in a screen corner and optionally vibrate on layer changes. The **Vibration** action also supports custom strength and duration. If the overlay is hidden, try borderless windowed mode.

Open **Radial menus** in the editor header. Select a menu button, stick and two to twelve sectors with labels and actions. The menu takes priority over the button’s usual binding. With mapping on, hold the button, point the stick at the desired sector and release the button. Center the stick first or press B to cancel. Release all buttons and center the sticks afterwards.

## Custom layouts and Xpadder

Open **Profile actions → Controller layout** to edit the active device’s diagram. With no device connected, changes apply to the shared default. Load a PNG, JPEG, BMP or WebP image up to 16 MB. Move and label the controls in the dialog. Arrow keys move one pixel and Shift+Arrow moves ten. **Save** applies the draft. Moving a symbol leaves the physical button’s function unchanged.

| File type | Workflow and limits |
|---|---|
| `.xpaddercontroller` | Import and export in the layout dialog. The format uses 512 × 256 pixels and one transparency color. Buttons 1–10 follow XInput order. Map buttons 11–32 to distinct inputs under **Set up**. Gyro and touchpad stay specific to yPadder. |
| `.xpadderprofile` | **Import Xpadder** previews files up to 2 MB. Select the base set, read the compatibility report and import into a new profile. The eight sets become layers. |
| Export to Xpadder | **Profile actions → Export Xpadder profile** reports limitations. **Save current mapping** converts your latest changes. **Save original** writes the original file without later edits when the source is available. |

Keep the native profile when transferring between yPadder installations. Complex activations, sensors, macros and radial menus in particular may behave differently after conversion. Check critical bindings in the input tester.

## Automatic profile switching

Open the target application, switch back and go to **Settings → Auto profiles → Recently active programs**. Refresh the list, add a rule for the relevant EXE, select a profile and enable **Switch profile automatically**. An optional part of the window title narrows the match.

The first matching enabled application rule wins. A recognized Steam assignment comes next, followed by the default profile. Without a default, you can keep the current selection. Ignored applications and certain system windows do not trigger switching. **Switch after** defaults to 700 ms. **Only switch when the controller is idle** avoids switching in the middle of an action.

Choose **Profile actions → Keep this profile** to pause switching and **Resume auto-switch** to unlock it. **Switch history** explains the last 100 decisions, including delays. You can clear the history.

## Multiplayer

Create two profiles with separate key sets, for example WASD and the arrow keys. Go to **Settings → General → Multiplayer** and enable simultaneous controllers. Assign a profile to each device and turn mapping on. Unassigned devices remain inactive. Pinning still selects the device for live display and calibration.

Each player has independent layer state. Auto profiles leave these assignments unchanged. Windows receives a shared keyboard and mouse. If both players hold the same output key, it stays down until both release it. The game must support separate key sets. The panic switch and calibration affect everyone. Center the sticks and release buttons when reconnecting a controller.

## Steam and couch mode

**Steam games** reads installed libraries and artwork from Steam’s local cache. Search by title or app ID and assign a profile. **Launch via Steam** asks Steam to start the game. Automatic switching waits for the game window to take focus and respects rules, profile locks and multiplayer assignments. Check Switch history if the expected profile does not open.

Choose **Couch mode** in the sidebar. The full-screen view shows games, profiles, favorites, controller and mapping status. Open a tile to activate a profile or assign one to a game. **Templates** takes you back to the editor’s template picker.

| Action | Controller | Keyboard |
|---|---|---|
| Navigate and select | D-pad or left stick, A | Arrow keys, Enter or Space |
| Switch section | LB / RB | Page Up / Page Down |
| Toggle a profile favorite | Y | F |
| Go back, or exit from the overview | B | Esc |

While the full-screen view has focus, output to Windows pauses. The switch shows whether mapping should be active in the game. Release all buttons and return sticks and triggers to rest when switching windows.

## Backups and migration

Before overwriting or deleting a profile, yPadder saves its previous version. It retains up to 30 versions per profile. Open **Settings → Backups**, choose the profile and compare timestamps and binding counts.

- **Open as copy** preserves the current version. This also lets you recover a deleted profile as a separate profile.
- **Restore** replaces the open profile after confirmation. Its previous state is backed up first. Ctrl+Z reverses the restore.

For an independent backup, quit the app through the tray. Copy the entire [data folder](#setup) to a separate location. To move just profiles, copy `profiles` including hidden files while both installations are closed. Back up any existing destination folder separately first. Check rules and device assignments afterwards.

| Path under the data folder | Contents |
|---|---|
| `profiles\*.toml` | Your profiles |
| `profiles\.catalog.json` | Folders and favorites |
| `profiles\.backups` | Earlier profile versions and archived originals |
| `settings.toml` | Application settings, rules and assignments |
| `calibration.json` and `layouts` | Device corrections and custom controller diagrams |
| `library\catalog.json` | Locally cached copy of the downloaded profile catalog |

## Updates

Under **Settings → General → Updates**, choose **Check now** for a one-time GitHub check. Optional automatic checks run at startup and every 24 hours. They are off by default. Public releases and the profile catalog work without a GitHub login. Leave the GitHub CLI option off for public downloads.

For private releases, expand **Advanced** under **Updates**. The optional GitHub CLI setting also applies to the profile catalog. It requires read access, the CLI in `%ProgramFiles%\GitHub CLI` and an existing login via `gh auth login`.

Back up your data. Turn mapping off, close the on-screen keyboard and finish any calibration. Start yPadder without administrator rights for the update. Review the English **Release notes** if available, then confirm **Install update**. yPadder checks the package name, size and SHA-256 against GitHub release information. A checksum alone cannot establish the publisher’s identity.

Installed builds launch the EXE setup. Obtain the MSI separately for managed MSI installations. Portable updates replace only the executable. Extract the latest ZIP separately for updated offline documentation. These updates preserve `Data` and keep the previous executable at `Data\previous.exe`. Quit yPadder and start it again. When updating manually, keep the data folder and marker file. The [signing notes](Signing.md) explain the prerequisites for future signed packages.

## Privacy

Profiles, device identifiers, images and settings are stored locally. Rules can contain paths and title fragments that you entered. The app examines the foreground window to select a profile. Conflict detection looks for running mappers. The input history covers 30 seconds. It and the switch history stay in memory. The switch history stores neither full executable paths nor window titles.

Local Steam detection uses installed files. Steam handles game launches. Update checks and manual profile catalog refreshes contact GitHub. They do not upload profiles or controller data. For private sources the GitHub CLI can use its existing login. Review files before sharing them. Backups can retain earlier content after a profile is deleted.

## Troubleshooting

Use **Settings → Diagnostics** to follow the input from controller to application.

1. **Overview** – check the device, buttons and raw values. Sticks range from −1 to +1 and triggers from 0 to 1.
2. **Input tester** – pause the history and use arrow keys to step through samples. Compare input, profile, layer, resolved action and Windows output. With mapping off, the action is a preview. Acceptance by Windows only confirms delivery to the operating system.
3. **Conflicts** – investigate findings individually. A running mapper or two similar device names suggest possible causes. Test one change at a time.

| Symptom | Next step |
|---|---|
| No input | Check the connection, pinned device and Overview. If USB and Bluetooth are both connected, try one connection at a time. |
| No output after waking from sleep | Release buttons and triggers, center the sticks and lift your fingers off the touchpad. After an extended interruption, yPadder waits for all connected devices to return to rest. |
| Input detected but wrong action | Check layer, base inheritance, mouse mode, combinations, multiplayer and switch history. |
| Duplicate actions | Check **Press** plus **Hold**, Steam Input and other mappers such as DS4Windows, reWASD, JoyToKey or Xpadder. Temporarily disable one additional binding at a time. |
| Text editor works but game ignores input | Check game controls, input mode and administrator privileges. Run the game with normal permissions where possible. For an elevated target yPadder offers to restart as administrator. |
| Overlay or menu hidden | Try borderless windowed mode. Check overlay settings and the menu button. |
| A key stays active | Check Toggle and repeating macros. Turn mapping off using the panic switch or tray menu. |
| Cannot reach updates or the catalog | Check connectivity, access rights, the selected source and your GitHub login for private releases. |

yPadder sends keyboard and mouse input through Windows. Virtual controller output is optional and experimental. Physical controllers remain visible unless you configure an external tool. Games may also react directly to the controller or reject simulated input. Check each game’s rules for macros and turbo.

## Shortcuts

Editor shortcuts apply outside text fields and open dialogs. Choose **Shortcuts** at the bottom of the editor for help.

| Shortcut | Action |
|---|---|
| Ctrl+M | Toggle mapping in the editor |
| Ctrl+Alt+Pause | Default global panic shortcut when registered |
| Ctrl+Z / Ctrl+Y or Ctrl+Shift+Z | Undo / redo |
| Ctrl+C / Ctrl+V | Copy / paste bindings for the selected control |
| Delete or Backspace | Clear the selected binding |
| Ctrl+D / F2 | Duplicate / rename profile |
| Arrow keys, Enter or Space | Move between and select controller fields |
| ? | Open help |

With mapping off and controller navigation enabled, pressing a button on the controller diagram initially selects that control. Hold B for **600 ms** to enter navigation. LB/RB switch areas, A confirms and B goes back. In the editor, Menu + A turns mapping on. Use the global panic shortcut to switch it off outside the app.

## Command line

The desktop app accepts arguments even when an instance is running. These PowerShell examples assume you are in the extracted portable folder.

```powershell
.\yPadder.exe --disable
.\yPadder.exe --profile "Typing test"
.\yPadder.exe --enable
.\yPadder.exe --toggle
.\yPadder.exe --minimized
```

`--profile` checks the internal ID first and then the profile name. Check the active profile in the tray before using `--enable`. An unknown name leaves the prior selection in place. `--minimized` starts the app in the background. For an installed copy, use the path to the desktop executable.

The separate Rust console program `yp-cli` runs an **Xpadder file** directly. It is a separate build target in the source repository. Quit the desktop app first to avoid duplicate output. With the Rust build environment configured, run this from the repository root.

```powershell
cargo run --locked -p yp-cli -- run ".\Example.xpadderprofile" --set 1 --rate 250
```

`--set` accepts 1 through 8 and `--rate` accepts 50 through 1000 Hz. Defaults are 1 and 250 Hz. Hold View + Menu for one second to pause or resume. Ctrl+C quits. To monitor input alone, run `cargo run --locked -p yp-input --example monitor`. Press `r` to toggle vibration and `q` to quit.

For a timed [hardware check](Hardware.md), compare polling intervals using the default backend and XInput. Move the sticks and triggers and press some buttons during each run. The final number sets the duration in seconds.

```powershell
cargo run --locked -p yp-input --example hardware_check -- 30
cargo run --locked -p yp-input --example hardware_check -- --xinput 30
```

## New in 1.0.1

Open **Settings → Diagnostics**. Check the active controller, profile selection reason and resolved binding against the latest delivery recorded by Windows. When mapping is off, actions can still appear in the preview. Windows accepting an event does not guarantee that the game used it.

For duplicate input, check the game's native gamepad support and compare behavior with and without Steam Input or another mapper. A running process alone does not establish a conflict. Preview the local JSON report before saving. It contains status and counts and omits device identifiers, paths, profile names, keystrokes and window titles.

## New in 1.1.0

Choose **Set up** next to the controller. Give it a name and icon. For an unknown device, center the sticks and record each physical button and axis separately. Check the preview before saving. Controller setup is independent of the game profile. Copying a layout to a matching device requires confirmation. When identity is ambiguous, first identify the device by pressing a button.

Extra inputs and unrecognized joysticks are experimental. A paddle that mirrors A cannot be bound separately. Check the result again after switching between USB and Bluetooth.

## New in 1.2.0

Under **Settings → Auto profiles**, reorder rules and add window classes or exclusions. Select an open window to see which rules match before saving. Save the rules explicitly.

Open **Compare profiles** from the profile menu to select changes from a backup, another profile or the library. Undo the whole operation in one step. If the source changes, start a fresh comparison. Add action names and notes to bindings, then use **Ctrl+F** to search. Private notes are stripped from shared profiles.

## New in 1.3.0

Open turn calibration under Gyro. Disable mouse acceleration and use a fixed sensitivity. Start measuring, turn horizontally using yPadder, stop and enter the observed angle. The meter counts mouse units. It cannot read the game camera. Calibrate normal and aiming modes separately. The left trigger selects aiming at half travel. With Flick Stick, deflect the stick towards the desired heading. Hold the menu override (left shoulder by default) for classic operation.

Rest the controller on a stable surface during gyro calibration. Use the pause button to suspend gyro input. Three tap zones and four swipe directions are independent of the physical touchpad click. Motion, touch and turn calibration are experimental pending physical sensor and in-game tests.

## New in 1.4.0

In Profile actions, preview which layer supplies each button when holding a layer above a latched layer. Releasing it restores the latch. One-handed mode accepts a modifier before the main button and allows more time. Alternative bindings copy outputs to a free button and stay available after turning off one-handed mode.

Add a snippet to a free digital press binding. Each new press types it once into the focused window. Avoid storing secrets. Review the TOML preview before sharing. Snippets are excluded by default.

## New in 1.5.0

The library has 20 offline profiles. Search by game, executable or Steam app ID. Filter by control scheme or installed Steam games. Check layout, device, game settings and test status. All 20 profiles passed technical validation. In-game verification is pending for every entry. Save a separate copy or compare the selected template with the current profile. Catalog updates preserve your copies.

To contribute, open your profile, choose Suggest a profile in the library, review the TOML including macros and save the file locally. Share it with the project only if you wish. Include the game and build, executable or Steam app ID, keyboard layout, controller, game settings, tested actions, results and date. Verified status requires an in-game test record. Nothing is uploaded automatically.

## New in 1.6.0

For a recognized standard DualSense, open Settings → Diagnostics → Overview and expand the light and trigger controls. Configure a color per layer and separate L2/R2 resistance per profile. Settings are local to the device and transport. Confirm output explicitly for the current connection. Stop all effects revokes permission. Reconnecting requires fresh consent.

**Experimental and off by default.** The tests simulate SDL responses. Color, resistance and reset behavior still need physical testing on both USB and Bluetooth. See the [compatibility table](Compatibility.md).

## New in 2.0.0

### Virtual pads

Gamepad output is **experimental**. Keyboard and mouse profiles run without an extra driver. The optional module requires Windows x64, SDL3 input and an existing ViGEmBus installation. The driver has reached [end of life](https://docs.nefarius.at/projects/ViGEm/End-of-Life/). yPadder does not install, update or remove drivers.

1. Turn mapping off and open **Settings → Virtual pads**. Assign at least one device to each player. Use each device in only one slot. Resolve any pending controller identification first. XInput has four slots in total, including physical controllers.
2. Remap buttons, swap sticks or triggers, invert Y axes and opt into rumble as needed. When sharing one output, all pressed buttons are combined. Each axis uses the strongest deflection and each trigger the highest value. Opposing D-pad directions cancel.
3. Connect the pads and let the controls rest. Wait for the XInput slots in the top bar, then enable forwarding. Keyboard and mouse profiles pause while virtual pads are connected. Disconnecting or using the emergency stop leaves mapping off. Reconnect manually after restarting.
4. Select only the virtual pads in the game. Check native controls, Steam Input and other mappers if inputs appear twice. Avoid moving devices while connecting. Confirm ambiguous identities after reconnecting and release controls briefly.

Physical devices stay visible. The optional HidHide shortcut opens an existing client. Allow the running yPadder executable first. Only select the intended physical controllers. Keep keyboard and mouse accessible. Changes apply system-wide and persist after yPadder exits. To undo, deselect the devices or disable hiding in HidHide before updating or uninstalling.

### Verification and rollback

XInput and SDL3 detected separate analog outputs. Feedback values were received from the virtual devices. Physical rumble and game behavior still need testing. Back up the entire data folder before upgrading. Restore the matching backup when rolling back because older versions may discard newer profile fields.

## New in 2.1.0

The interface starts in English by default. After a recognized upgrade, select **What’s new in 2.1.0** in the editor to see release highlights. **Settings → About** shows the installed version, license texts and links to the guide, source and issue tracker. Public [updates](#updates) work without signing in. The optional GitHub CLI setting is now under **Advanced**.
