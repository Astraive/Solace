//! Native and browser bootstrap boundary.
#![forbid(unsafe_code)]

pub mod bridge_patches;
pub mod build_and_load;
pub mod dispatch;
pub mod handles;

#[cfg(target_arch = "wasm32")]
mod bootstrap_exports;

#[cfg(target_arch = "wasm32")]
mod handles_exports;
