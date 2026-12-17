use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

use tauri::{async_runtime, AppHandle, Manager};

#[derive(Clone)]
pub(crate) struct StationSerialHistory {
    path: PathBuf,
}

impl StationSerialHistory {
    pub(crate) fn new(local_data_dir: &Path) -> Self {
        Self {
            path: local_data_dir.join("station-usb-serials.txt"),
        }
    }

    pub(crate) fn record(&self, serial: &str) -> bool {
        match self.append_unique(serial) {
            Ok(()) => true,
            Err(error) => {
                eprintln!("Failed to save station USB serial number: {error}");
                false
            }
        }
    }

    fn list(&self) -> io::Result<Vec<String>> {
        let mut file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        file.lock_shared()?;
        let mut history = Vec::new();
        file.read_to_end(&mut history)?;
        let mut seen = std::collections::HashSet::new();
        Ok(serials(&history)
            .map(str::to_ascii_uppercase)
            .filter(|serial| seen.insert(serial.clone()))
            .collect())
    }

    fn append_unique(&self, serial: &str) -> io::Result<()> {
        let serial = serial.trim();
        if serial.is_empty() || serial.chars().any(char::is_control) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid USB serial number",
            ));
        }
        if let Some(directory) = self.path.parent() {
            fs::create_dir_all(directory)?;
        }
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&self.path)?;
        file.lock()?;

        let mut history = Vec::new();
        file.read_to_end(&mut history)?;
        // Recover an incomplete final record if the previous write was interrupted.
        let complete_length = complete_length(&history);
        if complete_length < history.len() {
            file.set_len(complete_length as u64)?;
        }
        if serials(&history).any(|line| line.eq_ignore_ascii_case(serial)) {
            return Ok(());
        }

        file.seek(SeekFrom::Start(complete_length as u64))?;
        let write =
            writeln!(file, "{}", serial.to_ascii_uppercase()).and_then(|()| file.sync_data());
        if write.is_err() {
            let _ = file.set_len(complete_length as u64);
        }
        write
    }
}

fn complete_length(history: &[u8]) -> usize {
    history
        .iter()
        .rposition(|&byte| byte == b'\n')
        .map_or(0, |end| end + 1)
}

fn serials(history: &[u8]) -> impl Iterator<Item = &str> {
    history[..complete_length(history)]
        .split(|&byte| byte == b'\n')
        .filter_map(|line| std::str::from_utf8(line).ok())
        .map(str::trim)
        .filter(|serial| !serial.is_empty() && !serial.chars().any(char::is_control))
}

#[tauri::command]
pub(crate) async fn list_station_usb_serials(app: AppHandle) -> Result<Vec<String>, String> {
    async_runtime::spawn_blocking(move || {
        app.state::<StationSerialHistory>()
            .list()
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn keeps_only_unique_serials_across_sessions() -> io::Result<()> {
        let directory = std::env::temp_dir().join(format!(
            "t210-link-serial-history-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        let result = (|| {
            let history = StationSerialHistory::new(&directory);
            assert!(history.append_unique("").is_err());
            assert!(history.append_unique("unexpected\nline").is_err());
            assert!(!history.path.exists());
            assert!(history.list()?.is_empty());
            history.append_unique("  012345abcdef  ")?;

            let reopened = StationSerialHistory::new(&directory);
            reopened.append_unique("012345ABCDEF")?;
            OpenOptions::new()
                .append(true)
                .open(&reopened.path)?
                .write_all(b"interrupted")?;
            assert_eq!(reopened.list()?, ["012345ABCDEF"]);
            reopened.append_unique("fedcba987654")?;
            reopened.append_unique("fedcba987654")?;
            assert_eq!(
                fs::read_to_string(&reopened.path)?,
                "012345ABCDEF\nFEDCBA987654\n",
            );
            assert_eq!(reopened.list()?, ["012345ABCDEF", "FEDCBA987654"]);
            Ok(())
        })();
        let cleanup = fs::remove_dir_all(directory);
        result.and(cleanup)
    }
}
