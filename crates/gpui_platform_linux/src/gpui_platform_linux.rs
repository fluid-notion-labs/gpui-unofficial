#![cfg(any(target_os = "linux", target_os = "freebsd"))]
mod linux;

#[cfg(any(feature = "wayland", feature = "x11"))]
pub use linux::current_platform_with_gpu;
pub use linux::{current_platform, linux_platform};
