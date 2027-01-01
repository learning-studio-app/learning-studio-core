//! A private Git repository as a place to sync with. Commits are ordinary ones on `main`,
//! so any Git client can read and write the same repository.

mod remote;
mod transport;

pub use remote::{GitRemote, Token};
pub use transport::{address, callbacks};
