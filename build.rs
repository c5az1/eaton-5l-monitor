use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/eaton.ico");
    println!("cargo:rerun-if-changed=assets/eaton-icon.svg");
    println!("cargo:rerun-if-changed=assets/gear.svg");
    slint_build::compile("ui/main.slint").expect("Failed to compile Slint UI");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let llvm_rc = find_llvm_rc().expect("llvm-rc is required to embed Windows resources");
        let probe = Command::new(&llvm_rc)
            .arg("/?")
            .output()
            .expect("could not execute llvm-rc");
        let help = format!(
            "{}{}",
            String::from_utf8_lossy(&probe.stdout),
            String::from_utf8_lossy(&probe.stderr)
        );
        if !help.contains("LLVM Resource Converter") {
            panic!("{} is not LLVM's resource compiler", llvm_rc.display());
        }

        println!("cargo:rerun-if-changed=assets/eaton.ico");
        std::env::set_var("RC_PATH", llvm_rc);
        let mut resources = winresource::WindowsResource::new();
        resources
            .set_icon("assets/eaton.ico")
            .set("ProductName", "Eaton 5L Monitor")
            .set("FileDescription", "Eaton 5L UPS Monitor");
        resources
            .compile()
            .expect("Failed to embed Eaton icon and version information");
    }
}

fn find_llvm_rc() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|directory| {
        ["llvm-rc", "llvm-rc.exe"]
            .into_iter()
            .map(|name| directory.join(name))
            .find(|candidate| candidate.is_file())
    })
}
