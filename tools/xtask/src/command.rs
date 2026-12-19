// SPDX-License-Identifier: MIT OR Apache-2.0
//! Runs the command that the arguments name, prints what it found, and
//! returns the exit it earns: the one place where the tool prints.

use std::io::Write;

use crate::args::Command;
use crate::context::Context;
use crate::finding::{Exit, Outcome};
use crate::render::Format;
use crate::stage::{Scope, Stage};
use crate::system::System;
use crate::{
    args, changed, changelog, ci, doctor, r#gen, hook, land, lints, render, rewrite, semantic,
    stage, stages,
};

#[cfg(test)]
mod tests;

/// Runs the command that `args` names, prints what it found, and returns the
/// exit it earns.
pub fn run(args: &[String], system: &dyn System, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let command = match args::parse(args) {
        Ok(command) => command,
        Err(refused) => return finish(&Outcome::failed(refused), Format::Text, out, err),
    };
    if let Command::Hook(ask) = command {
        return hook::answer(ask, system, out, err);
    }
    if let Command::Ci(ask) = &command
        && !ask.reads_workspace()
    {
        return match ci::answer(ask, system) {
            Ok(printed) => print(&printed, out, err),
            Err(outcome) => finish(&outcome, Format::Text, out, err),
        };
    }
    if let Command::Explain { id } = &command {
        return explain(id, out, err);
    }
    let mut context = match Context::load(system) {
        Ok(context) => context,
        Err(failed) => return finish(&Outcome::failed(failed), Format::Text, out, err),
    };
    match command {
        Command::Verify {
            scope,
            format,
            base,
            all,
        } => {
            let measured = if all {
                context.measure_whole(system, &base)
            } else {
                context.measure(system, &base)
            };
            if let Err(refused) = measured {
                return finish(&Outcome::failed(refused), Format::Text, out, err);
            }
            if all {
                whole(&mut context);
            }
            let graph = stages::graph::Graph::read(&context, system);
            let stages = stages::standard(&graph);
            verify(&stages, scope, format, &context, system, out, err)
        }
        Command::Gen { mode, format } => generate(mode, format, &mut context, system, out, err),
        Command::Doctor { format } => {
            let (outcome, notes) = doctor::check(&context, system);
            if noted(&notes, err).is_err() {
                return Exit::ToolFailed;
            }
            finish(&outcome, format, out, err)
        }
        Command::Hook(ask) => hook::answer(ask, system, out, err),
        Command::Semantic {
            asking,
            base,
            format,
        } => semantic::command(asking, &base, format, &mut context, system, out, err),
        Command::Ci(ask) => match ci::lines(&ask, &context, system) {
            Ok(printed) => print(&printed, out, err),
            Err(outcome) => finish(&outcome, Format::Text, out, err),
        },
        Command::Release(ask) => match changelog::release::command::run(&ask, &context, system) {
            Ok(printed) => print(&printed, out, err),
            Err(outcome) => finish(&outcome, Format::Text, out, err),
        },
        Command::Explain { id } => explain(&id, out, err),
        Command::Land(ask) => landed(&ask, &context, system, out, err),
    }
}

/// Runs `gen` in `mode` over the change against the default base, prints
/// what it found in `format`, and returns the exit it earns.
fn generate(
    mode: r#gen::command::Mode,
    format: Format,
    context: &mut Context,
    system: &dyn System,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    context.change = match changed::read(system, &context.root, &changed::Base::Default) {
        Ok(change) => change,
        Err(refused) => return finish(&Outcome::failed(refused), Format::Text, out, err),
    };
    let started = system.now();
    let (outcome, ran) = r#gen::command::run(r#gen::GENERATORS, context, system, mode);
    let took = system.now().saturating_duration_since(started);
    if r#gen::command::notes(&ran, mode, took, err).is_err() {
        return Exit::ToolFailed;
    }
    finish(&outcome, format, out, err)
}

/// Runs `land`, prints what it found, and returns the exit it earns.
fn landed(
    ask: &land::Ask,
    context: &Context,
    system: &dyn System,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    match land::command(ask, context, system) {
        Ok(printed) => print(&printed, out, err),
        Err(outcome) => finish(&outcome, Format::Text, out, err),
    }
}

/// Writes each note to `err`, after `note: `.
fn noted(notes: &[String], err: &mut dyn Write) -> std::io::Result<()> {
    notes
        .iter()
        .try_for_each(|note| writeln!(err, "note: {note}"))
}

/// Prints the row of the lint `id`, or refuses an id that the table does
/// not hold: `explain` reads nothing of the repository.
fn explain(id: &str, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    match lints::explain::lines(id) {
        Ok(lines) => match lines.iter().try_for_each(|line| writeln!(out, "{line}")) {
            Ok(()) => Exit::Clean,
            Err(_) => Exit::ToolFailed,
        },
        Err(refused) => finish(&Outcome::failed(refused), Format::Text, out, err),
    }
}

/// Prints a command's lines, its one output, and on standard error its
/// notes and what it tells the service that runs the workflow, and returns
/// the exit it earns.
fn print(printed: &ci::Printed, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let written = printed
        .notes
        .iter()
        .try_for_each(|note| writeln!(err, "note: {note}"))
        .and_then(|()| {
            printed
                .commands
                .iter()
                .try_for_each(|command| writeln!(err, "{command}"))
        })
        .and_then(|()| {
            printed
                .lines
                .iter()
                .try_for_each(|line| writeln!(out, "{line}"))
        });
    match written {
        Ok(()) => Exit::Clean,
        Err(_) => Exit::ToolFailed,
    }
}

/// Makes every stage run over the whole workspace, as `--all` asks: the
/// change read against the base is kept for the stages that judge it so, and
/// the changed set is unknown to the rest.
fn whole(context: &mut Context) {
    let why = match &context.change {
        changed::Change::Unknown(why) => why.clone(),
        changed::Change::Known { base, from, paths } => format!(
            "`--all` asks for every stage over the whole workspace; the change against `{base}`, from `{from}`, holds {} path(s), which the stages that judge a change against its base read.",
            paths.len()
        ),
    };
    let measured = std::mem::replace(&mut context.change, changed::Change::Unknown(why));
    context.measured = Some(measured);
}

/// Runs `stages` as `verify` does, prints what they found and a note for each,
/// and returns the exit it earns. A file that does not parse and that the
/// compiler reported is the compiler's finding alone
/// ([`stages::format::yield_to_compiler`]).
pub fn verify(
    stages: &[Box<dyn Stage>],
    scope: Scope,
    format: Format,
    context: &Context,
    system: &dyn System,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let started = system.now();
    let mut report = stage::judge(stages, scope, context, system);
    crate::stages::format::yield_to_compiler(&mut report);
    let took = system.now().saturating_duration_since(started);
    if render::notes(&report.notes, &context.change, took, err).is_err() {
        return Exit::ToolFailed;
    }
    if let Some(note) = rewrite::note(stages, &report.notes, context, system)
        && writeln!(err, "note: {note}").is_err()
    {
        return Exit::ToolFailed;
    }
    finish(&report.outcome, format, out, err)
}

/// Prints an outcome and returns its exit; a stream that cannot be written is
/// this tool's own failure.
fn finish(outcome: &Outcome, format: Format, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    match render::outcome(outcome, format, out, err) {
        Ok(()) => outcome.exit(),
        Err(_) => Exit::ToolFailed,
    }
}
