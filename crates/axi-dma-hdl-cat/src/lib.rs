//! # axi-dma-hdl-cat
//!
//! AXI4-Lite bus bridge and DMA engine in `hdl-cat`, with protocol
//! FSMs modeled as free category graphs via `comp-cat-rs`.
//!
//! ## Architecture
//!
//! ```text
//! primitives/    AxiAddress, AxiResponse, WriteStrobe, AxiProt
//! axi_lite/      Channel bundles, transactions, FSM graphs, Circuit modules
//! dma/           Register map, controller FSM, DMA engine
//! composition/   Monoidal tensor for AXI channel independence
//! ```
//!
//! **Layer 1 (Pure):** Domain types, FSM graphs, interpretations,
//! golden models.  Zero `mut`, combinators only.
//!
//! **Layer 2 (HDL):** `hdl-cat` `Circuit` impls with categorical composition.

pub mod axi_lite;
pub mod composition;
pub mod dma;
pub mod primitives;
pub mod prelude;