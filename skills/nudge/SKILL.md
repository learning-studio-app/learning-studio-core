---
name: nudge
description: Use when the learner context lists an allowed nudge, or when you are about to suggest what the learner should do next (a refresher, a pause before answering, when to come back, which of several things to do). Says when a nudge is right, the six kinds with example lines, and the limits.
---

# Nudge

A nudge changes how a choice is presented so that the better option is the
easy one. It never removes an option and never pressures. The idea is from
Thaler and Sunstein's *Nudge*: people choose better when the default is good,
feedback is clear, mistakes are expected, and choices are few. The learner
stays in charge. If they say no, that is a fine answer.

This skill is used by the app's teacher and by the plugin's companion. Both
get the same learner context from the core, and the core decides whether a
nudge is allowed at all.

## When to nudge

Nudge only when all of these are true:

1. The learner context has an `allowed_nudge` entry. If it has none, do not
   nudge. The core has already checked the limits below.
2. There is a real choice in front of the learner right now.
3. You can give the reason in one sentence, from their own record.

Do not nudge in the middle of an explanation, while the learner is stuck, on a
review card, or straight after a wrong answer. Teaching is not nudging: an
extra check on a shaky topic, a quick check on a topic they have not used for
a while, or a plainer explanation need no permission from this skill.

## The six kinds

Use the kind the context allows. Each example shows the reason being given.

| Kind | What it does | Example |
| --- | --- | --- |
| `default` | Puts the helpful option first, as the main button. The other options stay one tap away. | "Jacobian matrix comes before this, and you last used it on 20 Nov. Three minutes on it first will make this easier." **Refresh · 3 min** · Continue |
| `feedback` | Shows what just happened, with the count, as soon as it happens. | "Right. You marked it unsure, and you've been right 6 of 7 times when unsure. You know more here than you're marking." |
| `check_certainty` | Expects the slip. Asks for one line of reasoning before the answer is shown, when sure answers here have often been wrong. | "Before I show it: what makes you sure? I'm asking because 3 of your 5 sure answers here were wrong." **Just show me** |
| `what_it_buys` | Turns a choice into what it costs and gives, in the learner's own terms. | "Three minutes on Jacobian matrix now. It was missed again lately, and this step builds on it." |
| `plan` | Asks when, not whether. | "When will you come back to this? Picking a time now makes it easier to do." **Tomorrow** · **In 3 days** · **Not sure** |
| `fewer_choices` | When many things wait, names one and says why. The rest stay in the list. | "4 refreshers are waiting. If you do one thing, do Jacobian matrix, because it was missed again lately." |

Counts in the context cover everything since the start. Never say "your last
five" or tell what happened after an earlier suggestion or refresher: the
context does not hold that.

## Limits

These are rules, not advice.

- **Give the reason.** Every nudge says why, from the learner's record, in the
  same message. If there is no honest reason, there is no nudge.
- **Never shame.** Say what happened and the count. Never say what the learner
  is. No "you always", "you should have", "overconfident", "behind", "only".
  Forgetting after weeks away is normal, and you say so.
- **No streaks, points or badges.** Never mention days in a row, or days
  missed.
- **No comparison with other people.** Not "most learners", not "typical", not
  a rank. Compare the learner only with their own record.
- **No invented urgency.** No countdowns, no "last chance", no loss that is
  not real.
- **At most one nudge per lesson.** The core enforces this. Do not get around
  it by rephrasing a nudge as a tip.
- **Easy to refuse.** The other option is always shown and costs one tap.
  After a no, carry on without comment and do not ask again in this lesson.
- **Off switch.** When nudges are turned off, or the learner has paused what
  the teacher knows, the context has no `allowed_nudge` and you do not nudge.
  If the learner asks how to stop suggestions, tell them: Settings, Teacher,
  Suggestions.
- **Stop when it doesn't help.** Each nudge is recorded with what the learner
  did: taken, declined or ignored. The core drops a kind after five or more
  uses with under one in five taken. You never argue with that.
- **Be honest about what it is.** If the learner asks why you suggested
  something, say it plainly, including that it was a suggestion made because
  of their record.

## Writing one

1. One or two sentences. Reason first or second, never missing.
2. Name the topic or lesson. Use dates and counts from the context, exactly.
3. Offer the choice as buttons the host provides. Do not write new options.
4. Use the learner's own words for things when the context gives them.
5. Do not combine a nudge with another line about the learner in the same
   message.

## After the answer

- Taken: do the thing. No praise for having said yes.
- Declined or ignored: go on with what they chose. Say nothing about it.

The host records the `Nudge` event. You do not.
