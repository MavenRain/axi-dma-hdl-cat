//! DMA register file as an AXI-Lite slave [`Sync`] machine.
//!
//! Maps the DMA control/status/address/length registers to
//! AXI-Lite read/write transactions.  The register file is
//! the AXI-Lite slave with the first 5 registers assigned to
//! DMA functions:
//!
//! | Reg | Offset | Function          |
//! |-----|--------|-------------------|
//! |   0 | 0x00   | Control           |
//! |   1 | 0x04   | Status            |
//! |   2 | 0x08   | Source Address    |
//! |   3 | 0x0C   | Destination Addr  |
//! |   4 | 0x10   | Transfer Length   |
//!
//! Since the original `RustHDL` `DmaRegisterFile` was a pure
//! passthrough wrapper around `AxiLiteSlave`, the [`Sync`] machine
//! is constructed by delegating to [`axi_lite_slave_sync`].

use hdl_cat_error::Error;

use crate::axi_lite::circuit::slave::{AxiLiteSlaveSync, axi_lite_slave_sync};

/// Construct the DMA register file [`Sync`] machine.
///
/// This is the AXI-Lite slave configured for the DMA register
/// map.  The wire layout and handshake protocol are identical
/// to [`axi_lite_slave_sync`].
///
/// # Errors
///
/// Returns an error if IR construction fails.
pub fn dma_register_file_sync() -> Result<AxiLiteSlaveSync, Error> {
    axi_lite_slave_sync()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_file_builds_successfully() -> Result<(), Error> {
        let rf = dma_register_file_sync()?;
        assert_eq!(rf.state_wire_count(), 10);
        assert_eq!(rf.initial_state().len(), 264);
        Ok(())
    }
}
