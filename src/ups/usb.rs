// Eaton 5L USB communication.
//
// Target device:
// VID: 0x0665
// PID: 0x5161

#[cfg(windows)]
const VENDOR_ID: u16 = 0x0665;
#[cfg(windows)]
const PRODUCT_ID: u16 = 0x5161;
const PROBE_COMMANDS: &[&str] = &["QPI", "QS", "Q1", "QGS", "QMOD", "I", "F"];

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

#[cfg(windows)]
mod windows {
    use super::{decode_hid_report, PROBE_COMMANDS, PRODUCT_ID, VENDOR_ID};
    use hidapi::{HidApi, HidDevice};
    use std::error::Error;
    use std::fs::File;
    use std::io::{self, Write};
    use std::time::Instant;

    const REPORT_DATA_LEN: usize = 8;
    const READ_TIMEOUT_MS: i32 = 3_000;
    const QUIET_TIMEOUT_MS: i32 = 500;
    const MAX_FLUSH_REPORTS: usize = 32;
    const MAX_FLUSH_TIME_MS: u128 = 3_000;
    const MAX_REPLY_LEN: usize = 512;

    struct Reply {
        bytes: Vec<u8>,
        timed_out: bool,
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

    fn exchange(device: &HidDevice, command: &str) -> Result<Reply, Box<dyn Error>> {
        flush_stale_reports(device)?;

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
            match exchange(&device, command) {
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
pub use windows::probe;

#[cfg(not(windows))]
pub fn probe() -> Result<(), Box<dyn std::error::Error>> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "--probe is supported only on Windows",
    )
    .into())
}

#[cfg(test)]
mod tests {
    use super::{decode_hid_report, PROBE_COMMANDS};

    #[test]
    fn probe_commands_are_read_only_allowlist() {
        assert_eq!(
            PROBE_COMMANDS,
            &["QPI", "QS", "Q1", "QGS", "QMOD", "I", "F"]
        );
        assert!(!PROBE_COMMANDS.contains(&"Q"));
    }

    #[test]
    fn hid_report_keeps_first_payload_byte_and_requires_eight_bytes() {
        let payload = b"QPI\r\0\0\0\0";
        assert_eq!(decode_hid_report(payload).unwrap(), *payload);
        assert!(decode_hid_report(&payload[..7]).is_err());
    }
}
