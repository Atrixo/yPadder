# Controller measurements on Windows x64

[Deutsch](Hardware.de.md) · [Compatibility](Compatibility.md) · [Test guide](../TESTING.md)

## Two idle Xbox controllers

These measurements come from yPadder 1.0. SDL3 reported one Bluetooth controller with 100% battery and one wired controller. Their device identifiers differed. XInput assigned a slot to each device without providing useful battery readings. The UI leaves the connection type unspecified in this case. [XInput device capabilities](https://learn.microsoft.com/en-us/windows/win32/api/xinput/ns-xinput-xinput_capabilities) alone could not distinguish the active transports on these devices.

| Measurement | SDL3 | XInput |
| --- | ---: | ---: |
| Duration | 120 s | 60 s |
| Polls covering both controllers | 30,000 | 15,000 |
| Average rate | 250 Hz | 250 Hz |
| Extra device queries | 240 | 120 |
| Median poll duration | 44 µs | 12 µs |
| 95th percentile | 85 µs | 15 µs |
| 99th percentile | 166 µs | 26 µs |
| Longest poll | 4.751 ms | 2.828 ms |
| 99th percentile between poll starts | 4.251 ms | 4.261 ms |
| Longest gap between poll starts | 10.289 ms | 7.199 ms |
| Disconnects | 0 | 0 |

The local debug build timed `Backend::poll`. The time between poll starts also includes Windows scheduling. These results describe one machine. End-to-end game latency was outside the measurement. Each device generated an initial state event in each run, with all readings in range.

## Reproduce the measurement

Connect the devices and run the following commands at the repository root. The final number sets the duration in seconds. The check reports the backend used and sends no keyboard, mouse or rumble commands.

```powershell
cargo run --locked -p yp-input --example hardware_check -- 120
cargo run --locked -p yp-input --example hardware_check -- --xinput 60
cargo test --locked -p yp-input --no-default-features
```

A separate portable Windows instance retained two device assignments to different empty profiles. The check also covered a profile created from a template and a backup of an edited profile in the portable data folder.

## Automated checks

- Across 60 simulated seconds at 250 Hz, full UI status snapshots fell from 14,640 to 3,840, a 73.8% reduction in that idle scenario. The regular status message count remained 120. A separate test captured 500 successive button changes immediately. These counts do not measure CPU savings.
- A separate Windows process disables physical SDL drivers and creates two identical virtual devices. The test covers sticks, triggers, buttons, separate rumble callbacks, 250 simultaneous state changes, disconnect under load and reconnection. Run `cargo test --locked -p yp-input --test virtual_gamepads`.
- Multiplayer tests cover simultaneous use, shared held keys, release, disconnect during a simulated ten-minute pause and resuming from neutral.
- Delays of half a second or longer interrupt output. Tests check that mouse movement, wheel, macros and vibration do not replay stale actions on resume.
- Fallback tests cover calibration range, hotplug, discovery, disconnected rumble, battery levels and conflicting transport data.

## Limits

These idle measurements exclude actual button presses, motor response, physical reconnects and game input. DualSense and Switch Pro sensors still need hands-on testing. See the [manual checklist](../TESTING.md) and [virtual output results](Compatibility.md#virtual-controllers).
