# Controller compatibility on Windows

[Deutsch](Compatibility.de.md) · [User guide](Guide.md) · [Measurements](Hardware.md)

The table describes inputs that yPadder can map **when the controller reports them separately**. Firmware, driver and transport can change what Windows exposes. A paddle that mirrors A cannot act as an independent button. “Untested” means there is no recorded physical test for that combination.

| Device | Connection | Inputs | Sensors | Rumble | Light bar and trigger resistance | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| Sony DualSense 054C:0CE6 | USB | Buttons, sticks, triggers, touchpad click, mic button if reported | Gyro and touch if exposed | Untested | Experimental | Simulated only |
| Sony DualSense 054C:0CE6 | Bluetooth | Same controls, report mode dependent | Gyro and touch if exposed | Untested | Experimental | Simulated only |
| DualSense Edge | USB or Bluetooth | Standard inputs and independent back buttons if exposed | If exposed | Untested | Excluded | No physical test |
| Xbox controller | USB | Buttons, sticks, triggers and independent extra buttons | No measurements | Untested | Excluded | Detected and polled at rest |
| Xbox controller | Bluetooth | Buttons, sticks, triggers and independent extra buttons | No measurements | Untested | Excluded | Detected and polled at rest |
| DualShock 4 | USB or Bluetooth | Standard inputs and touchpad click | Gyro and touch if exposed | Untested | Excluded | No physical test |
| Switch Pro | USB or Bluetooth | Standard inputs and extra buttons if exposed | Gyro if exposed | Untested | Excluded | No physical test |
| Unknown SDL joystick | Device dependent | Buttons, axes and hats via device setup | Unverified | Untested | Excluded | Virtual inputs tested |
| SDL test devices | Virtual | Separate inputs, paddle and reconnect | No measurements | Callbacks tested | No physical output | Automated |
| XInput fallback | Slot | Standard buttons, sticks and triggers | No sensor data | As reported | Excluded | Two idle Xbox devices detected |

## DualSense effects

Effects are experimental and off by default. A successful SDL call confirms that the software accepted the request. Physical colors and resistance still need testing on both USB and Bluetooth.

1. Connect a standard DualSense, resolve any pending identity prompt and open a profile. In multiplayer, use the profile assigned to that device.
2. Open **Settings → Diagnostics → Overview**. Look for DualSense USB or Bluetooth. The panel requires the standard Sony ID, SDL3 HIDAPI, the PS5 controller type, a known transport and an RGB light bar.
3. Choose a color for each layer and set L2 and R2 independently from 0 to 8. Zero turns resistance off. Start at level 1. Resistance applies across the profile and starts at the third of ten travel zones.
4. Save the settings. To send effects to the device, explicitly enable them for this connection and confirm. If mapping is active, the change can take effect immediately.
5. Stop all effects to revoke permission for that controller. Reset and save to remove stored values for the selected profile and transport.

`dualsense.json` lives beside the local or portable settings. Values are kept separately by device ID, transport and profile. Permission lasts only for the current connection. Shared profiles exclude these preferences. Recheck layer colors after reordering layers.

### Reset behavior

On mapping shutdown, setup, calibration, resume protection, switching to a profile without permission or normal exit, yPadder requests RGB 0/0/0 and disables resistance on previously used channels. This cannot restore another application's exact light color.

If SDL rejects an effect, yPadder revokes permission for that device and requests a reset. It retries at most once per second while running and up to three times when quitting. A crash or broken connection can interrupt the reset. Reconnection always starts without permission.

[Enhanced SDL reports](https://wiki.libsdl.org/SDL3/SDL_HINT_JOYSTICK_ENHANCED_REPORTS) can affect other DirectInput apps over Bluetooth until reconnection. Light changes can be delayed during setup. yPadder leaves the global report mode unchanged. The implementation uses [SDL_SetGamepadLED](https://wiki.libsdl.org/SDL3/SDL_SetGamepadLED) and [SDL_SendGamepadEffect](https://wiki.libsdl.org/SDL3/SDL_SendGamepadEffect). The [SDL PS5 driver](https://github.com/libsdl-org/SDL/blob/release-3.4.18/src/joystick/hidapi/SDL_hidapi_ps5.c) handles USB and Bluetooth framing. See the [SDL discussion](https://github.com/libsdl-org/SDL/issues/5125) and [trigger effect reference](https://gist.github.com/Nielk1/6d54cc2c00d2201ccb8c2720ad7538db).

### Physical checks still needed

Record separate USB and Bluetooth runs. Note the controller model, firmware, OS, SDL version and other active mappers. Test buttons, gyro, touchpad, rumble, two layer colors and independent trigger responses. Stop mapping, switch profiles and quit. On a second run, disconnect with effects active and verify that the device requires fresh permission after reconnecting. Record the observed result before changing any claim in this table.

For simulated tests, run `cargo test --locked -p yp-input --lib dualsense`, `cargo test --locked -p yp-app --lib runtime::dualsense` and `npm run test:ui --prefix app -- tests/dualsense.spec.ts`.

## Virtual controllers

| Configuration | Verified | Still open |
| --- | --- | --- |
| ViGEmBus 1.21.442.0, Windows x64, two virtual Xbox 360 pads | The local driver signature was checked. XInput and SDL3 detected two extra outputs alongside two existing Xbox devices. Analog input and vibration requests reached their respective slots. | Real games, physical reconnects and motor response |
| Multiple devices sharing one output | Simulated sources | Two people playing together |
| External HidHide configuration client | Simulated controls. No automatic changes to device visibility. | Visibility and reversal in a game |

### Drivers and removal

[ViGEmBus is no longer maintained](https://docs.nefarius.at/projects/ViGEm/End-of-Life/). The experimental module connects to an existing installation through [vigem-client 0.1.4](https://crates.io/crates/vigem-client/0.1.4). The client’s MIT license is available under Virtual pads. yPadder distributes no driver files, installs no service and requires no license purchase for this module.

The optional [HidHide client](https://github.com/nefarius/HidHide/blob/master/INSTALL_LAYOUT.md) opens only on request. Before removing yPadder, undo any manual device selection in HidHide. Quit the app, back up your data and uninstall the installed edition or remove the portable folder. Existing drivers remain available to other applications. Check what depends on them before removing drivers separately. Third-party driver installation and removal have not been tested.

[libvirtualhid](https://app.lizardbyte.dev/libvirtualhid/virtual-hid-driver/) requires a Windows license for virtual gamepads. No license was purchased. Integration costs, distribution rights and XInput support for this use remain unconfirmed.

### Connection failure

During setup yPadder checks new XInput slots with minimal axis values of 1 and −1 followed by neutral. Ambiguous results cancel startup. The app checks whether a new Xbox 360 device belongs to the virtual bus. An unknown device origin may require disconnecting virtual output before selecting the device again.

A missing report stream returns output to neutral. The helper frees the virtual devices when the connection closes. A failed connection leaves mapping off. Driver and external HidHide settings remain unchanged.
