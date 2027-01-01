// The core for Node. Built by tools/build-wasm.sh, which puts this beside the WebAssembly.
import { randomBytes } from 'node:crypto';
import * as fs from 'node:fs';
import { dirname, join, sep } from 'node:path';

import { Core, initSync, merge, synced } from './core.js';

initSync({ module: fs.readFileSync(new URL('./core_bg.wasm', import.meta.url)) });

// An error the WebAssembly threw, as an `Error` with its code.
const asError = (thrown) => {
  if (typeof thrown !== 'string') return thrown;
  const { code, message } = JSON.parse(thrown);
  return Object.assign(new Error(message), { code });
};

/** Merging for a host that does its own Git; it needs no files. */
export const sync = {
  synced: (path) => synced(path),

  merge(base, ours, theirs, resolve = () => null) {
    // What the callback throws is thrown on after the merge, whose answer is then dropped.
    let failed;
    const guarded = (conflict) => {
      try {
        const answer = resolve(conflict) ?? null;
        if (answer !== null && !(answer instanceof Uint8Array)) {
          throw new TypeError('resolve gives a Uint8Array, or nothing to keep ours');
        }
        return answer;
      } catch (error) {
        failed ??= { error };
        return null;
      }
    };
    let merged;
    try {
      merged = merge(base, ours, theirs, guarded);
    } catch (thrown) {
      throw asError(thrown);
    }
    if (failed) throw failed.error;
    return merged;
  },
};

/** The core over an object with read, write, append, remove and list. */
export function createCore(files) {
  // The Rust side takes errors as strings and listings as JSON.
  const guard = (work) => {
    try {
      return work();
    } catch (error) {
      throw String(error?.message ?? error);
    }
  };
  const core = new Core({
    read: (path) => guard(() => files.read(path) ?? undefined),
    write: (path, text) => guard(() => void files.write(path, text)),
    append: (path, lines) => guard(() => void files.append(path, lines)),
    remove: (path) => guard(() => void files.remove(path)),
    list: (folder) => guard(() => JSON.stringify(files.list(folder))),
  });

  const call = (op, input = {}) => {
    let output;
    try {
      output = core.call(op, JSON.stringify(input));
    } catch (thrown) {
      throw asError(thrown);
    }
    return JSON.parse(output);
  };

  const questions = [
    'today',
    'opening',
    'fluencyReply',
    'step',
    'beforeReveal',
    'afterAnswer',
    'closing',
    'lostMe',
    'recap',
    'checkOrder',
  ];
  const teach = Object.fromEntries(
    questions.map((question) => [question, (args) => call('teach', { question, args })]),
  );

  return {
    teach: { ...teach, pageChanges: (args) => call('pageChanges', args) },
    appendEvent: (event) => void call('appendEvent', event),
    appendEvents: (events) => void call('appendEvents', events),
    readEvents: ({ from, to } = {}) => call('readEvents', { from, to }),

    beliefs: (now) => call('beliefs', { now }),
    expectedRecall: (topicId, now) => call('expectedRecall', { topicId, now }),
    returning: (topicId, now) => call('returning', { topicId, now }),
    proposeRefreshers: (nextLessonTopics, now) =>
      call('proposeRefreshers', { nextLessonTopics, now }),
    backlog: () => call('backlog'),
    offerRefresher: (lesson, now) => call('offerRefresher', { lesson, now }),
    allowedNudge: (lesson, kind) => call('allowedNudge', { lesson, kind }),
    overview: (now, utcOffsetMinutes) => call('overview', { now, utcOffsetMinutes }),
    refresherList: (nextLessonTopics, now, utcOffsetMinutes) =>
      call('refresherList', { nextLessonTopics, now, utcOffsetMinutes }),
    // Nothing is shared and nothing extra is asked for unless the caller says so.
    context: ({ share = 'beliefsOnly', nudges = false, pageWriting = false, ...request }) =>
      call('context', { share, nudges, pageWriting, ...request }),

    readTopics: () => call('readTopics'),
    subjectName: (areaId, title) => call('subjectName', { areaId, title }),
    putTopic: (topic) => void call('putTopic', topic),
    removeTopic: (id) => void call('removeTopic', { id }),

    loadPage: (id) => call('loadPage', { id }),
    createPage: (id, name, area) => call('createPage', { id, name, area }),
    pageSentences: (id) => call('pageSentences', { id }),
    editPage: (edit) => call('editPage', edit),
    proposeEdit: (proposal) => call('proposeEdit', proposal),
    mergePages: (base, ours, theirs, id) => call('mergePages', { base, ours, theirs, id }),
    writeIndex: () => void call('writeIndex'),

    createNote: ({ slug, labels = {}, body = '', now, utcOffsetMinutes }) =>
      call('createNote', { slug, labels: Object.entries(labels), body, now, utcOffsetMinutes }),
    listNotes: () => call('listNotes'),
    readNote: (id) => call('readNote', { id }),

    readAnchors: (source) => call('readAnchors', { source }),
    putAnchor: (source, anchor) => void call('putAnchor', { source, anchor }),
    removeAnchor: (source, anchorId) => void call('removeAnchor', { source, anchorId }),
    findAnchor: (anchor, text, version) => call('findAnchor', { anchor, text, version }),

    updateIndex: () => void call('updateIndex'),
    search: (query, { kinds = [], limit = 20 } = {}) => call('search', { query, kinds, limit }),
    eraseTopic: (id, now) => call('eraseTopic', { id, now }),
    eraseAll: (now) => call('eraseAll', { now }),
    sweepErased: () => call('sweepErased'),

    /** Frees the WebAssembly memory of this core, including its search index. */
    close: () => core.free(),
  };
}

const TEMPORARY = /^\..*\.[0-9a-f]{12}\.tmp$/;
const utf8 = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });

const lstat = (path) => fs.lstatSync(path, { throwIfNoEntry: false });

/** The learner folder on disk. Nothing outside `root` can be read or changed through it. */
export function nodeFiles(root) {
  fs.mkdirSync(root, { recursive: true, mode: 0o700 });
  const top = fs.realpathSync(root);
  const inside = (path) => path === top || path.startsWith(top.endsWith(sep) ? top : top + sep);

  // Follows a symlink, if that stays inside.
  const follow = (path) => {
    if (!lstat(path)?.isSymbolicLink()) return path;
    let real;
    try {
      real = fs.realpathSync(path);
    } catch {
      throw new Error(`a link that leads nowhere: ${path}`);
    }
    if (!inside(real)) throw new Error(`a link that leads outside the learner folder: ${path}`);
    return real;
  };

  // The place on disk, with every folder on the way checked. The last part is not followed.
  const locate = (path) => {
    const parts = path.split('/');
    if (parts.some((p) => p === '' || p === '.' || p === '..' || /[\\:\0]/.test(p))) {
      throw new Error(`not a path inside the learner folder: ${path}`);
    }
    const name = parts.pop();
    const folder = parts.reduce((at, part) => follow(join(at, part)), top);
    return join(folder, name);
  };

  const makeFolder = (file) => fs.mkdirSync(dirname(file), { recursive: true, mode: 0o700 });

  return {
    read(path) {
      const file = follow(locate(path));
      return lstat(file) ? utf8.decode(fs.readFileSync(file)) : null;
    },

    write(path, text) {
      const file = follow(locate(path));
      makeFolder(file);
      const temporary = join(dirname(file), `.write.${randomBytes(6).toString('hex')}.tmp`);
      try {
        fs.writeFileSync(temporary, text, { flag: 'wx', mode: 0o600 });
        fs.renameSync(temporary, file);
      } finally {
        fs.rmSync(temporary, { force: true });
      }
    },

    append(path, lines) {
      const file = follow(locate(path));
      makeFolder(file);
      fs.appendFileSync(file, lines, { mode: 0o600 });
    },

    remove(path) {
      fs.rmSync(locate(path), { force: true });
    },

    list(folder) {
      const found = [];
      const walk = (real, name, above) => {
        for (const entry of fs.readdirSync(real, { withFileTypes: true })) {
          if (TEMPORARY.test(entry.name)) continue;
          let path = join(real, entry.name);
          let kind = entry;
          if (entry.isSymbolicLink()) {
            // A link that leads out is not part of the folder.
            try {
              path = follow(path);
            } catch {
              continue;
            }
            kind = fs.statSync(path);
          }
          const child = `${name}/${entry.name}`;
          if (kind.isFile()) found.push(child);
          else if (kind.isDirectory() && !above.has(path)) {
            walk(path, child, new Set(above).add(path));
          }
        }
      };
      const start = follow(locate(folder));
      if (lstat(start)?.isDirectory()) walk(start, folder, new Set([start]));
      return found.sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
    },
  };
}
