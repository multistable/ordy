The core context: it answers questions about one graph.
Its layers stand from `application` down to `domain`, and what each may depend on is stated in [`crates/map.toml`](../../map.toml).

## Rules

- **What a build tool's keys and files mean is said in the adapter that reads a project's file, and nowhere else in the context: no trait of `ports`, nothing of `domain` and nothing of `application` names a build tool or a file of one,** so that a tool is read otherwise, or another tool is read, in one crate, and each root that a file states is judged in one place, by the graph. Held by nothing yet.
- **A tree's graph is kept under the key of everything that linking reads, and taken only where the key is the same:** the context, the snapshot's layout, the facts' codec, the extractor, linking's and the reader's numbers, the lazy mode, the roots given and, where a check reads a part of the codebase, the folders of its root packages, under a part's extent; every entry that the tree lists; the content id of each file whose bytes linking reads, which a stamp settled since the keeping run gives without the bytes; and the repository's own ignore rules that the missing imports are read against, as the tree's `rules_read` gives them: the bytes of the rules outside its folders, and the path and token of each folder's `.gitignore` that the listing read, whether the tree lists it or its own rules leave it out; so that a graph taken is the one that linking again would give; a working tree's last graph is also taken where its key differs only by the content ids of files whose facts linking reads alike, as graph 2.89 says. Held by `the_last_graph_is_taken_again_after_an_edit_that_linking_reads_alike_and_linked_anew_after_any_other`, the tests of `kept_graph`, `kept_stamps`, `the_context_moves_with_each_input_of_linking_that_is_not_the_tree`, `the_context_moves_with_the_files_that_the_build_reads`, `the_key_moves_with_each_entry_what_stands_there_each_content_id_and_the_ignore_rules`, `a_check_takes_the_graph_that_a_profile_keeps_and_a_profile_never_takes_a_check_s`, `a_check_and_a_profile_that_alternate_read_no_file_whose_bytes_did_not_change` and `a_check_whose_whole_build_is_refused_falls_back_to_its_packages_and_keeps_what_it_does_not_read` in `run`, `the_caches_on_disk_keep_a_graph_for_the_next_run`, and `a_warm_check_after_an_unlisted_gitignore_changes_answers_as_a_cold_one` and `a_warm_check_after_an_unlisted_gitignore_is_removed_answers_as_a_cold_one` in `ordy`; nothing yet for bytes changed under a stamp that did not change, on a file system that keeps no true time of change, as for the pack.

## Map

<!-- begin generated map -->
- [`application/`](application/AGENTS.md): what applies the domain's decisions, talks to ports and spells the answers.
- [`infrastructure/`](infrastructure/AGENTS.md): the driven side: what implements a trait of ports, one adapter for each supplier's crate or thing outside the process, and its only way in.
- [`ports/`](ports/AGENTS.md): the traits that application calls and infrastructure implements, with an in-memory form of each.
- [`domain/`](domain/AGENTS.md): the pure core: no file, no clock, no thread, no environment.
<!-- end generated map -->

## Language

Owns:

- **tree of files**: the files of a codebase at one revision, each named by its path from the top, `Tree`.
- **revision**: which state of the files a tree of files is: a fixed one, which a history holds under an id, or the working tree, `Revision`.
- **working tree**: the files as they stand in a folder, with work that no history holds.
- **tree entry**: one path of a tree of files and what stands there, a file, a link or a nested tree, `Entry`.
- **link**: a symbolic link, named with its target as the link holds it; no adapter reads one through. The reading of a tree through its links, from which a codebase is read, is `read_through`, from a tree's entries alone: it gives a `ReadThrough`, each file that stands as a `Standing`, with the path of the file whose bytes it holds, and each link that is left out at a path as a `LeftOut`, with why (`NotThrough`), or it refuses entries that are no tree's (`NotATree`).
- **nested tree**: another repository's tree of files at a path, as a submodule is: named, and never entered.
- **token**: what stands for a file's bytes, so that a file whose token is known is not read again, `Token`.
- **changed**: said of a path that two trees of files both hold, where what stands there differs, or where one marks the file as executable and the other does not, `Changes`.
- **executable**: said of a file that a tree of files marks as one that may be run, the one bit of a file's mode that a history keeps, `Tree::executable`; a stamp's mode is the disk's, whole.
- **move**: a file of one tree of files that stands at another path of a later one, with how that is known, `Moved`.
- **first parents**: the walk back from a revision along each one's first parent, each giving the files that it added or changed, `Revisions::first_parents`, and where it ended, `Walked`: with nothing further, where the history cannot be read further here, or where its caller broke it.
- **in-memory form**: the implementation of a trait of `ports` that holds in memory what a test states, `MemoryTree`, `MemoryParser`, `MemoryProjects`, `MemoryRecordings` and `MemoryCaches`.
- **tree's place**: where a tree of files stands on the machine, its repository's folder and its own, which names its cache, `Place`.
- **stamp**: what the system says of a file, or of a folder, without its bytes: its size, the times of its last change of bytes and of record, its device, record and mode, `Stamp`; trusted only once settled, `SETTLED` before the start of the run that kept it, and not after that of the run that asks.
- **cache**: what earlier runs kept of a tree's facts at its place, read by stamp and by content id, `Cache`, given by `Caches`, of its graph, and of what its folders listed: it changes a run's cost and never its answer.
- **memory of folders**: what each folder of a tree listed, with the folder's own stamp, kept by one run for the next of its place; a tree takes it by `Tree::recall` and gives it by `Tree::memory`, and a cache gives and keeps it as bytes by `Caches::folders` and `Caches::keep_folders`.
- **kept graph**: the graph that the last run of a tree's place kept, with what it read, under a key, `GraphKey`: the extractor and the context, every input of linking that is not the tree, and the extent, every file or a part (`Extent`); for a fixed revision, the graph kept under its repository and the id of its files, of which the `REVISIONS_KEPT` read most recently are kept.
- **id of the files**: the id under which a history holds a fixed revision's files, `Tree::files_id`: two revisions with one id hold the same files, so a graph kept under it is every revision's that holds them; a file of a fixed revision is stamped by the id under which the history holds its bytes, `Stamp::held`.
- **kept**: said of a file's facts that a run gives its cache for the next run, `Kept`, and of what its write did, `Stored`.
- **pack**: the file that holds what a run kept of one tree, its head sealed whole and each file's facts alone, in `cache-disk`.
- **parser**: what the engine asks for a file's facts: it reads one file's bytes into them, under one extractor, `Parser`.
- **reader of projects' files**: what the engine asks for what a project's `pyproject.toml` states of its roots: it reads the file's bytes, with the paths of the tree's files and what stands beside the file, into a reading, `Projects`, under its number, `reader`; `ProjectFiles` of `project-files` implements it.
- **reader of recordings**: what the engine asks for a recording of a run, from a file that a caller names: the file's stamp, and the impact's recording read from it whole, with the deprecated version that the file states where it states one, `RecordingFile`, under its number, `reader`, `Recordings`; `RecordingFiles` of `recordings-files` implements it, and a cache keeps the recording laid out beside a tree's facts, `Caches::recording` and `Caches::keep_recording`, never one of a deprecated version.
- **beside**: said of a file or a link that stands in a project's own folder with its `pyproject.toml`, by its name, `Beside`: a link is one that is left out there; one read through is what stands there.
- **reading**: what a project's file states of its roots, as the reader of projects' files gives it, `Reading`: the roots that it states (`Roots`), each with the path judged for it (`StatedRoot`), which the graph judges and the reader never does, nothing that is read (`Nothing`), a form that is not read, with which thing makes it one (`NotRead`), or an invalid file, with why (`Invalid`).
- **document**: a configuration as the reader of projects' files gives it, `Projects::document`: a `Table` of the crate `declarations`, each `Entry` with its line and its `Value`, which that crate reads into `Declarations`, the rules declared and the default rules declined.

Never says: commit, blob or rename, which are git's and stay inside its adapter.
