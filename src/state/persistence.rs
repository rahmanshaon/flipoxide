//! Safe local JSON storage.
use super::settings::Settings;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Resolve the per-user settings file.
pub fn path() -> io::Result<PathBuf> {
    directories::BaseDirs::new()
        .map(|d| d.config_dir().join("flipoxide").join("settings.json"))
        .ok_or_else(|| io::Error::other("Configuration directory unavailable"))
}

/// Read and validate an exported or local file.
pub fn read(path: &Path) -> io::Result<Settings> {
    let mut value: Settings = serde_json::from_slice(&fs::read(path)?)?;
    value.normalize();
    Ok(value)
}

/// Fall back safely and report unreadable files.
pub fn load() -> Settings {
    path().and_then(|p| read(&p)).unwrap_or_else(|err| {
        if err.kind() != io::ErrorKind::NotFound {
            eprintln!("Using default settings: {err}");
        }
        Settings::default()
    })
}

/// Write beside the destination before replacing it.
pub fn write(path: &Path, value: &Settings) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_recover() -> io::Result<()> {
        let file = std::env::temp_dir().join(format!("flipoxide-{}.json", std::process::id()));
        let mut s = Settings::default();
        s.theme.index = 4;
        write(&file, &s)?;
        assert_eq!(read(&file)?, s);
        fs::write(&file, br#"{"appearance":{"speed":99999}}"#)?;
        assert_eq!(read(&file)?.appearance.speed, 950);
        fs::write(&file, b"{broken")?;
        assert!(read(&file).is_err());
        fs::remove_file(file)
    }
}
