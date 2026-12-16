//! The crate's integration tests, one module per file: every test binary links
//! the whole dependency graph, so the crate has one.

#[path = "../../../wirelace-parse/tests/it/generate.rs"]
mod generate;

mod fuzz;
mod gates;
mod layout;
mod operators;
mod options;
mod snapshots;
