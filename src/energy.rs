use chrono::{Datelike, NaiveDate, NaiveDateTime};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

const MAX_SAMPLE_GAP: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq)]
pub struct DailyReading {
    pub date: NaiveDate,
    pub kwh: Option<f64>,
}

#[derive(Clone, Copy)]
struct Sample {
    instant: Instant,
    local_time: NaiveDateTime,
    watts: f64,
}

#[derive(Default)]
pub struct EnergyTracker {
    totals: BTreeMap<NaiveDate, f64>,
    last_sample: Option<Sample>,
}

impl EnergyTracker {
    pub fn load(path: &Path) -> io::Result<Self> {
        let contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error),
        };

        let mut totals = BTreeMap::new();
        for line in contents.lines() {
            let Some((date, value)) = line.split_once('=') else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid daily energy record",
                ));
            };
            let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid daily energy date: {error}"),
                )
            })?;
            let kwh = value.parse::<f64>().map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid daily energy total: {error}"),
                )
            })?;
            if !kwh.is_finite() || kwh < 0.0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "daily energy total must be finite and non-negative",
                ));
            }
            totals.insert(date, kwh);
        }
        Ok(Self {
            totals,
            last_sample: None,
        })
    }

    pub fn record(
        &mut self,
        connected: bool,
        load_percent: Option<f32>,
        rating_watts: u32,
        local_time: NaiveDateTime,
        instant: Instant,
    ) {
        let Some(load_percent) =
            load_percent.filter(|value| value.is_finite() && (0.0..=100.0).contains(value))
        else {
            self.last_sample = None;
            return;
        };
        if !connected {
            self.last_sample = None;
            return;
        }

        let watts = f64::from(load_percent) * f64::from(rating_watts) / 100.0;
        if let Some(previous) = self.last_sample {
            let elapsed = instant.saturating_duration_since(previous.instant);
            let wall_elapsed = (local_time - previous.local_time).num_milliseconds();
            if !elapsed.is_zero()
                && elapsed <= MAX_SAMPLE_GAP
                && (0..=MAX_SAMPLE_GAP.as_millis() as i64).contains(&wall_elapsed)
            {
                let energy_kwh =
                    (previous.watts + watts) * 0.5 * elapsed.as_secs_f64() / 3_600_000.0;
                self.add_interval(previous.local_time, local_time, energy_kwh);
            }
        }
        self.last_sample = Some(Sample {
            instant,
            local_time,
            watts,
        });
    }

    fn add_interval(&mut self, start: NaiveDateTime, end: NaiveDateTime, energy_kwh: f64) {
        let Some(total_nanos) = (end - start).num_nanoseconds() else {
            *self.totals.entry(end.date()).or_default() += energy_kwh;
            return;
        };
        if total_nanos <= 0 {
            *self.totals.entry(end.date()).or_default() += energy_kwh;
            return;
        }

        let mut segment_start = start;
        while segment_start.date() < end.date() {
            let next_midnight = segment_start
                .date()
                .succ_opt()
                .expect("valid date has a successor")
                .and_hms_opt(0, 0, 0)
                .expect("midnight is a valid time");
            let Some(segment_nanos) = (next_midnight - segment_start).num_nanoseconds() else {
                break;
            };
            let segment_energy = energy_kwh * segment_nanos as f64 / total_nanos as f64;
            *self.totals.entry(segment_start.date()).or_default() += segment_energy;
            segment_start = next_midnight;
        }
        let Some(segment_nanos) = (end - segment_start).num_nanoseconds() else {
            *self.totals.entry(end.date()).or_default() += energy_kwh;
            return;
        };
        let segment_energy = energy_kwh * segment_nanos.max(0) as f64 / total_nanos as f64;
        *self.totals.entry(end.date()).or_default() += segment_energy;
    }

    pub fn last_seven_days(&self, today: NaiveDate) -> Vec<DailyReading> {
        (0..7)
            .rev()
            .map(|days_ago| {
                let date = today
                    .checked_sub_days(chrono::Days::new(days_ago))
                    .expect("seven-day range is a valid date");
                DailyReading {
                    date,
                    kwh: self.totals.get(&date).copied(),
                }
            })
            .collect()
    }

    pub fn total_for_month(&self, today: NaiveDate) -> f64 {
        self.totals
            .iter()
            .filter(|(date, _)| {
                date.year() == today.year() && date.month() == today.month() && **date <= today
            })
            .map(|(_, total)| total)
            .sum()
    }

    #[cfg(test)]
    fn total_for(&self, date: NaiveDate) -> Option<f64> {
        self.totals.get(&date).copied()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let parent = path.parent().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "daily energy path has no parent directory",
            )
        })?;
        fs::create_dir_all(parent)?;
        let mut contents = String::new();
        for (date, kwh) in &self.totals {
            use std::fmt::Write as _;
            writeln!(&mut contents, "{date}={kwh:.9}")
                .expect("writing daily energy records to a String cannot fail");
        }
        fs::write(path, contents)
    }
}

#[cfg(test)]
mod tests {
    use super::EnergyTracker;
    use chrono::{NaiveDate, NaiveDateTime};
    use std::time::{Duration, Instant};

    fn local_time(value: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S").unwrap()
    }

    #[test]
    fn integrates_estimated_load_watt_hours_between_valid_samples() {
        let mut tracker = EnergyTracker::default();
        let instant = Instant::now();
        tracker.record(
            true,
            Some(50.0),
            360,
            local_time("2026-12-30 12:00:00"),
            instant,
        );
        tracker.record(
            true,
            Some(50.0),
            360,
            local_time("2026-12-30 12:00:02"),
            instant + Duration::from_secs(2),
        );

        assert!(
            (tracker
                .total_for(NaiveDate::from_ymd_opt(2026, 12, 30).unwrap())
                .unwrap()
                - 0.0001)
                .abs()
                < 1e-12
        );
    }

    #[test]
    fn splits_energy_at_local_midnight_and_ignores_long_gaps() {
        let mut tracker = EnergyTracker::default();
        let instant = Instant::now();
        tracker.record(
            true,
            Some(100.0),
            360,
            local_time("2026-12-30 23:59:58"),
            instant,
        );
        tracker.record(
            true,
            Some(100.0),
            360,
            local_time("2026-12-31 00:00:02"),
            instant + Duration::from_secs(4),
        );
        tracker.record(
            true,
            Some(100.0),
            360,
            local_time("2026-12-31 00:00:30"),
            instant + Duration::from_secs(32),
        );

        let yesterday = tracker
            .total_for(NaiveDate::from_ymd_opt(2026, 12, 30).unwrap())
            .unwrap();
        let today = tracker
            .total_for(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap())
            .unwrap();
        assert!((yesterday - 0.0002).abs() < 1e-12);
        assert!((today - 0.0002).abs() < 1e-12);
        assert_eq!(
            tracker.last_seven_days(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap())[6].kwh,
            Some(today)
        );
        assert_eq!(
            tracker.last_seven_days(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap())[5].kwh,
            Some(yesterday)
        );
    }

    #[test]
    fn monthly_total_sums_only_recorded_days_in_the_current_month() {
        let mut tracker = EnergyTracker::default();
        tracker
            .totals
            .insert(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(), 4.0);
        tracker
            .totals
            .insert(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(), 1.25);
        tracker
            .totals
            .insert(NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(), 2.5);
        tracker
            .totals
            .insert(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(), 100.0);
        tracker
            .totals
            .insert(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(), 8.0);

        assert_eq!(
            tracker.total_for_month(NaiveDate::from_ymd_opt(2026, 12, 10).unwrap()),
            3.75
        );
    }

    #[test]
    fn monthly_total_starts_at_zero_after_the_calendar_month_changes() {
        let mut tracker = EnergyTracker::default();
        tracker
            .totals
            .insert(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(), 3.75);

        assert_eq!(
            tracker.total_for_month(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()),
            0.0
        );
    }

    #[test]
    fn invalid_or_disconnected_samples_break_the_integration_interval() {
        let mut tracker = EnergyTracker::default();
        let instant = Instant::now();
        tracker.record(
            true,
            Some(10.0),
            360,
            local_time("2026-12-30 12:00:00"),
            instant,
        );
        tracker.record(
            false,
            Some(10.0),
            360,
            local_time("2026-12-30 12:00:02"),
            instant + Duration::from_secs(2),
        );
        tracker.record(
            true,
            Some(10.0),
            360,
            local_time("2026-12-30 12:00:04"),
            instant + Duration::from_secs(4),
        );

        assert_eq!(
            tracker.total_for(NaiveDate::from_ymd_opt(2026, 12, 30).unwrap()),
            None
        );
    }
}
