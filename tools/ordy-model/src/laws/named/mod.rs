// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of what a selector names, each a property of any implementation: `algebra.rs` the algebra of selectors (sections 2 and 3 of the selector page); `sets.rs` four of sets that hold packages or units and of sets to avoid (1.5, 2.1 to 2.6, 3.17 to 3.25 and section 7 of that page); and `spelled.rs` that the written form reads back (8.25, 8.27 and 8.28 of that page).

mod algebra;
mod sets;
mod spelled;

pub use algebra::selectors_are_an_algebra;
pub use sets::{
    a_route_passes_nothing_of_the_set_that_it_avoids, a_set_depends_on_no_order,
    sets_that_hold_packages_are_an_algebra, units_and_files_go_there_and_back,
};
pub use spelled::the_written_form_reads_back;
