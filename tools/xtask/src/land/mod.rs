// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges a pull request and lands it on `main`, squashed at the head that was judged: `cargo xtask land`.
//!
//! `cargo xtask land --check <number>` judges and merges nothing, and
//! `cargo xtask land <number>` judges and then merges what nothing holds.
//! The answer is one value, which [`judge::answer`] gives from what
//! GitHub answers ([`github::read`]); only `land` without `--check` carries
//! it out, by one squash that names the head that was judged
//! ([`github::squash`]), so that a push between the reading and the merge
//! lands nothing. GitHub is reached through the program `gh` alone, on the
//! one [`System`](crate::system::System), under whatever token the
//! environment gives it: `land` mints no token and reads no key.
//!
//! The judge is `main`'s: `land` runs only as the build of a checkout
//! whose code is `main`'s tip, and reads the check and the code owners at
//! that tip from git, never from the working tree ([`checkout`]), so that
//! no branch judges itself.
//!
//! The exits are the tool's: `0` landed, or with `--check` may land, with
//! the squashed commit's message on standard output; `1` held, each reason
//! a finding of [`OWN`] on standard output, in the order below; `2` a tool
//! failed.
//!
//! What holds a pull request, each a reason of its own, and what is read of
//! GitHub's answers for it:
//!
//! | Reason | Read |
//! |---|---|
//! | 1. it is not open, is a draft, is to merge into another branch than `main`, or was opened by neither the project's bot nor the code owner | `state`, `merged`, `draft`, `base.ref`, `user.login` and `user.id` of the pull request, and the code owner ([`owners`]); one that is not open is held by that alone |
//! | 2. its head is not the commit that was judged | `head.sha`; the list of its commits ends at that head, and holds as many as the pull request counts |
//! | 3. the check of `.github/rules.toml` at `main`'s tip did not succeed on that head, by that file's app | the head's check suites of that app alone, filtered on GitHub's side so that no other app's suite is read, and among them the check run of that name with the highest `databaseId`: `COMPLETED` and `SUCCESS` |
//! | 4. the branch does not hold `main`'s tip | `behindBy` of `main` compared with the head |
//! | 5. the description's `## Review` holds no record line, or a line whose findings are not all answered | [`review`], from the form that `REVIEW.md` gives |
//! | 6. a review thread is unresolved, or the code owner's latest review that approves or asks for changes asks for changes, at any head | `isResolved` of every thread, and the reviews ([`owners`]) |
//! | 7. a held path changes, and the description's `## Review` holds a record line of no commit of the pull request, no `first` or `second` line, or a last line of another head | [`held`], from the record lines that [`review`] reads in the form, and the pull request's commits |
//! | 8. the title is no conventional one, `type(scope): summary` | [`title`] |
//! | 9. the description's `## Task` holds no text, which is the squashed commit's body | the description's section, as [`description`] reads it |
//! | 10. git's own parser reads from the squashed commit's message other trailers than those that `land` wrote | the message, read back by `git interpret-trailers --parse` ([`github::read_back`]) |
//!
//! Where GitHub does not give what a reason needs: the list of the changed
//! files is not read at a commit, so a push while `--check` reads can mix
//! two heads, and the merge, which names the head, then refuses; GitHub
//! lists at most 250 commits and 3,000 files of a pull request, and a pull
//! request beyond either is held, since what is not listed cannot be read;
//! the merge names the head and not `main`'s tip, so a commit that reaches
//! `main` in the seconds between the reading and the merge is not in the
//! branch; and no endpoint says who owns a path ([`owners`]).
//!
//! The squashed commit's message is [`message::composed`]: the title and
//! ` (#<number>)`, then the text of the description's `## Task`, then each
//! `Test-Change`, `Known-Finding` and `Guides-Ack` trailer of the branch's
//! own commits, merges excluded, once, then each distinct `Co-Authored-By`
//! line of those commits, and nothing else. The trailers are read by git's
//! own parser, from the messages written under the target directory.
//!
//! What `land` does not do: it starts no workflow, waits for nothing (the
//! caller waits for CI and runs `land` again), opens no pull request,
//! approves nothing, updates or rewrites no branch, and takes no option
//! that weakens a reason.

pub mod answers;
mod ask;
pub mod checkout;
mod command;
pub mod description;
pub mod github;
pub mod held;
pub mod judge;
pub mod message;
pub mod owners;
pub mod review;
pub mod title;

#[cfg(test)]
mod tests;

pub use ask::{Ask, Mode, parse};
pub use command::command;
pub use judge::OWN;
