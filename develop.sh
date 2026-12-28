#!/bin/sh
# Usage: develop.sh dtl-folder [maturin command]
#
# Builds this package with the DTL in a copy of the ionzero/dtl repository, and not
# with the published one, and installs it in the current virtual environment:
#
#   ./develop.sh ../dtl && pytest
#   ./develop.sh ../dtl build --out dist
#
# This also brings tests/conformance up to date with that copy.
set -e
core=$(cd "$1" && pwd)
shift
cd "$(dirname "$0")"
[ $# -gt 0 ] || set -- develop

cp "$core/conformance/cases.jsonl" "$core/conformance/changed.json" tests/conformance/
maturin "$@" --release --config "patch.crates-io.dtl-rs.path='$core/crates/dtl'"
