pub const PROBE_COMMANDS: [&str; 7] = ["QPI", "QS", "Q1", "QGS", "QMOD", "I", "F"];
pub const BEEPER_TOGGLE_COMMAND: &str = "Q";
#[cfg(windows)]
pub const TELEMETRY_QUERY: &str = "Q1";
#[cfg(windows)]
pub const RATINGS_QUERY: &str = "F";
