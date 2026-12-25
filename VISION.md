# Project direction

[Deutsch](VISION.de.md) · [User guide](docs/Guide.md) · [Verification](TESTING.md)

yPadder lets people control Windows applications and games with a controller. Users should be able to inspect a binding before sending input, stop output immediately, and switch between prepared profiles without a mouse.

## Current scope

| Area | What users can do | What to check |
| --- | --- | --- |
| Input | Identify a controller, map physical controls, calibrate axes and inspect live input | Firmware, drivers and transport determine what is available. A device ID may refer to a port or slot. |
| Mapping | Bind keys, mouse actions, sequences, layers, macros and radial menus | Timing and conflicting bindings affect results. Diagnostics shows the winning action. |
| Access | Use one-handed modifiers, alternate bindings, couch controls and an on-screen keyboard | Test the chosen layout and emergency shortcut before enabling output. |
| Profiles | Switch by application or window, inspect rule priority, compare edits and restore backups | Confirm the target window and profile when several rules match. |
| Compatibility | Import Xpadder files, save the original, copy a game template and share a reviewed file | Check conversion warnings and game-specific controls. |
| Output | Send Windows keyboard and mouse events or opt into virtual controllers | Windows accepting a command cannot prove that a game acted on it. |

## Development priorities

1. Preserve existing profiles and release held input across disconnects, changes of focus, pauses and shutdown.
2. Keep the default setup local and usable without extra controller drivers. Make network access and experimental hardware effects explicit.
3. Default to English. Keep German selectable and respect saved language, layout and user-defined names.
4. Distinguish technical checks, simulated inputs and physical tests in every compatibility claim.
5. Confirm real game behavior before marking a library profile as tested. Track physical controller results by model and connection.
6. Evaluate maintained virtual controller drivers, distribution rights, costs and removal before changing the experimental backend.

The [compatibility table](docs/Compatibility.md) tracks known limits. The [original planning notes](VISION.de.md) describe the early milestones. The current guide and tests describe the implemented behavior.
