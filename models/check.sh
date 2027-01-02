#!/usr/bin/env bash
# Checks the models with TLC: every state of each setup, then each rule switched off,
# which must break a promise, then each case that matters, which must be reached.
#
#   TLA2TOOLS_JAR=<path to tla2tools.jar> ./check.sh          everything
#   TLA2TOOLS_JAR=<path to tla2tools.jar> ./check.sh quick    without the searches through every state
#
# MODELS limits it to some of the models, such as MODELS="Lies Keys".
#
# It needs Java 11 or newer, and tla2tools.jar from the TLA+ project. JAVA picks a Java binary,
# RUNS says how many runs go at the same time (2), HEAP is the memory for each (2g), and TMPDIR says
# where TLC keeps its files. Each run uses one core.
set -euo pipefail
: "${TLA2TOOLS_JAR:?set TLA2TOOLS_JAR to the path of tla2tools.jar}"
# Paths may be given from the caller's folder, and this script works in its own. A bare name in JAVA
# is a command, not a path.
for var in TLA2TOOLS_JAR TMPDIR JAVA; do
  case "$var=${!var:-}" in
    *= | *=/*) ;;
    JAVA=*/* | T*) export "$var=$PWD/${!var}" ;;
  esac
done
cd "$(dirname "$0")"
[[ -f "$TLA2TOOLS_JAR" ]] || { echo "there is no file at $TLA2TOOLS_JAR" >&2; exit 1; }

# One run: a model, a name, what must happen, then changes to the model's .cfg file as NAME=value.
# What must happen is "clean" for every promise, "designed" for every promise of Register that holds
# without WaitClosed and MarkFrozen, or the one promise or case that must break.
one() {
  local model="$1" name="$1/$2" expect="$3" dir="$WORK/$1/$2" change out kind=INVARIANT
  shift 3
  mkdir -p "$dir/tmp"
  cp "$model.cfg" "$dir/run.cfg"
  for change in "$@"; do
    grep -qE "^    ${change%%=*} (=|<-) " "$dir/run.cfg" || { echo "FAIL $name: no setting ${change%%=*}"; return; }
    sed -E "s/^    ${change%%=*} (=|<-) .*/    ${change%%=*} \\1 ${change#*=}/" "$dir/run.cfg" > "$dir/next.cfg"
    mv "$dir/next.cfg" "$dir/run.cfg"
  done
  # Witnesses that differ can't be swapped for each other.
  case " $* " in *" Keepers="*) grep -v '^SYMMETRY' "$dir/run.cfg" > "$dir/next.cfg"; mv "$dir/next.cfg" "$dir/run.cfg" ;; esac
  if [[ "$expect" == designed ]]; then
    sed -e 's/ RecordedIsLast//' -e 's/ OpenIsChecked//' "$dir/run.cfg" > "$dir/next.cfg"
    mv "$dir/next.cfg" "$dir/run.cfg"
  elif [[ "$expect" != clean ]]; then
    case "$expect" in NewHasNumber | RoundsListAll | SignsWhatFits | CaseLateFinal | OthersGoOn | CheckFinds) kind=PROPERTY ;; esac
    sed -e '/^PROPERTIES /d' -e "s/^INVARIANTS .*/$kind $expect/" "$dir/run.cfg" > "$dir/next.cfg"
    mv "$dir/next.cfg" "$dir/run.cfg"
  fi
  # TLC exits with an error when a promise breaks, so its output is read instead.
  out="$("${JAVA:-java}" -XX:+UseSerialGC "-Xmx${HEAP:-2g}" -Djava.io.tmpdir="$dir/tmp" -jar "$TLA2TOOLS_JAR" \
    -metadir "$dir/meta" -workers 1 -deadlock -config "$dir/run.cfg" "$model.tla" 2>&1 || true)"
  rm -rf "$dir/meta"
  if [[ "$expect" == clean || "$expect" == designed ]]; then
    if grep -q "No error has been found" <<<"$out" && grep -q "distinct states found, 0 states left" <<<"$out"; then
      echo "ok   $name: $(grep "distinct states found, 0 states left" <<<"$out" | tail -1)"
    else
      echo "FAIL $name"; grep -E "violated|Error" <<<"$out" | head -3 || true
    fi
  elif grep -qE "(Invariant|Action property) $expect is violated" <<<"$out"; then
    echo "ok   $name: $expect"
  else
    echo "FAIL $name: $expect still holds, or TLC stopped"; grep "Error" <<<"$out" | head -3 || true
  fi
}

if [[ "${1:-}" == --one ]]; then shift; one "$@"; exit; fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/saligan-tlc.XXXXXX")"
export WORK
trap 'rm -rf "$WORK"' EXIT
models=
for model in ${MODELS:-Register Lies Keys Policy Repair}; do
  [[ -f "$model.cfg" ]] || { echo "there is no model called $model" >&2; exit 1; }
  models="${models:+$models|}$model"
done
{
  [[ "${1:-}" == quick ]] || grep -E "^($models) all-" runs.txt
  grep -E "^($models) " runs.txt | grep -v ' all-'
} | xargs -P "${RUNS:-2}" -L 1 ./check.sh --one | tee "$WORK/results"
[[ "$(grep -c '^ok' "$WORK/results")" -gt 0 ]] && ! grep -q '^FAIL' "$WORK/results"
