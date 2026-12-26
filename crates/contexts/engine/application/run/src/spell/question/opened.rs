// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions asked of a graph opened again: each answered as its command answers it, in the engine's own words, whose parts this crate spells in the published language, or refused as its command refuses it (section 7 of `docs/spec/python.md`).

use crate::opened::Opened;
use crate::question::{
    Chain, Counted, Members, Question, Read, Unasked, listable, reached, selected, why,
};
use graph::{Direction, Graph, Head};

use super::answered::{Of, refused};
use crate::spell::refused::Refused;

impl Opened {
    /// Returns what `answer` gives of `question`, the question `of`, read
    /// from the top of the graph's files: the graph itself stands for a
    /// graph of nothing as the question's words are read, since no graph
    /// gives a member in hand.
    fn asked<T>(
        &self,
        of: Of,
        question: &Question,
        answer: impl FnOnce(&Graph<'_, Head>, &Read) -> Result<T, Unasked>,
    ) -> Result<T, Box<Refused>> {
        let graph = self.graph();
        Read::of(question, "", &graph)
            .and_then(|read| answer(&graph, &read))
            .map_err(|unasked| refused(of, ".", unasked))
    }

    /// Returns the set that `selector` names, read from the top of the
    /// graph's files, each file and package of it with how surely.
    ///
    /// # Errors
    ///
    /// The refusal `invalid_selector`, `holds_units`, `holds_missing` or
    /// `names_nothing`, in that order, its option `<selector>`, as `ordy
    /// query` gives them (section 4 of `docs/spec/questions.md`). A refusal
    /// is handed in a box.
    pub fn select(&self, selector: &str) -> Result<Members, Box<Refused>> {
        let question = Question {
            asked: selector.to_owned(),
            ..Question::default()
        };
        self.asked(Of::Select, &question, |graph, read| {
            listable(read)?;
            selected(graph, read, Counted::EVERY)
        })
    }

    /// Returns the witness that `question` asks, as `ordy why` answers it
    /// from the top of the graph's files.
    ///
    /// # Errors
    ///
    /// The refusals `invalid_point`, `invalid_selector` and
    /// `names_nothing`, in that order, as the command gives them.
    pub fn why(&self, question: &Question) -> Result<Chain, Box<Refused>> {
        self.asked(Of::Why, question, |graph, read| why(graph, read, None))
    }

    /// Returns what the set of `question` reaches, as `ordy reach` answers
    /// it from the top of the graph's files, every member listed.
    ///
    /// # Errors
    ///
    /// Those of [`Opened::why`].
    pub fn reach(&self, question: &Question) -> Result<Members, Box<Refused>> {
        self.asked(Of::Reach, question, |graph, read| {
            reached(graph, read, (Direction::Reach, Counted::EVERY), None)
        })
    }

    /// Returns what reaches the set of `question`, as `ordy dependents`
    /// answers it from the top of the graph's files, every member listed.
    ///
    /// # Errors
    ///
    /// Those of [`Opened::why`].
    pub fn dependents(&self, question: &Question) -> Result<Members, Box<Refused>> {
        self.asked(Of::Dependents, question, |graph, read| {
            reached(graph, read, (Direction::Dependents, Counted::EVERY), None)
        })
    }
}
