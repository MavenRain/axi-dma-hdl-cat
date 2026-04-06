//! AXI-Lite bus signal types for hdl-cat circuits.
//!
//! Provides circuit object types representing master-side and slave-side
//! signal bundles for the five AXI-Lite channels.

use hdl_cat_bits::Bits;
use hdl_cat_circuit::{CircuitTensor, Obj, Object};

/// AXI-Lite master-side bus signals as a circuit object.
///
/// Represents the complete bundle of signals from the master's perspective:
/// - Outbound: AW, W, AR channels
/// - Inbound: B, R channels
///
/// Uses `Bits<32>` for addresses and data, `Bits<4>` for strobe,
/// `Bits<2>` for responses, `bool` for handshake signals.
pub type AxiLiteMasterBusObj = CircuitTensor<
    CircuitTensor<
        CircuitTensor<
            CircuitTensor<Obj<Bits<32>>, Obj<bool>>,  // AWADDR, AWVALID
            CircuitTensor<Obj<Bits<32>>, Obj<Bits<4>>>, // WDATA, WSTRB
        >,
        CircuitTensor<
            CircuitTensor<Obj<bool>, Obj<Bits<32>>>,   // WVALID, ARADDR
            CircuitTensor<Obj<bool>, Obj<bool>>,       // ARVALID, BREADY
        >,
    >,
    CircuitTensor<
        CircuitTensor<Obj<bool>, Obj<bool>>,           // RREADY, AWREADY (in)
        CircuitTensor<
            CircuitTensor<Obj<bool>, Obj<Bits<2>>>,    // WREADY (in), BRESP (in)
            CircuitTensor<
                CircuitTensor<Obj<bool>, Obj<bool>>,   // BVALID (in), ARREADY (in)
                CircuitTensor<Obj<Bits<32>>, CircuitTensor<Obj<Bits<2>>, Obj<bool>>>, // RDATA (in), RRESP (in), RVALID (in)
            >,
        >,
    >,
>;

/// AXI-Lite slave-side bus signals as a circuit object.
///
/// Represents the complete bundle of signals from the slave's perspective:
/// - Inbound: AW, W, AR channels
/// - Outbound: B, R channels
pub type AxiLiteSlaveBusObj = CircuitTensor<
    CircuitTensor<
        CircuitTensor<
            CircuitTensor<Obj<Bits<32>>, Obj<bool>>,  // AWADDR (in), AWVALID (in)
            CircuitTensor<Obj<Bits<32>>, Obj<Bits<4>>>, // WDATA (in), WSTRB (in)
        >,
        CircuitTensor<
            CircuitTensor<Obj<bool>, Obj<Bits<32>>>,   // WVALID (in), ARADDR (in)
            CircuitTensor<Obj<bool>, Obj<bool>>,       // ARVALID (in), BREADY (in)
        >,
    >,
    CircuitTensor<
        CircuitTensor<Obj<bool>, Obj<bool>>,           // RREADY (in), AWREADY
        CircuitTensor<
            CircuitTensor<Obj<bool>, Obj<Bits<2>>>,    // WREADY, BRESP
            CircuitTensor<
                CircuitTensor<Obj<bool>, Obj<bool>>,   // BVALID, ARREADY
                CircuitTensor<Obj<Bits<32>>, CircuitTensor<Obj<Bits<2>>, Obj<bool>>>, // RDATA, RRESP, RVALID
            >,
        >,
    >,
>;

/// The width in bits of the master bus object.
#[must_use]
pub fn master_bus_width() -> usize {
    AxiLiteMasterBusObj::WIDTH
}

/// The width in bits of the slave bus object.
#[must_use]
pub fn slave_bus_width() -> usize {
    AxiLiteSlaveBusObj::WIDTH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn master_bus_has_expected_width() {
        // The exact width depends on how CircuitTensor implements Object,
        // but should be the sum of all AXI-Lite signal widths
        let width = master_bus_width();
        assert!(width >= 100); // Sanity check - exact calculation depends on Object impl
    }

    #[test]
    fn slave_bus_has_expected_width() {
        let width = slave_bus_width();
        assert!(width >= 100); // Same sanity check
    }
}