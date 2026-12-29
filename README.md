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

## Create a release

Releases are built manually by GitHub Actions; pushes and pull requests do not start a release build.

1. Push the changes to `main` or a `release/*` branch.
2. Open **GitHub → Actions → Build & Release → Run workflow**.
3. Select the release branch and choose `patch`, `minor`, or `major` for `bump_type`.
4. Start the workflow and wait for the Windows x64 build and release.
5. Download the executable and its `.sha256` checksum from the GitHub Release.

The workflow builds on Ubuntu using Rust stable and `cargo-xwin`. It checks out the selected release branch, updates `Cargo.toml` and `Cargo.lock`, builds and verifies the executable, then commits the version metadata, pushes a `vX.Y.Z` tag, and publishes a GitHub Release with generated change notes. A failed build does not commit version metadata or create a tag or release.

## Version numbering

Versions use stable Semantic Versioning (`MAJOR.MINOR.PATCH`). The first release uses the current `Cargo.toml` version without incrementing it. Later releases increment the latest stable SemVer Git tag:

- `patch`: `0.1.0` → `0.1.1`
- `minor`: `0.1.1` → `0.2.0`
- `major`: `0.2.0` → `1.0.0`

Prerelease tags and tags that are not valid SemVer are ignored. The resulting package version is available to Rust through Cargo's `CARGO_PKG_VERSION` and displayed in the application footer.

## Supported download

GitHub Releases provide `eaton-5l-monitor-vX.Y.Z-windows-x64.exe` and its SHA256 checksum file. This build targets 64-bit Windows 10/11; no local Windows compilation is needed to produce the release.
