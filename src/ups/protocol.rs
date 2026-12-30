pub const PROBE_COMMANDS: [&str; 7] = ["QPI", "QS", "Q1", "QGS", "QMOD", "I", "F"];
#[cfg(windows)]
pub const TELEMETRY_QUERY: &str = "Q1";
#[cfg(windows)]
pub const RATINGS_QUERY: &str = "F";
