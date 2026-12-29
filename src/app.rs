use crate::MainWindow;
use slint::ComponentHandle;

pub fn run() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;

    window.set_app_version(env!("CARGO_PKG_VERSION").into());

    // Temporary demonstration data.
    // Will be replaced with actual USB telemetry.
    window.set_connection_status("DEMO MODE".into());
    window.set_input_voltage("220.0 V".into());
    window.set_output_voltage("220.0 V".into());
    window.set_battery_voltage("13.6 V".into());
    window.set_battery_capacity("100%".into());
    window.set_load_percentage("24%".into());
    window.set_frequency("50.0 Hz".into());
    window.set_operating_mode("Line Mode".into());

    window.run()
}
