//! What a learner knows: records, rules, pages, notes and search. See `docs/DESIGN.md`.

pub mod anchors;
pub mod context;
pub mod erase;
pub mod error;
pub mod events;
pub mod files;
pub mod notes;
pub mod pages;
pub mod rules;
#[cfg(feature = "search")]
pub mod search;
pub mod sync;
pub mod time;
pub mod topics;

pub use error::{Error, Result};
pub use files::Files;
pub use learning_studio_proto::v1 as proto;
