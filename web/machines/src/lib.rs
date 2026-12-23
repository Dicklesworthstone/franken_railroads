//! The machinery on the website's 3D stage, worked out by FrankenSim in the visitor's browser.
//!
//! Each module takes plain numbers in SI units and answers with plain numbers, so the page can
//! place and colour real parts from them. Nothing here draws, and nothing here makes up a motion:
//! what a part does is what the solver says.

pub mod bearing;
pub mod gears;
pub mod tooth;

#[cfg(target_arch = "wasm32")]
mod browser;
