// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording as a reader holds it: what was recorded, who acted, and what each path was used for by whom.

/// The version of the format of a recording, which its first line carries as `format_version`.
///
/// It is also the number in the name of the format's committed schema.
/// Adding a field never raises it; a change that an older reader would
/// misread does.
pub const RECORDING_VERSION: u32 = 1;

/// The version that the reader reads beside [`RECORDING_VERSION`]: version 0, whose fields are version 1's.
///
/// It is deprecated, and read until [`DEPRECATED_RECORDING_REMOVED_IN`]
/// removes it (6.4 of `docs/spec/impact.md`), so that a recording that a
/// maker wrote before the version moved still reads.
pub const DEPRECATED_RECORDING_VERSION: u32 = 0;

/// The release that removes [`DEPRECATED_RECORDING_VERSION`], which a note on standard error names at each use of it.
pub const DEPRECATED_RECORDING_REMOVED_IN: &str = "0.2.0";

/// What one run of a suite was seen to use, at one commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    /// The version that its first line states: [`RECORDING_VERSION`], or
    /// [`DEPRECATED_RECORDING_VERSION`], whose fields are the same.
    pub version: u32,
    /// What wrote the recording: a program's name and its version.
    pub producer: String,
    /// The recording, by the name that its maker gives it.
    pub name: String,
    /// The commit of the history at which the suite ran.
    pub commit: String,
    /// How much of the suite ran.
    pub ran: Ran,
    /// Each actor, in the order of the first line, so that its place there names it.
    pub actors: Vec<Actor>,
    /// Each path that some actor used, once each and in the order of the paths.
    pub paths: Vec<Used>,
}

/// How much of its suite a recorded run ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ran {
    /// The whole suite: `whole` is `true`.
    Whole,
    /// A part of it: `whole` is `false`.
    Part,
}

/// Who made a use that a recording holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actor {
    /// A test, by its path.
    Test(String),
    /// A folder whose tests pytest was collecting, by its path, or `.` for the top.
    Folder(String),
    /// The run as a whole, for what no test did.
    Run,
    /// A file of the codebase, which made the use for whoever loaded it first, by its path.
    File(String),
}

/// What a recording says of one path: for each use, the actors that made it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Used {
    /// The path, as its maker wrote it, `.` for the top folder, or `**` for the whole tree.
    pub path: String,
    /// The actors that made each use, by their places among the actors, each list once each and in their order; a use that no actor made has none.
    pub by: [Vec<u32>; 4],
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
    /// Every use, in the order of [`Used::by`].
    pub const ALL: [Self; 4] = [Self::Opened, Self::Loaded, Self::Listed, Self::Checked];

    /// Returns the use's key on a line of a recording.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Opened => "opened",
            Self::Loaded => "loaded",
            Self::Listed => "listed",
            Self::Checked => "checked",
        }
    }
}

impl Used {
    /// Returns the places of the actors that made `used` of the path.
    #[must_use]
    pub fn of(&self, used: Use) -> &[u32] {
        let [opened, loaded, listed, checked] = &self.by;
        match used {
            Use::Opened => opened,
            Use::Loaded => loaded,
            Use::Listed => listed,
            Use::Checked => checked,
        }
    }
}
