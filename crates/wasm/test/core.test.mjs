import assert from 'node:assert/strict';
import * as fs from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { createCore, nodeFiles, sync } from '../../../pkg/node/index.mjs';

const scratch = () => fs.mkdtempSync(join(tmpdir(), 'learning-studio-'));
const onDisk = (root = scratch()) => createCore(nodeFiles(root));
const ms = (rfc3339) => Date.parse(rfc3339);

const answer = (eventId, at, correct = true) => ({
  eventId,
  at,
  topicIds: ['rows'],
  answer: { correct, confidence: 'CONFIDENCE_MEDIUM', attempt: 1 },
});

const round4 = (x) => Math.round(x * 10000) / 10000;

// Every key a vector lists must match; objects may hold more.
function check(expected, actual, path) {
  if (expected !== null && typeof expected === 'object' && !Array.isArray(expected)) {
    for (const [key, value] of Object.entries(expected)) {
      check(value, actual[key], `${path}.${key}`);
    }
  } else {
    assert.deepEqual(actual, expected, path);
  }
}

// The output in the shape of a vector's `expected`. Proto JSON leaves default values out.
function summary(core, vector) {
  const now = ms(vector.now);
  const found = core.beliefs(now);
  const topics = {};
  const verdicts = {};
  for (const b of found.topics) {
    topics[b.topicId] = {
      mastery: b.mastery ?? 0,
      recallNow: b.recallNow ?? 0,
      state: b.state ?? 'TOPIC_STATE_UNSPECIFIED',
      stabilityDays: b.fading.stabilityDays,
      pace: round4(b.fading.pace),
      recalls: b.fading.recalls ?? 0,
      expectedBy: b.fading.expectedBy.slice(0, 10),
    };
    verdicts[b.topicId] = core.returning(b.topicId, now)?.verdict ?? null;
  }
  const areas = {};
  for (const a of found.areas) {
    const c = a.calibration;
    areas[a.areaId] = {
      ...a,
      sure: c.sure ?? 0,
      sureWrong: c.sureWrong ?? 0,
      unsure: c.unsure ?? 0,
      unsureRight: c.unsureRight ?? 0,
    };
  }
  return {
    topics,
    areas,
    verdicts,
    proposals: core.proposeRefreshers(vector.nextLesson, now).map((p) => [p.topicId, p.reason]),
    helps: found.helps.map((h) => h.kind),
    mixUps: found.mixUps.map((m) => m.topicId),
  };
}

const vectors = new URL('../../../vectors/', import.meta.url);
for (const name of fs.readdirSync(vectors).filter((f) => f.endsWith('.json'))) {
  test(`vector ${name}`, () => {
    const vector = JSON.parse(fs.readFileSync(new URL(name, vectors)));
    const core = onDisk();
    vector.topics.forEach(core.putTopic);
    vector.events.forEach(core.appendEvent);
    check(vector.expected, summary(core, vector), name);
  });
}

test('a page edit round trip', () => {
  const root = scratch();
  const core = onDisk(root);
  core.createPage('rows', 'Rows', 'algebra');
  core.appendEvent(answer('e1', '2027-01-01T10:00:00Z'));
  const edit = (eventId, oldText, newText) =>
    core.editPage({
      id: 'rows',
      section: 'Where you are',
      oldText,
      newText,
      evidence: ['e1'],
      event: { eventId, at: '2027-01-01T11:00:00Z' },
    });

  const event = edit('e2', '', 'You read rows first.');
  assert.equal(event.pageEdit.newText, 'You read rows first.');
  edit('e3', 'You read rows first.', 'You read columns first.');

  const mine = core.pageSentences('rows').filter((s) => s.teacher);
  assert.deepEqual(mine.map((s) => s.text), ['You read columns first.']);
  assert.match(core.loadPage('rows').text, /columns first\.\[\^\d\]/);
  assert.equal(core.readEvents().items.length, 3);

  core.writeIndex();
  const index = join(root, 'learner_repo/knowledge/wiki/index.md');
  assert.match(fs.readFileSync(index, 'utf8'), /\[Rows\]\(topics\/rows\.md\)/);
  assert.equal(core.mergePages('a\n', 'a\n', 'b\n'), 'b\n');
});

test('a refusal has a code and changes nothing', () => {
  const core = onDisk();
  core.createPage('rows', 'Rows');
  const before = core.loadPage('rows').text;
  const refused = { code: 'refused' };
  assert.throws(() => core.createPage('rows', 'Again'), refused);
  assert.throws(
    () =>
      core.editPage({
        id: 'rows',
        section: 'Notes',
        oldText: '',
        newText: 'Made up.',
        evidence: ['nothing'],
        event: { eventId: 'e1', at: '2027-01-01T11:00:00Z' },
      }),
    refused,
  );
  assert.throws(() => core.appendEvent({ eventId: 'e1' }), refused);
  assert.throws(() => core.appendEvent({ eventId: 5 }), refused);
  assert.equal(core.loadPage('rows').text, before);
  assert.deepEqual(core.readEvents().items, []);
});

test('an error thrown by the files arrives as a files error', () => {
  const broken = () => {
    throw new Error('disk on fire');
  };
  const core = createCore({ read: broken, write: broken, append: broken, remove: broken, list: broken });
  assert.throws(() => core.readTopics(), { code: 'files', message: 'disk on fire' });
});

test('notes, anchors, search and erasing', () => {
  const core = onDisk();
  const now = ms('2027-01-05T09:00:00Z');
  core.createPage('jacobian', 'Jacobian matrix', 'calculus');
  const note = core.createNote({ slug: 'rows', labels: { topics: 'jacobian' }, body: 'One gradient per row.\n', now });
  assert.equal(note.id, '2027-01-05-rows');
  assert.equal(core.readNote(note.id).body.trim(), 'One gradient per row.');
  assert.equal(core.listNotes().length, 1);
  assert.equal(core.readNote('none'), null);

  const text = 'Ünïcode 😀 then the\nmarked words here.';
  const anchor = { anchorId: 'a1', quote: 'the marked words', sourceVersion: 'v1' };
  core.putAnchor('paper', anchor);
  assert.equal(core.readAnchors('paper').items[0].quote, 'the marked words');
  const found = core.findAnchor(anchor, text, 'v2');
  assert.equal(text.slice(found.start, found.end), 'the\nmarked words');

  assert.deepEqual(core.search('gradi').map((h) => h.kind), ['note']);
  assert.equal(core.search('marked', { kinds: ['highlight'] })[0].id, 'a1');
  core.removeAnchor('paper', 'a1');
  assert.deepEqual(core.search('marked'), []);

  assert.equal(core.search('jacobian', { kinds: ['page'] }).length, 1);
  const erased = core.eraseTopic('jacobian', now);
  assert.deepEqual(erased.notesLeft, [note.path]);
  assert.deepEqual(core.search('jacobian', { kinds: ['page'] }), []);

  const old = [answer('e1', '2027-01-01T10:00:00Z'), answer('e2', '2027-01-02T10:00:00Z')];
  core.appendEvents(old);
  core.appendEvents(old);
  assert.equal(core.readEvents().items.length, 2);
  assert.equal(core.eraseAll(now).eventsRemoved, 2);
  core.appendEvents(old);
  assert.deepEqual(core.readEvents().items, []);
  assert.deepEqual(core.sweepErased().changedFiles, []);
  assert.equal(core.listNotes().length, 1);
  core.close();
});

test('the rules behind a lesson', () => {
  const core = onDisk();
  const now = ms('2027-03-01T09:00:00Z');
  core.appendEvent(answer('e1', '2027-01-01T10:00:00Z'));
  assert.ok(core.expectedRecall('rows', now) < 1);
  assert.equal(core.expectedRecall('other', now), null);
  assert.equal(core.returning('rows', now).verdict, 'CheckFirst');
  assert.deepEqual(core.backlog(), []);
  assert.equal(core.offerRefresher({ lectureId: 'l1' }, now), null);
  assert.equal(core.allowedNudge({ lectureId: 'l1' }, 'NUDGE_KIND_PLAN'), true);
});

test('the context shares pages and notes only when told to', () => {
  const root = scratch();
  const core = onDisk(root);
  const now = ms('2027-01-05T09:00:00Z');
  const marker = 'ZEBRAMARKER';
  const lesson = { courseId: 'la', lectureId: 'l1' };
  core.putTopic({ topicId: 'rows', name: 'Rows', areaId: 'algebra' });
  core.appendEvent({ ...answer('e1', '2027-01-01T10:00:00Z', false), context: lesson });
  core.appendEvent({
    eventId: 'q1',
    at: '2027-01-01T10:01:00Z',
    context: lesson,
    topicIds: ['rows'],
    question: { text: marker },
  });
  const files = nodeFiles(root);
  files.write('learner_repo/knowledge/wiki/about-me.md', `---\nid: about-me\n---\n\n${marker} me\n`);
  core.createPage('rows', 'Rows');
  files.append('learner_repo/knowledge/wiki/topics/rows.md', `\n${marker} page\n`);
  core.createNote({ slug: 'mine', labels: { topics: 'rows' }, body: `${marker} note\n`, now });

  const request = { lesson, topicIds: ['rows'], pageWriting: true, nudges: true, now };
  const withheld = core.context(request);
  assert.ok(!JSON.stringify(withheld).includes(marker));
  assert.match(withheld.text, /<beliefs>\nRows \(this step\)/);
  assert.equal(withheld.topics[0].topicId, 'rows');

  const shared = core.context({ ...request, share: 'everything' });
  for (const part of ['me', 'page', 'note']) assert.match(shared.text, new RegExp(`${marker} ${part}`));
  assert.throws(() => core.context({ ...request, share: 'all' }), { code: 'refused' });
});

test('the overview and the refresher list read what is known', () => {
  const core = onDisk();
  core.putTopic({ topicId: 'rows', name: 'Rows', areaId: 'algebra' });
  core.putTopic({ topicId: 'jacobian', name: 'Jacobian', areaId: 'calculus', prerequisites: ['rows'] });
  core.appendEvent(answer('e1', '2027-01-01T10:00:00Z', false));
  core.appendEvent({
    eventId: 'r1',
    at: '2027-01-01T11:00:00Z',
    topicIds: ['rows'],
    refresher: { refresherId: 'f', topicId: 'rows', minutes: 3, status: 'REFRESHER_STATUS_PLANNED' },
  });
  const now = ms('2027-01-03T10:00:00Z');

  const [rows, ...others] = core.overview(now);
  assert.equal(others.length, 0);
  assert.deepEqual(
    [rows.name, rows.areaId, rows.state, rows.words, rows.lastUsed, rows.weak, rows.returning],
    ['Rows', 'algebra', 'TOPIC_STATE_SHAKY', 'still settling', '1 Jan, 2 days ago', false, null],
  );
  assert.equal(rows.reasons[0].text, '0 of 1 answers right');

  const list = core.refresherList(['jacobian'], now);
  assert.deepEqual([list.beforeNext.length, list.worthAnotherLook.length, list.rest.length], [1, 0, 0]);
  const [item] = list.beforeNext;
  assert.deepEqual([item.refresherId, item.topic, item.minutes, item.due], ['f', 'Rows', 3, null]);
  assert.equal(core.refresherList([], now).rest.length, 1);
});

// The line ids an answer carries, in the order shown.
function lineIds(answer) {
  const found = [...(answer?.lines ?? [answer?.line]), answer?.fluency, answer];
  return found.map((l) => (typeof l === 'string' ? l : l?.id)).filter(Boolean);
}

const learners = new URL('teaching/', vectors);
for (const name of fs.readdirSync(learners)) {
  test(`teaching: ${name}`, () => {
    const script = JSON.parse(fs.readFileSync(new URL(name, learners)));
    const core = onDisk();
    for (const topic of script.topics) core.putTopic(topic);
    for (const [i, turn] of script.turns.entries()) {
      core.appendEvents(turn.events);
      const answer = core.teach[turn.ask](turn.args);
      assert.deepEqual(lineIds(answer), turn.lines, `turn ${i} (${turn.ask})`);
      if (turn.expect) check(turn.expect, answer, `turn ${i}`);
    }
  });
}

test('a mix-up is written on the page, and an erased page stays gone', () => {
  const core = onDisk();
  core.putTopic({ topicId: 'rows', name: 'Rows', areaId: 'algebra' });
  const sure = (eventId, at) => {
    const event = answer(eventId, at, false);
    event.answer.confidence = 'CONFIDENCE_HIGH';
    return event;
  };
  core.appendEvents([sure('e1', '2027-01-01T10:00:00Z'), sure('e2', '2027-01-02T10:00:00Z')]);
  const moment = { lesson: { lectureId: 'l1' }, now: ms('2027-01-02T11:00:00Z') };
  const changes = core.teach.pageChanges({ ...moment, topicId: 'rows' });
  assert.deepEqual(changes.map((c) => c.newText), ['Wrong when sure on 1 Jan and 2 Jan.']);
  core.createPage('rows', 'Rows');
  changes.forEach((change, i) =>
    core.editPage({ id: 'rows', ...change, event: { eventId: `p${i}`, at: '2027-01-02T11:00:00Z' } }),
  );
  assert.deepEqual(core.teach.pageChanges({ ...moment, topicId: 'rows' }), []);
  assert.deepEqual(core.teach.checkOrder({ ...moment, checks: ['q', 'r'] }), ['q', 'r']);

  const proposal = {
    ...moment,
    lessonTopics: ['rows'],
    id: 'rows',
    change: { newText: 'Said rows for columns twice on 2 Jan.', evidence: ['e2'] },
    event: { eventId: 'm1', at: '2027-01-02T11:00:00Z' },
  };
  assert.throws(() => core.proposeEdit(proposal), /this lesson/);
  core.appendEvents([{ ...sure('e3', '2027-01-02T10:30:00Z'), context: moment.lesson }]);
  proposal.change.evidence = ['e3'];
  assert.equal(core.proposeEdit(proposal).context.lectureId, 'l1');
  const old = core.loadPage('rows').text;
  core.eraseTopic('rows', moment.now);
  assert.equal(core.mergePages('', old, old, 'rows'), null);
});

test('subjects are named, and erasing takes belief lines from conversations', () => {
  const files = nodeFiles(scratch());
  const core = createCore(files);
  core.putTopic({ topicId: 'rows', name: 'Rows', areaId: 'tfm' });
  assert.equal(core.subjectName('tfm'), 'Rows and related topics');
  assert.equal(core.subjectName('tfm', 'Transformers'), 'Transformers');

  const path = 'learner_repo/conversations/c/L1.jsonl';
  const line = (kind) => `${JSON.stringify({ msg_id: kind, ts: '2027-01-01T00:00:00Z', kind })}\n`;
  files.write(path, line('ask') + line('belief'));
  core.eraseAll(ms('2027-01-02T00:00:00Z'));
  assert.equal(files.read(path), line('ask'));
});

test('nodeFiles stays inside its folder', () => {
  const base = scratch();
  const root = join(base, 'learner');
  const outside = join(base, 'outside');
  fs.mkdirSync(outside);
  fs.writeFileSync(join(outside, 'secret.md'), 'secret');
  const files = nodeFiles(root);
  files.write('notes/mine.md', 'mine');
  fs.symlinkSync(outside, join(root, 'notes/out'));
  fs.symlinkSync(join(outside, 'secret.md'), join(root, 'notes/secret.md'));
  fs.symlinkSync(join(outside, 'new.md'), join(root, 'notes/dangling.md'));

  for (const path of ['../outside/secret.md', '/etc/hostname', 'notes/../../outside/secret.md']) {
    assert.throws(() => files.read(path), /not a path inside/, path);
  }
  for (const path of ['notes/out/secret.md', 'notes/secret.md', 'notes/dangling.md']) {
    assert.throws(() => files.read(path), /leads/, path);
    assert.throws(() => files.write(path, 'x'), /leads/, path);
    assert.throws(() => files.append(path, 'x'), /leads/, path);
  }
  assert.throws(() => files.remove('notes/out/secret.md'), /leads/);
  assert.deepEqual(files.list('notes'), ['notes/mine.md']);
  // Removing a link removes the link, not what it points at.
  files.remove('notes/secret.md');
  assert.equal(fs.readFileSync(join(outside, 'secret.md'), 'utf8'), 'secret');
  assert.deepEqual(fs.readdirSync(outside), ['secret.md']);
});

test('nodeFiles writes privately and keeps the bytes', () => {
  const root = join(scratch(), 'learner');
  const files = nodeFiles(root);
  files.write('a/b.md', '\ufeffone\r\n');
  files.append('a/log.jsonl', '{}\n');
  const mode = (path) => fs.statSync(join(root, path)).mode & 0o777;
  assert.deepEqual([mode(''), mode('a'), mode('a/b.md'), mode('a/log.jsonl')], [0o700, 0o700, 0o600, 0o600]);
  assert.equal(files.read('a/b.md'), '\ufeffone\r\n');
  assert.equal(files.read('a/none.md'), null);
  assert.deepEqual(files.list('a'), ['a/b.md', 'a/log.jsonl']);

  // Rewriting text that isn't UTF-8 would damage it, so it isn't read at all.
  fs.writeFileSync(join(root, 'a/latin1.md'), Buffer.from([0x63, 0xe9]));
  assert.throws(() => files.read('a/latin1.md'));
});

const bytes = (text) => new TextEncoder().encode(text);
const tree = (files) => new Map(Object.entries(files).map(([p, t]) => [p, bytes(t)]));
const text = (merged, path) => new TextDecoder().decode(merged.tree.get(path));

test('merge: an erased line stays erased, and nothing is lost to an empty side', () => {
  const path = 'knowledge/events/2027-01.jsonl';
  const base = tree({ [path]: 'one\ntwo\n' });
  const merged = sync.merge(base, tree({ [path]: 'two\n' }), tree({ [path]: 'one\ntwo\nthree\n' }));
  assert.equal(text(merged, path), 'two\nthree\n');
  assert.deepEqual([merged.bothKept, merged.setAside], [[], []]);
  assert.equal(text(sync.merge(base, new Map(), base), path), 'one\ntwo\n');
  assert.throws(() => sync.merge(base, new Map([[path, 'x']]), base), { code: 'refused' });
  assert.ok(sync.synced(path));
  assert.ok(!sync.synced('local/beliefs.json'));
});

test('merge: two edits of a paragraph and of a picture keep both', () => {
  const page = 'knowledge/wiki/topics/rows.md';
  const picture = 'notes/pages/a.png';
  const side = (words) => tree({ [page]: `${words}\n`, [picture]: words });
  const merged = sync.merge(side('Before.'), side('Mine.'), side('Theirs.'));
  assert.match(text(merged, page), /Mine\./);
  assert.match(text(merged, page), /Theirs\./);
  assert.deepEqual(merged.bothKept, [page]);
  const pictures = [...merged.tree.keys()].filter((p) => p.endsWith('.png'));
  assert.equal(pictures.length, 2);
  assert.equal(text(merged, picture), 'Mine.');
  assert.ok(pictures.some((p) => text(merged, p) === 'Theirs.'));
});

test('merge: the host resolves learner_state.json, or theirs is set aside', () => {
  const path = 'state/c1/learner_state.json';
  const side = (value) => tree({ [path]: value });
  const sides = [side('0'), side('1'), side('2')];
  const merged = sync.merge(...sides, ({ path: at, base, ours, theirs }) => {
    const read = (t) => new TextDecoder().decode(t.get(at));
    return bytes(read(base) + read(ours) + read(theirs));
  });
  assert.equal(text(merged, path), '012');
  assert.deepEqual(merged.setAside, []);

  const kept = sync.merge(...sides);
  assert.equal(text(kept, path), '1');
  assert.deepEqual(kept.setAside, [{ path, content: bytes('2') }]);
  const broken = () => {
    throw new Error('no journal');
  };
  assert.throws(() => sync.merge(...sides, broken), /no journal/);
});
