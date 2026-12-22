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
# A run leaves uv's cache as it found it once the packages it needs are in it (#2110: runs had
# left about 110 MB each, and the cache's archive-v0 folder had grown to 144 GiB). Each run used
# to leave behind a copy of its new wheel, unpacked, and an environment uv made at a new path in
# its cache for each Python, along with a note on that environment's interpreter. Now the wheel
# goes in with `--no-cache`, so uv unpacks it in a throwaway folder, and NumPy and pytest come
# from uv's cache as before. The tests run in a venv that Python's own `venv` makes at a fixed
# path under target/python-envs/, which uv fills with `--target` against the base Python. So uv's
# cache gets no note on a new interpreter and no copy of a new wheel, whatever the checkout's
# path.
#
# Usage:
#   scripts/python-tests.sh              # 3.10 and 3.13
#   scripts/python-tests.sh 3.12         # just these Pythons
#   scripts/python-tests.sh --refs       # only the tests that read files under refs/, failing where
#                                        # they aren't: CI skips one everywhere, one off Linux

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 1

MATURIN="1.15.0"
PYTEST="9.1.1"
TESTS=(crates/hpr-py/tests)
if [ "${1:-}" = --refs ]; then
  shift
  TESTS=(
    crates/hpr-py/tests/test_logs.py::test_refs_mapped_tables_and_layout_files_read_the_same_on_every_surface
    crates/hpr-py/tests/test_fit.py::test_a_public_flight_fits_as_hpr_fit_prints_it
  )
  export HPR_NEEDS_REFS=1
fi
PYTHONS="${*:-3.10 3.13}"
OUT="target/wheels"
ENVS="target/python-envs"

rm -rf "$OUT"
# The command line, built as the wheel is: `test_montecarlo.py` holds the package's runs to
# `hpr mc`'s, bit for bit, and a debug build's last digits can differ from a release build's.
cargo build --release --locked --package fusionspace-hpr-cli
uvx --from "maturin==$MATURIN" maturin build --release --locked \
  --manifest-path crates/hpr-py/Cargo.toml --out "$OUT"
shopt -s nullglob
wheels=("$OUT"/*.whl)
if [ "${#wheels[@]}" -ne 1 ]; then
  echo "expected one wheel in $OUT, found ${#wheels[@]}" >&2
  exit 1
fi
for python in $PYTHONS; do
  echo "pytest on Python $python"
  # A Python already here, else one uv downloads, as `uv run --python` found them.
  if ! base="$(uv python find "$python" 2>/dev/null)"; then
    uv python install --quiet "$python"
    base="$(uv python find "$python")"
  fi
  env="$ENVS/test-$python"
  rm -rf "$env"
  "$base" -m venv --without-pip "$env"
  # A venv keeps its programs in bin/ on macOS and Linux and in Scripts/ on Windows.
  env_python="$env/bin/python"
  if [ -d "$env/Scripts" ]; then env_python="$env/Scripts/python"; fi
  # Written with no newline: Python on Windows ends a printed line with \r\n, and $(...) may
  # drop only the \n.
  site="$("$env_python" -c \
    'import sys, sysconfig; sys.stdout.write(sysconfig.get_path("purelib"))')"
  # The wheel's dependencies, as its pyproject.toml lists them, and pytest: from uv's cache.
  uv pip install --quiet --python "$base" --target "$site" \
    -r crates/hpr-py/pyproject.toml "pytest==$PYTEST"
  # The wheel itself: new each run, so it stays out of uv's cache.
  uv pip install --quiet --no-cache --no-deps --python "$base" --target "$site" "${wheels[0]}"
  "$env_python" -m pytest -q "${TESTS[@]}"
done
