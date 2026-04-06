//! DMA engine domain.
//!
//! Provides register map newtypes, transfer descriptors, controller
//! FSM graph, categorical interpretation, circuit types, and
//! behavioral simulation.

pub mod graph;
pub mod circuit;
pub mod interpret;
pub mod register;
pub mod sim;
pub mod transaction;
