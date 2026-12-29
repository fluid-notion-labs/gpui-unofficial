mod window;

use std::rc::Rc;

use gpui::{AnyWindowHandle, PlatformDisplay, PlatformWindow, WindowParams};

pub(crate) use window::HeadlessWindow;

/// The state of a `LinuxPlatform` with no display server.
///
/// It reports no displays and opens [`HeadlessWindow`]s, which lay out and handle input but draw
/// nothing.
pub(crate) struct HeadlessConnection {
    /// Cloned into every open window, so its count tells whether windows are open.
    window_lease: Rc<()>,
    /// Shared by texture windows opened on this connection, so a host texture
    /// window and its children render on one device.
    #[cfg(any(feature = "wayland", feature = "x11"))]
    gpu_context: gpui_renderer_wgpu::GpuContext,
}

impl HeadlessConnection {
    pub(crate) fn new() -> Self {
        Self {
            window_lease: Rc::new(()),
            #[cfg(any(feature = "wayland", feature = "x11"))]
            gpu_context: gpui_renderer_wgpu::GpuContext::new(Default::default()),
        }
    }

    pub(crate) fn has_windows(&self) -> bool {
        Rc::strong_count(&self.window_lease) > 1
    }

    pub(crate) fn displays(&self) -> Vec<Rc<dyn PlatformDisplay>> {
        Vec::new()
    }

    pub(crate) fn primary_display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        None
    }

    pub(crate) fn open_window(
        &self,
        _handle: AnyWindowHandle,
        params: WindowParams,
    ) -> anyhow::Result<Box<dyn PlatformWindow>> {
        Ok(Box::new(HeadlessWindow::new(
            params,
            self.window_lease.clone(),
        )))
    }

    /// Opens a window that renders into an offscreen wgpu texture via
    /// [`crate::linux::TextureWindow`], sharing this connection's GPU context.
    #[cfg(any(feature = "wayland", feature = "x11"))]
    pub(crate) fn open_texture_window(
        &self,
        _handle: AnyWindowHandle,
        options: gpui::TextureWindowOptions,
    ) -> anyhow::Result<Box<dyn PlatformWindow>> {
        let window = crate::linux::TextureWindow::new(
            self.gpu_context.clone(),
            None,
            options,
            gpui::WindowAppearance::Dark,
        )?;
        Ok(Box::new(window))
    }
}
