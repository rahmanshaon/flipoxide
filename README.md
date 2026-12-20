# Flipoxide

A split-flap clock, study timer and alarm suite built in Rust.

Flipoxide is a desktop app for Windows, macOS and Linux. Timers, study sessions and the stopwatch keep running when you switch tabs. Keep the app open for live alerts. On startup, Flipoxide checks for missed alarms.

## Features

- **Clock** displays local time in 12- or 24-hour format with optional seconds, date and UTC offset.
- **Study** tracks Pomodoro sessions, break cycles, daily goals and focus history.
- **Timer** runs multiple timers with presets, custom durations and finish alerts.
- **Stopwatch** records laps and cumulative splits and copies them to the clipboard.
- **Countdown** saves named dates and rolls the New Year display forward each January.
- **Alarm** supports one-shot and weekly schedules, snooze and gradual volume increases.
- **Settings** includes eight presets, custom colors, four layouts, reduced motion and JSON backups.

## Screenshots

![Flipoxide showing local time with the Classic Black theme](docs/clock.png)

## Installation

**Windows 10 or 11 (x64)** — Open [the latest release](https://github.com/rahmanshaon/flipoxide/releases/latest), download the `Flipoxide-Setup` file ending in `.exe`, then double-click it and select **Install**. Windows may show “Unknown publisher” because the installer is unsigned.

**Portable downloads** — Choose the Windows ZIP or the macOS or Linux archive from [GitHub Releases](https://github.com/rahmanshaon/flipoxide/releases). Extract it and open `flipoxide.exe` on Windows, `Flipoxide.app` on macOS or `flipoxide` on Linux. The Windows and macOS builds have no publisher signature.

To build from source, install stable Rust 1.99 or newer and a native linker. On Linux, install the ALSA, X11, Wayland and OpenGL development packages listed in the [CI workflow](.github/workflows/ci.yml).

From the repository root, build and run the release binary.

```sh
cargo build --release --locked
cargo run --release --locked
```

The executable is in `target/release/`. See [release builds](BUILDING.md) for checks and the option to omit desktop notifications.

## Usage

| Shortcut | Action |
| --- | --- |
| `1`–`7` | Switch tabs in navigation order |
| `Space` | Start or pause Study, Timer or Stopwatch |
| `R` | Reset the current phase, timer or stopwatch |
| `L` | Record a stopwatch lap |
| `F` | Toggle fullscreen |
| `Esc` | Close the shortcut guide or leave fullscreen |
| `Ctrl` + `,` | Open Settings |
| `?` | Show keyboard shortcuts |

## Configuration

Flipoxide saves changes automatically in a local JSON file.

- Windows — `%APPDATA%\flipoxide\settings.json`
- macOS — `~/Library/Application Support/flipoxide/settings.json`
- Linux — `$XDG_CONFIG_HOME/flipoxide/settings.json`, usually `~/.config/flipoxide/settings.json`

In **Settings**, reset a section or choose **Reset all settings** and confirm. **Undo** is available for eight seconds. Resets keep alarms, countdowns and focus history. Use **Data** to export or restore a backup that includes those records.

## License

Flipoxide is available under the [MIT License](LICENSE). The embedded Barlow Condensed font is distributed under the [SIL Open Font License 1.1](assets/OFL.txt).
