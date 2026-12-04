use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use serde::{Deserialize, Serialize};
use tauri::{
    ipc::InvokeError, LogicalSize, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow,
    WindowEvent,
};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
struct Placement {
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale_factor: f64,
    #[serde(skip)]
    frame: LogicalSize<f64>,
}

impl Placement {
    fn read(window: &WebviewWindow) -> Option<Self> {
        if window.is_minimized().ok()? || window.is_maximized().ok()? {
            return None;
        }
        let size = window.inner_size().ok()?;
        let outer = window.outer_size().ok()?;
        let scale_factor = window.scale_factor().ok()?;
        let placement = Self {
            position: window.outer_position().ok()?,
            size,
            scale_factor,
            frame: PhysicalSize::new(
                outer.width.saturating_sub(size.width),
                outer.height.saturating_sub(size.height),
            )
            .to_logical(scale_factor),
        };
        placement.is_valid().then_some(placement)
    }

    fn is_valid(self) -> bool {
        self.size.width > 0
            && self.size.height > 0
            && self.scale_factor.is_finite()
            && self.scale_factor > 0.0
    }

    fn fit(self, displays: &Displays) -> Self {
        self.fit_size(displays, self.size.to_logical(self.scale_factor))
    }

    fn fit_size(self, displays: &Displays, size: LogicalSize<f64>) -> Self {
        let closest = displays
            .areas
            .iter()
            .map(|area| (overlap(self, area), area))
            .filter(|(overlap, _)| *overlap > 0)
            .max_by_key(|(overlap, _)| *overlap);
        let Some(area) = closest
            .map(|(_, area)| area)
            .or(displays.primary.as_ref())
            .or(displays.areas.first())
        else {
            return self;
        };

        // Keep the client size in logical pixels when restoring on a different DPI.
        let size: PhysicalSize<u32> = size.to_physical(area.scale_factor);
        // The undecorated Windows window still has a native resize border.
        let frame: PhysicalSize<u32> = self.frame.to_physical(area.scale_factor);
        let available_width = area.size.width.saturating_sub(frame.width);
        let available_height = area.size.height.saturating_sub(frame.height);
        let size = PhysicalSize::new(
            size.width.clamp(1, available_width.max(1)),
            size.height.clamp(1, available_height.max(1)),
        );
        let max_x = area.position.x + available_width.saturating_sub(size.width) as i32;
        let max_y = area.position.y + available_height.saturating_sub(size.height) as i32;
        let position = if closest.is_some() {
            PhysicalPosition::new(
                self.position.x.clamp(area.position.x, max_x),
                self.position.y.clamp(area.position.y, max_y),
            )
        } else {
            PhysicalPosition::new(
                area.position.x + (max_x - area.position.x) / 2,
                area.position.y + (max_y - area.position.y) / 2,
            )
        };
        Self {
            position,
            size,
            scale_factor: area.scale_factor,
            frame: self.frame,
        }
    }

    fn fit_width(
        self,
        displays: &Displays,
        width: f64,
        expected_width: Option<u32>,
    ) -> Option<Self> {
        if expected_width.is_some_and(|expected| expected != self.size.width) {
            return None;
        }

        let mut size = self.size.to_logical::<f64>(self.scale_factor);
        size.width = width;
        let mut next = self.fit_size(displays, size);
        if next.size.height != self.size.height || next.scale_factor != self.scale_factor {
            return None;
        }
        if next.size.width == self.size.width
            || (expected_width.is_none() && next.size.width < self.size.width)
        {
            return None;
        }

        next.position.y = self.position.y;
        Some(next)
    }

    fn apply(self, window: &WebviewWindow) -> tauri::Result<()> {
        if window.outer_position()? != self.position {
            window.set_position(self.position)?;
        }
        if window.inner_size()? != self.size {
            window.set_size(self.size)?;
        }
        Ok(())
    }
}

fn overlap(window: Placement, work: &DisplayArea) -> u64 {
    fn axis(start: i32, length: u32, area_start: i32, area_length: u32) -> u64 {
        let left = i64::from(start).max(i64::from(area_start));
        let right = (i64::from(start) + i64::from(length))
            .min(i64::from(area_start) + i64::from(area_length));
        (right - left).max(0) as u64
    }

    axis(
        window.position.x,
        window.size.width,
        work.position.x,
        work.size.width,
    ) * axis(
        window.position.y,
        window.size.height,
        work.position.y,
        work.size.height,
    )
}

#[derive(Clone, Copy, PartialEq)]
struct DisplayArea {
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale_factor: f64,
}

impl From<Monitor> for DisplayArea {
    fn from(monitor: Monitor) -> Self {
        Self {
            position: monitor.work_area().position,
            size: monitor.work_area().size,
            scale_factor: monitor.scale_factor(),
        }
    }
}

#[derive(PartialEq)]
struct Displays {
    areas: Vec<DisplayArea>,
    primary: Option<DisplayArea>,
}

impl Displays {
    fn read(window: &WebviewWindow) -> Option<Self> {
        let mut areas: Vec<DisplayArea> = window
            .available_monitors()
            .ok()?
            .into_iter()
            .map(DisplayArea::from)
            .filter(|area| area.size.width > 0 && area.size.height > 0)
            .collect();
        if areas.is_empty() {
            return None;
        }
        // Monitor enumeration order is unspecified.
        areas.sort_by_key(|area| {
            (
                area.position.x,
                area.position.y,
                area.size.width,
                area.size.height,
            )
        });
        Some(Self {
            areas,
            primary: window
                .primary_monitor()
                .ok()
                .flatten()
                .map(DisplayArea::from)
                .filter(|area| area.size.width > 0 && area.size.height > 0),
        })
    }
}

struct Layout {
    displays: Option<Displays>,
    recover_on_restore: bool,
    normal: Option<Placement>,
}

impl Layout {
    fn update(&mut self, current: Option<Placement>) -> Option<Placement> {
        let current = current?;
        let mut placement = current;
        if self.recover_on_restore {
            if let Some(displays) = &self.displays {
                placement = current.fit(displays);
                self.recover_on_restore = false;
            }
        }
        self.normal = Some(placement);
        (placement != current).then_some(placement)
    }
}

fn save(path: &Path, placement: Placement) -> io::Result<()> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temporary, serde_json::to_vec(&placement)?)?;
    fs::rename(temporary, path)
}

#[tauri::command]
pub(crate) fn resize_window(
    window: WebviewWindow,
    width: u32,
    height: u32,
) -> Result<(), InvokeError> {
    if width == 0 || height == 0 {
        return Err("Window size must be positive.".into());
    }
    if window.is_maximized()? {
        window.unmaximize()?;
    }

    let size = LogicalSize::new(f64::from(width), f64::from(height));
    if let Some((placement, displays)) = Placement::read(&window).zip(Displays::read(&window)) {
        placement.fit_size(&displays, size).apply(&window)?;
    } else {
        window.set_size(size)?;
    }
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WindowWidthChange {
    previous_width: f64,
    width: u32,
}

#[tauri::command]
pub(crate) fn resize_window_width(
    window: WebviewWindow,
    width: f64,
    expected_width: Option<u32>,
) -> Result<Option<WindowWidthChange>, InvokeError> {
    if !width.is_finite() || width < 1.0 {
        return Err("Window width must be positive.".into());
    }
    let Some((current, displays)) = Placement::read(&window).zip(Displays::read(&window)) else {
        return Ok(None);
    };
    let Some(next) = current.fit_width(&displays, width, expected_width) else {
        return Ok(None);
    };

    next.apply(&window)?;
    Ok(Some(WindowWidthChange {
        previous_width: current.size.to_logical::<f64>(current.scale_factor).width,
        width: next.size.width,
    }))
}

#[derive(Clone)]
pub(crate) struct WindowPlacement {
    path: PathBuf,
    layout: Arc<Mutex<Layout>>,
}

impl WindowPlacement {
    pub(crate) fn save_from(&self, window: &WebviewWindow) {
        let current = Placement::read(window);
        let layout = self.layout.lock().unwrap();
        if let Some(placement) = current.or(layout.normal) {
            if let Err(error) = save(&self.path, placement) {
                eprintln!("Failed to save window placement: {error}");
            }
        }
    }
}

pub(crate) fn restore_and_watch(
    window: &WebviewWindow,
    path: PathBuf,
) -> tauri::Result<WindowPlacement> {
    let displays = Displays::read(window);
    let current = Placement::read(window);
    let saved = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Placement>(&bytes).ok())
        .filter(|placement| placement.is_valid())
        .map(|mut placement| {
            if let Some(current) = current {
                placement.frame = current.frame;
            }
            placement
        });
    if let Some((placement, displays)) = saved.or(current).zip(displays.as_ref()) {
        let _ = placement.fit(displays).apply(window);
    }
    window.show()?;

    let layout = Arc::new(Mutex::new(Layout {
        displays,
        recover_on_restore: false,
        normal: Placement::read(window),
    }));
    let placement = WindowPlacement {
        path,
        layout: Arc::clone(&layout),
    };
    let observed_window = window.clone();
    let observed_placement = placement.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::Moved(_)
        | WindowEvent::Resized(_)
        | WindowEvent::ScaleFactorChanged { .. } => {
            let placement = observed_placement
                .layout
                .lock()
                .unwrap()
                .update(Placement::read(&observed_window));
            if let Some(placement) = placement {
                let _ = placement.apply(&observed_window);
            }
        }
        WindowEvent::CloseRequested { .. } => {
            observed_placement.save_from(&observed_window);
        }
        _ => {}
    });

    // A monitor can disappear without Tauri delivering a move or DPI event.
    let window = window.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let window_on_main = window.clone();
            let layout = Arc::clone(&layout);
            if window
                .run_on_main_thread(move || {
                    let Some(displays) = Displays::read(&window_on_main) else {
                        return;
                    };
                    let placement = {
                        let mut layout = layout.lock().unwrap();
                        if layout.displays.as_ref() == Some(&displays) {
                            return;
                        }
                        layout.displays = Some(displays);
                        layout.recover_on_restore = true;
                        layout.update(Placement::read(&window_on_main))
                    };
                    if let Some(placement) = placement {
                        let _ = placement.apply(&window_on_main);
                    }
                })
                .is_err()
            {
                break;
            }
        }
    });
    Ok(placement)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRIMARY: DisplayArea = DisplayArea {
        position: PhysicalPosition::new(0, 0),
        size: PhysicalSize::new(1366, 728),
        scale_factor: 1.0,
    };
    const EXTERNAL: DisplayArea = DisplayArea {
        position: PhysicalPosition::new(-1920, 0),
        size: PhysicalSize::new(1920, 1040),
        scale_factor: 1.5,
    };
    const COMPACT_ON_EXTERNAL: Placement = Placement {
        position: PhysicalPosition::new(-900, 80),
        size: PhysicalSize::new(630, 480),
        scale_factor: 1.5,
        frame: LogicalSize::new(0.0, 0.0),
    };

    #[test]
    fn placement_on_external_monitor_keeps_negative_coordinates() {
        let displays = Displays {
            areas: vec![EXTERNAL, PRIMARY],
            primary: Some(PRIMARY),
        };
        assert_eq!(COMPACT_ON_EXTERNAL.fit(&displays), COMPACT_ON_EXTERNAL);
    }

    #[test]
    fn removed_monitor_centers_compact_window_at_the_new_dpi() {
        let displays = Displays {
            areas: vec![PRIMARY],
            primary: Some(PRIMARY),
        };
        let placement = COMPACT_ON_EXTERNAL.fit(&displays);
        assert_eq!(placement.position, PhysicalPosition::new(473, 204));
        assert_eq!(placement.size, PhysicalSize::new(420, 320));
    }

    #[test]
    fn smaller_work_area_keeps_the_window_above_the_taskbar() {
        let displays = Displays {
            areas: vec![PRIMARY],
            primary: Some(PRIMARY),
        };
        let placement = Placement {
            position: PhysicalPosition::new(1000, 450),
            size: PhysicalSize::new(1100, 800),
            scale_factor: 1.0,
            frame: LogicalSize::new(0.0, 0.0),
        }
        .fit(&displays);
        assert_eq!(placement.position, PhysicalPosition::new(266, 0));
        assert_eq!(placement.size, PhysicalSize::new(1100, 728));
    }

    #[test]
    fn clamping_leaves_room_for_the_native_resize_border() {
        let displays = Displays {
            areas: vec![PRIMARY],
            primary: Some(PRIMARY),
        };
        let placement = Placement {
            position: PhysicalPosition::new(1100, 500),
            size: PhysicalSize::new(420, 320),
            scale_factor: 1.0,
            frame: LogicalSize::new(14.0, 7.0),
        }
        .fit(&displays);
        assert_eq!(placement.position, PhysicalPosition::new(932, 401));
        assert_eq!(placement.size, PhysicalSize::new(420, 320));
    }

    #[test]
    fn a_larger_size_fits_the_same_monitor_at_its_dpi() {
        let displays = Displays {
            areas: vec![EXTERNAL, PRIMARY],
            primary: Some(PRIMARY),
        };
        let current = Placement {
            position: PhysicalPosition::new(-600, 500),
            frame: LogicalSize::new(12.0, 6.0),
            ..COMPACT_ON_EXTERNAL
        };
        let resized = current.fit_size(&displays, LogicalSize::new(1440.0, 900.0));
        assert_eq!(resized.scale_factor, EXTERNAL.scale_factor);
        assert_eq!(resized.position, EXTERNAL.position);
        assert_eq!(resized.size, PhysicalSize::new(1902, 1031));
    }

    #[test]
    fn diagnostics_width_fits_the_monitor_without_changing_height() {
        let displays = Displays {
            areas: vec![EXTERNAL, PRIMARY],
            primary: Some(PRIMARY),
        };
        let compact = Placement {
            position: PhysicalPosition::new(-650, 80),
            ..COMPACT_ON_EXTERNAL
        };
        let expanded = compact.fit_width(&displays, 1600.0, None).unwrap();
        assert_eq!(expanded.size, PhysicalSize::new(1920, 480));
        assert_eq!(expanded.position, PhysicalPosition::new(-1920, 80));
        let restored = expanded
            .fit_width(&displays, 420.0, Some(expanded.size.width))
            .unwrap();
        assert_eq!(restored.size, compact.size);
        assert_eq!(restored.position, expanded.position);
    }

    #[test]
    fn restoring_diagnostics_width_respects_manual_resize() {
        let displays = Displays {
            areas: vec![EXTERNAL],
            primary: Some(EXTERNAL),
        };
        assert!(COMPACT_ON_EXTERNAL
            .fit_width(&displays, 420.0, Some(1080))
            .is_none());
        assert!(COMPACT_ON_EXTERNAL
            .fit_width(&displays, 400.0, None)
            .is_none());
    }

    #[test]
    fn recovery_waits_for_a_minimized_or_maximized_window_to_restore() {
        let mut layout = Layout {
            displays: Some(Displays {
                areas: vec![PRIMARY],
                primary: Some(PRIMARY),
            }),
            recover_on_restore: true,
            normal: Some(COMPACT_ON_EXTERNAL),
        };
        assert!(layout.update(None).is_none());
        assert!(layout.recover_on_restore);
        let placement = layout.update(Some(COMPACT_ON_EXTERNAL)).unwrap();
        assert_eq!(placement.size, PhysicalSize::new(420, 320));
        assert!(!layout.recover_on_restore);
    }
}
