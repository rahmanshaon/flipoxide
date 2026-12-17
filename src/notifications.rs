//! Optional system notifications, independent of playback.
use crate::state::settings::Sound;

// Unpackaged Windows builds need their own sender identity. Otherwise the
// notification backend attributes every reminder to Windows PowerShell.
#[cfg(all(feature = "notifications", windows))]
fn register_sender() -> windows_registry::Result<&'static str> {
    const ID: &str = "Flipoxide.Desktop";
    let key =
        windows_registry::CURRENT_USER.create(format!(r"Software\Classes\AppUserModelId\{ID}"))?;
    if key.get_string("DisplayName").as_deref().ok() != Some("Flipoxide") {
        key.set_string("DisplayName", "Flipoxide")?;
    }
    Ok(ID)
}

/// Dispatch a desktop alert without delaying the UI thread.
pub fn send(options: &Sound, message: &str) {
    #[cfg(feature = "notifications")]
    if options.notify {
        let body = message.to_owned();
        std::thread::spawn(move || {
            let mut toast = notify_rust::Notification::new();
            toast.appname("Flipoxide").summary("Flipoxide").body(&body);
            #[cfg(windows)]
            match register_sender() {
                Ok(id) => {
                    toast.app_id(id);
                }
                Err(error) => {
                    eprintln!("Unable to register the Flipoxide notification sender: {error}");
                    return;
                }
            }
            if let Err(error) = toast.show() {
                eprintln!("Desktop notification failed: {error}");
            }
        });
    }
    #[cfg(not(feature = "notifications"))]
    let _ = (options, message);
}
