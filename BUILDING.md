# Release builds

Use stable Rust 1.99 or newer with the native linker for your platform. Linux requires the ALSA development headers and a graphical desktop. The Ubuntu package list is in [the CI workflow](.github/workflows/ci.yml).

Windows builds embed [the application icon](assets/flipoxide.ico) using the Windows SDK resource compiler with MSVC or MinGW's `windres` with GNU Rust. The [SVG source](assets/flipoxide.svg) is included for editing.

Run these checks from the repository root on each target operating system.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo check --locked --no-default-features
cargo build --locked --release
```

The executable is `target/release/flipoxide.exe` on Windows and `target/release/flipoxide` on macOS and Linux. To omit desktop notifications, build with `cargo build --locked --release --no-default-features`.

For distribution, include [LICENSE](LICENSE) and the embedded font’s [OFL license](assets/OFL.txt). Verify audio output, a timer notification, alarm snooze and window restoration on each target desktop before packaging.
