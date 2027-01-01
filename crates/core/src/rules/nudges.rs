//! Nudges the learner keeps ignoring are dropped.

use super::history::History;
use super::{Params, same_lesson};
use crate::proto::{Context, Event, NudgeKind, NudgeResponse, event::What};

/// Whether a nudge of this kind may be offered in this lesson.
pub fn allowed_nudge(events: &[Event], lesson: &Context, kind: NudgeKind, params: &Params) -> bool {
    History::new(events, &[], params).allowed_nudge(lesson, kind)
}

impl History<'_> {
    pub fn allowed_nudge(&self, lesson: &Context, kind: NudgeKind) -> bool {
        let (mut uses, mut taken) = (0_usize, 0_usize);
        for (_, event) in self.events() {
            let Some(What::Nudge(nudge)) = &event.what else {
                continue;
            };
            if same_lesson(event.context.as_ref(), lesson) {
                return false;
            }
            if nudge.kind() == kind {
                uses += 1;
                taken += usize::from(nudge.response() == NudgeResponse::Taken);
            }
        }
        let dropped = uses >= self.params.nudge_min_uses
            && (taken as f64 / uses as f64) < self.params.nudge_taken;
        kind != NudgeKind::Unspecified && !dropped
    }
}
