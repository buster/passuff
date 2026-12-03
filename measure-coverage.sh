#!/usr/bin/env bash
# Measure two coverage runs: non_e2e (non-@e2e) and @e2e.
#
# givn supplies GIVN_COVERAGE_NON_E2E_PATH, GIVN_COVERAGE_E2E_PATH and
# GIVN_FEATURES. Both reports are written from distinct instrumentation runs.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$root"

export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0

toolchain="${COVERAGE_TOOLCHAIN:-nightly}"

non_e2e="${GIVN_COVERAGE_NON_E2E_PATH:-$root/coverage/non-e2e-cobertura.xml}"
e2e="${GIVN_COVERAGE_E2E_PATH:-$root/coverage/e2e-cobertura.xml}"
mkdir -p "$(dirname "$non_e2e")" "$(dirname "$e2e")"

features="${GIVN_FEATURES:-givn/changes}"
case "$features" in
  /*) ;;
  *) features="$root/$features" ;;
esac

run_level() {
  local level="$1" output="$2"
  local level_features="$features"
  if [[ "$level" == "e2e" ]]; then
    level_features="${GIVN_COVERAGE_E2E_FEATURES:-$features}"
    if ! grep -Rqs --include='*.feature' '@e2e' "$level_features"; then
      level_features="$root/givn/specs"
    fi
  fi
  cargo "+$toolchain" llvm-cov clean --profraw-only >/dev/null
  if [[ "$level" == "non_e2e" ]]; then
    cargo "+$toolchain" llvm-cov --no-report --branch \
      -p passuff-config -p passuff-core -p passuff \
      --features test-support --lib
  fi
  GIVN_FEATURES="$level_features" \
  PASSUFF_TEST_LEVEL="$level" \
  GIVN_RESULT_FILE="$root/target/coverage-$level-result.json" \
    cargo "+$toolchain" llvm-cov --no-report --branch \
      -p passuff --features test-support --test features_runner
  if [[ "$level" == "e2e" && "$level_features" != "$root/givn/specs" ]]; then
    GIVN_FEATURES="$root/givn/specs" \
    PASSUFF_TEST_LEVEL=e2e \
    GIVN_RESULT_FILE="$root/target/coverage-e2e-permanent-result.json" \
      cargo "+$toolchain" llvm-cov --no-report --branch \
        -p passuff --features test-support --test features_runner
  fi
  local json="$root/target/coverage-$level.json"
  cargo "+$toolchain" llvm-cov report --json --output-path "$json"
  python3 "$root/scripts/json_to_cobertura.py" "$json" "$output"
}

run_level non_e2e "$non_e2e"
run_level e2e "$e2e"

if [[ -z "${KEEP_COVERAGE_TARGET:-}" ]]; then
  cargo "+$toolchain" llvm-cov clean --workspace >/dev/null
fi
