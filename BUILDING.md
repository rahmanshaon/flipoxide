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

## GitHub Actions

Pushes to `main`, pull requests and manual runs use standard Windows, macOS and Ubuntu runners. The job checks the event's public visibility before scheduling any runners and checks the live repository again before checkout. Private events skip the job. Use **Run workflow** for a fresh check because reruns reuse the original event.

Before making the repository private, cancel any pending or running jobs and wait for them to stop. Keep a [zero-dollar Actions budget with paid usage blocked](https://github.com/settings/billing/budgets) as a backstop. Older commits can contain workflows without visibility checks.

## Packaging

After a native release build, run `python3 scripts/package.py` from the project root (`python scripts/package.py` on Windows). The archive in `target/release/` includes the executable, README and both licenses. macOS builds include an app bundle.

The release workflow uses a standard Intel Mac to build both macOS architectures. To reproduce it on an Intel Mac, also run `rustup target add aarch64-apple-darwin`, `cargo build --locked --release --target aarch64-apple-darwin` and `python3 scripts/package.py --universal`. This produces an ad hoc signed universal app without notarization.

To prepare a GitHub release, create a draft through the Releases API. Use the Cargo version prefixed with `v` as the tag and the full `main` commit SHA as `target_commitish`. Run the Rust workflow on `main` with the numeric draft ID. Only this manual release job has write access. It checks the draft, verifies public visibility again and uploads the archives directly to the draft. Review the three files and their SHA-256 digests before publishing.
