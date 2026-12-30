use std::fmt;

const Q1_REPLY_LEN: usize = 47;
const F_REPLY_LEN: usize = 22;

#[derive(Clone, Debug, PartialEq)]
pub struct Q1Telemetry {
    pub input_voltage: f32,
    pub output_voltage: f32,
    pub load_percent: f32,
    pub frequency_hz: f32,
    pub battery_voltage: f32,
    pub battery_temperature_c: f32,
    pub utility_failed: bool,
    pub voltage_regulation_active: bool,
    pub ups_failed: bool,
    pub beeper_enabled: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpsRatings {
    pub nominal_battery_voltage: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError(String);

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ParseError {}

fn fields(reply: &[u8], prefix: u8, expected_len: usize) -> Result<Vec<&str>, ParseError> {
    if reply.len() != expected_len || reply.first() != Some(&prefix) || reply.last() != Some(&b'\r')
    {
        return Err(ParseError(format!(
            "unexpected reply framing (expected {expected_len} bytes, prefix {:?}, and CR)",
            prefix as char
        )));
    }

    let body = std::str::from_utf8(&reply[1..reply.len() - 1])
        .map_err(|_| ParseError("reply contains invalid UTF-8".into()))?;
    Ok(body.split_ascii_whitespace().collect())
}

fn parse_number(value: &str, field_name: &str) -> Result<f32, ParseError> {
    let parsed = value
        .parse::<f32>()
        .map_err(|_| ParseError(format!("invalid {field_name} value '{value}'")))?;
    if !parsed.is_finite() {
        return Err(ParseError(format!("non-finite {field_name} value")));
    }
    Ok(parsed)
}

pub fn parse_q1(reply: &[u8]) -> Result<Q1Telemetry, ParseError> {
    let values = fields(reply, b'(', Q1_REPLY_LEN)?;
    if values.len() != 8 {
        return Err(ParseError(format!(
            "Q1 reply has {} fields; expected 8",
            values.len()
        )));
    }

    let status = values[7].as_bytes();
    if status.len() != 8 || !status.iter().all(|bit| matches!(bit, b'0' | b'1')) {
        return Err(ParseError(
            "Q1 status must contain exactly 8 binary bits".into(),
        ));
    }

    let input_voltage = parse_number(values[0], "input voltage")?;
    let input_fault_voltage = parse_number(values[1], "input fault voltage")?;
    let output_voltage = parse_number(values[2], "output voltage")?;
    let load_percent = parse_number(values[3], "load")?;
    let frequency_hz = parse_number(values[4], "frequency")?;
    let battery_voltage = parse_number(values[5], "battery voltage")?;
    let battery_temperature_c = parse_number(values[6], "battery temperature")?;

    if !(0.0..=100.0).contains(&load_percent) {
        return Err(ParseError(format!(
            "load percentage {load_percent} is outside 0..=100"
        )));
    }
    if input_voltage < 0.0
        || input_fault_voltage < 0.0
        || output_voltage < 0.0
        || frequency_hz < 0.0
        || battery_voltage < 0.0
    {
        return Err(ParseError(
            "Q1 reply contains a negative measurement".into(),
        ));
    }

    Ok(Q1Telemetry {
        input_voltage,
        output_voltage,
        load_percent,
        frequency_hz,
        battery_voltage,
        battery_temperature_c,
        utility_failed: status[0] == b'1',
        voltage_regulation_active: status[2] == b'1',
        ups_failed: status[3] == b'1',
        beeper_enabled: status[7] == b'1',
    })
}

pub fn parse_ratings(reply: &[u8]) -> Result<UpsRatings, ParseError> {
    let values = fields(reply, b'#', F_REPLY_LEN)?;
    if values.len() != 4 {
        return Err(ParseError(format!(
            "F reply has {} fields; expected 4",
            values.len()
        )));
    }

    let nominal_output_voltage = parse_number(values[0], "nominal output voltage")?;
    let nominal_input_current = parse_number(values[1], "nominal input current")?;
    let nominal_battery_voltage = parse_number(values[2], "nominal battery voltage")?;
    let nominal_frequency = parse_number(values[3], "nominal frequency")?;
    if nominal_output_voltage <= 0.0 || nominal_battery_voltage <= 0.0 || nominal_frequency <= 0.0 {
        return Err(ParseError(
            "nominal voltage and frequency values must be greater than zero".into(),
        ));
    }
    if nominal_input_current < 0.0 {
        return Err(ParseError(
            "nominal input current must not be negative".into(),
        ));
    }
    Ok(UpsRatings {
        nominal_battery_voltage,
    })
}

pub fn estimated_battery_percent(voltage: f32, nominal_voltage: f32) -> Option<f32> {
    if !voltage.is_finite() || !nominal_voltage.is_finite() || nominal_voltage <= 0.0 {
        return None;
    }

    let low_voltage = nominal_voltage * 104.0 / 120.0;
    let high_voltage = nominal_voltage * 130.0 / 120.0;
    Some(((voltage - low_voltage) / (high_voltage - low_voltage) * 100.0).clamp(0.0, 100.0))
}

#[cfg(test)]
mod tests {
    use super::{estimated_battery_percent, parse_q1, parse_ratings};

    const Q1_REPLY: &[u8] = b"(199.4 199.4 235.3 019 50.3 13.3 25.0 00101000\r";
    const F_REPLY: &[u8] = b"#230.0 002 12.00 50.0\r";

    #[test]
    fn parses_the_observed_q1_reply() {
        let telemetry = parse_q1(Q1_REPLY).unwrap();
        assert_eq!(telemetry.input_voltage, 199.4);
        assert_eq!(telemetry.output_voltage, 235.3);
        assert_eq!(telemetry.load_percent, 19.0);
        assert_eq!(telemetry.frequency_hz, 50.3);
        assert_eq!(telemetry.battery_voltage, 13.3);
        assert_eq!(telemetry.battery_temperature_c, 25.0);
        assert!(!telemetry.utility_failed);
        assert!(telemetry.voltage_regulation_active);
        assert!(!telemetry.ups_failed);
        assert!(!telemetry.beeper_enabled);
    }

    #[test]
    fn reads_beeper_state_from_the_rightmost_q1_status_bit() {
        let enabled = parse_q1(b"(199.4 199.4 235.3 019 50.3 13.3 25.0 00101001\r").unwrap();
        let disabled = parse_q1(b"(199.4 199.4 235.3 019 50.3 13.3 25.0 10101000\r").unwrap();

        assert!(enabled.beeper_enabled);
        assert!(!disabled.beeper_enabled);
    }

    #[test]
    fn parses_the_observed_f_ratings_reply() {
        let ratings = parse_ratings(F_REPLY).unwrap();
        assert_eq!(ratings.nominal_battery_voltage, 12.0);
    }

    #[test]
    fn rejects_echo_truncated_and_invalid_q1_replies() {
        assert!(parse_q1(b"Q1\r").is_err());
        assert!(parse_q1(&Q1_REPLY[..Q1_REPLY.len() - 1]).is_err());

        let mut bad_voltage = Q1_REPLY.to_vec();
        bad_voltage[8] = b'x';
        assert!(parse_q1(&bad_voltage).is_err());

        let mut bad_bits = Q1_REPLY.to_vec();
        bad_bits[38] = b'2';
        assert!(parse_q1(&bad_bits).is_err());
    }

    #[test]
    fn rejects_malformed_ratings_reply() {
        assert!(parse_ratings(b"#230.0 xxx 12.00 50.0\r").is_err());
    }

    #[test]
    fn estimates_battery_charge_from_nominal_voltage() {
        assert_eq!(estimated_battery_percent(13.3, 12.0), Some(100.0));
        assert_eq!(estimated_battery_percent(10.4, 12.0), Some(0.0));
        assert_eq!(estimated_battery_percent(12.0, 0.0), None);
    }
}
