# Genesis Thor 404 TKL -

Research and documentation for controlling the **Genesis Thor 404 TKL** keyboard on Linux (and later Windows), with the goal of building an open-source **CLI** and **GUI** in **Rust**.

## Goal

Replace the official Windows-only Genesis software with an open tool that can configure:

- RGB lighting (modes, brightness, speed, colors, per-key)
- Custom key assignments
- Gaming mode
- Macros
- Profiles

## Status

🔬 **Research phase.** Nothing is implemented yet.

- [ ] Identify the device (VID:PID, interfaces, HID report descriptors)
- [ ] Search for prior art
- [ ] Set up USB capture (Wireshark + USBPcap on Windows, or usbmon on Linux)
- [ ] Reverse engineer lighting
- [ ] Reverse engineer profiles and saving
- [ ] Reverse engineer key remapping
- [ ] Reverse engineer macros
- [ ] Reverse engineer gaming mode
- [ ] Write the protocol spec
- [ ] Prototype by replaying packets on Linux
- [ ] Build the Rust library, CLI and GUI

## Device

|                   |                      |
| ----------------- | -------------------- |
| Model             | Genesis Thor 404 TKL |
| VID:PID           | 331A:501B            |
| Interfaces        | _TBD_                |
| Chipset           | _TBD_                |
| Official software | Windows only         |

## Approach

1. Run the official Genesis software on Windows.
2. Capture the USB traffic between the software and the keyboard.
3. Change one setting at a time and compare the captures.
4. Document the protocol in `protocol.md`.
5. Verify the findings by replaying packets on Linux.
6. Implement the protocol in Rust.

## Repository layout

```
.
├── thor404-cli/              # command-line tool
├── thor404-core/             # protocol (packet builders, parsers, checksums), no I/O
├── thor404-gui/              # graphical interface application
├── thor404-hid/              # transport (hidapi)
├── thor404-research/         # lsusb dumps, captures, logs and scripts
└── README.md                 # current file
```

## Safety

- Do **not** capture, replay or send firmware-update or bootloader commands. A wrong write can brick the keyboard.
- Start with harmless writes such as lighting mode and brightness.

## License

Licensed under GPL-3.0-or-later. See [LICENSE](LICENSE)
