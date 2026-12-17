// SPDX-License-Identifier: MIT OR Apache-2.0
//! Records Python's own answers: makes each tree of `ordy_model::recorded` under a temporary place, puts each question to the interpreter that it is given, and writes the files of `tests/python/`.
//!
//! `cargo run -p ordy-model --example record -- <python>` records with the
//! interpreter at the path `<python>` and writes each file. With `--check`
//! after the path it writes no file of the tree: it records again into the
//! temporary place, compares each text with the committed file byte for
//! byte, prints `same <file>` or `differs <file>` with where the text
//! recorded again lies, and exits 1 where one differs.
//!
//! Each tree is made in a folder of its own, new and empty, and the
//! interpreter is started once for each tree, isolated (`-I -S -B`), in an
//! empty folder, on `tests/python/ask.py`, which answers each question in a
//! child of its own with the tree's roots first on the path, in the order
//! asked. Nothing but that file and the trees' own files is run, and
//! nothing is fetched. A command line that it does not take, a file that it
//! cannot write, and a tree that the interpreter does not answer for, is
//! one line on standard error and exit 2.

use std::error::Error;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use ordy_model::recorded::{Answer, Question, Recorded, Recording, Tree, families, written};

/// The program that puts one question to the interpreter that runs it.
const ASK: &str = include_str!("../tests/python/ask.py");

/// What prints an interpreter's own name and version.
const NAMED: &str =
    "import platform; print(platform.python_implementation(), platform.python_version())";

/// Returns what `python` prints of itself, isolated: its name and version.
fn named(python: &str) -> Result<String, Box<dyn Error>> {
    let said = Command::new(python)
        .args(["-I", "-S", "-B", "-c", NAMED])
        .output()?;
    let name = String::from_utf8(said.stdout)?.trim().to_owned();
    if !said.status.success() || name.is_empty() {
        return Err(format!("`{python}` does not say what interpreter it is").into());
    }
    Ok(name)
}

/// Makes `tree` under `place`, a folder that is not there yet: its files
/// under `place/tree`, each as its text is written in Python, and an
/// empty folder `place/empty` to start the interpreter in.
fn made(place: &Path, tree: &Tree) -> Result<(), Box<dyn Error>> {
    if place.exists() {
        return Err(format!("{} is there already", place.display()).into());
    }
    std::fs::create_dir_all(place.join("empty"))?;
    for (path, text) in &tree.files {
        let file = place.join("tree").join(path);
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(file, text.python())?;
    }
    Ok(())
}

/// Returns Python's answers to each question of `tree`, made under
/// `place`: `python` is started once on the program at `ask`, and is
/// written one line for each order and each file asked.
fn asked(python: &str, ask: &Path, place: &Path, tree: &Tree) -> Result<Recorded, Box<dyn Error>> {
    made(place, tree)?;
    let orders = tree.orders();
    let asked = |order: &Vec<String>| {
        let lines = tree
            .asked
            .iter()
            .map(|file| format!("{file}\t{}\n", order.join("\t")));
        lines.collect::<String>()
    };
    let questions: String = orders.iter().map(asked).collect();
    let mut child = Command::new(python)
        .args(["-I", "-S", "-B"])
        .arg(ask)
        .arg(place.join("tree"))
        .current_dir(place.join("empty"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(questions.as_bytes())?;
    }
    let said = child.wait_with_output()?;
    if !said.status.success() {
        let why = String::from_utf8_lossy(&said.stderr);
        return Err(format!(
            "the tree `{}` is not answered for: {}",
            tree.name,
            why.trim()
        )
        .into());
    }
    let said = String::from_utf8(said.stdout)?;
    let mut lines = said.lines();
    let mut recorded: Vec<Question> = tree
        .asked
        .iter()
        .map(|file| Question {
            file: file.clone(),
            answers: Vec::new(),
        })
        .collect();
    for order in &orders {
        for question in &mut recorded {
            let mut answers = Vec::new();
            for line in lines.by_ref().take_while(|line| *line != ".") {
                let answer = Answer::read(line).ok_or_else(|| format!("`{line}` is no answer"))?;
                answers.push((order.clone(), answer));
            }
            if answers.is_empty() {
                return Err(format!(
                    "`{}` of the tree `{}` has no answer",
                    question.file, tree.name
                )
                .into());
            }
            answers.sort();
            question.answers.extend(answers);
        }
    }
    Ok(Recorded {
        tree: tree.clone(),
        questions: recorded,
    })
}

#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this command's report is read by a person, and its failure is one line on standard error"
)]
fn main() -> ExitCode {
    let mut lines = Vec::new();
    let code = match run(&mut lines) {
        Ok(code) => code,
        Err(failed) => {
            let mut stderr = std::io::stderr().lock();
            return match writeln!(stderr, "error: {failed}") {
                Ok(()) | Err(_) => ExitCode::from(2),
            };
        }
    };
    let mut stdout = std::io::stdout().lock();
    for line in lines {
        if writeln!(stdout, "{line}").is_err() {
            return ExitCode::from(2);
        }
    }
    code
}

/// Does what the command line asks, puts each line to print in `lines`, and returns the exit.
fn run(lines: &mut Vec<String>) -> Result<ExitCode, Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let (python, check) = match words.as_slice() {
        [python] => (python.as_str(), false),
        [python, flag] if flag == "--check" => (python.as_str(), true),
        _ => {
            return Err(
                "give the path of the interpreter, and `--check` after it to write no file".into(),
            );
        }
    };
    let interpreter = named(python)?;
    // The folder of the recorded files, named by a step of its own.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/python");
    let scratch = std::env::temp_dir().join(format!("ordy-record-{}", std::process::id()));
    std::fs::create_dir_all(&scratch)?;
    let ask = scratch.join("ask.py");
    std::fs::write(&ask, ASK)?;
    let mut differs = false;
    for (family, trees) in families() {
        let mut recorded = Vec::new();
        for (number, tree) in trees.iter().enumerate() {
            let place = scratch.join(family).join(number.to_string());
            recorded.push(asked(python, &ask, &place, tree)?);
        }
        let text = written(&Recording {
            interpreter: interpreter.clone(),
            trees: recorded,
        });
        let file = folder.join(format!("{family}.txt"));
        if !check {
            std::fs::write(&file, text)?;
            lines.push(format!("wrote {}", file.display()));
        } else if std::fs::read_to_string(&file).is_ok_and(|committed| committed == text) {
            lines.push(format!("same {}", file.display()));
        } else {
            let again = scratch.join(format!("{family}.txt"));
            std::fs::write(&again, text)?;
            lines.push(format!(
                "differs {}: recorded again at {}",
                file.display(),
                again.display()
            ));
            differs = true;
        }
        std::fs::remove_dir_all(scratch.join(family))?;
    }
    if differs {
        return Ok(ExitCode::FAILURE);
    }
    std::fs::remove_dir_all(&scratch)?;
    Ok(ExitCode::SUCCESS)
}
