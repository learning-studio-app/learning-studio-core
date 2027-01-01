// This is a generated file - do not edit.
//
// Generated from learning_studio/v1/knowledge.proto.

// @dart = 3.3

// ignore_for_file: annotate_overrides, camel_case_types, comment_references
// ignore_for_file: constant_identifier_names
// ignore_for_file: curly_braces_in_flow_control_structures
// ignore_for_file: deprecated_member_use_from_same_package, library_prefixes
// ignore_for_file: non_constant_identifier_names, prefer_relative_imports

import 'dart:core' as $core;

import 'package:protobuf/protobuf.dart' as $pb;
import 'package:protobuf/well_known_types/google/protobuf/timestamp.pb.dart'
    as $0;

import 'knowledge.pbenum.dart';

export 'package:protobuf/protobuf.dart' show GeneratedMessageGenericExtensions;

export 'knowledge.pbenum.dart';

enum Event_What {
  answer,
  question,
  prediction,
  explanation,
  help,
  exercise,
  declared,
  correction,
  nudge,
  refresher,
  pageEdit,
  noteTaken,
  told,
  notSet
}

/// Layer 1: what happened. Written once, never edited.
class Event extends $pb.GeneratedMessage {
  factory Event({
    $core.String? eventId,
    $0.Timestamp? at,
    Source? source,
    Context? context,
    $core.Iterable<$core.String>? topicIds,
    $core.int? utcOffsetMinutes,
    $core.String? timeZone,
    Answer? answer,
    Question? question,
    Prediction? prediction,
    Explanation? explanation,
    HelpUsed? help,
    Exercise? exercise,
    Declared? declared,
    Correction? correction,
    Nudge? nudge,
    Refresher? refresher,
    PageEdit? pageEdit,
    NoteTaken? noteTaken,
    Told? told,
  }) {
    final result = Event._();
    if (eventId != null) result.eventId = eventId;
    if (at != null) result.at = at;
    if (source != null) result.source = source;
    if (context != null) result.context = context;
    if (topicIds != null) result.topicIds.addAll(topicIds);
    if (utcOffsetMinutes != null) result.utcOffsetMinutes = utcOffsetMinutes;
    if (timeZone != null) result.timeZone = timeZone;
    if (answer != null) result.answer = answer;
    if (question != null) result.question = question;
    if (prediction != null) result.prediction = prediction;
    if (explanation != null) result.explanation = explanation;
    if (help != null) result.help = help;
    if (exercise != null) result.exercise = exercise;
    if (declared != null) result.declared = declared;
    if (correction != null) result.correction = correction;
    if (nudge != null) result.nudge = nudge;
    if (refresher != null) result.refresher = refresher;
    if (pageEdit != null) result.pageEdit = pageEdit;
    if (noteTaken != null) result.noteTaken = noteTaken;
    if (told != null) result.told = told;
    return result;
  }

  Event._();

  factory Event.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Event()..mergeFromBuffer(data, registry);
  factory Event.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Event()..mergeFromJson(json, registry);

  static const $core.Map<$core.int, Event_What> _Event_WhatByTag = {
    10: Event_What.answer,
    11: Event_What.question,
    12: Event_What.prediction,
    13: Event_What.explanation,
    14: Event_What.help,
    15: Event_What.exercise,
    16: Event_What.declared,
    17: Event_What.correction,
    18: Event_What.nudge,
    19: Event_What.refresher,
    20: Event_What.pageEdit,
    21: Event_What.noteTaken,
    22: Event_What.told,
    0: Event_What.notSet
  };
  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Event',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Event.$_createMessage)
    ..oo(0, [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22])
    ..aOS(1, _omitFieldNames ? '' : 'eventId')
    ..aOM<$0.Timestamp>(2, _omitFieldNames ? '' : 'at',
        subBuilder: $0.Timestamp.$_createMessage)
    ..aOM<Source>(3, _omitFieldNames ? '' : 'source',
        subBuilder: Source.$_createMessage)
    ..aOM<Context>(4, _omitFieldNames ? '' : 'context',
        subBuilder: Context.$_createMessage)
    ..pPS(5, _omitFieldNames ? '' : 'topicIds')
    ..aI(6, _omitFieldNames ? '' : 'utcOffsetMinutes',
        fieldType: $pb.PbFieldType.OS3)
    ..aOS(7, _omitFieldNames ? '' : 'timeZone')
    ..aOM<Answer>(10, _omitFieldNames ? '' : 'answer',
        subBuilder: Answer.$_createMessage)
    ..aOM<Question>(11, _omitFieldNames ? '' : 'question',
        subBuilder: Question.$_createMessage)
    ..aOM<Prediction>(12, _omitFieldNames ? '' : 'prediction',
        subBuilder: Prediction.$_createMessage)
    ..aOM<Explanation>(13, _omitFieldNames ? '' : 'explanation',
        subBuilder: Explanation.$_createMessage)
    ..aOM<HelpUsed>(14, _omitFieldNames ? '' : 'help',
        subBuilder: HelpUsed.$_createMessage)
    ..aOM<Exercise>(15, _omitFieldNames ? '' : 'exercise',
        subBuilder: Exercise.$_createMessage)
    ..aOM<Declared>(16, _omitFieldNames ? '' : 'declared',
        subBuilder: Declared.$_createMessage)
    ..aOM<Correction>(17, _omitFieldNames ? '' : 'correction',
        subBuilder: Correction.$_createMessage)
    ..aOM<Nudge>(18, _omitFieldNames ? '' : 'nudge',
        subBuilder: Nudge.$_createMessage)
    ..aOM<Refresher>(19, _omitFieldNames ? '' : 'refresher',
        subBuilder: Refresher.$_createMessage)
    ..aOM<PageEdit>(20, _omitFieldNames ? '' : 'pageEdit',
        subBuilder: PageEdit.$_createMessage)
    ..aOM<NoteTaken>(21, _omitFieldNames ? '' : 'noteTaken',
        subBuilder: NoteTaken.$_createMessage)
    ..aOM<Told>(22, _omitFieldNames ? '' : 'told',
        subBuilder: Told.$_createMessage)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Event clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Event copyWith(void Function(Event) updates) =>
      super.copyWith((message) => updates(message as Event)) as Event;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Event() / Event.new instead')
  static Event create() => Event._();
  static $pb.GeneratedMessage $_createMessage() => Event._();
  @$core.override
  Event createEmptyInstance() => Event._();
  @$core.pragma('dart2js:noInline')
  static Event getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Event>(Event.$_createMessage);
  static Event? _defaultInstance;

  @$pb.TagNumber(10)
  @$pb.TagNumber(11)
  @$pb.TagNumber(12)
  @$pb.TagNumber(13)
  @$pb.TagNumber(14)
  @$pb.TagNumber(15)
  @$pb.TagNumber(16)
  @$pb.TagNumber(17)
  @$pb.TagNumber(18)
  @$pb.TagNumber(19)
  @$pb.TagNumber(20)
  @$pb.TagNumber(21)
  @$pb.TagNumber(22)
  Event_What whichWhat() => _Event_WhatByTag[$_whichOneof(0)]!;
  @$pb.TagNumber(10)
  @$pb.TagNumber(11)
  @$pb.TagNumber(12)
  @$pb.TagNumber(13)
  @$pb.TagNumber(14)
  @$pb.TagNumber(15)
  @$pb.TagNumber(16)
  @$pb.TagNumber(17)
  @$pb.TagNumber(18)
  @$pb.TagNumber(19)
  @$pb.TagNumber(20)
  @$pb.TagNumber(21)
  @$pb.TagNumber(22)
  void clearWhat() => $_clearField($_whichOneof(0));

  @$pb.TagNumber(1)
  $core.String get eventId => $_getSZ(0);
  @$pb.TagNumber(1)
  set eventId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasEventId() => $_has(0);
  @$pb.TagNumber(1)
  void clearEventId() => $_clearField(1);

  @$pb.TagNumber(2)
  $0.Timestamp get at => $_getN(1);
  @$pb.TagNumber(2)
  set at($0.Timestamp value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasAt() => $_has(1);
  @$pb.TagNumber(2)
  void clearAt() => $_clearField(2);
  @$pb.TagNumber(2)
  $0.Timestamp ensureAt() => $_ensure(1);

  @$pb.TagNumber(3)
  Source get source => $_getN(2);
  @$pb.TagNumber(3)
  set source(Source value) => $_setField(3, value);
  @$pb.TagNumber(3)
  $core.bool hasSource() => $_has(2);
  @$pb.TagNumber(3)
  void clearSource() => $_clearField(3);
  @$pb.TagNumber(3)
  Source ensureSource() => $_ensure(2);

  @$pb.TagNumber(4)
  Context get context => $_getN(3);
  @$pb.TagNumber(4)
  set context(Context value) => $_setField(4, value);
  @$pb.TagNumber(4)
  $core.bool hasContext() => $_has(3);
  @$pb.TagNumber(4)
  void clearContext() => $_clearField(4);
  @$pb.TagNumber(4)
  Context ensureContext() => $_ensure(3);

  @$pb.TagNumber(5)
  $pb.PbList<$core.String> get topicIds => $_getList(4);

  /// Minutes ahead of UTC where the learner was, so that "another day" means their day.
  @$pb.TagNumber(6)
  $core.int get utcOffsetMinutes => $_getIZ(5);
  @$pb.TagNumber(6)
  set utcOffsetMinutes($core.int value) => $_setSignedInt32(5, value);
  @$pb.TagNumber(6)
  $core.bool hasUtcOffsetMinutes() => $_has(5);
  @$pb.TagNumber(6)
  void clearUtcOffsetMinutes() => $_clearField(6);

  /// The zone's IANA name, such as America/New_York, when the device knows it.
  @$pb.TagNumber(7)
  $core.String get timeZone => $_getSZ(6);
  @$pb.TagNumber(7)
  set timeZone($core.String value) => $_setString(6, value);
  @$pb.TagNumber(7)
  $core.bool hasTimeZone() => $_has(6);
  @$pb.TagNumber(7)
  void clearTimeZone() => $_clearField(7);

  @$pb.TagNumber(10)
  Answer get answer => $_getN(7);
  @$pb.TagNumber(10)
  set answer(Answer value) => $_setField(10, value);
  @$pb.TagNumber(10)
  $core.bool hasAnswer() => $_has(7);
  @$pb.TagNumber(10)
  void clearAnswer() => $_clearField(10);
  @$pb.TagNumber(10)
  Answer ensureAnswer() => $_ensure(7);

  @$pb.TagNumber(11)
  Question get question => $_getN(8);
  @$pb.TagNumber(11)
  set question(Question value) => $_setField(11, value);
  @$pb.TagNumber(11)
  $core.bool hasQuestion() => $_has(8);
  @$pb.TagNumber(11)
  void clearQuestion() => $_clearField(11);
  @$pb.TagNumber(11)
  Question ensureQuestion() => $_ensure(8);

  @$pb.TagNumber(12)
  Prediction get prediction => $_getN(9);
  @$pb.TagNumber(12)
  set prediction(Prediction value) => $_setField(12, value);
  @$pb.TagNumber(12)
  $core.bool hasPrediction() => $_has(9);
  @$pb.TagNumber(12)
  void clearPrediction() => $_clearField(12);
  @$pb.TagNumber(12)
  Prediction ensurePrediction() => $_ensure(9);

  @$pb.TagNumber(13)
  Explanation get explanation => $_getN(10);
  @$pb.TagNumber(13)
  set explanation(Explanation value) => $_setField(13, value);
  @$pb.TagNumber(13)
  $core.bool hasExplanation() => $_has(10);
  @$pb.TagNumber(13)
  void clearExplanation() => $_clearField(13);
  @$pb.TagNumber(13)
  Explanation ensureExplanation() => $_ensure(10);

  @$pb.TagNumber(14)
  HelpUsed get help => $_getN(11);
  @$pb.TagNumber(14)
  set help(HelpUsed value) => $_setField(14, value);
  @$pb.TagNumber(14)
  $core.bool hasHelp() => $_has(11);
  @$pb.TagNumber(14)
  void clearHelp() => $_clearField(14);
  @$pb.TagNumber(14)
  HelpUsed ensureHelp() => $_ensure(11);

  @$pb.TagNumber(15)
  Exercise get exercise => $_getN(12);
  @$pb.TagNumber(15)
  set exercise(Exercise value) => $_setField(15, value);
  @$pb.TagNumber(15)
  $core.bool hasExercise() => $_has(12);
  @$pb.TagNumber(15)
  void clearExercise() => $_clearField(15);
  @$pb.TagNumber(15)
  Exercise ensureExercise() => $_ensure(12);

  @$pb.TagNumber(16)
  Declared get declared => $_getN(13);
  @$pb.TagNumber(16)
  set declared(Declared value) => $_setField(16, value);
  @$pb.TagNumber(16)
  $core.bool hasDeclared() => $_has(13);
  @$pb.TagNumber(16)
  void clearDeclared() => $_clearField(16);
  @$pb.TagNumber(16)
  Declared ensureDeclared() => $_ensure(13);

  @$pb.TagNumber(17)
  Correction get correction => $_getN(14);
  @$pb.TagNumber(17)
  set correction(Correction value) => $_setField(17, value);
  @$pb.TagNumber(17)
  $core.bool hasCorrection() => $_has(14);
  @$pb.TagNumber(17)
  void clearCorrection() => $_clearField(17);
  @$pb.TagNumber(17)
  Correction ensureCorrection() => $_ensure(14);

  @$pb.TagNumber(18)
  Nudge get nudge => $_getN(15);
  @$pb.TagNumber(18)
  set nudge(Nudge value) => $_setField(18, value);
  @$pb.TagNumber(18)
  $core.bool hasNudge() => $_has(15);
  @$pb.TagNumber(18)
  void clearNudge() => $_clearField(18);
  @$pb.TagNumber(18)
  Nudge ensureNudge() => $_ensure(15);

  @$pb.TagNumber(19)
  Refresher get refresher => $_getN(16);
  @$pb.TagNumber(19)
  set refresher(Refresher value) => $_setField(19, value);
  @$pb.TagNumber(19)
  $core.bool hasRefresher() => $_has(16);
  @$pb.TagNumber(19)
  void clearRefresher() => $_clearField(19);
  @$pb.TagNumber(19)
  Refresher ensureRefresher() => $_ensure(16);

  @$pb.TagNumber(20)
  PageEdit get pageEdit => $_getN(17);
  @$pb.TagNumber(20)
  set pageEdit(PageEdit value) => $_setField(20, value);
  @$pb.TagNumber(20)
  $core.bool hasPageEdit() => $_has(17);
  @$pb.TagNumber(20)
  void clearPageEdit() => $_clearField(20);
  @$pb.TagNumber(20)
  PageEdit ensurePageEdit() => $_ensure(17);

  @$pb.TagNumber(21)
  NoteTaken get noteTaken => $_getN(18);
  @$pb.TagNumber(21)
  set noteTaken(NoteTaken value) => $_setField(21, value);
  @$pb.TagNumber(21)
  $core.bool hasNoteTaken() => $_has(18);
  @$pb.TagNumber(21)
  void clearNoteTaken() => $_clearField(21);
  @$pb.TagNumber(21)
  NoteTaken ensureNoteTaken() => $_ensure(18);

  @$pb.TagNumber(22)
  Told get told => $_getN(19);
  @$pb.TagNumber(22)
  set told(Told value) => $_setField(22, value);
  @$pb.TagNumber(22)
  $core.bool hasTold() => $_has(19);
  @$pb.TagNumber(22)
  void clearTold() => $_clearField(22);
  @$pb.TagNumber(22)
  Told ensureTold() => $_ensure(19);
}

class Answer extends $pb.GeneratedMessage {
  factory Answer({
    $core.String? checkId,
    $core.bool? correct,
    Confidence? confidence,
    $core.String? reasoning,
    $core.int? attempt,
    $core.bool? cued,
    $core.double? expectedRecall,
  }) {
    final result = Answer._();
    if (checkId != null) result.checkId = checkId;
    if (correct != null) result.correct = correct;
    if (confidence != null) result.confidence = confidence;
    if (reasoning != null) result.reasoning = reasoning;
    if (attempt != null) result.attempt = attempt;
    if (cued != null) result.cued = cued;
    if (expectedRecall != null) result.expectedRecall = expectedRecall;
    return result;
  }

  Answer._();

  factory Answer.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Answer()..mergeFromBuffer(data, registry);
  factory Answer.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Answer()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Answer',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Answer.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'checkId')
    ..aOB(2, _omitFieldNames ? '' : 'correct')
    ..aE<Confidence>(3, _omitFieldNames ? '' : 'confidence',
        enumValues: Confidence.values)
    ..aOS(4, _omitFieldNames ? '' : 'reasoning')
    ..aI(5, _omitFieldNames ? '' : 'attempt')
    ..aOB(6, _omitFieldNames ? '' : 'cued')
    ..aD(7, _omitFieldNames ? '' : 'expectedRecall')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Answer clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Answer copyWith(void Function(Answer) updates) =>
      super.copyWith((message) => updates(message as Answer)) as Answer;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Answer() / Answer.new instead')
  static Answer create() => Answer._();
  static $pb.GeneratedMessage $_createMessage() => Answer._();
  @$core.override
  Answer createEmptyInstance() => Answer._();
  @$core.pragma('dart2js:noInline')
  static Answer getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Answer>(Answer.$_createMessage);
  static Answer? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get checkId => $_getSZ(0);
  @$pb.TagNumber(1)
  set checkId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasCheckId() => $_has(0);
  @$pb.TagNumber(1)
  void clearCheckId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.bool get correct => $_getBF(1);
  @$pb.TagNumber(2)
  set correct($core.bool value) => $_setBool(1, value);
  @$pb.TagNumber(2)
  $core.bool hasCorrect() => $_has(1);
  @$pb.TagNumber(2)
  void clearCorrect() => $_clearField(2);

  @$pb.TagNumber(3)
  Confidence get confidence => $_getN(2);
  @$pb.TagNumber(3)
  set confidence(Confidence value) => $_setField(3, value);
  @$pb.TagNumber(3)
  $core.bool hasConfidence() => $_has(2);
  @$pb.TagNumber(3)
  void clearConfidence() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.String get reasoning => $_getSZ(3);
  @$pb.TagNumber(4)
  set reasoning($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasReasoning() => $_has(3);
  @$pb.TagNumber(4)
  void clearReasoning() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.int get attempt => $_getIZ(4);
  @$pb.TagNumber(5)
  set attempt($core.int value) => $_setSignedInt32(4, value);
  @$pb.TagNumber(5)
  $core.bool hasAttempt() => $_has(4);
  @$pb.TagNumber(5)
  void clearAttempt() => $_clearField(5);

  @$pb.TagNumber(6)
  $core.bool get cued => $_getBF(5);
  @$pb.TagNumber(6)
  set cued($core.bool value) => $_setBool(5, value);
  @$pb.TagNumber(6)
  $core.bool hasCued() => $_has(5);
  @$pb.TagNumber(6)
  void clearCued() => $_clearField(6);

  @$pb.TagNumber(7)
  $core.double get expectedRecall => $_getN(6);
  @$pb.TagNumber(7)
  set expectedRecall($core.double value) => $_setDouble(6, value);
  @$pb.TagNumber(7)
  $core.bool hasExpectedRecall() => $_has(6);
  @$pb.TagNumber(7)
  void clearExpectedRecall() => $_clearField(7);
}

/// Layer 2: what it suggests. Calculated, never typed in, safe to delete.
class Belief extends $pb.GeneratedMessage {
  factory Belief({
    $core.String? topicId,
    $core.double? mastery,
    $core.double? recallNow,
    TopicState? state,
    Calibration? calibration,
    Fluency? declared,
    Fluency? shown,
    $core.Iterable<Reason>? reasons,
    Fading? fading,
  }) {
    final result = Belief._();
    if (topicId != null) result.topicId = topicId;
    if (mastery != null) result.mastery = mastery;
    if (recallNow != null) result.recallNow = recallNow;
    if (state != null) result.state = state;
    if (calibration != null) result.calibration = calibration;
    if (declared != null) result.declared = declared;
    if (shown != null) result.shown = shown;
    if (reasons != null) result.reasons.addAll(reasons);
    if (fading != null) result.fading = fading;
    return result;
  }

  Belief._();

  factory Belief.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Belief()..mergeFromBuffer(data, registry);
  factory Belief.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Belief()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Belief',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Belief.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'topicId')
    ..aD(2, _omitFieldNames ? '' : 'mastery')
    ..aD(3, _omitFieldNames ? '' : 'recallNow')
    ..aE<TopicState>(4, _omitFieldNames ? '' : 'state',
        enumValues: TopicState.values)
    ..aOM<Calibration>(5, _omitFieldNames ? '' : 'calibration',
        subBuilder: Calibration.$_createMessage)
    ..aE<Fluency>(6, _omitFieldNames ? '' : 'declared',
        enumValues: Fluency.values)
    ..aE<Fluency>(7, _omitFieldNames ? '' : 'shown', enumValues: Fluency.values)
    ..pPM<Reason>(8, _omitFieldNames ? '' : 'reasons',
        subBuilder: Reason.$_createMessage)
    ..aOM<Fading>(9, _omitFieldNames ? '' : 'fading',
        subBuilder: Fading.$_createMessage)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Belief clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Belief copyWith(void Function(Belief) updates) =>
      super.copyWith((message) => updates(message as Belief)) as Belief;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Belief() / Belief.new instead')
  static Belief create() => Belief._();
  static $pb.GeneratedMessage $_createMessage() => Belief._();
  @$core.override
  Belief createEmptyInstance() => Belief._();
  @$core.pragma('dart2js:noInline')
  static Belief getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Belief>(Belief.$_createMessage);
  static Belief? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get topicId => $_getSZ(0);
  @$pb.TagNumber(1)
  set topicId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasTopicId() => $_has(0);
  @$pb.TagNumber(1)
  void clearTopicId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.double get mastery => $_getN(1);
  @$pb.TagNumber(2)
  set mastery($core.double value) => $_setDouble(1, value);
  @$pb.TagNumber(2)
  $core.bool hasMastery() => $_has(1);
  @$pb.TagNumber(2)
  void clearMastery() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.double get recallNow => $_getN(2);
  @$pb.TagNumber(3)
  set recallNow($core.double value) => $_setDouble(2, value);
  @$pb.TagNumber(3)
  $core.bool hasRecallNow() => $_has(2);
  @$pb.TagNumber(3)
  void clearRecallNow() => $_clearField(3);

  @$pb.TagNumber(4)
  TopicState get state => $_getN(3);
  @$pb.TagNumber(4)
  set state(TopicState value) => $_setField(4, value);
  @$pb.TagNumber(4)
  $core.bool hasState() => $_has(3);
  @$pb.TagNumber(4)
  void clearState() => $_clearField(4);

  @$pb.TagNumber(5)
  Calibration get calibration => $_getN(4);
  @$pb.TagNumber(5)
  set calibration(Calibration value) => $_setField(5, value);
  @$pb.TagNumber(5)
  $core.bool hasCalibration() => $_has(4);
  @$pb.TagNumber(5)
  void clearCalibration() => $_clearField(5);
  @$pb.TagNumber(5)
  Calibration ensureCalibration() => $_ensure(4);

  @$pb.TagNumber(6)
  Fluency get declared => $_getN(5);
  @$pb.TagNumber(6)
  set declared(Fluency value) => $_setField(6, value);
  @$pb.TagNumber(6)
  $core.bool hasDeclared() => $_has(5);
  @$pb.TagNumber(6)
  void clearDeclared() => $_clearField(6);

  @$pb.TagNumber(7)
  Fluency get shown => $_getN(6);
  @$pb.TagNumber(7)
  set shown(Fluency value) => $_setField(7, value);
  @$pb.TagNumber(7)
  $core.bool hasShown() => $_has(6);
  @$pb.TagNumber(7)
  void clearShown() => $_clearField(7);

  @$pb.TagNumber(8)
  $pb.PbList<Reason> get reasons => $_getList(7);

  @$pb.TagNumber(9)
  Fading get fading => $_getN(8);
  @$pb.TagNumber(9)
  set fading(Fading value) => $_setField(9, value);
  @$pb.TagNumber(9)
  $core.bool hasFading() => $_has(8);
  @$pb.TagNumber(9)
  void clearFading() => $_clearField(9);
  @$pb.TagNumber(9)
  Fading ensureFading() => $_ensure(8);
}

/// How long something lasts for this learner, per topic and per subject.
class Fading extends $pb.GeneratedMessage {
  factory Fading({
    $core.double? stabilityDays,
    $0.Timestamp? expectedBy,
    $core.double? pace,
    $core.int? recalls,
  }) {
    final result = Fading._();
    if (stabilityDays != null) result.stabilityDays = stabilityDays;
    if (expectedBy != null) result.expectedBy = expectedBy;
    if (pace != null) result.pace = pace;
    if (recalls != null) result.recalls = recalls;
    return result;
  }

  Fading._();

  factory Fading.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Fading()..mergeFromBuffer(data, registry);
  factory Fading.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Fading()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Fading',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Fading.$_createMessage)
    ..aD(1, _omitFieldNames ? '' : 'stabilityDays')
    ..aOM<$0.Timestamp>(2, _omitFieldNames ? '' : 'expectedBy',
        subBuilder: $0.Timestamp.$_createMessage)
    ..aD(3, _omitFieldNames ? '' : 'pace')
    ..aI(4, _omitFieldNames ? '' : 'recalls')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Fading clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Fading copyWith(void Function(Fading) updates) =>
      super.copyWith((message) => updates(message as Fading)) as Fading;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Fading() / Fading.new instead')
  static Fading create() => Fading._();
  static $pb.GeneratedMessage $_createMessage() => Fading._();
  @$core.override
  Fading createEmptyInstance() => Fading._();
  @$core.pragma('dart2js:noInline')
  static Fading getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Fading>(Fading.$_createMessage);
  static Fading? _defaultInstance;

  @$pb.TagNumber(1)
  $core.double get stabilityDays => $_getN(0);
  @$pb.TagNumber(1)
  set stabilityDays($core.double value) => $_setDouble(0, value);
  @$pb.TagNumber(1)
  $core.bool hasStabilityDays() => $_has(0);
  @$pb.TagNumber(1)
  void clearStabilityDays() => $_clearField(1);

  @$pb.TagNumber(2)
  $0.Timestamp get expectedBy => $_getN(1);
  @$pb.TagNumber(2)
  set expectedBy($0.Timestamp value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasExpectedBy() => $_has(1);
  @$pb.TagNumber(2)
  void clearExpectedBy() => $_clearField(2);
  @$pb.TagNumber(2)
  $0.Timestamp ensureExpectedBy() => $_ensure(1);

  @$pb.TagNumber(3)
  $core.double get pace => $_getN(2);
  @$pb.TagNumber(3)
  set pace($core.double value) => $_setDouble(2, value);
  @$pb.TagNumber(3)
  $core.bool hasPace() => $_has(2);
  @$pb.TagNumber(3)
  void clearPace() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.int get recalls => $_getIZ(3);
  @$pb.TagNumber(4)
  set recalls($core.int value) => $_setSignedInt32(3, value);
  @$pb.TagNumber(4)
  $core.bool hasRecalls() => $_has(3);
  @$pb.TagNumber(4)
  void clearRecalls() => $_clearField(4);
}

/// One change to the refresher backlog. The backlog is the latest of each.
class Refresher extends $pb.GeneratedMessage {
  factory Refresher({
    $core.String? refresherId,
    $core.String? topicId,
    RefresherReason? reason,
    $core.String? note,
    $core.int? minutes,
    $0.Timestamp? due,
    RefresherStatus? status,
  }) {
    final result = Refresher._();
    if (refresherId != null) result.refresherId = refresherId;
    if (topicId != null) result.topicId = topicId;
    if (reason != null) result.reason = reason;
    if (note != null) result.note = note;
    if (minutes != null) result.minutes = minutes;
    if (due != null) result.due = due;
    if (status != null) result.status = status;
    return result;
  }

  Refresher._();

  factory Refresher.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Refresher()..mergeFromBuffer(data, registry);
  factory Refresher.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Refresher()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Refresher',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Refresher.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'refresherId')
    ..aOS(2, _omitFieldNames ? '' : 'topicId')
    ..aE<RefresherReason>(3, _omitFieldNames ? '' : 'reason',
        enumValues: RefresherReason.values)
    ..aOS(4, _omitFieldNames ? '' : 'note')
    ..aI(5, _omitFieldNames ? '' : 'minutes')
    ..aOM<$0.Timestamp>(6, _omitFieldNames ? '' : 'due',
        subBuilder: $0.Timestamp.$_createMessage)
    ..aE<RefresherStatus>(7, _omitFieldNames ? '' : 'status',
        enumValues: RefresherStatus.values)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Refresher clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Refresher copyWith(void Function(Refresher) updates) =>
      super.copyWith((message) => updates(message as Refresher)) as Refresher;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Refresher() / Refresher.new instead')
  static Refresher create() => Refresher._();
  static $pb.GeneratedMessage $_createMessage() => Refresher._();
  @$core.override
  Refresher createEmptyInstance() => Refresher._();
  @$core.pragma('dart2js:noInline')
  static Refresher getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Refresher>(Refresher.$_createMessage);
  static Refresher? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get refresherId => $_getSZ(0);
  @$pb.TagNumber(1)
  set refresherId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasRefresherId() => $_has(0);
  @$pb.TagNumber(1)
  void clearRefresherId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get topicId => $_getSZ(1);
  @$pb.TagNumber(2)
  set topicId($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasTopicId() => $_has(1);
  @$pb.TagNumber(2)
  void clearTopicId() => $_clearField(2);

  @$pb.TagNumber(3)
  RefresherReason get reason => $_getN(2);
  @$pb.TagNumber(3)
  set reason(RefresherReason value) => $_setField(3, value);
  @$pb.TagNumber(3)
  $core.bool hasReason() => $_has(2);
  @$pb.TagNumber(3)
  void clearReason() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.String get note => $_getSZ(3);
  @$pb.TagNumber(4)
  set note($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasNote() => $_has(3);
  @$pb.TagNumber(4)
  void clearNote() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.int get minutes => $_getIZ(4);
  @$pb.TagNumber(5)
  set minutes($core.int value) => $_setSignedInt32(4, value);
  @$pb.TagNumber(5)
  $core.bool hasMinutes() => $_has(4);
  @$pb.TagNumber(5)
  void clearMinutes() => $_clearField(5);

  @$pb.TagNumber(6)
  $0.Timestamp get due => $_getN(5);
  @$pb.TagNumber(6)
  set due($0.Timestamp value) => $_setField(6, value);
  @$pb.TagNumber(6)
  $core.bool hasDue() => $_has(5);
  @$pb.TagNumber(6)
  void clearDue() => $_clearField(6);
  @$pb.TagNumber(6)
  $0.Timestamp ensureDue() => $_ensure(5);

  @$pb.TagNumber(7)
  RefresherStatus get status => $_getN(6);
  @$pb.TagNumber(7)
  set status(RefresherStatus value) => $_setField(7, value);
  @$pb.TagNumber(7)
  $core.bool hasStatus() => $_has(6);
  @$pb.TagNumber(7)
  void clearStatus() => $_clearField(7);
}

/// Where a highlight, note or drawing belongs in a lesson, paper or article.
class Anchor extends $pb.GeneratedMessage {
  factory Anchor({
    $core.String? anchorId,
    Context? context,
    $core.String? sourceVersion,
    $core.Iterable<Area>? areas,
    $core.String? quote,
    $core.String? before,
    $core.String? after,
    $core.String? noteId,
    $core.String? inkFile,
    $core.Iterable<$core.String>? topicIds,
    $0.Timestamp? created,
    $core.int? utcOffsetMinutes,
  }) {
    final result = Anchor._();
    if (anchorId != null) result.anchorId = anchorId;
    if (context != null) result.context = context;
    if (sourceVersion != null) result.sourceVersion = sourceVersion;
    if (areas != null) result.areas.addAll(areas);
    if (quote != null) result.quote = quote;
    if (before != null) result.before = before;
    if (after != null) result.after = after;
    if (noteId != null) result.noteId = noteId;
    if (inkFile != null) result.inkFile = inkFile;
    if (topicIds != null) result.topicIds.addAll(topicIds);
    if (created != null) result.created = created;
    if (utcOffsetMinutes != null) result.utcOffsetMinutes = utcOffsetMinutes;
    return result;
  }

  Anchor._();

  factory Anchor.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Anchor()..mergeFromBuffer(data, registry);
  factory Anchor.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Anchor()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Anchor',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Anchor.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'anchorId')
    ..aOM<Context>(2, _omitFieldNames ? '' : 'context',
        subBuilder: Context.$_createMessage)
    ..aOS(3, _omitFieldNames ? '' : 'sourceVersion')
    ..pPM<Area>(4, _omitFieldNames ? '' : 'areas',
        subBuilder: Area.$_createMessage)
    ..aOS(5, _omitFieldNames ? '' : 'quote')
    ..aOS(6, _omitFieldNames ? '' : 'before')
    ..aOS(7, _omitFieldNames ? '' : 'after')
    ..aOS(8, _omitFieldNames ? '' : 'noteId')
    ..aOS(9, _omitFieldNames ? '' : 'inkFile')
    ..pPS(10, _omitFieldNames ? '' : 'topicIds')
    ..aOM<$0.Timestamp>(11, _omitFieldNames ? '' : 'created',
        subBuilder: $0.Timestamp.$_createMessage)
    ..aI(12, _omitFieldNames ? '' : 'utcOffsetMinutes',
        fieldType: $pb.PbFieldType.OS3)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Anchor clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Anchor copyWith(void Function(Anchor) updates) =>
      super.copyWith((message) => updates(message as Anchor)) as Anchor;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Anchor() / Anchor.new instead')
  static Anchor create() => Anchor._();
  static $pb.GeneratedMessage $_createMessage() => Anchor._();
  @$core.override
  Anchor createEmptyInstance() => Anchor._();
  @$core.pragma('dart2js:noInline')
  static Anchor getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Anchor>(Anchor.$_createMessage);
  static Anchor? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get anchorId => $_getSZ(0);
  @$pb.TagNumber(1)
  set anchorId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasAnchorId() => $_has(0);
  @$pb.TagNumber(1)
  void clearAnchorId() => $_clearField(1);

  @$pb.TagNumber(2)
  Context get context => $_getN(1);
  @$pb.TagNumber(2)
  set context(Context value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasContext() => $_has(1);
  @$pb.TagNumber(2)
  void clearContext() => $_clearField(2);
  @$pb.TagNumber(2)
  Context ensureContext() => $_ensure(1);

  @$pb.TagNumber(3)
  $core.String get sourceVersion => $_getSZ(2);
  @$pb.TagNumber(3)
  set sourceVersion($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasSourceVersion() => $_has(2);
  @$pb.TagNumber(3)
  void clearSourceVersion() => $_clearField(3);

  @$pb.TagNumber(4)
  $pb.PbList<Area> get areas => $_getList(3);

  @$pb.TagNumber(5)
  $core.String get quote => $_getSZ(4);
  @$pb.TagNumber(5)
  set quote($core.String value) => $_setString(4, value);
  @$pb.TagNumber(5)
  $core.bool hasQuote() => $_has(4);
  @$pb.TagNumber(5)
  void clearQuote() => $_clearField(5);

  @$pb.TagNumber(6)
  $core.String get before => $_getSZ(5);
  @$pb.TagNumber(6)
  set before($core.String value) => $_setString(5, value);
  @$pb.TagNumber(6)
  $core.bool hasBefore() => $_has(5);
  @$pb.TagNumber(6)
  void clearBefore() => $_clearField(6);

  @$pb.TagNumber(7)
  $core.String get after => $_getSZ(6);
  @$pb.TagNumber(7)
  set after($core.String value) => $_setString(6, value);
  @$pb.TagNumber(7)
  $core.bool hasAfter() => $_has(6);
  @$pb.TagNumber(7)
  void clearAfter() => $_clearField(7);

  @$pb.TagNumber(8)
  $core.String get noteId => $_getSZ(7);
  @$pb.TagNumber(8)
  set noteId($core.String value) => $_setString(7, value);
  @$pb.TagNumber(8)
  $core.bool hasNoteId() => $_has(7);
  @$pb.TagNumber(8)
  void clearNoteId() => $_clearField(8);

  @$pb.TagNumber(9)
  $core.String get inkFile => $_getSZ(8);
  @$pb.TagNumber(9)
  set inkFile($core.String value) => $_setString(8, value);
  @$pb.TagNumber(9)
  $core.bool hasInkFile() => $_has(8);
  @$pb.TagNumber(9)
  void clearInkFile() => $_clearField(9);

  @$pb.TagNumber(10)
  $pb.PbList<$core.String> get topicIds => $_getList(9);

  @$pb.TagNumber(11)
  $0.Timestamp get created => $_getN(10);
  @$pb.TagNumber(11)
  set created($0.Timestamp value) => $_setField(11, value);
  @$pb.TagNumber(11)
  $core.bool hasCreated() => $_has(10);
  @$pb.TagNumber(11)
  void clearCreated() => $_clearField(11);
  @$pb.TagNumber(11)
  $0.Timestamp ensureCreated() => $_ensure(10);

  @$pb.TagNumber(12)
  $core.int get utcOffsetMinutes => $_getIZ(11);
  @$pb.TagNumber(12)
  set utcOffsetMinutes($core.int value) => $_setSignedInt32(11, value);
  @$pb.TagNumber(12)
  $core.bool hasUtcOffsetMinutes() => $_has(11);
  @$pb.TagNumber(12)
  void clearUtcOffsetMinutes() => $_clearField(12);
}

/// Something the learner can know. It belongs to the learner, not to a course.
class Topic extends $pb.GeneratedMessage {
  factory Topic({
    $core.String? topicId,
    $core.String? name,
    $core.String? areaId,
    $core.Iterable<ConceptRef>? concepts,
    $core.Iterable<$core.String>? prerequisites,
  }) {
    final result = Topic._();
    if (topicId != null) result.topicId = topicId;
    if (name != null) result.name = name;
    if (areaId != null) result.areaId = areaId;
    if (concepts != null) result.concepts.addAll(concepts);
    if (prerequisites != null) result.prerequisites.addAll(prerequisites);
    return result;
  }

  Topic._();

  factory Topic.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Topic()..mergeFromBuffer(data, registry);
  factory Topic.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Topic()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Topic',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Topic.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'topicId')
    ..aOS(2, _omitFieldNames ? '' : 'name')
    ..aOS(3, _omitFieldNames ? '' : 'areaId')
    ..pPM<ConceptRef>(4, _omitFieldNames ? '' : 'concepts',
        subBuilder: ConceptRef.$_createMessage)
    ..pPS(5, _omitFieldNames ? '' : 'prerequisites')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Topic clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Topic copyWith(void Function(Topic) updates) =>
      super.copyWith((message) => updates(message as Topic)) as Topic;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Topic() / Topic.new instead')
  static Topic create() => Topic._();
  static $pb.GeneratedMessage $_createMessage() => Topic._();
  @$core.override
  Topic createEmptyInstance() => Topic._();
  @$core.pragma('dart2js:noInline')
  static Topic getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Topic>(Topic.$_createMessage);
  static Topic? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get topicId => $_getSZ(0);
  @$pb.TagNumber(1)
  set topicId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasTopicId() => $_has(0);
  @$pb.TagNumber(1)
  void clearTopicId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get name => $_getSZ(1);
  @$pb.TagNumber(2)
  set name($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasName() => $_has(1);
  @$pb.TagNumber(2)
  void clearName() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.String get areaId => $_getSZ(2);
  @$pb.TagNumber(3)
  set areaId($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasAreaId() => $_has(2);
  @$pb.TagNumber(3)
  void clearAreaId() => $_clearField(3);

  @$pb.TagNumber(4)
  $pb.PbList<ConceptRef> get concepts => $_getList(3);

  @$pb.TagNumber(5)
  $pb.PbList<$core.String> get prerequisites => $_getList(4);
}

class ConceptRef extends $pb.GeneratedMessage {
  factory ConceptRef({
    $core.String? courseId,
    $core.String? conceptId,
    $core.bool? confirmed,
  }) {
    final result = ConceptRef._();
    if (courseId != null) result.courseId = courseId;
    if (conceptId != null) result.conceptId = conceptId;
    if (confirmed != null) result.confirmed = confirmed;
    return result;
  }

  ConceptRef._();

  factory ConceptRef.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      ConceptRef()..mergeFromBuffer(data, registry);
  factory ConceptRef.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      ConceptRef()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ConceptRef',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: ConceptRef.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'courseId')
    ..aOS(2, _omitFieldNames ? '' : 'conceptId')
    ..aOB(3, _omitFieldNames ? '' : 'confirmed')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ConceptRef clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ConceptRef copyWith(void Function(ConceptRef) updates) =>
      super.copyWith((message) => updates(message as ConceptRef)) as ConceptRef;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use ConceptRef() / ConceptRef.new instead')
  static ConceptRef create() => ConceptRef._();
  static $pb.GeneratedMessage $_createMessage() => ConceptRef._();
  @$core.override
  ConceptRef createEmptyInstance() => ConceptRef._();
  @$core.pragma('dart2js:noInline')
  static ConceptRef getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ConceptRef>(ConceptRef.$_createMessage);
  static ConceptRef? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get courseId => $_getSZ(0);
  @$pb.TagNumber(1)
  set courseId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasCourseId() => $_has(0);
  @$pb.TagNumber(1)
  void clearCourseId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get conceptId => $_getSZ(1);
  @$pb.TagNumber(2)
  set conceptId($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasConceptId() => $_has(1);
  @$pb.TagNumber(2)
  void clearConceptId() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.bool get confirmed => $_getBF(2);
  @$pb.TagNumber(3)
  set confirmed($core.bool value) => $_setBool(2, value);
  @$pb.TagNumber(3)
  $core.bool hasConfirmed() => $_has(2);
  @$pb.TagNumber(3)
  void clearConfirmed() => $_clearField(3);
}

class Context extends $pb.GeneratedMessage {
  factory Context({
    $core.String? courseId,
    $core.String? courseCommit,
    $core.String? lectureId,
    $core.String? stepId,
    $core.String? paperId,
    $core.int? page,
  }) {
    final result = Context._();
    if (courseId != null) result.courseId = courseId;
    if (courseCommit != null) result.courseCommit = courseCommit;
    if (lectureId != null) result.lectureId = lectureId;
    if (stepId != null) result.stepId = stepId;
    if (paperId != null) result.paperId = paperId;
    if (page != null) result.page = page;
    return result;
  }

  Context._();

  factory Context.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Context()..mergeFromBuffer(data, registry);
  factory Context.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Context()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Context',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Context.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'courseId')
    ..aOS(2, _omitFieldNames ? '' : 'courseCommit')
    ..aOS(3, _omitFieldNames ? '' : 'lectureId')
    ..aOS(4, _omitFieldNames ? '' : 'stepId')
    ..aOS(5, _omitFieldNames ? '' : 'paperId')
    ..aI(6, _omitFieldNames ? '' : 'page')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Context clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Context copyWith(void Function(Context) updates) =>
      super.copyWith((message) => updates(message as Context)) as Context;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Context() / Context.new instead')
  static Context create() => Context._();
  static $pb.GeneratedMessage $_createMessage() => Context._();
  @$core.override
  Context createEmptyInstance() => Context._();
  @$core.pragma('dart2js:noInline')
  static Context getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Context>(Context.$_createMessage);
  static Context? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get courseId => $_getSZ(0);
  @$pb.TagNumber(1)
  set courseId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasCourseId() => $_has(0);
  @$pb.TagNumber(1)
  void clearCourseId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get courseCommit => $_getSZ(1);
  @$pb.TagNumber(2)
  set courseCommit($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasCourseCommit() => $_has(1);
  @$pb.TagNumber(2)
  void clearCourseCommit() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.String get lectureId => $_getSZ(2);
  @$pb.TagNumber(3)
  set lectureId($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasLectureId() => $_has(2);
  @$pb.TagNumber(3)
  void clearLectureId() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.String get stepId => $_getSZ(3);
  @$pb.TagNumber(4)
  set stepId($core.String value) => $_setString(3, value);
  @$pb.TagNumber(4)
  $core.bool hasStepId() => $_has(3);
  @$pb.TagNumber(4)
  void clearStepId() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.String get paperId => $_getSZ(4);
  @$pb.TagNumber(5)
  set paperId($core.String value) => $_setString(4, value);
  @$pb.TagNumber(5)
  $core.bool hasPaperId() => $_has(4);
  @$pb.TagNumber(5)
  void clearPaperId() => $_clearField(5);

  @$pb.TagNumber(6)
  $core.int get page => $_getIZ(5);
  @$pb.TagNumber(6)
  set page($core.int value) => $_setSignedInt32(5, value);
  @$pb.TagNumber(6)
  $core.bool hasPage() => $_has(5);
  @$pb.TagNumber(6)
  void clearPage() => $_clearField(6);
}

class Question extends $pb.GeneratedMessage {
  factory Question({
    $core.String? text,
  }) {
    final result = Question._();
    if (text != null) result.text = text;
    return result;
  }

  Question._();

  factory Question.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Question()..mergeFromBuffer(data, registry);
  factory Question.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Question()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Question',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Question.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'text')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Question clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Question copyWith(void Function(Question) updates) =>
      super.copyWith((message) => updates(message as Question)) as Question;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Question() / Question.new instead')
  static Question create() => Question._();
  static $pb.GeneratedMessage $_createMessage() => Question._();
  @$core.override
  Question createEmptyInstance() => Question._();
  @$core.pragma('dart2js:noInline')
  static Question getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Question>(Question.$_createMessage);
  static Question? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get text => $_getSZ(0);
  @$pb.TagNumber(1)
  set text($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasText() => $_has(0);
  @$pb.TagNumber(1)
  void clearText() => $_clearField(1);
}

class Prediction extends $pb.GeneratedMessage {
  factory Prediction({
    $core.String? text,
    Confidence? confidence,
  }) {
    final result = Prediction._();
    if (text != null) result.text = text;
    if (confidence != null) result.confidence = confidence;
    return result;
  }

  Prediction._();

  factory Prediction.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Prediction()..mergeFromBuffer(data, registry);
  factory Prediction.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Prediction()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Prediction',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Prediction.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'text')
    ..aE<Confidence>(2, _omitFieldNames ? '' : 'confidence',
        enumValues: Confidence.values)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Prediction clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Prediction copyWith(void Function(Prediction) updates) =>
      super.copyWith((message) => updates(message as Prediction)) as Prediction;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Prediction() / Prediction.new instead')
  static Prediction create() => Prediction._();
  static $pb.GeneratedMessage $_createMessage() => Prediction._();
  @$core.override
  Prediction createEmptyInstance() => Prediction._();
  @$core.pragma('dart2js:noInline')
  static Prediction getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Prediction>(Prediction.$_createMessage);
  static Prediction? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get text => $_getSZ(0);
  @$pb.TagNumber(1)
  set text($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasText() => $_has(0);
  @$pb.TagNumber(1)
  void clearText() => $_clearField(1);

  @$pb.TagNumber(2)
  Confidence get confidence => $_getN(1);
  @$pb.TagNumber(2)
  set confidence(Confidence value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasConfidence() => $_has(1);
  @$pb.TagNumber(2)
  void clearConfidence() => $_clearField(2);
}

class Explanation extends $pb.GeneratedMessage {
  factory Explanation({
    $core.String? text,
  }) {
    final result = Explanation._();
    if (text != null) result.text = text;
    return result;
  }

  Explanation._();

  factory Explanation.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Explanation()..mergeFromBuffer(data, registry);
  factory Explanation.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Explanation()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Explanation',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Explanation.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'text')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Explanation clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Explanation copyWith(void Function(Explanation) updates) =>
      super.copyWith((message) => updates(message as Explanation))
          as Explanation;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Explanation() / Explanation.new instead')
  static Explanation create() => Explanation._();
  static $pb.GeneratedMessage $_createMessage() => Explanation._();
  @$core.override
  Explanation createEmptyInstance() => Explanation._();
  @$core.pragma('dart2js:noInline')
  static Explanation getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<Explanation>(
          Explanation.$_createMessage);
  static Explanation? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get text => $_getSZ(0);
  @$pb.TagNumber(1)
  set text($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasText() => $_has(0);
  @$pb.TagNumber(1)
  void clearText() => $_clearField(1);
}

class HelpUsed extends $pb.GeneratedMessage {
  factory HelpUsed({
    $core.String? kind,
  }) {
    final result = HelpUsed._();
    if (kind != null) result.kind = kind;
    return result;
  }

  HelpUsed._();

  factory HelpUsed.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      HelpUsed()..mergeFromBuffer(data, registry);
  factory HelpUsed.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      HelpUsed()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'HelpUsed',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: HelpUsed.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'kind')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  HelpUsed clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  HelpUsed copyWith(void Function(HelpUsed) updates) =>
      super.copyWith((message) => updates(message as HelpUsed)) as HelpUsed;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use HelpUsed() / HelpUsed.new instead')
  static HelpUsed create() => HelpUsed._();
  static $pb.GeneratedMessage $_createMessage() => HelpUsed._();
  @$core.override
  HelpUsed createEmptyInstance() => HelpUsed._();
  @$core.pragma('dart2js:noInline')
  static HelpUsed getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<HelpUsed>(HelpUsed.$_createMessage);
  static HelpUsed? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get kind => $_getSZ(0);
  @$pb.TagNumber(1)
  set kind($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasKind() => $_has(0);
  @$pb.TagNumber(1)
  void clearKind() => $_clearField(1);
}

class Exercise extends $pb.GeneratedMessage {
  factory Exercise({
    $core.String? exerciseId,
    $core.String? status,
  }) {
    final result = Exercise._();
    if (exerciseId != null) result.exerciseId = exerciseId;
    if (status != null) result.status = status;
    return result;
  }

  Exercise._();

  factory Exercise.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Exercise()..mergeFromBuffer(data, registry);
  factory Exercise.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Exercise()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Exercise',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Exercise.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'exerciseId')
    ..aOS(2, _omitFieldNames ? '' : 'status')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Exercise clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Exercise copyWith(void Function(Exercise) updates) =>
      super.copyWith((message) => updates(message as Exercise)) as Exercise;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Exercise() / Exercise.new instead')
  static Exercise create() => Exercise._();
  static $pb.GeneratedMessage $_createMessage() => Exercise._();
  @$core.override
  Exercise createEmptyInstance() => Exercise._();
  @$core.pragma('dart2js:noInline')
  static Exercise getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Exercise>(Exercise.$_createMessage);
  static Exercise? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get exerciseId => $_getSZ(0);
  @$pb.TagNumber(1)
  set exerciseId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasExerciseId() => $_has(0);
  @$pb.TagNumber(1)
  void clearExerciseId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get status => $_getSZ(1);
  @$pb.TagNumber(2)
  set status($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasStatus() => $_has(1);
  @$pb.TagNumber(2)
  void clearStatus() => $_clearField(2);
}

class Declared extends $pb.GeneratedMessage {
  factory Declared({
    $core.String? areaId,
    Fluency? level,
  }) {
    final result = Declared._();
    if (areaId != null) result.areaId = areaId;
    if (level != null) result.level = level;
    return result;
  }

  Declared._();

  factory Declared.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Declared()..mergeFromBuffer(data, registry);
  factory Declared.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Declared()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Declared',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Declared.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'areaId')
    ..aE<Fluency>(2, _omitFieldNames ? '' : 'level', enumValues: Fluency.values)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Declared clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Declared copyWith(void Function(Declared) updates) =>
      super.copyWith((message) => updates(message as Declared)) as Declared;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Declared() / Declared.new instead')
  static Declared create() => Declared._();
  static $pb.GeneratedMessage $_createMessage() => Declared._();
  @$core.override
  Declared createEmptyInstance() => Declared._();
  @$core.pragma('dart2js:noInline')
  static Declared getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Declared>(Declared.$_createMessage);
  static Declared? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get areaId => $_getSZ(0);
  @$pb.TagNumber(1)
  set areaId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasAreaId() => $_has(0);
  @$pb.TagNumber(1)
  void clearAreaId() => $_clearField(1);

  @$pb.TagNumber(2)
  Fluency get level => $_getN(1);
  @$pb.TagNumber(2)
  set level(Fluency value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasLevel() => $_has(1);
  @$pb.TagNumber(2)
  void clearLevel() => $_clearField(2);
}

class Correction extends $pb.GeneratedMessage {
  factory Correction({
    $core.String? claim,
  }) {
    final result = Correction._();
    if (claim != null) result.claim = claim;
    return result;
  }

  Correction._();

  factory Correction.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Correction()..mergeFromBuffer(data, registry);
  factory Correction.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Correction()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Correction',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Correction.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'claim')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Correction clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Correction copyWith(void Function(Correction) updates) =>
      super.copyWith((message) => updates(message as Correction)) as Correction;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Correction() / Correction.new instead')
  static Correction create() => Correction._();
  static $pb.GeneratedMessage $_createMessage() => Correction._();
  @$core.override
  Correction createEmptyInstance() => Correction._();
  @$core.pragma('dart2js:noInline')
  static Correction getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Correction>(Correction.$_createMessage);
  static Correction? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get claim => $_getSZ(0);
  @$pb.TagNumber(1)
  set claim($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasClaim() => $_has(0);
  @$pb.TagNumber(1)
  void clearClaim() => $_clearField(1);
}

class Calibration extends $pb.GeneratedMessage {
  factory Calibration({
    $core.int? sure,
    $core.int? sureWrong,
    $core.int? unsure,
    $core.int? unsureRight,
  }) {
    final result = Calibration._();
    if (sure != null) result.sure = sure;
    if (sureWrong != null) result.sureWrong = sureWrong;
    if (unsure != null) result.unsure = unsure;
    if (unsureRight != null) result.unsureRight = unsureRight;
    return result;
  }

  Calibration._();

  factory Calibration.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Calibration()..mergeFromBuffer(data, registry);
  factory Calibration.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Calibration()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Calibration',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Calibration.$_createMessage)
    ..aI(1, _omitFieldNames ? '' : 'sure')
    ..aI(2, _omitFieldNames ? '' : 'sureWrong')
    ..aI(3, _omitFieldNames ? '' : 'unsure')
    ..aI(4, _omitFieldNames ? '' : 'unsureRight')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Calibration clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Calibration copyWith(void Function(Calibration) updates) =>
      super.copyWith((message) => updates(message as Calibration))
          as Calibration;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Calibration() / Calibration.new instead')
  static Calibration create() => Calibration._();
  static $pb.GeneratedMessage $_createMessage() => Calibration._();
  @$core.override
  Calibration createEmptyInstance() => Calibration._();
  @$core.pragma('dart2js:noInline')
  static Calibration getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<Calibration>(
          Calibration.$_createMessage);
  static Calibration? _defaultInstance;

  @$pb.TagNumber(1)
  $core.int get sure => $_getIZ(0);
  @$pb.TagNumber(1)
  set sure($core.int value) => $_setSignedInt32(0, value);
  @$pb.TagNumber(1)
  $core.bool hasSure() => $_has(0);
  @$pb.TagNumber(1)
  void clearSure() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.int get sureWrong => $_getIZ(1);
  @$pb.TagNumber(2)
  set sureWrong($core.int value) => $_setSignedInt32(1, value);
  @$pb.TagNumber(2)
  $core.bool hasSureWrong() => $_has(1);
  @$pb.TagNumber(2)
  void clearSureWrong() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.int get unsure => $_getIZ(2);
  @$pb.TagNumber(3)
  set unsure($core.int value) => $_setSignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasUnsure() => $_has(2);
  @$pb.TagNumber(3)
  void clearUnsure() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.int get unsureRight => $_getIZ(3);
  @$pb.TagNumber(4)
  set unsureRight($core.int value) => $_setSignedInt32(3, value);
  @$pb.TagNumber(4)
  $core.bool hasUnsureRight() => $_has(3);
  @$pb.TagNumber(4)
  void clearUnsureRight() => $_clearField(4);
}

class Reason extends $pb.GeneratedMessage {
  factory Reason({
    $core.String? text,
    $core.Iterable<$core.String>? eventIds,
  }) {
    final result = Reason._();
    if (text != null) result.text = text;
    if (eventIds != null) result.eventIds.addAll(eventIds);
    return result;
  }

  Reason._();

  factory Reason.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Reason()..mergeFromBuffer(data, registry);
  factory Reason.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Reason()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Reason',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Reason.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'text')
    ..pPS(2, _omitFieldNames ? '' : 'eventIds')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Reason clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Reason copyWith(void Function(Reason) updates) =>
      super.copyWith((message) => updates(message as Reason)) as Reason;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Reason() / Reason.new instead')
  static Reason create() => Reason._();
  static $pb.GeneratedMessage $_createMessage() => Reason._();
  @$core.override
  Reason createEmptyInstance() => Reason._();
  @$core.pragma('dart2js:noInline')
  static Reason getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Reason>(Reason.$_createMessage);
  static Reason? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get text => $_getSZ(0);
  @$pb.TagNumber(1)
  set text($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasText() => $_has(0);
  @$pb.TagNumber(1)
  void clearText() => $_clearField(1);

  @$pb.TagNumber(2)
  $pb.PbList<$core.String> get eventIds => $_getList(1);
}

class Source extends $pb.GeneratedMessage {
  factory Source({
    $core.String? deviceId,
    $core.String? client,
    $core.String? clientVersion,
  }) {
    final result = Source._();
    if (deviceId != null) result.deviceId = deviceId;
    if (client != null) result.client = client;
    if (clientVersion != null) result.clientVersion = clientVersion;
    return result;
  }

  Source._();

  factory Source.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Source()..mergeFromBuffer(data, registry);
  factory Source.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Source()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Source',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Source.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'deviceId')
    ..aOS(2, _omitFieldNames ? '' : 'client')
    ..aOS(3, _omitFieldNames ? '' : 'clientVersion')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Source clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Source copyWith(void Function(Source) updates) =>
      super.copyWith((message) => updates(message as Source)) as Source;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Source() / Source.new instead')
  static Source create() => Source._();
  static $pb.GeneratedMessage $_createMessage() => Source._();
  @$core.override
  Source createEmptyInstance() => Source._();
  @$core.pragma('dart2js:noInline')
  static Source getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Source>(Source.$_createMessage);
  static Source? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get deviceId => $_getSZ(0);
  @$pb.TagNumber(1)
  set deviceId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasDeviceId() => $_has(0);
  @$pb.TagNumber(1)
  void clearDeviceId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get client => $_getSZ(1);
  @$pb.TagNumber(2)
  set client($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasClient() => $_has(1);
  @$pb.TagNumber(2)
  void clearClient() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.String get clientVersion => $_getSZ(2);
  @$pb.TagNumber(3)
  set clientVersion($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasClientVersion() => $_has(2);
  @$pb.TagNumber(3)
  void clearClientVersion() => $_clearField(3);
}

class Nudge extends $pb.GeneratedMessage {
  factory Nudge({
    NudgeKind? kind,
    $core.String? text,
    NudgeResponse? response,
  }) {
    final result = Nudge._();
    if (kind != null) result.kind = kind;
    if (text != null) result.text = text;
    if (response != null) result.response = response;
    return result;
  }

  Nudge._();

  factory Nudge.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Nudge()..mergeFromBuffer(data, registry);
  factory Nudge.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Nudge()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Nudge',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Nudge.$_createMessage)
    ..aE<NudgeKind>(1, _omitFieldNames ? '' : 'kind',
        enumValues: NudgeKind.values)
    ..aOS(2, _omitFieldNames ? '' : 'text')
    ..aE<NudgeResponse>(3, _omitFieldNames ? '' : 'response',
        enumValues: NudgeResponse.values)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Nudge clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Nudge copyWith(void Function(Nudge) updates) =>
      super.copyWith((message) => updates(message as Nudge)) as Nudge;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Nudge() / Nudge.new instead')
  static Nudge create() => Nudge._();
  static $pb.GeneratedMessage $_createMessage() => Nudge._();
  @$core.override
  Nudge createEmptyInstance() => Nudge._();
  @$core.pragma('dart2js:noInline')
  static Nudge getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Nudge>(Nudge.$_createMessage);
  static Nudge? _defaultInstance;

  @$pb.TagNumber(1)
  NudgeKind get kind => $_getN(0);
  @$pb.TagNumber(1)
  set kind(NudgeKind value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasKind() => $_has(0);
  @$pb.TagNumber(1)
  void clearKind() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get text => $_getSZ(1);
  @$pb.TagNumber(2)
  set text($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasText() => $_has(1);
  @$pb.TagNumber(2)
  void clearText() => $_clearField(2);

  @$pb.TagNumber(3)
  NudgeResponse get response => $_getN(2);
  @$pb.TagNumber(3)
  set response(NudgeResponse value) => $_setField(3, value);
  @$pb.TagNumber(3)
  $core.bool hasResponse() => $_has(2);
  @$pb.TagNumber(3)
  void clearResponse() => $_clearField(3);
}

class PageEdit extends $pb.GeneratedMessage {
  factory PageEdit({
    $core.String? pageId,
    $core.String? oldText,
    $core.String? newText,
    $core.Iterable<$core.String>? evidence,
  }) {
    final result = PageEdit._();
    if (pageId != null) result.pageId = pageId;
    if (oldText != null) result.oldText = oldText;
    if (newText != null) result.newText = newText;
    if (evidence != null) result.evidence.addAll(evidence);
    return result;
  }

  PageEdit._();

  factory PageEdit.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      PageEdit()..mergeFromBuffer(data, registry);
  factory PageEdit.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      PageEdit()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'PageEdit',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: PageEdit.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'pageId')
    ..aOS(2, _omitFieldNames ? '' : 'oldText')
    ..aOS(3, _omitFieldNames ? '' : 'newText')
    ..pPS(4, _omitFieldNames ? '' : 'evidence')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PageEdit clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  PageEdit copyWith(void Function(PageEdit) updates) =>
      super.copyWith((message) => updates(message as PageEdit)) as PageEdit;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use PageEdit() / PageEdit.new instead')
  static PageEdit create() => PageEdit._();
  static $pb.GeneratedMessage $_createMessage() => PageEdit._();
  @$core.override
  PageEdit createEmptyInstance() => PageEdit._();
  @$core.pragma('dart2js:noInline')
  static PageEdit getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<PageEdit>(PageEdit.$_createMessage);
  static PageEdit? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get pageId => $_getSZ(0);
  @$pb.TagNumber(1)
  set pageId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPageId() => $_has(0);
  @$pb.TagNumber(1)
  void clearPageId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get oldText => $_getSZ(1);
  @$pb.TagNumber(2)
  set oldText($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasOldText() => $_has(1);
  @$pb.TagNumber(2)
  void clearOldText() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.String get newText => $_getSZ(2);
  @$pb.TagNumber(3)
  set newText($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasNewText() => $_has(2);
  @$pb.TagNumber(3)
  void clearNewText() => $_clearField(3);

  @$pb.TagNumber(4)
  $pb.PbList<$core.String> get evidence => $_getList(3);
}

/// Something the app or plugin said from a belief, by its line id in the app's UX spec.
class Told extends $pb.GeneratedMessage {
  factory Told({
    $core.String? lineId,
    $core.String? areaId,
    $core.String? choice,
  }) {
    final result = Told._();
    if (lineId != null) result.lineId = lineId;
    if (areaId != null) result.areaId = areaId;
    if (choice != null) result.choice = choice;
    return result;
  }

  Told._();

  factory Told.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Told()..mergeFromBuffer(data, registry);
  factory Told.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Told()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Told',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Told.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'lineId')
    ..aOS(2, _omitFieldNames ? '' : 'areaId')
    ..aOS(3, _omitFieldNames ? '' : 'choice')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Told clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Told copyWith(void Function(Told) updates) =>
      super.copyWith((message) => updates(message as Told)) as Told;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Told() / Told.new instead')
  static Told create() => Told._();
  static $pb.GeneratedMessage $_createMessage() => Told._();
  @$core.override
  Told createEmptyInstance() => Told._();
  @$core.pragma('dart2js:noInline')
  static Told getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Told>(Told.$_createMessage);
  static Told? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get lineId => $_getSZ(0);
  @$pb.TagNumber(1)
  set lineId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasLineId() => $_has(0);
  @$pb.TagNumber(1)
  void clearLineId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get areaId => $_getSZ(1);
  @$pb.TagNumber(2)
  set areaId($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasAreaId() => $_has(1);
  @$pb.TagNumber(2)
  void clearAreaId() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.String get choice => $_getSZ(2);
  @$pb.TagNumber(3)
  set choice($core.String value) => $_setString(2, value);
  @$pb.TagNumber(3)
  $core.bool hasChoice() => $_has(2);
  @$pb.TagNumber(3)
  void clearChoice() => $_clearField(3);
}

class NoteTaken extends $pb.GeneratedMessage {
  factory NoteTaken({
    $core.String? noteId,
    $core.String? anchorId,
  }) {
    final result = NoteTaken._();
    if (noteId != null) result.noteId = noteId;
    if (anchorId != null) result.anchorId = anchorId;
    return result;
  }

  NoteTaken._();

  factory NoteTaken.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      NoteTaken()..mergeFromBuffer(data, registry);
  factory NoteTaken.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      NoteTaken()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'NoteTaken',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: NoteTaken.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'noteId')
    ..aOS(2, _omitFieldNames ? '' : 'anchorId')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  NoteTaken clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  NoteTaken copyWith(void Function(NoteTaken) updates) =>
      super.copyWith((message) => updates(message as NoteTaken)) as NoteTaken;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use NoteTaken() / NoteTaken.new instead')
  static NoteTaken create() => NoteTaken._();
  static $pb.GeneratedMessage $_createMessage() => NoteTaken._();
  @$core.override
  NoteTaken createEmptyInstance() => NoteTaken._();
  @$core.pragma('dart2js:noInline')
  static NoteTaken getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<NoteTaken>(NoteTaken.$_createMessage);
  static NoteTaken? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get noteId => $_getSZ(0);
  @$pb.TagNumber(1)
  set noteId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasNoteId() => $_has(0);
  @$pb.TagNumber(1)
  void clearNoteId() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.String get anchorId => $_getSZ(1);
  @$pb.TagNumber(2)
  set anchorId($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasAnchorId() => $_has(1);
  @$pb.TagNumber(2)
  void clearAnchorId() => $_clearField(2);
}

/// A rectangle on a page, as fractions of the page's width and height from its top left,
/// with the page shown upright. One highlight can span pages.
class Area extends $pb.GeneratedMessage {
  factory Area({
    $core.double? x,
    $core.double? y,
    $core.double? width,
    $core.double? height,
    $core.int? page,
  }) {
    final result = Area._();
    if (x != null) result.x = x;
    if (y != null) result.y = y;
    if (width != null) result.width = width;
    if (height != null) result.height = height;
    if (page != null) result.page = page;
    return result;
  }

  Area._();

  factory Area.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Area()..mergeFromBuffer(data, registry);
  factory Area.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Area()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Area',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Area.$_createMessage)
    ..aD(1, _omitFieldNames ? '' : 'x')
    ..aD(2, _omitFieldNames ? '' : 'y')
    ..aD(3, _omitFieldNames ? '' : 'width')
    ..aD(4, _omitFieldNames ? '' : 'height')
    ..aI(5, _omitFieldNames ? '' : 'page')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Area clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Area copyWith(void Function(Area) updates) =>
      super.copyWith((message) => updates(message as Area)) as Area;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Area() / Area.new instead')
  static Area create() => Area._();
  static $pb.GeneratedMessage $_createMessage() => Area._();
  @$core.override
  Area createEmptyInstance() => Area._();
  @$core.pragma('dart2js:noInline')
  static Area getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Area>(Area.$_createMessage);
  static Area? _defaultInstance;

  @$pb.TagNumber(1)
  $core.double get x => $_getN(0);
  @$pb.TagNumber(1)
  set x($core.double value) => $_setDouble(0, value);
  @$pb.TagNumber(1)
  $core.bool hasX() => $_has(0);
  @$pb.TagNumber(1)
  void clearX() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.double get y => $_getN(1);
  @$pb.TagNumber(2)
  set y($core.double value) => $_setDouble(1, value);
  @$pb.TagNumber(2)
  $core.bool hasY() => $_has(1);
  @$pb.TagNumber(2)
  void clearY() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.double get width => $_getN(2);
  @$pb.TagNumber(3)
  set width($core.double value) => $_setDouble(2, value);
  @$pb.TagNumber(3)
  $core.bool hasWidth() => $_has(2);
  @$pb.TagNumber(3)
  void clearWidth() => $_clearField(3);

  @$pb.TagNumber(4)
  $core.double get height => $_getN(3);
  @$pb.TagNumber(4)
  set height($core.double value) => $_setDouble(3, value);
  @$pb.TagNumber(4)
  $core.bool hasHeight() => $_has(3);
  @$pb.TagNumber(4)
  void clearHeight() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.int get page => $_getIZ(4);
  @$pb.TagNumber(5)
  set page($core.int value) => $_setSignedInt32(4, value);
  @$pb.TagNumber(5)
  $core.bool hasPage() => $_has(4);
  @$pb.TagNumber(5)
  void clearPage() => $_clearField(5);
}

/// Handwriting, in points (1/72 inch) from the top left of its own area. On a page, the
/// anchor's first area says where that is.
class Ink extends $pb.GeneratedMessage {
  factory Ink({
    $core.Iterable<Stroke>? strokes,
    $core.double? width,
    $core.double? height,
  }) {
    final result = Ink._();
    if (strokes != null) result.strokes.addAll(strokes);
    if (width != null) result.width = width;
    if (height != null) result.height = height;
    return result;
  }

  Ink._();

  factory Ink.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Ink()..mergeFromBuffer(data, registry);
  factory Ink.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Ink()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Ink',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Ink.$_createMessage)
    ..pPM<Stroke>(1, _omitFieldNames ? '' : 'strokes',
        subBuilder: Stroke.$_createMessage)
    ..aD(2, _omitFieldNames ? '' : 'width')
    ..aD(3, _omitFieldNames ? '' : 'height')
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Ink clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Ink copyWith(void Function(Ink) updates) =>
      super.copyWith((message) => updates(message as Ink)) as Ink;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Ink() / Ink.new instead')
  static Ink create() => Ink._();
  static $pb.GeneratedMessage $_createMessage() => Ink._();
  @$core.override
  Ink createEmptyInstance() => Ink._();
  @$core.pragma('dart2js:noInline')
  static Ink getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Ink>(Ink.$_createMessage);
  static Ink? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<Stroke> get strokes => $_getList(0);

  @$pb.TagNumber(2)
  $core.double get width => $_getN(1);
  @$pb.TagNumber(2)
  set width($core.double value) => $_setDouble(1, value);
  @$pb.TagNumber(2)
  $core.bool hasWidth() => $_has(1);
  @$pb.TagNumber(2)
  void clearWidth() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.double get height => $_getN(2);
  @$pb.TagNumber(3)
  set height($core.double value) => $_setDouble(2, value);
  @$pb.TagNumber(3)
  $core.bool hasHeight() => $_has(2);
  @$pb.TagNumber(3)
  void clearHeight() => $_clearField(3);
}

class Stroke extends $pb.GeneratedMessage {
  factory Stroke({
    $core.int? color,
    $core.double? width,
    $core.Iterable<$core.int>? xy,
    $core.Iterable<$core.int>? pressure,
    $core.Iterable<$core.int>? millis,
    Tool? tool,
  }) {
    final result = Stroke._();
    if (color != null) result.color = color;
    if (width != null) result.width = width;
    if (xy != null) result.xy.addAll(xy);
    if (pressure != null) result.pressure.addAll(pressure);
    if (millis != null) result.millis.addAll(millis);
    if (tool != null) result.tool = tool;
    return result;
  }

  Stroke._();

  factory Stroke.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Stroke()..mergeFromBuffer(data, registry);
  factory Stroke.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      Stroke()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'Stroke',
      package:
          const $pb.PackageName(_omitMessageNames ? '' : 'learning_studio.v1'),
      createEmptyInstance: Stroke.$_createMessage)
    ..aI(1, _omitFieldNames ? '' : 'color', fieldType: $pb.PbFieldType.OF3)
    ..aD(2, _omitFieldNames ? '' : 'width')
    ..p<$core.int>(3, _omitFieldNames ? '' : 'xy', $pb.PbFieldType.KS3)
    ..p<$core.int>(4, _omitFieldNames ? '' : 'pressure', $pb.PbFieldType.KU3)
    ..p<$core.int>(5, _omitFieldNames ? '' : 'millis', $pb.PbFieldType.KU3)
    ..aE<Tool>(6, _omitFieldNames ? '' : 'tool', enumValues: Tool.values)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Stroke clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  Stroke copyWith(void Function(Stroke) updates) =>
      super.copyWith((message) => updates(message as Stroke)) as Stroke;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use Stroke() / Stroke.new instead')
  static Stroke create() => Stroke._();
  static $pb.GeneratedMessage $_createMessage() => Stroke._();
  @$core.override
  Stroke createEmptyInstance() => Stroke._();
  @$core.pragma('dart2js:noInline')
  static Stroke getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<Stroke>(Stroke.$_createMessage);
  static Stroke? _defaultInstance;

  @$pb.TagNumber(1)
  $core.int get color => $_getIZ(0);
  @$pb.TagNumber(1)
  set color($core.int value) => $_setUnsignedInt32(0, value);
  @$pb.TagNumber(1)
  $core.bool hasColor() => $_has(0);
  @$pb.TagNumber(1)
  void clearColor() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.double get width => $_getN(1);
  @$pb.TagNumber(2)
  set width($core.double value) => $_setDouble(1, value);
  @$pb.TagNumber(2)
  $core.bool hasWidth() => $_has(1);
  @$pb.TagNumber(2)
  void clearWidth() => $_clearField(2);

  @$pb.TagNumber(3)
  $pb.PbList<$core.int> get xy => $_getList(2);

  @$pb.TagNumber(4)
  $pb.PbList<$core.int> get pressure => $_getList(3);

  @$pb.TagNumber(5)
  $pb.PbList<$core.int> get millis => $_getList(4);

  @$pb.TagNumber(6)
  Tool get tool => $_getN(5);
  @$pb.TagNumber(6)
  set tool(Tool value) => $_setField(6, value);
  @$pb.TagNumber(6)
  $core.bool hasTool() => $_has(5);
  @$pb.TagNumber(6)
  void clearTool() => $_clearField(6);
}

const $core.bool _omitFieldNames =
    $core.bool.fromEnvironment('protobuf.omit_field_names');
const $core.bool _omitMessageNames =
    $core.bool.fromEnvironment('protobuf.omit_message_names');
