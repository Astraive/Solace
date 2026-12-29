//! Native and browser bootstrap boundary.
#![forbid(unsafe_code)]

pub mod build_and_load;

#[cfg(target_arch = "wasm32")]
mod bootstrap_exports;
