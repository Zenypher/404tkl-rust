## Experiment: Fn shortcut behavior (F5–F12)

**Device:** Genesis Thor 404  
**VID:PID:** `331A:501B`  
**Status:** Initial behavioral investigation

### Observations

| Shortcut | Observed behavior                                                                 | USB observation                           |
| -------- | --------------------------------------------------------------------------------- | ----------------------------------------- |
| Fn + F1  | AL Consumer Control Configuration; opens iTunes (configured default media player) | Consumer Control report: `03 83 01`       |
| Fn + F2  | Volume Decrement                                                                  | `03 EA 00`                                |
| Fn + F3  | Volume Increment                                                                  | `03 E9 00`                                |
| Fn + F4  | Mute                                                                              | `03 E2 00`                                |
| Fn + F5  | Stop media playback                                                               | Consumer Control report: `03 B7 00`       |
| Fn + F6  | Previous track                                                                    | Consumer Control report: `03 B6 00`       |
| Fn + F7  | Play/Pause                                                                        | Consumer Control report: `03 CD 00`       |
| Fn + F8  | Next track                                                                        | Consumer Control report: `03 B5 00`       |
| Fn + F9  | Opens email reader                                                                | Consumer Control report: `03 8A 01`       |
| Fn + F10 | Opens calculator                                                                  | Consumer Control report: `03 92 01`       |
| Fn + F11 | Toggles keyboard lighting                                                         | No corresponding report identified so far |
| Fn + F12 | Toggles full keyboard input lock                                                  | No corresponding report identified so far |

### Fn + F11: Lighting toggle

**Observed behavior:**

- Pressing Fn + F11 toggles the keyboard lighting.
- The lighting state resets after disconnecting and reconnecting the keyboard.
- No corresponding USB report has been identified in the current capture.

**Working hypothesis:** The keyboard firmware may handle this shortcut internally.

### Fn + F12: Full keyboard lock

**Observed behavior:**

- Pressing Fn + F12 disables all keyboard input.
- Pressing Fn + F12 again restores normal keyboard operation.
- The lock state resets after disconnecting and reconnecting the keyboard.
- No corresponding USB report has been identified in the current capture.

**Working hypothesis:** The keyboard firmware may maintain a temporary input-lock state.

### Evidence and capture files

- `02_second_interface.pcapng`
- `02_function_key_interface.pcapng`

Further investigation is required to determine whether F11 and F12 are handled entirely by firmware or involve control transfers or vendor-defined reports.

### Consumer Control report lifecycle

Tested Fn+F1 through Fn+F10.

All tested shortcuts follow the same report pattern:

1. A press report containing the corresponding Consumer Usage ID.
2. A release report containing a zero Usage ID.

Report structure:

- Byte 1: Report ID (`0x03`)
- Bytes 2–3: 16-bit little-endian Consumer Usage ID

Release report:

`03 00 00`

Holding Fn+F2 for approximately 3 seconds generated
only one press report, followed by one release report.

**Conclusion:** All tested Consumer Control shortcuts use
the same press/release reporting mechanism.

### Current conclusions

- Fn + F1 through Fn + F10 generate Consumer Control reports using Report ID `0x03`.
- Fn + F11 and Fn + F12 have observable effects, but their communication mechanisms remain unknown.
- Both F11 and F12 states are temporary and reset after reconnection.
- Absence of an identified report does not prove that no USB communication occurs.
