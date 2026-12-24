#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_update;
mod station_firmware;
mod station_serial_history;
mod telemetry;
mod usb_frame;
mod usb_telemetry;
mod window_placement;

use station_serial_history::StationSerialHistory;
use tauri::Manager;
use telemetry::MockTelemetry;
use usb_telemetry::UsbTelemetry;

#[tauri::command]
fn open_project_repository() -> Result<(), String> {
    tauri_plugin_opener::open_url("https://github.com/baaaaan1/SolderLink", None::<&str>)
        .map_err(|error| error.to_string())
}

fn main() {
    let mut context = tauri::generate_context!();
    if cfg!(windows) && tauri::is_dev() {
        // Keep the development WebView2 profile independent of the installed app.
        let config = context.config_mut();
        if let Some(main) = config
            .app
            .windows
            .iter_mut()
            .find(|window| window.label == "main")
        {
            main.data_directory = Some(std::path::Path::new(&config.identifier).join("dev"));
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(app_update::AppUpdater::default())
        .manage(MockTelemetry::default())
        .manage(UsbTelemetry::default())
        .setup(|app| {
            let local_data_dir = app.path().app_local_data_dir()?;
            app.manage(StationSerialHistory::new(&local_data_dir));
            if let Some(window) = app.get_webview_window("main") {
                let path = local_data_dir.join("window-placement.json");
                app.manage(window_placement::restore_and_watch(&window, path)?);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_project_repository,
            app_update::check_app_update,
            app_update::download_app_update,
            app_update::install_app_update,
            telemetry::start_mock_telemetry,
            telemetry::stop_mock_telemetry,
            usb_telemetry::list_usb_ports,
            usb_telemetry::connect_usb_telemetry,
            usb_telemetry::disconnect_usb_telemetry,
            usb_telemetry::set_usb_auto_reconnect,
            station_serial_history::list_station_usb_serials,
            station_firmware::validate_station_firmware,
            station_firmware::update_station_firmware,
            window_placement::resize_window,
            window_placement::resize_window_width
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
        .run(context)
        .expect("failed to run SolderLink");
}
