A folder held by its handle, and each file opened, made, renamed or removed relative to it, so that no path is looked up twice and a folder put in the place of one already opened is never reached.
A crate of the row `utils`, which depends on nothing of the workspace: `cache-disk` keeps its folders through it, and `tree-git` reads beneath a working tree's top through it. On Unix alone.

## Rules

- **`rustix` enters the workspace here and nowhere else,** so that every call to the system by a handle is in one crate. Held by MAP-006.
- **What is opened in a folder is opened through no link and without waiting for a pipe's other end, and `Folder::beneath` refuses a path any part of which is a link, as the system itself holds it,** so that a caller tells what opened by its handle, never by its path again. Held by [`tests/it/main.rs`](tests/it/main.rs).

## Commands

```sh
cargo nextest run -p ordy-handles  # each call, on folders that the tests make
```
