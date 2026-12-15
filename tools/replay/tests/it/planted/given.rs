// SPDX-License-Identifier: MIT OR Apache-2.0
//! The planted case, which holds on the model, and three implementations of the pages that are wrong for it.

use crate::pages::{Pages, numbers};
use model::{
    Breach, Declared, Files, Graph, Holds, Implementation, Judgment, Model, OnUnits, Rule,
    Selector, State, Unbound,
};

/// A case that holds on the model: `a.py` reaches `c.py` through `b.py`, so
/// that its forbid is broken by one breach, and the reach of `a.py` names the
/// three files. Its first layer's text starts on line 4, its judgment on
/// line 15, its breach on line 19, its expected set on line 25, and its
/// second layer's one command line on line 33; the sketch of its prose
/// stands after its second layer, on line 39.
pub(crate) const PLANTED: &str = r#"# A planted case

```toml layer-1
[graphs.tree]
files = ["a.py", "b.py", "c.py"]
certain = [["a.py", "b.py"], ["b.py", "c.py"]]

[[rules]]
id = "a-reaches-no-c"
form = "forbid"
subject = ["a.py"]
to = ["c.py"]

[[judged]]
rule = "a-reaches-no-c"
on = "tree"
verdict = "broken"
breaches = [
  { member = "a.py", reached = "c.py", chain = ["a.py", "b.py", "c.py"], certainty = "certain" },
]

[[selected]]
on = "tree"
selector = { reach = ["a.py"] }
files = ["a.py", "b.py", "c.py"]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "a.py" = "import b\n" }

[[commands]]
line = 'ordy why a.py --to c.py'
words = ["why", "a.py", "--to", "c.py"]
exit = 0
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the planted answer waits for.
"#;

/// A planted page, `graph.md`, of one section, 2, and its statements 2.1 and 2.6: a list nested in its first statement numbers no statement, and a heading of the third level opens no section.
pub(crate) const PAGE: &str = "# The graph\n\n## 2. Edges\n\n1. An edge.\n   1. A nested item.\n   2. Another.\n\n### 3. A heading of the third level\n\n6. An edge's two more facts.\n";

/// The pages that the planted case's second layer may wait for: the planted page alone.
pub(crate) fn pages() -> Pages {
    Pages::from([("graph.md".to_owned(), numbers(PAGE))])
}

/// The planted case with `from` replaced by `to`, once.
pub(crate) fn planted(from: &str, to: &str) -> String {
    assert!(PLANTED.contains(from), "the planted case holds {from:?}");
    PLANTED.replacen(from, to, 1)
}

/// An implementation that crashes as it judges a rule and as it names a set.
pub(crate) struct Crashing;

/// An implementation that gives the model's answers, less the last breach
/// of each judgment and the last file of each set.
pub(crate) struct Fewer;

/// An implementation whose judgments list no breach, and whose comparisons
/// give the model's.
pub(crate) struct Unlisting;

/// An implementation that answers each rule's sign and the unit graph's
/// answer otherwise than the model: on both and kept.
pub(crate) struct Unsigned;

impl Implementation for Crashing {
    #[expect(clippy::panic, reason = "the crash is what this implementation plants")]
    fn select(&self, _: &Graph, _: &Selector) -> Result<Files, Unbound> {
        panic!("a crash planted in the implementation")
    }

    #[expect(clippy::panic, reason = "the crash is what this implementation plants")]
    fn judge(&self, _: &Graph, _: &Rule) -> Result<Judgment, Unbound> {
        panic!("a crash planted in the implementation")
    }

    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }

    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, rule)
    }

    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Model.compare(rule, base, head)
    }
    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        Model.declared(rule, base, head)
    }
}

impl Implementation for Fewer {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        let mut named = Model.select(graph, selector)?;
        named.pop_last();
        Ok(named)
    }

    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        let mut judgment = Model.judge(graph, rule)?;
        judgment.breaches.pop();
        Ok(judgment)
    }

    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }

    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, rule)
    }

    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        let mut compared = Model.compare(rule, base, head)?;
        compared.pop();
        Ok(compared)
    }
    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        Model.declared(rule, base, head)
    }
}

impl Implementation for Unlisting {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }

    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        let mut judgment = Model.judge(graph, rule)?;
        judgment.breaches.clear();
        Ok(judgment)
    }

    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }

    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, rule)
    }

    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Model.compare(rule, base, head)
    }
    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        Model.declared(rule, base, head)
    }
}

impl Implementation for Unsigned {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }

    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, rule)
    }

    fn holds(&self, _: &Rule) -> Holds {
        Holds::OnBoth
    }

    fn on_units(&self, _: &Graph, _: &Rule) -> Result<OnUnits, Unbound> {
        Ok(OnUnits::Kept)
    }

    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Model.compare(rule, base, head)
    }
    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        Model.declared(rule, base, head)
    }
}
