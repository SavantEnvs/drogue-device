//! Compiles drogue-device's RAK811 AT-response parser straight from upstream's own source files
//! (`device/src/drivers/lora/rak811/{buffer,parser,protocol}.rs`),
//! without pulling in the embassy git dependencies the full `drogue-device` crate needs.
//! Upstream's `lora+rak811` feature (and the nom/moveslice deps) no longer exist in its Cargo.toml.
#![allow(dead_code)]

pub mod rak811;
pub mod traits;
