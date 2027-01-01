//! What the events suggest about the learner, by fixed rules. See "Rules" in `docs/DESIGN.md`.
//!
//! Everything here is a pure function of the events, the topics, `now` and [`Params`].
//! Events may come in any order and more than once.

mod beliefs;
mod history;
mod memory;
mod nudges;
mod params;
mod refreshers;
mod returning;
mod sentences;
pub mod teach;

pub use beliefs::{
    AreaBelief, Beliefs, MixUp, NextLevel, VERSION, WhatHelps, beliefs, expected_recall,
};
pub use history::History;
pub use nudges::allowed_nudge;
pub use params::Params;
pub use refreshers::{Proposal, backlog, offer_refresher, propose_refreshers};
pub use returning::{Returning, Verdict, returning};
pub use sentences::{Change, MAX_PROPOSED_PER_LESSON, SECTION, page_changes, propose_edit};

use crate::proto::{Context, Reason};

fn reason<'a>(text: &str, event_ids: impl IntoIterator<Item = &'a str>) -> Reason {
    Reason {
        text: text.to_string(),
        event_ids: event_ids.into_iter().map(str::to_string).collect(),
    }
}

/// A context without a lecture or paper is no lesson, so it limits nothing.
fn same_lesson(context: Option<&Context>, lesson: &Context) -> bool {
    let key = |c: &Context| {
        (
            c.course_id.clone(),
            c.lecture_id.clone(),
            c.paper_id.clone(),
        )
    };
    let named = !lesson.lecture_id.is_empty() || !lesson.paper_id.is_empty();
    named && context.is_some_and(|c| key(c) == key(lesson))
}
