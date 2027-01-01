//! Every operation, by name. `js/index.mjs` gives each one a typed method.

use learning_studio_core::anchors::{self, Place};
use learning_studio_core::context::{self, Limits, Request, Share};
use learning_studio_core::files::MemoryFiles;
use learning_studio_core::pages::Page;
use learning_studio_core::proto::{
    Anchor, Context, Event, NudgeKind, PageEdit, Topic, event::What,
};
use learning_studio_core::rules::teach::{Line, Moment};
use learning_studio_core::rules::{self, History, Params};
use learning_studio_core::search::{Index, Kind};
use learning_studio_core::time::Millis;
use learning_studio_core::{Error, Files, Result, erase, events, notes, pages, topics};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::json;

fn args<T: DeserializeOwned>(input: Value) -> Result<T> {
    serde_json::from_value(input).map_err(|e| Error::Refused(format!("bad input: {e}")))
}

#[derive(Deserialize)]
struct Id {
    id: String,
}

#[derive(Deserialize)]
struct Erase {
    id: String,
    now: Millis,
}

#[derive(Deserialize)]
struct Range {
    from: Option<Millis>,
    to: Option<Millis>,
}

#[derive(Deserialize)]
struct Now {
    now: Millis,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TopicNow {
    topic_id: String,
    now: Millis,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NextLesson {
    next_lesson_topics: Vec<String>,
    now: Millis,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Overview {
    now: Millis,
    utc_offset_minutes: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListRefreshers {
    next_lesson_topics: Vec<String>,
    now: Millis,
    utc_offset_minutes: Option<i32>,
}

#[derive(Deserialize)]
struct Lesson {
    lesson: Context,
    now: Millis,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Step {
    lesson: Context,
    topic_ids: Vec<String>,
    share: String,
    nudges: bool,
    page_writing: bool,
    now: Millis,
    utc_offset_minutes: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Changes {
    #[serde(flatten)]
    moment: Moment,
    topic_id: String,
    line: Option<Line>,
}

#[derive(Deserialize)]
struct Proposal {
    #[serde(flatten)]
    moment: Moment,
    id: String,
    change: rules::Change,
    event: Event,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Subject {
    area_id: String,
    title: Option<String>,
}

#[derive(Deserialize)]
struct Question {
    question: String,
    args: Value,
}

#[derive(Deserialize)]
struct Nudge {
    lesson: Context,
    kind: NudgeKind,
}

#[derive(Deserialize)]
struct NewPage {
    id: String,
    name: String,
    #[serde(default)]
    area: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Edit {
    id: String,
    section: String,
    old_text: String,
    new_text: String,
    evidence: Vec<String>,
    /// The envelope of the `PageEdit` event: its id, time, source and context.
    event: Event,
}

#[derive(Deserialize)]
struct Versions {
    id: Option<String>,
    base: String,
    ours: String,
    theirs: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewNote {
    slug: String,
    labels: Vec<(String, String)>,
    body: String,
    now: Millis,
    utc_offset_minutes: Option<i32>,
}

#[derive(Deserialize)]
struct Source {
    source: String,
}

#[derive(Deserialize)]
struct PutAnchor {
    source: String,
    anchor: Anchor,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoveAnchor {
    source: String,
    anchor_id: String,
}

#[derive(Deserialize)]
struct Find {
    anchor: Anchor,
    text: String,
    version: String,
}

#[derive(Deserialize)]
struct Query {
    query: String,
    kinds: Vec<String>,
    limit: usize,
}

fn kind(name: &str) -> Result<Kind> {
    Ok(match name {
        "page" => Kind::Page,
        "note" => Kind::Note,
        "highlight" => Kind::Highlight,
        "question" => Kind::Question,
        _ => return Err(Error::Refused(format!("there is no kind {name:?}"))),
    })
}

fn existing_page(files: &dyn Files, id: &str) -> Result<pages::Page> {
    pages::load(files, id)?.ok_or_else(|| Error::Refused(format!("there is no page for {id}")))
}

/// Saves the page, then records the edit. If recording fails, the new sentence merely
/// counts as the learner's.
fn edit_page(files: &mut dyn Files, edit: Edit) -> Result<Value> {
    let mut page = existing_page(files, &edit.id)?;
    let known = events::read(files, None, None)?.items;
    let change = page.edit(
        &edit.section,
        &edit.old_text,
        &edit.new_text,
        &edit.evidence,
        &known,
    )?;
    append_edit(files, &edit.id, &page, change, edit.event)
}

fn propose(files: &mut dyn Files, proposal: Proposal) -> Result<Value> {
    let mut page = existing_page(files, &proposal.id)?;
    let (events, topics) = knowledge(files)?;
    let history = History::new(&events, &topics, &Params::default());
    let change = rules::propose_edit(&history, &proposal.moment, &mut page, &proposal.change)?;
    let mut event = proposal.event;
    event.context = Some(proposal.moment.lesson);
    append_edit(files, &proposal.id, &page, change, event)
}

fn append_edit(
    files: &mut dyn Files,
    id: &str,
    page: &Page,
    change: PageEdit,
    mut event: Event,
) -> Result<Value> {
    if id != pages::ABOUT_ME {
        event.topic_ids = vec![id.to_string()];
    }
    event.what = Some(What::PageEdit(change));
    // A bad envelope must be refused before the page changes.
    events::append(&mut MemoryFiles::default(), &event)?;
    pages::save(files, id, page)?;
    events::append(files, &event)?;
    json::value(event)
}

fn index(slot: &mut Option<Index>) -> Result<&mut Index> {
    let index = match slot.take() {
        Some(index) => index,
        None => Index::in_memory()?,
    };
    Ok(slot.insert(index))
}

fn teacher_context(files: &dyn Files, step: Step) -> Result<Value> {
    let share = match step.share.as_str() {
        "everything" => Share::Everything,
        "beliefsOnly" => Share::BeliefsOnly,
        other => return Err(Error::Refused(format!("there is no share {other:?}"))),
    };
    let (events, topics) = knowledge(files)?;
    let history = History::new(&events, &topics, &Params::default());
    let request = Request {
        lesson: &step.lesson,
        topic_ids: &step.topic_ids,
        share,
        nudges: step.nudges,
        page_writing: step.page_writing,
        now: step.now,
        utc_offset_minutes: step.utc_offset_minutes,
        limits: Limits::default(),
    };
    let built = context::build(files, &history, &request)?;
    let text = built.text();
    let mut result = json::value(built)?;
    result["text"] = text.into();
    Ok(result)
}

/// The events and topics the rules look at.
fn knowledge(files: &dyn Files) -> Result<(Vec<Event>, Vec<Topic>)> {
    let events = events::read(files, None, None)?.items;
    Ok((events, topics::read(files)?.items))
}

pub fn call(
    files: &mut dyn Files,
    search: &mut Option<Index>,
    op: &str,
    input: Value,
) -> Result<Value> {
    let params = Params::default();
    Ok(match op {
        "appendEvent" => {
            events::append(files, &args(input)?)?;
            Value::Null
        }
        "appendEvents" => {
            events::append_all(files, &args::<Vec<_>>(input)?)?;
            Value::Null
        }
        "readEvents" => {
            let a: Range = args(input)?;
            let found = events::read(files, a.from, a.to)?;
            json!({ "items": json::value(found.items)?, "unreadable": found.unreadable })
        }

        "beliefs" => {
            let a: Now = args(input)?;
            let (events, topics) = knowledge(files)?;
            json::value(rules::beliefs(&events, &topics, a.now, &params))?
        }
        "expectedRecall" => {
            let a: TopicNow = args(input)?;
            let (e, t) = knowledge(files)?;
            json!(rules::expected_recall(&e, &t, &a.topic_id, a.now, &params))
        }
        "returning" => {
            let a: TopicNow = args(input)?;
            let (e, t) = knowledge(files)?;
            json::value(rules::returning(&e, &t, &a.topic_id, a.now, &params))?
        }
        "proposeRefreshers" => {
            let a: NextLesson = args(input)?;
            let (e, t) = knowledge(files)?;
            let next = &a.next_lesson_topics;
            json::value(rules::propose_refreshers(&e, &t, next, a.now, &params))?
        }
        "backlog" => json::value(rules::backlog(&knowledge(files)?.0))?,
        "offerRefresher" => {
            let a: Lesson = args(input)?;
            let events = knowledge(files)?.0;
            json::value(rules::offer_refresher(&events, &a.lesson, a.now))?
        }
        "allowedNudge" => {
            let a: Nudge = args(input)?;
            let events = knowledge(files)?.0;
            json!(rules::allowed_nudge(&events, &a.lesson, a.kind, &params))
        }

        "context" => teacher_context(files, args(input)?)?,
        "overview" => {
            let a: Overview = args(input)?;
            let (events, topics) = knowledge(files)?;
            let history = History::new(&events, &topics, &params);
            json::value(context::overview(&history, a.now, a.utc_offset_minutes))?
        }
        "refresherList" => {
            let a: ListRefreshers = args(input)?;
            let (events, topics) = knowledge(files)?;
            let history = History::new(&events, &topics, &params);
            let next = &a.next_lesson_topics;
            let list = context::refresher_list(&history, next, a.now, a.utc_offset_minutes);
            json::value(list)?
        }

        "pageChanges" => {
            let a: Changes = args(input)?;
            let (events, topics) = knowledge(files)?;
            let history = History::new(&events, &topics, &params);
            let page = pages::load(files, &a.topic_id)?;
            let line = a.line.as_ref();
            let found = rules::page_changes(&history, &a.moment, &a.topic_id, line, page.as_ref());
            json::value(found)?
        }
        "subjectName" => {
            let a: Subject = args(input)?;
            let topics = topics::read(files)?.items;
            let title = a.title.as_deref();
            json!(topics::subject_name(&topics, &a.area_id, title))
        }
        "teach" => {
            let a: Question = args(input)?;
            let (events, topics) = knowledge(files)?;
            let history = History::new(&events, &topics, &params);
            rules::teach::ask(&history, &a.question, a.args)?
        }

        "readTopics" => {
            let found = topics::read(files)?;
            json!({ "items": json::value(found.items)?, "unreadable": found.unreadable })
        }
        "putTopic" => {
            topics::put(files, &args(input)?)?;
            Value::Null
        }
        "removeTopic" => {
            topics::remove(files, &args::<Id>(input)?.id)?;
            Value::Null
        }

        "loadPage" => {
            let a: Id = args(input)?;
            let found = pages::load(files, &a.id)?;
            found.map_or(Value::Null, |p| json::page(&a.id, &p))
        }
        "createPage" => {
            let a: NewPage = args(input)?;
            json::page(&a.id, &pages::create(files, &a.id, &a.name, &a.area)?)
        }
        "pageSentences" => {
            let a: Id = args(input)?;
            let page = existing_page(files, &a.id)?;
            let sentences = page.sentences(&events::read(files, None, None)?.items);
            sentences
                .into_iter()
                .map(|s| json!({ "section": s.section, "text": s.text, "teacher": s.teacher }))
                .collect()
        }
        "editPage" => edit_page(files, args(input)?)?,
        "proposeEdit" => propose(files, args(input)?)?,
        "mergePages" => {
            let a: Versions = args(input)?;
            match a.id {
                Some(id) => json!(pages::merge_current(
                    files, &id, &a.base, &a.ours, &a.theirs
                )?),
                None => json!(pages::merge(&a.base, &a.ours, &a.theirs)),
            }
        }
        "writeIndex" => {
            pages::write_index(files)?;
            Value::Null
        }

        "createNote" => {
            let a: NewNote = args(input)?;
            let labels: Vec<(&str, &str)> = a
                .labels
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect();
            let offset = a.utc_offset_minutes;
            json::note(&notes::create(
                files, &a.slug, &labels, &a.body, a.now, offset,
            )?)
        }
        "listNotes" => notes::list(files)?.iter().map(json::note).collect(),
        "readNote" => {
            let found = notes::read(files, &args::<Id>(input)?.id)?;
            found.as_ref().map_or(Value::Null, json::note)
        }

        "readAnchors" => {
            let found = anchors::read(files, &args::<Source>(input)?.source)?;
            json!({ "items": json::value(found.items)?, "unreadable": found.unreadable })
        }
        "putAnchor" => {
            let a: PutAnchor = args(input)?;
            anchors::put(files, &a.source, &a.anchor)?;
            Value::Null
        }
        "removeAnchor" => {
            let a: RemoveAnchor = args(input)?;
            anchors::remove(files, &a.source, &a.anchor_id)?;
            Value::Null
        }
        "findAnchor" => {
            let a: Find = args(input)?;
            match anchors::find(&a.anchor, &a.text, &a.version) {
                Place::Areas => json!({ "place": "areas" }),
                Place::Lost => json!({ "place": "lost" }),
                // JavaScript counts UTF-16 units, not bytes.
                Place::Text(bytes) => {
                    let units = |to: usize| a.text[..to].encode_utf16().count();
                    let (start, end) = (units(bytes.start), units(bytes.end));
                    json!({ "place": "text", "start": start, "end": end })
                }
            }
        }

        "updateIndex" => {
            index(search)?.update(files)?;
            Value::Null
        }
        "search" => {
            let a: Query = args(input)?;
            let kinds = a
                .kinds
                .iter()
                .map(|k| kind(k))
                .collect::<Result<Vec<_>>>()?;
            let index = index(search)?;
            index.update(files)?;
            let hits = index.search(&a.query, &kinds, a.limit)?;
            hits.into_iter().map(json::hit).collect()
        }
        "eraseTopic" => {
            let a: Erase = args(input)?;
            json::erased(match search {
                Some(index) => index.erase_topic(files, &a.id, a.now)?,
                None => erase::topic(files, &a.id, a.now)?,
            })
        }
        "eraseAll" | "sweepErased" => {
            let erased = match op {
                "eraseAll" => erase::all(files, args::<Now>(input)?.now)?,
                _ => erase::sweep(files)?,
            };
            if let Some(index) = search {
                index.update(files)?;
            }
            json::erased(erased)
        }

        _ => return Err(Error::Refused(format!("there is no operation {op:?}"))),
    })
}
