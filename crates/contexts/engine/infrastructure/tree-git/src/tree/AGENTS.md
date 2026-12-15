A repository and its working tree.

## Rules

- **The working tree's files are the index's paths that stand on disk, with the untracked paths that no exclude rule of the repository's own ignores,** as [`working.rs`](working.rs) says beside what git lists; a folder's rules that cannot be read refuse the listing, as [`rules.rs`](rules.rs) says with their bound. Held by [`working.rs`](../../tests/it/working.rs), [`rules.rs`](../../tests/it/rules.rs) and [`bound.rs`](../../tests/it/place/bound.rs).
- **A plain file is a link where the repository's own `core.symlinks` is false and the index holds its path as one,** as git takes it, so that a repository lists alike on every system. Held by [`links/`](../../tests/it/links/mod.rs).
- **Every path that a tree lists is one that it reads,** as [`working.rs`](working.rs) and [`disk.rs`](disk.rs) say. Held by [`names.rs`](../../tests/it/names.rs) and the suite's `assert_refuses`.
- **A tree is one reading, shared by threads,** as `GitTree` and [`disk.rs`](disk.rs) say. Held by [`reading.rs`](../../tests/it/reading.rs) and [`working.rs`](../../tests/it/working.rs).
- **Nothing is read through a link, beneath a nested repository or in a repository's own folder;** `Disk::nested` alone decides which folder is nested, by the index and by what [`nested.rs`](nested.rs) tells of its `.git`. Held by [`nested.rs`](../../tests/it/nested.rs) and [`own/`](../../tests/it/own/mod.rs).
- **What is no repository's top is refused by what to give,** as the errors of `Repository::open` say. Held by [`repository.rs`](../../tests/it/repository.rs) and [`dot_git.rs`](../../tests/it/dot_git.rs).
- **A file of the repository's own folders that is opened for a tree is its own only by a way that starts at a folder of the repository's and never leaves it,** so that an answer is the repository's alone, as [`place.rs`](place.rs) says. Held by [`place/`](../../tests/it/place/mod.rs), [`own/`](../../tests/it/own/mod.rs), [`stated.rs`](../../tests/it/stated.rs) and [`configuration.rs`](../../tests/it/configuration.rs).
- **Every repository is opened in one way, whoever owns it, and a refusal holds of a file's text only a path that the index tracks and the one word that names an object format,** as `opening`, `in_no_words_of_a_file`, `elsewhere` and `other_format` say. Held by [`own/`](../../tests/it/own/mod.rs).
- **What a working tree does not read is said in `working.rs`:** sparse paths, the assume-unchanged bit, filters. Held by the tests named for the first two; nothing yet for a filter.
- **A token is the id that git gives a file's bytes on disk,** and decides only whether a file changed. Held by `the_working_tree_gives_its_tokens_as_asked_and_each_is_the_id_that_git_gives_the_bytes`.
