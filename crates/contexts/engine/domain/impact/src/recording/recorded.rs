// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a recording speaks in: how much of the suite ran, who acted, the four uses, what was recorded, and what is said of one path.

/// How much of its suite a recorded run ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ran {
    /// The whole suite.
    Whole,
    /// A part of it.
    Part,
}

/// Who made a use that a recording holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actor {
    /// A test, by its path.
    Test(String),
    /// A folder whose tests were being collected, by its path, or `.` for the top.
    Folder(String),
    /// The run as a whole, for what no test did.
    Run,
    /// A file of the codebase, which made the use for whoever loaded it first, by its path.
    File(String),
}

/// One of the four uses that a recording says an actor made of a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Use {
    /// It opened the path.
    Opened,
    /// It loaded the path as a module.
    Loaded,
    /// It listed the folder at the path.
    Listed,
    /// It checked whether the path exists.
    Checked,
}

impl Use {
    /// Every use, in the order in which a recording holds them.
    pub const ALL: [Self; 4] = [Self::Opened, Self::Loaded, Self::Listed, Self::Checked];

    /// Returns where the use stands in [`Use::ALL`].
    pub(super) const fn at(self) -> usize {
        match self {
            Self::Opened => 0,
            Self::Loaded => 1,
            Self::Listed => 2,
            Self::Checked => 3,
        }
    }
}

/// What a recording says was recorded: its name, its revision, how much of the suite ran, and who acted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    /// The recording, by the name that its maker gives it.
    pub name: String,
    /// The revision at which the suite ran, by the history's id.
    pub revision: String,
    /// How much of the suite ran.
    pub ran: Ran,
    /// Each actor, so that its place in this list names it.
    pub actors: Vec<Actor>,
}

/// What a recording says of one path: for each use, the places of the actors that made it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Used<'r> {
    /// The path, `.` for the top folder, or `**` for the whole tree.
    pub path: &'r str,
    /// The places of the actors that made each use, in the order of [`Use::ALL`], each in their order and once each.
    pub(super) by: [&'r [u32]; 4],
}

impl<'r> Used<'r> {
    /// Returns the places of the actors that made `used` of the path, in their order.
    #[must_use]
    pub const fn of(&self, used: Use) -> &'r [u32] {
        let [opened, loaded, listed, checked] = self.by;
        match used {
            Use::Opened => opened,
            Use::Loaded => loaded,
            Use::Listed => listed,
            Use::Checked => checked,
        }
    }
}
