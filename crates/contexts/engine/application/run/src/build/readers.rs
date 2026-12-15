// SPDX-License-Identifier: MIT OR Apache-2.0
//! The readers of an engine: one pool of threads, each with the stack that the parser states its reading takes, made at the engine's first build and kept for every later one, on which every step of a build that reads files at once reads.

use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroUsize;
use std::sync::{Arc, OnceLock};

use ports::TreePath;
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};
use rayon::slice::ParallelSlice as _;
use rayon::{ThreadPool, ThreadPoolBuilder};

use super::threads::Threads;

/// Says that the system gave no thread to read on, in the words with which it refused the last one asked.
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

/// Holds the readers of an engine: a pool of threads, each with the stack that the parser states its reading takes, on which every step of a build that reads files at once reads, so that no step starts a thread of its own and no file is read on the thread that asks.
#[derive(Debug)]
pub(crate) struct Readers(ThreadPool);

impl Readers {
    /// Returns `threads` readers, each asked of the system with `stack` bytes of stack; where the system refuses one of them, one reader; and where it refuses that one too, its words.
    ///
    /// # Errors
    ///
    /// [`NoReader`], where the system gives no thread of `stack` bytes of stack.
    pub(crate) fn new(threads: Threads, stack: usize) -> Result<Self, NoReader> {
        Self::granted(threads, stack, &|_, _| true)
    }

    /// Returns what [`Readers::new`] returns, where `grants` says, of each thread in the order that the pool asks for them, from 0, and the bytes of the stack that it is asked with, whether the system gives it, before the system is asked: where it says no, the system is taken to refuse that thread.
    ///
    /// # Errors
    ///
    /// [`NoReader`], where no thread is given.
    pub(crate) fn granted(
        threads: Threads,
        stack: usize,
        grants: &dyn Fn(usize, usize) -> bool,
    ) -> Result<Self, NoReader> {
        let made = |count: usize| {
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
        made(threads.get())
            .or_else(|_| made(1))
            .map(Self)
            .map_err(|refused| NoReader(refused.to_string()))
    }

    /// Returns what `one` gives of each of `files`, by its path: each file is given to `one` once, on one of the readers and never on the thread that asks, a reader that met a long file passed by the others; what a file gives is kept by its path, and so is the same whichever reader read it and in whichever order.
    pub(crate) fn each<'t, R: Send>(
        &self,
        files: &[&'t TreePath],
        one: &(dyn Fn(&TreePath) -> R + Sync),
    ) -> BTreeMap<&'t TreePath, R> {
        self.0
            .install(|| files.par_iter().map(|path| (*path, one(path))).collect())
    }

    /// Returns what [`Readers::each`] returns, with the files read on `at_most` readers at once at most, each reading a run of them in their order.
    pub(crate) fn at_most<'t, R: Send>(
        &self,
        at_most: NonZeroUsize,
        files: &[&'t TreePath],
        one: &(dyn Fn(&TreePath) -> R + Sync),
    ) -> BTreeMap<&'t TreePath, R> {
        let run = files.len().div_ceil(at_most.get()).max(1);
        self.0.install(|| {
            files
                .par_chunks(run)
                .flat_map_iter(|files| files.iter().map(|path| (*path, one(path))))
                .collect()
        })
    }
}

/// Holds the readers of an engine, made the first time that a build asks for them and the same ever after, which the engine's clones share; or why the system gave none.
#[derive(Clone, Debug, Default)]
pub(crate) struct Pool(Arc<OnceLock<Result<Readers, NoReader>>>);

impl Pool {
    /// Returns the engine's readers: made, the first time that they are asked, as [`Readers::new`] makes `threads` of them with `stack` bytes of stack each, and those same readers at every later ask, whatever it gives.
    ///
    /// # Errors
    ///
    /// [`NoReader`], where the system gave no thread to read on.
    pub(crate) fn readers(&self, threads: Threads, stack: usize) -> Result<&Readers, &NoReader> {
        self.0.get_or_init(|| Readers::new(threads, stack)).as_ref()
    }
}

impl PartialEq for Pool {
    /// Returns true: the readers that an engine has made are no part of its sameness.
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Pool {}
