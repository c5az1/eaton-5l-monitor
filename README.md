# Eaton 5L Monitor

A Slint desktop application for monitoring an Eaton 5L UPS. The current interface displays demonstration telemetry; USB telemetry integration is still under development.

## Technology

- Rust (stable)
- Slint GUI
- Windows 10/11, x64 (`x86_64-pc-windows-msvc`)
- Cross-compiled on Ubuntu with `cargo-xwin`

## Build locally

Build for the current host with Rust stable:

```sh
cargo build --release
```

To cross-compile the Windows x64 executable from Ubuntu, install Rust stable and the `x86_64-pc-windows-msvc` target, the Linux Slint build dependencies listed in `.github/workflows/build-release.yml`, and `cargo-xwin`:

```sh
cargo install cargo-xwin
cargo xwin build --release --target x86_64-pc-windows-msvc
```

The Windows executable is written to:

```text
target/x86_64-pc-windows-msvc/release/eaton-5l-monitor.exe
```

## Build a Windows artifact

The Windows x64 build is started manually in GitHub Actions. It does not create a commit, tag, or GitHub Release.

1. Push the changes to any branch.
2. Open **GitHub → Actions → Build (manual) → Run workflow**.
3. Optionally enter `version` as stable `X.Y.Z`; otherwise choose `patch`, `minor`, or `major` for `bump_type`.
4. Download the executable and its `.sha256` checksum from the workflow run's artifact.

The workflow tests on Ubuntu, updates the package version only in its runner, and cross-compiles with `cargo-xwin`. Artifacts are named `eaton-5l-monitor-vX.Y.Z-build.N-windows-x64`; `N` is the GitHub Actions run number. Each artifact contains the `.exe` and matching `.sha256` file and is retained for 14 days.

## Version numbering

The workflow version is `X.Y.Z-build.N`. When `version` is supplied, its `X.Y.Z` value is used directly. Otherwise the workflow increments the latest stable SemVer Git tag:

- `patch`: `0.1.0` → `0.1.1`
- `minor`: `0.1.1` → `0.2.0`
- `major`: `0.2.0` → `1.0.0`

Prerelease tags and tags that are not valid SemVer are ignored. If no stable version tag exists, it uses the current `Cargo.toml` version. The resulting package version is available to Rust through Cargo's `CARGO_PKG_VERSION` and displayed in the application footer.

## Probe UPS USB responses

Run `eaton-5l-monitor.exe --probe` on Windows with the UPS connected to write the raw responses for the seven read-only Qx queries to the console and `ups-probe.log` next to the executable. No window is opened. Do not send other commands: some Qx commands control the UPS output.
