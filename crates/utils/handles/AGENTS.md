A folder held by its handle, and each file opened, made, renamed or removed relative to it, through no link and without waiting.
A crate of the row `utils`, which depends on nothing of the workspace: `cache-disk` keeps its folders through it, and `tree-git` reads beneath a working tree's top through it. On Unix alone.

## Rules

- **`rustix` enters the workspace here and nowhere else,** so that every call to the system by a handle is in one crate. Held by MAP-006.
- **What is opened in a folder is opened through no link and without waiting for a pipe's other end, and `Folder::beneath` refuses a path any part of which is a link, as the system itself holds it,** so that a caller tells what opened by its handle, never by its path again. Held by [`tests/it/main.rs`](tests/it/main.rs).
- **`Folder::beneath` opens only where the kernel holds that no part of a path is a link: Linux's `openat2`, and on a Mac `O_NOFOLLOW_ANY` from Darwin 20, macOS 11, read once from the kernel's release;** an older Mac ignores the flag and would follow the link, so there it refuses as unsupported. Held by [`src/tests.rs`](src/tests.rs), for the reading of the release.

## Commands

```sh
cargo nextest run -p ordy-handles  # each call, on folders that the tests make
```
