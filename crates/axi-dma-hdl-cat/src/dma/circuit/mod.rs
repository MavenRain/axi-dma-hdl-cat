//! hdl-cat Circuit implementations for the DMA engine.
//!
//! The DMA engine composes:
//! - A register file (AXI-Lite slave for control/status registers)
//! - A DMA controller FSM (sequences master read/write transfers)
//!
//! The register file maps the five DMA registers (control, status,
//! source, destination, length) to AXI-Lite slave transactions.
//! Since the mapping is a direct passthrough of the AXI-Lite slave,
//! the register file Sync machine is the slave itself.

pub mod register_file;
