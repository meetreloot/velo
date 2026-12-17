//! Pure window-placement math, testable on any OS.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

pub fn zone(area: Rect, rect: Rect, command: &str) -> Option<Rect> {
    let mid = (area.left + area.right) / 2;
    let half = (area.top + area.bottom) / 2;
    let mut r = area;
    match command {
        "left" => r.right = mid,
        "right" => r.left = mid,
        "top" => r.bottom = half,
        "bottom" => r.top = half,
        "top-left" => {
            r.right = mid;
            r.bottom = half;
        }
        "top-right" => {
            r.left = mid;
            r.bottom = half;
        }
        "bottom-left" => {
            r.right = mid;
            r.top = half;
        }
        "bottom-right" => {
            r.left = mid;
            r.top = half;
        }
        "center" => {
            let w = (rect.right - rect.left).min(area.right - area.left);
            let h = (rect.bottom - rect.top).min(area.bottom - area.top);
            r.left = area.left + (area.right - area.left - w) / 2;
            r.top = area.top + (area.bottom - area.top - h) / 2;
            r.right = r.left + w;
            r.bottom = r.top + h;
        }
        _ => return None,
    }
    Some(r)
}

/// Place `rect` inside `next`, keeping its size (clamped) and its offset relative to `current`.
pub fn transfer(current: Rect, next: Rect, rect: Rect) -> Rect {
    let w = (rect.right - rect.left).clamp(0, next.right - next.left);
    let h = (rect.bottom - rect.top).clamp(0, next.bottom - next.top);
    let dx = (rect.left - current.left).clamp(0, (next.right - next.left) - w);
    let dy = (rect.top - current.top).clamp(0, (next.bottom - next.top) - h);
    Rect {
        left: next.left + dx,
        top: next.top + dy,
        right: next.left + dx + w,
        bottom: next.top + dy + h,
    }
}

/// Index of the monitor after `current` in `areas`, cyclic; None with a single monitor.
pub fn next_index(areas: &[Rect], current: Rect) -> Option<usize> {
    if areas.len() < 2 {
        return None;
    }
    let index = areas.iter().position(|a| *a == current)?;
    Some((index + 1) % areas.len())
}

#[test]
fn negative_monitor_coordinates() {
    let area = Rect {
        left: -1920,
        top: 0,
        right: 0,
        bottom: 1040,
    };
    let left = zone(area, area, "left").unwrap();
    assert_eq!((left.left, left.right), (-1920, -960));
    assert!(zone(area, area, "unknown").is_none());
}

#[test]
fn quadrants() {
    let area = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    assert_eq!(
        zone(area, area, "top-left").unwrap(),
        Rect {
            left: 0,
            top: 0,
            right: 960,
            bottom: 540
        }
    );
    assert_eq!(
        zone(area, area, "top-right").unwrap(),
        Rect {
            left: 960,
            top: 0,
            right: 1920,
            bottom: 540
        }
    );
    assert_eq!(
        zone(area, area, "bottom-left").unwrap(),
        Rect {
            left: 0,
            top: 540,
            right: 960,
            bottom: 1080
        }
    );
    assert_eq!(
        zone(area, area, "bottom-right").unwrap(),
        Rect {
            left: 960,
            top: 540,
            right: 1920,
            bottom: 1080
        }
    );
}

#[test]
fn transfer_between_monitors() {
    let current = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    let next = Rect {
        left: 1920,
        top: -200,
        right: 3200,
        bottom: 880,
    };
    let window = Rect {
        left: 100,
        top: 50,
        right: 900,
        bottom: 650,
    };
    let moved = transfer(current, next, window);
    assert_eq!(
        moved,
        Rect {
            left: 2020,
            top: -150,
            right: 2820,
            bottom: 450
        }
    );
    // Oversized windows are clamped to the target work area.
    let big = Rect {
        left: 0,
        top: 0,
        right: 2560,
        bottom: 1440,
    };
    let clamped = transfer(current, next, big);
    assert_eq!(clamped, next);
}

#[test]
fn next_monitor_requires_two() {
    let a = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    let b = Rect {
        left: 1920,
        top: 0,
        right: 3840,
        bottom: 1080,
    };
    assert_eq!(next_index(&[a], a), None);
    assert_eq!(next_index(&[a, b], a), Some(1));
    assert_eq!(next_index(&[a, b], b), Some(0));
    let unknown = Rect {
        left: 5000,
        top: 0,
        right: 6000,
        bottom: 1000,
    };
    assert_eq!(next_index(&[a, b], unknown), None);
}
