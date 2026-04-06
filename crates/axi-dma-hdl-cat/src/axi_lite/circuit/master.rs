//! AXI-Lite master as a [`Sync`] state machine.
//!
//! Performs single write and read transactions via the AXI-Lite
//! handshaking protocol.  The host asserts `wr_start` or `rd_start`
//! with address/data, then waits for `done`.
//!
//! # Wire layout
//!
//! **State** (3 wires):
//! `fsm_state(4), addr_reg(32), data_reg(32)`
//!
//! **Input** (13 wires):
//! Host: `wr_addr(32), wr_data(32), wr_start(1), rd_addr(32), rd_start(1)`
//! Bus:  `awready(1), wready(1), bresp(2), bvalid(1), arready(1), rdata(32), rresp(2), rvalid(1)`
//!
//! **Output** (12 wires):
//! Host: `rd_data(32), done(1), busy(1)`
//! Bus:  `awaddr(32), awvalid(1), wdata(32), wstrb(4), wvalid(1), bready(1), araddr(32), arvalid(1), rready(1)`

use hdl_cat_circuit::CircuitUnit;
use hdl_cat_error::Error;
use hdl_cat_ir::{HdlGraphBuilder, WireId, WireTy};
use hdl_cat_sync::{machine, Sync};

use super::combinators::{
    with_and_bit, with_const, with_mux, with_not_bit, with_or_bit,
    with_eq, zero_bitseq,
};

/// The AXI-Lite master as a synchronous state machine.
///
/// Uses [`CircuitUnit`] phantom parameters because the state
/// layout is assembled by hand at the IR level.
pub type AxiLiteMasterSync = Sync<CircuitUnit, CircuitUnit, CircuitUnit>;

/// Construct an AXI-Lite master [`Sync`] machine.
///
/// The master implements a 7-state FSM (IDLE, `WR_ADDR`, `WR_DATA`,
/// `WR_RESP`, `RD_ADDR`, `RD_DATA`, DONE) that sequences handshake
/// signals for single write and read transactions.
///
/// # Errors
///
/// Returns an error if IR construction fails.
#[allow(clippy::similar_names, clippy::too_many_lines)]
pub fn axi_lite_master_sync() -> Result<AxiLiteMasterSync, Error> {
    // ----------------------------------------------------------------
    // 1. State wires (3)
    // ----------------------------------------------------------------
    let (bld, fsm_state) = HdlGraphBuilder::new().with_wire(WireTy::Bits(4));
    let (bld, addr_reg)  = bld.with_wire(WireTy::Bits(32));
    let (bld, data_reg)  = bld.with_wire(WireTy::Bits(32));

    let state_wire_count = 3;

    // ----------------------------------------------------------------
    // 2. Data-input wires (13)
    // ----------------------------------------------------------------
    // Host control
    let (bld, in_wr_addr)  = bld.with_wire(WireTy::Bits(32));
    let (bld, in_wr_data)  = bld.with_wire(WireTy::Bits(32));
    let (bld, in_wr_start) = bld.with_wire(WireTy::Bit);
    let (bld, in_rd_addr)  = bld.with_wire(WireTy::Bits(32));
    let (bld, in_rd_start) = bld.with_wire(WireTy::Bit);
    // Bus response
    let (bld, in_awready)  = bld.with_wire(WireTy::Bit);
    let (bld, in_wready)   = bld.with_wire(WireTy::Bit);
    let (bld, in_bresp)    = bld.with_wire(WireTy::Bits(2));
    let (bld, in_bvalid)   = bld.with_wire(WireTy::Bit);
    let (bld, in_arready)  = bld.with_wire(WireTy::Bit);
    let (bld, in_rdata)    = bld.with_wire(WireTy::Bits(32));
    let (bld, in_rresp)    = bld.with_wire(WireTy::Bits(2));
    let (bld, in_rvalid)   = bld.with_wire(WireTy::Bit);

    // Suppress unused-variable warnings for response codes we don't act on
    let _ = (in_bresp, in_rresp);

    let input_wires: Vec<WireId> = [
        fsm_state, addr_reg, data_reg,
        in_wr_addr, in_wr_data, in_wr_start, in_rd_addr, in_rd_start,
        in_awready, in_wready, in_bresp, in_bvalid, in_arready, in_rdata, in_rresp, in_rvalid,
    ].into();

    // ----------------------------------------------------------------
    // 3. Constants
    // ----------------------------------------------------------------
    let (bld, c_st0) = with_const(bld, 0, 4)?; // IDLE
    let (bld, c_st1) = with_const(bld, 1, 4)?; // WR_ADDR
    let (bld, c_st2) = with_const(bld, 2, 4)?; // WR_DATA
    let (bld, c_st3) = with_const(bld, 3, 4)?; // WR_RESP
    let (bld, c_st4) = with_const(bld, 4, 4)?; // RD_ADDR
    let (bld, c_st5) = with_const(bld, 5, 4)?; // RD_DATA
    let (bld, c_st6) = with_const(bld, 6, 4)?; // DONE

    let (bld, c_zero32)    = with_const(bld, 0, 32)?;
    let (bld, c_zero4)     = with_const(bld, 0, 4)?;
    let (bld, c_full_strb) = with_const(bld, 0x0F, 4)?; // full 32-bit write strobe

    // ----------------------------------------------------------------
    // 4. State comparisons (7)
    // ----------------------------------------------------------------
    let (bld, is_idle)    = with_eq(bld, fsm_state, c_st0)?;
    let (bld, is_wr_addr) = with_eq(bld, fsm_state, c_st1)?;
    let (bld, is_wr_data) = with_eq(bld, fsm_state, c_st2)?;
    let (bld, is_wr_resp) = with_eq(bld, fsm_state, c_st3)?;
    let (bld, is_rd_addr) = with_eq(bld, fsm_state, c_st4)?;
    let (bld, is_rd_data) = with_eq(bld, fsm_state, c_st5)?;
    let (bld, is_done)    = with_eq(bld, fsm_state, c_st6)?;

    // ----------------------------------------------------------------
    // 5. Per-state next-state candidates
    // ----------------------------------------------------------------
    // IDLE: wr_start→WR_ADDR, else rd_start→RD_ADDR, else IDLE
    let (bld, idle_n0)   = with_mux(bld, in_rd_start, c_st0, c_st4, WireTy::Bits(4))?;
    let (bld, idle_next) = with_mux(bld, in_wr_start, idle_n0, c_st1, WireTy::Bits(4))?;

    // WR_ADDR: awready→WR_DATA, else hold
    let (bld, wr_addr_next) = with_mux(bld, in_awready, c_st1, c_st2, WireTy::Bits(4))?;

    // WR_DATA: wready→WR_RESP, else hold
    let (bld, wr_data_next) = with_mux(bld, in_wready, c_st2, c_st3, WireTy::Bits(4))?;

    // WR_RESP: bvalid→DONE, else hold
    let (bld, wr_resp_next) = with_mux(bld, in_bvalid, c_st3, c_st6, WireTy::Bits(4))?;

    // RD_ADDR: arready→RD_DATA, else hold
    let (bld, rd_addr_next) = with_mux(bld, in_arready, c_st4, c_st5, WireTy::Bits(4))?;

    // RD_DATA: rvalid→DONE, else hold
    let (bld, rd_data_next) = with_mux(bld, in_rvalid, c_st5, c_st6, WireTy::Bits(4))?;

    // DONE: unconditional→IDLE
    let done_next = c_st0;

    // ----------------------------------------------------------------
    // 6. Priority mux chain for next state
    // ----------------------------------------------------------------
    let (bld, ns) = with_mux(bld, is_done,    fsm_state, done_next,    WireTy::Bits(4))?;
    let (bld, ns) = with_mux(bld, is_rd_data, ns,        rd_data_next, WireTy::Bits(4))?;
    let (bld, ns) = with_mux(bld, is_rd_addr, ns,        rd_addr_next, WireTy::Bits(4))?;
    let (bld, ns) = with_mux(bld, is_wr_resp, ns,        wr_resp_next, WireTy::Bits(4))?;
    let (bld, ns) = with_mux(bld, is_wr_data, ns,        wr_data_next, WireTy::Bits(4))?;
    let (bld, ns) = with_mux(bld, is_wr_addr, ns,        wr_addr_next, WireTy::Bits(4))?;
    let (bld, next_fsm_state) = with_mux(bld, is_idle, ns, idle_next, WireTy::Bits(4))?;

    // ----------------------------------------------------------------
    // 7. Address register logic
    // ----------------------------------------------------------------
    // Latch when IDLE and either start signal is asserted.
    // wr_start takes priority (selects wr_addr over rd_addr).
    let (bld, any_start) = with_or_bit(bld, in_wr_start, in_rd_start)?;
    let (bld, latch_addr) = with_and_bit(bld, is_idle, any_start)?;
    let (bld, addr_candidate) = with_mux(bld, in_wr_start, in_rd_addr, in_wr_addr, WireTy::Bits(32))?;
    let (bld, next_addr_reg) = with_mux(bld, latch_addr, addr_reg, addr_candidate, WireTy::Bits(32))?;

    // ----------------------------------------------------------------
    // 8. Data register logic
    // ----------------------------------------------------------------
    // Latch wr_data when IDLE+wr_start, or rdata when RD_DATA+rvalid.
    let (bld, idle_wr_latch) = with_and_bit(bld, is_idle, in_wr_start)?;
    let (bld, rd_data_latch) = with_and_bit(bld, is_rd_data, in_rvalid)?;
    let (bld, next_data) = with_mux(bld, rd_data_latch, data_reg, in_rdata, WireTy::Bits(32))?;
    let (bld, next_data_reg) = with_mux(bld, idle_wr_latch, next_data, in_wr_data, WireTy::Bits(32))?;

    // ----------------------------------------------------------------
    // 9. Output signals
    // ----------------------------------------------------------------
    // Host outputs
    let out_rd_data = data_reg;
    let out_done    = is_done;
    let (bld, out_busy) = with_not_bit(bld, is_idle)?;

    // Bus drive outputs
    let (bld, out_awaddr)  = with_mux(bld, is_wr_addr, c_zero32, addr_reg, WireTy::Bits(32))?;
    let out_awvalid        = is_wr_addr;
    let (bld, out_wdata)   = with_mux(bld, is_wr_data, c_zero32, data_reg, WireTy::Bits(32))?;
    let (bld, out_wstrb)   = with_mux(bld, is_wr_data, c_zero4, c_full_strb, WireTy::Bits(4))?;
    let out_wvalid         = is_wr_data;
    let out_bready         = is_wr_resp;
    let (bld, out_araddr)  = with_mux(bld, is_rd_addr, c_zero32, addr_reg, WireTy::Bits(32))?;
    let out_arvalid        = is_rd_addr;
    let out_rready         = is_rd_data;

    // ----------------------------------------------------------------
    // 10. Assemble output wire list
    // ----------------------------------------------------------------
    let output_wires: Vec<WireId> = [
        // Next state (3 wires)
        next_fsm_state, next_addr_reg, next_data_reg,
        // Host outputs (3 wires)
        out_rd_data, out_done, out_busy,
        // Bus drive (9 wires)
        out_awaddr, out_awvalid, out_wdata, out_wstrb, out_wvalid,
        out_bready, out_araddr, out_arvalid, out_rready,
    ].into();

    // ----------------------------------------------------------------
    // 11. Initial state: all zeros (68 bits)
    // ----------------------------------------------------------------
    // fsm_state(4) + addr_reg(32) + data_reg(32) = 68 bits
    let initial_state = zero_bitseq(68);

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
    use hdl_cat_sim::Testbench;

    #[test]
    fn master_builds_successfully() -> Result<(), Error> {
        let master = axi_lite_master_sync()?;
        assert_eq!(master.state_wire_count(), 3);
        assert_eq!(master.input_wires().len(), 16);  // 3 state + 13 data
        assert_eq!(master.output_wires().len(), 15);  // 3 next-state + 12 data
        assert_eq!(master.initial_state().len(), 68);
        Ok(())
    }

    /// Build an input [`BitSeq`] for one master cycle.
    ///
    /// Fields concatenated LSB-first in wire declaration order:
    /// Host: `wr_addr`(32), `wr_data`(32), `wr_start`(1), `rd_addr`(32), `rd_start`(1)
    /// Bus:  awready(1), wready(1), bresp(2), bvalid(1), arready(1), rdata(32), rresp(2), rvalid(1)
    #[allow(clippy::similar_names, clippy::fn_params_excessive_bools, clippy::too_many_arguments)]
    fn master_input(
        wr_addr: u32, wr_data: u32, wr_start: bool,
        rd_addr: u32, rd_start: bool,
        awready: bool, wready: bool, bresp: u8, bvalid: bool,
        arready: bool, rdata: u32, rresp: u8, rvalid: bool,
    ) -> BitSeq {
        let b = u64_to_bitseq(u64::from(wr_addr), 32);
        let b = b.concat(u64_to_bitseq(u64::from(wr_data), 32));
        let b = b.concat(BitSeq::from_iter([wr_start]));
        let b = b.concat(u64_to_bitseq(u64::from(rd_addr), 32));
        let b = b.concat(BitSeq::from_iter([rd_start]));
        let b = b.concat(BitSeq::from_iter([awready]));
        let b = b.concat(BitSeq::from_iter([wready]));
        let b = b.concat(u64_to_bitseq(u64::from(bresp), 2));
        let b = b.concat(BitSeq::from_iter([bvalid]));
        let b = b.concat(BitSeq::from_iter([arready]));
        let b = b.concat(u64_to_bitseq(u64::from(rdata), 32));
        let b = b.concat(u64_to_bitseq(u64::from(rresp), 2));
        b.concat(BitSeq::from_iter([rvalid]))
    }

    /// Idle input: nothing asserted, no bus activity.
    fn idle_input() -> BitSeq {
        master_input(0, 0, false, 0, false, false, false, 0, false, false, 0, 0, false)
    }

    /// Extract a bit-range from a [`BitSeq`] as a `u64`.
    fn extract_u64(bs: &BitSeq, offset: usize, width: usize) -> u64 {
        (0..width).fold(0_u64, |acc, i| {
            if bs.bit(offset + i) { acc | (1_u64 << u64::try_from(i).unwrap_or(0)) } else { acc }
        })
    }

    // Output layout (after next-state wires):
    // rd_data(32):  offset 0
    // done(1):      offset 32
    // busy(1):      offset 33
    // awaddr(32):   offset 34
    // awvalid(1):   offset 66
    // wdata(32):    offset 67
    // wstrb(4):     offset 99
    // wvalid(1):    offset 103
    // bready(1):    offset 104
    // araddr(32):   offset 105
    // arvalid(1):   offset 137
    // rready(1):    offset 138
    const OUT_RD_DATA: usize  = 0;
    const OUT_DONE: usize     = 32;
    const OUT_BUSY: usize     = 33;
    const OUT_AWADDR: usize   = 34;
    const OUT_AWVALID: usize  = 66;
    const OUT_WDATA: usize    = 67;
    const OUT_WSTRB: usize    = 99;
    const OUT_WVALID: usize   = 103;
    const OUT_BREADY: usize   = 104;
    const OUT_ARADDR: usize   = 105;
    const OUT_ARVALID: usize  = 137;
    const OUT_RREADY: usize   = 138;

    #[test]
    fn write_transaction_sequence() -> Result<(), Error> {
        let master = axi_lite_master_sync()?;

        let inputs = vec![
            // Cycle 0: IDLE, start write to 0x10 with data 0xDEAD
            master_input(0x10, 0xDEAD, true, 0, false, false, false, 0, false, false, 0, 0, false),
            // Cycle 1: WR_ADDR state, slave asserts awready
            master_input(0, 0, false, 0, false, true, false, 0, false, false, 0, 0, false),
            // Cycle 2: WR_DATA state, slave asserts wready
            master_input(0, 0, false, 0, false, false, true, 0, false, false, 0, 0, false),
            // Cycle 3: WR_RESP state, slave asserts bvalid
            master_input(0, 0, false, 0, false, false, false, 0, true, false, 0, 0, false),
            // Cycle 4: DONE state
            idle_input(),
            // Cycle 5: back to IDLE
            idle_input(),
        ];

        let samples = Testbench::new(master).run(inputs).run()?;
        assert_eq!(samples.len(), 6);

        // Cycle 0: should be in IDLE initially, not busy
        let c0 = samples[0].value();
        assert!(!c0.bit(OUT_BUSY), "should not be busy in IDLE");

        // Cycle 1: WR_ADDR — awvalid should be high, awaddr = 0x10
        let c1 = samples[1].value();
        assert!(c1.bit(OUT_BUSY), "should be busy");
        assert!(c1.bit(OUT_AWVALID), "awvalid should be high in WR_ADDR");
        assert_eq!(extract_u64(c1, OUT_AWADDR, 32), 0x10);

        // Cycle 2: WR_DATA — wvalid high, wdata = 0xDEAD, wstrb = 0x0F
        let c2 = samples[2].value();
        assert!(c2.bit(OUT_WVALID), "wvalid should be high in WR_DATA");
        assert_eq!(extract_u64(c2, OUT_WDATA, 32), 0xDEAD);
        assert_eq!(extract_u64(c2, OUT_WSTRB, 4), 0x0F);

        // Cycle 3: WR_RESP — bready high
        let c3 = samples[3].value();
        assert!(c3.bit(OUT_BREADY), "bready should be high in WR_RESP");

        // Cycle 4: DONE — done pulse
        let c4 = samples[4].value();
        assert!(c4.bit(OUT_DONE), "done should be high in DONE");

        // Cycle 5: back to IDLE — not busy, not done
        let c5 = samples[5].value();
        assert!(!c5.bit(OUT_BUSY), "should not be busy in IDLE");
        assert!(!c5.bit(OUT_DONE), "done should be low in IDLE");

        Ok(())
    }

    #[test]
    fn read_transaction_sequence() -> Result<(), Error> {
        let master = axi_lite_master_sync()?;

        let inputs = vec![
            // Cycle 0: IDLE, start read from 0x08
            master_input(0, 0, false, 0x08, true, false, false, 0, false, false, 0, 0, false),
            // Cycle 1: RD_ADDR state, slave asserts arready
            master_input(0, 0, false, 0, false, false, false, 0, false, true, 0, 0, false),
            // Cycle 2: RD_DATA state, slave asserts rvalid with data 0xBEEF
            master_input(0, 0, false, 0, false, false, false, 0, false, false, 0xBEEF, 0, true),
            // Cycle 3: DONE state
            idle_input(),
            // Cycle 4: back to IDLE
            idle_input(),
        ];

        let samples = Testbench::new(master).run(inputs).run()?;
        assert_eq!(samples.len(), 5);

        // Cycle 1: RD_ADDR — arvalid high, araddr = 0x08
        let c1 = samples[1].value();
        assert!(c1.bit(OUT_ARVALID), "arvalid should be high in RD_ADDR");
        assert_eq!(extract_u64(c1, OUT_ARADDR, 32), 0x08);

        // Cycle 2: RD_DATA — rready high
        let c2 = samples[2].value();
        assert!(c2.bit(OUT_RREADY), "rready should be high in RD_DATA");

        // Cycle 3: DONE — done pulse, rd_data = 0xBEEF
        let c3 = samples[3].value();
        assert!(c3.bit(OUT_DONE), "done should be high in DONE");
        assert_eq!(extract_u64(c3, OUT_RD_DATA, 32), 0xBEEF);

        Ok(())
    }
}
