// SPDX-License-Identifier: MIT OR Apache-2.0
//! The labels and the target sets of a graph overlaid: the graph's, less those that no edge row holds once the overlay is written, with those that its edge rows written again bring.
//!
//! A snapshot holds a label for each mechanism that an edge is known by,
//! and a target set for each that an edge row goes to, each in its order,
//! and nothing else; so a cut that takes the last edge of a label or of a
//! target set takes it too, and a place moves past each one taken or
//! brought before it.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::files::Files;
use crate::snapshot::{NONE, Section, Sections, Target, between, place, target};

/// The labels of a graph overlaid.
pub(super) struct Labels<'text> {
    /// The labels in their order.
    texts: Vec<&'text str>,
    /// For each of the graph's labels, its place among the labels
    /// overlaid, or none where no edge is known by it; none where the
    /// labels are the graph's, each at its own place.
    places: Option<Vec<Option<u16>>>,
}

impl<'text> Labels<'text> {
    /// Returns the labels of the graph whose labels are `held`, where the
    /// labels at `gone` lose every edge and the labels `brought` gain some.
    /// None where they are more than a manner counts.
    pub(super) fn of(
        held: Vec<&'text str>,
        gone: &BTreeSet<u16>,
        brought: &BTreeSet<&'text str>,
    ) -> Option<Self> {
        let brought = brought
            .iter()
            .filter(|label| held.binary_search(label).is_err());
        let brought: Vec<&str> = brought.copied().collect();
        if gone.is_empty() && brought.is_empty() {
            return Some(Self {
                texts: held,
                places: None,
            });
        }
        let mut texts: Vec<&str> = Vec::with_capacity(held.len() + brought.len());
        let mut places = Vec::with_capacity(held.len());
        let mut left = brought.into_iter().peekable();
        for (at, label) in held.iter().enumerate() {
            while let Some(first) = left.next_if(|first| first < label) {
                texts.push(first);
            }
            if gone.contains(&u16::try_from(at).ok()?) {
                places.push(None);
                continue;
            }
            places.push(Some(u16::try_from(texts.len()).ok()?));
            texts.push(label);
        }
        texts.extend(left);
        u16::try_from(texts.len().saturating_sub(1)).ok()?;
        Some(Self {
            texts,
            places: Some(places),
        })
    }

    /// Returns whether the labels are the graph's.
    pub(super) const fn same(&self) -> bool {
        self.places.is_none()
    }

    /// Returns the labels in their order.
    pub(super) fn texts(&self) -> &[&'text str] {
        &self.texts
    }

    /// Returns the place of `label` among the labels; none where it is
    /// none of them.
    pub(super) fn find(&self, label: &str) -> Option<u16> {
        let at = self.texts.binary_search(&label).ok()?;
        u16::try_from(at).ok()
    }

    /// Returns `manner`, a manner of the graph, with its mechanism's place
    /// among the labels overlaid; none where no edge is known by it.
    pub(super) fn manner(&self, manner: u32) -> Option<u32> {
        let Some(places) = &self.places else {
            return Some(manner);
        };
        let mechanism = usize::from(u16::try_from(manner >> 16).ok()?);
        let moved = (*places.get(mechanism)?)?;
        Some((manner & 0xFFFF) | (u32::from(moved) << 16))
    }
}

/// A target set of a graph overlaid.
pub(super) enum Stands {
    /// The graph's target set at this place.
    Held(u32),
    /// One that edge rows written again bring: its files' places among the
    /// files overlaid, rising.
    Brought(Vec<u32>),
}

/// The target sets of a graph overlaid.
pub(super) struct Sets {
    /// The target sets in their order, where they are not the graph's;
    /// none where they are.
    pub(super) order: Option<Vec<Stands>>,
    /// For each of the graph's target sets, its place among the target
    /// sets overlaid, or the number that stands for none.
    places: Vec<u32>,
    /// For each target set brought, its place among the target sets
    /// overlaid.
    brought: BTreeMap<Vec<u32>, u32>,
}

impl Sets {
    /// Returns the target sets of the graph whose sections are `sections`,
    /// where the sets at `gone` lose every edge row and those of `brought`
    /// are brought, each by its files' places among `files`. None where they
    /// are more than a snapshot counts.
    pub(super) fn of(
        sections: &Sections<'_>,
        files: &Files<'_>,
        gone: &BTreeSet<u32>,
        brought: BTreeSet<Vec<u32>>,
    ) -> Option<Self> {
        if gone.is_empty() && brought.is_empty() {
            return Some(Self {
                order: None,
                places: Vec::new(),
                brought: BTreeMap::new(),
            });
        }
        let offsets = sections.numbers(Section::TargetOffsets);
        let set_files = sections.numbers(Section::TargetFiles);
        let held = offsets.len().saturating_sub(1);
        let mut order = Vec::with_capacity(held + brought.len());
        let mut places = Vec::with_capacity(held);
        let mut brought_at = BTreeMap::new();
        let mut brought = brought.into_iter().peekable();
        for set in 0..u32::try_from(held).ok()? {
            if gone.contains(&set) {
                places.push(NONE);
                continue;
            }
            let files_of = set_files.get(between(offsets, place(set))?)?;
            let mapped = files_of.iter().map(|file| files.place(file.get()));
            while let Some(first) =
                brought.next_if(|first| first.iter().copied().cmp(mapped.clone()) == Ordering::Less)
            {
                brought_at.insert(first.clone(), u32::try_from(order.len()).ok()?);
                order.push(Stands::Brought(first));
            }
            places.push(u32::try_from(order.len()).ok()?);
            order.push(Stands::Held(set));
        }
        for last in brought {
            brought_at.insert(last.clone(), u32::try_from(order.len()).ok()?);
            order.push(Stands::Brought(last));
        }
        u32::try_from(order.len())
            .ok()
            .filter(|sets| *sets < crate::snapshot::ONE_FILE)?;
        Some(Self {
            order: Some(order),
            places,
            brought: brought_at,
        })
    }

    /// Returns whether the target sets are the graph's.
    pub(super) const fn same(&self) -> bool {
        self.order.is_none()
    }

    /// Returns the place among the target sets overlaid of the graph's
    /// target set at `set`.
    pub(super) fn place(&self, set: u32) -> u32 {
        if self.same() {
            return set;
        }
        self.places.get(place(set)).copied().unwrap_or(NONE)
    }

    /// Returns the place among the target sets overlaid of the set of
    /// `files`, brought or the graph's at `held`.
    pub(super) fn of_files(&self, files: &[u32], held: Option<u32>) -> Option<u32> {
        match held {
            Some(set) => Some(self.place(set)),
            None => self.brought.get(files).copied(),
        }
    }
}

/// Returns which of `asked`, labels by their places, an edge row in
/// `ranges` of the graph's edge rows is known by.
pub(super) fn labels_held(
    sections: &Sections<'_>,
    ranges: &[Range<usize>],
    asked: &BTreeSet<u16>,
) -> BTreeSet<u16> {
    let manners = sections.numbers(Section::RowManners);
    let mut held = BTreeSet::new();
    if asked.is_empty() {
        return held;
    }
    for range in ranges {
        for manner in manners.get(range.clone()).unwrap_or_default() {
            let label = u16::try_from(manner.get() >> 16).unwrap_or(u16::MAX);
            if asked.contains(&label) {
                held.insert(label);
            }
        }
        if held.len() == asked.len() {
            break;
        }
    }
    held
}

/// Returns which of `asked`, target sets by their places, an edge row in
/// `ranges` of the graph's edge rows goes to.
pub(super) fn sets_held(
    sections: &Sections<'_>,
    ranges: &[Range<usize>],
    asked: &BTreeSet<u32>,
) -> BTreeSet<u32> {
    let targets = sections.numbers(Section::RowTargets);
    let mut held = BTreeSet::new();
    if asked.is_empty() {
        return held;
    }
    for range in ranges {
        for number in targets.get(range.clone()).unwrap_or_default() {
            if let Target::Set(set) = target(number.get()) {
                let set = u32::try_from(set).unwrap_or(NONE);
                if asked.contains(&set) {
                    held.insert(set);
                }
            }
        }
        if held.len() == asked.len() {
            break;
        }
    }
    held
}
