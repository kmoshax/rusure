//! Page strokes -> timed servo set-points. Shared by the PC tools, the browser (wasm) and the ESP32
//! firmware (`no_std`), so the preview shows exactly what the robot does.
//!
//! Units: millimetres, seconds, degrees. Page frame: u right, v down, 74 x 90 mm (portrait).
//! Robot frame: x across the 90 mm side, y away from the servos.

#![no_std]
extern crate alloc;

pub mod calibration;
pub mod geom;
pub mod job;
pub mod machine;
pub mod path;
pub mod planner;
pub mod servo;

pub use geom::{Pt, Stroke};
pub use machine::Machine;

/// Page size in mm: u (away from the robot) x v (across, robot's right = +).
pub const PAGE_W: f32 = 74.0;
pub const PAGE_H: f32 = 90.0;
