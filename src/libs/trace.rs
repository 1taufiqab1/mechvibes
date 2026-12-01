//! Per-keystroke latency tracing is disabled in this build.
//!
//! These API-compatible no-op functions keep instrumentation call sites
//! harmless while ensuring key identities and per-key timings are never
//! collected, written to disk, or sent to a background writer.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Point {
    WorkerSend,
    EngineDequeue,
    PlayedSound,
    UiEventSent,
    UiWrite,
    PackLoad,
    DeviceSwitch,
}

#[inline]
pub fn enabled() -> bool {
    false
}

#[inline]
pub fn now_ms() -> f64 {
    0.0
}

/// Per-keystroke trace collection is disabled.
#[inline]
pub fn record(_point: Point, _key: &str, _dur_ms: f64) {}

/// Runs the operation without recording timing data.
#[inline]
pub fn time<T>(_point: Point, _key: &str, f: impl FnOnce() -> T) -> T {
    f()
}

/// The MECHVIBES_TRACE environment variable is intentionally ignored.
pub fn init() {}

/// Runtime verbose tracing is intentionally disabled.
pub fn set_runtime_tracing(_on: bool) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracing_stays_disabled_for_all_public_entry_points() {
        init();
        set_runtime_tracing(true);

        assert!(!enabled());
        record(Point::WorkerSend, "KeyA", 1.0);
        assert_eq!(time(Point::PlayedSound, "KeyA", || 7), 7);

        set_runtime_tracing(false);
        assert!(!enabled());
    }
}
