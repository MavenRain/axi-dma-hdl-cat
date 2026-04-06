//! Convenience re-exports for common axi-dma-hdl-cat types and functions.

// Domain primitives
pub use crate::primitives::{
    address::AxiAddress,
    protection::AxiProt,
    response::AxiResponse,
    strobe::WriteStrobe,
};

// Channel payload types
pub use crate::axi_lite::channel::{
    WriteAddressPayload, WriteDataPayload, WriteResponsePayload,
    ReadAddressPayload, ReadDataPayload,
};

// Transaction types
pub use crate::axi_lite::transaction::{
    AxiLiteReadRequest, AxiLiteReadResult,
    AxiLiteWriteRequest, AxiLiteWriteResult,
};

// Golden model
pub use crate::axi_lite::sim::golden::RegisterFile;

// Simulation runner
pub use crate::axi_lite::sim::runner::{AxiLiteOp, AxiLiteOpResult, simulate_axi_lite};

// AXI-Lite FSM graphs and interpretations
pub use crate::axi_lite::{
    graph::{
        read_graph::{AxiLiteReadGraph, read_transfer_path},
        write_graph::{AxiLiteWriteGraph, write_transfer_path},
    },
    interpret::{
        descriptor::AxiLiteAction,
        read_morphism::{AxiLiteReadMorphism, ReadChannelState},
        write_morphism::{AxiLiteWriteMorphism, WriteChannelState},
    },
};

// Circuit types
pub use crate::axi_lite::circuit::{
    bus::{AxiLiteMasterBusObj, AxiLiteSlaveBusObj, master_bus_width, slave_bus_width},
    master::{AxiLiteMasterSync, axi_lite_master_sync},
    slave::{AxiLiteSlave, AxiLiteSlaveSync, axi_lite_slave_sync},
};

// DMA register types
pub use crate::dma::register::{
    DmaControl, DmaStatus, TransferLength, DmaRegisterSet,
    REG_CONTROL, REG_STATUS, REG_SOURCE, REG_DEST, REG_LENGTH,
};

// DMA transaction types
pub use crate::dma::transaction::DmaTransferDescriptor;

// DMA FSM graph and interpretations
pub use crate::dma::graph::controller_graph::{
    DmaControllerGraph, single_transfer_path, read_error_path,
};
pub use crate::dma::interpret::{
    descriptor::DmaAction,
    controller_morphism::{DmaControllerMorphism, DmaControllerState},
};

// DMA circuit types
pub use crate::dma::circuit::register_file::dma_register_file_sync;

// DMA simulation
pub use crate::dma::sim::golden::{
    MemoryModel, DmaSimResult, dma_transfer_golden, dma_transfer_chain,
};
pub use crate::dma::sim::runner::{DmaSimConfig, DmaSimFullResult, simulate_dma};

// Composition functions
pub use crate::composition::axi_channel_tensor::{
    axi_braid, axi_write_tensor, axi_write_then_read,
};
pub use crate::composition::dma_pipeline::{DmaPipelineResult, dma_pipeline};

// Re-export hdl-cat core types for convenience
pub use hdl_cat_error::Error;
pub use hdl_cat::prelude::*;
