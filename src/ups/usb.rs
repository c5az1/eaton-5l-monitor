// Eaton 5L USB communication.
//
// Target device:
// VID: 0x0665
// PID: 0x5161

use crate::ups::parser::Q1Telemetry;
use chrono::NaiveDateTime;
#[cfg(not(windows))]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(windows))]
use std::sync::{mpsc::Receiver, Arc};
#[cfg(not(windows))]
use std::thread::JoinHandle;
use std::time::Instant;

#[cfg(windows)]
const VENDOR_ID: u16 = 0x0665;
#[cfg(windows)]
const PRODUCT_ID: u16 = 0x5161;

#[cfg(any(windows, test))]
fn decode_hid_report(data: &[u8]) -> Result<[u8; 8], std::io::Error> {
    let report: [u8; 8] = data.try_into().map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            format!("short HID report: received {} of 8 data bytes", data.len()),
        )
    })?;
    Ok(report)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum ConnectionStatus {
    Disconnected,
    Connected,
    Stale,
}

#[derive(Clone, Debug)]
pub struct PollSnapshot {
    pub status: ConnectionStatus,
    pub telemetry: Option<Q1Telemetry>,
    pub battery_percent: Option<f32>,
    pub beeper_enabled: Option<bool>,
    pub beeper_message: Option<String>,
    pub sampled_at: Option<NaiveDateTime>,
    pub sampled_instant: Option<Instant>,
    pub input_history: Vec<f32>,
    pub output_history: Vec<f32>,
    pub frequency_history: Vec<f32>,
    pub temperature_history: Vec<f32>,
    pub load_history: Vec<f32>,
    pub battery_history: Vec<f32>,
}

#[cfg(windows)]
mod windows {
    use super::{decode_hid_report, ConnectionStatus, PollSnapshot, PRODUCT_ID, VENDOR_ID};
    use crate::ups::parser::{estimated_battery_percent, parse_q1, parse_ratings, Q1Telemetry};
    use crate::ups::protocol::{
        BEEPER_TOGGLE_COMMAND, PROBE_COMMANDS, RATINGS_QUERY, TELEMETRY_QUERY,
    };
    use hidapi::{HidApi, HidDevice};
    use std::collections::VecDeque;
    use std::error::Error;
    use std::fs::File;
    use std::io::{self, Write};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::Receiver;
    use std::sync::Arc;
    use std::thread::{self, JoinHandle};
    use std::time::Duration;
    use std::time::Instant;

    const REPORT_DATA_LEN: usize = 8;
    const READ_TIMEOUT_MS: i32 = 3_000;
    const QUIET_TIMEOUT_MS: i32 = 500;
    const MAX_FLUSH_REPORTS: usize = 32;
    const MAX_FLUSH_TIME_MS: u128 = 3_000;
    const MAX_REPLY_LEN: usize = 512;
    const HISTORY_LEN: usize = 60;

    struct Reply {
        bytes: Vec<u8>,
        timed_out: bool,
    }

    #[derive(Default)]
    struct History {
        input: VecDeque<f32>,
        output: VecDeque<f32>,
        frequency: VecDeque<f32>,
        temperature: VecDeque<f32>,
        load: VecDeque<f32>,
        battery: VecDeque<f32>,
    }

    impl History {
        fn push(queue: &mut VecDeque<f32>, value: f32) {
            if queue.len() == HISTORY_LEN {
                queue.pop_front();
            }
            queue.push_back(value);
        }

        fn add(&mut self, telemetry: &Q1Telemetry, battery_percent: Option<f32>) {
            Self::push(&mut self.input, telemetry.input_voltage);
            Self::push(&mut self.output, telemetry.output_voltage);
            Self::push(&mut self.frequency, telemetry.frequency_hz);
            Self::push(&mut self.temperature, telemetry.battery_temperature_c);
            Self::push(&mut self.load, telemetry.load_percent);
            Self::push(&mut self.battery, battery_percent.unwrap_or(f32::NAN));
        }

        fn snapshot(
            &self,
            status: ConnectionStatus,
            telemetry: Option<Q1Telemetry>,
            battery_percent: Option<f32>,
        ) -> PollSnapshot {
            PollSnapshot {
                status,
                beeper_enabled: telemetry.as_ref().map(|value| value.beeper_enabled),
                telemetry,
                battery_percent,
                beeper_message: None,
                sampled_at: None,
                sampled_instant: None,
                input_history: self.input.iter().copied().collect(),
                output_history: self.output.iter().copied().collect(),
                frequency_history: self.frequency.iter().copied().collect(),
                temperature_history: self.temperature.iter().copied().collect(),
                load_history: self.load.iter().copied().collect(),
                battery_history: self.battery.iter().copied().collect(),
            }
        }
    }

    fn log_line(log: &mut File, line: &str) -> io::Result<()> {
        println!("{line}");
        writeln!(log, "{line}")
    }

    fn log_bytes(log: &mut File, bytes: &[u8]) -> io::Result<()> {
        let text = String::from_utf8_lossy(bytes);
        let hex = bytes
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect::<Vec<_>>()
            .join(" ");
        log_line(log, &format!("  text: {text:?}"))?;
        log_line(log, &format!("  hex:  {hex}"))
    }

    fn read_report(device: &HidDevice, timeout_ms: i32) -> Result<Option<[u8; 8]>, Box<dyn Error>> {
        let mut report = [0_u8; REPORT_DATA_LEN];
        let length = device.read_timeout(&mut report, timeout_ms)?;
        if length == 0 {
            return Ok(None);
        }
        Ok(Some(decode_hid_report(&report[..length])?))
    }

    fn flush_stale_reports(device: &HidDevice) -> Result<(), Box<dyn Error>> {
        let started = Instant::now();
        for report_count in 0..=MAX_FLUSH_REPORTS {
            if started.elapsed().as_millis() > MAX_FLUSH_TIME_MS {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "USB input remained busy while flushing stale reports",
                )
                .into());
            }

            match read_report(device, QUIET_TIMEOUT_MS)? {
                None => return Ok(()),
                Some(_) if report_count == MAX_FLUSH_REPORTS => {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "too many stale USB reports; refusing to send a query",
                    )
                    .into());
                }
                Some(_) => {}
            }
        }
        Ok(())
    }

    fn write_command(device: &HidDevice, command: &str) -> Result<(), Box<dyn Error>> {
        let mut command_bytes = command.as_bytes().to_vec();
        command_bytes.push(b'\r');
        for chunk in command_bytes.chunks(REPORT_DATA_LEN) {
            let mut report = [0_u8; REPORT_DATA_LEN + 1];
            report[1..1 + chunk.len()].copy_from_slice(chunk);
            let written = device.write(&report)?;
            if written != report.len() {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    format!("short HID write: sent {written} of {} bytes", report.len()),
                )
                .into());
            }
        }
        Ok(())
    }

    fn exchange_query(device: &HidDevice, command: &str) -> Result<Reply, Box<dyn Error>> {
        if !PROBE_COMMANDS.contains(&command) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("command {command:?} is not an allowed read-only query"),
            )
            .into());
        }
        flush_stale_reports(device)?;
        write_command(device, command)?;

        let mut bytes = Vec::with_capacity(MAX_REPLY_LEN);
        while bytes.len() < MAX_REPLY_LEN {
            let Some(report) = read_report(device, READ_TIMEOUT_MS)? else {
                return Ok(Reply {
                    bytes,
                    timed_out: true,
                });
            };
            let remaining = MAX_REPLY_LEN - bytes.len();
            bytes.extend_from_slice(&report[..remaining.min(REPORT_DATA_LEN)]);

            if let Some(end) = bytes.iter().position(|byte| *byte == b'\r') {
                bytes.truncate(end + 1);
                return Ok(Reply {
                    bytes,
                    timed_out: false,
                });
            }
        }

        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("reply exceeded {MAX_REPLY_LEN} bytes without a carriage return"),
        )
        .into())
    }

    fn toggle_beeper(device: &HidDevice) -> Result<(), Box<dyn Error>> {
        flush_stale_reports(device)?;
        write_command(device, BEEPER_TOGGLE_COMMAND)
    }

    fn open_device() -> Result<(HidApi, HidDevice), Box<dyn Error>> {
        let api = HidApi::new()?;
        let device = api.open(VENDOR_ID, PRODUCT_ID)?;
        Ok((api, device))
    }

    fn poll_loop<F>(
        stop: Arc<AtomicBool>,
        beeper_requests: Receiver<()>,
        beeper_pending: Arc<AtomicBool>,
        on_update: F,
    ) where
        F: Fn(PollSnapshot) + Send + 'static,
    {
        let mut connection: Option<(HidApi, HidDevice)> = None;
        let mut battery_nominal = None;
        let mut ratings_queried = false;
        let mut history = History::default();
        let mut last_status = None;

        while !stop.load(Ordering::Relaxed) {
            if connection.is_none() {
                if beeper_requests.try_recv().is_ok() {
                    beeper_pending.store(false, Ordering::Relaxed);
                    on_update(history.snapshot(ConnectionStatus::Disconnected, None, None));
                }
                match open_device() {
                    Ok(opened) => {
                        connection = Some(opened);
                        battery_nominal = None;
                        ratings_queried = false;
                    }
                    Err(error) => {
                        eprintln!("UPS USB connection failed: {error}");
                        if last_status != Some(ConnectionStatus::Disconnected) {
                            on_update(history.snapshot(ConnectionStatus::Disconnected, None, None));
                            last_status = Some(ConnectionStatus::Disconnected);
                        }
                        thread::sleep(Duration::from_secs(2));
                        continue;
                    }
                }
            }

            let device = &connection.as_ref().expect("connected device").1;
            if !ratings_queried {
                ratings_queried = true;
                match exchange_query(device, RATINGS_QUERY) {
                    Ok(reply) => match parse_ratings(&reply.bytes) {
                        Ok(ratings) => battery_nominal = Some(ratings.nominal_battery_voltage),
                        Err(error) => eprintln!("UPS ratings response is invalid: {error}"),
                    },
                    Err(error) => {
                        eprintln!("UPS ratings query failed: {error}");
                        connection = None;
                        battery_nominal = None;
                        if last_status != Some(ConnectionStatus::Disconnected) {
                            on_update(history.snapshot(ConnectionStatus::Disconnected, None, None));
                            last_status = Some(ConnectionStatus::Disconnected);
                        }
                        thread::sleep(Duration::from_secs(2));
                        continue;
                    }
                }
            }

            match exchange_query(device, TELEMETRY_QUERY) {
                Ok(reply) => match parse_q1(&reply.bytes) {
                    Ok(telemetry) => {
                        let previous_beeper_state = telemetry.beeper_enabled;
                        let battery_percent = battery_nominal.and_then(|nominal| {
                            estimated_battery_percent(telemetry.battery_voltage, nominal)
                        });
                        history.add(&telemetry, battery_percent);
                        last_status = Some(ConnectionStatus::Connected);
                        let mut snapshot = history.snapshot(
                            ConnectionStatus::Connected,
                            Some(telemetry.clone()),
                            battery_percent,
                        );
                        snapshot.sampled_at = Some(chrono::Local::now().naive_local());
                        snapshot.sampled_instant = Some(Instant::now());
                        on_update(snapshot);

                        if beeper_requests.try_recv().is_ok() {
                            let toggle_result = toggle_beeper(device)
                                .and_then(|()| exchange_query(device, TELEMETRY_QUERY))
                                .and_then(|reply| {
                                    parse_q1(&reply.bytes)
                                        .map_err(|error| -> Box<dyn Error> { Box::new(error) })
                                });
                            beeper_pending.store(false, Ordering::Relaxed);
                            match toggle_result {
                                Ok(updated) => {
                                    let message = if updated.beeper_enabled == previous_beeper_state
                                    {
                                        Some("UPS tidak merespons perintah beep".to_owned())
                                    } else {
                                        None
                                    };
                                    let battery_percent = battery_nominal.and_then(|nominal| {
                                        estimated_battery_percent(updated.battery_voltage, nominal)
                                    });
                                    history.add(&updated, battery_percent);
                                    let mut snapshot = history.snapshot(
                                        ConnectionStatus::Connected,
                                        Some(updated),
                                        battery_percent,
                                    );
                                    snapshot.beeper_message = message;
                                    snapshot.sampled_at = Some(chrono::Local::now().naive_local());
                                    snapshot.sampled_instant = Some(Instant::now());
                                    on_update(snapshot);
                                }
                                Err(error) => {
                                    eprintln!("UPS beeper toggle failed: {error}");
                                    connection = None;
                                    battery_nominal = None;
                                    ratings_queried = false;
                                    let mut snapshot = history.snapshot(
                                        ConnectionStatus::Disconnected,
                                        None,
                                        None,
                                    );
                                    snapshot.beeper_message =
                                        Some(format!("Gagal mengirim perintah beep: {error}"));
                                    on_update(snapshot);
                                    last_status = Some(ConnectionStatus::Disconnected);
                                    thread::sleep(Duration::from_secs(2));
                                    continue;
                                }
                            }
                        }
                    }
                    Err(error) => {
                        eprintln!("UPS Q1 response is invalid: {error}");
                        last_status = Some(ConnectionStatus::Stale);
                        on_update(history.snapshot(ConnectionStatus::Stale, None, None));
                    }
                },
                Err(error) => {
                    eprintln!("UPS Q1 query failed: {error}");
                    connection = None;
                    battery_nominal = None;
                    ratings_queried = false;
                    if last_status != Some(ConnectionStatus::Disconnected) {
                        on_update(history.snapshot(ConnectionStatus::Disconnected, None, None));
                        last_status = Some(ConnectionStatus::Disconnected);
                    }
                    thread::sleep(Duration::from_secs(2));
                    continue;
                }
            }

            thread::sleep(Duration::from_secs(2));
        }
    }

    pub fn start_polling<F>(
        stop: Arc<AtomicBool>,
        beeper_requests: Receiver<()>,
        beeper_pending: Arc<AtomicBool>,
        on_update: F,
    ) -> JoinHandle<()>
    where
        F: Fn(PollSnapshot) + Send + 'static,
    {
        thread::spawn(move || poll_loop(stop, beeper_requests, beeper_pending, on_update))
    }

    pub fn probe() -> Result<(), Box<dyn Error>> {
        let executable = std::env::current_exe()?;
        let directory = executable.parent().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "cannot determine executable directory",
            )
        })?;
        let log_path = directory.join("ups-probe.log");
        let mut log = File::create(&log_path)?;
        log_line(
            &mut log,
            &format!("Eaton 5L USB probe (VID {VENDOR_ID:04X}, PID {PRODUCT_ID:04X})"),
        )?;

        let api = match HidApi::new() {
            Ok(api) => api,
            Err(error) => {
                log_line(&mut log, &format!("HID initialization failed: {error}"))?;
                return Err(error.into());
            }
        };
        let device = match api.open(VENDOR_ID, PRODUCT_ID) {
            Ok(device) => device,
            Err(error) => {
                log_line(&mut log, &format!("USB device open failed: {error}"))?;
                return Err(error.into());
            }
        };

        for command in PROBE_COMMANDS {
            log_line(&mut log, &format!("{command}:"))?;
            match exchange_query(&device, command) {
                Ok(reply) => {
                    log_line(
                        &mut log,
                        if reply.timed_out {
                            "  status: TIMEOUT waiting for carriage return"
                        } else {
                            "  status: received carriage return"
                        },
                    )?;
                    log_bytes(&mut log, &reply.bytes)?;
                }
                Err(error) => {
                    log_line(&mut log, &format!("  error: {error}"))?;
                    log_line(&mut log, "  text: \"\"")?;
                    log_line(&mut log, "  hex:")?;
                }
            }
        }
        log_line(&mut log, &format!("Log written to {}", log_path.display()))?;
        Ok(())
    }
}

#[cfg(windows)]
pub use windows::{probe, start_polling};

#[cfg(not(windows))]
pub fn probe() -> Result<(), Box<dyn std::error::Error>> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "--probe is supported only on Windows",
    )
    .into())
}

#[cfg(not(windows))]
pub fn start_polling<F>(
    stop: Arc<AtomicBool>,
    _beeper_requests: Receiver<()>,
    _beeper_pending: Arc<AtomicBool>,
    on_update: F,
) -> JoinHandle<()>
where
    F: Fn(PollSnapshot) + Send + 'static,
{
    std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            on_update(PollSnapshot {
                status: ConnectionStatus::Disconnected,
                telemetry: None,
                battery_percent: None,
                beeper_enabled: None,
                beeper_message: None,
                sampled_at: None,
                sampled_instant: None,
                input_history: Vec::new(),
                output_history: Vec::new(),
                frequency_history: Vec::new(),
                temperature_history: Vec::new(),
                load_history: Vec::new(),
                battery_history: Vec::new(),
            });
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    })
}

#[cfg(test)]
mod tests {
    use super::decode_hid_report;
    use crate::ups::protocol::PROBE_COMMANDS;

    #[test]
    fn probe_commands_are_read_only_allowlist() {
        assert_eq!(PROBE_COMMANDS, ["QPI", "QS", "Q1", "QGS", "QMOD", "I", "F"]);
        assert!(!PROBE_COMMANDS.contains(&"Q"));
    }

    #[test]
    fn hid_report_keeps_first_payload_byte_and_requires_eight_bytes() {
        let payload = b"QPI\r\0\0\0\0";
        assert_eq!(decode_hid_report(payload).unwrap(), *payload);
        assert!(decode_hid_report(&payload[..7]).is_err());
    }
}
