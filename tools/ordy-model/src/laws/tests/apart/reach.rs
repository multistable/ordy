// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a file's reach into the model is read: each `use` written out into its paths and resolved from the file's module, and each path into `rules`, `selector` or `graph` that is not one type taken by its own name.

/// The modules whose types alone the brute-force reading may take.
pub(super) const MODEL: [&str; 3] = ["rules", "selector", "graph"];

/// Returns the parts of `text` that commas split outside any braces.
fn parts(text: &str) -> Vec<&str> {
    let (mut parts, mut depth, mut from) = (Vec::new(), 0_u32, 0);
    for (at, character) in text.char_indices() {
        match character {
            '{' => depth += 1,
            '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(text.get(from..at).unwrap());
                from = at + 1;
            }
            _ => {}
        }
    }
    parts.push(text.get(from..).unwrap());
    parts
        .into_iter()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

/// Adds to `paths` each path that the `use` tree `tree` names under
/// `prefix`, its groups written out, with its alias where it has one.
pub(super) fn expand(
    tree: &str,
    prefix: &[String],
    paths: &mut Vec<(Vec<String>, Option<String>)>,
) {
    let segments = |text: &str| {
        text.split("::")
            .map(str::trim)
            .filter(|segment| !segment.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let mut path = prefix.to_vec();
    if let Some(open) = tree.find('{') {
        path.extend(segments(tree.get(..open).unwrap()));
        let inner = tree.get(open + 1..tree.rfind('}').unwrap()).unwrap();
        for part in parts(inner) {
            expand(part, &path, paths);
        }
    } else {
        let (named, alias) = tree
            .split_once(" as ")
            .map_or((tree, None), |(named, alias)| {
                (named, Some(alias.trim().to_owned()))
            });
        path.extend(segments(named));
        paths.push((path, alias));
    }
}

/// Returns `path`, written from the module `here`, as a path from the
/// crate's root: `crate`, `super` and `self` resolved.
pub(super) fn from_the_root(path: &[String], here: &[&str]) -> Vec<String> {
    let mut resolved: Vec<String> = here.iter().map(|&segment| segment.to_owned()).collect();
    let mut rest = path.iter().peekable();
    match rest.peek().map(|segment| segment.as_str()) {
        Some("crate") => {
            resolved.clear();
            rest.next();
        }
        Some("super" | "self") => {}
        Some(_) | None => return path.to_vec(),
    }
    for segment in rest {
        match segment.as_str() {
            "super" => {
                resolved.pop();
            }
            "self" if resolved.len() == here.len() => {}
            _ => resolved.push(segment.clone()),
        }
    }
    resolved
}

/// Returns each `use` statement of `text`, whole, and the text outside them.
pub(super) fn statements(text: &str) -> (Vec<String>, String) {
    let (mut uses, mut rest) = (Vec::new(), String::new());
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let trimmed = line.trim_start();
        let Some(tree) = trimmed
            .strip_prefix("use ")
            .or_else(|| trimmed.strip_prefix("pub use "))
            .or_else(|| trimmed.split_once(") use ").map(|(_, tree)| tree))
        else {
            rest.push_str(line);
            rest.push('\n');
            continue;
        };
        let mut statement = tree.to_owned();
        while !statement.trim_end().ends_with(';') {
            statement.push(' ');
            statement.push_str(lines.next().unwrap().trim());
        }
        uses.push(statement.trim_end().trim_end_matches(';').to_owned());
    }
    (uses, rest)
}

/// Returns the faults of the reach into the model of `text`, the module
/// `here`: each path of a `use` into `rules`, `selector` or `graph` that is
/// not one type taken by its own name, and each path into them that stands
/// outside a `use`.
pub(super) fn reaches_into_the_model(text: &str, here: &[&str]) -> Vec<String> {
    let (uses, rest) = statements(text);
    let mut faults = Vec::new();
    for statement in &uses {
        let mut paths = Vec::new();
        expand(statement, &[], &mut paths);
        for (path, alias) in paths {
            let resolved = from_the_root(&path, here);
            let into_the_model = resolved
                .first()
                .is_some_and(|module| MODEL.contains(&module.as_str()));
            let a_type = resolved.len() >= 2
                && resolved
                    .last()
                    .is_some_and(|name| name.starts_with(|c: char| c.is_ascii_uppercase()));
            if into_the_model && (!a_type || alias.is_some()) {
                faults.push(format!("use {statement}: {}", resolved.join("::")));
            }
        }
    }
    faults.extend(
        MODEL
            .iter()
            .filter(|module| rest.contains(&format!("{module}::")))
            .map(|module| format!("a path into `{module}` outside a use")),
    );
    faults
}
