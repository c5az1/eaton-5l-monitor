use crate::energy::{DailyReading, EnergyTracker};
use crate::ups::parser::Q1Telemetry;
use crate::ups::usb::{self, ConnectionStatus, PollSnapshot};
use crate::MainWindow;
use chrono::{Datelike, Local, NaiveDate};
use slint::ComponentHandle;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, AtomicU32, Ordering},
    mpsc, Arc, Mutex,
};
use std::time::{Duration, Instant};

const DEFAULT_RATING_WATTS: u32 = 360;
const DEFAULT_WINDOW_WIDTH: f32 = 380.0;
const DEFAULT_WINDOW_HEIGHT: f32 = 306.0;
const MIN_FONT_SCALE: f32 = 0.6;
const MAX_FONT_SCALE: f32 = 2.4;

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

fn ui_settings_path() -> io::Result<PathBuf> {
    Ok(settings_path()?.with_file_name("ui-settings"))
}

fn energy_path() -> io::Result<PathBuf> {
    Ok(settings_path()?.with_file_name("daily-kwh"))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct UiSettings {
    width: f32,
    height: f32,
    font_scale: f32,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            width: DEFAULT_WINDOW_WIDTH,
            height: DEFAULT_WINDOW_HEIGHT,
            font_scale: 1.0,
        }
    }
}

impl UiSettings {
    fn normalized(self) -> Self {
        let font_scale = if self.font_scale.is_finite() {
            self.font_scale.clamp(MIN_FONT_SCALE, MAX_FONT_SCALE)
        } else {
            1.0
        };
        Self {
            width: if self.width.is_finite() {
                self.width.clamp(DEFAULT_WINDOW_WIDTH * font_scale, 4000.0)
            } else {
                DEFAULT_WINDOW_WIDTH * font_scale
            },
            height: if self.height.is_finite() {
                self.height
                    .clamp(DEFAULT_WINDOW_HEIGHT * font_scale, 4000.0)
            } else {
                DEFAULT_WINDOW_HEIGHT * font_scale
            },
            font_scale,
        }
    }
}

fn load_ui_settings(path: &Path) -> io::Result<UiSettings> {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(UiSettings::default());
        }
        Err(error) => return Err(error),
    };

    let mut settings = UiSettings::default();
    for line in contents.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().parse::<f32>().map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid saved UI setting {key}: {error}"),
            )
        })?;
        match key.trim() {
            "width" => settings.width = value,
            "height" => settings.height = value,
            "font_scale" => settings.font_scale = value,
            _ => {}
        }
    }
    Ok(settings.normalized())
}

fn save_ui_settings(path: &Path, settings: UiSettings) -> io::Result<()> {
    let settings = settings.normalized();
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "UI settings path has no parent directory",
        )
    })?;
    fs::create_dir_all(parent)?;
    fs::write(
        path,
        format!(
            "width={:.0}\nheight={:.0}\nfont_scale={:.1}\n",
            settings.width, settings.height, settings.font_scale
        ),
    )
}

fn window_size(window: &MainWindow) -> (f32, f32) {
    let scale_factor = window.window().scale_factor();
    let size = window.window().size();
    (
        size.width as f32 / scale_factor,
        size.height as f32 / scale_factor,
    )
}

fn settings_for_window(window: &MainWindow) -> UiSettings {
    let (width, height) = window_size(window);
    UiSettings {
        width,
        height,
        font_scale: window.get_font_scale(),
    }
    .normalized()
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
    if values.is_empty() || maximum <= minimum || !values.iter().any(|value| value.is_finite()) {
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
    let Some((first_index, first_value)) = values
        .iter()
        .copied()
        .enumerate()
        .find(|(_, value)| value.is_finite())
    else {
        return (String::new(), String::new());
    };
    let (first_x, first_y) = point(first_index, first_value);
    write!(&mut line, "M {first_x:.2} {first_y:.2}")
        .expect("writing chart coordinates to a String cannot fail");
    if first_index == 0 {
        fill.push_str("M 0 100");
    } else {
        write!(&mut fill, "M 0 100 L {first_x:.2} 100")
            .expect("writing chart coordinates to a String cannot fail");
    }
    write!(&mut fill, " L {first_x:.2} {first_y:.2}")
        .expect("writing chart coordinates to a String cannot fail");
    for (index, value) in values.iter().copied().enumerate().skip(first_index + 1) {
        if !value.is_finite() {
            continue;
        }
        let (x, y) = point(index, value);
        write!(&mut line, " L {x:.2} {y:.2}")
            .expect("writing chart coordinates to a String cannot fail");
        write!(&mut fill, " L {x:.2} {y:.2}")
            .expect("writing chart coordinates to a String cannot fail");
    }
    let last_x = values
        .iter()
        .copied()
        .enumerate()
        .rev()
        .find(|(_, value)| value.is_finite())
        .map(|(index, _)| point(index, 0.0).0)
        .expect("there is a finite chart value");
    if last_x >= 100.0 {
        fill.push_str(" L 100 100 Z");
    } else {
        write!(&mut fill, " L {last_x:.2} 100 Z")
            .expect("writing chart coordinates to a String cannot fail");
    }
    (line, fill)
}

fn weekday_label(date: NaiveDate) -> &'static str {
    match date.weekday().number_from_monday() {
        1 => "S",
        2 => "S",
        3 => "R",
        4 => "K",
        5 => "J",
        6 => "S",
        7 => "M",
        _ => unreachable!("weekday numbers are between one and seven"),
    }
}

fn set_kwh_bar(window: &MainWindow, index: usize, height: f32, label: &str) {
    match index {
        0 => {
            window.set_kwh_bar_0(height);
            window.set_kwh_label_0(label.into());
        }
        1 => {
            window.set_kwh_bar_1(height);
            window.set_kwh_label_1(label.into());
        }
        2 => {
            window.set_kwh_bar_2(height);
            window.set_kwh_label_2(label.into());
        }
        3 => {
            window.set_kwh_bar_3(height);
            window.set_kwh_label_3(label.into());
        }
        4 => {
            window.set_kwh_bar_4(height);
            window.set_kwh_label_4(label.into());
        }
        5 => {
            window.set_kwh_bar_5(height);
            window.set_kwh_label_5(label.into());
        }
        6 => {
            window.set_kwh_bar_6(height);
            window.set_kwh_label_6(label.into());
        }
        _ => unreachable!("the weekly chart contains seven bars"),
    }
}

fn update_kwh_tooltip(window: &MainWindow, readings: &[DailyReading], fraction: f32) {
    let index = ((fraction.clamp(0.0, 1.0) * readings.len() as f32).floor() as usize)
        .min(readings.len() - 1);
    let reading = &readings[index];
    window.set_kwh_hover_index(index as i32);
    window.set_kwh_tooltip_date(reading.date.format("%Y-%m-%d").to_string().into());
    window.set_kwh_tooltip_value(
        reading
            .kwh
            .map(|value| format!("~{value:.2} kWh"))
            .unwrap_or_else(|| "Tidak ada data".to_owned())
            .into(),
    );
}

fn update_load_chart_tooltip(window: &MainWindow, charts: &ChartData, rating: u32, fraction: f32) {
    let Some(last_index) = charts.load.len().checked_sub(1) else {
        window.set_load_chart_hover_index(-1);
        return;
    };
    let index = (fraction.clamp(0.0, 1.0) * last_index as f32).round() as usize;
    let load = charts.load[index];
    let battery = charts
        .battery
        .get(index)
        .copied()
        .filter(|value| value.is_finite());
    window.set_load_chart_hover_index(index as i32);
    window.set_load_chart_hover_x(if last_index == 0 {
        0.0
    } else {
        index as f32 / last_index as f32
    });
    window.set_load_chart_hover_y((100.0 - load).clamp(0.0, 100.0) / 100.0);
    window.set_battery_chart_hover_y(
        battery
            .map(|value| (100.0 - value).clamp(0.0, 100.0) / 100.0)
            .unwrap_or(-1.0),
    );
    window.set_load_tooltip_watts(format!("~{:.0} W", load * rating as f32 / 100.0).into());
    window.set_battery_tooltip_percent(
        battery
            .map(|value| format!("~{value:.0}%"))
            .unwrap_or_else(|| "~--%".to_owned())
            .into(),
    );
}

fn set_kwh_card(window: &MainWindow, tracker: &EnergyTracker, today: NaiveDate) {
    let readings = tracker.last_seven_days(today);
    let max_value = readings
        .iter()
        .filter_map(|reading| reading.kwh)
        .fold(0.0_f64, f64::max);
    for (index, reading) in readings.iter().enumerate() {
        let height = reading
            .kwh
            .map(|value| {
                if max_value > 0.0 {
                    (value / max_value) as f32
                } else {
                    0.0
                }
            })
            .unwrap_or(0.0);
        set_kwh_bar(
            window,
            index,
            height.clamp(0.0, 1.0),
            weekday_label(reading.date),
        );
    }

    let today_total = readings
        .iter()
        .find(|reading| reading.date == today)
        .and_then(|reading| reading.kwh);
    window.set_kwh_total(
        today_total
            .map(|value| format!("{value:.2}"))
            .unwrap_or_else(|| "--".to_owned())
            .into(),
    );
    window.set_kwh_month_total(format!("{:.2}", tracker.total_for_month(today)).into());

    if window.get_kwh_hover_index() >= 0 {
        update_kwh_tooltip(window, &readings, window.get_kwh_chart_hover_fraction());
    }
}

#[derive(Default)]
struct ChartData {
    load: Vec<f32>,
    battery: Vec<f32>,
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
    let (status, status_color) = match snapshot.status {
        ConnectionStatus::Disconnected => {
            ("Disconnected", slint::Color::from_rgb_u8(133, 133, 133))
        }
        ConnectionStatus::Connected => ("Connected", slint::Color::from_rgb_u8(76, 204, 125)),
        ConnectionStatus::Stale => ("Data basi", slint::Color::from_rgb_u8(250, 204, 82)),
    };
    window.set_connection_status(status.into());
    window.set_connection_color(status_color);
    window.set_beeper_connected(snapshot.status == ConnectionStatus::Connected);
    window.set_beeper_enabled(snapshot.beeper_enabled.unwrap_or(false));
    if let Some(message) = snapshot.beeper_message {
        window.set_beeper_message(message.into());
    }

    if let Some(telemetry) = snapshot.telemetry.as_ref() {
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
    let ui_config_file = ui_settings_path()?;
    let energy_file = energy_path()?;
    let initial_energy = EnergyTracker::load(&energy_file)?;
    let initial_ui_settings = load_ui_settings(&ui_config_file)?;
    let window = MainWindow::new()?;
    window.set_font_scale(initial_ui_settings.font_scale);
    window.window().set_size(slint::LogicalSize::new(
        initial_ui_settings.width,
        initial_ui_settings.height,
    ));
    window.set_app_version(env!("CARGO_PKG_VERSION").into());
    window.set_rating_input(initial_rating.to_string().into());
    set_kwh_card(&window, &initial_energy, Local::now().date_naive());

    let last_saved_size = std::rc::Rc::new(std::cell::Cell::new((
        initial_ui_settings.width,
        initial_ui_settings.height,
    )));
    let weak_window = window.as_weak();
    window.on_resize_by(move |delta_x, delta_y| {
        if let Some(window) = weak_window.upgrade() {
            let scale = window.get_font_scale();
            let (width, height) = window_size(&window);
            let new_width = (width + delta_x).max(DEFAULT_WINDOW_WIDTH * scale);
            let new_height = (height + delta_y).max(DEFAULT_WINDOW_HEIGHT * scale);
            window
                .window()
                .set_size(slint::LogicalSize::new(new_width, new_height));
        }
    });

    let callback_saved_size = std::rc::Rc::clone(&last_saved_size);
    let callback_ui_config = ui_config_file.clone();
    let weak_window = window.as_weak();
    window.on_zoom(move |direction| {
        if let Some(window) = weak_window.upgrade() {
            let next_scale =
                ((window.get_font_scale() + direction as f32 * 0.1) * 10.0).round() / 10.0;
            let next_scale = next_scale.clamp(MIN_FONT_SCALE, MAX_FONT_SCALE);
            if next_scale == window.get_font_scale() {
                return;
            }
            window.set_font_scale(next_scale);
            let (width, height) = window_size(&window);
            let width = width.max(DEFAULT_WINDOW_WIDTH * next_scale);
            let height = height.max(DEFAULT_WINDOW_HEIGHT * next_scale);
            window
                .window()
                .set_size(slint::LogicalSize::new(width, height));
            let settings = UiSettings {
                width,
                height,
                font_scale: next_scale,
            };
            match save_ui_settings(&callback_ui_config, settings) {
                Ok(()) => {
                    callback_saved_size.set((width, height));
                    window.set_settings_error("".into());
                }
                Err(error) => {
                    eprintln!("Could not save UI settings: {error}");
                    window.set_settings_error(format!("Gagal menyimpan: {error}").into());
                }
            }
        }
    });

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

    let energy_tracker = Arc::new(Mutex::new(initial_energy));
    let chart_data = Arc::new(Mutex::new(ChartData::default()));
    let weak_window = window.as_weak();
    let callback_energy = Arc::clone(&energy_tracker);
    window.on_kwh_chart_hover(move |fraction| {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        if fraction < 0.0 {
            window.set_kwh_hover_index(-1);
            return;
        }
        let now = Local::now().date_naive();
        let tracker = callback_energy
            .lock()
            .expect("energy tracker mutex poisoned");
        update_kwh_tooltip(&window, &tracker.last_seven_days(now), fraction);
    });

    let weak_window = window.as_weak();
    let callback_charts = Arc::clone(&chart_data);
    let callback_rating = Arc::clone(&current_rating);
    window.on_load_chart_hover(move |fraction| {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        if fraction < 0.0 {
            window.set_load_chart_hover_index(-1);
            return;
        }
        let charts = callback_charts.lock().expect("chart data mutex poisoned");
        let rating = callback_rating.load(Ordering::Relaxed);
        update_load_chart_tooltip(&window, &charts, rating, fraction);
    });

    let (beeper_sender, beeper_receiver) = mpsc::channel();
    let beeper_pending = Arc::new(AtomicBool::new(false));
    let callback_pending = Arc::clone(&beeper_pending);
    let weak_window = window.as_weak();
    window.on_toggle_beeper(move || {
        let Some(window) = weak_window.upgrade() else {
            return;
        };
        if !window.get_beeper_connected()
            || callback_pending
                .compare_exchange(false, true, Ordering::Relaxed, Ordering::Relaxed)
                .is_err()
        {
            return;
        }
        window.set_beeper_pending(true);
        window.set_beeper_message("".into());
        if beeper_sender.send(()).is_err() {
            callback_pending.store(false, Ordering::Relaxed);
            window.set_beeper_pending(false);
            window.set_beeper_message("Gagal mengirim perintah beep".into());
        }
    });

    let stop = Arc::new(AtomicBool::new(false));
    let callback_stop = Arc::clone(&stop);
    let weak_window = window.as_weak();
    let poll_rating = Arc::clone(&current_rating);
    let poll_energy = Arc::clone(&energy_tracker);
    let poll_charts = Arc::clone(&chart_data);
    let poll_pending = Arc::clone(&beeper_pending);
    let worker = usb::start_polling(
        callback_stop,
        beeper_receiver,
        Arc::clone(&beeper_pending),
        move |snapshot| {
            let weak_window = weak_window.clone();
            let poll_rating = Arc::clone(&poll_rating);
            let poll_energy = Arc::clone(&poll_energy);
            let poll_charts = Arc::clone(&poll_charts);
            let poll_pending = Arc::clone(&poll_pending);
            if let Err(error) = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak_window.upgrade() {
                    let rating = poll_rating.load(Ordering::Relaxed);
                    let now = Local::now();
                    {
                        let mut tracker =
                            poll_energy.lock().expect("energy tracker mutex poisoned");
                        let sampled_at = snapshot.sampled_at.unwrap_or_else(|| now.naive_local());
                        let sampled_instant = snapshot.sampled_instant.unwrap_or_else(Instant::now);
                        let has_sample_time =
                            snapshot.sampled_at.is_some() && snapshot.sampled_instant.is_some();
                        tracker.record(
                            snapshot.status == ConnectionStatus::Connected && has_sample_time,
                            if has_sample_time {
                                snapshot
                                    .telemetry
                                    .as_ref()
                                    .map(|telemetry| telemetry.load_percent)
                            } else {
                                None
                            },
                            rating,
                            sampled_at,
                            sampled_instant,
                        );
                        set_kwh_card(&window, &tracker, now.date_naive());
                    }
                    {
                        let mut charts = poll_charts.lock().expect("chart data mutex poisoned");
                        charts.load.clone_from(&snapshot.load_history);
                        charts.battery.clone_from(&snapshot.battery_history);
                        if window.get_load_chart_hovering() {
                            update_load_chart_tooltip(
                                &window,
                                &charts,
                                rating,
                                window.get_load_chart_hover_fraction(),
                            );
                        }
                    }
                    window.set_beeper_pending(poll_pending.load(Ordering::Relaxed));
                    update_window(&window, snapshot, rating);
                }
            }) {
                eprintln!("Could not update UPS UI: {error}");
            }
        },
    );

    let callback_saved_size = std::rc::Rc::clone(&last_saved_size);
    let callback_ui_config = ui_config_file.clone();
    let weak_window = window.as_weak();
    let settings_timer = slint::Timer::default();
    settings_timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(1),
        move || {
            if let Some(window) = weak_window.upgrade() {
                let (width, height) = window_size(&window);
                let (saved_width, saved_height) = callback_saved_size.get();
                if (width - saved_width).abs() > 1.0 || (height - saved_height).abs() > 1.0 {
                    match save_ui_settings(&callback_ui_config, settings_for_window(&window)) {
                        Ok(()) => callback_saved_size.set((width, height)),
                        Err(error) => {
                            eprintln!("Could not save UI settings: {error}");
                            window.set_settings_error(format!("Gagal menyimpan: {error}").into());
                        }
                    }
                }
            }
        },
    );

    let callback_energy = Arc::clone(&energy_tracker);
    let callback_energy_file = energy_file.clone();
    let weak_window = window.as_weak();
    let energy_timer = slint::Timer::default();
    energy_timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(30),
        move || {
            let now = Local::now().date_naive();
            let tracker = callback_energy
                .lock()
                .expect("energy tracker mutex poisoned");
            if let Err(error) = tracker.save(&callback_energy_file) {
                eprintln!("Could not save daily energy: {error}");
            }
            if let Some(window) = weak_window.upgrade() {
                set_kwh_card(&window, &tracker, now);
            }
        },
    );

    let result = window.run();
    stop.store(true, Ordering::Relaxed);
    if worker.join().is_err() {
        return Err(io::Error::other("UPS polling thread panicked").into());
    }
    energy_tracker
        .lock()
        .expect("energy tracker mutex poisoned")
        .save(&energy_file)?;
    result?;
    save_ui_settings(&ui_config_file, settings_for_window(&window))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        chart_paths, load_rating, load_ui_settings, operating_mode, save_rating, save_ui_settings,
        UiSettings, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH,
    };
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
    fn ui_settings_round_trip_and_missing_file_uses_defaults() {
        let directory =
            std::env::temp_dir().join(format!("eaton-monitor-ui-settings-{}", std::process::id()));
        let path = directory.join("ui-settings");
        let _ = fs::remove_dir_all(&directory);

        assert_eq!(load_ui_settings(&path).unwrap(), UiSettings::default());
        let settings = UiSettings {
            width: 640.0,
            height: 480.0,
            font_scale: 1.4,
        };
        save_ui_settings(&path, settings).unwrap();
        assert_eq!(load_ui_settings(&path).unwrap(), settings);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn ui_settings_keep_window_large_enough_for_scaled_text() {
        let settings = UiSettings {
            width: 100.0,
            height: 100.0,
            font_scale: 9.0,
        }
        .normalized();
        assert_eq!(settings.font_scale, 2.4);
        assert_eq!(settings.width, DEFAULT_WINDOW_WIDTH * 2.4);
        assert_eq!(settings.height, DEFAULT_WINDOW_HEIGHT * 2.4);
    }

    #[test]
    fn q1_status_bits_drive_the_display_mode() {
        let telemetry = parse_q1(b"(199.4 199.4 235.3 019 50.3 13.3 25.0 00101000\r").unwrap();
        assert_eq!(operating_mode(&telemetry), "AVR mode");
    }
}
