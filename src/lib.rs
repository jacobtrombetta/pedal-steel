//! pedal-steel — core library for pedal steel utilities.
//!
//! Expose modules and a small, convenient public API for the CLI and tests.

pub mod copedent;
pub mod display;
pub mod guitar;
pub mod tunings;

#[cfg(target_arch = "wasm32")]
pub mod wasm;
