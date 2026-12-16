The program `ordy`: it composes the command tree with the process's command line and variables, writes the one output, and holds no logic.
A crate of the row `hosts`. It depends on `cli`, `run`, `parse-ruff`, `project-files`, `tree-git` and `cache-disk` of the workspace, and in its tests on `formats` and `toml`. Its example `history` is the tree's own check, as the row hub says.

## Rules

- **`src/main.rs` composes the engine, `run::Building` over the working trees of `tree-git`, the parser of `parse-ruff`, the reader of projects' files of `project-files` and the caches of `cache-disk`, in the folder that `cache_disk::folder` finds from `ORDY_CACHE_DIR`, `XDG_CACHE_HOME`, `LOCALAPPDATA` and `HOME`, on as many threads as the machine runs at once, fewer where `ORDY_THREADS` asks for fewer as `run::Threads::of` reads it, which the working trees list on too, and calls `cli::answer` with the tree of `cli::tree` over that engine, the words after the program's name and the value of `ORDY_OUTPUT`, each as the process gives it, and its own version, and nothing else,** so that the program is the command tree and holds no rule of its own: it writes the text that comes back to the stream that the answer names, and exits with the answer's status.
- **Its tests hold the process, which the census of `cli` does not:** the one line with its exit status, the rendering on each stream, the variable, the version that its manifest states, a write that the system refuses, a stream that was closed when the program started, the profile of a repository's working tree that `git` made, read by the engine that it composes, which no file of the user whom the process's variables name changes, a word that is not text, refused, each project's file read for its roots and listed with its own roots, each external package marked where it is of the standard library, a tree read through its links, alike where each link is a plain file, the same line on as many threads as asked, the questions asked of a repository from its top and a folder below it, the same line whatever its cache holds, a range's head kept or not, and on a second worktree that starts from the first's cache, each recorded tree checked in the compatible reading as import-linter 2.15 answered it, a change checked on clones that `git` made, the first minute's second layer, what a change can reach, and every example and every refusing line that a leaf states, run as written over a tree that `git` made. Held by the files of `tests/it/`.

## Commands

```sh
cargo nextest run -p ordy  # the process: its streams, its exit status and its answers
```

## Pointers

- [`../AGENTS.md`](../AGENTS.md), the row's rules
- [`../../faces/cli/AGENTS.md`](../../faces/cli/AGENTS.md), the command tree that it composes
