//! A private Git repository as a place to sync with. Commits are ordinary ones on `main`,
//! so any Git client can read and write the same repository. PDFs and pictures are on a
//! branch of their own, `files`.

mod files;
mod remote;
mod transport;

pub use files::{BATCH, Download, FilesStatus, Progress, Upload};
pub use remote::{GitRemote, Token};
pub use transport::{address, callbacks};
