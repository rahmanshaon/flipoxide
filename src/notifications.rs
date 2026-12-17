//! Optional system notifications, independent of playback.
use crate::state::settings::Sound;

/// Dispatch a desktop alert without delaying the UI thread.
pub fn send(options: &Sound, message: &str) {
    #[cfg(feature = "notifications")]
    if options.notify {
        let body = message.to_owned();
        std::thread::spawn(move || {
            if let Err(error) = notify_rust::Notification::new()
                .appname("Flipoxide")
                .summary("Flipoxide")
                .body(&body)
                .show()
            {
                eprintln!("Desktop notification failed: {error}");
            }
        });
    }
    #[cfg(not(feature = "notifications"))]
    let _ = (options, message);
}
