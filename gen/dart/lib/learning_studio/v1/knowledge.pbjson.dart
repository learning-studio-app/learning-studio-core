// This is a generated file - do not edit.
//
// Generated from learning_studio/v1/knowledge.proto.

// @dart = 3.3

// ignore_for_file: annotate_overrides, camel_case_types, comment_references
// ignore_for_file: constant_identifier_names
// ignore_for_file: curly_braces_in_flow_control_structures
// ignore_for_file: deprecated_member_use_from_same_package, library_prefixes
// ignore_for_file: non_constant_identifier_names, prefer_relative_imports
// ignore_for_file: unused_import

import 'dart:convert' as $convert;
import 'dart:core' as $core;
import 'dart:typed_data' as $typed_data;

@$core.Deprecated('Use confidenceDescriptor instead')
const Confidence$json = {
  '1': 'Confidence',
  '2': [
    {'1': 'CONFIDENCE_UNSPECIFIED', '2': 0},
    {'1': 'CONFIDENCE_LOW', '2': 1},
    {'1': 'CONFIDENCE_MEDIUM', '2': 2},
    {'1': 'CONFIDENCE_HIGH', '2': 3},
  ],
};

/// Descriptor for `Confidence`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List confidenceDescriptor = $convert.base64Decode(
    'CgpDb25maWRlbmNlEhoKFkNPTkZJREVOQ0VfVU5TUEVDSUZJRUQQABISCg5DT05GSURFTkNFX0'
    'xPVxABEhUKEUNPTkZJREVOQ0VfTUVESVVNEAISEwoPQ09ORklERU5DRV9ISUdIEAM=');

@$core.Deprecated('Use fluencyDescriptor instead')
const Fluency$json = {
  '1': 'Fluency',
  '2': [
    {'1': 'FLUENCY_UNSPECIFIED', '2': 0},
    {'1': 'FLUENCY_NEW', '2': 1},
    {'1': 'FLUENCY_SOME', '2': 2},
    {'1': 'FLUENCY_WORKING', '2': 3},
    {'1': 'FLUENCY_FLUENT', '2': 4},
  ],
};

/// Descriptor for `Fluency`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List fluencyDescriptor = $convert.base64Decode(
    'CgdGbHVlbmN5EhcKE0ZMVUVOQ1lfVU5TUEVDSUZJRUQQABIPCgtGTFVFTkNZX05FVxABEhAKDE'
    'ZMVUVOQ1lfU09NRRACEhMKD0ZMVUVOQ1lfV09SS0lORxADEhIKDkZMVUVOQ1lfRkxVRU5UEAQ=');

@$core.Deprecated('Use topicStateDescriptor instead')
const TopicState$json = {
  '1': 'TopicState',
  '2': [
    {'1': 'TOPIC_STATE_UNSPECIFIED', '2': 0},
    {'1': 'TOPIC_STATE_DEVELOPING', '2': 1},
    {'1': 'TOPIC_STATE_STRONG', '2': 2},
    {'1': 'TOPIC_STATE_SHAKY', '2': 3},
    {'1': 'TOPIC_STATE_FADING', '2': 4},
  ],
  '4': [
    {'1': 5, '2': 5},
  ],
};

/// Descriptor for `TopicState`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List topicStateDescriptor = $convert.base64Decode(
    'CgpUb3BpY1N0YXRlEhsKF1RPUElDX1NUQVRFX1VOU1BFQ0lGSUVEEAASGgoWVE9QSUNfU1RBVE'
    'VfREVWRUxPUElORxABEhYKElRPUElDX1NUQVRFX1NUUk9ORxACEhUKEVRPUElDX1NUQVRFX1NI'
    'QUtZEAMSFgoSVE9QSUNfU1RBVEVfRkFESU5HEAQiBAgFEAU=');

@$core.Deprecated('Use nudgeKindDescriptor instead')
const NudgeKind$json = {
  '1': 'NudgeKind',
  '2': [
    {'1': 'NUDGE_KIND_UNSPECIFIED', '2': 0},
    {'1': 'NUDGE_KIND_DEFAULT', '2': 1},
    {'1': 'NUDGE_KIND_FEEDBACK', '2': 2},
    {'1': 'NUDGE_KIND_CHECK_CERTAINTY', '2': 3},
    {'1': 'NUDGE_KIND_PLAN', '2': 4},
    {'1': 'NUDGE_KIND_FEWER_CHOICES', '2': 5},
    {'1': 'NUDGE_KIND_WHAT_IT_BUYS', '2': 6},
  ],
};

/// Descriptor for `NudgeKind`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List nudgeKindDescriptor = $convert.base64Decode(
    'CglOdWRnZUtpbmQSGgoWTlVER0VfS0lORF9VTlNQRUNJRklFRBAAEhYKEk5VREdFX0tJTkRfRE'
    'VGQVVMVBABEhcKE05VREdFX0tJTkRfRkVFREJBQ0sQAhIeChpOVURHRV9LSU5EX0NIRUNLX0NF'
    'UlRBSU5UWRADEhMKD05VREdFX0tJTkRfUExBThAEEhwKGE5VREdFX0tJTkRfRkVXRVJfQ0hPSU'
    'NFUxAFEhsKF05VREdFX0tJTkRfV0hBVF9JVF9CVVlTEAY=');

@$core.Deprecated('Use nudgeResponseDescriptor instead')
const NudgeResponse$json = {
  '1': 'NudgeResponse',
  '2': [
    {'1': 'NUDGE_RESPONSE_UNSPECIFIED', '2': 0},
    {'1': 'NUDGE_RESPONSE_TAKEN', '2': 1},
    {'1': 'NUDGE_RESPONSE_DECLINED', '2': 2},
    {'1': 'NUDGE_RESPONSE_IGNORED', '2': 3},
  ],
};

/// Descriptor for `NudgeResponse`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List nudgeResponseDescriptor = $convert.base64Decode(
    'Cg1OdWRnZVJlc3BvbnNlEh4KGk5VREdFX1JFU1BPTlNFX1VOU1BFQ0lGSUVEEAASGAoUTlVER0'
    'VfUkVTUE9OU0VfVEFLRU4QARIbChdOVURHRV9SRVNQT05TRV9ERUNMSU5FRBACEhoKFk5VREdF'
    'X1JFU1BPTlNFX0lHTk9SRUQQAw==');

@$core.Deprecated('Use refresherReasonDescriptor instead')
const RefresherReason$json = {
  '1': 'RefresherReason',
  '2': [
    {'1': 'REFRESHER_REASON_UNSPECIFIED', '2': 0},
    {'1': 'REFRESHER_REASON_FADED', '2': 1},
    {'1': 'REFRESHER_REASON_LOST', '2': 2},
    {'1': 'REFRESHER_REASON_NEVER_SETTLED', '2': 3},
    {'1': 'REFRESHER_REASON_WEAK', '2': 4},
  ],
};

/// Descriptor for `RefresherReason`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List refresherReasonDescriptor = $convert.base64Decode(
    'Cg9SZWZyZXNoZXJSZWFzb24SIAocUkVGUkVTSEVSX1JFQVNPTl9VTlNQRUNJRklFRBAAEhoKFl'
    'JFRlJFU0hFUl9SRUFTT05fRkFERUQQARIZChVSRUZSRVNIRVJfUkVBU09OX0xPU1QQAhIiCh5S'
    'RUZSRVNIRVJfUkVBU09OX05FVkVSX1NFVFRMRUQQAxIZChVSRUZSRVNIRVJfUkVBU09OX1dFQU'
    'sQBA==');

@$core.Deprecated('Use refresherStatusDescriptor instead')
const RefresherStatus$json = {
  '1': 'RefresherStatus',
  '2': [
    {'1': 'REFRESHER_STATUS_UNSPECIFIED', '2': 0},
    {'1': 'REFRESHER_STATUS_PLANNED', '2': 1},
    {'1': 'REFRESHER_STATUS_DONE', '2': 2},
    {'1': 'REFRESHER_STATUS_SNOOZED', '2': 3},
    {'1': 'REFRESHER_STATUS_DISMISSED', '2': 4},
    {'1': 'REFRESHER_STATUS_OFFERED', '2': 5},
  ],
};

/// Descriptor for `RefresherStatus`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List refresherStatusDescriptor = $convert.base64Decode(
    'Cg9SZWZyZXNoZXJTdGF0dXMSIAocUkVGUkVTSEVSX1NUQVRVU19VTlNQRUNJRklFRBAAEhwKGF'
    'JFRlJFU0hFUl9TVEFUVVNfUExBTk5FRBABEhkKFVJFRlJFU0hFUl9TVEFUVVNfRE9ORRACEhwK'
    'GFJFRlJFU0hFUl9TVEFUVVNfU05PT1pFRBADEh4KGlJFRlJFU0hFUl9TVEFUVVNfRElTTUlTU0'
    'VEEAQSHAoYUkVGUkVTSEVSX1NUQVRVU19PRkZFUkVEEAU=');

@$core.Deprecated('Use toolDescriptor instead')
const Tool$json = {
  '1': 'Tool',
  '2': [
    {'1': 'TOOL_UNSPECIFIED', '2': 0},
    {'1': 'TOOL_PEN', '2': 1},
    {'1': 'TOOL_PENCIL', '2': 2},
    {'1': 'TOOL_HIGHLIGHTER', '2': 3},
  ],
};

/// Descriptor for `Tool`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List toolDescriptor = $convert.base64Decode(
    'CgRUb29sEhQKEFRPT0xfVU5TUEVDSUZJRUQQABIMCghUT09MX1BFThABEg8KC1RPT0xfUEVOQ0'
    'lMEAISFAoQVE9PTF9ISUdITElHSFRFUhAD');

@$core.Deprecated('Use eventDescriptor instead')
const Event$json = {
  '1': 'Event',
  '2': [
    {'1': 'event_id', '3': 1, '4': 1, '5': 9, '10': 'eventId'},
    {
      '1': 'at',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.google.protobuf.Timestamp',
      '10': 'at'
    },
    {
      '1': 'source',
      '3': 3,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Source',
      '10': 'source'
    },
    {
      '1': 'context',
      '3': 4,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Context',
      '10': 'context'
    },
    {'1': 'topic_ids', '3': 5, '4': 3, '5': 9, '10': 'topicIds'},
    {
      '1': 'utc_offset_minutes',
      '3': 6,
      '4': 1,
      '5': 17,
      '9': 1,
      '10': 'utcOffsetMinutes',
      '17': true
    },
    {'1': 'time_zone', '3': 7, '4': 1, '5': 9, '10': 'timeZone'},
    {
      '1': 'answer',
      '3': 10,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Answer',
      '9': 0,
      '10': 'answer'
    },
    {
      '1': 'question',
      '3': 11,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Question',
      '9': 0,
      '10': 'question'
    },
    {
      '1': 'prediction',
      '3': 12,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Prediction',
      '9': 0,
      '10': 'prediction'
    },
    {
      '1': 'explanation',
      '3': 13,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Explanation',
      '9': 0,
      '10': 'explanation'
    },
    {
      '1': 'help',
      '3': 14,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.HelpUsed',
      '9': 0,
      '10': 'help'
    },
    {
      '1': 'exercise',
      '3': 15,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Exercise',
      '9': 0,
      '10': 'exercise'
    },
    {
      '1': 'declared',
      '3': 16,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Declared',
      '9': 0,
      '10': 'declared'
    },
    {
      '1': 'correction',
      '3': 17,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Correction',
      '9': 0,
      '10': 'correction'
    },
    {
      '1': 'nudge',
      '3': 18,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Nudge',
      '9': 0,
      '10': 'nudge'
    },
    {
      '1': 'refresher',
      '3': 19,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Refresher',
      '9': 0,
      '10': 'refresher'
    },
    {
      '1': 'page_edit',
      '3': 20,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.PageEdit',
      '9': 0,
      '10': 'pageEdit'
    },
    {
      '1': 'note_taken',
      '3': 21,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.NoteTaken',
      '9': 0,
      '10': 'noteTaken'
    },
    {
      '1': 'told',
      '3': 22,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Told',
      '9': 0,
      '10': 'told'
    },
  ],
  '8': [
    {'1': 'what'},
    {'1': '_utc_offset_minutes'},
  ],
};

/// Descriptor for `Event`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List eventDescriptor = $convert.base64Decode(
    'CgVFdmVudBIZCghldmVudF9pZBgBIAEoCVIHZXZlbnRJZBIqCgJhdBgCIAEoCzIaLmdvb2dsZS'
    '5wcm90b2J1Zi5UaW1lc3RhbXBSAmF0EjIKBnNvdXJjZRgDIAEoCzIaLmxlYXJuaW5nX3N0dWRp'
    'by52MS5Tb3VyY2VSBnNvdXJjZRI1Cgdjb250ZXh0GAQgASgLMhsubGVhcm5pbmdfc3R1ZGlvLn'
    'YxLkNvbnRleHRSB2NvbnRleHQSGwoJdG9waWNfaWRzGAUgAygJUgh0b3BpY0lkcxIxChJ1dGNf'
    'b2Zmc2V0X21pbnV0ZXMYBiABKBFIAVIQdXRjT2Zmc2V0TWludXRlc4gBARIbCgl0aW1lX3pvbm'
    'UYByABKAlSCHRpbWVab25lEjQKBmFuc3dlchgKIAEoCzIaLmxlYXJuaW5nX3N0dWRpby52MS5B'
    'bnN3ZXJIAFIGYW5zd2VyEjoKCHF1ZXN0aW9uGAsgASgLMhwubGVhcm5pbmdfc3R1ZGlvLnYxLl'
    'F1ZXN0aW9uSABSCHF1ZXN0aW9uEkAKCnByZWRpY3Rpb24YDCABKAsyHi5sZWFybmluZ19zdHVk'
    'aW8udjEuUHJlZGljdGlvbkgAUgpwcmVkaWN0aW9uEkMKC2V4cGxhbmF0aW9uGA0gASgLMh8ubG'
    'Vhcm5pbmdfc3R1ZGlvLnYxLkV4cGxhbmF0aW9uSABSC2V4cGxhbmF0aW9uEjIKBGhlbHAYDiAB'
    'KAsyHC5sZWFybmluZ19zdHVkaW8udjEuSGVscFVzZWRIAFIEaGVscBI6CghleGVyY2lzZRgPIA'
    'EoCzIcLmxlYXJuaW5nX3N0dWRpby52MS5FeGVyY2lzZUgAUghleGVyY2lzZRI6CghkZWNsYXJl'
    'ZBgQIAEoCzIcLmxlYXJuaW5nX3N0dWRpby52MS5EZWNsYXJlZEgAUghkZWNsYXJlZBJACgpjb3'
    'JyZWN0aW9uGBEgASgLMh4ubGVhcm5pbmdfc3R1ZGlvLnYxLkNvcnJlY3Rpb25IAFIKY29ycmVj'
    'dGlvbhIxCgVudWRnZRgSIAEoCzIZLmxlYXJuaW5nX3N0dWRpby52MS5OdWRnZUgAUgVudWRnZR'
    'I9CglyZWZyZXNoZXIYEyABKAsyHS5sZWFybmluZ19zdHVkaW8udjEuUmVmcmVzaGVySABSCXJl'
    'ZnJlc2hlchI7CglwYWdlX2VkaXQYFCABKAsyHC5sZWFybmluZ19zdHVkaW8udjEuUGFnZUVkaX'
    'RIAFIIcGFnZUVkaXQSPgoKbm90ZV90YWtlbhgVIAEoCzIdLmxlYXJuaW5nX3N0dWRpby52MS5O'
    'b3RlVGFrZW5IAFIJbm90ZVRha2VuEi4KBHRvbGQYFiABKAsyGC5sZWFybmluZ19zdHVkaW8udj'
    'EuVG9sZEgAUgR0b2xkQgYKBHdoYXRCFQoTX3V0Y19vZmZzZXRfbWludXRlcw==');

@$core.Deprecated('Use answerDescriptor instead')
const Answer$json = {
  '1': 'Answer',
  '2': [
    {'1': 'check_id', '3': 1, '4': 1, '5': 9, '10': 'checkId'},
    {'1': 'correct', '3': 2, '4': 1, '5': 8, '10': 'correct'},
    {
      '1': 'confidence',
      '3': 3,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.Confidence',
      '10': 'confidence'
    },
    {'1': 'reasoning', '3': 4, '4': 1, '5': 9, '10': 'reasoning'},
    {'1': 'attempt', '3': 5, '4': 1, '5': 5, '10': 'attempt'},
    {'1': 'cued', '3': 6, '4': 1, '5': 8, '10': 'cued'},
    {
      '1': 'expected_recall',
      '3': 7,
      '4': 1,
      '5': 1,
      '9': 0,
      '10': 'expectedRecall',
      '17': true
    },
  ],
  '8': [
    {'1': '_expected_recall'},
  ],
};

/// Descriptor for `Answer`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List answerDescriptor = $convert.base64Decode(
    'CgZBbnN3ZXISGQoIY2hlY2tfaWQYASABKAlSB2NoZWNrSWQSGAoHY29ycmVjdBgCIAEoCFIHY2'
    '9ycmVjdBI+Cgpjb25maWRlbmNlGAMgASgOMh4ubGVhcm5pbmdfc3R1ZGlvLnYxLkNvbmZpZGVu'
    'Y2VSCmNvbmZpZGVuY2USHAoJcmVhc29uaW5nGAQgASgJUglyZWFzb25pbmcSGAoHYXR0ZW1wdB'
    'gFIAEoBVIHYXR0ZW1wdBISCgRjdWVkGAYgASgIUgRjdWVkEiwKD2V4cGVjdGVkX3JlY2FsbBgH'
    'IAEoAUgAUg5leHBlY3RlZFJlY2FsbIgBAUISChBfZXhwZWN0ZWRfcmVjYWxs');

@$core.Deprecated('Use beliefDescriptor instead')
const Belief$json = {
  '1': 'Belief',
  '2': [
    {'1': 'topic_id', '3': 1, '4': 1, '5': 9, '10': 'topicId'},
    {'1': 'mastery', '3': 2, '4': 1, '5': 1, '10': 'mastery'},
    {
      '1': 'recall_now',
      '3': 3,
      '4': 1,
      '5': 1,
      '9': 0,
      '10': 'recallNow',
      '17': true
    },
    {
      '1': 'state',
      '3': 4,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.TopicState',
      '10': 'state'
    },
    {
      '1': 'calibration',
      '3': 5,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Calibration',
      '10': 'calibration'
    },
    {
      '1': 'declared',
      '3': 6,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.Fluency',
      '10': 'declared'
    },
    {
      '1': 'shown',
      '3': 7,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.Fluency',
      '10': 'shown'
    },
    {
      '1': 'reasons',
      '3': 8,
      '4': 3,
      '5': 11,
      '6': '.learning_studio.v1.Reason',
      '10': 'reasons'
    },
    {
      '1': 'fading',
      '3': 9,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Fading',
      '10': 'fading'
    },
  ],
  '8': [
    {'1': '_recall_now'},
  ],
};

/// Descriptor for `Belief`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List beliefDescriptor = $convert.base64Decode(
    'CgZCZWxpZWYSGQoIdG9waWNfaWQYASABKAlSB3RvcGljSWQSGAoHbWFzdGVyeRgCIAEoAVIHbW'
    'FzdGVyeRIiCgpyZWNhbGxfbm93GAMgASgBSABSCXJlY2FsbE5vd4gBARI0CgVzdGF0ZRgEIAEo'
    'DjIeLmxlYXJuaW5nX3N0dWRpby52MS5Ub3BpY1N0YXRlUgVzdGF0ZRJBCgtjYWxpYnJhdGlvbh'
    'gFIAEoCzIfLmxlYXJuaW5nX3N0dWRpby52MS5DYWxpYnJhdGlvblILY2FsaWJyYXRpb24SNwoI'
    'ZGVjbGFyZWQYBiABKA4yGy5sZWFybmluZ19zdHVkaW8udjEuRmx1ZW5jeVIIZGVjbGFyZWQSMQ'
    'oFc2hvd24YByABKA4yGy5sZWFybmluZ19zdHVkaW8udjEuRmx1ZW5jeVIFc2hvd24SNAoHcmVh'
    'c29ucxgIIAMoCzIaLmxlYXJuaW5nX3N0dWRpby52MS5SZWFzb25SB3JlYXNvbnMSMgoGZmFkaW'
    '5nGAkgASgLMhoubGVhcm5pbmdfc3R1ZGlvLnYxLkZhZGluZ1IGZmFkaW5nQg0KC19yZWNhbGxf'
    'bm93');

@$core.Deprecated('Use fadingDescriptor instead')
const Fading$json = {
  '1': 'Fading',
  '2': [
    {'1': 'stability_days', '3': 1, '4': 1, '5': 1, '10': 'stabilityDays'},
    {
      '1': 'expected_by',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.google.protobuf.Timestamp',
      '10': 'expectedBy'
    },
    {'1': 'pace', '3': 3, '4': 1, '5': 1, '10': 'pace'},
    {'1': 'recalls', '3': 4, '4': 1, '5': 5, '10': 'recalls'},
  ],
};

/// Descriptor for `Fading`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List fadingDescriptor = $convert.base64Decode(
    'CgZGYWRpbmcSJQoOc3RhYmlsaXR5X2RheXMYASABKAFSDXN0YWJpbGl0eURheXMSOwoLZXhwZW'
    'N0ZWRfYnkYAiABKAsyGi5nb29nbGUucHJvdG9idWYuVGltZXN0YW1wUgpleHBlY3RlZEJ5EhIK'
    'BHBhY2UYAyABKAFSBHBhY2USGAoHcmVjYWxscxgEIAEoBVIHcmVjYWxscw==');

@$core.Deprecated('Use refresherDescriptor instead')
const Refresher$json = {
  '1': 'Refresher',
  '2': [
    {'1': 'refresher_id', '3': 1, '4': 1, '5': 9, '10': 'refresherId'},
    {'1': 'topic_id', '3': 2, '4': 1, '5': 9, '10': 'topicId'},
    {
      '1': 'reason',
      '3': 3,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.RefresherReason',
      '10': 'reason'
    },
    {'1': 'note', '3': 4, '4': 1, '5': 9, '10': 'note'},
    {'1': 'minutes', '3': 5, '4': 1, '5': 5, '10': 'minutes'},
    {
      '1': 'due',
      '3': 6,
      '4': 1,
      '5': 11,
      '6': '.google.protobuf.Timestamp',
      '10': 'due'
    },
    {
      '1': 'status',
      '3': 7,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.RefresherStatus',
      '10': 'status'
    },
  ],
};

/// Descriptor for `Refresher`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List refresherDescriptor = $convert.base64Decode(
    'CglSZWZyZXNoZXISIQoMcmVmcmVzaGVyX2lkGAEgASgJUgtyZWZyZXNoZXJJZBIZCgh0b3BpY1'
    '9pZBgCIAEoCVIHdG9waWNJZBI7CgZyZWFzb24YAyABKA4yIy5sZWFybmluZ19zdHVkaW8udjEu'
    'UmVmcmVzaGVyUmVhc29uUgZyZWFzb24SEgoEbm90ZRgEIAEoCVIEbm90ZRIYCgdtaW51dGVzGA'
    'UgASgFUgdtaW51dGVzEiwKA2R1ZRgGIAEoCzIaLmdvb2dsZS5wcm90b2J1Zi5UaW1lc3RhbXBS'
    'A2R1ZRI7CgZzdGF0dXMYByABKA4yIy5sZWFybmluZ19zdHVkaW8udjEuUmVmcmVzaGVyU3RhdH'
    'VzUgZzdGF0dXM=');

@$core.Deprecated('Use anchorDescriptor instead')
const Anchor$json = {
  '1': 'Anchor',
  '2': [
    {'1': 'anchor_id', '3': 1, '4': 1, '5': 9, '10': 'anchorId'},
    {
      '1': 'context',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.learning_studio.v1.Context',
      '10': 'context'
    },
    {'1': 'source_version', '3': 3, '4': 1, '5': 9, '10': 'sourceVersion'},
    {
      '1': 'areas',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.learning_studio.v1.Area',
      '10': 'areas'
    },
    {'1': 'quote', '3': 5, '4': 1, '5': 9, '10': 'quote'},
    {'1': 'before', '3': 6, '4': 1, '5': 9, '10': 'before'},
    {'1': 'after', '3': 7, '4': 1, '5': 9, '10': 'after'},
    {'1': 'note_id', '3': 8, '4': 1, '5': 9, '10': 'noteId'},
    {'1': 'ink_file', '3': 9, '4': 1, '5': 9, '10': 'inkFile'},
    {'1': 'topic_ids', '3': 10, '4': 3, '5': 9, '10': 'topicIds'},
    {
      '1': 'created',
      '3': 11,
      '4': 1,
      '5': 11,
      '6': '.google.protobuf.Timestamp',
      '10': 'created'
    },
    {
      '1': 'utc_offset_minutes',
      '3': 12,
      '4': 1,
      '5': 17,
      '9': 0,
      '10': 'utcOffsetMinutes',
      '17': true
    },
  ],
  '8': [
    {'1': '_utc_offset_minutes'},
  ],
};

/// Descriptor for `Anchor`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List anchorDescriptor = $convert.base64Decode(
    'CgZBbmNob3ISGwoJYW5jaG9yX2lkGAEgASgJUghhbmNob3JJZBI1Cgdjb250ZXh0GAIgASgLMh'
    'subGVhcm5pbmdfc3R1ZGlvLnYxLkNvbnRleHRSB2NvbnRleHQSJQoOc291cmNlX3ZlcnNpb24Y'
    'AyABKAlSDXNvdXJjZVZlcnNpb24SLgoFYXJlYXMYBCADKAsyGC5sZWFybmluZ19zdHVkaW8udj'
    'EuQXJlYVIFYXJlYXMSFAoFcXVvdGUYBSABKAlSBXF1b3RlEhYKBmJlZm9yZRgGIAEoCVIGYmVm'
    'b3JlEhQKBWFmdGVyGAcgASgJUgVhZnRlchIXCgdub3RlX2lkGAggASgJUgZub3RlSWQSGQoIaW'
    '5rX2ZpbGUYCSABKAlSB2lua0ZpbGUSGwoJdG9waWNfaWRzGAogAygJUgh0b3BpY0lkcxI0Cgdj'
    'cmVhdGVkGAsgASgLMhouZ29vZ2xlLnByb3RvYnVmLlRpbWVzdGFtcFIHY3JlYXRlZBIxChJ1dG'
    'Nfb2Zmc2V0X21pbnV0ZXMYDCABKBFIAFIQdXRjT2Zmc2V0TWludXRlc4gBAUIVChNfdXRjX29m'
    'ZnNldF9taW51dGVz');

@$core.Deprecated('Use topicDescriptor instead')
const Topic$json = {
  '1': 'Topic',
  '2': [
    {'1': 'topic_id', '3': 1, '4': 1, '5': 9, '10': 'topicId'},
    {'1': 'name', '3': 2, '4': 1, '5': 9, '10': 'name'},
    {'1': 'area_id', '3': 3, '4': 1, '5': 9, '10': 'areaId'},
    {
      '1': 'concepts',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.learning_studio.v1.ConceptRef',
      '10': 'concepts'
    },
    {'1': 'prerequisites', '3': 5, '4': 3, '5': 9, '10': 'prerequisites'},
  ],
};

/// Descriptor for `Topic`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List topicDescriptor = $convert.base64Decode(
    'CgVUb3BpYxIZCgh0b3BpY19pZBgBIAEoCVIHdG9waWNJZBISCgRuYW1lGAIgASgJUgRuYW1lEh'
    'cKB2FyZWFfaWQYAyABKAlSBmFyZWFJZBI6Cghjb25jZXB0cxgEIAMoCzIeLmxlYXJuaW5nX3N0'
    'dWRpby52MS5Db25jZXB0UmVmUghjb25jZXB0cxIkCg1wcmVyZXF1aXNpdGVzGAUgAygJUg1wcm'
    'VyZXF1aXNpdGVz');

@$core.Deprecated('Use conceptRefDescriptor instead')
const ConceptRef$json = {
  '1': 'ConceptRef',
  '2': [
    {'1': 'course_id', '3': 1, '4': 1, '5': 9, '10': 'courseId'},
    {'1': 'concept_id', '3': 2, '4': 1, '5': 9, '10': 'conceptId'},
    {'1': 'confirmed', '3': 3, '4': 1, '5': 8, '10': 'confirmed'},
  ],
};

/// Descriptor for `ConceptRef`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List conceptRefDescriptor = $convert.base64Decode(
    'CgpDb25jZXB0UmVmEhsKCWNvdXJzZV9pZBgBIAEoCVIIY291cnNlSWQSHQoKY29uY2VwdF9pZB'
    'gCIAEoCVIJY29uY2VwdElkEhwKCWNvbmZpcm1lZBgDIAEoCFIJY29uZmlybWVk');

@$core.Deprecated('Use contextDescriptor instead')
const Context$json = {
  '1': 'Context',
  '2': [
    {'1': 'course_id', '3': 1, '4': 1, '5': 9, '10': 'courseId'},
    {'1': 'course_commit', '3': 2, '4': 1, '5': 9, '10': 'courseCommit'},
    {'1': 'lecture_id', '3': 3, '4': 1, '5': 9, '10': 'lectureId'},
    {'1': 'step_id', '3': 4, '4': 1, '5': 9, '10': 'stepId'},
    {'1': 'paper_id', '3': 5, '4': 1, '5': 9, '10': 'paperId'},
    {'1': 'page', '3': 6, '4': 1, '5': 5, '10': 'page'},
  ],
};

/// Descriptor for `Context`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List contextDescriptor = $convert.base64Decode(
    'CgdDb250ZXh0EhsKCWNvdXJzZV9pZBgBIAEoCVIIY291cnNlSWQSIwoNY291cnNlX2NvbW1pdB'
    'gCIAEoCVIMY291cnNlQ29tbWl0Eh0KCmxlY3R1cmVfaWQYAyABKAlSCWxlY3R1cmVJZBIXCgdz'
    'dGVwX2lkGAQgASgJUgZzdGVwSWQSGQoIcGFwZXJfaWQYBSABKAlSB3BhcGVySWQSEgoEcGFnZR'
    'gGIAEoBVIEcGFnZQ==');

@$core.Deprecated('Use questionDescriptor instead')
const Question$json = {
  '1': 'Question',
  '2': [
    {'1': 'text', '3': 1, '4': 1, '5': 9, '10': 'text'},
  ],
};

/// Descriptor for `Question`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List questionDescriptor =
    $convert.base64Decode('CghRdWVzdGlvbhISCgR0ZXh0GAEgASgJUgR0ZXh0');

@$core.Deprecated('Use predictionDescriptor instead')
const Prediction$json = {
  '1': 'Prediction',
  '2': [
    {'1': 'text', '3': 1, '4': 1, '5': 9, '10': 'text'},
    {
      '1': 'confidence',
      '3': 2,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.Confidence',
      '10': 'confidence'
    },
  ],
};

/// Descriptor for `Prediction`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List predictionDescriptor = $convert.base64Decode(
    'CgpQcmVkaWN0aW9uEhIKBHRleHQYASABKAlSBHRleHQSPgoKY29uZmlkZW5jZRgCIAEoDjIeLm'
    'xlYXJuaW5nX3N0dWRpby52MS5Db25maWRlbmNlUgpjb25maWRlbmNl');

@$core.Deprecated('Use explanationDescriptor instead')
const Explanation$json = {
  '1': 'Explanation',
  '2': [
    {'1': 'text', '3': 1, '4': 1, '5': 9, '10': 'text'},
  ],
};

/// Descriptor for `Explanation`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List explanationDescriptor =
    $convert.base64Decode('CgtFeHBsYW5hdGlvbhISCgR0ZXh0GAEgASgJUgR0ZXh0');

@$core.Deprecated('Use helpUsedDescriptor instead')
const HelpUsed$json = {
  '1': 'HelpUsed',
  '2': [
    {'1': 'kind', '3': 1, '4': 1, '5': 9, '10': 'kind'},
  ],
};

/// Descriptor for `HelpUsed`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List helpUsedDescriptor =
    $convert.base64Decode('CghIZWxwVXNlZBISCgRraW5kGAEgASgJUgRraW5k');

@$core.Deprecated('Use exerciseDescriptor instead')
const Exercise$json = {
  '1': 'Exercise',
  '2': [
    {'1': 'exercise_id', '3': 1, '4': 1, '5': 9, '10': 'exerciseId'},
    {'1': 'status', '3': 2, '4': 1, '5': 9, '10': 'status'},
  ],
};

/// Descriptor for `Exercise`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List exerciseDescriptor = $convert.base64Decode(
    'CghFeGVyY2lzZRIfCgtleGVyY2lzZV9pZBgBIAEoCVIKZXhlcmNpc2VJZBIWCgZzdGF0dXMYAi'
    'ABKAlSBnN0YXR1cw==');

@$core.Deprecated('Use declaredDescriptor instead')
const Declared$json = {
  '1': 'Declared',
  '2': [
    {'1': 'area_id', '3': 1, '4': 1, '5': 9, '10': 'areaId'},
    {
      '1': 'level',
      '3': 2,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.Fluency',
      '10': 'level'
    },
  ],
};

/// Descriptor for `Declared`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List declaredDescriptor = $convert.base64Decode(
    'CghEZWNsYXJlZBIXCgdhcmVhX2lkGAEgASgJUgZhcmVhSWQSMQoFbGV2ZWwYAiABKA4yGy5sZW'
    'FybmluZ19zdHVkaW8udjEuRmx1ZW5jeVIFbGV2ZWw=');

@$core.Deprecated('Use correctionDescriptor instead')
const Correction$json = {
  '1': 'Correction',
  '2': [
    {'1': 'claim', '3': 1, '4': 1, '5': 9, '10': 'claim'},
  ],
};

/// Descriptor for `Correction`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List correctionDescriptor =
    $convert.base64Decode('CgpDb3JyZWN0aW9uEhQKBWNsYWltGAEgASgJUgVjbGFpbQ==');

@$core.Deprecated('Use calibrationDescriptor instead')
const Calibration$json = {
  '1': 'Calibration',
  '2': [
    {'1': 'sure', '3': 1, '4': 1, '5': 5, '10': 'sure'},
    {'1': 'sure_wrong', '3': 2, '4': 1, '5': 5, '10': 'sureWrong'},
    {'1': 'unsure', '3': 3, '4': 1, '5': 5, '10': 'unsure'},
    {'1': 'unsure_right', '3': 4, '4': 1, '5': 5, '10': 'unsureRight'},
  ],
};

/// Descriptor for `Calibration`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List calibrationDescriptor = $convert.base64Decode(
    'CgtDYWxpYnJhdGlvbhISCgRzdXJlGAEgASgFUgRzdXJlEh0KCnN1cmVfd3JvbmcYAiABKAVSCX'
    'N1cmVXcm9uZxIWCgZ1bnN1cmUYAyABKAVSBnVuc3VyZRIhCgx1bnN1cmVfcmlnaHQYBCABKAVS'
    'C3Vuc3VyZVJpZ2h0');

@$core.Deprecated('Use reasonDescriptor instead')
const Reason$json = {
  '1': 'Reason',
  '2': [
    {'1': 'text', '3': 1, '4': 1, '5': 9, '10': 'text'},
    {'1': 'event_ids', '3': 2, '4': 3, '5': 9, '10': 'eventIds'},
  ],
};

/// Descriptor for `Reason`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List reasonDescriptor = $convert.base64Decode(
    'CgZSZWFzb24SEgoEdGV4dBgBIAEoCVIEdGV4dBIbCglldmVudF9pZHMYAiADKAlSCGV2ZW50SW'
    'Rz');

@$core.Deprecated('Use sourceDescriptor instead')
const Source$json = {
  '1': 'Source',
  '2': [
    {'1': 'device_id', '3': 1, '4': 1, '5': 9, '10': 'deviceId'},
    {'1': 'client', '3': 2, '4': 1, '5': 9, '10': 'client'},
    {'1': 'client_version', '3': 3, '4': 1, '5': 9, '10': 'clientVersion'},
  ],
};

/// Descriptor for `Source`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List sourceDescriptor = $convert.base64Decode(
    'CgZTb3VyY2USGwoJZGV2aWNlX2lkGAEgASgJUghkZXZpY2VJZBIWCgZjbGllbnQYAiABKAlSBm'
    'NsaWVudBIlCg5jbGllbnRfdmVyc2lvbhgDIAEoCVINY2xpZW50VmVyc2lvbg==');

@$core.Deprecated('Use nudgeDescriptor instead')
const Nudge$json = {
  '1': 'Nudge',
  '2': [
    {
      '1': 'kind',
      '3': 1,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.NudgeKind',
      '10': 'kind'
    },
    {'1': 'text', '3': 2, '4': 1, '5': 9, '10': 'text'},
    {
      '1': 'response',
      '3': 3,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.NudgeResponse',
      '10': 'response'
    },
  ],
};

/// Descriptor for `Nudge`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List nudgeDescriptor = $convert.base64Decode(
    'CgVOdWRnZRIxCgRraW5kGAEgASgOMh0ubGVhcm5pbmdfc3R1ZGlvLnYxLk51ZGdlS2luZFIEa2'
    'luZBISCgR0ZXh0GAIgASgJUgR0ZXh0Ej0KCHJlc3BvbnNlGAMgASgOMiEubGVhcm5pbmdfc3R1'
    'ZGlvLnYxLk51ZGdlUmVzcG9uc2VSCHJlc3BvbnNl');

@$core.Deprecated('Use pageEditDescriptor instead')
const PageEdit$json = {
  '1': 'PageEdit',
  '2': [
    {'1': 'page_id', '3': 1, '4': 1, '5': 9, '10': 'pageId'},
    {'1': 'old_text', '3': 2, '4': 1, '5': 9, '10': 'oldText'},
    {'1': 'new_text', '3': 3, '4': 1, '5': 9, '10': 'newText'},
    {'1': 'evidence', '3': 4, '4': 3, '5': 9, '10': 'evidence'},
  ],
};

/// Descriptor for `PageEdit`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List pageEditDescriptor = $convert.base64Decode(
    'CghQYWdlRWRpdBIXCgdwYWdlX2lkGAEgASgJUgZwYWdlSWQSGQoIb2xkX3RleHQYAiABKAlSB2'
    '9sZFRleHQSGQoIbmV3X3RleHQYAyABKAlSB25ld1RleHQSGgoIZXZpZGVuY2UYBCADKAlSCGV2'
    'aWRlbmNl');

@$core.Deprecated('Use toldDescriptor instead')
const Told$json = {
  '1': 'Told',
  '2': [
    {'1': 'line_id', '3': 1, '4': 1, '5': 9, '10': 'lineId'},
    {'1': 'area_id', '3': 2, '4': 1, '5': 9, '10': 'areaId'},
    {'1': 'choice', '3': 3, '4': 1, '5': 9, '10': 'choice'},
  ],
};

/// Descriptor for `Told`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List toldDescriptor = $convert.base64Decode(
    'CgRUb2xkEhcKB2xpbmVfaWQYASABKAlSBmxpbmVJZBIXCgdhcmVhX2lkGAIgASgJUgZhcmVhSW'
    'QSFgoGY2hvaWNlGAMgASgJUgZjaG9pY2U=');

@$core.Deprecated('Use noteTakenDescriptor instead')
const NoteTaken$json = {
  '1': 'NoteTaken',
  '2': [
    {'1': 'note_id', '3': 1, '4': 1, '5': 9, '10': 'noteId'},
    {'1': 'anchor_id', '3': 2, '4': 1, '5': 9, '10': 'anchorId'},
  ],
};

/// Descriptor for `NoteTaken`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List noteTakenDescriptor = $convert.base64Decode(
    'CglOb3RlVGFrZW4SFwoHbm90ZV9pZBgBIAEoCVIGbm90ZUlkEhsKCWFuY2hvcl9pZBgCIAEoCV'
    'IIYW5jaG9ySWQ=');

@$core.Deprecated('Use areaDescriptor instead')
const Area$json = {
  '1': 'Area',
  '2': [
    {'1': 'x', '3': 1, '4': 1, '5': 1, '10': 'x'},
    {'1': 'y', '3': 2, '4': 1, '5': 1, '10': 'y'},
    {'1': 'width', '3': 3, '4': 1, '5': 1, '10': 'width'},
    {'1': 'height', '3': 4, '4': 1, '5': 1, '10': 'height'},
    {'1': 'page', '3': 5, '4': 1, '5': 5, '10': 'page'},
  ],
};

/// Descriptor for `Area`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List areaDescriptor = $convert.base64Decode(
    'CgRBcmVhEgwKAXgYASABKAFSAXgSDAoBeRgCIAEoAVIBeRIUCgV3aWR0aBgDIAEoAVIFd2lkdG'
    'gSFgoGaGVpZ2h0GAQgASgBUgZoZWlnaHQSEgoEcGFnZRgFIAEoBVIEcGFnZQ==');

@$core.Deprecated('Use inkDescriptor instead')
const Ink$json = {
  '1': 'Ink',
  '2': [
    {
      '1': 'strokes',
      '3': 1,
      '4': 3,
      '5': 11,
      '6': '.learning_studio.v1.Stroke',
      '10': 'strokes'
    },
    {'1': 'width', '3': 2, '4': 1, '5': 1, '10': 'width'},
    {'1': 'height', '3': 3, '4': 1, '5': 1, '10': 'height'},
  ],
};

/// Descriptor for `Ink`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List inkDescriptor = $convert.base64Decode(
    'CgNJbmsSNAoHc3Ryb2tlcxgBIAMoCzIaLmxlYXJuaW5nX3N0dWRpby52MS5TdHJva2VSB3N0cm'
    '9rZXMSFAoFd2lkdGgYAiABKAFSBXdpZHRoEhYKBmhlaWdodBgDIAEoAVIGaGVpZ2h0');

@$core.Deprecated('Use strokeDescriptor instead')
const Stroke$json = {
  '1': 'Stroke',
  '2': [
    {'1': 'color', '3': 1, '4': 1, '5': 7, '10': 'color'},
    {'1': 'width', '3': 2, '4': 1, '5': 1, '10': 'width'},
    {'1': 'xy', '3': 3, '4': 3, '5': 17, '10': 'xy'},
    {'1': 'pressure', '3': 4, '4': 3, '5': 13, '10': 'pressure'},
    {'1': 'millis', '3': 5, '4': 3, '5': 13, '10': 'millis'},
    {
      '1': 'tool',
      '3': 6,
      '4': 1,
      '5': 14,
      '6': '.learning_studio.v1.Tool',
      '10': 'tool'
    },
  ],
};

/// Descriptor for `Stroke`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List strokeDescriptor = $convert.base64Decode(
    'CgZTdHJva2USFAoFY29sb3IYASABKAdSBWNvbG9yEhQKBXdpZHRoGAIgASgBUgV3aWR0aBIOCg'
    'J4eRgDIAMoEVICeHkSGgoIcHJlc3N1cmUYBCADKA1SCHByZXNzdXJlEhYKBm1pbGxpcxgFIAMo'
    'DVIGbWlsbGlzEiwKBHRvb2wYBiABKA4yGC5sZWFybmluZ19zdHVkaW8udjEuVG9vbFIEdG9vbA'
    '==');
