#!/bin/sh
# protoc_plugin at the version pinned in gen/dart/pubspec.lock.
cd "$(dirname "$0")/../gen/dart" && exec dart run protoc_plugin
