# Genesis Thor 404 — HID Report Descriptors

## Hardware identification

- Product: Genesis Thor 404
- VID: 0x331A
- PID: 0x501B
- USB interfaces: 2
- USB class: HID

## Interface 0 — Keyboard

- Interface number: 0
- HID subclass: Boot Interface
- HID protocol: Keyboard
- Report descriptor length: 79 bytes
- Endpoint: 0x81 (Interrupt IN)

## Interface 1 — Mouse

- Interface number: 1
- HID subclass: Boot Interface
- HID protocol: Mouse
- Report descriptor length: 158 bytes
- Endpoint: 0x82 (Interrupt IN)

## Preliminary findings

Interface 0:

- Keyboard input reports
- Keyboard LED output fields
- Consumer Control collection
- 64-byte Feature Report

Interface 1:

- Report ID 1: Keyboard input
- Report ID 2: System Control
- Report ID 3: Consumer Control
- Report ID 5: Vendor-defined input
- Report ID 6: Mouse input

## Unknowns

- Purpose of the Feature Report on interface 0
- Purpose of vendor-defined Report ID 5
- Whether either report is used by Genesis configuration software
- Whether configuration commands use HID Feature Reports or another mechanism

## Evidence

- Capture: captures/00_enumeration.pcapng
- Report descriptor lengths match USBTreeView.
- Raw descriptor bytes extracted from USBPcap capture.
