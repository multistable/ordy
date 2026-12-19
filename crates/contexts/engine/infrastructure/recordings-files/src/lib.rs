// SPDX-License-Identifier: MIT OR Apache-2.0
//! Recordings of what tests read, read from files in their published form.
//!
//! [`RecordingFiles`] implements the trait `Recordings` of `ports`: it
//! stamps a file as the system says, reads it whole, and reads its bytes
//! as `recording.v1`, or `recording.v0`, deprecated, section 6 of
//! `docs/spec/impact.md`, with the published reader of `formats`, into
//! the impact's own recording.
//!
//! # Examples
//!
//! ```
//! use std::path::Path;
//!
//! use ordy_recordings_files::RecordingFiles;
//! use ports::{Recordings, RecordingsError};
//!
//! let file = Path::new("no/such/recording.jsonl");
//! assert_eq!(RecordingFiles.stamp(file), None);
//! assert_eq!(RecordingFiles.read(file), Err(RecordingsError::Absent { file: file.to_path_buf() }));
//! ```

mod files;

pub use files::{READER, RecordingFiles};
