// SPDX-License-Identifier: MIT OR Apache-2.0
//! The part `widened` of `impact`'s result: how many tests the change owes only for files that may load any file, and what is left of them once the first of those files are settled (3.8 of `docs/spec/impact.md`).

use serde_json::{Map, Value, json};

use crate::Shown;
use crate::record::shown_value;

/// How many tests a change owes only for files that may load any file, and those files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Widened {
    /// How many tests are owed so.
    pub tests: u64,
    /// The same, in a sentence for a person, with how many files are to be settled before it falls.
    pub says: String,
    /// How to settle the files, in a sentence.
    pub fix: String,
    /// The files, the one that the most of those tests reach first, then by path.
    pub files: Shown<WideningFile>,
}

/// A file that may load any file and that a test owed for such files alone reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WideningFile {
    /// The path of the file.
    pub path: String,
    /// Its calls that load a module whose name is not worked out, in the order of their lines; none where the file is not read whole, since a declaration on a call then frees no test.
    pub calls: Option<Shown<OpenCall>>,
    /// How many of the tests reach it.
    pub tests: u64,
    /// How many of the tests are left once it and each file before it are settled.
    pub left: u64,
}

/// A call that loads a module whose name is not worked out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenCall {
    /// The line that the call starts on: 1 or more.
    pub line: u64,
    /// What is called, as written.
    pub called: String,
}

impl WideningFile {
    /// Returns the file as a JSON value.
    fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("path".to_owned(), json!(self.path));
        if let Some(calls) = &self.calls {
            let calls = shown_value(
                calls,
                "calls",
                |call| json!({ "line": call.line, "called": call.called }),
            );
            fields.insert("calls".to_owned(), calls);
        }
        fields.insert("tests".to_owned(), json!(self.tests));
        fields.insert("left".to_owned(), json!(self.left));
        Value::Object(fields)
    }
}

impl Widened {
    /// Returns the part as a JSON value: how many tests, the two sentences, and the files as a bounded part holds them.
    pub(super) fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("tests".to_owned(), json!(self.tests));
        fields.insert("says".to_owned(), json!(self.says));
        fields.insert("fix".to_owned(), json!(self.fix));
        if let Value::Object(files) = shown_value(&self.files, "files", WideningFile::value) {
            fields.extend(files);
        }
        Value::Object(fields)
    }
}
