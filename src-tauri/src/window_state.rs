use std::{
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use serde::{Deserialize, Serialize};
use tauri::{Monitor, WebviewWindow, WebviewWindowBuilder, WindowEvent};

const FILENAME: &str = "window-state.json";

#[derive(Clone, Copy, Deserialize, Serialize)]
struct NormalBounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl NormalBounds {
    fn title_bar_is_reachable(self, monitor: &Monitor) -> bool {
        let work_area = monitor.work_area();
        let scale = monitor.scale_factor();
        let position = work_area.position.to_logical::<f64>(scale);
        let size = work_area.size.to_logical::<f64>(scale);
        // Allow the frame to cross an edge if the title bar is still reachable.
        let x = self.x + 32.0;
        let y = self.y + 16.0;
        x >= position.x
            && x < position.x + size.width
            && y >= position.y
            && y < position.y + size.height
    }
}

#[derive(Deserialize, Serialize)]
struct WindowState {
    maximized: bool,
    normal_bounds: Option<NormalBounds>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedWindowState {
    Current(WindowState),
    Legacy(bool),
}

struct BoundsTracker {
    bounds: Mutex<Option<NormalBounds>>,
    capture_pending: AtomicBool,
}

pub fn create_main_window(app: &tauri::App, config_dir: &Path) -> tauri::Result<()> {
    let Some(mut config) = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .cloned()
    else {
        return Ok(());
    };

    let saved = std::fs::read(config_dir.join(FILENAME))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<SavedWindowState>(&bytes).ok());
    let normal_bounds = match saved {
        Some(SavedWindowState::Current(state)) => {
            config.maximized = state.maximized;
            state.normal_bounds
        }
        Some(SavedWindowState::Legacy(maximized)) => {
            config.maximized = maximized;
            None
        }
        None => None,
    };

    if let Some(bounds) = normal_bounds {
        if bounds.width > 0.0 && bounds.height > 0.0 {
            config.width = bounds.width;
            config.height = bounds.height;
        }
        if app
            .available_monitors()
            .unwrap_or_default()
            .iter()
            .any(|monitor| bounds.title_bar_is_reachable(monitor))
        {
            config.x = Some(bounds.x);
            config.y = Some(bounds.y);
        }
    }

    let window = WebviewWindowBuilder::from_config(app, &config)?.build()?;
    let main_window = window.clone();
    let config_dir = config_dir.to_owned();
    let tracker = Arc::new(BoundsTracker {
        bounds: Mutex::new(read_normal_bounds(&window).or(normal_bounds)),
        capture_pending: AtomicBool::new(false),
    });
    window.on_window_event(move |event| match event {
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            capture_bounds_after_event(&main_window, &tracker);
        }
        WindowEvent::CloseRequested { .. } => {
            if let Ok(maximized) = main_window.is_maximized() {
                let normal_bounds =
                    read_normal_bounds(&main_window).or_else(|| *tracker.bounds.lock().unwrap());
                let _ = save(
                    &config_dir,
                    &WindowState {
                        maximized,
                        normal_bounds,
                    },
                );
            }
        }
        _ => {}
    });
    Ok(())
}

fn capture_bounds_after_event(window: &WebviewWindow, tracker: &Arc<BoundsTracker>) {
    if tracker.capture_pending.swap(true, Ordering::Relaxed) {
        return;
    }
    let tracker = Arc::clone(tracker);
    let window = window.clone();
    // Dispatch from outside the UI thread so the native move or resize handler can finish.
    tauri::async_runtime::spawn(async move {
        let capture_window = window.clone();
        let capture_tracker = Arc::clone(&tracker);
        if window
            .run_on_main_thread(move || {
                capture_tracker
                    .capture_pending
                    .store(false, Ordering::Relaxed);
                if let Some(bounds) = read_normal_bounds(&capture_window) {
                    *capture_tracker.bounds.lock().unwrap() = Some(bounds);
                }
            })
            .is_err()
        {
            tracker.capture_pending.store(false, Ordering::Relaxed);
        }
    });
}

fn read_normal_bounds(window: &WebviewWindow) -> Option<NormalBounds> {
    if window.is_maximized().ok()? || window.is_minimized().ok()? || window.is_fullscreen().ok()? {
        return None;
    }
    let scale = window.scale_factor().ok()?;
    let position = window.outer_position().ok()?.to_logical::<f64>(scale);
    let size = window.inner_size().ok()?.to_logical::<f64>(scale);
    (size.width > 0.0 && size.height > 0.0).then_some(NormalBounds {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    })
}

fn save(config_dir: &Path, state: &WindowState) -> std::io::Result<()> {
    let mut file = tempfile::NamedTempFile::new_in(config_dir)?;
    serde_json::to_writer(file.as_file_mut(), state)?;
    file.persist(config_dir.join(FILENAME))?;
    Ok(())
}
