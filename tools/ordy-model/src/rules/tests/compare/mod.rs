// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two graphs compared, each test against a statement of section 7 of `docs/spec/rules.md`: `states.rs` a head's breaches new or owed; `paid.rs` what a head pays, the cause of a new breach and the packages paired; `imports.rs` a forbid's owed breach made new by its rule by imports; `joined.rs` what a new breach whose cause is empty joined; `moved.rs` two graphs compared across the moves of a change; `straight.rs` a forbid's owed breach made new by a straight hop.

mod imports;
mod joined;
mod moved;
mod paid;
mod states;
mod straight;
