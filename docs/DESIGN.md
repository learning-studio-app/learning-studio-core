# Learner knowledge core

One Rust library that owns every read, write and rule about what a learner knows. The app
links it. The plugin runs it as WebAssembly. The agreed data model is in
[Learner knowledge: data model](https://claude.ai/artifact/2Bv7yUm44LXyikX4Sa7ATC).

## Layers

1. **Events** (`knowledge/events/YYYY-MM.jsonl`): what happened. One JSON object per line in
   proto JSON shape. Only appended, except by erasing. Sorted and deduplicated by `event_id`
   when read.
2. **Beliefs** (`local/beliefs.json`): calculated from events by fixed rules. Never synced.
3. **Knowledge** (`knowledge/wiki/`, `notes/`): loose Markdown with a label header.

Nothing the rules calculate with may live only in Markdown.

## Conventions

- The core never reads the clock, the disk or a random source itself. The host passes
  `now` and implements `Files`. The same input gives the same output everywhere.
- Times are UTC milliseconds inside the core and RFC 3339 on disk.
- A line the core can't parse, or that has unknown fields, is kept byte for byte.
- `topics.jsonl` and `notes/anchors/*.jsonl`: one line per change, the latest line for an id
  wins, and a line with only an id removes it. This lets Git merge them by union.
- A file is written completely or not at all. That is the host's duty in `Files::write`.
- Paths are relative, use `/`, and never contain `..`.

## Files

```
learner_repo/
  knowledge/events/2027-01.jsonl
  knowledge/topics.jsonl
  knowledge/erased.jsonl                what was erased and when
  knowledge/wiki/index.md               generated
  knowledge/wiki/about-me.md
  knowledge/wiki/topics/<topic_id>.md
  notes/2027/2027-01-05-rows.md
  notes/2027/2027-01-05-rows/           handwriting (.ink) and pictures
  notes/anchors/<source>.jsonl
local/beliefs.json
local/index.sqlite
```

## Erasing (`erase.rs`)

A topic can be erased, or everything the teacher knows: events, topics and pages, but not the
learner's notes. Deleting is not enough, because a journal converted again, a course loaded
again or a union merge with an older copy would bring the data back. So each erasure first
appends `{"topicId" or "all", "at"}` to `knowledge/erased.jsonl`. It holds no learner text, is
synced, merges by union, and is never removed. The latest time per topic counts.

- Events up to that time lose the topic, and are dropped when no topic is left. Page edits and
  refreshers of the topic are dropped even if they name others. Reading applies this and
  appending does not write such events. Later events count: the learner may start again.
- A topic line written after an erasure carries `erasedAt`, so older copies are ignored. An
  erased topic stays hidden until an event after the erasure names it.
- `append_all` and a topic write remove lines that came back from the files they rewrite.
  `erase::sweep` removes all of them.

Git history still holds what was erased, and the app says so. Two things can still come back from a device
that had not synced: its anchors, and a page file for the topic. Removing such a page by itself
could delete one the learner has since started again.

## Rules (`rules/`)

Starting values to tune, in one `Params` struct. They are not research results.

An **answer** counts for every topic in its event. `first try` means `attempt <= 1`.
A `cued` answer, or a second try, moves mastery as the plugin does, but is never recall evidence.
A **spaced recall** is a first try, not cued, on a later UTC day than the topic's last evidence.

| Signal | Rule |
| --- | --- |
| Mastery | The plugin's update, weighted by confidence, from 0.30, same parameters as `engine.rs` in the app |
| Stability | The plugin's spaced review formula (`fsrs.rs` in the app), fed by spaced recalls and the first answer |
| Recall now | `(1 + 19/81 · days / (stability · pace))^-0.5`; absent before the first answer |
| Expected by | The time when that reaches 0.80 |
| Pace, per area | From 20 spaced recalls: the multiplier in 0.25 to 4 that best explains them, with a log-normal prior around 1 (sigma 0.5). Before that 1.0. |
| Strong | Mastery ≥ 0.80, 3 or more answers, last first try right, recall ≥ 0.80 |
| Fading | Was strong or had mastery ≥ 0.60 with 2 or more answers, and recall < 0.80 |
| Shaky | 2 or more answers, and either mastery < 0.60 with a wrong answer among them, or the last two first tries disagree |
| Developing | Anything else with evidence |
| Overconfident, per area | 5 or more first tries with high confidence, 40% or more wrong |
| Underconfident, per area | 5 or more with low confidence, 75% or more right |
| Declared fluency | The latest `Declared` for the area. Starting depth until 6 first tries exist there, then shown fluency |
| Recurring mix-up | Wrong with high confidence on two different days |
| What helps | One help kind followed by a right answer on the same topic that day, in two thirds of 3 or more uses |
| Correction | The learner's "that's not right" on a topic: evidence before it no longer counts for that topic |

Each claim carries `Reason`s with the event ids behind it.

### Coming back to a topic

A topic **returns** when it is used 30 days or more after its last evidence, or when recall is
under 0.60. The verdict needs at least one first try after the return:

| Before | After the return | Verdict |
| --- | --- | --- |
| Was ever strong | First try right, no help before it | Still there |
| Was ever strong | Wrong or helped, then right the same day; or wrong and not tried again | Faded |
| Was ever strong | Wrong again after help or a second try | Lost |
| Two or more spaced recalls, under half right, but right on the day it was taught | any | Never settled |
| Wrong on two or more days, one in the last 14 | any | Weak |

Without an answer the verdict is "ask one quick check first". A verdict stands for 30 days. A topic that
fits no row gets none.

### Refreshers

The backlog is the latest `Refresher` event per `refresher_id`. The core proposes, in this
order: prerequisites of the next lesson's topics that are fading or weak; weak and never
settled; fading. One open refresher per topic. Dismissed means no new proposal for that
topic and reason for 30 days. Minutes are 1 to 5. At most one is offered per lesson.

### Nudges

`Nudge` events record what was offered and what the learner did. A kind is dropped after 5
or more uses with under 20% taken, and at most one nudge is allowed per lesson.

## Topic pages (`pages/`)

- The header is between two `---` lines. Labels are free. Only `id` is fixed, and it must
  match the file name. Unknown lines and their order are kept byte for byte.
- A teacher sentence is a paragraph or list item that ends with one or more footnotes
  (`[^3]`) whose definitions read `event <event_id>, …`. Everything else is the learner's.
- The teacher edits through `edit_page(page, section, old_text, new_text, evidence)`. It is
  refused without an existing event id, when `old_text` isn't a teacher sentence as the
  teacher last wrote it, or when it would make a 13th teacher sentence on the page.
- Each edit returns a `PageEdit` event to append. A teacher sentence that no longer matches
  its last `PageEdit` has been reworded by the learner, so it is the learner's.
- Merging two versions of a page needs their common ancestor. Sections merge on their own.
  If both changed the same block, both are kept, marked `<!-- both kept -->`.

## Notes and anchors (`notes/`)

Notes are the learner's. The core never rewrites a note's body. An anchor finds its place by
version and area, else by quote with the words before and after it, else it is lost but kept.

## Search (`search.rs`)

SQLite with FTS5, built from the files, safe to delete. It covers pages, notes, highlights
and questions. Labels and "also called" count. A file is indexed again when its text changes.

## What the teacher sees (`context.rs`)

For a lesson step: the learner page, the pages and notes of this step's topics and their
direct prerequisites, the beliefs behind them with reasons, one refresher, and one allowed
nudge. Limited in size, and the learner's text is clearly marked as quoted data. A cloud
provider gets pages and notes only after the learner agreed to that provider. Without that
the context has beliefs and rules only, with no text from the wiki or notes.
