#[cfg(windows)]
mod window;
pub use window::*;

#[cfg(not(windows))]
mod linux;
#[cfg(not(windows))]
pub use linux::*;
