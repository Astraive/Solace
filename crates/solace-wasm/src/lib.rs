//! Native and browser bootstrap boundary.
#![forbid(unsafe_code)]

pub mod bridge_exchange;
pub mod bridge_patches;
pub mod build_and_load;
pub mod dispatch;
pub mod handles;

#[cfg(any(test, target_arch = "wasm32", feature = "parity-verification"))]
mod bridge_errors;

#[cfg(test)]
mod bridge_error_tests;

#[cfg(target_arch = "wasm32")]
mod bootstrap_exports;

#[cfg(target_arch = "wasm32")]
mod handles_exports;

#[cfg(test)]
mod bridge_exchange_tests;

#[cfg(feature = "parity-verification")]
pub mod parity;

#[cfg(feature = "boundary-cost-verification")]
pub mod boundary_cost;

#[cfg(feature = "ordinary-history-replay")]
mod bridge_history;
