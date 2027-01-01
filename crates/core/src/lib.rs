//! What a learner knows: records, rules, pages, notes and search. See `docs/DESIGN.md`.

pub mod error;
pub mod files;
pub mod time;

pub use error::{Error, Result};
pub use files::Files;
pub use learning_studio_proto::v1 as proto;
