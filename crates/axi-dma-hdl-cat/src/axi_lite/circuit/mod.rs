//! hdl-cat Circuit implementations for AXI-Lite.
//!
//! This module provides Circuit-based implementations of AXI-Lite
//! components, replacing the original `RustHDL` Logic implementations.

pub mod bus;
pub mod combinators;
pub mod master;
pub mod slave;