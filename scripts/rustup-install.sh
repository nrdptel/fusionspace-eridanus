#!/usr/bin/env bash
# Installs the toolchain, components and targets that rust-toolchain.toml pins, and tries again
# when a download fails. A runner's network sometimes drops for a moment: on 2026-12-13 an Intel
# Mac runner failed a DNS lookup of static.rust-lang.org, rustup gave up with "partially
# downloaded file was kept for resumption, please try again", and the night's checks failed
# without a line of this repository's code having run (issue #1989). rustup resumes the partial
# file on the next attempt, so waiting and running it again is the fix it asks for. Any failure
# is tried again, so a toolchain that doesn't exist, a bad pin, takes about three minutes to fail.
#
# Usage: scripts/rustup-install.sh
#   RUSTUP_INSTALL_DELAYS: seconds to wait before each retry, space-separated (default
#   "15 45 120": four attempts, with three minutes of waiting between them in all).

set -uo pipefail
read -r -a delays <<< "${RUSTUP_INSTALL_DELAYS:-15 45 120}"
# `${delays[@]+...}`: bash 3.2, macOS's, takes an empty array as unset under `set -u`.
for delay in ${delays[@]+"${delays[@]}"}; do
  case "$delay" in
    *[!0-9]*)
      echo "rustup-install: RUSTUP_INSTALL_DELAYS holds '$delay', not a whole number of seconds" >&2
      exit 2
      ;;
  esac
done
attempts=$(( ${#delays[@]} + 1 ))
for (( attempt = 1; attempt <= attempts; attempt++ )); do
  if rustup toolchain install; then
    exit 0
  fi
  if (( attempt == attempts )); then
    break
  fi
  delay="${delays[attempt - 1]}"
  echo "rustup-install: attempt $attempt of $attempts failed; trying again in ${delay} s" >&2
  sleep "$delay"
done
echo "rustup-install: all $attempts attempts failed" >&2
exit 1
