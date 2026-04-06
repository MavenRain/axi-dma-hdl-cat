//! AXI-Lite slave as a [`Sync`] state machine.
//!
//! A 5-register slave (matching the DMA register map offsets
//! 0x00..0x10) that implements the AXI-Lite handshake protocol
//! with independent write and read FSMs.
//!
//! # Wire layout
//!
//! **State** (10 wires):
//! `wr_state(4), rd_state(4), wr_addr(32), wr_data(32), rd_addr(32), reg0..reg4(5x32)`
//!
//! **Input** (9 wires):
//! `AWADDR(32), AWVALID(1), WDATA(32), WSTRB(4), WVALID(1), ARADDR(32), ARVALID(1), BREADY(1), RREADY(1)`
//!
//! **Output** (8 wires):
//! `AWREADY(1), WREADY(1), BRESP(2), BVALID(1), ARREADY(1), RDATA(32), RRESP(2), RVALID(1)`

use hdl_cat_circuit::{CircuitArrow, CircuitUnit};
use hdl_cat_error::Error;
use hdl_cat_ir::{HdlGraphBuilder, WireId, WireTy};
use hdl_cat_sync::{machine, Sync};

use super::combinators::{
    with_and_bit, with_const, with_mux, with_not_bit, with_or_bit, with_slice,
    with_eq, zero_bitseq,
};

/// A circuit arrow representing an AXI-Lite slave component.
pub type AxiLiteSlave = CircuitArrow<super::bus::AxiLiteSlaveBusObj, super::bus::AxiLiteMasterBusObj>;

/// The AXI-Lite slave as a synchronous state machine.
///
/// Uses [`CircuitUnit`] phantom parameters because the state
/// layout is assembled by hand at the IR level.
pub type AxiLiteSlaveSync = Sync<CircuitUnit, CircuitUnit, CircuitUnit>;

/// Number of registers in the slave.
const REG_COUNT: usize = 5;

/// Construct a 5-register AXI-Lite slave [`Sync`] machine.
///
/// The slave implements AXI-Lite write (AW+W+B) and read (AR+R)
/// handshake FSMs with a register file at 4-byte-aligned offsets.
///
/// # Errors
///
/// Returns an error if IR construction fails.
#[allow(clippy::similar_names, clippy::too_many_lines)]
pub fn axi_lite_slave_sync() -> Result<AxiLiteSlaveSync, Error> {
    // ----------------------------------------------------------------
    // 1. State wires
    // ----------------------------------------------------------------
    let (bld, wr_state) = HdlGraphBuilder::new().with_wire(WireTy::Bits(4));
    let (bld, rd_state) = bld.with_wire(WireTy::Bits(4));
    let (bld, wr_addr)  = bld.with_wire(WireTy::Bits(32));
    let (bld, wr_data)  = bld.with_wire(WireTy::Bits(32));
    let (bld, rd_addr)  = bld.with_wire(WireTy::Bits(32));
    let (bld, reg0)     = bld.with_wire(WireTy::Bits(32));
    let (bld, reg1)     = bld.with_wire(WireTy::Bits(32));
    let (bld, reg2)     = bld.with_wire(WireTy::Bits(32));
    let (bld, reg3)     = bld.with_wire(WireTy::Bits(32));
    let (bld, reg4)     = bld.with_wire(WireTy::Bits(32));

    let regs = [reg0, reg1, reg2, reg3, reg4];
    let state_wire_count = 10;

    // ----------------------------------------------------------------
    // 2. Data-input wires
    // ----------------------------------------------------------------
    let (bld, i_awaddr)  = bld.with_wire(WireTy::Bits(32));
    let (bld, i_awvalid) = bld.with_wire(WireTy::Bit);
    let (bld, i_wdata)   = bld.with_wire(WireTy::Bits(32));
    let (bld, i_wstrb)   = bld.with_wire(WireTy::Bits(4));
    let (bld, i_wvalid)  = bld.with_wire(WireTy::Bit);
    let (bld, i_araddr)  = bld.with_wire(WireTy::Bits(32));
    let (bld, i_arvalid) = bld.with_wire(WireTy::Bit);
    let (bld, i_bready)  = bld.with_wire(WireTy::Bit);
    let (bld, i_rready)  = bld.with_wire(WireTy::Bit);

    let input_wires: Vec<WireId> = [
        wr_state, rd_state, wr_addr, wr_data, rd_addr,
        reg0, reg1, reg2, reg3, reg4,
        i_awaddr, i_awvalid, i_wdata, i_wstrb, i_wvalid,
        i_araddr, i_arvalid, i_bready, i_rready,
    ].into();

    // ----------------------------------------------------------------
    // 3. Constants
    // ----------------------------------------------------------------
    let (bld, c_st0)     = with_const(bld, 0, 4)?; // IDLE / RD_IDLE
    let (bld, c_st1)     = with_const(bld, 1, 4)?; // GOT_ADDR / RD_GOT_ADDR
    let (bld, c_st2)     = with_const(bld, 2, 4)?; // GOT_DATA / RD_RESP
    let (bld, c_st3)     = with_const(bld, 3, 4)?; // WR_RESP
    let (bld, c_zero32)  = with_const(bld, 0, 32)?;
    let (bld, c_zero2)   = with_const(bld, 0, 2)?;

    // Register index constants (3-bit, for address decode)
    let (bld, c_idx0) = with_const(bld, 0, 3)?;
    let (bld, c_idx1) = with_const(bld, 1, 3)?;
    let (bld, c_idx2) = with_const(bld, 2, 3)?;
    let (bld, c_idx3) = with_const(bld, 3, 3)?;
    let (bld, c_idx4) = with_const(bld, 4, 3)?;
    let idx_consts = [c_idx0, c_idx1, c_idx2, c_idx3, c_idx4];

    // ----------------------------------------------------------------
    // 4. Write-FSM state comparisons
    // ----------------------------------------------------------------
    let (bld, is_wr_idle)     = with_eq(bld, wr_state, c_st0)?;
    let (bld, is_wr_got_addr) = with_eq(bld, wr_state, c_st1)?;
    let (bld, is_wr_got_data) = with_eq(bld, wr_state, c_st2)?;
    let (bld, is_wr_resp)     = with_eq(bld, wr_state, c_st3)?;

    // ----------------------------------------------------------------
    // 5. Write-FSM combinational conditions
    // ----------------------------------------------------------------
    let (bld, not_wvalid)  = with_not_bit(bld, i_wvalid)?;
    let (bld, not_awvalid) = with_not_bit(bld, i_awvalid)?;
    let (bld, aw_and_w)    = with_and_bit(bld, i_awvalid, i_wvalid)?;
    let (bld, aw_not_w)    = with_and_bit(bld, i_awvalid, not_wvalid)?;
    let (bld, not_aw_w)    = with_and_bit(bld, not_awvalid, i_wvalid)?;

    // ----------------------------------------------------------------
    // 6. Write-FSM next state
    // ----------------------------------------------------------------
    // IDLE sub-tree: both→RESP, aw_only→GOT_ADDR, w_only→GOT_DATA, else hold
    let (bld, idle_n0)      = with_mux(bld, not_aw_w, c_st0, c_st2, WireTy::Bits(4))?;
    let (bld, idle_n1)      = with_mux(bld, aw_not_w, idle_n0, c_st1, WireTy::Bits(4))?;
    let (bld, idle_next)    = with_mux(bld, aw_and_w, idle_n1, c_st3, WireTy::Bits(4))?;

    let (bld, got_addr_next) = with_mux(bld, i_wvalid,  c_st1, c_st3, WireTy::Bits(4))?;
    let (bld, got_data_next) = with_mux(bld, i_awvalid, c_st2, c_st3, WireTy::Bits(4))?;
    let (bld, resp_next)     = with_mux(bld, i_bready,  c_st3, c_st0, WireTy::Bits(4))?;

    // Priority mux chain (mutually exclusive states)
    let (bld, nw) = with_mux(bld, is_wr_resp,     wr_state, resp_next,     WireTy::Bits(4))?;
    let (bld, nw) = with_mux(bld, is_wr_got_data, nw,       got_data_next, WireTy::Bits(4))?;
    let (bld, nw) = with_mux(bld, is_wr_got_addr, nw,       got_addr_next, WireTy::Bits(4))?;
    let (bld, next_wr_state) = with_mux(bld, is_wr_idle, nw, idle_next, WireTy::Bits(4))?;

    // ----------------------------------------------------------------
    // 7. Read-FSM state comparisons
    // ----------------------------------------------------------------
    let (bld, is_rd_idle)     = with_eq(bld, rd_state, c_st0)?;
    let (bld, is_rd_got_addr) = with_eq(bld, rd_state, c_st1)?;
    let (bld, is_rd_resp)     = with_eq(bld, rd_state, c_st2)?;

    // ----------------------------------------------------------------
    // 8. Read-FSM next state
    // ----------------------------------------------------------------
    let (bld, rd_idle_next) = with_mux(bld, i_arvalid, c_st0, c_st1, WireTy::Bits(4))?;
    let rd_got_addr_next = c_st2; // unconditional → RESP
    let (bld, rd_resp_next) = with_mux(bld, i_rready, c_st2, c_st0, WireTy::Bits(4))?;

    let (bld, nr) = with_mux(bld, is_rd_resp,     rd_state, rd_resp_next,     WireTy::Bits(4))?;
    let (bld, nr) = with_mux(bld, is_rd_got_addr, nr,       rd_got_addr_next, WireTy::Bits(4))?;
    let (bld, next_rd_state) = with_mux(bld, is_rd_idle, nr, rd_idle_next, WireTy::Bits(4))?;

    // ----------------------------------------------------------------
    // 9. Address / data latching
    // ----------------------------------------------------------------
    let (bld, can_latch_aw) = with_or_bit(bld, is_wr_idle, is_wr_got_data)?;
    let (bld, latch_aw)     = with_and_bit(bld, can_latch_aw, i_awvalid)?;
    let (bld, next_wr_addr) = with_mux(bld, latch_aw, wr_addr, i_awaddr, WireTy::Bits(32))?;

    let (bld, can_latch_w)  = with_or_bit(bld, is_wr_idle, is_wr_got_addr)?;
    let (bld, latch_w)      = with_and_bit(bld, can_latch_w, i_wvalid)?;
    let (bld, next_wr_data) = with_mux(bld, latch_w, wr_data, i_wdata, WireTy::Bits(32))?;

    let (bld, latch_ar)     = with_and_bit(bld, is_rd_idle, i_arvalid)?;
    let (bld, next_rd_addr) = with_mux(bld, latch_ar, rd_addr, i_araddr, WireTy::Bits(32))?;

    // ----------------------------------------------------------------
    // 10. Register write logic
    // ----------------------------------------------------------------
    let (bld, wr_idx) = with_slice(bld, wr_addr, 2, 5)?; // bits [4:2] → 3-bit index

    // For each register: compare index, compute write-enable, mux next value
    let (bld, next_regs) = (0..REG_COUNT).try_fold(
        (bld, Vec::with_capacity(REG_COUNT)),
        |(bld, acc), i| -> Result<(HdlGraphBuilder, Vec<WireId>), Error> {
            let (bld, is_this_reg) = with_eq(bld, wr_idx, idx_consts[i])?;
            let (bld, wr_en) = with_and_bit(bld, is_wr_resp, is_this_reg)?;
            let (bld, next_reg) = with_mux(bld, wr_en, regs[i], wr_data, WireTy::Bits(32))?;
            let next_acc: Vec<WireId> = acc.into_iter().chain(std::iter::once(next_reg)).collect();
            Ok((bld, next_acc))
        },
    )?;

    // ----------------------------------------------------------------
    // 11. Output signals
    // ----------------------------------------------------------------
    let (bld, o_awready) = with_or_bit(bld, is_wr_idle, is_wr_got_data)?;
    let (bld, o_wready)  = with_or_bit(bld, is_wr_idle, is_wr_got_addr)?;
    let o_bresp = c_zero2;      // always OKAY
    let o_bvalid = is_wr_resp;
    let o_arready = is_rd_idle;
    let (bld, o_rvalid) = with_or_bit(bld, is_rd_got_addr, is_rd_resp)?;
    let o_rresp = c_zero2;      // always OKAY

    // ----------------------------------------------------------------
    // 12. Read-data mux (register selection by rd_addr)
    // ----------------------------------------------------------------
    let (bld, rd_idx) = with_slice(bld, rd_addr, 2, 5)?;

    let (bld, o_rdata) = (0..REG_COUNT).try_fold(
        (bld, c_zero32),
        |(bld, candidate), i| {
            let (bld, is_this) = with_eq(bld, rd_idx, idx_consts[i])?;
            with_mux(bld, is_this, candidate, regs[i], WireTy::Bits(32))
        },
    )?;

    // ----------------------------------------------------------------
    // 13. Assemble output and next-state wire lists
    // ----------------------------------------------------------------
    let output_wires: Vec<WireId> = [
        // next-state (10 wires, same order as state)
        next_wr_state, next_rd_state, next_wr_addr, next_wr_data, next_rd_addr,
    ].into_iter()
        .chain(next_regs)
        .chain([
            // data outputs (8 wires)
            o_awready, o_wready, o_bresp, o_bvalid,
            o_arready, o_rdata, o_rresp, o_rvalid,
        ])
        .collect();

    // ----------------------------------------------------------------
    // 14. Initial state: all zeros
    // ----------------------------------------------------------------
    // wr_state(4) + rd_state(4) + wr_addr(32) + wr_data(32) +
    // rd_addr(32) + 5*reg(32) = 264 bits
    let initial_state = zero_bitseq(264);

    let graph = bld.build();

    Ok(machine::from_raw(
        graph,
        input_wires,
        output_wires,
        initial_state,
        state_wire_count,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::combinators::u64_to_bitseq;
    use hdl_cat_kind::BitSeq;

    #[test]
    fn slave_builds_successfully() -> Result<(), Error> {
        let slave = axi_lite_slave_sync()?;
        assert_eq!(slave.state_wire_count(), 10);
        assert_eq!(slave.input_wires().len(), 19);  // 10 state + 9 data
        assert_eq!(slave.output_wires().len(), 18); // 10 next-state + 8 data
        assert_eq!(slave.initial_state().len(), 264);
        Ok(())
    }

    /// Build an input [`BitSeq`] for one slave cycle.
    ///
    /// Fields are concatenated LSB-first in wire declaration order.
    #[allow(clippy::similar_names, clippy::fn_params_excessive_bools, clippy::too_many_arguments)]
    fn slave_input(
        awaddr: u32, awvalid: bool,
        wdata: u32, wstrb: u8, wvalid: bool,
        araddr: u32, arvalid: bool,
        bready: bool, rready: bool,
    ) -> BitSeq {
        let b = u64_to_bitseq(u64::from(awaddr), 32);
        let b = b.concat(BitSeq::from_iter([awvalid]));
        let b = b.concat(u64_to_bitseq(u64::from(wdata), 32));
        let b = b.concat(u64_to_bitseq(u64::from(wstrb), 4));
        let b = b.concat(BitSeq::from_iter([wvalid]));
        let b = b.concat(u64_to_bitseq(u64::from(araddr), 32));
        let b = b.concat(BitSeq::from_iter([arvalid]));
        let b = b.concat(BitSeq::from_iter([bready]));
        b.concat(BitSeq::from_iter([rready]))
    }

    /// Extract a bit-range from a [`BitSeq`] as a `u64`.
    fn extract_u64(bs: &BitSeq, offset: usize, width: usize) -> u64 {
        (0..width).fold(0_u64, |acc, i| {
            let bit = bs.bit(offset + i);
            if bit { acc | (1_u64 << u64::try_from(i).unwrap_or(0)) } else { acc }
        })
    }

    #[test]
    fn write_then_read_round_trip() -> Result<(), Error> {
        use hdl_cat_sim::Testbench;

        let slave = axi_lite_slave_sync()?;

        let inputs = vec![
            // Cycle 0: simultaneous AW+W at address 0x08, data 0xCAFE
            slave_input(0x08, true, 0xCAFE, 0x0F, true, 0, false, false, false),
            // Cycle 1: wait for BVALID, assert BREADY
            slave_input(0, false, 0, 0, false, 0, false, true, false),
            // Cycle 2: idle (write completes)
            slave_input(0, false, 0, 0, false, 0, false, false, false),
            // Cycle 3: read from address 0x08
            slave_input(0, false, 0, 0, false, 0x08, true, false, false),
            // Cycle 4: wait for RVALID
            slave_input(0, false, 0, 0, false, 0, false, false, false),
            // Cycle 5: assert RREADY
            slave_input(0, false, 0, 0, false, 0, false, false, true),
        ];

        let samples = Testbench::new(slave).run(inputs).run()?;
        assert_eq!(samples.len(), 6);

        // Output layout: AWREADY(1), WREADY(1), BRESP(2), BVALID(1),
        //                ARREADY(1), RDATA(32), RRESP(2), RVALID(1)
        // Offsets: 0, 1, 2, 4, 5, 6, 38, 40

        // Cycle 0: In IDLE, both AWREADY and WREADY should be true
        let c0 = samples[0].value();
        assert!(c0.bit(0), "AWREADY should be high in IDLE");
        assert!(c0.bit(1), "WREADY should be high in IDLE");

        // Cycle 1: BVALID should be high (WR_RESP state)
        let c1 = samples[1].value();
        assert!(c1.bit(4), "BVALID should be high in WR_RESP");

        // Cycle 5: RDATA should contain 0xCAFE, RVALID high
        let c5 = samples[5].value();
        let rdata = extract_u64(c5, 6, 32);
        let rvalid = c5.bit(40);
        assert!(rvalid, "RVALID should be high in RD_RESP");
        assert_eq!(rdata, 0xCAFE, "RDATA should read back written value");

        Ok(())
    }
}
