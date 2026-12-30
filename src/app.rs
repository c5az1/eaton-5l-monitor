use crate::ups::parser::Q1Telemetry;
use crate::ups::usb::{self, ConnectionStatus, PollSnapshot};
use crate::MainWindow;
use slint::ComponentHandle;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, AtomicU32, Ordering},
    Arc,
};

const DEFAULT_RATING_WATTS: u32 = 360;

fn settings_path() -> io::Result<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "cannot determine the user configuration directory",
            )
        })?;
    Ok(base.join("eaton-5l-monitor").join("rating-watts"))
}

fn load_rating(path: &Path) -> io::Result<u32> {
    match fs::read_to_string(path) {
        Ok(contents) => {
            let rating = contents.trim().parse::<u32>().map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid saved UPS rating: {error}"),
                )
            })?;
            if rating == 0 || rating > i32::MAX as u32 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "saved UPS rating must be between 1 and 2147483647 W",
                ));
            }
            Ok(rating)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(DEFAULT_RATING_WATTS),
        Err(error) => Err(error),
    }
}

fn save_rating(path: &Path, rating: u32) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "rating settings path has no parent directory",
        )
    })?;
    fs::create_dir_all(parent)?;
    fs::write(path, format!("{rating}\n"))
}

fn chart_paths(values: &[f32], minimum: f32, maximum: f32) -> (String, String) {
    if values.is_empty() || maximum <= minimum {
        return (String::new(), String::new());
    }

    let capacity = values.len().saturating_mul(16).saturating_add(32);
    let mut line = String::with_capacity(capacity);
    let mut fill = String::with_capacity(capacity);
    let point = |index: usize, value: f32| {
        let x = if values.len() == 1 {
            0.0
        } else {
            index as f32 * 100.0 / (values.len() - 1) as f32
        };
        let normalized = ((value - minimum) / (maximum - minimum)).clamp(0.0, 1.0);
        (x, (1.0 - normalized) * 100.0)
    };

    let (first_x, first_y) = point(0, values[0]);
    write!(&mut line, "M {first_x:.2} {first_y:.2}")
        .expect("writing chart coordinates to a String cannot fail");
    write!(&mut fill, "M 0 100 L {first_x:.2} {first_y:.2}")
        .expect("writing chart coordinates to a String cannot fail");
    for (index, value) in values.iter().copied().enumerate().skip(1) {
        let (x, y) = point(index, value);
        write!(&mut line, " L {x:.2} {y:.2}")
            .expect("writing chart coordinates to a String cannot fail");
        write!(&mut fill, " L {x:.2} {y:.2}")
            .expect("writing chart coordinates to a String cannot fail");
    }
    fill.push_str(" L 100 100 Z");
    (line, fill)
}

fn operating_mode(telemetry: &Q1Telemetry) -> &'static str {
    if telemetry.ups_failed {
        "UPS fault"
    } else if telemetry.utility_failed {
        "Battery mode"
    } else if telemetry.voltage_regulation_active {
        "AVR mode"
    } else {
        "Line mode"
    }
}

fn clear_telemetry(window: &MainWindow) {
    window.set_operating_mode("--".into());
    window.set_input_voltage("--".into());
    window.set_output_voltage("--".into());
    window.set_frequency("--".into());
    window.set_battery_temperature("--".into());
    window.set_load_display("--".into());
    window.set_battery_display("--".into());
}

fn update_window(window: &MainWindow, snapshot: PollSnapshot, rating_watts: u32) {
    if snapshot.status == ConnectionStatus::Disconnected
        && window.get_connection_status().as_str() == "Disconnected"
    {
        return;
    }

    let (status, status_color) = match snapshot.status {
        ConnectionStatus::Disconnected => {
            ("Disconnected", slint::Color::from_rgb_u8(133, 133, 133))
        }
        ConnectionStatus::Connected => ("Connected", slint::Color::from_rgb_u8(76, 204, 125)),
        ConnectionStatus::Stale => ("Data basi", slint::Color::from_rgb_u8(250, 204, 82)),
    };
    window.set_connection_status(status.into());
    window.set_connection_color(status_color);

    if let Some(telemetry) = snapshot.telemetry {
        window.set_operating_mode(operating_mode(&telemetry).into());
        window.set_input_voltage(format!("{:.1} V", telemetry.input_voltage).into());
        window.set_output_voltage(format!("{:.1} V", telemetry.output_voltage).into());
        window.set_frequency(format!("{:.1} Hz", telemetry.frequency_hz).into());
        window.set_battery_temperature(format!("{:.1} °C", telemetry.battery_temperature_c).into());
        let watts = telemetry.load_percent * rating_watts as f32 / 100.0;
        window.set_load_display(format!("{:.0}% (~{watts:.0} W)", telemetry.load_percent).into());
        window.set_battery_display(
            snapshot
                .battery_percent
                .map(|percent| format!("~{percent:.0}%"))
                .unwrap_or_else(|| "--".into())
                .into(),
        );
    } else {
        clear_telemetry(window);
    }

    let (line, fill) = chart_paths(&snapshot.input_history, 0.0, 240.0);
    window.set_input_line(line.into());
    window.set_input_fill(fill.into());
    let (line, fill) = chart_paths(&snapshot.output_history, 0.0, 240.0);
    window.set_output_line(line.into());
    window.set_output_fill(fill.into());
    let (line, fill) = chart_paths(&snapshot.frequency_history, 45.0, 55.0);
    window.set_frequency_line(line.into());
    window.set_frequency_fill(fill.into());
    let (line, fill) = chart_paths(&snapshot.temperature_history, 0.0, 50.0);
    window.set_temperature_line(line.into());
    window.set_temperature_fill(fill.into());
    let (line, fill) = chart_paths(&snapshot.load_history, 0.0, 100.0);
    window.set_load_line(line.into());
    window.set_load_fill(fill.into());
    let (line, fill) = chart_paths(&snapshot.battery_history, 0.0, 100.0);
    window.set_battery_line(line.into());
    window.set_battery_fill(fill.into());
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let config_file = settings_path()?;
    let initial_rating = load_rating(&config_file)?;
    let window = MainWindow::new()?;
    window.set_app_version(env!("CARGO_PKG_VERSION").into());
    window.set_rating_input(initial_rating.to_string().into());

    let current_rating = Arc::new(AtomicU32::new(initial_rating));
    let callback_rating = Arc::clone(&current_rating);
    let callback_config = config_file.clone();
    let weak_window = window.as_weak();
    window.on_save_rating(move |value| {
        let rating = match value.trim().parse::<u32>() {
            Ok(rating) if rating > 0 && rating <= i32::MAX as u32 => rating,
            _ => {
                if let Some(window) = weak_window.upgrade() {
                    window.set_settings_error("Masukkan rating bilangan bulat lebih dari 0".into());
                }
                return;
            }
        };

        if let Err(error) = save_rating(&callback_config, rating) {
            if let Some(window) = weak_window.upgrade() {
                window.set_settings_error(format!("Gagal menyimpan: {error}").into());
            }
            return;
        }

        callback_rating.store(rating, Ordering::Relaxed);
        if let Some(window) = weak_window.upgrade() {
            window.set_rating_input(rating.to_string().into());
            window.set_settings_error("".into());
            window.set_settings_open(false);
        }
    });

    let stop = Arc::new(AtomicBool::new(false));
    let callback_stop = Arc::clone(&stop);
    let weak_window = window.as_weak();
    let poll_rating = Arc::clone(&current_rating);
    let worker = usb::start_polling(callback_stop, move |snapshot| {
        let weak_window = weak_window.clone();
        let poll_rating = Arc::clone(&poll_rating);
        if let Err(error) = slint::invoke_from_event_loop(move || {
            if let Some(window) = weak_window.upgrade() {
                update_window(&window, snapshot, poll_rating.load(Ordering::Relaxed));
            }
        }) {
            eprintln!("Could not update UPS UI: {error}");
        }
    });

    let result = window.run();
    stop.store(true, Ordering::Relaxed);
    if worker.join().is_err() {
        return Err(io::Error::other("UPS polling thread panicked").into());
    }
    result?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{chart_paths, load_rating, operating_mode, save_rating};
    use crate::ups::parser::parse_q1;
    use std::fs;

    #[test]
    fn chart_paths_stay_empty_without_samples() {
        assert_eq!(chart_paths(&[], 0.0, 100.0), (String::new(), String::new()));
    }

    #[test]
    fn chart_paths_map_values_to_the_viewbox() {
        let (line, fill) = chart_paths(&[0.0, 50.0, 100.0], 0.0, 100.0);
        assert_eq!(line, "M 0.00 100.00 L 50.00 50.00 L 100.00 0.00");
        assert_eq!(
            fill,
            "M 0 100 L 0.00 100.00 L 50.00 50.00 L 100.00 0.00 L 100 100 Z"
        );
    }

    #[test]
    fn rating_setting_round_trips_and_missing_file_uses_default() {
        let directory =
            std::env::temp_dir().join(format!("eaton-monitor-settings-{}", std::process::id()));
        let path = directory.join("rating-watts");
        let _ = fs::remove_dir_all(&directory);

        assert_eq!(load_rating(&path).unwrap(), 360);
        save_rating(&path, 480).unwrap();
        assert_eq!(load_rating(&path).unwrap(), 480);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn q1_status_bits_drive_the_display_mode() {
        let telemetry = parse_q1(b"(199.4 199.4 235.3 019 50.3 13.3 25.0 00101000\r").unwrap();
        assert_eq!(operating_mode(&telemetry), "AVR mode");
    }
}
