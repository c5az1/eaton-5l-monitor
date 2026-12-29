mod app;
mod ups;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    app::run()
}
