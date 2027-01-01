// Types for index.mjs. Records are in proto JSON shape, so fields holding their default
// value (0, false, "", empty list) are left out.
import type {
  AnchorJson,
  BeliefJson,
  CalibrationJson,
  ContextJson,
  EventJson,
  FluencyJson,
  NudgeKindJson,
  ReasonJson,
  RefresherJson,
  RefresherReasonJson,
  TopicJson,
} from './knowledge_pb.js';

export type {
  AnchorJson,
  BeliefJson,
  ContextJson,
  EventJson,
  RefresherJson,
  TopicJson,
} from './knowledge_pb.js';

/** UTC milliseconds since 1970. */
export type Millis = number;

/** Paths are relative, use `/` and never contain `..`. Every method is synchronous. */
export interface Files {
  /** `null` when there is no such file. */
  read(path: string): string | null | undefined;
  /** Replaces the file completely or not at all, and creates missing folders. */
  write(path: string, text: string): void;
  append(path: string, lines: string): void;
  /** Does nothing when there is no such file. */
  remove(path: string): void;
  /** Files under a folder, at any depth, sorted. */
  list(folder: string): string[];
}

/** Every method may throw this. `refused` messages may be shown to the teacher. */
export interface CoreError extends Error {
  code: 'refused' | 'files';
}

export interface Records<T> {
  items: T[];
  unreadable: number;
}

export interface AreaBelief {
  areaId: string;
  calibration: CalibrationJson;
  overconfident: boolean;
  underconfident: boolean;
  declared: FluencyJson;
  shown: FluencyJson;
  pace: number;
  recalls: number;
  /** Days that topics here have typically been lasting; null with too little to go on. */
  lastingDays: number | null;
  /** What the next shown level still takes; null at the highest. */
  nextLevel: {
    level: FluencyJson;
    answers: number;
    topics: number;
    recalls: number;
    right: number;
  } | null;
  reasons: ReasonJson[];
}

export interface Beliefs {
  /** Goes up when the rules change; saved beliefs of another version are stale. */
  version: number;
  topics: BeliefJson[];
  areas: AreaBelief[];
  helps: { kind: string; uses: number; followedByRight: number; reasons: ReasonJson[] }[];
  mixUps: { topicId: string; reasons: ReasonJson[] }[];
}

export interface Returning {
  verdict: 'CheckFirst' | 'StillThere' | 'Faded' | 'Lost' | 'NeverSettled';
  reasons: ReasonJson[];
}

export interface Proposal {
  topicId: string;
  reason: RefresherReasonJson;
  minutes: number;
  reasons: ReasonJson[];
}

/** One topic on the "what your teacher knows" screen. */
export interface TopicSummary {
  topicId: string;
  name: string;
  areaId: string;
  state: BeliefJson['state'];
  /** The state as the teacher is told it. */
  words: string;
  /** Such as "20 Nov, 42 days ago". */
  lastUsed: string | null;
  returning: Returning['verdict'] | null;
  weak: boolean;
  reasons: ReasonJson[];
}

export interface RefresherItem {
  refresherId: string;
  topicId: string;
  topic: string;
  minutes: number;
  reason: RefresherReasonJson;
  due: Millis | null;
  lastUsed: string | null;
}

/** The waiting refreshers, each group with the least remembered first. */
export interface RefresherList {
  /** On topics the next lesson builds on. */
  beforeNext: RefresherItem[];
  /** Lost, never settled or weak. */
  worthAnotherLook: RefresherItem[];
  rest: RefresherItem[];
  /** Newest first. */
  doneLately: RefresherItem[];
}

export type LineId =
  | 'F1' | 'F2' | 'F3' | 'A1' | 'A2' | 'O1' | 'O2' | 'O3' | 'S1' | 'S2' | 'S3' | 'S4'
  | 'V1' | 'V2' | 'V3' | 'V4' | 'W1' | 'C1' | 'C2' | 'C3' | 'M1' | 'M2' | 'H1' | 'NPlan' | 'NOne';

/** A line of the app's UX §8.9 to say, with what goes into its blanks. */
export interface Line {
  id: LineId;
  topicId: string | null;
  areaId: string | null;
  /** C1, C2: sure answers wrong. C3: unsure right. M1, M2: right without help. W1: days wrong. */
  count: number | null;
  /** What `count` is out of. NOne: how many wait. */
  of: number | null;
  /** Time away, in days. */
  days: number | null;
  /** Such as "20 Nov": when last used, for W1 when last wrong. */
  date: string | null;
  minutes: number | null;
  /** M1, M2: what the learner said. */
  declared: FluencyJson | null;
}

/** When a teaching question is asked, and of which lesson. */
export interface Moment {
  /** The lesson being taught, or the next one when asked from Today. */
  lesson: ContextJson;
  /** All of that lesson's topics. */
  lessonTopics?: string[];
  now: Millis;
  utcOffsetMinutes?: number;
  /** Suggestions are on. Off unless said. */
  nudges?: boolean;
  /** Every answer is empty while paused. */
  paused?: boolean;
}

/**
 * What the teacher does differently. Nothing is recorded: append what you showed (`told`,
 * `nudge`, `declared`, `refresher`), with the lesson in the event's context.
 */
export interface Teach {
  today(args: Moment & { alsoWaiting?: number }): {
    line: Line | null;
    refresher: RefresherItem | null;
    leads: boolean;
    waiting: number;
  };
  opening(args: Moment): { lines: Line[]; refresher: RefresherItem | null; fluency: Line | null };
  fluencyReply(args: Moment & { level: FluencyJson }): 'F2' | 'F3' | null;
  /**
   * Ask when the step opens. The topics are the step's. `hasCheck`: the step has a check not
   * yet answered; without it no check is offered first. When `beforeThis` is shown, append a
   * `told` with line id `BeforeThis`, the topic, and the step in the context.
   */
  step(args: Moment & { stepTopics: string[]; hasCheck?: boolean }): {
    line: Line | null;
    depth: FluencyJson;
    checkFirst: boolean;
    oneMoreCheck: string | null;
    returnCheck: string | null;
    beforeThis: string | null;
  };
  beforeReveal(args: Moment & { topics: string[]; confidence: 'CONFIDENCE_LOW' | 'CONFIDENCE_MEDIUM' | 'CONFIDENCE_HIGH' }): Line | null;
  /**
   * After the answer's event is appended. `moreChecks`: others of the same run follow, so there
   * is no verdict yet. `askAgain` asks for another check, never the same one.
   */
  afterAnswer(
    args: Moment & { answerEventId: string; triedFirst?: boolean; moreChecks?: boolean },
  ): {
    line: Line | null;
    foldExplanation: boolean;
    dropOneMoreCheck: boolean;
    showBridge: boolean;
    askAgain: boolean;
  };
  /** The closing line of a refresher run on a topic. */
  closing(args: Moment & { topicId: string }): Line | null;
  lostMe(args: Moment): { line: Line; kind: string } | null;
  recap(args: Moment): Line | null;
  /** Never answered first, then longest ago. A refresher asks the first one to three. */
  checkOrder(args: Moment & { checks: string[] }): string[];
  /**
   * The `editPage` calls, in order, that bring a topic's page up to date after an answer or a
   * refresher; `line` is what was just said. `createPage` first when there is none.
   */
  pageChanges(args: Moment & { topicId: string; line?: Line | null }): {
    section: string;
    oldText: string;
    newText: string;
    evidence: string[];
  }[];
}

export interface ContextRequest {
  lesson: ContextJson;
  /** The topics of this step, or of the whole lesson when it is being closed. */
  topicIds: string[];
  /** `everything` only for a model on this device or a provider the learner agreed to. */
  share?: 'everything' | 'beliefsOnly';
  nudges?: boolean;
  /** Lists this lesson's event ids, to cite as evidence. */
  pageWriting?: boolean;
  now: Millis;
  /** Minutes ahead of UTC where the learner is. The newest event's when not given. */
  utcOffsetMinutes?: number;
}

/** A page or note, as sent: escaped and possibly cut. */
export interface Shared {
  id: string;
  title: string;
  text: string;
}

export interface LearnerContext {
  /** Everything below, as the teacher prompt expects it. */
  text: string;
  topics: {
    topicId: string;
    name: string;
    prerequisite: boolean;
    state: string;
    /** Such as "20 Nov, 42 days ago". */
    lastUsed: string | null;
    returning: string | null;
    reasons: ReasonJson[];
  }[];
  subjects: AreaBelief[];
  helps: Beliefs['helps'];
  beliefs: string;
  learnerPage: Shared | null;
  topicPages: Shared[];
  notes: Shared[];
  leftOut: number;
  refresher: {
    refresherId: string;
    topicId: string;
    topic: string;
    minutes: number;
    why: string;
  } | null;
  nudge: { kind: string; why: string } | null;
}

export type Labels = Record<string, string[]>;

export interface Page {
  id: string;
  labels: Labels;
  text: string;
}

export interface Note extends Page {
  path: string;
  body: string;
}

export interface Sentence {
  section: string;
  text: string;
  teacher: boolean;
}

export interface PageEditRequest {
  id: string;
  section: string;
  /** Empty to add a sentence. */
  oldText: string;
  /** Empty to remove one. */
  newText: string;
  evidence: string[];
  /** The new event's `eventId` and `at`, and `source` or `context` if wanted. */
  event: Partial<EventJson> & { eventId: string; at: string };
}

export type Place =
  | { place: 'areas' }
  | { place: 'lost' }
  /** String indices into the text given. */
  | { place: 'text'; start: number; end: number };

export type Kind = 'page' | 'note' | 'highlight' | 'question';

export interface Hit {
  kind: Kind;
  id: string;
  path: string;
  title: string;
  /** The matching words are between `[` and `]`. */
  snippet: string;
}

export interface Erased {
  removedFiles: string[];
  changedFiles: string[];
  eventsRemoved: number;
  eventsEdited: number;
  anchorsLeft: string[];
  notesLeft: string[];
  unreadableMentions: number;
}

export interface Core {
  teach: Teach;
  appendEvent(event: EventJson): void;
  /** One write per month. Events already there are not repeated. None are written if any is refused. */
  appendEvents(events: EventJson[]): void;
  readEvents(range?: { from?: Millis; to?: Millis }): Records<EventJson>;

  beliefs(now: Millis): Beliefs;
  /** Every topic with evidence, by area and name. */
  overview(now: Millis, utcOffsetMinutes?: number): TopicSummary[];
  refresherList(nextLessonTopics: string[], now: Millis, utcOffsetMinutes?: number): RefresherList;
  expectedRecall(topicId: string, now: Millis): number | null;
  returning(topicId: string, now: Millis): Returning | null;
  proposeRefreshers(nextLessonTopics: string[], now: Millis): Proposal[];
  backlog(): RefresherJson[];
  offerRefresher(lesson: ContextJson, now: Millis): RefresherJson | null;
  allowedNudge(lesson: ContextJson, kind: NudgeKindJson): boolean;
  context(request: ContextRequest): LearnerContext;

  readTopics(): Records<TopicJson>;
  putTopic(topic: TopicJson): void;
  removeTopic(id: string): void;
  /** The course's title for the subject, else one from its first topic; never the id. */
  subjectName(areaId: string, title?: string): string;

  loadPage(id: string): Page | null;
  createPage(id: string, name: string, area?: string): Page;
  pageSentences(id: string): Sentence[];
  /** Changes the page and appends the `PageEdit` event, which is returned. */
  editPage(edit: PageEditRequest): EventJson;
  /**
   * A sentence a model proposes, for the page of one of `lessonTopics`, citing this lesson's
   * events on that topic. At most two are kept per lesson; refusals say why in plain words.
   */
  proposeEdit(
    proposal: Moment & {
      id: string;
      change: { section?: string; oldText?: string; newText: string; evidence: string[] };
      /** The new event's id, time and source; its context is the lesson. */
      event: EventJson;
    },
  ): EventJson;
  mergePages(base: string, ours: string, theirs: string): string;
  /** Leaves out a copy from before the page was erased; null when both are. */
  mergePages(base: string, ours: string, theirs: string, id: string): string | null;
  writeIndex(): void;

  createNote(note: {
    slug: string;
    labels?: Record<string, string>;
    body?: string;
    now: Millis;
    /** Minutes ahead of UTC where the learner is; dates the note. */
    utcOffsetMinutes?: number;
  }): Note;
  listNotes(): Note[];
  readNote(id: string): Note | null;

  readAnchors(source: string): Records<AnchorJson>;
  /** Give a new anchor `created` and `utcOffsetMinutes`; later puts keep them. */
  putAnchor(source: string, anchor: AnchorJson): void;
  removeAnchor(source: string, anchorId: string): void;
  findAnchor(anchor: AnchorJson, text: string, version: string): Place;

  updateIndex(): void;
  /** Brings the in-memory index up to date first. */
  search(query: string, options?: { kinds?: Kind[]; limit?: number }): Hit[];
  eraseTopic(id: string, now: Millis): Erased;
  /** Events, topics and pages. The learner's notes stay. */
  eraseAll(now: Millis): Erased;
  /** Takes erased lines that a merge brought back off the disk. They are ignored either way. */
  sweepErased(): Erased;

  close(): void;
}

/** The synced files, by path inside `learner_repo/`. */
export type Tree = Map<string, Uint8Array>;

export interface Conflict {
  path: string;
  /** The trees as given, to read what belongs with the file. */
  base: Tree;
  ours: Tree;
  theirs: Tree;
}

export interface Merged {
  tree: Tree;
  /** Pages and notes where both texts of some passage were kept. */
  bothKept: string[];
  /** Theirs of each file the tree does not hold, which the host must keep. */
  setAside: { path: string; content: Uint8Array }[];
}

/** Merging for a host that does its own Git. */
export const sync: {
  /** Whether a path inside `learner_repo/` may leave the device. Give `merge` only these. */
  synced(path: string): boolean;
  /**
   * The tree two sides agree on, given the one they last shared. `base` is ignored when either
   * side is empty, so a new or lost side deletes nothing. `resolve` merges the files only the
   * host understands, such as `state/<course>/learner_state.json`; nothing keeps ours.
   */
  merge(
    base: Tree,
    ours: Tree,
    theirs: Tree,
    resolve?: (conflict: Conflict) => Uint8Array | null | undefined,
  ): Merged;
};

export function createCore(files: Files): Core;
export function nodeFiles(root: string): Files;
