// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader held equal to the reference model on every file that one key makes, a test for each backend that the files name, each reading its backend by its place in [`backends`], so that no test grows with the list of backends.

use std::collections::BTreeMap;

use model::written::Value;

use crate::model::{Around, KEYS, around, backends, differing, file, text, values};

/// A file as the tests read it: its project's folder, its keys and values, and the tree around it.
type Made = (String, BTreeMap<String, Value>, Around);

/// Returns every file that names `backend`, or none, and gives one of the twenty-one keys one of the twenty-four values, for projects at the top and at `p`, each with each of the seven trees around it.
fn of_one_key(backend: Option<&Value>) -> Vec<Made> {
    let mut files = Vec::new();
    for folder in [".", "p"] {
        for keys in KEYS {
            for value in values() {
                for around in around(folder) {
                    let fields = file(backend, &[(keys, &value)]);
                    files.push((folder.to_owned(), fields, around));
                }
            }
        }
    }
    files
}

/// A backend as the files name it, or none, with how many files of one key name it and those on which the reader's reading differs from the model's.
type Read = (Option<Value>, usize, Vec<String>);

/// Returns the backend at `place` in [`backends`], with how many files of one key name it and those on which the reader's reading differs from the model's; none where the list holds no such place.
fn read_by_both(place: usize) -> Option<Read> {
    let backend = backends().get(place).cloned()?;
    let files = of_one_key(backend.as_ref());
    Some((backend, files.len(), differing(&files)))
}

/// The files name twelve backends, as many as the tests of one key below read, each by its place.
///
/// Scenario: the backends that the files name are counted.
///
/// Expected behavior:
/// - there are twelve: a backend added at the end of the list is read by no test of one key until one is written for its place.
#[test]
fn the_files_name_twelve_backends() {
    assert_eq!(backends().len(), 12);
}

/// The reader gives the model's reading of every file of one key of the first backend that the files name, none.
///
/// Scenario: the first backend of the list is taken; for projects at the top and at `p`, every file that names no backend and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the first backend is none;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_that_names_no_backend() {
    assert_eq!(read_by_both(0), Some((None, 7_056, Vec::new())));
}

/// The reader gives the model's reading of every file of one key of the second backend that the files name, a value that is no text.
///
/// Scenario: the second backend of the list is taken; for projects at the top and at `p`, every file whose `build-backend` is a value of another kind than text and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the second backend is a value that is no text;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_whose_backend_is_no_text() {
    assert_eq!(
        read_by_both(1),
        Some((Some(Value::Other), 7_056, Vec::new()))
    );
}

/// The reader gives the model's reading of every file of one key of the third backend that the files name, `setuptools.build_meta`.
///
/// Scenario: the third backend of the list is taken; for projects at the top and at `p`, every file that names the backend `setuptools.build_meta` and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the third backend is `setuptools.build_meta`;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_setuptools() {
    assert_eq!(
        read_by_both(2),
        Some((Some(text("setuptools.build_meta")), 7_056, Vec::new()))
    );
}

/// The reader gives the model's reading of every file of one key of the fourth backend that the files name, `setuptools.build_meta:__legacy__`.
///
/// Scenario: the fourth backend of the list is taken; for projects at the top and at `p`, every file that names the backend `setuptools.build_meta:__legacy__` and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the fourth backend is `setuptools.build_meta:__legacy__`;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_setuptools_legacy() {
    assert_eq!(
        read_by_both(3),
        Some((
            Some(text("setuptools.build_meta:__legacy__")),
            7_056,
            Vec::new()
        ))
    );
}

/// The reader gives the model's reading of every file of one key of the fifth backend that the files name, `hatchling.build`.
///
/// Scenario: the fifth backend of the list is taken; for projects at the top and at `p`, every file that names the backend `hatchling.build` and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the fifth backend is `hatchling.build`;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_hatchling() {
    assert_eq!(
        read_by_both(4),
        Some((Some(text("hatchling.build")), 7_056, Vec::new()))
    );
}

/// The reader gives the model's reading of every file of one key of the sixth backend that the files name, `flit_core.buildapi`.
///
/// Scenario: the sixth backend of the list is taken; for projects at the top and at `p`, every file that names the backend `flit_core.buildapi` and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the sixth backend is `flit_core.buildapi`;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_flit_core() {
    assert_eq!(
        read_by_both(5),
        Some((Some(text("flit_core.buildapi")), 7_056, Vec::new()))
    );
}

/// The reader gives the model's reading of every file of one key of the seventh backend that the files name, `uv_build`.
///
/// Scenario: the seventh backend of the list is taken; for projects at the top and at `p`, every file that names the backend `uv_build` and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the seventh backend is `uv_build`;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_uv_build() {
    assert_eq!(
        read_by_both(6),
        Some((Some(text("uv_build")), 7_056, Vec::new()))
    );
}

/// The reader gives the model's reading of every file of one key of the eighth backend that the files name, `poetry.core.masonry.api`.
///
/// Scenario: the eighth backend of the list is taken; for projects at the top and at `p`, every file that names the backend `poetry.core.masonry.api` and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the eighth backend is `poetry.core.masonry.api`;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_poetry_core() {
    assert_eq!(
        read_by_both(7),
        Some((Some(text("poetry.core.masonry.api")), 7_056, Vec::new()))
    );
}

/// The reader gives the model's reading of every file of one key of the ninth backend that the files name, `pdm.backend`.
///
/// Scenario: the ninth backend of the list is taken; for projects at the top and at `p`, every file that names the backend `pdm.backend` and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the ninth backend is `pdm.backend`;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_pdm_backend() {
    assert_eq!(
        read_by_both(8),
        Some((Some(text("pdm.backend")), 7_056, Vec::new()))
    );
}

/// The reader gives the model's reading of every file of one key of the tenth backend that the files name, `maturin`.
///
/// Scenario: the tenth backend of the list is taken; for projects at the top and at `p`, every file that names the backend `maturin` and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the tenth backend is `maturin`;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_maturin() {
    assert_eq!(
        read_by_both(9),
        Some((Some(text("maturin")), 7_056, Vec::new()))
    );
}

/// The reader gives the model's reading of every file of one key of the eleventh backend that the files name, `mesonpy`, which none of the readings of a backend reads.
///
/// Scenario: the eleventh backend of the list is taken; for projects at the top and at `p`, every file that names the backend `mesonpy` and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the eleventh backend is `mesonpy`, which none of the readings of a backend reads;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_a_backend_that_is_not_read() {
    assert_eq!(
        read_by_both(10),
        Some((Some(text("mesonpy")), 7_056, Vec::new()))
    );
}

/// The reader gives the model's reading of every file of one key of the twelfth backend that the files name, `hatchling.build ` with a space after it.
///
/// Scenario: the twelfth backend of the list is taken; for projects at the top and at `p`, every file that names the backend `hatchling.build ` and its space and gives one of the twenty-one keys one of the twenty-four values is written as TOML, with each of seven trees around it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - the twelfth backend is `hatchling.build ` with a space after it;
/// - 7,056 files are read, and the reader's reading of each is the model's, the words that say why a file is invalid set aside.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_hatchling_with_a_space_after_it()
 {
    assert_eq!(
        read_by_both(11),
        Some((Some(text("hatchling.build ")), 7_056, Vec::new()))
    );
}
