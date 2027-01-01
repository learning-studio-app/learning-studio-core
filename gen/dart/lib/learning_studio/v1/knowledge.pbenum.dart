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

class Confidence extends $pb.ProtobufEnum {
  static const Confidence CONFIDENCE_UNSPECIFIED =
      Confidence._(0, _omitEnumNames ? '' : 'CONFIDENCE_UNSPECIFIED');
  static const Confidence CONFIDENCE_LOW =
      Confidence._(1, _omitEnumNames ? '' : 'CONFIDENCE_LOW');
  static const Confidence CONFIDENCE_MEDIUM =
      Confidence._(2, _omitEnumNames ? '' : 'CONFIDENCE_MEDIUM');
  static const Confidence CONFIDENCE_HIGH =
      Confidence._(3, _omitEnumNames ? '' : 'CONFIDENCE_HIGH');

  static const $core.List<Confidence> values = <Confidence>[
    CONFIDENCE_UNSPECIFIED,
    CONFIDENCE_LOW,
    CONFIDENCE_MEDIUM,
    CONFIDENCE_HIGH,
  ];

  static final $core.List<Confidence?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 3);
  static Confidence? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const Confidence._(super.value, super.name);
}

class Fluency extends $pb.ProtobufEnum {
  static const Fluency FLUENCY_UNSPECIFIED =
      Fluency._(0, _omitEnumNames ? '' : 'FLUENCY_UNSPECIFIED');
  static const Fluency FLUENCY_NEW =
      Fluency._(1, _omitEnumNames ? '' : 'FLUENCY_NEW');
  static const Fluency FLUENCY_SOME =
      Fluency._(2, _omitEnumNames ? '' : 'FLUENCY_SOME');
  static const Fluency FLUENCY_WORKING =
      Fluency._(3, _omitEnumNames ? '' : 'FLUENCY_WORKING');
  static const Fluency FLUENCY_FLUENT =
      Fluency._(4, _omitEnumNames ? '' : 'FLUENCY_FLUENT');

  static const $core.List<Fluency> values = <Fluency>[
    FLUENCY_UNSPECIFIED,
    FLUENCY_NEW,
    FLUENCY_SOME,
    FLUENCY_WORKING,
    FLUENCY_FLUENT,
  ];

  static final $core.List<Fluency?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 4);
  static Fluency? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const Fluency._(super.value, super.name);
}

class TopicState extends $pb.ProtobufEnum {
  static const TopicState TOPIC_STATE_UNSPECIFIED =
      TopicState._(0, _omitEnumNames ? '' : 'TOPIC_STATE_UNSPECIFIED');
  static const TopicState TOPIC_STATE_DEVELOPING =
      TopicState._(1, _omitEnumNames ? '' : 'TOPIC_STATE_DEVELOPING');
  static const TopicState TOPIC_STATE_STRONG =
      TopicState._(2, _omitEnumNames ? '' : 'TOPIC_STATE_STRONG');
  static const TopicState TOPIC_STATE_SHAKY =
      TopicState._(3, _omitEnumNames ? '' : 'TOPIC_STATE_SHAKY');
  static const TopicState TOPIC_STATE_FADING =
      TopicState._(4, _omitEnumNames ? '' : 'TOPIC_STATE_FADING');

  static const $core.List<TopicState> values = <TopicState>[
    TOPIC_STATE_UNSPECIFIED,
    TOPIC_STATE_DEVELOPING,
    TOPIC_STATE_STRONG,
    TOPIC_STATE_SHAKY,
    TOPIC_STATE_FADING,
  ];

  static final $core.List<TopicState?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 4);
  static TopicState? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const TopicState._(super.value, super.name);
}

class NudgeKind extends $pb.ProtobufEnum {
  static const NudgeKind NUDGE_KIND_UNSPECIFIED =
      NudgeKind._(0, _omitEnumNames ? '' : 'NUDGE_KIND_UNSPECIFIED');
  static const NudgeKind NUDGE_KIND_DEFAULT =
      NudgeKind._(1, _omitEnumNames ? '' : 'NUDGE_KIND_DEFAULT');
  static const NudgeKind NUDGE_KIND_FEEDBACK =
      NudgeKind._(2, _omitEnumNames ? '' : 'NUDGE_KIND_FEEDBACK');
  static const NudgeKind NUDGE_KIND_CHECK_CERTAINTY =
      NudgeKind._(3, _omitEnumNames ? '' : 'NUDGE_KIND_CHECK_CERTAINTY');
  static const NudgeKind NUDGE_KIND_PLAN =
      NudgeKind._(4, _omitEnumNames ? '' : 'NUDGE_KIND_PLAN');
  static const NudgeKind NUDGE_KIND_FEWER_CHOICES =
      NudgeKind._(5, _omitEnumNames ? '' : 'NUDGE_KIND_FEWER_CHOICES');
  static const NudgeKind NUDGE_KIND_WHAT_IT_BUYS =
      NudgeKind._(6, _omitEnumNames ? '' : 'NUDGE_KIND_WHAT_IT_BUYS');

  static const $core.List<NudgeKind> values = <NudgeKind>[
    NUDGE_KIND_UNSPECIFIED,
    NUDGE_KIND_DEFAULT,
    NUDGE_KIND_FEEDBACK,
    NUDGE_KIND_CHECK_CERTAINTY,
    NUDGE_KIND_PLAN,
    NUDGE_KIND_FEWER_CHOICES,
    NUDGE_KIND_WHAT_IT_BUYS,
  ];

  static final $core.List<NudgeKind?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 6);
  static NudgeKind? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const NudgeKind._(super.value, super.name);
}

class NudgeResponse extends $pb.ProtobufEnum {
  static const NudgeResponse NUDGE_RESPONSE_UNSPECIFIED =
      NudgeResponse._(0, _omitEnumNames ? '' : 'NUDGE_RESPONSE_UNSPECIFIED');
  static const NudgeResponse NUDGE_RESPONSE_TAKEN =
      NudgeResponse._(1, _omitEnumNames ? '' : 'NUDGE_RESPONSE_TAKEN');
  static const NudgeResponse NUDGE_RESPONSE_DECLINED =
      NudgeResponse._(2, _omitEnumNames ? '' : 'NUDGE_RESPONSE_DECLINED');
  static const NudgeResponse NUDGE_RESPONSE_IGNORED =
      NudgeResponse._(3, _omitEnumNames ? '' : 'NUDGE_RESPONSE_IGNORED');

  static const $core.List<NudgeResponse> values = <NudgeResponse>[
    NUDGE_RESPONSE_UNSPECIFIED,
    NUDGE_RESPONSE_TAKEN,
    NUDGE_RESPONSE_DECLINED,
    NUDGE_RESPONSE_IGNORED,
  ];

  static final $core.List<NudgeResponse?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 3);
  static NudgeResponse? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const NudgeResponse._(super.value, super.name);
}

class RefresherReason extends $pb.ProtobufEnum {
  static const RefresherReason REFRESHER_REASON_UNSPECIFIED = RefresherReason._(
      0, _omitEnumNames ? '' : 'REFRESHER_REASON_UNSPECIFIED');
  static const RefresherReason REFRESHER_REASON_FADED =
      RefresherReason._(1, _omitEnumNames ? '' : 'REFRESHER_REASON_FADED');
  static const RefresherReason REFRESHER_REASON_LOST =
      RefresherReason._(2, _omitEnumNames ? '' : 'REFRESHER_REASON_LOST');
  static const RefresherReason REFRESHER_REASON_NEVER_SETTLED =
      RefresherReason._(
          3, _omitEnumNames ? '' : 'REFRESHER_REASON_NEVER_SETTLED');
  static const RefresherReason REFRESHER_REASON_WEAK =
      RefresherReason._(4, _omitEnumNames ? '' : 'REFRESHER_REASON_WEAK');

  static const $core.List<RefresherReason> values = <RefresherReason>[
    REFRESHER_REASON_UNSPECIFIED,
    REFRESHER_REASON_FADED,
    REFRESHER_REASON_LOST,
    REFRESHER_REASON_NEVER_SETTLED,
    REFRESHER_REASON_WEAK,
  ];

  static final $core.List<RefresherReason?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 4);
  static RefresherReason? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const RefresherReason._(super.value, super.name);
}

class RefresherStatus extends $pb.ProtobufEnum {
  static const RefresherStatus REFRESHER_STATUS_UNSPECIFIED = RefresherStatus._(
      0, _omitEnumNames ? '' : 'REFRESHER_STATUS_UNSPECIFIED');
  static const RefresherStatus REFRESHER_STATUS_PLANNED =
      RefresherStatus._(1, _omitEnumNames ? '' : 'REFRESHER_STATUS_PLANNED');
  static const RefresherStatus REFRESHER_STATUS_DONE =
      RefresherStatus._(2, _omitEnumNames ? '' : 'REFRESHER_STATUS_DONE');
  static const RefresherStatus REFRESHER_STATUS_SNOOZED =
      RefresherStatus._(3, _omitEnumNames ? '' : 'REFRESHER_STATUS_SNOOZED');
  static const RefresherStatus REFRESHER_STATUS_DISMISSED =
      RefresherStatus._(4, _omitEnumNames ? '' : 'REFRESHER_STATUS_DISMISSED');
  static const RefresherStatus REFRESHER_STATUS_OFFERED =
      RefresherStatus._(5, _omitEnumNames ? '' : 'REFRESHER_STATUS_OFFERED');

  static const $core.List<RefresherStatus> values = <RefresherStatus>[
    REFRESHER_STATUS_UNSPECIFIED,
    REFRESHER_STATUS_PLANNED,
    REFRESHER_STATUS_DONE,
    REFRESHER_STATUS_SNOOZED,
    REFRESHER_STATUS_DISMISSED,
    REFRESHER_STATUS_OFFERED,
  ];

  static final $core.List<RefresherStatus?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 5);
  static RefresherStatus? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const RefresherStatus._(super.value, super.name);
}

class Tool extends $pb.ProtobufEnum {
  static const Tool TOOL_UNSPECIFIED =
      Tool._(0, _omitEnumNames ? '' : 'TOOL_UNSPECIFIED');
  static const Tool TOOL_PEN = Tool._(1, _omitEnumNames ? '' : 'TOOL_PEN');
  static const Tool TOOL_PENCIL =
      Tool._(2, _omitEnumNames ? '' : 'TOOL_PENCIL');
  static const Tool TOOL_HIGHLIGHTER =
      Tool._(3, _omitEnumNames ? '' : 'TOOL_HIGHLIGHTER');

  static const $core.List<Tool> values = <Tool>[
    TOOL_UNSPECIFIED,
    TOOL_PEN,
    TOOL_PENCIL,
    TOOL_HIGHLIGHTER,
  ];

  static final $core.List<Tool?> _byValue =
      $pb.ProtobufEnum.$_initByValueList(values, 3);
  static Tool? valueOf($core.int value) =>
      value < 0 || value >= _byValue.length ? null : _byValue[value];

  const Tool._(super.value, super.name);
}

const $core.bool _omitEnumNames =
    $core.bool.fromEnvironment('protobuf.omit_enum_names');
