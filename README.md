# axi-dma-hdl-cat

AXI4-Lite bus bridge and DMA engine implemented in [hdl-cat](https://github.com/MavenRain/hdl-cat) with categorical composition via [comp-cat-rs](https://github.com/MavenRain/comp-cat-rs).

## Overview

This project provides a hardware description of:

- **AXI4-Lite bus bridge**: Full protocol implementation with independent channel handling
- **DMA engine**: Register-mapped DMA controller for memory transfers  
- **Categorical composition**: FSMs modeled as free category graphs with monoidal tensor products for channel independence

## Architecture

```
primitives/    Domain newtypes (AxiAddress, AxiResponse, WriteStrobe, AxiProt)
axi_lite/      AXI4-Lite protocol (channels, transactions, FSM graphs, circuits)
dma/           DMA controller (register map, FSM, engine)
composition/   Monoidal tensor for AXI channel independence
```

**Layer 1 (Pure):** Domain types, FSM graphs, interpretations, golden models. Zero `mut`, combinators only.

**Layer 2 (Circuits):** `hdl-cat` Circuit implementations with categorical composition.

## Usage

### AXI-Lite Transactions

```rust
use axi_dma_hdl_cat::prelude::*;

// Create AXI-Lite transactions
let write = AxiLiteWriteRequest::write32(AxiAddress::new(0x1000), 0xDEAD);
let read = AxiLiteReadRequest::read(AxiAddress::new(0x1000));

// Execute via golden model
let rf = RegisterFile::new();
let (rf, wr_result, rd_result) = axi_write_then_read(rf, &write, &read)?;

assert!(wr_result.resp().is_okay());
assert_eq!(rd_result.data(), 0xDEAD);
```

### FSM Graph Composition

```rust
use axi_dma_hdl_cat::prelude::*;
use comp_cat_rs::collapse::free_category::interpret;

// Build AXI-Lite read FSM path
let read_path = read_transfer_path()?;
assert_eq!(read_path.len(), 4);

// Interpret FSM edges as actions
let morphism = AxiLiteReadMorphism;
let composed_action = interpret::<AxiLiteReadGraph, _>(
    &morphism,
    &read_path,
    |_| AxiLiteAction::identity(),
    AxiLiteAction::compose,
);
assert_eq!(composed_action.action_count(), 4);
```

### Categorical Channel Independence

```rust
use axi_dma_hdl_cat::prelude::*;

// Tensor product: two independent writes
let rf = RegisterFile::new();
let write_a = AxiLiteWriteRequest::write32(AxiAddress::new(0x00), 0xAA);
let write_b = AxiLiteWriteRequest::write32(AxiAddress::new(0x04), 0xBB);

let (rf, res_a, res_b) = axi_write_tensor(rf, &write_a, &write_b)?;
assert!(res_a.resp().is_okay());
assert!(res_b.resp().is_okay());

// Braiding: symmetric monoidal reordering
let pair = (write_a, write_b);
let swapped = axi_braid(pair);
assert_eq!(axi_braid(swapped), (write_a, write_b));
```

## Design Philosophy

- **Functional**: Zero `mut` in pure layer, combinators over pattern matching
- **Type-driven**: Illegal states are unrepresentable via newtypes and sum types
- **Categorical**: FSM composition via free categories, channel independence via monoidal tensors

## Building

```bash
cargo build
cargo test
cargo test --doc
```

## Documentation

Generated documentation is available at [GitHub Pages](https://mavenrain.github.io/axi-dma-hdl-cat/).

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.