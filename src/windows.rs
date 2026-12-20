//! Windows rendering and whole-window opacity.
use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetupCreateNew};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongW, SetLayeredWindowAttributes, SetWindowLongW, GWL_EXSTYLE, LWA_ALPHA,
    WS_EX_LAYERED,
};

/// Avoid even probing OpenGL: Intel's ig9icd64 can crash on a driver worker thread.
pub(crate) fn graphics() -> WgpuConfiguration {
    let mut setup = WgpuSetupCreateNew::default();
    setup.instance_descriptor.backends = wgpu::Backends::DX12;
    WgpuConfiguration {
        wgpu_setup: setup.into(),
        ..Default::default()
    }
}

/// DX12 presents an opaque surface. Apply opacity once, to the composed window.
pub(crate) struct Opacity(u8);

impl Default for Opacity {
    fn default() -> Self {
        Self(255)
    }
}

impl Opacity {
    /// Only change the window style when the slider first leaves full opacity.
    pub(crate) fn apply(&mut self, frame: &eframe::Frame, opacity: f32) {
        let alpha = (opacity * 255.).round() as u8;
        if self.0 == alpha {
            return;
        }
        let Ok(handle) = frame.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(win) = handle.as_raw() else {
            return;
        };
        let hwnd = win.hwnd.get() as *mut _;
        // SAFETY: the borrowed window is live on its event thread during update.
        // Only the layered bit changes. No handle is retained across frames.
        unsafe {
            let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            if style & WS_EX_LAYERED as i32 == 0 {
                SetWindowLongW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED as i32);
            }
            if SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA) == 0 {
                eprintln!(
                    "Cannot change window opacity: {}",
                    std::io::Error::last_os_error()
                );
                return;
            }
        }
        self.0 = alpha;
    }
}

#[test]
fn windows_never_probes_the_opengl_driver() {
    let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = graphics().wgpu_setup else {
        panic!("expected an explicit backend selection");
    };
    assert_eq!(setup.instance_descriptor.backends, wgpu::Backends::DX12);
}
