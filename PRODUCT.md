# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

SolderLink is intended for technicians who repair cell phones, laptops, desktop computers, and other electronics, including those working at service centers and repair shops. They use it at the bench to monitor an ABToolkit T210 High-End and investigate station or USB connection problems.

## Product Purpose

SolderLink helps users see how an ABToolkit T210 High-End is behaving, inspect connection and device problems, and review recent readings. A successful monitoring session lets the user tell which source is active, whether it is delivering fresh data, and what the station reported around a change or fault.

## Positioning

SolderLink is the desktop companion for the ABToolkit T210, T115, T245, and T12 product line. Live USB currently supports the T210 High-End. Live USB reads `main_off_only` diagnostics and uses matching `t210_ui` reports for additional readings and read-only station settings. The legacy T210 Connect CSV is a separate format.

## Operating Context

- The Svelte frontend runs in a Tauri v2 Windows desktop app using Edge WebView2. Live USB and station firmware maintenance depend on the desktop host and compatible hardware.
- At the bench, users enable USB Monitoring on the station, select a COM port, and connect. After a cable interruption, users can refresh and reconnect from the Connection menu. Optional automatic reconnect uses a saved USB device identity where available.
- Monitor shows recent actual temperature, setpoint, and heater duty on a shared time axis as data is available. Pause freezes the displayed readings and charts while capture and connection tracking continue. Diagnostics exposes firmware and USB connection details.
- Mock mode lets users try the monitor without hardware and exercise heat-up, standby, sleep, faults, stale data, and disconnects.

## Capabilities and Constraints

- Display unavailable readings as `—` and preserve valid zero values. Discard aborted frames, leave gaps for invalid, stale, or missing samples, and label estimates as estimates.
- The station firmware workflow in the repository uses a compatible USB v2 bootloader, a signed `.t210` v2 package, and a trusted release public key. Gate installation on protocol and package compatibility and device confirmation that the heater is off. The updater owns the connection through bootloader handoff and verifies the expected application firmware version after reconnecting. Report the failed phase and the supported recovery action when needed.
- Station firmware updates and desktop application updates are separate workflows. Release verification for station firmware includes physical Windows testing of unplug and replug behavior, bootloader handoff, and recovery.

## Brand Commitments

- The application name is **SolderLink**. Live USB currently supports the **ABToolkit T210 High-End**.
- Preserve the existing bench-instrument layout when refining the monitor. Keep **Live USB**, **Mock**, **Monitor**, **Diagnostics**, and **Firmware** recognizable across the interface and documentation.
- The interface supports English and Bahasa Indonesia. English is the default, and the language choice persists.

## Evidence on Hand

- [Usage guide](docs/penggunaan.md) for station setup, monitor controls, reconnect, and update recovery.
- [USB telemetry reference](docs/telemetri-usb.md) for protocol fields, data provenance, estimates, and availability rules.
- [Parser fixtures](src-tauri/tests/fixtures) include `main_off_only` output from firmware host tests, physical COM4 captures of complete and compact `t210_ui` reports, and a legacy CSV capture used to verify that it is ignored. The [testing guide](docs/pengujian.md) records their provenance and Windows hardware checks.

## Product Principles

- Make the telemetry source, freshness, and availability clear wherever users interpret a reading.
- Help users investigate a bench event without interrupting capture.
- Make simulation recognizable throughout the monitoring workflow.
- Let the station confirm firmware installation readiness and success. Give users a specific recovery action when the device and updater support it.

## Accessibility & Inclusion

Keep the menu usable by keyboard, including focus restoration when it closes, and keep connection and status information available in the compact desktop window.
