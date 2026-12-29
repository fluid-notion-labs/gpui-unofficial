mod dispatcher;
mod display_connection;
mod headless;
mod keyboard;
mod platform;
#[cfg(any(feature = "wayland", feature = "x11"))]
mod power;
mod system_notifications;
#[cfg(any(feature = "wayland", feature = "x11"))]
mod text_system;
#[cfg(any(feature = "wayland", feature = "x11"))]
mod texture_window;
#[cfg(feature = "wayland")]
mod wayland;
#[cfg(feature = "x11")]
mod x11;

#[cfg(any(feature = "wayland", feature = "x11"))]
mod xdg_desktop_portal;

pub use dispatcher::*;
pub(crate) use display_connection::{Backend, DisplayConnection, select_backend};
pub(crate) use headless::*;
pub(crate) use keyboard::*;
pub(crate) use platform::*;
#[cfg(any(feature = "wayland", feature = "x11"))]
pub(crate) use text_system::*;
#[cfg(any(feature = "wayland", feature = "x11"))]
pub(crate) use texture_window::TextureWindow;
#[cfg(feature = "wayland")]
pub(crate) use wayland::*;
#[cfg(feature = "x11")]
pub(crate) use x11::*;

use std::rc::Rc;

use gpui::WindowingModes;

/// Returns the default platform implementation for the current OS.
///
/// A windowed platform connects to the display server the process environment names, or starts
/// headless when it names none, and can switch between those modes later. A headless platform
/// stays headless.
pub fn current_platform(headless: bool) -> Rc<dyn gpui::Platform> {
    if headless || std::env::var_os("GPUI_HEADLESS").is_some() {
        linux_platform(WindowingModes::HEADLESS)
    } else {
        linux_platform(WindowingModes::all())
    }
}

/// Returns a platform that may switch among `allowed_modes`.
///
/// It starts windowed in the process's own environment, or headless if that names no allowed
/// display server. Set another initial mode with [`gpui::Application::with_windowing`].
pub fn linux_platform(allowed_modes: WindowingModes) -> Rc<dyn gpui::Platform> {
    Rc::new(LinuxPlatform::new(allowed_modes))
}

/// Returns a platform that shares the given wgpu resources with its renderer.
///
/// Takes a [`gpui_renderer_wgpu::GpuContext`] handle: it may be empty (the first
/// window's renderer then fills it, with an instance bound to the platform's own
/// display connection — required, since surfaces must be created from the same
/// connection their window belongs to) or prefilled by the caller. Either way the
/// embedder holds the same handle and can create textures on the shared device.
#[cfg(any(feature = "wayland", feature = "x11"))]
pub fn current_platform_with_gpu(
    gpu_context: gpui_renderer_wgpu::GpuContext,
) -> Rc<dyn gpui::Platform> {
    Rc::new(LinuxPlatform::new_with_gpu(
        WindowingModes::all(),
        gpu_context,
    ))
}
