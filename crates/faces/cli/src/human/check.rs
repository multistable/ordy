// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a check in the native reading: the base and the configuration, the head's profile in a few lines, each new breach that the record names with its chain and its cause, how many more there are and of which rules, each finding of the declarations, each rule change, each rule's counts with the first of its owed breaches that no accept takes on, how many rules more are counted, and the exit's word (section 6 of `docs/spec/check.md`), made from the output alone.

use std::fmt::Write as _;

use formats::{
    Altered, DeclarationFinding, Edge, Finding, Outcome, Output, PROGRAM, Record, RuleChanges,
    RuleRecord, State, Verdict, plain,
};
use serde_json::Value;

/// How many characters of a commit's id the rendering shows.
const SHORT: usize = 12;

/// How many owed breaches of a rule that no accept takes on the rendering shows, at most.
const OWED: usize = 3;

/// Returns `many`, then `word`, or its plural, `words`, where `many` is not one.
pub(super) fn counted(many: u64, word: &str, words: &str) -> String {
    format!("{many} {}", if many == 1 { word } else { words })
}

/// Returns the first characters of a commit's id.
pub(super) fn short(commit: &str) -> String {
    plain(&commit.chars().take(SHORT).collect::<String>())
}

/// What a line says of a head that is the working tree, before its commit.
pub(super) const OVER: &str = "the working tree over ";

/// What a line says of a base read in a history that is cut.
pub(super) const CUT: &str = ", in a cut history";

/// Returns the base of a change: the revision `asked`, the remote's default branch where `from` says so, and its merge bases `commits`.
pub(super) fn against(asked: &str, from: formats::BaseFrom, commits: &[&str]) -> String {
    let from = match from {
        formats::BaseFrom::Default => ", the remote's default branch",
        formats::BaseFrom::Option => "",
    };
    let commits: Vec<String> = commits.iter().map(|commit| short(commit)).collect();
    format!(
        "against {}{from}, at {}",
        plain(asked),
        commits.join(" and ")
    )
}

/// Writes the commands that may follow `output` to `text`.
pub(super) fn following(text: &mut String, output: &Output) {
    for (place, next) in output.next_actions().iter().enumerate() {
        let lead = if place == 0 { "try   " } else { "      " };
        text.push_str(lead);
        text.push_str(&plain(&next.command));
        text.push('\n');
    }
}

/// Returns the first line: the base, where it came from, its merge bases, whether the history is cut, and the configuration read.
fn first(record: &Record) -> String {
    let base = record.base.as_ref().map_or_else(String::new, |base| {
        let commits: Vec<&str> = base.commits.iter().map(String::as_str).collect();
        let cut = if base.shallow { CUT } else { "" };
        format!("{}{cut}", against(&base.asked, base.from, &commits))
    });
    let configuration = record.configuration.as_ref().map_or_else(
        || "no configuration".to_owned(),
        |configured| match &configured.table {
            Some(table) => format!(
                "the configuration [{}] of {}",
                plain(table),
                plain(&configured.file)
            ),
            None => format!("the configuration {}", plain(&configured.file)),
        },
    );
    let over = if record.working { OVER } else { "" };
    format!(
        "checked {over}{} {base}, with {configuration}\n",
        short(&record.commit)
    )
}

/// Writes the head's profile in a few lines to `text`.
fn profiled(text: &mut String, record: &Record) {
    let Some(lines) = &record.profile else {
        return;
    };
    let largest = lines
        .cycles
        .largest
        .as_ref()
        .map_or(0, formats::Listed::total);
    // A `String` takes every write, so neither this nor the writes below can fail.
    let _ = writeln!(
        text,
        "  {}, {}; {}, the largest of {largest}; {} writing {}",
        counted(lines.files.source, "source file", "source files"),
        counted(lines.files.test, "test file", "test files"),
        counted(lines.cycles.count, "cycle at import", "cycles at import"),
        counted(lines.missing.statements, "statement", "statements"),
        counted(lines.missing.names, "missing import", "missing imports"),
    );
    let _ = writeln!(
        text,
        "  not read whole: {} not admitted, {} capped; {} left out",
        counted(lines.not_admitted.total(), "file", "files"),
        counted(lines.capped.total(), "file", "files"),
        counted(lines.environments.total(), "environment", "environments"),
    );
}

/// Writes one new breach to `text`: its verdict, its rule and its message, each hop of its chain on a line, the hops of its cause marked, the path that the repository's ignore rules ignore and the rule that ignores it, where it names one, where its rule is declared and why, where a file declares it, and its fix.
fn breach(text: &mut String, finding: &Finding) {
    let verdict = match finding.verdict {
        Verdict::PossiblyBroken => "POSSIBLY BROKEN",
        Verdict::Kept | Verdict::Broken | Verdict::NotJudged => "BROKEN",
    };
    let _ = writeln!(
        text,
        "{verdict} {}: {}",
        plain(&finding.code),
        plain(&finding.message)
    );
    let cause = finding.cause.as_deref().unwrap_or_default();
    for (place, hop) in finding.chain.iter().enumerate() {
        let line = hop.line.map_or_else(String::new, |line| format!(":{line}"));
        let edge = match hop.edge {
            Edge::Certain => "",
            Edge::Possible => ", possible",
        };
        let added = u64::try_from(place).is_ok_and(|place| cause.contains(&place));
        let added = if added { "  (added by the change)" } else { "" };
        let _ = writeln!(
            text,
            "  {}{line} imports {} ({}, {}{edge}){added}",
            plain(&hop.file),
            plain(&hop.imports),
            hop.when.name(),
            plain(&hop.mechanism),
        );
    }
    if let Some(ignored) = &finding.ignored_path {
        let _ = writeln!(
            text,
            "  ignored: {} by {}:{}",
            plain(&ignored.path),
            plain(&ignored.file),
            ignored.line,
        );
    }
    if let Some(declared) = &finding.declared {
        let (file, line) = (plain(&declared.file), declared.line);
        let _ = writeln!(text, "  declared: {file}:{line}");
        if let Some(why) = &finding.why {
            let _ = writeln!(text, "  why: {}", plain(why));
        }
    }
    if let Some(fix) = &finding.fix {
        let _ = writeln!(text, "  fix: {}", plain(fix));
    }
}

/// Writes to `text` how many new breaches `record` counts and does not name, where there are any, and of which rules: each named rule with a new breach that is not named, and how many are of rules that are not named.
fn rest(text: &mut String, record: &Record) {
    let more = record
        .findings
        .total()
        .saturating_sub(record.findings.count());
    if more == 0 {
        return;
    }
    let mut left = more;
    let mut of: Vec<String> = Vec::new();
    for rule in record.rules.items() {
        let findings = record.findings.items().iter();
        let named = findings.filter(|finding| finding.code == rule.id).count();
        let counted = rule.counts.map_or(0, |counts| counts.new.total());
        let unnamed = counted.saturating_sub(u64::try_from(named).unwrap_or(u64::MAX));
        if unnamed > 0 {
            of.push(format!("{unnamed} of {}", plain(&rule.id)));
            left = left.saturating_sub(unnamed);
        }
    }
    if left > 0 {
        of.push(format!("{left} of rules not named here"));
    }
    let _ = writeln!(
        text,
        "and {}, counted and not named: {}",
        counted(more, "more new breach", "more new breaches"),
        of.join(", "),
    );
}

/// Returns `, through` the package's `__init__` file that the chain of `finding` goes through between its two ends, with the mechanism of the hop that reaches it, where it goes through one; nothing otherwise.
fn through(finding: &Finding) -> String {
    let between = finding
        .chain
        .split_last()
        .map_or(&[][..], |(_, before)| before);
    let init = |path: &str| {
        matches!(
            path.rsplit('/').next(),
            Some("__init__.py" | "__init__.pyi")
        )
    };
    between
        .iter()
        .find(|hop| init(&hop.imports))
        .map_or_else(String::new, |hop| {
            format!(
                ", through {} ({})",
                plain(&hop.imports),
                plain(&hop.mechanism)
            )
        })
}

/// Writes to `text` the first owed breaches of `rule`, as `record` names them, that no accept takes on, [`OWED`] at most, each its message and the package's `__init__` file that its chain goes through; then how many more there are, and how many of them the line names. A rule whose owed breaches are each accepted, or that was not judged, gets no line.
fn owed(text: &mut String, record: &Record, rule: &RuleRecord) {
    let (Some(counts), None) = (&rule.counts, &rule.refused) else {
        return;
    };
    let unaccepted = counts
        .owed
        .total()
        .saturating_sub(rule.accepted.map_or(0, formats::Split::total));
    let mine = |finding: &&Finding| finding.code == rule.id && finding.state == State::Owed;
    let named: Vec<&Finding> = record
        .owed
        .iter()
        .flat_map(|owed| owed.items().iter().filter(mine))
        .collect();
    for finding in named.iter().take(OWED) {
        let message = plain(&finding.message);
        let message = message.strip_suffix('.').unwrap_or(&message);
        let _ = writeln!(text, "    owed: {message}{}", through(finding));
    }
    let shown = u64::try_from(named.len().min(OWED)).unwrap_or(u64::MAX);
    let more = unaccepted.saturating_sub(shown);
    if more == 0 {
        return;
    }
    let listed = u64::try_from(named.len())
        .unwrap_or(u64::MAX)
        .saturating_sub(shown);
    let tail = match listed.min(more) {
        0 => "counted and not named".to_owned(),
        all if all == more => "which the JSON line lists".to_owned(),
        some => format!("of which the JSON line lists {some}"),
    };
    let _ = if shown == 0 {
        writeln!(text, "    {more} owed that no accept takes on, {tail}")
    } else {
        writeln!(text, "    and {more} more owed, {tail}")
    };
}

/// Writes one rule's counts to `text`: the owed that its accepts take on among them, the first of those that none takes on, as `record` names them, and the imports that its exceptions mask, where it has any; with the missing imports that it leaves undecided.
fn counts(text: &mut String, record: &Record, rule: &RuleRecord) {
    let accepted = rule.accepted.as_ref().map_or_else(String::new, |accepted| {
        format!(" ({} accepted)", accepted.total())
    });
    let _ = match (&rule.counts, &rule.refused) {
        (_, Some(why)) => writeln!(text, "  {}: not judged: {}", plain(&rule.id), plain(why)),
        (Some(counts), None) => writeln!(
            text,
            "  {}: {} new, {} owed{accepted}, {} paid",
            plain(&rule.id),
            counts.new.total(),
            counts.owed.total(),
            counts.paid.total(),
        ),
        (None, None) => writeln!(text, "  {}", plain(&rule.id)),
    };
    owed(text, record, rule);
    if let (Some(masked), None) = (rule.masked, &rule.refused) {
        let _ = writeln!(
            text,
            "    {} masked by its exceptions",
            counted(masked, "import", "imports"),
        );
    }
    if let Some(undecided) = &rule.undecided {
        let _ = writeln!(
            text,
            "    {} left undecided: {} installed, {} caught, {} looked up in a module, {} into an extension module, {} by a file with no module name",
            counted(undecided.total, "missing import", "missing imports"),
            undecided.installed,
            undecided.caught,
            undecided.in_a_module,
            undecided.extension_module,
            undecided.no_module_name,
        );
    }
}

/// Writes to `text` how many rules `record` counts and does not name, where there are any, and what the record tells of them: that each is kept, or how many new and owed breaches they hold among them, and whether it tells that each was judged. It names first the rules with a new breach, then those not judged (4.6 of `docs/spec/check.md`): past a named rule judged with no new breach, no rule that it does not name has either.
fn unnamed(text: &mut String, record: &Record) {
    let rules = &record.rules;
    let more = counted(
        rules.total().saturating_sub(rules.count()),
        "more rule",
        "more rules",
    );
    if rules.total() <= rules.count() {
        return;
    }
    let named = |part: fn(formats::Counts) -> formats::Split| {
        let each = rules.items().iter().filter_map(|rule| rule.counts);
        each.map(|counts| part(counts).total()).sum::<u64>()
    };
    let new = record
        .findings
        .total()
        .saturating_sub(named(|counts| counts.new));
    let owed = record.owed.as_ref().map_or(0, formats::Shown::total);
    let owed = owed.saturating_sub(named(|counts| counts.owed));
    let last = rules.items().last();
    let judged = last.is_some_and(|rule| {
        rule.verdict != Verdict::NotJudged
            && rule.counts.is_some_and(|counts| counts.new.total() == 0)
    });
    let told = match (record.base.as_ref(), new, owed, judged) {
        (None, ..) => String::new(),
        (Some(_), 0, 0, true) => ": each kept".to_owned(),
        (Some(_), new, owed, true) => format!(": {new} new and {owed} owed breaches among them"),
        (Some(_), new, owed, false) => format!(
            ": {new} new and {owed} owed breaches among them, and which were judged is not told"
        ),
    };
    let _ = writeln!(text, "and {more}, counted and not named{told}");
}

/// Writes onto `text` a finding of the declarations: where the rule is declared and what was found, then each place that it relates, and then what to do.
fn misdeclared(text: &mut String, found: &DeclarationFinding) {
    let _ = writeln!(
        text,
        "{} at {}:{}\n  {}",
        plain(&found.says),
        plain(&found.declared.file),
        found.declared.line,
        plain(&found.message),
    );
    for related in &found.related {
        let _ = writeln!(
            text,
            "  related: {} at {}:{}",
            plain(&related.code),
            plain(&related.declared.file),
            related.declared.line,
        );
    }
    let _ = writeln!(text, "  fix: {}", plain(&found.fix));
}

/// Writes onto `text` what the change did to what the base's rule files declare: each rule change that the record names, its word, where it stands and what was altered, and how many more it counts; or, where a tree of the base did not read, that none is listed (3.12 of `docs/spec/check.md`).
fn altered(text: &mut String, changes: &RuleChanges) {
    if changes.unread {
        let _ = writeln!(
            text,
            "rule changes not listed: a rule file of the base does not read"
        );
        return;
    }
    for change in changes.changes.items() {
        let on = if change.says == Altered::Removed {
            " on the base"
        } else {
            ""
        };
        let _ = writeln!(
            text,
            "{} at {}:{}{on}\n  {}",
            change.says.name(),
            plain(&change.place.file),
            change.place.line,
            plain(&change.message),
        );
    }
    let shown = &changes.changes;
    let more = shown.total().saturating_sub(shown.count());
    if more > 0 {
        let _ = writeln!(
            text,
            "and {}, counted and not named",
            counted(more, "more rule change", "more rule changes"),
        );
    }
}

/// Returns why the check of `record` refuses the change, in the exit's words, where the record says that it refuses it, and `None` where it refuses nothing (5.1 of `docs/spec/check.md`). The record decides: the words name the first cause that the rules and the declarations that it names show, a held rule's new certain breach or its not being judged, a new possible breach of a rule that holds them too, or a declaration that names what is not in the codebase, and else say that a rule that it does not name refuses.
fn why(record: &Record) -> Option<&'static str> {
    if !record.refuses {
        return None;
    }
    let held = |rule: &&RuleRecord| rule.mode == formats::Mode::Hold;
    let new = |rule: &RuleRecord| rule.counts.map_or_default(|counts| counts.new);
    let rules = || record.rules.items().iter().filter(held);
    if rules().any(|rule| new(rule).certain > 0 || rule.verdict == Verdict::NotJudged) {
        return Some("a held rule has a new certain breach, or was not judged");
    }
    if rules().any(|rule| rule.holds_possible && new(rule).possible > 0) {
        return Some("a rule that holds possible breaches too has a new one");
    }
    if record.declarations.iter().any(|found| found.refuses) {
        return Some("a declared rule names what is not in the codebase");
    }
    Some("a rule that the record does not name refuses the change")
}

/// Returns the rendering of `output` when it is a check's record in the native reading, and `None` for any other output: the first line, the profile's lines, each new breach that it names, how many more there are and of which rules, each finding of the declarations, each rule change, each rule's counts with the first of its owed breaches that no accept takes on, how many rules more are counted and what the record tells of them, and the exit's word, `refused` and why where the record says that the run refuses the change and `--exit-zero` was not given, and `passed` otherwise; then the commands that may follow.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Result { args, result } = output.outcome() else {
        return None;
    };
    if output.command().strip_prefix(PROGRAM)?.trim_start() != "check" {
        return None;
    }
    let record = Record::read(&result.to_string()).ok()?;
    let mut text = first(&record);
    profiled(&mut text, &record);
    for finding in record
        .findings
        .items()
        .iter()
        .filter(|finding| finding.state == State::New)
    {
        breach(&mut text, finding);
    }
    rest(&mut text, &record);
    for found in &record.declarations {
        misdeclared(&mut text, found);
    }
    if let Some(changes) = &record.rule_changes {
        altered(&mut text, changes);
    }
    for rule in record.rules.items() {
        counts(&mut text, &record, rule);
    }
    unnamed(&mut text, &record);
    let zero = args.get("exit_zero").and_then(Value::as_bool) == Some(true);
    let _ = match why(&record) {
        Some(why) if !zero => writeln!(text, "refused: {why}"),
        Some(_) | None => writeln!(text, "passed"),
    };
    following(&mut text, output);
    Some(text)
}
