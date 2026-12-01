#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod telemetry;

use tauri::Manager;
use telemetry::MockTelemetry;

fn main() {
    tauri::Builder::default()
        .manage(MockTelemetry::default())
        .invoke_handler(tauri::generate_handler![
            telemetry::start_mock_telemetry,
            telemetry::stop_mock_telemetry
        ])
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                window.state::<MockTelemetry>().stop_all();
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to run T210 Link");
}
