// SPDX-License-Identifier: MIT OR Apache-2.0
//! The result of `why`: the two sets asked, the point, the set avoided, and the witness where there is one (section 2 of `docs/spec/questions.md`).

use serde_json::{Map, Value};

use crate::{Edge, Hop, HopWord, Revision, Unresolved};

/// The version of the format of `why`'s result, which every such result carries as `format_version`.
///
/// It is also the number in the name of its committed schema.
pub const CHAIN_VERSION: u32 = 1;

/// What `why` returns: what wrote it, which state of the files it read, the canonical forms of the two sets and of the set avoided, the point, and the witness where there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    /// What wrote the result: the program's name and its version, one space apart.
    pub producer: String,
    /// Which state of the files was read.
    pub revision: Revision,
    /// The canonical form of the first set.
    pub from: String,
    /// The canonical form of the second set, narrowed as it was asked.
    pub to: String,
    /// The point that the edges were followed up to.
    pub when: String,
    /// The canonical form of the set avoided, where one was given.
    pub avoiding: Option<String>,
    /// The witness, where there is one.
    pub witness: Option<Witness>,
    /// The unresolved calls that could add a route, where the calls of the graph asked are known.
    pub unresolved: Option<Unresolved>,
}

/// A witness: whether it is certain, its weakest hop word, its first and last nodes, and its hops.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    /// `Certain` where each hop shows a certain edge, and `Possible` otherwise.
    pub certainty: Edge,
    /// The weakest hop word of its hops; none for a witness of no hop.
    pub weakest: Option<HopWord>,
    /// The path of its first file, or `ext:` and a package's name.
    pub start: String,
    /// The path of its last file, or `ext:` and a package's name.
    pub end: String,
    /// Its hops, in the route's order.
    pub hops: Vec<Hop>,
}

impl Chain {
    /// Returns the result as a JSON value: the fields that the page lists, a field absent where it says so.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_formats::{Chain, Edge, Hop, HopWord, Revision, Unresolved, Witness};
    ///
    /// let chain = Chain {
    ///     producer: "ordy 0.1.0".to_owned(),
    ///     revision: Revision::Working,
    ///     from: "//a.py".to_owned(),
    ///     to: "ext:httpx".to_owned(),
    ///     when: "mentioned".to_owned(),
    ///     avoiding: None,
    ///     witness: Some(Witness {
    ///         certainty: Edge::Certain,
    ///         weakest: Some(HopWord::AtImport),
    ///         start: "a.py".to_owned(),
    ///         end: "ext:httpx".to_owned(),
    ///         hops: vec![Hop {
    ///             file: "a.py".to_owned(),
    ///             line: Some(1),
    ///             imports: "ext:httpx".to_owned(),
    ///             edge: Edge::Certain,
    ///             when: HopWord::AtImport,
    ///             mechanism: "import statement".to_owned(),
    ///         }],
    ///     }),
    ///     unresolved: Some(Unresolved { calls: 0, files: 0 }),
    /// };
    ///
    /// assert_eq!(
    ///     chain.value().to_string(),
    ///     r#"{"format_version":1,"producer":"ordy 0.1.0","revision":{"working":{}},"from":"//a.py","to":"ext:httpx","when":"mentioned","witness":{"certainty":"certain","weakest":"at import","start":"a.py","end":"ext:httpx","hops":[{"file":"a.py","line":1,"imports":"ext:httpx","edge":"certain","when":"at import","mechanism":"import statement"}]},"unresolved":{"calls":0,"files":0}}"#
    /// );
    /// ```
    #[must_use]
    pub fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), Value::from(CHAIN_VERSION));
        fields.insert("producer".to_owned(), Value::from(self.producer.as_str()));
        fields.insert("revision".to_owned(), self.revision.value());
        fields.insert("from".to_owned(), Value::from(self.from.as_str()));
        fields.insert("to".to_owned(), Value::from(self.to.as_str()));
        fields.insert("when".to_owned(), Value::from(self.when.as_str()));
        if let Some(avoiding) = &self.avoiding {
            fields.insert("avoiding".to_owned(), Value::from(avoiding.as_str()));
        }
        if let Some(witness) = &self.witness {
            fields.insert("witness".to_owned(), witness.value());
        }
        if let Some(unresolved) = self.unresolved {
            fields.insert("unresolved".to_owned(), unresolved.value());
        }
        Value::Object(fields)
    }
}

impl Witness {
    /// Returns the witness as a JSON value.
    fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("certainty".to_owned(), Value::from(self.certainty.name()));
        if let Some(weakest) = self.weakest {
            fields.insert("weakest".to_owned(), Value::from(weakest.name()));
        }
        fields.insert("start".to_owned(), Value::from(self.start.as_str()));
        fields.insert("end".to_owned(), Value::from(self.end.as_str()));
        fields.insert(
            "hops".to_owned(),
            Value::Array(self.hops.iter().map(Hop::value).collect()),
        );
        Value::Object(fields)
    }
}
