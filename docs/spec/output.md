# The output

What every command of `ordy` prints, and what a program that reads it may rely on. This page states version 1 of the format. Section 10 names what holds each statement.

## 1. The one line

1. Every call of `ordy` prints exactly one JSON object, its **output**, on one **line** of standard output, ended by one line feed. The program does not ask what its output is attached to: it prints the same line to a terminal as to a pipe. Section 7 gives the one other **form**, which a person asks for.
2. A call that is not answered with what was asked is answered with a line too: a **refusal**. A **setting** is a variable of the environment that the program reads, with the values that it takes. An unknown command, an unknown option and a setting with a value that is not understood are each a refusal, never text of another form.
3. The line is written in UTF-8, with no space between tokens, and its fields in the order of section 2. A reader reads each field by its name; the order and the spacing are not promised.
4. When the line is printed, nothing else is written to standard output. In this version nothing is written to standard error either, but for one note that `ordy impact` writes there before its line, whether it answers or is refused, a warning that the recording that it reads is of a deprecated version, which names the release that removes that version (6.4 of [`impact.md`](impact.md)); the note is one line, and writes the recording's name as the line writes a caller's text. A later release may write other notes there, such as a warning that a command, an option or a field is to be removed, and a program never reads standard error for a value.

A result:

```json
{"format_version":1,"ok":true,"command":"ordy describe","args":{},"result":{"tree":{"leaves":[{"path":"describe","description":"Describe the command tree, or one leaf of it."},{"path":"profile","description":"Count what the graph of a folder's files holds, as they stand or at a revision of its history: its files of each kind, the roots it was read under, what its statements name outside it, its cycles at import, and what was not read whole; with `--snapshot`, write the graph to a file as well."},{"path":"why","description":"Prove whether one set of files can load another: the shortest chain of imports from the first set to the second, certain where certain edges make it, each hop with its hop word, its mechanism and its line where its edge keeps one; or no chain, where none joins them."},{"path":"reach","description":"List every file and external package that a set of files can load, each certain where certain edges reach it and possible otherwise, so that nothing that the code could load is missed."},{"path":"dependents","description":"List every file that can load a set of files or external packages, each certain where certain edges reach the set from it and possible otherwise, so that nothing that could load it is missed."},{"path":"impact","description":"Decide which tests a change owes, each with the chain that says why, which files pull the most tests, and which changed files no test reaches: narrowed to those tests where a fresh recording of a run explains every path that the change touches, else every test, with each ground; and write the decision and the tests to run where `--out` asks."},{"path":"check","description":"Check a change: hold the default rules, and the rules that the repository declares, on the graph of its head and of its base, and exit 4 where a held rule has a new certain breach; or, with `--compat`, check import-linter's contracts as import-linter judges them."},{"path":"init","description":"Write the first configuration of a repository that declares no rule: a unit for each folder and module of the first level of its package tree that holds two or more, each closed, with `reads` and `publishes` as wide as its import statements need today, so that every rule is kept and the next dependency that the code does not have is a new breach. No file is written over, and nothing is written where a configuration declares something."},{"path":"rules migrate","description":"Write import-linter's contracts as ordy's rules, each as the rules that keep its verdict, in the configuration at the top where it declares nothing and in a local file beside the folders that a rule judges, with each ignored import as an exception or an accept; and say what was not written as it stood, all of it in the file that `--out` names. No file is written over, and nothing is written where a configuration declares something."},{"path":"rules freeze","description":"Write the rules that the repository declares as one flat file of import-linter's contracts, in its INI form, at the path that `--out` names: on what `ordy rules migrate` writes, the contracts that it read; on other rules, each that has a flat form, written as a contract; and say each rule left out, widened or narrowed, with why. Some differences are not said, and import-linter may refuse the file, so check it with `lint-imports`. The program's default rules, `decline` and `[impact]` are not frozen. No file is written over."}],"options":[{"name":"--human","description":"Print the rendering for a person in place of the one line."},{"name":"--help","description":"Describe the command that the command line names, and do not run it."},{"name":"--version","description":"Give the program's version, and run no command."}]}},"next_actions":[{"command":"ordy describe describe","description":"Describe `describe`: its template, its parameters and its refusals."},{"command":"ordy describe profile","description":"Describe `profile`: its template, its parameters and its refusals."},{"command":"ordy describe why","description":"Describe `why`: its template, its parameters and its refusals."},{"command":"ordy describe reach","description":"Describe `reach`: its template, its parameters and its refusals."},{"command":"ordy describe dependents","description":"Describe `dependents`: its template, its parameters and its refusals."},{"command":"ordy describe impact","description":"Describe `impact`: its template, its parameters and its refusals."},{"command":"ordy describe check","description":"Describe `check`: its template, its parameters and its refusals."},{"command":"ordy describe init","description":"Describe `init`: its template, its parameters and its refusals."},{"command":"ordy describe rules migrate","description":"Describe `rules migrate`: its template, its parameters and its refusals."},{"command":"ordy describe rules freeze","description":"Describe `rules freeze`: its template, its parameters and its refusals."}]}
```

A refusal:

```json
{"format_version":1,"ok":false,"command":"ordy describe","args":{"name":"nope"},"error":{"code":"not_found","reason":"unknown_name","message":"No leaf of the tree has the path that was asked about.","details":{"name":"nope"}},"fix":"Ask about a path of the tree: the next actions describe the nearest leaf and list every leaf.","next_actions":[{"command":"ordy describe why","description":"Describe `why`, the leaf nearest to what was asked."},{"command":"ordy describe init","description":"Describe `init`, the leaf nearest to what was asked."},{"command":"ordy describe profile","description":"Describe `profile`, the leaf nearest to what was asked."},{"command":"ordy describe","description":"List every leaf of the tree, and the options that every command takes."}]}
```

## 2. The fields

| Field | Type | Present | Meaning |
|---|---|---|---|
| `format_version` | whole number | always | The version of this format: `1`. Section 3. |
| `ok` | boolean | always | `true` when the command ran, and `false` when the line is a refusal. It says nothing else: what the command found is in `result`. |
| `command` | text | always | The program's name and the path of the leaf that answered, such as `ordy describe`. When no leaf answered, the program's name and the words that were read as a path; for the program's version (5.5), the program's name alone. |
| `args` | object | when `ok` is `true`; in a refusal, when a leaf read its arguments | The arguments the leaf ran with, by name, and `{}` when it was given none, as it is for the program's version (5.5). A refusal for `unknown_command` or `unknown_option` has no `args`, since no leaf read any. |
| `result` | any JSON value | when `ok` is `true` | What the leaf returns, of the form that its description declares (section 6); for the program's version, the object of 5.5. |
| `error` | object | when `ok` is `false` | The refusal: `code`, `reason`, `message` and `details`, below. |
| `fix` | text | when `ok` is `false` | What to do, as an instruction. It never repeats `message`. |
| `next_actions` | list | always | Commands that may follow, the most useful first. The list may be empty. |

The parts of `error`:

| Field | Type | Meaning |
|---|---|---|
| `code` | text | The **code** of the refusal: its class, one of the six of section 5. It sets the exit class. A program branches on it. |
| `reason` | text | The **reason** of the refusal: its own name in the registry of section 5, in lower case with underscores. A program branches on it. |
| `message` | text | What happened, in a full sentence, for a reader. A program never reads it for a value. |
| `details` | object | Every value that varies, under the keys that the reason declares. |

Each of `next_actions` is a **next action**, an object with two fields:

| Field | Type | Meaning |
|---|---|---|
| `command` | text | A command that runs as it is written. It begins with `ordy `, holds no placeholder, and is made from the tree and from what the program found, never from the caller's own words (8.5). |
| `description` | text | What the command does, in a sentence (6.7). |

A text is never empty. A line whose `ok` is `true` carries `result` and neither `error` nor `fix`; a line whose `ok` is `false` carries `error` and `fix` and no `result`.

## 3. The format's version, and a reader's two duties

1. Every line carries its **format version**, `format_version`, a whole number. It is `1`. The committed schema of the line carries the same number in its file name, `crates/formats/schemas/output.v1.json`, and in the format that it states as its `$id`, `output.v1`. A reader reads it in its plain spelling alone, digits with no sign, fraction or exponent, so a line that writes it `1.0` or `1e0` is not of version 1, and neither is one that gives the text `"1"`. The schema states the version as a number, which JSON Schema compares by its value, so a line that writes it `1.0` meets the schema: meeting the schema is necessary and not sufficient, and the plain spelling is the reader's rule alone.
2. **A reader ignores a field that it does not know.** A later release may add a field to the line, to `error`, to a next action, to a result or to a description, and adding one never raises the number.
3. **A reader refuses a line whose `format_version` it does not know,** and reads no other field of it. A line that nests deeper than 8.6 allows is refused for its depth first, whatever its version, since a reader may be unable to read so deep a line at all. The number is raised only for a change that a reader of the older one would misread: a field removed or renamed; a field given another type or another constant value; a field that is always present made optional; a value removed from those that a field takes, or one added to a set that 3.4 declares closed; a text allowed a form that it did not have, such as a shorter length or another pattern; a value allowed a kind that it could not be, beside such kinds as the result and the refusal, or a constraint that it must meet removed, each kind judged as itself wherever it stands among the others; a format that a reader reads no longer published, whatever file it moves to, which is no break once the change declares its removal as `docs/versioning.md` says; or a field given another meaning. A version that no release has published has no reader, and no change raises it: before the first release none has been, and after it a next version is not until a release publishes it.
4. The set of reasons may grow. A reader that meets a reason it does not know still has the `code`, the `fix` and the exit class. The six codes and the seven exit classes are closed.

## 4. The exit classes

The exit status of the process gives the **exit class** of the outcome, so that a script branches without reading the line.

| Exit | Class | Meaning |
|---|---|---|
| `0` | success | The command ran. |
| `1` | generic | A failure that no other class describes. The program also exits `1`, with one note on standard error, when the system refuses the write of its output, as it does to a pipe whose reader has gone. A stream that was closed, or that cannot be written to, when the program started is not detected: the program then writes nothing, and exits with the line's own class. |
| `2` | usage | The command was called in a form that it does not take. |
| `3` | not found | What the command was asked about does not exist. |
| `4` | refused | What was asked is not allowed as things stand. |
| `6` | invalid input | A file or a value that the command was given does not have the form that it reads. |
| `7` | transient | The command could not finish, and the same call may succeed later. |

1. The number `5` is not used.
2. A refusal exits with the class of its `code`. In this version's tree a result exits `0`, save that of `check`: in its native reading it exits `4` where a held rule has a new certain breach or was not judged (5.1 of [`check.md`](check.md)), and in the compatible reading `1` where a contract is not kept or an id is given twice, as import-linter exits (5.2 of [`compat.md`](compat.md)); with `--exit-zero` it exits `0` (5.2 of [`check.md`](check.md)).
3. In this version the commands of the tree give `0`, `1`, `2`, `3`, `4` and `6`. The class `7` is stated so that its number never changes; no command gives it yet.

## 5. The registry of codes and reasons

The registry is data: `crates/formats/registry.v1.json` holds the exit classes, the codes and the reasons, written from the code by `cargo xtask gen`, and `crates/formats/schemas/registry.v1.json` is its schema, written with it.

The codes, each with the exit class it sets:

| Code | Exit | Meaning |
|---|---|---|
| `generic` | `1` | A failure that no other code describes. |
| `usage` | `2` | The command was called in a form that it does not take. |
| `not_found` | `3` | What the command was asked about does not exist. |
| `refused` | `4` | What was asked is not allowed as things stand. |
| `invalid_input` | `6` | A file or a value that the command was given does not have the form that it reads. |
| `transient` | `7` | The command could not finish, and the same call may succeed later. |

The reasons:

| Reason | Code | Given when | Keys of `details` |
|---|---|---|---|
| `unknown_command` | `usage` | the first words of the **command line**, the words after the program's name, spell no path of the tree | `command` |
| `unknown_option` | `usage` | a word of the command line that begins with `-`, and is longer than that one character, is not an option that the command takes | `option` |
| `unknown_name` | `not_found` | `describe` is asked about a path that no leaf has | `name` |
| `invalid_setting` | `usage` | the variable `ORDY_OUTPUT` holds a value that is neither `json` nor `human`; the value is carried with each byte that is no UTF-8 written as `\x` and its two hexadecimal digits, and each backslash as two, so that no two values read alike | `setting`, `value`, `expected` |
| `invalid_word` | `usage` | a word of the command line is not text: its bytes are not UTF-8 (5.6) | `place` |
| `unknown_folder` | `not_found` | `profile` is asked about a path that names no folder (1.5 of [`profile.md`](profile.md)) | `folder` |
| `no_repository` | `not_found` | `profile` is asked about a folder, or a question (section 4 of [`questions.md`](questions.md)) asked in one, that is in no repository (1.7 of [`profile.md`](profile.md)) | `folder` |
| `inside_repository` | `invalid_input` | `profile` is asked about a folder that lies inside a repository and is not its top, or a question is asked in one that cannot be placed under the top that the system gives | `folder`, `top` |
| `bare_repository` | `invalid_input` | `profile` is asked about a repository with no working tree, or a folder inside one, or a question is asked in one | `folder` |
| `unreadable_folder` | `generic` | the folder that `profile` is asked about, or that a question is asked in, or what it holds, cannot be read | `folder`, `why` |
| `not_a_tree` | `generic` | the tree of the folder that `profile` is asked about, or of the repository that a question asks, lists entries that are no tree's: a path twice, or a path beneath a path at which an entry stands (1.8 of [`profile.md`](profile.md)) | `folder`, `path`, `why` |
| `unbuilt_graph` | `generic` | the graph of the files that `profile` or a question read cannot be built, or their roots cannot be found (1.19 of [`graph.md`](graph.md)), or a check would not keep a rule that `init` drafts on it (3.5 of [`init.md`](init.md)), a fault of the program and none of the files | `folder`, `why` |
| `invalid_option_use` | `usage` | an option of a leaf's own, a switch among them, is given twice, one that takes a value is given with none (1.3 of [`questions.md`](questions.md)), one is given in a reading that does not take it (1.3 of [`check.md`](check.md)), or `--out` of `rules freeze` names a file of a form that it does not write, `format`, or a file outside the repository, `outside` (7.7 of [`migrate.md`](migrate.md)) | `option`, `why` |
| `missing_option` | `usage` | a command line lacks a part that its leaf asks for (4.4 of [`questions.md`](questions.md), 7.7 of [`migrate.md`](migrate.md)) | `option` |
| `invalid_point` | `invalid_input` | the value of `--when` is no point (4.2 of [`questions.md`](questions.md)) | `option`, `value` |
| `invalid_selector` | `invalid_input` | a selector that a question is given does not read, or names the member in hand (4.1 of [`questions.md`](questions.md)), or the value of `impact`'s `--test` is no one path (4.3 of [`impact.md`](impact.md)) | `option`, `at`, `why` |
| `names_nothing` | `invalid_input` | a name in a set that a question is asked with names nothing of the graph (4.5 of [`questions.md`](questions.md)), or no test of the head stands at the path that `impact`'s `--test` gives (4.3 of [`impact.md`](impact.md)), its `selector` and its `name` then that path | `option`, `selector`, `name` |
| `no_such_revision` | `not_found` | the revision that `profile` is asked at, that `why`, `reach` or `dependents` is given by `--at`, or that `check` or `impact` is given by `--at` or `--base`, names no revision of the repository's history, which is whole, or the head that `check` or `impact` reads names no commit (1.10 of [`profile.md`](profile.md), 4.6 of [`questions.md`](questions.md), 2.2 and 2.5 of [`check.md`](check.md)) | `folder`, `revision`, `option` |
| `shallow_history` | `not_found` | such a revision names no revision of the repository's history, which is cut, as a shallow clone's is, so that the revision may stand before the cut; or the base and the head that `check` or `impact` reads meet before the cut (1.10 of [`profile.md`](profile.md), 4.6 of [`questions.md`](questions.md), 2.5 and 2.6 of [`check.md`](check.md)) | `folder`, `revision`, `option` |
| `missing_objects` | `generic` | the repository's history holds such a revision, and the repository does not hold every object beneath it, as a clone made with a filter does not (1.10 of [`profile.md`](profile.md), 4.6 of [`questions.md`](questions.md)) | `folder`, `revision`, `path`, `option` |
| `invalid_path` | `invalid_input` | such a revision records a path that the program refuses to read, since some checkout of git refuses it (1.79 of [`graph.md`](graph.md), 1.10 of [`profile.md`](profile.md), 4.6 of [`questions.md`](questions.md)) | `folder`, `revision`, `path`, `why`, `option` |
| `no_default_base` | `not_found` | `check` or `impact` is given no `--base`, and the history records no default branch for its remote (2.4 of [`check.md`](check.md)) | `folder`, `remote` |
| `no_merge_base` | `not_found` | the base that `check` or `impact` is given and its head share no commit, and the history is whole (2.6 of [`check.md`](check.md)) | `folder`, `revision`, `option` |
| `no_contract_file` | `not_found` | `check` or `rules migrate` finds no file of import-linter's contracts at the top of the repository: none of `setup.cfg`, `.importlinter` and `pyproject.toml` holds them, or the file that `--config` names is not there or holds none (2.1 of [`compat.md`](compat.md)) | `folder`, `file` |
| `invalid_contract_file` | `invalid_input` | the file of contracts that `check` or `rules migrate` reads does not read as import-linter reads it, or names a root package that the graph lacks (2.2 to 2.5 of [`compat.md`](compat.md)) | `file`, `why` |
| `two_configurations` | `invalid_input` | the top of the repository that `check`, `impact`, `init`, `rules migrate` or `rules freeze` reads holds both an `ordy.toml` and a `[tool.ordy]` table in its `pyproject.toml` (3.3 of [`check.md`](check.md)) | `folder` |
| `invalid_configuration` | `invalid_input` | the file that may hold the configuration that `check`, `impact`, `init`, `rules migrate` or `rules freeze` reads, `ordy.toml` or the top's `pyproject.toml`, does not read as TOML, holds `tool.ordy` or `impact` in another shape than a table, holds a fault of section 5 of [`documents.md`](documents.md) other than an unknown key, a policy that 7.8 of [`impact.md`](impact.md) refuses, a `suite` that names no test of the head, or, for each of them but `impact`, an entry's `tests` that names none, is a link that the tree leaves out, or, `ordy.toml`, is a folder (3.4, 3.5 and 3.8 to 3.10 of [`check.md`](check.md)); for `rules migrate` and `init`, with what each would write in its place (5.2 of [`migrate.md`](migrate.md), 4.4 of [`init.md`](init.md)) | `file`, `why`, and `line`, where the fault stands at one |
| `unknown_key` | `invalid_input` | the configuration that `check`, `impact`, `init`, `rules migrate` or `rules freeze` reads holds a key that this version does not know, at its top, in a rule's table or in `impact`, the first in the order in which the file writes the keys (section 5 of [`documents.md`](documents.md), 3.5 of [`check.md`](check.md), 7.8 of [`impact.md`](impact.md)) | `file`, `key`, `nearest`, `line` |
| `unread_change` | `invalid_input` | a file that the change that `check` judges touches, by its bytes or by the module name that the base gives it, is not read whole, and a held rule could judge it: for the default rules, it has a module name on the head (4.3 of [`check.md`](check.md)) | `folder`, `files`, `count`, `truncated` |
| `unwritable_output` | `generic` | the files that `--out` of `impact` asks for cannot be written in the folder that it names; an earlier list of tests there is taken away, or emptied in place where it cannot be, and stays as it was only where the system lets it be neither (1.6 of [`impact.md`](impact.md)); or a file that `rules migrate` writes, or its `--out` names, cannot be written, is one that git ignores, so that no commit carries it, changed while the command ran, or has beside it the `.partial` file of a stopped run, and everything that it wrote before is taken away or put back, or else named in `why` (5.2 and 5.4 of [`migrate.md`](migrate.md)), and so for the file that `init` writes (4.4, 4.7 and 4.8 of [`init.md`](init.md)); or the file that `rules freeze` makes cannot be made (7.8 there); or the file that `--snapshot` of `profile` names cannot be made or written, or has beside it the `.partial` file of a stopped run, and nothing is left there (1.11 of [`profile.md`](profile.md)); and, for `rules migrate`, `init`, `rules freeze` and `--snapshot` of `profile`, a file made on a filesystem that makes no hard links, as FAT or exFAT, since such a file is put at its path as a hard link to the one written beside it (5.4 of [`migrate.md`](migrate.md)) | `folder`, `why` |
| `outside_suite` | `invalid_input` | a test of the head stands at the path that `impact`'s `--test` gives, and the policy's `suite` leaves it out, so that no change owes it (4.3 of [`impact.md`](impact.md)) | `option`, `selector`, `suite` |
| `already_declared` | `refused` | `rules migrate` or `init` finds a configuration at the top, or a local file beneath it, that declares something (5.2 of [`migrate.md`](migrate.md), 4.2 of [`init.md`](init.md)) | `file`, `line`, `key` |
| `output_exists` | `refused` | a file stands where `rules migrate` would make one, or at its `--out`, or, for it and for `init`, a link at `ordy.toml` or at the `pyproject.toml` that holds the configuration (5.2 and 5.5 of [`migrate.md`](migrate.md), 4.4 of [`init.md`](init.md)); or at the `--out` of `rules freeze` (7.8 there); or anything at the path that `--snapshot` of `profile` names (1.11 of [`profile.md`](profile.md)) | `file` |
| `no_configuration` | `not_found` | `rules freeze` finds no configuration that declares a rule or a unit, at the top of the repository or in a local file beneath it (7.7 of [`migrate.md`](migrate.md)) | `folder` |
| `nothing_to_freeze` | `not_found` | `rules freeze` finds declarations that hold no rule that a contract of import-linter says, so that the file would hold no contract, every rule being left out (7.7 of [`migrate.md`](migrate.md)) | `folder` |

How a command line's words are read, which decides the reason:

1. A word that begins with `-` and is longer than that one character is an **option**. Every command takes `--human`, `--help` and `--version`, anywhere on the command line. A leaf may take options of its own, each with one value: the word after it, or the text after `=` in `--name=value`; or a **switch**, which takes none, is given as its name alone, and is carried in `args` as `true`. The leaf's description lists them under `parameters`, a switch as a boolean; an option that the leaf does not take is still `unknown_option`, and so is a switch given with `=`. Every other word is positional, and an empty word is ignored.
2. The longest path of the tree that the first positional words spell names the leaf, and the words after it are the leaf's own. With no positional word the leaf is `describe`.
3. A command line is refused for the first of these that holds: `invalid_word`, then `unknown_command`, then `unknown_option`, then `invalid_setting`, then the leaf's own refusals.
4. `details.command` of `unknown_command` holds the first positional words, as many as the longest path of the tree has: one, in this tree.
5. A command line that gives `--version`, and that none of `invalid_word`, `unknown_command`, `unknown_option` and `invalid_setting` refuses (the first four of 5.3), runs no leaf and returns the program's version: the line's `command` is `ordy`, its `args` are `{}`, and its `result` is one object whose `version` holds the version as text, such as `0.1.0`. The version is the one that the program's own manifest states. `--version` is read before `--help`, and the one next action lists the tree.
6. The words and the value of `ORDY_OUTPUT` are read as the process gives them, and no byte of them is replaced. A command line with a word that is not text, its bytes not UTF-8, is refused `invalid_word` before any leaf reads a word, so that no word names another folder or name than its bytes do: `details.place` is the first such word's place, counted from 1 after the program's name; the line's `command` is `ordy` and the path of the leaf that the words before it name, or `ordy` alone where they name none; and it carries no `args`. Every leaf lists the reason, since a command line to any leaf can meet it.
7. A folder that a command is asked about, or a path that a file of the tree names, that the system refuses as too long, a name of it or the whole of it, is refused in the system's words as one that cannot be read, `unreadable_folder` for the folder, whatever stands there: the program cannot tell what does. An option that names a path is answered as its own page says, since none is asked of the system as a folder: `--out`, a folder that `impact` makes or a file that `rules migrate` or `rules freeze` makes, is refused `unwritable_output` (1.6 of [`impact.md`](impact.md), 5.5 and 7.8 of [`migrate.md`](migrate.md)); `--config`, a file of the repository that is asked of the disk only once its folder lists it, is a file that is not there, `no_contract_file` (2.1 of [`compat.md`](compat.md)); `--test`, a name of the graph, names nothing, `names_nothing` (4.3 of [`impact.md`](impact.md)); and `--recording` does not read, the ground `unrecorded` (6.6 of [`impact.md`](impact.md)). So a name that one system holds and another refuses as too long may be answered differently by system: a name of 200 characters U+0085, 400 bytes, which macOS looks up and Linux refuses, is `unknown_folder` on macOS where nothing stands there, and `unreadable_folder` on Linux. A walk of the folders by their handles, which no path passes the limit of, would answer such a name alike; this version does not walk so. A `.git` that is a link to a name too long refuses its folder so, where git takes the link for no repository and answers by what stands above. A folder given from where the command runs is read by its path from the system's root, as on any other; only where the system refuses that path as too long, as for a short path from a folder deep in the limit, is it read as it was given, from where the command runs.

The next actions of each refusal:

| Reason | Next actions |
|---|---|
| `unknown_command`, `unknown_name` | the description of each of the nearest leaves, at most three, the nearest first; then the list of every leaf |
| `unknown_option`, `unknown_folder`, `no_repository`, `bare_repository`, `unreadable_folder`, `not_a_tree`, `unbuilt_graph`, `invalid_option_use`, `missing_option`, `invalid_point`, `invalid_selector`, `no_such_revision`, `shallow_history`, `missing_objects`, `invalid_path`, `no_merge_base`, `no_contract_file`, `invalid_contract_file`, `two_configurations`, `invalid_configuration`, `unknown_key`, `unread_change`, `unwritable_output`, `already_declared`, `output_exists`, `nothing_to_freeze` | the description of the leaf that the command line named; then the list of every leaf |
| `no_configuration` | where the folder is the current one, `ordy init`, which drafts its first rules ([`init.md`](init.md)), and `ordy rules migrate`, which writes the rules of import-linter's contracts (7.7 of [`migrate.md`](migrate.md)); then the description of the leaf; then the list of every leaf |
| `no_default_base` | the same leaf against each branch of the remote named `main`, `master` or `dev` that the history holds, as `ordy check --base` and the branch's name, where 8.5 lets a command line carry it (2.4 of [`check.md`](check.md)); then the description of the leaf; then the list of every leaf |
| `names_nothing` | the same question with the name that names nothing replaced in its set by each of the graph's nearest files, or packages, at most three, the nearest first, where the name is one path that is no glob, or one package (5.5 of [`questions.md`](questions.md)), and for `impact` of each of the nearest tests (4.3 of [`impact.md`](impact.md)); then the description of the leaf; then the list of every leaf |
| `inside_repository` | for `profile`, the profile of the repository's top, `ordy profile` and `details.top`, where the system resolved the top (8.5) and it is written whole and holds only letters and digits of ASCII, `/`, `.`, `_` and `-`, with no part that opens with `-`; then the description of the leaf; then the list of every leaf |
| `invalid_setting` | none: the mend is in the caller's environment, and `fix` says it |
| `invalid_word` | the list of every leaf |
| `outside_suite` | the same leaf of each of the tests of the suite nearest to the test asked about, at most three, the nearest first, where 8.5 lets a command line carry it (4.3 of [`impact.md`](impact.md)); then the description of the leaf; then the list of every leaf |

The nearest leaf is the one whose path is the fewest single-character insertions, removals and replacements from what was asked; leaves equally near keep the order of the tree.

## 6. What `describe` returns

`ordy describe` returns the tree. `ordy describe <name>` returns the leaf whose path is `<name>`; the words of a path may be given apart. The result is a **description**: one object whose one key names what it describes.

The **tree**, under `tree`:

| Field | Type | Meaning |
|---|---|---|
| `leaves` | list | Every leaf of the tree, each with its `path` and its `description`, in the order of the tree. |
| `options` | list | The options that every command takes, each with its `name` and its `description`. |

A **leaf**, under `leaf`:

| Field | Type | Meaning |
|---|---|---|
| `path` | text | The leaf's path in the tree: lower-case words of letters, digits and hyphens, one space apart. |
| `description` | text | What the leaf does, in a sentence (6.7). |
| `template` | text | The call, with each parameter written `<name>` and each optional part in square brackets. |
| `parameters` | object | The JSON Schema of the leaf's `args`. |
| `result` | object | The JSON Schema of the leaf's `result`. |
| `examples` | list of text | Commands that run as they are written. |
| `effect` | text | The leaf's **effect**: what it does to what it works on, `read`, `write` or `destructive`. |
| `errors` | list | The refusals that a command line to this leaf can meet, each with its `reason`, its `code`, its `exit_class` and its `fix`. |

1. The tree of this version holds ten leaves, `describe`, `profile`, `why`, `reach`, `dependents`, `impact`, `check`, `init`, `rules migrate` and `rules freeze`, in that order, each of whose effect is `read` but those of `profile`, since `--snapshot` writes the graph's file (1.11 of [`profile.md`](profile.md)), of `impact`, since `--out` writes the decision's files (1.6 of [`impact.md`](impact.md)), of `init`, which writes a repository's first configuration (section 4 of [`init.md`](init.md)), of `rules migrate`, which writes the rules of import-linter's contracts (section 5 of [`migrate.md`](migrate.md)), and of `rules freeze`, which writes a file of import-linter's contracts (section 7 there), each of which is `write`.
2. `<path> --help` returns what `ordy describe <path>` returns, and `ordy --help` what `ordy describe` returns: the line says `"command":"ordy describe"` in each case, and the leaf that the command line named does not run.
3. The bare program, `ordy`, returns what `ordy describe` returns.
4. The result of `describe` is valid against `crates/formats/schemas/description.v1.json`, which is also the `result` that its own description declares. The whole line is valid against `crates/formats/schemas/output.v1.json`.
5. After the tree, the next actions describe each leaf. After a leaf, the next action lists the tree.
6. Every reason that a leaf lists in `errors` is one that a command line to that leaf provokes, and a leaf lists every reason that such a command line can meet.
7. The `description` of a leaf, of an option and of a next action says what the thing does as an order, in one sentence: `Describe the command tree, or one leaf of it.` This is the rule for whoever writes one, and no promise to a reader, since the wording of a description is not covered (section 9). It does not speak of the `description` keyword of a JSON Schema, which a leaf's `parameters` and `result` hold.

## 7. The rendering for a person

1. A person asks for a **rendering** in place of the line with the option `--human`, or with the variable `ORDY_OUTPUT` set to `human`. `ORDY_OUTPUT=json`, an empty value and no value all ask for the line. The option wins over the variable.
2. Any other value of the variable is refused as `invalid_setting`, with the option or without it, so that a misspelt setting is never read as the default.
3. The rendering is made from the output alone: it shows no fact that the line lacks. A result is rendered on standard output, and a refusal on standard error. The exit class is the line's.
4. The rendering sends a terminal no control character: each one is written as its escape, as in the line (section 8).
5. **The rendering is not covered.** Its layout and its wording may change in any release. A program reads the line.

## 8. The bounds of a line

1. The line holds exactly one line feed, its last byte.
2. Inside a string, `"`, `\` and the characters U+0000 to U+001F are escaped as JSON asks. So are the characters that could end a line for some reader or steer a terminal, each written as `\u` and four lower-case hexadecimal digits: U+007F to U+009F, U+2028, U+2029, and the bidirectional controls U+061C, U+200E, U+200F, U+202A to U+202E and U+2066 to U+2069. Every other character is written as it is.
3. A text that the caller gave is carried no longer than its first 128 characters, and a text that was cut is followed by `…`. This holds in `command`, in `args` and in `details`. A name longer than 128 characters is the path of no leaf. The cap applies to what echoes the caller's input, never to the program's own words: a detail whose words quote a text of a file, a word of a selector or the two readings of a selector whose operators stand side by side, as the `why` of `invalid_configuration` and of `invalid_selector` do, cuts each text that it quotes to its first 48 characters, as 5.1 of [`documents.md`](documents.md) says, and carries its words whole.
4. A refusal's line holds at most 4,096 bytes, its line feed among them, each counted as the line writes it, a `\u` escape of 8.2 being six bytes. No refusal is printed longer, whatever its texts hold: where its line would be, its texts give way as 8.7 says, then its lists as 8.8 says, each step only as far as the line needs, and nothing else (8.9).
5. No next action carries a word of the caller's. A folder that a next action names is one that the program found, as the system gives it: the top of a repository is its folder with every link resolved, and never the folder as the caller spelled it. Where the system cannot resolve the top, as where its resolved path passes the system's limit, no next action names it, as none names a top with a space; `details.top` still gives it, as it was found.
6. A line's **depth**, the levels of objects and lists that it nests with its own object counted, is 64 at most, and a reader may refuse a deeper one.
7. The texts give way first, each step cutting every text of its kind to the same number of characters, then to half as many, down to none, where `…` alone stands for the text. First the texts of `args`, which echo the caller's words, cut to 64 characters, then 32, and so on; a switch stays `true`. Then, halved together, at each step the same: each text of `details` that the caller, the tree or the system gave, the names of a list of 8.8 among them, and the words of `command` after the program's name where it names no leaf, as in `unknown_command`, each cut to 64 characters, half the 128 of 8.3, then 32, and so on; and each text that a detail's words quote cut to 24, half the 48 of 8.3, then 12, and so on, those words whole.
8. Then a list gives way from its tail: first the files that `unread_change` names in `details.files`, down to the first, `details.truncated` then `true` (4.3 of [`check.md`](check.md)); then the next actions, from the last. A next action is kept whole or left out, never cut, since a command cut would run another; how many a line carries is not promised (section 9).
9. Nothing else gives way: `command` where it names a leaf or the program's name alone, the code, the reason, the message, the fix, each detail that is the program's own words or a number, and each next action that the line keeps. These are the program's own words, each of a bounded length, and every reason's refusal holds its bound once each text of 8.7 is `…` and each list of 8.8 is at its least, so no input keeps a refusal's line past it.

## 9. What is not promised

- The rendering for a person (section 7).
- The wording of any `message`, `fix` or `description`. A program branches on `code`, on `reason` and on the keys of `details`.
- The order of the fields in the line, and of the keys in any object.
- That an object holds only the fields this page lists: fields are added (section 3).
- How many next actions a line carries.
- That standard error is empty where 1.4 names no note: a later release may write other notes there (1.4).
- That a result always exits `0`: a later command may give a result with another class, and its description will say which.
- The Rust crates that make the line. The promise is the line, its schemas and the registry.

## 10. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.4, 4.3, and that the status of the process is the line's class | `crates/hosts/ordy/tests/it/process.rs`; for the classes `1` and `6`, which `profile` alone gives, `crates/faces/cli/tests/it/profile.rs` |
| that the line is the same to a terminal as to a pipe (1.1) | the code alone: no crate asks what a stream is attached to |
| 1.2 | `crates/hosts/ordy/tests/it/process.rs`, and the goldens of the refusals under `crates/faces/cli/tests/it/goldens/` |
| 1.3, section 2, 4.2 | `crates/formats/src/output/tests/line.rs`, which writes each kind of line and checks it against `output.v1.json`; `crates/formats/src/output/tests/read.rs`, for a field read by its name |
| the two example lines of section 1 | `crates/faces/cli/tests/it/goldens.rs` |
| that a result of `check` exits `4` in its native reading where a held rule has a new certain breach or was not judged, `1` in the compatible reading where a contract is not kept or an id is given twice, and `0` with `--exit-zero` (4.2, 4.3) | `crates/faces/cli/tests/it/check.rs`, on its goldens; `crates/faces/cli/src/check/tests.rs`; `crates/hosts/ordy/tests/it/checked/first_hour.rs`, for the process's exit `4` |
| 3.1 | `crates/formats/src/output/tests/schema.rs`, for the number in each file's name and the format that each schema states; `crates/formats/src/output/tests/read.rs`, for the plain spelling and each spelling that is not, and for a line that writes the version `1.0`, which meets `output.v1.json` and which the reader refuses |
| what a reader does (3.2 to 3.4) | `crates/formats/src/output/tests/read.rs` |
| that a field can be added to any object (3.2) | `crates/formats/src/output/tests/line.rs` and `crates/formats/src/output/tests/schema.rs` |
| when the number is raised (3.2, 3.3) | `crates/formats/src/output/tests/breaks.rs`, which plants each kind but the last in the committed schema of an output, and an added field and an `enum` that no set of 3.4 closes grown, which raise nothing, and holds the closed sets to 3.4; `cargo xtask gen` refuses each such change to a schema, judged against the base's, and writes nothing, and `cargo xtask verify` judges the committed schemas that a change touches against the base's once the base holds a release entry, each by the format that its `$id` states, wherever it stands; each judges only a format that the newest release publishes (`tools/xtask/tests/verify/gen/schemas/published.rs`); and `verify` judges every golden output of the command line against the schemas at the newest release's tag (`OUT-003`); for another meaning, no test: it is the rule for whoever changes the format |
| section 4's table, 4.1, the codes and the reasons of section 5 with their keys | `crates/formats/src/output/tests/registry.rs` |
| that `why`, `reach` and `dependents` meet the four reasons of a revision of section 5, `no_such_revision`, `shallow_history`, `missing_objects` and `invalid_path`, with `--at` | `crates/faces/cli/tests/it/meets.rs`, over a stand-in; `crates/hosts/ordy/tests/it/lines.rs`, over the program on prepared repositories |
| the exit `1` of a write that the system refuses, and the two streams that are not detected (section 4) | `crates/hosts/ordy/tests/it/process.rs` |
| that the registry's file and its schema are what the code states, and that the registry meets its schema (section 5) | `crates/formats/src/output/tests/schema.rs` |
| the program's version (5.5) | `crates/faces/cli/src/answer/tests.rs`, for the line; `crates/faces/cli/src/line/tests.rs`, for the option anywhere on the command line; `crates/hosts/ordy/tests/it/process.rs`, for the version that the program's manifest states |
| when each reason is given, and how a command line's words are read (5.1, 5.2, 5.4, 5.6) | `crates/faces/cli/src/line/tests.rs`; for a switch, `crates/faces/cli/src/check/tests.rs`, and its `true` in `args` in the goldens of `crates/faces/cli/tests/it/check.rs`; for `invalid_word` and a value of `ORDY_OUTPUT` that is not text, `crates/faces/cli/src/answer/tests.rs`, and `crates/hosts/ordy/tests/it/profile.rs` for the program's own process; for `unknown_name`, `crates/faces/cli/src/describe/tests.rs`; for `invalid_setting`, `crates/faces/cli/src/answer/tests.rs`; for `unknown_folder` and the reasons after it, `crates/faces/cli/src/profile/tests.rs` and `crates/contexts/engine/application/run/src/spell/tests.rs`; for which refusal of a tree each is, `crates/contexts/engine/application/run/src/engine/tests/refused.rs` |
| a path that the system refuses as too long, and a folder given from where the command runs (5.7) | `crates/contexts/engine/infrastructure/tree-git/tests/it/repository.rs`, for a name of 300 letters, one of 400 bytes and a whole path of more than 4,096 bytes, and a repository past the limit through a wide name that stands, read by a short way and refused by its whole path; the check of `crates/contexts/engine/ports/ports-suite/src/tree/folders.rs` that every adapter of a working tree passes, a name past the disk's limit refused as unreadable; `crates/contexts/engine/infrastructure/tree-git/tests/it/configuration.rs`, for a `config` that a link names past the limit and one whose way passes it as a whole; `crates/contexts/engine/infrastructure/tree-git/tests/it/own/index.rs` and `place/way.rs`, for an index and an `info/exclude` whose way passes it through a wide name; `crates/contexts/engine/infrastructure/tree-git/tests/it/dot_git.rs`, for a `.git` that is a link to a name of 300 letters and a `.git` file that names a folder of 300 letters; `crates/contexts/engine/infrastructure/recordings-files/tests/it/read.rs`, for a recording; and, by the program, `crates/hosts/ordy/tests/it/profile/limit.rs`, for each command's folder, `--config`, `--test`, `--recording` and `--out`, and a folder given from a working folder from which its whole path passes the limit; `crates/hosts/ordy/tests/it/profile/given.rs`, for a folder given from where the program runs, a repository's own folder asked from its top and from inside it, and one beneath a `.git` that cannot be read; `crates/contexts/engine/infrastructure/tree-git/tests/it/repository.rs`, for a folder that is not absolute, read from where the process stood when it was opened |
| the order of the refusals (5.3) | `crates/faces/cli/src/line/tests.rs`, for the path before the option; `crates/faces/cli/src/answer/tests.rs`, for the command line before the setting and the setting before the leaf |
| the next actions of each refusal (section 5) | `crates/faces/cli/src/line/tests.rs`, `crates/faces/cli/src/describe/tests.rs`, `crates/faces/cli/src/answer/tests.rs` and `crates/faces/cli/src/profile/tests.rs`, the last for the profile of a repository's top; `crates/faces/cli/tests/it/freeze.rs`, for `no_configuration` |
| the nearest leaf (section 5) | `crates/faces/cli/src/tree/tests.rs` |
| section 6's tables | `crates/formats/src/output/tests/schema.rs` and `crates/faces/cli/src/describe/tests.rs` |
| 6.1, 6.4, 6.6 | `crates/faces/cli/tests/it/census.rs`, each of whose checks finds a leaf made wrong in `crates/faces/cli/tests/it/planted.rs`; `crates/faces/cli/src/describe/tests.rs` |
| 6.2 | `crates/faces/cli/src/answer/tests.rs` and `crates/faces/cli/tests/it/census.rs` |
| 6.3, 6.5 | `crates/faces/cli/tests/it/goldens.rs` and `crates/faces/cli/src/describe/tests.rs` |
| 6.7 | `crates/faces/cli/src/describe/tests.rs`, which writes out the description of the leaf and of each option; `crates/faces/cli/src/tree/tests.rs`, for each next action; for a description that a later command brings, no test: it is the rule for whoever writes one |
| 7.1, 7.2 | `crates/faces/cli/src/answer/tests.rs` |
| 7.3 | `crates/faces/cli/src/human/tests.rs`, for the fields, and for a profile, whose lines are made from its result alone; `crates/faces/cli/src/answer/tests.rs` and `crates/hosts/ordy/tests/it/process.rs`, for the stream and the exit |
| 7.4 | `crates/faces/cli/src/human/tests.rs` |
| 8.1, 8.4, 8.7 to 8.9 | `crates/formats/src/output/tests/bound.rs`: for 8.4, a line of 4,096 bytes and one of a byte more, counted as the line writes it, and every reason's refusal whatever its texts hold, with the program's own words whole (8.9); for 8.7, the texts of `args`, then those of `details` and the texts that a detail's words quote, halved at the same step, each only as far as the line needs, and `command` only where it names no leaf; for 8.8, the list of `unread_change` once every text is cut, the next actions whole, then the list at its first name and the next actions, each whole; `crates/contexts/engine/domain/declarations/tests/it/why.rs`, for the texts that a fault's or a selector's words quote, cut as far as a step asks; `crates/faces/cli/tests/it/census.rs`, for lines of every leaf made long and of characters that the line escapes; for `unknown_folder`, `crates/faces/cli/tests/it/profile.rs`; for the program's own process, `every_text_of_the_caller_s_gives_way_so_that_a_refusal_keeps_its_bound`, in `crates/hosts/ordy/tests/it/questions/unread.rs`, `a_group_that_decline_names_is_quoted_and_the_line_keeps_its_bound`, in `crates/hosts/ordy/tests/it/checked/declared/refused.rs`, and `an_unread_change_of_long_paths_names_each_cut_as_far_as_the_bound_needs`, in `crates/hosts/ordy/tests/it/checked.rs` |
| 8.2 | `crates/formats/src/output/tests/line.rs` |
| 8.3 | `crates/formats/src/output/tests/bound.rs`, for the cut; `crates/faces/cli/src/line/tests.rs`, `crates/faces/cli/src/describe/tests.rs`, `crates/faces/cli/src/answer/tests.rs` and `crates/faces/cli/src/profile/tests.rs`; for a refusal that the application makes, `crates/contexts/engine/application/run/src/spell/tests.rs`; for the program's own words whole and the quoted text cut, `what_to_write_is_printed_whole_however_long_the_text_quoted`, `an_impact_selector_s_word_is_cut_and_the_words_around_it_are_whole` and `operators_side_by_side_are_refused_with_each_reading_cut`, in `crates/hosts/ordy/tests/it/checked/declared/refused.rs`, for a forbid's set and `[impact]`'s `suite`; `a_selector_that_a_question_cannot_read_is_refused_in_the_program_s_words_whole`, in `crates/hosts/ordy/tests/it/questions.rs`; and `a_selector_that_a_question_or_impact_cannot_read_is_cut_within_the_line_s_bound`, in `crates/hosts/ordy/tests/it/questions/unread.rs`, for `ordy why` and `ordy impact --test` |
| 8.5 | `crates/faces/cli/tests/it/census.rs` and `crates/faces/cli/src/tree/tests.rs`; for the top of a repository reached through a link, and one whose resolved path passes the system's limit, `crates/hosts/ordy/tests/it/profile.rs`; for a top that the system could not resolve, `crates/contexts/engine/application/run/src/spell/tests.rs` and `crates/faces/cli/src/profile/tests.rs` |
| 8.6 | `crates/formats/src/output/tests/read.rs`, for a reader; `crates/faces/cli/tests/it/census.rs`, for every line that the program prints |
