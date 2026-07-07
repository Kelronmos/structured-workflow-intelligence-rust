//! SWI Rust Governance Engine
//!
//! This crate provides a Rust implementation of the Structured Workflow Intelligence
//! governance engine, including knowledge objects, drift monitoring, and deterministic
//! policy simulation.
//!
//! # Features
//!
//! - Knowledge object representation and manipulation
//! - Drift monitoring for policy consistency
//! - Deterministic policy simulation
//! - Type-safe governance primitives

#![warn(missing_docs)]

/// Knowledge object definitions and operations
pub mod knowledge;

/// Drift monitoring and detection
pub mod monitoring;

/// Policy simulation engine
pub mod policy;

pub use knowledge::KnowledgeObject;
pub use monitoring::DriftMonitor;
pub use policy::PolicySimulator;

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
