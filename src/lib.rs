//! Chain resolution primitives for the `schain` command line tool.
//!
//! The crate is split into a resolver that walks the filesystem and a renderer
//! that turns chains and failures into text or JSON. Neither module depends on
//! the argument parser, so both can be exercised directly from tests.

pub mod report;
pub mod resolve;

pub use resolve::{resolve_chain, Chain, Hop, ResolveError, DEFAULT_MAX_DEPTH};
