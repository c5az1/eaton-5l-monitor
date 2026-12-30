#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod energy;
mod ups;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next()) {
        (None, None) => app::run()?,
        (Some(arg), None) if arg == "--probe" => ups::usb::probe()?,
        _ => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Usage: eaton-5l-monitor [--probe]",
            )
            .into());
        }
    }

    Ok(())
}
