// SPDX-License-Identifier: MIT OR Apache-2.0
//! The goldens: the facts of three sources, each written out whole against
//! the file kept beside its source.
//!
//! `goldens/<name>.py` is a source, and `goldens/<name>.facts` its facts as
//! Rust writes them for debugging, one field to a line. A golden is written
//! again only on purpose, by running this test with `GOLDENS=overwrite`,
//! which writes them and fails, so that no run that wrote a golden passes;
//! each is then read against its source. It is never edited by hand.

use std::path::PathBuf;

use facts::ParseStatus;

use crate::given::extracted;

/// Each source by its name, with how many imports and definitions a reading
/// of it by hand counts.
const SOURCES: [(&str, &str, usize, usize); 3] = [
    ("plugin", include_str!("goldens/plugin.py"), 14, 9),
    ("settings", include_str!("goldens/settings.py"), 13, 9),
    ("package", include_str!("goldens/package.py"), 14, 9),
];

/// Returns the golden of the source named `name`.
fn golden(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/it/goldens");
    folder.join(format!("{name}.facts"))
}

/// The facts of each real-looking source are its golden, to the byte.
///
/// Scenario: the members are three sources, a loader of plugins, the settings of an application and the top of a package, each read into its facts, and the facts written as Rust writes a value for debugging, one field to a line.
///
/// Expected behavior:
/// - each source is valid and hits no cap;
/// - each holds the imports and the definitions that a reading by hand counts: 14 and 9, 13 and 9, and 14 and 9;
/// - no golden was written by this run: a run that writes them fails, so that no setting lets the test pass;
/// - the facts of each source are the golden beside it, to the byte.
#[test]
fn the_facts_of_each_real_looking_source_are_its_golden() {
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let mut differ = Vec::new();

    for (name, source, imports, definitions) in SOURCES {
        let facts = extracted(source.as_bytes());
        assert_eq!(
            (&facts.header.parse, facts.header.caps.len()),
            (&ParseStatus::Valid, 0),
            "{name}"
        );
        assert_eq!(
            (facts.imports.len(), facts.definitions.len()),
            (imports, definitions),
            "{name}"
        );
        let text = format!("{facts:#?}\n");
        let path = golden(name);
        if overwrite {
            std::fs::write(&path, text).unwrap();
        } else if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            differ.push(path.display().to_string());
        }
    }

    assert!(
        !overwrite,
        "The goldens were written again. Read each against its source, and run the test without `GOLDENS`."
    );
    assert!(
        differ.is_empty(),
        "These goldens differ from the facts that the extractor reads: {differ:#?}. Read the change against the source, then run with `GOLDENS=overwrite` to write them again."
    );
}
