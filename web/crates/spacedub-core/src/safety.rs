//! Safety limits, compiled in. They are the numbers in `config/safety.yaml`
//! and nothing at run time can change them: no message, no preset, no dial.
//!
//! Do not lower `SUBSONIC_HZ` or raise the ceilings or the calibration caps
//! unless Eli asks. See spec.md, "Protecting the sub". The test
//! `safety_constants_match_the_config` fails if this file and the YAML
//! disagree.

/// Subsonic high-pass: 6th-order Butterworth, 36 dB/oct, -3 dB here.
pub const SUBSONIC_HZ: f64 = 35.0;
/// Ceiling on the RMS level of the band below 160 Hz (dBFS).
pub const SUB_RMS_CEILING_DB: f64 = -9.0;
/// Hard cap on calibration tones that go through the subsonic filter.
pub const CAL_CAP_DB: f64 = -10.0;
/// Hard cap on calibration tones that bypass the subsonic filter.
pub const CAL_BYPASS_CAP_DB: f64 = -20.0;
/// Calibration tone level when a tone is first started.
pub const CAL_START_DB: f64 = -40.0;
/// A calibration tone stops by itself after this many seconds.
pub const CAL_TIMEOUT_S: f64 = 180.0;
/// The Calibrate tab locks itself again after this many seconds.
pub const CAL_UNLOCK_S: f64 = 900.0;
/// Seconds without a heartbeat from the controller before the output mutes.
pub const WATCHDOG_S: f64 = 2.0;
/// The limiter's ceiling (dBFS).
pub const LIM_DB: f64 = -1.0;
/// The lowest note the sub may be given (`config/calibration.yaml`,
/// `lowest_usable_hz`): D1.
pub const LOWEST_HZ: f64 = 36.7;
