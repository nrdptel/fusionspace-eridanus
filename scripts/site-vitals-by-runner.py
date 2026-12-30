#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""The site's slowest INP against the CPU slowdown of the runner that measured it (ADR-410, ADR-482).

Each CI site part (`site (K/4)`) prints one `page vitals:` line: the CPU slowdown the check set
from the runner's BenchmarkIndex, the one its inputs were timed at (since ADR-482, one
of its own), and the part's slowest INP with its page. This reads that line from the site parts
of the CI workflow's runs between two run ids (both kept), through the `gh` command, and prints
each reading and a table by slowdown band: how many parts, the median and the most of their
slowest INP, and the median of the slowest INP over the slowdown its inputs were timed at. The
runs are every CI run in the range, on main and on pull requests, each run's last attempt unless
`--attempts` asks for all of them: rerun one commit's site parts (`gh run rerun RUN_ID --job
JOB_ID`) and it compares that commit on slow and fast runners. A rerun lists the jobs it didn't
run again as copies, under new ids; each is read once, at the first attempt that lists it. A part
with no such line is left out, and listed with how it ended and its first line starting `error:`
(else the runner's `##[error]` line): the check prints the line only when every vital is within
its bound, so a part whose INP went over is one of those, never a reading.

GitHub keeps a run's logs for 90 days, so a range older than that reads nothing. Any other failure
to read a log stops the script.

Usage: scripts/site-vitals-by-runner.py --from RUN_ID --to RUN_ID [--limit N] [--attempts]
"""

import argparse
import json
import re
import statistics
import subprocess
import sys
import time

REPO = "nrdptel/fusionspace-eridanus"
ERROR = re.compile(r"^\S+Z error: (.*)$", re.MULTILINE)
RUNNER_ERROR = re.compile(r"^\S+Z ##\[error\](.*)$", re.MULTILINE)
LINE = re.compile(
    r"CPU slowed ([\d.]+)× \(this machine's BenchmarkIndex (\d+)\)(?: and ([\d.]+)× for its inputs)?.*?INP at most (\d+) ms \(([^),]+)"
)
BANDS = [(0, 7), (7, 9), (9, 11), (11, 13), (13, float("inf"))]


def gh(*args):
    """`gh`'s output, asked again up to five times when GitHub's API answers a server error (5xx),
    as it now and then does; any other failure (an expired log's 404, say) is raised at once."""
    for attempt in range(6):
        done = subprocess.run(["gh", *args], capture_output=True, text=True, encoding="utf-8")
        if done.returncode == 0:
            return done.stdout
        if attempt < 5 and re.search(r"HTTP 5\d\d", done.stderr):
            time.sleep(20)
            continue
        break
    raise subprocess.CalledProcessError(done.returncode, ["gh", *args], done.stdout, done.stderr)


def log_flags():
    """What `gh api` needs to print a job's log, which holds colors: a newer `gh` refuses them
    without a flag that an older one doesn't know."""
    flag = "--allow-escape-sequences"
    return [flag] if flag in gh("api", "--help") else []


def job_log(job_id, flags):
    """A job's log, or nothing where GitHub no longer has it, or never did."""
    try:
        return gh("api", *flags, f"repos/{REPO}/actions/jobs/{job_id}/logs")
    except subprocess.CalledProcessError as error:
        if re.search(r"HTTP (404|410)", error.stderr):
            return ""
        print(error.stderr, file=sys.stderr)
        raise


def each_once(jobs):
    """`jobs` without the copies a rerun lists of those it didn't run again: the same part, begun
    at the same moment on the same runner."""
    kept = {}
    for job in sorted(jobs, key=lambda job: job["run_attempt"]):
        kept.setdefault((job["name"], job["started_at"], job["runner_name"]), job)
    return list(kept.values())


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--from", dest="first", type=int, required=True)
    parser.add_argument("--to", dest="last", type=int, required=True)
    parser.add_argument("--limit", type=int, default=400, help="runs to list (default 400)")
    parser.add_argument("--attempts", action="store_true",
                        help="read every attempt of each run, not its last alone")
    args = parser.parse_args()
    runs = json.loads(
        gh("run", "list", "-R", REPO, "--workflow", "ci.yml", "--limit", str(args.limit),
           "--json", "databaseId,headSha")
    )
    if runs and min(r["databaseId"] for r in runs) > args.first:
        print(f"warning: the {args.limit} newest runs don't reach back to {args.first}; "
              "raise --limit", file=sys.stderr)
    runs = [r for r in runs if args.first <= r["databaseId"] <= args.last]
    readings, missing = [], 0
    flags = log_flags()
    for run in sorted(runs, key=lambda r: r["databaseId"]):
        # Small pages: a run with many jobs can answer 502 to a page of 100.
        listed = gh("api", "--paginate", "--jq",
                    ".jobs[] | {name, id, conclusion, run_attempt, started_at, runner_name}",
                    f"repos/{REPO}/actions/runs/{run['databaseId']}/jobs?per_page=30"
                    + ("&filter=all" if args.attempts else ""))
        jobs = [json.loads(line) for line in listed.splitlines() if line.strip()]
        for job in each_once(j for j in jobs if j["name"].startswith("site (")):
            log = job_log(job["id"], flags)
            part = f"{run['databaseId']} {run['headSha'][:8]} attempt {job['run_attempt']} {job['name']}"
            found = LINE.search(log)
            if not found:
                missing += 1
                # A step's own `error:` line first, else the runner's `##[error]`; a line that
                # merely holds the word (a shell function echoing `::error::`) isn't one.
                found_error = ERROR.search(log) or RUNNER_ERROR.search(log)
                error = found_error.group(1).strip()[:160] if found_error else ""
                print(f"{part}: no reading ({job['conclusion']}){': ' + error if error else ''}")
                continue
            slowed, index, inputs, inp, page = found.groups()
            readings.append((float(slowed), int(index), int(inp), float(inputs or slowed)))
            at = f", {inputs}× for the inputs" if inputs else ""
            print(f"{part}: slowed {slowed}× (BenchmarkIndex {index}){at}, INP {inp} ms ({page})")
    print(f"\n{len(readings)} readings from {len(runs)} runs; {missing} site parts without one")
    print("| CPU slowed | parts | median of the slowest INP | most | median INP / its inputs' slowdown |")
    print("|---|---|---|---|---|")
    for low, high in BANDS:
        band = [r for r in readings if low <= r[0] < high]
        if not band:
            continue
        if low == 0:
            name = f"under {high}"
        elif high == float("inf"):
            name = f"{low} or more"
        else:
            name = f"{low} to {high}"
        print(f"| {name} | {len(band)} | {statistics.median(r[2] for r in band):g} ms | "
              f"{max(r[2] for r in band)} ms | "
              f"{statistics.median(r[2] / r[3] for r in band):.1f} ms |")
    if readings:
        print(f"BenchmarkIndex {min(r[1] for r in readings)} to {max(r[1] for r in readings)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
