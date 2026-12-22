#!/usr/bin/env bash
# Wait, in the foreground, for a pull request's CI checks to finish, then print the final table
# once. The first check that fails or is cancelled, on two looks, ends the wait: only a commit whose
# checks all pass is merged, so the fix needn't wait for the checks still running (ADR-455).
# Watching with `gh pr checks --watch` directly reprints the whole table every interval, and right
# after a push, before the new commit's checks have registered, it returns at once or reports the
# previous commit's.
#
# Usage:   scripts/ci-wait.sh <pr-number>
# Exit:    0  every check passed or was skipped
#          1  a check failed or was cancelled, the rest perhaps still running
#          2  no checks registered for the PR's head within two minutes (dispatch CI, then rerun)
#          3  still running after CI_WAIT_MAX seconds (default 1680); run it again to keep waiting
# Timing:  CI_WAIT_MAX bounds the wait; CI_WAIT_POLL is the seconds between looks (default 30).
#          CI_WAIT_ALL=1 waits for every check even after one has failed, to see all that fail.

set -uo pipefail
pr="${1:?usage: scripts/ci-wait.sh <pr-number>}"
max="${CI_WAIT_MAX:-1680}"
case "$max" in ''|*[!0-9]*) max=1680 ;; esac
poll="${CI_WAIT_POLL:-30}"
case "$poll" in ''|*[!0-9]*) poll=30 ;; esac
start=$(date +%s)

# When the PR's branch is the one checked out here, its checks count only once GitHub shows the
# commit just pushed as the PR's head.
want=""
branch=$(git branch --show-current 2>/dev/null || true)
pr_branch=$(gh pr view "$pr" --json headRefName -q .headRefName 2>/dev/null || true)
[ -n "$branch" ] && [ "$branch" = "$pr_branch" ] && want=$(git rev-parse HEAD 2>/dev/null || true)

registered=0
for _ in $(seq 1 24); do
  head=$(gh pr view "$pr" --json headRefOid -q .headRefOid 2>/dev/null || true)
  n=$(gh pr checks "$pr" --json name --jq 'length' 2>/dev/null || echo 0)
  if { [ -z "$want" ] || [ "$head" = "$want" ]; } && [ "${n:-0}" -gt 0 ] 2>/dev/null; then
    registered=1
    break
  fi
  sleep 5
done
if [ "$registered" -eq 0 ]; then
  echo "no checks registered for PR $pr's head${want:+ ($want)} after 2 minutes"
  exit 2
fi

# One look at every check's bucket (pass, fail, cancel, pending, skipping), a line each, so the counts
# below are of one moment. GitHub not answering gives none: neither a failure nor the end. A bucket
# with another name counts as still running. An outcome holds once two looks in a row show it: just
# after a push, or between a job and the one that waits for it, a single look can show the last
# commit's cancelled checks or miss a check that hasn't started.
count() { grep -cE "^($1)\$" <<<"$buckets"; }
last=""
while :; do
  buckets=$(gh pr checks "$pr" --json bucket --jq '.[].bucket' 2>/dev/null) || buckets=""
  bad=$(count 'fail|cancel')
  running=$(( $(count '.+') - bad - $(count 'pass|skipping') ))
  now=""
  if [ "$bad" -gt 0 ]; then
    if [ "$running" -eq 0 ] || [ "${CI_WAIT_ALL:-0}" != 1 ]; then now=fail; fi
  elif [ -n "$buckets" ] && [ "$running" -eq 0 ]; then
    now=pass
  fi
  [ -n "$now" ] && [ "$now" = "$last" ] && break
  last=$now
  if [ -z "$now" ] && [ $(( $(date +%s) - start )) -ge "$max" ]; then
    what="$running check(s) pending"; [ -n "$buckets" ] || what="GitHub did not answer the last look"
    gh pr checks "$pr"
    echo "CI STILL RUNNING on PR $pr after ${max}s: $what; run this again to keep waiting"
    exit 3
  fi
  sleep "$poll"
done

if [ "$running" -gt 0 ]; then
  gh pr checks "$pr" --json name,bucket,link \
    --jq '.[] | select(.bucket == "fail" or .bucket == "cancel") | "\(.bucket)\t\(.name)\t\(.link)"'
  echo "CI NOT GREEN on PR $pr: $bad check(s) failed or were cancelled, $running still running (CI_WAIT_ALL=1 waits for them all)"
  exit 1
fi
gh pr checks "$pr"
if [ "$now" = pass ]; then
  echo "CI PASSED on PR $pr"
  exit 0
fi
echo "CI NOT GREEN on PR $pr: $bad check(s) failed or were cancelled"
exit 1
