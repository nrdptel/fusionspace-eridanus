#!/usr/bin/env bash
# Builds the `fusionspace-hpr` Python package's wheel with maturin, then runs its pytest suite against the
# installed wheel on each Python named (default: 3.10 and 3.13), with the release build of the
# command line that `test_montecarlo.py` compares the package's Monte Carlo runs against. The
# wheel is abi3, one per operating system for CPython 3.10 and later, so the suite runs on the
# oldest Python it serves and a new one. CI's `python` job runs this on each platform it tests,
# and `scripts/gate.sh python` runs it here.
#
# Needs uv (https://docs.astral.sh/uv/), which fetches the pinned maturin and pytest, NumPy and
# any Python not already installed. The wheel lands in target/wheels/, and nothing is published.
#
# uv's cache stays the size it was (#2110: it had grown to 144 GiB, about 110 MB a run). maturin
# and each Python's tests run in virtual environments at fixed paths under target/python-envs/,
# not in environments uv caches at a new path each run, each of which also left a note on its
# interpreter that nothing removes. They are made again each run, from packages uv has cached,
# so the tests always load the new wheel. On exit, pass or fail, `uv cache prune` drops the copy of the last run's wheel that uv
# unpacked, keeping the downloaded packages, so a run needs no network once they are cached. It
# waits at most PRUNE_LOCK_S seconds for other uv processes to let go of the cache, then warns.
#
# Usage:
#   scripts/python-tests.sh              # 3.10 and 3.13
#   scripts/python-tests.sh 3.12         # just these Pythons

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 1

MATURIN="1.15.0"
PYTEST="9.1.1"
PYTHONS="${*:-3.10 3.13}"
OUT="target/wheels"
ENVS="target/python-envs"
PRUNE_LOCK_S=60

prune_uv_cache() {
  if ! UV_LOCK_TIMEOUT="$PRUNE_LOCK_S" uv cache prune --quiet; then
    echo "warning: uv cache prune did not run (another uv process held the cache);" \
      "this run's copy of the wheel stays in $(uv cache dir)" >&2
  fi
}
trap prune_uv_cache EXIT

# An environment's programs: bin/ on macOS and Linux, Scripts/ on Windows.
env_bin() {
  if [ -d "$1/Scripts" ]; then echo "$1/Scripts"; else echo "$1/bin"; fi
}

rm -rf "$OUT"
# The command line, built as the wheel is: `test_montecarlo.py` holds the package's runs to
# `hpr mc`'s, bit for bit, and a debug build's last digits can differ from a release build's.
cargo build --release --locked --package fusionspace-hpr-cli
# As under `uvx`, maturin's environment's programs come first on PATH.
rm -rf "$ENVS/maturin"
uv venv --quiet "$ENVS/maturin"
uv pip install --quiet --python "$ENVS/maturin" "maturin==$MATURIN"
PATH="$PWD/$(env_bin "$ENVS/maturin"):$PATH" maturin build --release --locked \
  --manifest-path crates/hpr-py/Cargo.toml --out "$OUT"
shopt -s nullglob
wheels=("$OUT"/*.whl)
if [ "${#wheels[@]}" -ne 1 ]; then
  echo "expected one wheel in $OUT, found ${#wheels[@]}" >&2
  exit 1
fi
for python in $PYTHONS; do
  echo "pytest on Python $python"
  env="$ENVS/test-$python"
  rm -rf "$env"
  uv venv --quiet --python "$python" "$env"
  uv pip install --quiet --python "$env" "${wheels[0]}" "pytest==$PYTEST"
  "$(env_bin "$env")/python" -m pytest -q crates/hpr-py/tests
done
