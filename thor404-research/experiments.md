# Genesis Thor 404 — Research Experiments

**Device:** Genesis Thor 404  
**USB VID:PID:** `331A:501B`  
**Purpose:** Record observed USB behavior and document findings relevant to open-source Linux support.

> **Evidence policy:** This document distinguishes direct observations from interpretations and hypotheses. A byte's meaning is only considered confirmed when controlled experiments support it. Unknown fields are intentionally left undocumented rather than guessed.

---

## 1. Fn shortcut behavior (F1–F12)

### Observations

| Shortcut | Observed behavior                                                                                          | USB observation                    |
| -------- | ---------------------------------------------------------------------------------------------------------- | ---------------------------------- |
| Fn + F1  | Consumer Control Configuration; opens the configured default media player (iTunes in the test environment) | `03 83 01`                         |
| Fn + F2  | Volume decrement                                                                                           | `03 EA 00`                         |
| Fn + F3  | Volume increment                                                                                           | `03 E9 00`                         |
| Fn + F4  | Mute                                                                                                       | `03 E2 00`                         |
| Fn + F5  | Stop media playback                                                                                        | `03 B7 00`                         |
| Fn + F6  | Previous track                                                                                             | `03 B6 00`                         |
| Fn + F7  | Play/Pause                                                                                                 | `03 CD 00`                         |
| Fn + F8  | Next track                                                                                                 | `03 B5 00`                         |
| Fn + F9  | Opens email reader                                                                                         | `03 8A 01`                         |
| Fn + F10 | Opens calculator                                                                                           | `03 92 01`                         |
| Fn + F11 | Toggles keyboard lighting                                                                                  | No corresponding report identified |
| Fn + F12 | Toggles full keyboard input lock                                                                           | No corresponding report identified |

### Consumer Control report format

Fn + F1 through Fn + F10 use the same observed report structure:

- Byte 1: Report ID, `0x03`.
- Bytes 2–3: 16-bit Consumer Usage ID, little-endian.

Example:

```text
03 CD 00
```

This is Report ID `0x03` followed by Consumer Usage `0x00CD` (Play/Pause).

The release report is:

```text
03 00 00
```

All tested shortcuts follow a press/release pattern: one report containing the usage ID, followed by a zero-usage release report. Holding Fn + F2 for approximately three seconds produced one press report and one release report in the capture.

### Fn + F11: Lighting toggle

**Observed:**

- Fn + F11 toggles the keyboard lighting.
- The lighting state resets after disconnecting and reconnecting the keyboard.
- No corresponding USB report has been identified in the captures examined so far.

**Working hypothesis:** The shortcut is handled internally by keyboard firmware. This is not yet proven; the absence of an identified report does not rule out other USB communication.

### Fn + F12: Full keyboard input lock

**Observed:**

- Fn + F12 disables keyboard input.
- Pressing Fn + F12 again restores keyboard input.
- The lock state resets after disconnecting and reconnecting the keyboard.
- No corresponding USB report has been identified in the captures examined so far.

**Working hypothesis:** The temporary lock state is handled by keyboard firmware. This remains unverified.

### Evidence files

- `02_second_interface.pcapng`
- `02_function_key_interface.pcapng`

---

## 2. Original Genesis software communication

**Capture:** `03_software_menus.pcapng`  
**Objective:** Identify how the original Genesis software communicates with the keyboard.

### Observations

The software uses HID Feature Reports over USB control endpoint 0, targeting interface 0. The observed requests use a 64-byte report length and Feature Report ID 0.

HID `SET_REPORT` setup packet:

```text
21 09 00 03 00 00 40 00
```

Decoded:

| Field           |    Value | Meaning                                        |
| --------------- | -------: | ---------------------------------------------- |
| `bmRequestType` |   `0x21` | Host-to-device, HID class, interface recipient |
| `bRequest`      |   `0x09` | SET_REPORT                                     |
| `wValue`        | `0x0300` | Feature report, Report ID 0                    |
| `wIndex`        | `0x0000` | Interface 0                                    |
| `wLength`       | `0x0040` | 64 bytes                                       |

HID `GET_REPORT` setup packet:

```text
A1 01 00 03 00 00 40 00
```

Decoded:

| Field           |    Value | Meaning                                        |
| --------------- | -------: | ---------------------------------------------- |
| `bmRequestType` |   `0xA1` | Device-to-host, HID class, interface recipient |
| `bRequest`      |   `0x01` | GET_REPORT                                     |
| `wValue`        | `0x0300` | Feature report, Report ID 0                    |
| `wIndex`        | `0x0000` | Interface 0                                    |
| `wLength`       | `0x0040` | 64-byte response                               |

### Interpretation

The keyboard's lighting configuration protocol uses Feature Reports on interface 0. These are separate from the vendor-defined Input Report ID 5 found in the second HID interface descriptor.

The exact purpose of every Feature Report command and response is not known. The `0x18` and `0x19` values described in the next experiment appear in software-visibility-related traffic; their internal firmware meanings remain unknown.

---

## 3. Software window visibility commands

**Evidence:** `03_software_menus.pcapng` and subsequent controlled visibility captures.

### Controlled observations

Repeatedly showing and hiding the Genesis software window produced this sequence:

| Action                              | First payload bytes |
| ----------------------------------- | ------------------- |
| Open or restore the software window | `04 19 00 00`       |
| Minimize or hide the window         | `04 18 00 00`       |
| Restore the window                  | `04 19 00 00`       |
| Minimize the window again           | `04 18 00 00`       |

The same `0x0418` payload was also observed when closing the software window.

The corresponding GET_REPORT responses observed in the capture began with:

| Request/response context         | First response bytes |
| -------------------------------- | -------------------- |
| Response associated with `04 19` | `04 19 00 01`        |
| Response associated with `04 18` | `04 18 00 01`        |

The remaining bytes in the observed 64-byte reports were zero.

### Additional observation

Minimizing the software did not change the keyboard's current lighting effect.

The software also does not appear to detect a lighting mode selected directly using the keyboard's physical shortcuts. It retains its previously selected mode in its own interface.

### Current conclusion

The `0x19` and `0x18` payload values are consistently associated with the software window becoming visible and hidden, respectively. Their exact meaning to the keyboard firmware is unknown.

These commands have not been shown to control lighting and are not currently a priority for the v1.0 lighting implementation.

---

## 4. Lighting protocol — Feature Report structure

**Relevant captures:**

- `04_lighting_color_switch.pcapng`
- `05_lighting_color_baseline.pcapng`
- `06_lighting_color_red.pcapng`
- `07_lighting_color_green.pcapng`
- `11_spectrum_capture.pcapng`

### Transport

The original Genesis software sends lighting configuration data using:

- USB interface: `0`
- Transfer: HID class control transfer on endpoint 0
- Report type: Feature
- Report ID: `0`
- Payload length: `64` bytes

The SET_REPORT setup packet is:

```text
21 09 00 03 00 00 40 00
```

### Observed 16-byte lighting records

Controlled lighting captures show structured 16-byte records inside the 64-byte Feature Report payload. Several records can be packed into one 64-byte report.

A useful working representation of an observed record is:

| Record-relative offset | Observed value or behavior                                            | Current interpretation                                   |
| ---------------------: | --------------------------------------------------------------------- | -------------------------------------------------------- |
|                    `0` | Values such as `0x01`, `0x07`, `0x08`, `0x09`, `0x0A`, `0x0B`, `0x0C` | Lighting effect identifier                               |
|                    `1` | Changes with red channel                                              | Red component                                            |
|                    `2` | Changes with green channel                                            | Green component                                          |
|                    `3` | Changes with blue channel                                             | Blue component                                           |
|                  `4–7` | Zero in the examined examples                                         | Unknown / reserved                                       |
|                    `8` | `0x00` or `0x01` in multicolor tests                                  | Multicolor option flag for modes that expose this option |
|                    `9` | Values including `0x01` and `0x10`                                    | Brightness                                               |
|                   `10` | Varies between effects and configurations                             | Speed of current lighting mode animation                 |
|                   `11` | `00`–`03` in direction tests                                          | Direction for modes where direction is available         |
|                `12–13` | Zero in the examined examples                                         | Unknown / reserved                                       |
|                `14–15` | `AA 55` in the examined examples                                      | Repeated record-ending bytes; purpose not established    |

**Important:** Offsets in this table are relative to the beginning of each 16-byte record, not the beginning of the entire 64-byte report.

The record structure is an experimentally useful model, not a complete specification of every mode.

### Known effect identifiers

The following identifiers have been observed in lighting records and associated with these effects through the software's selected mode:

| Effect identifier | Genesis software effect |
| ----------------: | ----------------------- |
|            `0x01` | Static                  |
|            `0x07` | Breathing               |
|            `0x08` | Neon                    |
|            `0x09` | Spectrum                |
|            `0x0A` | Rainbow                 |
|            `0x0B` | Prismo                  |
|            `0x0C` | Circle                  |

Other effect identifiers appear in multi-record writes, but their mappings have not yet been verified. Do not assume that the software's menu order corresponds directly to consecutive identifiers.

---

## 5. Lighting color — RGB channel identification

### Experiment: White to light blue

**Capture:** `04_lighting_color_switch.pcapng`  
**Action:** Changed the lighting color from white to light blue.

A candidate lighting record contained:

```text
0A 5A FF FF 00 00 00 00 00 10 03 02 00 00 AA 55
```

### Experiment: Light blue to red

**Capture:** `06_lighting_color_red.pcapng`  
**Action:** Changed the lighting color from light blue to red.

The corresponding record contained:

```text
0A FF 00 00 00 00 00 00 00 10 03 02 00 00 AA 55
```

### Further color tests

Additional controlled tests produced:

| Selected color | Record bytes (effect ID + RGB) |
| -------------- | ------------------------------ |
| Light blue     | `0A 5A FF FF`                  |
| Red            | `0A FF 00 00`                  |
| Green          | `0A 00 FF 00`                  |
| Blue           | `0A 00 00 FF`                  |
| White          | `0A FF FF FF`                  |

### Conclusion

The three bytes immediately following the effect identifier represent RGB channels in this order:

- Record offset `1`: Red
- Record offset `2`: Green
- Record offset `3`: Blue

This interpretation is supported by separate red, green, blue, white and light-blue tests.

The same RGB values have also appeared in other records within the 64-byte payload. Therefore, a single report may contain multiple lighting records with their own color values.

---

## 6. Lighting brightness

**Experiment:** Changed the brightness while keeping the selected color white.

Observed records included:

Maximum brightness:

```text
0A FF FF FF 00 00 00 00 00 10 03 02 00 00 AA 55
```

A lower brightness setting:

```text
0A FF FF FF 00 00 00 00 00 06 03 02 00 00 AA 55
```

### Conclusion

- Record offset `9` changes with the brightness control.
- The software exposes 16 brightness levels.
- `0x10` was observed at maximum brightness.
- `0x06` was observed at a lower brightness setting.

The complete mapping between all 16 UI levels and their encoded values has not yet been documented.

---

## 7. Multicolor option

**Observed behavior:**

- The Genesis software exposes a Multicolor checkbox for some effects.
- Record offset `8` changes from `0x00` to `0x01` when the option is enabled in the tested modes.
- The RGB values remain unchanged when the option is enabled.
- Disabling the option restores the selected single color.
- The color picker is unavailable while Multicolor is enabled in the tested interface.

**Important exception:** Neon produces an inherently multicolored effect even when record offset `8` is `0x00`. Therefore, this byte represents the software's Multicolor option for supported modes; it is not a universal indicator that an effect is or is not multicolored.

The speed setting was observed to remain available across the tested manual-color and multicolor configurations.

---

## 8. Lighting direction

Direction tests identified changes at record-relative offset `11`.

| Direction | Observed value |
| --------- | -------------: |
| Right     |         `0x00` |
| Left      |         `0x01` |
| Up        |         `0x02` |
| Down      |         `0x03` |

Direction options are effect-dependent:

- Left and Right were available for Prismo.
- Up and Down were available for Rainbow.

These values should only be applied to modes that expose the corresponding direction control.

---

## 9. Multi-record Feature Report writes

**Capture:** `11_spectrum_capture.pcapng`

The capture contains sequences of 64-byte Feature Report writes holding four consecutive 16-byte records each.

The observed batch includes records with identifiers from `0x01` through `0x13`, followed by a record beginning with `0x80`.

A later write contains a single 16-byte record beginning with:

```text
09 FF FF FF 00 00 00 00 00 10 03 00 00 00 AA 55
```

followed by 48 zero bytes.

### Current interpretation

The software appears to use both:

- Multi-record writes containing several lighting records.
- Single-record writes containing one populated record and padding.

The precise purpose of the batch operation is not established. It may represent a group of effect configurations or presets, but this remains a hypothesis.

The record beginning with `0x09` also appears in both multi-record and single-record writes. This is evidence that the same record format can be used in different write layouts.

---

## 10. Current v1.0 lighting findings

| Capability                          | Status                                              |
| ----------------------------------- | --------------------------------------------------- |
| Feature Report transport            | Identified                                          |
| 64-byte Feature Report payload      | Identified                                          |
| 16-byte lighting record pattern     | Observed                                            |
| RGB channel order                   | Verified: RGB                                       |
| Static effect identifier            | Identified: `0x01`                                  |
| Breathing effect identifier         | Identified: `0x07`                                  |
| Neon effect identifier              | Identified: `0x08`                                  |
| Spectrum effect identifier          | Identified: `0x09`                                  |
| Rainbow effect identifier           | Identified: `0x0A`                                  |
| Prismo effect identifier            | Identified: `0x0B`                                  |
| Circle effect identifier            | Identified: `0x0C`                                  |
| Brightness field                    | Identified at record offset `9`                     |
| Multicolor option field             | Identified at record offset `8` for supported modes |
| Direction field                     | Identified at record offset `11` for tested modes   |
| Speed field                         | Not conclusively identified                         |
| Remaining effect identifiers        | Not mapped                                          |
| Complete record semantics           | Not documented                                      |
| Device-side lighting state readback | Not established                                     |

### Next practical research priorities

1. Map the remaining lighting effects to their identifiers.
2. Determine the speed field and its value range.
3. Map all brightness UI levels to encoded values.
4. Verify the parameters supported by each effect.
5. Implement the confirmed lighting record format in the Rust project.
6. Test applying settings and restoring them on Linux.

---

## Evidence files

The following captures are referenced in this document:

- `02_second_interface.pcapng`
- `02_function_key_interface.pcapng`
- `03_software_menus.pcapng`
- `04_lighting_color_switch.pcapng`
- `05_lighting_color_baseline.pcapng`
- `06_lighting_color_red.pcapng`
- `07_lighting_color_green.pcapng`
- `11_spectrum_capture.pcapng`

Capture filenames refer to the original research files. Keep the captures alongside this document in `thor404-research/captures/`.
