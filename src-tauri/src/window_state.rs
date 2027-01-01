use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

const STATE_FILE: &str = "window-state.json";
const STATE_VERSION: u32 = 1;

pub const DEFAULT_WIDTH: f64 = 1280.0;
pub const DEFAULT_HEIGHT: f64 = 800.0;
pub const DEFAULT_SCALE: f64 = 1.0;

pub const BASE_MIN_WIDTH: f64 = 960.0;
pub const BASE_MIN_HEIGHT: f64 = 640.0;
pub const MIN_WIDTH_FLOOR: f64 = 720.0;
pub const MIN_HEIGHT_FLOOR: f64 = 500.0;

pub const MIN_SCALE: f64 = 0.85;
pub const MAX_SCALE: f64 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PersistedWindowState {
    pub version: u32,
    pub width: f64,
    pub height: f64,
    pub scale: f64,
}

impl Default for PersistedWindowState {
    fn default() -> Self {
        Self {
            version: STATE_VERSION,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            scale: DEFAULT_SCALE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogicalRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogicalBounds {
    pub width: f64,
    pub height: f64,
}

pub fn clamp_scale(scale: f64) -> f64 {
    if !scale.is_finite() {
        return DEFAULT_SCALE;
    }
    scale.clamp(MIN_SCALE, MAX_SCALE)
}

/// Computes the minimum logical inner size for a given UI zoom scale.
/// Uses 960x640 at 1.0x scale, never dropping below 720x500.
pub fn min_inner_size(scale: f64) -> LogicalBounds {
    let s = clamp_scale(scale);
    LogicalBounds {
        width: (BASE_MIN_WIDTH * s).round().max(MIN_WIDTH_FLOOR),
        height: (BASE_MIN_HEIGHT * s).round().max(MIN_HEIGHT_FLOOR),
    }
}

/// Computes the proportionally resized logical window size when switching from
/// `prev_scale` to `next_scale`, clamped to the dynamic minimum and optional monitor work area.
pub fn scaled_window_size(
    width: f64,
    height: f64,
    prev_scale: f64,
    next_scale: f64,
    work_area: Option<LogicalRect>,
) -> LogicalBounds {
    let prev = clamp_scale(prev_scale);
    let next = clamp_scale(next_scale);
    let base_w = if width.is_finite() && width > 0.0 {
        width
    } else {
        DEFAULT_WIDTH
    };
    let base_h = if height.is_finite() && height > 0.0 {
        height
    } else {
        DEFAULT_HEIGHT
    };
    let ratio = next / prev;
    let min_size = min_inner_size(next);
    let mut target_w = (base_w * ratio).round().max(min_size.width);
    let mut target_h = (base_h * ratio).round().max(min_size.height);

    if let Some(area) = work_area {
        if area.width.is_finite() && area.width > 0.0 {
            let max_w = area.width.floor();
            if target_w > max_w {
                target_w = max_w.max(min_size.width.min(max_w));
            }
        }
        if area.height.is_finite() && area.height > 0.0 {
            let max_h = area.height.floor();
            if target_h > max_h {
                target_h = max_h.max(min_size.height.min(max_h));
            }
        }
    }

    LogicalBounds {
        width: target_w,
        height: target_h,
    }
}

/// Clamps a window's top-left logical position so the window stays within `work_area`.
pub fn clamp_window_position(
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    work_area: LogicalRect,
) -> (f64, f64) {
    let max_x = (work_area.x + work_area.width - width).max(work_area.x);
    let max_y = (work_area.y + work_area.height - height).max(work_area.y);
    let clamped_x = if x.is_finite() {
        x.clamp(work_area.x, max_x)
    } else {
        work_area.x
    };
    let clamped_y = if y.is_finite() {
        y.clamp(work_area.y, max_y)
    } else {
        work_area.y
    };
    (clamped_x, clamped_y)
}

fn sanitize_state(raw: PersistedWindowState) -> PersistedWindowState {
    if raw.version != STATE_VERSION {
        return PersistedWindowState::default();
    }
    let scale = clamp_scale(raw.scale);
    let min_size = min_inner_size(scale);
    let width = if raw.width.is_finite() && raw.width > 0.0 {
        raw.width.round().max(min_size.width)
    } else {
        DEFAULT_WIDTH
    };
    let height = if raw.height.is_finite() && raw.height > 0.0 {
        raw.height.round().max(min_size.height)
    } else {
        DEFAULT_HEIGHT
    };
    PersistedWindowState {
        version: STATE_VERSION,
        width,
        height,
        scale,
    }
}

fn parse_state(bytes: &[u8]) -> Option<PersistedWindowState> {
    let parsed: PersistedWindowState = serde_json::from_slice(bytes).ok()?;
    if parsed.version != STATE_VERSION {
        return None;
    }
    Some(sanitize_state(parsed))
}

pub struct WindowState {
    path: PathBuf,
    inner: Mutex<PersistedWindowState>,
}

impl WindowState {
    pub fn new(default_data_dir: &Path) -> Self {
        let path = default_data_dir.join(STATE_FILE);
        let initial = fs::read(&path)
            .ok()
            .and_then(|bytes| parse_state(&bytes))
            .unwrap_or_default();
        Self {
            path,
            inner: Mutex::new(initial),
        }
    }

    pub fn snapshot(&self) -> PersistedWindowState {
        *self.inner.lock().unwrap_or_else(|err| err.into_inner())
    }

    pub fn update_size(&self, width: f64, height: f64) {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return;
        }
        let mut guard = self.inner.lock().unwrap_or_else(|err| err.into_inner());
        let min_size = min_inner_size(guard.scale);
        let next_w = width.round().max(min_size.width);
        let next_h = height.round().max(min_size.height);
        guard.width = next_w;
        guard.height = next_h;
    }

    pub fn set_scale(&self, scale: f64) -> PersistedWindowState {
        let mut guard = self.inner.lock().unwrap_or_else(|err| err.into_inner());
        guard.scale = clamp_scale(scale);
        *guard
    }

    pub fn set_size_and_scale(&self, width: f64, height: f64, scale: f64) -> PersistedWindowState {
        let mut guard = self.inner.lock().unwrap_or_else(|err| err.into_inner());
        let clamped_scale = clamp_scale(scale);
        guard.scale = clamped_scale;
        if width.is_finite() && width > 0.0 {
            guard.width = width.round();
        }
        if height.is_finite() && height > 0.0 {
            guard.height = height.round();
        }
        *guard
    }

    fn temp_path_for(path: &Path) -> PathBuf {
        path.with_extension(format!("{}.tmp", std::process::id()))
    }

    pub fn flush(&self) -> Result<(), String> {
        let state = self.snapshot();
        let text = serde_json::to_string_pretty(&state).map_err(|err| err.to_string())?;
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        let tmp_path = Self::temp_path_for(&self.path);
        fs::write(&tmp_path, text).map_err(|err| err.to_string())?;
        if let Err(err) = fs::rename(&tmp_path, &self.path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(err.to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_and_bounds() {
        let state = PersistedWindowState::default();
        assert_eq!(state.version, 1);
        assert_eq!(state.width, 1280.0);
        assert_eq!(state.height, 800.0);
        assert_eq!(state.scale, 1.0);
    }

    #[test]
    fn min_inner_size_scales_with_floor() {
        assert_eq!(
            min_inner_size(1.0),
            LogicalBounds {
                width: 960.0,
                height: 640.0
            }
        );
        assert_eq!(
            min_inner_size(0.85),
            LogicalBounds {
                width: 816.0,
                height: 544.0
            }
        );
        assert_eq!(
            min_inner_size(1.5),
            LogicalBounds {
                width: 1440.0,
                height: 960.0
            }
        );
        // Very low scale is clamped to MIN_SCALE (0.85), and floor is 720x500.
        let low = min_inner_size(0.5);
        assert!(low.width >= MIN_WIDTH_FLOOR);
        assert!(low.height >= MIN_HEIGHT_FLOOR);
    }

    #[test]
    fn scaled_window_size_resizes_proportionally_and_clamps() {
        let resized = scaled_window_size(1280.0, 800.0, 1.0, 1.25, None);
        assert_eq!(
            resized,
            LogicalBounds {
                width: 1600.0,
                height: 1000.0
            }
        );

        let work = LogicalRect {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 900.0,
        };
        let clamped = scaled_window_size(1280.0, 800.0, 1.0, 1.25, Some(work));
        assert_eq!(
            clamped,
            LogicalBounds {
                width: 1440.0,
                height: 900.0
            }
        );

        let shrunk = scaled_window_size(1280.0, 800.0, 1.0, 0.85, Some(work));
        assert_eq!(
            shrunk,
            LogicalBounds {
                width: 1088.0,
                height: 680.0
            }
        );
    }

    #[test]
    fn clamp_window_position_keeps_window_on_screen() {
        let work = LogicalRect {
            x: 0.0,
            y: 25.0,
            width: 1440.0,
            height: 875.0,
        };
        assert_eq!(
            clamp_window_position(1200.0, 500.0, 800.0, 600.0, work),
            (640.0, 300.0)
        );
        assert_eq!(
            clamp_window_position(-40.0, -10.0, 800.0, 600.0, work),
            (0.0, 25.0)
        );
    }

    #[test]
    fn parses_only_valid_versioned_state() {
        let valid = br#"{"version":1,"width":1360.0,"height":860.0,"scale":1.1}"#;
        assert_eq!(
            parse_state(valid),
            Some(PersistedWindowState {
                version: 1,
                width: 1360.0,
                height: 860.0,
                scale: 1.1,
            })
        );
        assert_eq!(
            parse_state(br#"{"version":2,"width":1360,"height":860,"scale":1.1}"#),
            None
        );
        assert_eq!(parse_state(b"not json"), None);
    }

    #[test]
    fn flush_creates_parent_dir_and_writes_atomically() {
        let base = std::env::temp_dir().join(format!(
            "aliasmode-window-state-test-{}",
            std::process::id()
        ));
        let nested = base.join("nested");
        let _ = fs::remove_dir_all(&base);
        let ws = WindowState::new(&nested);
        ws.set_size_and_scale(1400.0, 900.0, 1.1);
        ws.flush()
            .expect("flush should create parent dir and write state");
        let bytes = fs::read(nested.join(STATE_FILE)).expect("state file should exist");
        let parsed = parse_state(&bytes).expect("state file should be valid json");
        assert_eq!(parsed.width, 1400.0);
        assert_eq!(parsed.height, 900.0);
        assert_eq!(parsed.scale, 1.1);
        assert!(!WindowState::temp_path_for(&nested.join(STATE_FILE)).exists());
        let _ = fs::remove_dir_all(&base);
    }
}
