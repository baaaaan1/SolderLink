#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod telemetry;
mod usb_frame;
mod usb_telemetry;
mod window_placement;

use tauri::Manager;
use telemetry::MockTelemetry;
use usb_telemetry::UsbTelemetry;

fn main() {
    tauri::Builder::default()
        .manage(MockTelemetry::default())
        .manage(UsbTelemetry::default())
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let path = app
                    .path()
                    .app_local_data_dir()?
                    .join("window-placement.json");
                window_placement::restore_and_watch(&window, path)?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            telemetry::start_mock_telemetry,
            telemetry::stop_mock_telemetry,
            usb_telemetry::list_usb_ports,
            usb_telemetry::connect_usb_telemetry,
            usb_telemetry::disconnect_usb_telemetry,
            window_placement::resize_window
        ])
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                window.state::<MockTelemetry>().stop_all();
                let app = window.app_handle().clone();
                tauri::async_runtime::spawn_blocking(move || {
                    app.state::<UsbTelemetry>().stop_all();
                });
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to run T210 Link");
}
