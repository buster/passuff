#!/usr/bin/env bash
# Gherkin runner for the givn 1.0 verify contract.
#
#   scripts/verify.sh          non_e2e: formatting, clippy, library tests, and
#                              every scenario not tagged @e2e
#   scripts/verify.sh --e2e    e2e: only @e2e scenarios
#
# Both levels execute the same GIVN_FEATURES path. The feature path is made
# absolute because cargo runs the test binary from the crate directory. The
# static gates run in the non_e2e level only, so the e2e invocation stays a
# single test pass.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0

level="non_e2e"
if [[ "${1:-}" == "--e2e" ]]; then
  level="e2e"
fi
export PASSUFF_TEST_LEVEL="$level"

features="${GIVN_FEATURES:-}"
if [[ -z "$features" ]]; then
  if compgen -G "$root/givn/changes/*/specs" >/dev/null; then
    features="$root/givn/changes"
  else
    features="$root/givn/specs"
  fi
fi
case "$features" in
  /*) ;;
  *) features="$root/$features" ;;
esac
if [[ "$level" == "e2e" ]] && ! grep -Rqs --include='*.feature' '@e2e' "$features"; then
  features="$root/givn/specs"
fi
export GIVN_FEATURES="$features"

result_file="${GIVN_RESULT_FILE:-$root/target/givn-verify-result.json}"
mkdir -p "$(dirname "$result_file")"
rm -f "$result_file"
export GIVN_RESULT_FILE="$result_file"

if [[ "$level" != "e2e" ]]; then
  cargo fmt --all -- --check
  cargo clippy --locked --all-targets -- -D warnings
  cargo clippy --locked -p passuff --all-targets --features test-support -- -D warnings
  cargo test --locked --workspace --lib
fi

cargo test -p passuff --features test-support --test features_runner
