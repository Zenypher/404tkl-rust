# Genesis Thor 404 TKL Keyboard Specifications

## 1. Device Identification

| Property          | Value                |
| ----------------- | -------------------- |
| Product           | Genesis Thor 404 TKL |
| VID               | 0x331A               |
| PID               | 0x501B               |
| Manufacturer      | IMPAKT S.A.          |
| Device Revision   | 0x0107               |
| USB Specification | 2.0                  |
| USB Speed         | Full-Speed           |
| Configurations    | 1                    |
| Interfaces        | 2                    |
| Max Power         | 100 mA               |

## 2. USB Configuration

- Configuration Value: 1
- Total Descriptor Lengt: 59 bytes
- Number of Interfaces: 2
- Remote Wakeup: Supported
- Self Powered: No

## 3. Interface 0 - Keyboard

| Property                 | Value                 |
| ------------------------ | --------------------- |
| Class                    | HID (0x03)            |
| Subclass                 | Boot Interface (0x01) |
| Protocol                 | Keyboard (0x01)       |
| HID Version              | 1.11                  |
| Report Descriptor Length | 79 bytes              |
| Endpoint                 | 0x81                  |
| Direction                | IN                    |
| Transfer                 | Interrupt             |
| Max Packet Size          | 16 bytes              |
| Polling Interval         | 1 ms                  |

## 4. Interface 1 - Mouse

| Property                 | Value                 |
| ------------------------ | --------------------- |
| Class                    | HID (0x03)            |
| Subclass                 | Boot Interface (0x01) |
| Protocol                 | Mouse (0x02)          |
| HID Version              | 1.11                  |
| Report Descriptor Length | 158 bytes             |
| Endpoint                 | 0x82                  |
| Direction                | IN                    |
| Transfer                 | Interrupt             |
| Max Packet Size          | 16 bytes              |
| Polling Interval         | 1 ms                  |

## 5. Outstanding Research

- [ ] Retrieve Interface 0 report descriptor.
- [ ] Retrieve Interface 1 report descriptor.
- [ ] Decode both HID descriptors.
- [ ] Determine whether configuration commands use HID control transfers or another communication mechanism.

## 6. Current Conclusions

The keyboard exposes two HID boot interfaces:
one keyboard interface and one mouse interface.

No dedicated interrupt OUT endpoint is declared
in the supplied configuration descriptor.

The configuration protocol remains unknown.
