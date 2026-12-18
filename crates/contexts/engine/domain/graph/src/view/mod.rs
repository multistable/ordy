// SPDX-License-Identifier: MIT OR Apache-2.0
//! The view: a graph as it is followed, and what is asked of it. `point.rs`
//! holds the three points; `followed.rs` what a caller follows; `edges.rs`
//! the view and the edges that it follows; `components.rs` its components;
//! `condensed.rs` its components numbered sinks first; `closure.rs` which
//! of some sets given each of its files reaches; `joined.rs` a view whose
//! given sets of files are each joined, as an acyclic rule takes a member; `cut.rs` the edges that a
//! view does not follow.

mod closure;
mod components;
mod condensed;
mod cut;
mod edges;
mod followed;
mod joined;
mod point;

#[cfg(test)]
mod tests;

pub use closure::Closure;
pub use components::Components;
pub use condensed::Condensed;
pub use cut::Cut;
pub use edges::View;
pub use followed::Followed;
pub use joined::Joined;
pub use point::Point;
