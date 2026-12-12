// SPDX-License-Identifier: MIT OR Apache-2.0
//! An overlay held, on drawn graphs and overlays, to what a freeze writes of the graph that it assumes, byte for byte, and to the reference model's graph less the edges cut and with the imports and files added; `laws.rs` holds them, `assumed.rs` draws them, `rebuilt.rs` gives the graph assumed to a builder, and `aligned.rs` holds two graphs aligned and their difference.

mod aligned;
mod assumed;
mod laws;
mod rebuilt;
