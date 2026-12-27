// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folder of a refusal: the one that was asked of, and never a path that the engine knows the folder by.

use super::AT;
use crate::check::{Judged, Named, Unjudged};
use crate::compatible::{Checked, Unchecked};
use crate::drafted::Draft;
use crate::engine::{Asked, Engine, Unanswered};
use crate::flat::{Frozen, Unfrozen};
use crate::impact::{Asking, Impacted, Unimpacted};
use crate::migrated::{Migrated, Unmigrated};
use crate::profile::Profile;
use crate::question::{Chain, Members, Question, Unasked};
use crate::resolve::{Side, Unresolved};
use crate::spell::profile;

/// Answers every question as unanswered, for a folder that the caller never gave: the path that an engine knows a folder by.
struct Elsewhere;

impl Elsewhere {
    /// Returns the refusal of every question: the folder unknown, by the engine's own path.
    fn unknown() -> Unanswered {
        Unanswered::NoSuchFolder {
            folder: "/srv/checkouts/known-by-another-path".to_owned(),
        }
    }
}

impl Engine for Elsewhere {
    fn profile(&self, _: &Asked) -> Result<Profile, Unasked> {
        Err(Self::unknown().into())
    }

    fn snapshot(&self, _: &Asked) -> Result<(Profile, Vec<u8>), Unasked> {
        Err(Self::unknown().into())
    }

    fn why(&self, _: &Asked, _: &Question) -> Result<Chain, Unasked> {
        Err(Self::unknown().into())
    }

    fn reach(&self, _: &Asked, _: &Question) -> Result<Members, Unasked> {
        Err(Self::unknown().into())
    }

    fn dependents(&self, _: &Asked, _: &Question) -> Result<Members, Unasked> {
        Err(Self::unknown().into())
    }

    fn query(&self, _: &Asked, _: &Question) -> Result<Members, Unasked> {
        Err(Self::unknown().into())
    }

    fn check(&self, _: &Asked, _: Option<&str>) -> Result<Checked, Unchecked> {
        Err(Self::unknown().into())
    }

    fn migrate(&self, _: &Asked, _: Option<&str>) -> Result<Migrated, Unmigrated> {
        Err(Unchecked::from(Self::unknown()).into())
    }

    fn freeze(&self, _: &Asked, _: &str) -> Result<Frozen, Unfrozen> {
        Err(Unjudged::from(Unresolved::of(Self::unknown(), Side::Head)).into())
    }

    fn draft(&self, _: &Asked) -> Result<Draft, Unmigrated> {
        Err(Unjudged::from(Unresolved::of(Self::unknown(), Side::Head)).into())
    }

    fn judge(&self, _: &Asked, _: Option<&str>, _: Named) -> Result<Judged, Unjudged> {
        Err(Unresolved::of(Self::unknown(), Side::Head).into())
    }

    fn impact(&self, _: &Asked, _: &Asking<'_>) -> Result<Impacted, Unimpacted> {
        Err(Unresolved::of(Self::unknown(), Side::Head).into())
    }
}

/// The folder of a refusal is the one that was asked of, and never one that the engine answers with.
///
/// Scenario: an engine that answers `nope` as unanswered for another path, the one that it knows the folder by, is asked the profile of `nope`.
///
/// Expected behavior:
/// - the refusal's `folder` is `nope`, as it was asked;
/// - the refusal's details hold nothing of the engine's own path.
#[test]
fn the_folder_of_a_refusal_is_the_one_that_was_asked_of_and_never_the_engine_s() {
    let refusal = profile(&Elsewhere, &Asked::at("nope"), AT)
        .unwrap_err()
        .refusal;

    assert_eq!(refusal.details()["folder"], "nope");
    assert!(!format!("{:?}", refusal.details()).contains("checkouts"));
}
