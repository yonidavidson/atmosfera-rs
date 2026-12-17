//! A small, causal surface forecast. Times are Unix seconds in UTC.
pub mod data;
#[cfg(any(test, target_arch = "wasm32"))]
mod earth;
pub mod experiment;
pub mod model;
pub mod score;
pub mod transport;
#[cfg(target_arch = "wasm32")]
mod ui;
