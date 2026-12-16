// SPDX-License-Identifier: MIT OR Apache-2.0
//! The readers of an engine: one pool of threads, each with the stack that the parser states its reading takes, made the first time that a step reads files and kept for every later step and build, on which every step that reads files at once reads, and linking and the compatible reading run their pieces that depend on none of each other.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, OnceLock};

use ports::TreePath;
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};
use rayon::{ThreadPool, ThreadPoolBuilder};

use super::threads::Threads;

/// Says that the system gave no thread to read files on, in the words with which it refused the last one asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NoReader(String);

impl fmt::Display for NoReader {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the system gives no thread to read its files on: {}",
            self.0
        )
    }
}

/// Holds the readers of an engine: a pool of as many threads as it reads with, each with the stack that the parser states its reading takes, made the first time that a step has files to read, so that a run that reads no file makes none; every step that reads files at once reads on it, so that no step starts threads of its own and no file is read on the thread that asks.
#[derive(Debug)]
pub(crate) struct Readers {
    /// How many threads the pool holds.
    threads: Threads,
    /// The bytes of stack of each.
    stack: usize,
    /// The pool, once a step has made it, or why the system gave none.
    made: OnceLock<Result<ThreadPool, NoReader>>,
}

/// Returns a pool of `threads` threads, each asked of the system with `stack` bytes of stack, where `grants` says, of each in the order that the pool asks for them, from 0, and the bytes of stack that it is asked with, whether the system gives it, before the system is asked; where the system refuses one of them, a pool of one; where it refuses that one too, its words.
fn made(
    threads: Threads,
    stack: usize,
    grants: &dyn Fn(usize, usize) -> bool,
) -> Result<ThreadPool, NoReader> {
    let pool = |count: usize| {
        ThreadPoolBuilder::new()
            .num_threads(count)
            .spawn_handler(|thread| {
                if !grants(thread.index(), stack) {
                    return Err(std::io::Error::other("the thread is refused"));
                }
                std::thread::Builder::new()
                    .stack_size(stack)
                    .spawn(|| thread.run())
                    .map(drop)
            })
            .build()
    };
    pool(threads.get())
        .or_else(|_| pool(1))
        .map_err(|refused| NoReader(refused.to_string()))
}

impl Readers {
    /// Returns the readers of `threads` threads, each with `stack` bytes of stack, none of them asked of the system yet.
    pub(crate) const fn new(threads: Threads, stack: usize) -> Self {
        Self {
            threads,
            stack,
            made: OnceLock::new(),
        }
    }

    /// Returns the readers that [`Readers::new`] gives, their pool made now, where `grants` says, as `made` reads it, whether the system gives each thread.
    #[cfg(test)]
    pub(crate) fn granted(
        threads: Threads,
        stack: usize,
        grants: &dyn Fn(usize, usize) -> bool,
    ) -> Self {
        Self {
            threads,
            stack,
            made: OnceLock::from(made(threads, stack, grants)),
        }
    }

    /// Returns how many threads the readers are.
    pub(crate) const fn threads(&self) -> Threads {
        self.threads
    }

    /// Returns whether the pool has been asked of the system.
    #[cfg(test)]
    pub(crate) fn asked(&self) -> bool {
        self.made.get().is_some()
    }

    /// Returns what `one` gives of each of `files`, by its path: each file is given to `one` once, on one of the readers and never on the thread that asks, a reader that met a long file passed by the others; what a file gives is kept by its path, and so is the same whichever reader read it and in whichever order. The pool is made at the first call that has files to read.
    ///
    /// # Errors
    ///
    /// [`NoReader`], where the system gave no thread to read on, and nothing is read.
    pub(crate) fn each<'t, R: Send>(
        &self,
        files: &[&'t TreePath],
        one: &(dyn Fn(&TreePath) -> R + Sync),
    ) -> Result<BTreeMap<&'t TreePath, R>, NoReader> {
        if files.is_empty() {
            return Ok(BTreeMap::new());
        }
        let pool = self.pool().as_ref().map_err(NoReader::clone)?;
        Ok(pool.install(|| files.par_iter().map(|path| (*path, one(path))).collect()))
    }

    /// Returns the pool, made now where no step has made it yet, or why the system gave none.
    fn pool(&self) -> &Result<ThreadPool, NoReader> {
        self.made
            .get_or_init(|| made(self.threads, self.stack, &|_, _| true))
    }
}

impl graph::Spread for Readers {
    /// Returns how many threads the readers are: as many pieces as they run at once.
    fn width(&self) -> usize {
        self.threads.get()
    }

    /// Returns what `one` gives of each of `items`, in their order, each on one of the readers: of one item or none, on the thread that asks, with no pool made for it; and where the system gave no thread, each in turn on the thread that asks, since what each gives is the same on any thread.
    fn each<T: Sync, U: Send>(&self, items: &[T], one: &(dyn Fn(&T) -> U + Sync)) -> Vec<U> {
        if items.len() < 2 {
            return items.iter().map(one).collect();
        }
        match self.pool() {
            Ok(pool) => pool.install(|| items.par_iter().map(one).collect()),
            Err(_) => items.iter().map(one).collect(),
        }
    }
}

/// Holds the readers of an engine, which its clones share: made the first time that a build asks for them, and the same ever after.
#[derive(Clone, Debug, Default)]
pub(crate) struct Pool(Arc<OnceLock<Readers>>);

impl Pool {
    /// Returns the engine's readers: made, the first time that they are asked, as [`Readers::new`] makes `threads` of them with `stack` bytes of stack each, none asked of the system yet, and those same readers at every later ask, whatever it gives.
    pub(crate) fn readers(&self, threads: Threads, stack: usize) -> &Readers {
        self.0.get_or_init(|| Readers::new(threads, stack))
    }
}

impl PartialEq for Pool {
    /// Returns true: the readers that an engine has made are no part of its sameness.
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Pool {}
