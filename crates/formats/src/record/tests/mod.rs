// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the record, a file for each behaviour: the record as read, what it says of exceptions and accepts, its rule changes, a check's record written and read back, what a record says of declared rules, its committed schema, and a key given twice, with the page's example record that they read and what the reader expects of each field.

mod accepted;
mod bounded;
mod changes;
mod check;
mod declared;
mod example;
mod expected;
mod held;
mod read;
mod schema;
mod twice;
mod unaccepted;
