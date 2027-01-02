# Learner knowledge core

One Rust library that owns every read, write and rule about what a learner knows. The app
links it. The plugin runs it as WebAssembly. The agreed data model is in
[Learner knowledge: data model](https://claude.ai/artifact/2Bv7yUm44LXyikX4Sa7ATC).

## Layers

1. **Events** (`knowledge/events/YYYY-MM.jsonl`): what happened. One JSON object per line in
   proto JSON shape. Only appended, except by erasing. Sorted and deduplicated by `event_id`
   when read. The month is the UTC one, whatever the event's `utc_offset_minutes` (at most 14
   hours either way).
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
local/papers/<id>.pdf                   files kept in step on their own branch; see Sync
local/sync/                             what sync remembers; see Sync
```

## Erasing (`erase.rs`)

A topic can be erased, or everything the teacher knows: events, topics and pages. Notes, highlights
and ink are the learner's and are never erased with them: anchors only lose the topic id.

Deleting is not enough, because a journal converted again, a course loaded again or a union
merge with an older copy would bring the data back. So each erasure first appends `{"topicId" or "all", "at"}` to `knowledge/erased.jsonl`. It holds no learner text, is
synced, merges by union, and is never removed. The latest time per topic counts. A topic's line
also lists its course concepts, as `concepts`.

- Erasing also takes the teacher's belief lines (`kind: "belief"`) out of every
  `conversations/*/*.jsonl`: all of them for "all"; for a topic, those about one of its concepts
  and those that name no concept, which may rest on it. The learner's messages and the lesson talk
  stay. `sweep` and the sync merge apply the same to old copies. A model's replies are not judged.

- Events up to that time lose the topic, and are dropped when no topic is left. Page edits and
  refreshers of the topic are dropped even if they name others. Reading applies this and
  appending does not write such events. Later events count: the learner may start again.
- A topic line written after an erasure carries `erasedAt`, so older copies are ignored. An
  erased topic stays hidden until an event after the erasure names it.
- `append_all` and a topic write remove lines that came back from the files they rewrite.
  `erase::sweep` removes all of them.

- A page written after an erasure that covers it carries the label `erasedAt`. A page with the
  core's `id` header and no such label, or an older one, is an old copy: `pages::load`, search and
  the index leave it out, `erase::sweep` removes it, and `pages::merge_current` drops it from a
  merge. So a page started again, and the learner's edits to it, are never taken for one. A file
  without that header is the learner's own and is left alone. Hosts read pages through the core.

Git history still holds what was erased, and the app says so. A device that had not synced can
still bring back its anchors.

## Rules (`rules/`)

Starting values to tune, in one `Params` struct. They are not research results.

An **answer** counts for every topic in its event. `first try` means `attempt <= 1`. A **day** is
the learner's own: `at` moved by the event's `utc_offset_minutes`. An answer is **unaided** when
it is a first try, not cued, and no help on that topic came earlier the same day. A **spaced
recall** is an unaided answer on a later day than the topic's last answer.

How sure the learner said they were is no evidence of knowing. It changes neither mastery,
stability nor difficulty, only calibration, mix-ups and nudges: a right answer is "good", a wrong
one "again". Here we leave the app's `engine.rs`, which weighs mastery by confidence, on purpose.

| Signal | Rule |
| --- | --- |
| Mastery | From 0.30, a step of 0.3 towards 1 or 0. A right answer that is not unaided takes half a step and never lifts mastery past 0.80 |
| Stability | The plugin's spaced review formula (`fsrs.rs` in the app), fed by spaced recalls and the first answer |
| Recall now | `(1 + 19/81 · days / (stability · pace))^-0.5`; absent before the first answer |
| Expected by | The time when that reaches 0.80 |
| Pace, per area | From 20 spaced recalls: the multiplier in 0.25 to 4 that best explains them, with a log-normal prior around 1 (sigma 0.5). Before that 1.0. |
| Weak | Wrong on two or more days, one in the last 14, and not two unaided right answers in a row since |
| Strong | Not weak, mastery ≥ 0.80, 3 or more unaided right answers, last first try right, recall ≥ 0.80 |
| Fading | Neither of those, was strong or had mastery ≥ 0.60 with 2 or more answers, and recall < 0.80 |
| Shaky | Weak; or not fading, and the last two first tries disagree or half or more of all answers are wrong |
| Developing | Anything else with evidence: going well, not yet known |
| Calibration, per area | Counts unaided answers only |
| Overconfident | 5 or more with high confidence, 40% or more wrong |
| Underconfident | 5 or more with low confidence, 75% or more right |
| Declared fluency | The latest `Declared` for the area. Starting depth until fluency is shown |
| Shown fluency, per area | From 6 unaided answers, by the right share of the last 12: under 25% new, then some. Working needs 50%, 10 unaided answers and 3 topics. Fluent needs 80%, 20 answers, 4 topics and 6 right spaced recalls |
| Recurring mix-up | Wrong with high confidence on two different days; ends with two unaided right answers on different days since the last such one |
| What helps | One help kind followed by a right answer on the same topic that day, in two thirds of 3 or more uses |
| Correction | The learner's "that's not right" on a topic: evidence before it no longer counts for that topic |

Each claim carries `Reason`s with the event ids behind it. The count of right answers says how
many came without help: "3 of 4 answers right, 1 of them on your own".

### Coming back to a topic

A topic **returns** after real time away and likely forgetting: 14 days or more since its last
answer **and** recall under 0.80. A weak topic is reported as weak, never as a return. The verdict
needs a first try, not cued, after the return:

| Before | After the return | Verdict |
| --- | --- | --- |
| Was ever strong | Right and unaided, with nothing on the topic before it | Still there |
| Was ever strong | Wrong or helped, then right the same day; or wrong and not tried again | Faded |
| Was ever strong | Wrong again after help or a second try | Lost |
| Never strong | Two or more spaced recalls, under half right, but right on the day it was taught | Never settled |

Without an answer the verdict is "ask one quick check first". A verdict stands for 30 days. A topic
that fits no row gets none. A verdict never contradicts the state: an unaided right answer on a
later day ends all but "still there", and that one goes once the topic turns shaky or fading.

### Refreshers

The backlog is the latest `Refresher` event per `refresher_id`. The core proposes, in this
order: prerequisites of the next lesson's topics that are fading or weak; weak and never
settled; fading. One open refresher per topic. An open one is no longer offered or counted once
the topic has **recovered**: answered right unaided since it was planned, not weak, and strong or
recall ≥ 0.80. It is proposed again only if the topic turns fading or weak. Dismissed means no new
proposal for that topic and reason for 30 days. A lost topic with no refresher waiting stays
proposed, past its verdict and any window, until it is answered right unaided. Minutes are 1 to 5.
At most one is offered per lesson.

The learner's list of waiting refreshers has three groups: on topics the next lesson builds on;
lost, never settled or weak; the rest. Within each, the least remembered comes first. The overview
of topics uses the same state words, dates and verdicts as the teacher context.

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
  teacher last wrote it, or when it would make a 13th teacher sentence on the page. The new
  sentence is one line of at most 140 characters, without a heading, HTML comment or footnote.
- A new teacher sentence with a level word of R30.10 is refused (whole words, any case). "Weak"
  and "strong" pass before a term such as "duality", "convexity", "law" or "scaling". The list
  is plain English only; other languages are left to the prompt.
- Ids are letters, digits, `-` and `_`, with single dots inside (`math.chain_rule`), and not a
  Windows device name. Topic ids have no upper case; notes and anchor files that differ only
  in case are refused.
- Each edit returns a `PageEdit` event to append. A teacher sentence that no longer matches
  its last `PageEdit` has been reworded by the learner, so it is the learner's.
- Merging two versions of a page needs their common ancestor. Sections merge on their own.
  If both changed the same block, both are kept, marked `<!-- both kept -->`.

## Notes and anchors (`notes/`)

Notes are the learner's. The core never rewrites a note's body. An anchor finds its place by
version and area, else by quote with the words before and after it, else it is lost but kept.
A note's id and folder carry the learner's local date, and its `created` label the full local
time with offset. An anchor carries `created` and `utc_offset_minutes` from the host.

Every stored moment is an instant: RFC 3339 with `Z` or an offset. A local date alone appears
only in file names, next to the full time.

## Search (`search.rs`)

SQLite with FTS5, built from the files, safe to delete. It covers pages, notes, highlights
and questions. Labels and "also called" count. A file is indexed again when its text changes.

## Sync (`sync/`, `crates/remote-git`)

The learner's files stay plain files on each device. Sync is a layer on top that keeps the
device and one place they own the same. The merge is in the core, so the app and the plugin
merge alike; only the host and the `Remote` differ. The plugin keeps its own Git and fetches, so
the Node package exposes only the merge (`sync.merge`, `sync.synced`).

- **What leaves the device** is decided by path (`sync::synced`): the known kinds of file under
  `learner_repo/` (`knowledge/`, `notes/`, `state/`, `overlays/`, `conversations/` unless
  switched off, `papers/*/paper.json` and `code/`, `propositions/standalone.jsonl`). Hidden
  files and unknown files never do, and the place's other files are left as they are. Of
  `local/`, only the PDFs and pictures in `local/papers/` do, and not with the text: see Files.
- **`Remote`** has two operations: read the files at a version, and publish changes only if the
  place is still at that version. A lost race is merged again. A folder or a drive can
  implement it, as can a relay for the web.
- **Base.** `local/sync/base/` holds what the place had when the device last agreed with it. It
  tells which side changed a file. It is dropped for another place. A side with no synced files
  never deletes the other's.

When both sides changed a file:

| File | Result |
|---|---|
| events, `topics.jsonl`, anchors | Lines from both. A line one side removed or rewrote stays so. |
| `erased.jsonl` | Union, then `erase::sweep` over the result. |
| pages, notes | `pages::merge` with the base; where both changed a passage, both stay. |
| handwriting, pictures | Ours keeps the name; theirs is added as `name.<hash>.ext`. |
| `wiki/index.md` | Made again from the pages. |
| anything else | The host's `Resolve` decides; by default ours stays and theirs is copied to `local/sync/conflicts/`, which is reported. |

A file removed on one side and changed on the other is kept, with one exception. A paper's
`paper.json` stays removed when the other side only noted things down in it: the reading
position (`current_page`, `total_pages`, `pages`, and `queued` becoming `reading` on first
open), `updated_at`, `mark_numbers`, or `sha256`, `bytes` and `sections` filled in where there
were none. Any other difference keeps the paper. Course progress
(`state/*/learner_state.json` with `gap_journal.jsonl`) is the host's: it should replay both
journals in `Resolve`, which is given all three trees.

**Interrupted sync.** The order per file is: write the device's file, then its base; send last.
Cut off anywhere, the next sync finishes. A file the host changed while sync ran is not
overwritten. The host should still not write between sync's read and write of a file: run
both on one thread or behind one lock.

**Git** (`GitRemote`, native only). libgit2, with HTTPS carried by `ureq` and rustls, so no
OpenSSL or curl. The device keeps a bare copy in a folder under `local/`; a lock makes one
sync at a time use it, clears lock files a dead process left, and a broken copy is made again.
Commits are ordinary ones on `main` with no learner text in messages, and entries it does not
sync (ignore file, submodules) stay. Only `https` (and `http` to this machine, for tests), no
redirects, and the token is asked of the host before each request and never written. The
system's certificate store is trusted, except on Android, where bundled roots are used.

Not here: whether the repository is private (the host asks GitHub before each sync), and
clearing its history.

### Files (`GitRemote`: `files_status`, `push_files`, `fetch_files`, `drop_files`)

PDFs and pictures (`local/papers/<id>.<ext>`, `sync::synced_file`) are kept on a second branch,
`files`, as `files/<first two of the checksum>/<sha256>.<ext>` (`sync::file_path`). The name is
the content, so a file is written once, two devices adding the same one agree, and different
ones never conflict. The record in `paper.json` (`sha256`, `bytes`) is the only link from a
record to its file. At most `sync::MAX_FILE` (50,000,000 bytes) each; larger ones stay on the
device.

- **Text first.** The host syncs text, then files. A repository that was never synced is
  refused files, so that `files` can't become its default branch.
- **Never in a `Tree`.** A file goes into Git from the disk in pieces. libgit2 can't stream one
  out of a pack, so sending and unpacking hold one file at a time: measured on Linux, about
  100 MB over idle to send a 50 MB file and 70 MB to receive it. Its map of packs is limited to
  16 MB, and a push's body waits on disk, not in memory.
- **Batches** of about 100 MB, each its own commit and push, so a cut-off upload goes on.
- **Shallow.** The device fetches the branch's newest commit only: deleted files are not
  downloaded, and later fetches bring only what is new. A fetch brings every new file; the
  host can't list the place without it.
- **Deleting** takes the file off the tip. History keeps it. The host drops only a file that a
  record it had seen no longer names, never one it merely doesn't know.
- The device's copy (`files/` beside the text's copy, under `local/`) holds each file again.
  Nothing drops deleted files from it yet; deleting the folder does, at the cost of a download.
- The host checks the repository is private before files leave, as for text, and checks a
  fetched file's checksum before using it.

## Teaching with it (`rules/teach.rs`)

The decisions of R30 U1–U9 in the app's spec, so that the app and the plugin make them alike.
Each answer is line ids (the spec's §8.9) with facts: topic, subject, counts, days, a date,
minutes. The host words them. A `Moment` is the lesson (on Today, the next one), its topics, now,
whether suggestions are on and whether the teacher is paused (then every answer is empty). The
scripts in `vectors/teaching/` are the five learners of the app's plan.

The host records what happened, with the lesson in the event's context: `Told` with the line id,
its subject as `area_id` and its topic in `topic_ids`; `Nudge` once the learner has responded;
`Declared` (level unspecified for a skip); every proposed refresher as `Planned`; and `Told` with
line id `BeforeThis`, the topic and the step, when "Before this:" is shown. Only what is recorded
is "not said again". A message carries at most one of these lines.

| Question | Decides |
| --- | --- |
| `today` | The waiting refresher on a topic the next lesson builds on, least remembered first. It leads, with A1, after 21 days away (a `default` nudge); else N-one when 3 or more things wait (`fewer_choices`); else A2. A weak topic gets W1 in place of A2 or O1; a topic used today and not weak is not offered |
| `opening` | One line: O1 for the refresher, else O2 for a recurring mix-up among the lesson's topics, else O3 when the main subject's depth is working or more. Only with none of these, F1 for the subject with most of the lesson's topics that has no `Declared` at all; else it waits for a later lesson |
| `step` | Asked as the step opens. Check first (S1) when the step has an unanswered check (`hasCheck`) and each topic is strong, or unanswered in a subject at working or more. One more check (S3) when a topic is shaky or a mix-up. A prerequisite that is weak gets W1; one that has returned gets S4 and a quick check; else a fading one gets a quick check. Below working, "before this" is a prerequisite unanswered, shaky or fading, once a lesson (the same step may show it again) |
| `beforeReveal` | C1: marked sure, in a subject where sure answers have often been wrong (a `check_certainty` nudge) |
| `afterAnswer` | One line: M1 or M2, else V1–V4 when the day's answers decided the verdict and no more checks of the run follow (`moreChecks`), else C2, else C3, else S2. Also whether to fold the explanation, drop the one more check, or show the bridge |
| `closing` | A refresher's last line: the verdict, or W1 |
| `lostMe` | The help most often followed by a right answer (H1) |
| `recap` | The plan question (a `plan` nudge) |

Choices where the spec leaves room:

- A step "builds on" its topics' prerequisites, not on the step's own topics.
- Depth is the shown fluency, else the declared one. It stays the declared one while shown is
  lower only for lack of answers or topics and the share of right ones is as high as declared.
- M1 is said only when the share of right answers is below what was declared; M2 when shown is
  above it. Once per subject, ever. S1, S3, S4, W1, C2, C3 and V lines are once per lesson.
- C2 is said only where sure answers have often been wrong. It and C3 need no suggestions on.
- A wrong first answer to a return check gets no V line yet, only the bridge, and `askAgain`
  asks for another check. The same check asked again that day is cued: its answer was shown.
  Right on every check is "still there", a miss among right ones "faded", two misses "lost".
- C1, M1, M2, C2 and C3 look at every subject of the answer's topics, first match first.
- Time away is in the learner's local days, and under a day is not mentioned. A refresher is due
  from its local day.
- A subject is named by the course's title, else after its first topic (`subject_name`).
- A proposed refresher's first reason says what sets it apart: the next lesson builds on it, how
  it went, days since, answers so far.
- Only a refresher the next lesson needs is offered on Today and in the opening; the others stay
  in the backlog. Away is counted from the last answer, question, help or exercise.
- Done lately is the refreshers done in the last 30 days.

**Page sentences** (`page_changes`). After an answer or a refresher, the host asks which
`edit_page` calls bring the topic's page up to date and makes them in order. The sentences are
fixed and in English, under "What I've seen": after a return, how it went (V1–V3), the mix-up if
it recurs and what helped, and all older teacher sentences go; otherwise the mix-up, or for a solid
topic right unaided on two days, that it settled, each replacing its own kind. A full page gives up
its oldest. Nothing is written while paused.

**A model's sentences** (`propose_edit`, one check for app and plugin). The page is one of the
lesson's topics, the cited events are the learner's activity on that topic in this lesson, there
are no links or code, and nothing is removed or worded like a fixed sentence. Two are kept per
lesson, counted from its `PageEdit` events, fixed sentences left out. `Page::edit` then applies
its own rules.

**How long it lasts.** A subject's `lasting_days` is the median, over its topics recalled on a
later day, of the days until recall falls to 0.80; none below 8 spaced recalls on 3 topics.
`next_level` counts what the next shown level still takes: answers, topics, right recalls, and
right answers in a row to lift the recent share.

`check_order` puts a topic's checks never answered first, then longest ago. A first miss on a
return check asks one other check, after the bridge (`ask_again`). Other things waiting, such as due
reviews, are the host's to count. "Keep explaining" (`Told` with that choice) holds back check
first, the fold, S1, S2 and O3 for the subject in that lesson.

## What the teacher sees (`context.rs`)

For a lesson step: the learner page, the pages and notes of this step's topics and their
direct prerequisites, the beliefs behind them with reasons, one refresher, and one allowed
nudge. Limited in size, and the learner's text is clearly marked as quoted data. A cloud
provider gets pages and notes only after the learner agreed to that provider. Without that
the context has beliefs and rules only, with no text from the wiki or notes.

States read as: new here; going well, few answers so far; still settling (shaky); solid; not used
for a while (fading). Each topic says when it was last used, such as "last used 20 Nov, 42 days
ago". Shown fluency reads as getting started, knows the basics, uses it well or deep, so that it
is never mistaken for what the learner declared. Dates are the learner's own, with the year only
when it is not this one; "today" uses the newest event's offset unless the request gives one. A
refresher "may have faded" until a check has shown that it did. A nudge to refresh says how many
answers were right and when the topic was last used.
