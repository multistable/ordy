// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a check in the compatible reading: the engine's report of import-linter's contracts, in the published language (section 5 of `docs/spec/compat.md`).

use compat::{Checked as Contract, Report, Verdict};
use formats::{Compatible, Cycle, Judged, Judgment, PROGRAM, Pair, Revision, Unseen};

use super::refused::Refused;
use crate::compatible::Checked;
use crate::engine::{Asked, Engine};

/// Returns one contract of a report in the published language.
fn judged(contract: &Contract) -> Judged {
    let verdict = match &contract.verdict {
        Verdict::Kept => Judgment::Kept,
        Verdict::Broken => Judgment::Broken,
        Verdict::NotJudged(why) => Judgment::NotJudged(why.clone()),
    };
    Judged {
        id: contract.id.clone(),
        name: contract.name.clone(),
        kind: contract.kind.clone(),
        verdict,
        pairs: contract
            .pairs
            .iter()
            .map(|pair| Pair {
                importer: pair.importer.clone(),
                imported: pair.imported.clone(),
                chains: pair.chains.clone(),
            })
            .collect(),
        cycles: contract
            .cycles
            .iter()
            .map(|cycle| Cycle {
                package: cycle.package.clone(),
                importer: cycle.importer.clone(),
                imported: cycle.imported.clone(),
                imports: cycle.imports.clone(),
            })
            .collect(),
        undeclared: contract.undeclared.clone(),
        ignored: contract.ignored,
        warnings: contract.warnings.clone(),
    }
}

/// Returns `checked` in the published language, as the program at `version` writes it, of the revision `revision` where one was asked, or of the working tree.
fn spelled(checked: &Checked, version: &str, revision: Option<&str>) -> Compatible {
    let Report {
        files,
        dependencies,
        contracts,
        twice,
        unseen,
    } = &checked.report;
    Compatible {
        producer: format!("{PROGRAM} {version}"),
        revision: revision.map_or(Revision::Working, |id| Revision::Fixed {
            id: id.to_owned(),
        }),
        file: checked.file.clone(),
        files: *files,
        dependencies: *dependencies,
        judged: contracts.iter().map(judged).collect(),
        twice: twice.clone(),
        unseen: Unseen {
            files: unseen.files,
            folders: unseen.folders.clone(),
        },
    }
}

/// Returns what `engine` answers of the check of the folder that `asked` names, with the file that `file` names or the first that holds import-linter's contracts, spelled in the published language as the program at `version` writes it, of the revision that `asked` names, or of the working tree where it names none.
///
/// # Errors
///
/// The refusal, in the published language: those of
/// [`profile`](crate::profile()), and `no_contract_file` or
/// `invalid_contract_file`. A refusal is handed in a box, since it is
/// larger than an error is carried.
pub fn check(
    engine: &dyn Engine,
    asked: &Asked,
    file: Option<&str>,
    version: &str,
) -> Result<Compatible, Box<Refused>> {
    engine
        .check(asked, file)
        .map(|checked| spelled(&checked, version, asked.revision()))
        .map_err(|unchecked| Box::new(Refused::unchecked(asked.folder(), unchecked)))
}
