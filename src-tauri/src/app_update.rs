use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{ipc::Channel, Manager, State, WebviewWindow};
use tauri_plugin_updater::{Update, UpdaterExt};
use tokio::sync::Mutex;

use crate::{usb_telemetry::UsbTelemetry, window_placement::WindowPlacement};

const CHECK_TIMEOUT: Duration = Duration::from_secs(15);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);
const BUSY: &str = "An app update operation is already running.";

#[derive(Default)]
pub(crate) struct AppUpdater(Mutex<Option<PendingUpdate>>);

struct PendingUpdate {
    update: Update,
    installer: Option<Arc<Vec<u8>>>,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub(crate) enum AppUpdateCheck {
    Unavailable,
    Current,
    Available {
        version: String,
        notes: Option<String>,
    },
}

#[derive(Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum AppUpdateProgress {
    Started { total_bytes: Option<u64> },
    Progress { downloaded_bytes: usize },
}

#[tauri::command]
pub(crate) async fn check_app_update(
    window: WebviewWindow,
    state: State<'_, AppUpdater>,
) -> Result<AppUpdateCheck, String> {
    let mut pending = state.0.try_lock().map_err(|_| BUSY)?;
    *pending = None;
    let configured = window
        .config()
        .plugins
        .0
        .get("updater")
        .and_then(|config| config.get("pubkey"))
        .and_then(|key| key.as_str())
        .is_some_and(|key| !key.trim().is_empty());
    if !configured {
        return Ok(AppUpdateCheck::Unavailable);
    }

    let before_exit = window.clone();
    let updater = window
        .updater_builder()
        .timeout(CHECK_TIMEOUT)
        .on_before_exit(move || {
            if let Some(placement) = before_exit.try_state::<WindowPlacement>() {
                placement.save_from(&before_exit);
            }
            before_exit.state::<UsbTelemetry>().stop_all();
        })
        .build()
        .map_err(|error| format!("Could not prepare the app updater: {error}"))?;
    let Some(mut update) = updater
        .check()
        .await
        .map_err(|error| format!("Could not check GitHub Releases: {error}"))?
    else {
        return Ok(AppUpdateCheck::Current);
    };

    let result = AppUpdateCheck::Available {
        version: update.version.clone(),
        notes: update.body.clone(),
    };
    update.timeout = Some(DOWNLOAD_TIMEOUT);
    *pending = Some(PendingUpdate {
        update,
        installer: None,
    });
    Ok(result)
}

#[tauri::command]
pub(crate) async fn download_app_update(
    state: State<'_, AppUpdater>,
    on_progress: Channel<AppUpdateProgress>,
) -> Result<(), String> {
    let mut pending = state.0.try_lock().map_err(|_| BUSY)?;
    let pending = pending.as_mut().ok_or("Check for an app update first.")?;
    if pending.installer.is_some() {
        return Ok(());
    }

    let mut downloaded_bytes = 0;
    let mut last_report = None::<Instant>;
    let installer = pending
        .update
        .download(
            |chunk_size, total_bytes| {
                if last_report.is_none() {
                    let _ = on_progress.send(AppUpdateProgress::Started { total_bytes });
                }
                downloaded_bytes += chunk_size;
                let now = Instant::now();
                if last_report.is_none_or(|last| now.duration_since(last) >= PROGRESS_INTERVAL) {
                    let _ = on_progress.send(AppUpdateProgress::Progress { downloaded_bytes });
                    last_report = Some(now);
                }
            },
            || {},
        )
        .await
        .map_err(|error| format!("Could not download or verify the app update: {error}"))?;
    let _ = on_progress.send(AppUpdateProgress::Progress {
        downloaded_bytes: installer.len(),
    });
    pending.installer = Some(Arc::new(installer));
    Ok(())
}

#[tauri::command]
pub(crate) async fn install_app_update(state: State<'_, AppUpdater>) -> Result<(), String> {
    let mut pending = state.0.try_lock().map_err(|_| BUSY)?;
    let candidate = pending.as_ref().ok_or("Check for an app update first.")?;
    let installer = candidate
        .installer
        .clone()
        .ok_or("Download the app update before installing it.")?;
    let update = candidate.update.clone();
    // NSIS closes the app after it launches successfully. Keep the download on failure.
    tauri::async_runtime::spawn_blocking(move || update.install(installer.as_slice()))
        .await
        .map_err(|error| format!("Could not start the installer: {error}"))?
        .map_err(|error| format!("Could not install the app update: {error}"))?;
    *pending = None;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
    };

    use serde_json::json;
    use tauri::test::{mock_builder, mock_context, noop_assets};

    use super::*;

    // Signed as 0.2.0 with a disposable key. The fixture is never executed.
    const PACKAGE: &[u8] = b"T210 Link updater fixture\n";
    const PUBLIC_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEI3NUU5MjJGQjdFNUU4OEIKUldTTDZPVzNMNUpldCt1Q3NwWUJqL2FuTHJPRWQvNEY1dDhZT0x0bWVFcXRFVmFYbjNNYThLZnEK";
    const SIGNATURE: &str = concat!(
        "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkK",
        "UlVTTDZPVzNMNUpldCs5ZVhISDZSSmdwNVFNMzg4NGFnQWhwWEx4VCtNVWZWTVFsWWhn",
        "MGprb0ZHRWw0OHVLK3hLQ1I5Tmx2UkU2cE84cXl1a215VkRkZ3dPaFZHYThDQWdJPQp0",
        "cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk2MzQ5NjAwCWZpbGU6Zml4dHVyZS5k",
        "YXQJdmVyc2lvbjowLjIuMAp3SlhRdkhIR2tTZkZ4OFdCME83UGx3QUFsK0x2ZFQxWEsx",
        "cUwwbVBpeTl4UzQzM2J2SmxxM2NRWkhPbUlyRHo0SzBZa0hUK2t1WGNyUSswdVdYQldE",
        "dz09Cg=="
    );

    fn serve_once(body: Vec<u8>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(&mut stream);
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
                line.clear();
            }
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
            stream.write_all(&body).unwrap();
        });
        format!("http://{address}")
    }

    async fn download_fixture(version: &str) -> Result<(), String> {
        let manifest = json!({
            "version": version,
            "platforms": { "windows-x86_64-nsis": {
                "url": serve_once(PACKAGE.to_vec()),
                "signature": SIGNATURE
            }}
        });
        let mut context = mock_context(noop_assets());
        context.config_mut().plugins.0.insert(
            "updater".into(),
            json!({
                "pubkey": PUBLIC_KEY,
                "endpoints": [serve_once(serde_json::to_vec(&manifest).unwrap())],
                "dangerousInsecureTransportProtocol": true,
                "requireSignedVersion": true
            }),
        );
        let app = mock_builder()
            .manage(AppUpdater::default())
            .plugin(tauri_plugin_updater::Builder::new().build())
            .build(context)
            .unwrap();
        let update = app
            .updater_builder()
            .target("windows-x86_64-nsis")
            .no_proxy()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap()
            .check()
            .await
            .unwrap()
            .unwrap();
        let state = app.state::<AppUpdater>();
        *state.0.lock().await = Some(PendingUpdate {
            update,
            installer: None,
        });
        let result = download_app_update(app.state(), Channel::new(|_| Ok(()))).await;
        assert_eq!(
            state.0.lock().await.as_ref().unwrap().installer.is_some(),
            result.is_ok()
        );
        result
    }

    #[test]
    fn check_status_distinguishes_unavailable_builds_from_current_releases() {
        assert_eq!(
            json!(AppUpdateCheck::Unavailable),
            json!({ "status": "unavailable" })
        );
        assert_eq!(
            json!(AppUpdateCheck::Current),
            json!({ "status": "current" })
        );
        assert_eq!(
            json!(AppUpdateCheck::Available {
                version: "0.2.0".into(),
                notes: None,
            }),
            json!({ "status": "available", "version": "0.2.0", "notes": null })
        );
    }

    #[test]
    fn accepts_only_the_version_bound_to_the_signed_package() {
        tauri::async_runtime::block_on(async {
            download_fixture("0.2.0").await.unwrap();
            let error = download_fixture("0.2.1").await.unwrap_err();
            assert!(
                error.contains("0.2.0") && error.contains("0.2.1"),
                "{error}"
            );
        });
    }
}
