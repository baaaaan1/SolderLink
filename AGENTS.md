# AGENTS.md

## Project

App name: T210 Link.
Windows desktop companion for the ABToolkit T210 High-End soldering station.
Stack: Tauri v2, Svelte 5, TypeScript, and Rust.
Current workflows: mock telemetry and live USB diagnostics. USB firmware
updates are planned.

## Architecture

- Rust owns USB device discovery, serial I/O, telemetry parsing, connection
  state, reconnect, and firmware updates.
- Svelte owns charts, view state, and user interactions. Render device and
  updater state reported by Rust.
- Use typed Tauri commands for actions and Tauri Channels for live telemetry
  and update progress. Release subscriptions when the view is destroyed.
- Keep serial I/O and firmware transfer off the UI thread. Use one owner
  per device connection and release the serial handle before the updater
  takes ownership.
- Rust restores the normal window size and position from app-local data.
  The main window capability is defined in `src-tauri/capabilities/main-window.json`.
- Use `svelte-code-writer` when editing Svelte components and `tauri-ipc`
  when changing the Rust/frontend interface. Preserve the bench-instrument
  layout when applying Hallmark.

## Telemetry and charts

- Use `T210-High-End` firmware source and captured device output as the
  protocol reference. Treat the legacy T210 Connect CSV as a separate format.
- The current `main_off_only` build exposes diagnostic telemetry. Display
  available metrics and label estimates. Show unavailable tip temperature,
  setpoint, or heater duty as `—` until the firmware reports valid values.
- Live USB reconnect currently uses **Refresh** and **Connect** in the
  **Connection** menu after the cable is reattached.
- Discard aborted frames. Render gaps for invalid, stale, or missing samples.
  Preserve the difference between zero and missing data.
- Keep a bounded chart history. Use a shared time axis for temperature and
  heater duty. `Pause View` freezes rendering while capture continues.
- Keep mock telemetry explicit and visibly labeled. Use it to exercise
  startup, sleep, faults, stale data, and disconnect without hardware.

## USB firmware update

- Gate flashing on confirmed updater support, target/package compatibility,
  and heater OFF confirmed by the device. Keep flashing unavailable when
  the required checks cannot be completed.
- Run one update per device at a time. Suspend monitor reconnect while the
  updater owns the device. Handle bootloader re-enumeration and use the
  identity information provided by the supported update protocol.
- Report actual phases and results. Confirm success after the application
  reconnects and reports the expected firmware version. On failure, show
  the failed phase and the recovery action supported by the updater.
- Keep device firmware update logic separate from desktop app self-updates.

## Verification

- Run the frontend check script defined in `package.json` for UI changes.
- For Rust changes, run `cargo fmt --check` and `cargo test` from `src-tauri`.
- Cover parser and updater regressions with captured frames or a mock
  transport. Exercise unplug/replug and bootloader handoff on Windows
  hardware when verifying a firmware update release.
- State which checks ran and which hardware behavior remains unverified.
