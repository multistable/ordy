// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a migration of import-linter's contracts: what the engine answers of it in the published language, and each file that the caller writes (`docs/spec/migrate.md`).

use compat::{Cause, Migration, State};
use declarations::{Table, Value};
use formats::{
    Became, IgnoredImports, MigratedContract, NotWritten, NotWrittenCause, PROGRAM, Refusal, Shown,
    WrittenFile, echo,
};

use super::refused::Refused;
use crate::engine::{Asked, Engine};
use crate::migrated::{How, Migrated, Text, Unmigrated};

/// What a migration answers in the published language, with each file to write, in the order of the writing.
pub struct Migrating {
    /// What the command returns.
    pub migration: formats::Migration,
    /// Each file to write, with its whole text.
    pub texts: Vec<Text>,
}

/// Returns how many tables the key `key` of `document` lists.
fn listed(document: &Table, key: &str) -> usize {
    let entry = document.entries.iter().find(|entry| entry.key == key);
    entry.map_or(0, |entry| match &entry.value {
        Value::List(items) => items.len(),
        Value::Text(_)
        | Value::Whole(_)
        | Value::Boolean(_)
        | Value::Table(_)
        | Value::Other(_) => 0,
    })
}

/// Returns what `cause` is in the published language.
const fn cause(cause: Cause) -> NotWrittenCause {
    match cause {
        Cause::NotMigrated => NotWrittenCause::NotMigrated,
        Cause::MasksNoBreach => NotWrittenCause::MasksNoBreach,
        Cause::MatchesNoImport => NotWrittenCause::MatchesNoImport,
        Cause::Expanded => NotWrittenCause::Expanded,
        Cause::OptionalAbsent => NotWrittenCause::OptionalAbsent,
        Cause::ForbidsNothing => NotWrittenCause::ForbidsNothing,
    }
}

/// Returns each file that `migration` wrote, with how `texts` writes it.
fn written(migration: &Migration, texts: &[Text]) -> Vec<WrittenFile> {
    migration
        .files
        .iter()
        .zip(texts)
        .map(|(written, text)| WrittenFile {
            file: text.file.clone(),
            appended: text.how == How::Appended,
            units: listed(&written.document, "units"),
            rules: listed(&written.document, "forbid") + listed(&written.document, "acyclic"),
            exceptions: listed(&written.document, "exceptions"),
            accepts: listed(&written.document, "accept"),
        })
        .collect()
}

/// Returns what each contract of `migration` became: those not migrated first, then the others, each part in the order of the contract file.
fn contracts(migration: &Migration) -> Vec<MigratedContract> {
    let became = |state: &State| match state {
        State::Migrated => Became::Migrated,
        State::NotMigrated(why) => Became::NotMigrated(why.clone()),
    };
    let mut contracts: Vec<MigratedContract> = migration
        .contracts
        .iter()
        .map(|contract| MigratedContract {
            id: contract.id.clone(),
            kind: contract.kind.clone(),
            became: became(&contract.state),
            rules: contract.rules.clone(),
            file: contract.file.clone(),
        })
        .collect();
    contracts.sort_by_key(|contract| contract.became == Became::Migrated);
    contracts
}

/// Returns `migrated` in the published language, as the program at `version` writes it.
fn spelled(migrated: &Migrated, version: &str) -> formats::Migration {
    let migration = &migrated.migration;
    let ignores = migration.ignores;
    formats::Migration {
        producer: format!("{PROGRAM} {version}"),
        file: migrated.file.clone(),
        universe: migration.universe.clone(),
        when: migration.when.clone(),
        written: Shown::of(written(migration, &migrated.texts)),
        contracts: Shown::of(contracts(migration)),
        ignores: IgnoredImports {
            total: ignores.total,
            exceptions: ignores.exceptions,
            accepts: ignores.accepts,
            dropped: ignores.dropped,
            in_root: ignores.in_root,
        },
        left: Shown::of(
            migration
                .left
                .iter()
                .map(|left| NotWritten {
                    cause: cause(left.cause),
                    contract: left.contract.clone(),
                    what: left.what.clone(),
                    line: left.line,
                })
                .collect(),
        ),
    }
}

/// Returns the refusal of a migration of the folder `folder`, as it was asked.
fn refused(folder: &str, unmigrated: Unmigrated) -> Refused {
    let refusal = match unmigrated {
        Unmigrated::Unchecked(unchecked) => return Refused::unchecked(folder, unchecked),
        Unmigrated::AlreadyDeclared { file, line, key } => {
            Refusal::already_declared(&echo(&file), line, &echo(&key))
        }
        Unmigrated::OutputExists { file } => Refusal::output_exists(&echo(&file)),
        Unmigrated::TwoConfigurations { folder } => Refusal::two_configurations(&echo(&folder)),
        Unmigrated::Invalid { file, line, why } => {
            Refusal::invalid_configuration(&echo(&file), echo(&why), Some(line))
        }
        Unmigrated::Unwritten { file, why } => {
            Refusal::unwritable_output(&echo(folder), &echo(&format!("{file}: {why}")))
        }
    };
    Refused::alone(refusal)
}

/// Returns what `engine` answers of the migration of the contracts of the folder that `asked` names, with the file that `file` names or the first that holds them, spelled in the published language as the program at `version` writes it, and each file that the caller writes.
///
/// # Errors
///
/// The refusal, in the published language: those of [`check`](crate::check()) in the compatible reading, `two_configurations`, `invalid_configuration`, `already_declared`, `output_exists`, and `unwritable_output` where a file's text is not written. A refusal is handed in a box, since it is larger than an error is carried.
pub fn migrate(
    engine: &dyn Engine,
    asked: &Asked,
    file: Option<&str>,
    version: &str,
) -> Result<Migrating, Box<Refused>> {
    match engine.migrate(asked, file) {
        Ok(migrated) => Ok(Migrating {
            migration: spelled(&migrated, version),
            texts: migrated.texts,
        }),
        Err(unmigrated) => Err(Box::new(refused(asked.folder(), unmigrated))),
    }
}
