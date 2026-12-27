//! Tests that `ci.yml` builds the optimized xtask once a platform and runs every check that takes
//! it, `validate`'s and the fit's slice, on every platform from that platform's own build (ADR-459).
//!
//! The parts they are made of: `optimized build (<os>)` builds the program and hands it on;
//! `validate (<os>, checks)` and `fit slice (<os>, K/N)` run it; and `validate (<os>)` and `fit slice
//! (<os>)`, the names branch protection requires, pass only when all of them did. [`layout`] reads
//! the file by hand, since the workspace takes no YAML reader, and a test breaks it one way at a
//! time to see each caught.
//!
//! One check runs for some changes alone: the synthetic flights' whole census, for a change to a file
//! it is made from (issue #2199, ADR-468). The tests at the end work those files out from the code and
//! hold `scope`'s list to them, a file more or less, and run `scope`'s own script on changes of each kind.

use crate::ci_budget::tests::{CI_PLATFORMS, PLATFORM_IDS, committed_ci, workflow_job};

/// The condition every step of the shared jobs runs on: any change but one to research notes alone.
const RUN: &str = "      - if: env.RUN == 'true'\n";

/// The commands `validate` runs on each platform's optimized build.
const VALIDATE: [&str; 3] = [
    "motor-catalog --check",
    "synthetic --slice --other-platform",
    "two-logs --slice --other-platform",
];

/// A step that runs the optimized program with `args`, alone on its line, so nothing after it can
/// swallow a failure.
fn program_step(args: &str) -> String {
    format!("{RUN}        run: '\"$RUNNER_TEMP/xtask\" {args}'\n        shell: bash\n")
}

/// Two logs' census, whole, on one platform: the only step of `validate`'s that one platform alone runs.
pub(crate) const TWO_LOGS_WHOLE: &str = "      - if: env.RUN == 'true' && runner.os == 'Linux' && runner.arch \
                              == 'ARM64'\n        run: '\"$RUNNER_TEMP/xtask\" two-logs --check'\n        \
                              shell: bash\n";

/// Panics unless `split` is parts 1 to n of one split, written `[1/n, 2/n, …]`.
fn whole_split(job: &str, what: &str) {
    let split = job.split_once("        part: [").expect(what).1;
    let split: Vec<&str> = split.split_once("]\n").expect(what).0.split(", ").collect();
    let of = split.len();
    let whole: Vec<String> = (1..=of).map(|k| format!("{k}/{of}")).collect();
    assert_eq!(split, whole, "{what}");
}

/// Panics unless `job` has one step, `command`, which always runs: a step turned off by a condition
/// of its own passes, and the job's check with it.
fn one_sure_step(job: &str, command: &str) {
    let steps = job.split_once("    steps:\n").expect("the job's steps").1;
    let count = steps.lines().filter(|l| l.starts_with("      - ")).count();
    assert_eq!(count, 1, "{steps}");
    assert!(
        steps.contains(&format!("        run: {command}\n")),
        "{steps}"
    );
    assert!(!steps.contains("if:"), "{steps}");
    assert!(!job.contains("continue-on-error"), "{job}");
}

/// Panics unless the job `id`, named `name (<os>)` for each platform, passes only when each of
/// `needs` did, whatever became of them.
fn required_check(ci: &str, id: &str, name: &str, needs: &[String]) {
    let job = workflow_job(ci, id);
    assert!(job.contains(&format!("    name: {name} (${{{{ matrix.os }}}})\n")));
    let listed: String = needs.iter().map(|n| format!("      - {n}\n")).collect();
    assert!(
        job.contains(&format!("    needs:\n{listed}    if: always()\n")),
        "{id}"
    );
    assert!(job.contains(&format!("        os: [{}]\n", CI_PLATFORMS.join(", "))));
    one_sure_step(job, &all_passed(needs.len()));
}

/// The command that passes only when each of a job's `count` needs did.
fn all_passed(count: usize) -> String {
    let passed = vec!["success"; count].join(" ");
    format!("test \"${{{{ join(needs.*.result, ' ') }}}}\" = \"{passed}\"")
}

/// The `scope` job's one step, word for word. A wider rule here, or a comparison of fewer commits,
/// would leave every check below passing with nothing run.
const SCOPE_STEPS: &str = r#"    steps:
      - id: scope
        env:
          GH_TOKEN: ${{ github.token }}
          EVENT: ${{ github.event_name }}
          FULL: ${{ inputs.full }}
          BASE: ${{ github.event.pull_request.base.sha }}
          HEAD: ${{ github.event.pull_request.head.sha }}
          BEFORE: ${{ github.event.before }}
        run: |
          full=false
          if [[ $EVENT == schedule || ( $EVENT == workflow_dispatch && $FULL == true ) ]]; then
            full=true
          fi
          # The files of the commits this run checks: a pull request's head against its base, or
          # a push against the commit before it.
          from="" to=""
          if [[ $EVENT == pull_request ]]; then
            from=$BASE to=$HEAD
          elif [[ $EVENT == push && -n $BEFORE && ! $BEFORE =~ ^0+$ ]]; then
            from=$BEFORE to=$GITHUB_SHA
          fi
          files=""
          if [[ -n $from ]]; then
            files=$(gh api "repos/$GITHUB_REPOSITORY/compare/$from...$to" \
              --jq '.files[] | .filename, (.previous_filename // empty)') || files=""
          fi
          count=$(grep -c . <<<"$files" || true)
          notes=false
          if (( count > 0 && count < 300 )) && ! grep -qv '^docs/research/' <<<"$files"; then
            notes=true
          fi
          apps=true
          if [[ $full == false ]] && (( count > 0 && count < 300 )) \
            && ! grep -qE '^(apps/|\.github/workflows/ci\.yml$)' <<<"$files"; then
            apps=false
          fi
          # What the synthetic flights' census is made from: the crates that fly the flights and read
          # their logs, the code that scores them, the designs, the report, what sets the build, and
          # this file. A test in xtask works the list out again and fails on a file more or less.
          census='^crates/hpr-(aero|analysis|atmos|core|design|flightdata|forensics|motor|sim)/(src/|data/|build\.rs$)'
          census+='|^xtask/(build\.rs|src/(slice|synthetic)\.rs)$'
          census+='|^validation/(designs/[^/]+\.json$|reports/synthetic-flights\.)'
          census+='|^(crates/[^/]+/|xtask/(voice/)?)?Cargo\.toml$'
          census+='|^(Cargo\.lock|rust-toolchain\.toml|\.cargo/config\.toml|\.github/workflows/ci\.yml)$'
          synthetic=true
          if [[ $EVENT == schedule || $notes == true ]]; then
            synthetic=false
          elif (( count > 0 && count < 300 )) && ! grep -qE "$census" <<<"$files"; then
            synthetic=false
          fi
          echo "full=$full" >> "$GITHUB_OUTPUT"
          echo "apps=$apps" >> "$GITHUB_OUTPUT"
          echo "notes=$notes" >> "$GITHUB_OUTPUT"
          echo "synthetic=$synthetic" >> "$GITHUB_OUTPUT"
          echo "full=$full, notes=$notes, apps=$apps, synthetic=$synthetic: $count changed paths"
"#;

/// The jobs that fly the synthetic flights' whole census before a change that could move it merges
/// (issue #2199, ADR-468), word for word. The first is skipped, taking no machine, where `scope`
/// says nothing the census is made from changed; the second passes for that only when `scope` passed
/// and said so in so many words, so a part that failed, was stopped or had no program to run fails it.
const SYNTHETIC_PART: &str = r#"  synthetic-part:
    name: whole synthetic flights (${{ matrix.sets }})
    needs: [scope, optimized-ubuntu-arm]
    if: needs.scope.outputs.synthetic == 'true'
    strategy:
      fail-fast: false
      matrix:
        sets: ["tuning,a", "b,calibration"]
    runs-on: ubuntu-24.04-arm
    env: *optimized-env
    steps:
      - if: env.RUN == 'true'
        uses: actions/checkout@v7
      - *optimized-program
      - *optimized-may-run
      - if: env.RUN == 'true'
        run: '"$RUNNER_TEMP/xtask" synthetic --check --other-platform --sets ${{ matrix.sets }}'
        shell: bash
"#;
const SYNTHETIC: &str = r#"  synthetic:
    name: whole synthetic flights
    needs: [scope, synthetic-part]
    if: always()
    runs-on: ubuntu-latest
    steps:
      - name: Every set reproduced the census, or none was asked for
        run: test "${{ needs.scope.result }} ${{ needs.synthetic-part.result }}" = "success ${{ needs.scope.outputs.synthetic == 'false' && 'skipped' || 'success' }}"
"#;

/// Panics unless `ci` builds the app's window on the three systems (ADR-465): Linux's on every code
/// change, the Mac's and Windows's where `scope` says the app changed, each ending in its self-test.
fn app(ci: &str) {
    let window = workflow_job(ci, "app-window");
    let run = "needs.scope.outputs.notes != 'true'";
    let when = "(matrix.os == 'ubuntu-latest' || needs.scope.outputs.apps == 'true')";
    assert!(window.contains("        os: [ubuntu-latest, macos-latest, windows-latest]\n"));
    assert!(window.contains(&format!(
        "    runs-on: >-\n      ${{{{ {run}\n      && {when} && matrix.os || 'ubuntu-latest' }}}}\n"
    )));
    assert!(window.contains(&format!(
        "      RUN: >-\n        ${{{{ {run}\n        && {when} }}}}\n"
    )));
    for line in [
        "          test ${#downloads[@]} -gt 0\n",
        "          run=(node ui/scripts/self-test.mjs target/release/fusionspace-hpr \
         \"${downloads[@]}\")\n",
        "            dbus-run-session -- xvfb-run --auto-servernum \"${run[@]}\"\n          else\n            \
         BLANK_WINDOW=target/release/examples/blank-window \"${run[@]}\"\n",
    ] {
        assert!(window.contains(line), "{line}");
    }
    let job = |id| {
        let job = workflow_job(ci, id);
        assert!(
            job.contains(&format!("    if: {run}\n    runs-on: ubuntu-latest\n")),
            "{id}"
        );
        job
    };
    let holds = |job: &str, steps: &[&str], folder: &str| {
        for step in steps {
            assert!(
                job.contains(&format!("      - run: {step}\n{folder}")),
                "{step}"
            );
        }
    };
    let ui = "        working-directory: apps/ui\n";
    let checks = job("app-checks");
    let lints = "cargo clippy --locked --workspace --all-targets -- -D warnings";
    holds(checks, &["cargo deny --locked check", lints], "");
    holds(checks, &["npm ci --ignore-scripts && npm run licenses"], ui);
    let numbers = job("app-numbers");
    let schema = "target/debug/examples/schema > \"$RUNNER_TEMP/schema.json\"";
    holds(numbers, &["cargo test --locked --workspace", schema], "");
    let types = "npm run types -- \"$RUNNER_TEMP/schema.json\" --check";
    holds(numbers, &[types], ui);
    let page = job("app-page");
    assert!(page.contains(
        "        include:\n          - engine: chromium\n            browser: chromium-headless-shell\n          \
         - engine: webkit\n            browser: webkit\n"
    ));
    let built = "npm ci --ignore-scripts && npm run engine && npm run build && npm test";
    let suite = "npm run ui -- --project ${{ matrix.engine }}";
    holds(page, &[built, suite], ui);
}

/// Panics unless `ci`, the text of `ci.yml`, builds the optimized xtask once a platform and runs
/// each check that takes it on every platform, from that build.
fn layout(ci: &str) {
    let scope = workflow_job(ci, "scope");
    for output in ["notes", "apps", "synthetic"] {
        let line = format!("      {output}: ${{{{ steps.scope.outputs.{output} }}}}\n");
        assert!(scope.contains(&line), "{output}");
    }
    assert!(scope.ends_with(&format!("{SCOPE_STEPS}\n")), "{scope}");
    app(ci);
    let mut test_needs = Vec::new();
    let mut validate_needs = Vec::new();
    let mut slice_needs = Vec::new();
    for (at, (os, id)) in CI_PLATFORMS.iter().zip(PLATFORM_IDS).enumerate() {
        // The first platform's jobs spell the env and the steps out; the others take the same.
        let taken = |anchor: &str| {
            let mark = if at == 0 { '&' } else { '*' };
            format!("    steps: {mark}{anchor}\n")
        };
        let build = workflow_job(ci, &format!("optimized-{id}"));
        let env = if at == 0 { '&' } else { '*' };
        assert!(
            build.contains(&format!(
                "    name: optimized build ({os})\n    needs: scope\n    runs-on: {os}\n    env: \
                 {env}optimized-env\n"
            )),
            "{os}"
        );
        assert!(build.contains(&taken("optimized-steps")), "{os}");
        let from_build = format!("    needs: [scope, optimized-{id}]\n");
        let checks = workflow_job(ci, &format!("validate-{id}"));
        assert!(
            checks.contains(&format!(
                "    name: validate ({os}, checks)\n{from_build}    runs-on: {os}\n    env: \
                 *optimized-env\n{}",
                taken("validate-steps")
            )),
            "{os}"
        );
        let part = workflow_job(ci, &format!("fit-slice-part-{id}"));
        assert!(
            part.contains(&format!(
                "    name: fit slice ({os}, ${{{{ matrix.part }}}})\n{from_build}    strategy:\n      \
                 fail-fast: false\n      matrix:\n        part: ["
            )),
            "{os}"
        );
        assert!(
            part.contains(&format!(
                "    runs-on: {os}\n    env: *optimized-env\n{}",
                taken("fit-slice-steps")
            )),
            "{os}"
        );
        whole_split(part, os);
        for job in [build, checks, part] {
            for unseen in [
                "continue-on-error",
                "exclude:",
                "include:",
                "\n    if:",
                "FLAGS",
            ] {
                assert!(!job.contains(unseen), "{os}: {unseen}");
            }
        }
        test_needs.extend([format!("test-build-{id}"), format!("test-part-{id}")]);
        validate_needs.extend([format!("optimized-{id}"), format!("validate-{id}")]);
        slice_needs.extend([format!("optimized-{id}"), format!("fit-slice-part-{id}")]);
    }
    // No platform's jobs but these five's and the night's Intel Mac's.
    for family in ["optimized-", "validate-", "fit-slice-part-"] {
        assert_eq!(
            ci.matches(&format!("\n  {family}")).count(),
            CI_PLATFORMS.len() + 1,
            "{family}"
        );
    }
    // The build is the profile the reports are held in, as `Cargo.toml` has it, and its program is
    // what the jobs take.
    assert!(!ci.contains("CARGO_PROFILE_"));
    let whole_file_s = ci.split_once("\njobs:\n").expect("the jobs").0;
    assert!(!whole_file_s.contains("FLAGS"));
    let build = workflow_job(ci, "optimized-ubuntu");
    assert!(build.contains("      RUN: ${{ needs.scope.outputs.notes != 'true' }}\n"));
    assert!(build.contains(&format!(
        "{RUN}        run: cargo build --locked --package xtask --profile report-check\n"
    )));
    let artifact = "          name: xtask-${{ runner.os }}-${{ runner.arch }}\n";
    assert!(build.contains(&format!(
        "{RUN}        uses: actions/upload-artifact@v7\n        with:\n{artifact}          path: \
         target/report-check/xtask${{{{ runner.os == 'Windows' && '.exe' || '' }}}}\n          \
         if-no-files-found: error\n"
    )));
    let checks = workflow_job(ci, "validate-ubuntu");
    let part = workflow_job(ci, "fit-slice-part-ubuntu");
    assert!(checks.contains(&format!(
        "      - &optimized-program\n        if: env.RUN == 'true'\n        uses: \
         actions/download-artifact@v8\n        with:\n{artifact}          path: ${{{{ runner.temp \
         }}}}\n"
    )));
    assert!(part.contains("      - *optimized-program\n      - *optimized-may-run\n"));
    // Each check runs on one line of the file, and the jobs that take the program run nothing else.
    for args in VALIDATE {
        assert!(checks.contains(&program_step(args)), "{args}");
        assert_eq!(ci.matches(&format!(" {args}'\n")).count(), 1, "{args}");
    }
    assert!(checks.contains(TWO_LOGS_WHOLE));
    assert!(part.contains(&program_step(
        "fit --slice --other-platform --part ${{ matrix.part }}"
    )));
    assert_eq!(ci.matches(" fit --slice").count(), 1);
    for (job, steps) in [(checks, 7), (part, 4)] {
        let count = job.lines().filter(|l| l.starts_with("      - ")).count();
        assert_eq!(count, steps, "{job}");
        assert!(
            !job.contains("cargo "),
            "a job that takes the program builds"
        );
        // A step's own condition: the notes', and for the permission step the platform's.
        for line in job
            .replace(TWO_LOGS_WHOLE, "")
            .lines()
            .filter_map(|l| l.trim_start().split_once("if: "))
        {
            assert!(
                [
                    "env.RUN == 'true'",
                    "env.RUN == 'true' && runner.os != 'Windows'"
                ]
                .contains(&line.1),
                "{line:?}"
            );
        }
    }
    // The whole census of a change that could move it, which `validate (<os>)` waits for.
    for (id, text) in [("synthetic-part", SYNTHETIC_PART), ("synthetic", SYNTHETIC)] {
        assert_eq!(workflow_job(ci, id), format!("{text}\n"), "{id}");
    }
    validate_needs.push("synthetic".to_owned());
    required_check(ci, "test", "test", &test_needs);
    required_check(ci, "validate", "validate", &validate_needs);
    required_check(ci, "fit-slice", "fit slice", &slice_needs);
    let iphone = workflow_job(ci, "phone-ios");
    one_sure_step(iphone, "test \"${{ needs.reports.result }}\" = success");
    one_sure_step(workflow_job(ci, "macos-intel"), &all_passed(9));
    // What's deployed and the night's alert wait for both, and a failure stops the deployment.
    assert!(workflow_job(ci, "deploy").contains(
        "    if: >-\n      ${{ !cancelled() && !contains(needs.*.result, 'failure') && \
         !contains(needs.*.result, 'cancelled')\n      && "
    ));
    for needs in [
        "\n    needs: [fmt, clippy,",
        "\n    needs: [scope, fmt, clippy,",
    ] {
        let line = &ci[ci.find(needs).expect("the job's needs") + 1..];
        let line = line.lines().next().unwrap_or_default();
        for id in [
            " validate,",
            " fit-slice,",
            " reports,",
            " phone,",
            " phone-ios,",
            " app-checks,",
            " app-numbers,",
            " app-page,",
            " app-window,",
        ] {
            assert!(line.contains(id), "{line}: {id}");
        }
    }
}

/// Every pull request runs `validate`'s checks and the fit's slice on every platform, each from one
/// build of its platform's own, which keeps the everyday build's assertions and overflow checks in
/// every crate.
#[test]
fn the_optimized_checks_run_on_every_platform_from_one_build() {
    layout(&committed_ci());
    let root = crate::designs::root().unwrap();
    let cargo = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let cargo = cargo.replace("\r\n", "\n");
    assert!(!cargo.contains("[profile.report-check."));
    assert!(!cargo.contains("[profile.release"));
    assert!(cargo.contains(
        "\n[profile.report-check]\ninherits = \"release\"\ndebug-assertions = true\noverflow-checks = \
         true\n"
    ));
}

/// Each way of dropping or weakening a check that takes the shared build fails [`layout`].
#[test]
fn a_shared_build_s_check_dropped_or_weakened_is_caught() {
    let ci = committed_ci();
    // `old` for `new`, at its first place in the job `id`.
    let in_job = |id: &str, old: &str, new: &str| {
        let job = ci.find(&format!("\n  {id}:\n")).unwrap();
        let at = job + ci[job..].find(old).unwrap();
        format!("{}{new}{}", &ci[..at], &ci[at + old.len()..])
    };
    let on_mac = "    runs-on: macos-latest\n";
    let probes = [
        (
            "a part of the slice left out",
            in_job("fit-slice-part-macos", ", 4/4]\n", "]\n"),
        ),
        (
            "a part of another split",
            in_job("fit-slice-part-windows", "6/6]\n", "6/7]\n"),
        ),
        (
            "a platform's checks on another platform",
            in_job("validate-macos", on_mac, "    runs-on: ubuntu-latest\n"),
        ),
        (
            "a platform's parts on another platform's build",
            in_job(
                "fit-slice-part-macos",
                "optimized-macos]",
                "optimized-ubuntu]",
            ),
        ),
        (
            "a check of `validate` dropped",
            ci.replace(&program_step("two-logs --slice --other-platform"), ""),
        ),
        (
            "a check that can't fail",
            ci.replace("motor-catalog --check'", "motor-catalog --check || true'"),
        ),
        (
            "the app's Mac window left out of the full run",
            in_job("scope", "          apps=true\n", "          apps=false\n"),
        ),
        (
            "the app's window on two systems",
            in_job("app-window", ", windows-latest]\n", "]\n"),
        ),
        (
            "the app's page in one browser engine",
            in_job(
                "app-page",
                "          - engine: webkit\n            browser: webkit\n",
                "",
            ),
        ),
        (
            "the app's numbers not held to `hpr sim`'s",
            in_job("app-numbers", "cargo test --locked", "cargo check --locked"),
        ),
        (
            "the build in the everyday profile",
            in_job("optimized-ubuntu", " --profile report-check\n", "\n"),
        ),
        (
            "a program that needn't be there",
            in_job(
                "optimized-ubuntu",
                "          if-no-files-found: error\n",
                "          if-no-files-found: warn\n",
            ),
        ),
        (
            "a platform's checks allowed to fail",
            in_job(
                "validate-windows",
                "    steps: *validate-steps\n",
                "    steps: *validate-steps\n    continue-on-error: true\n",
            ),
        ),
        (
            "a platform's checks on a condition",
            in_job(
                "validate-windows-arm",
                "    steps: *validate-steps\n",
                "    steps: *validate-steps\n    if: github.event_name == 'push'\n",
            ),
        ),
        (
            "a step on one platform",
            ci.replace(
                "      - if: env.RUN == 'true'\n        run: '\"$RUNNER_TEMP/xtask\" motor-catalog",
                "      - if: env.RUN == 'true' && runner.os == 'Linux'\n        run: \
                 '\"$RUNNER_TEMP/xtask\" motor-catalog",
            ),
        ),
        (
            "two logs' whole census on no platform",
            in_job(
                "validate-ubuntu",
                "runner.arch == 'ARM64'",
                "runner.arch == 'arm64-v8'",
            ),
        ),
        (
            "two logs' whole census that can't fail",
            in_job(
                "validate-ubuntu",
                "two-logs --check'",
                "two-logs --check || true'",
            ),
        ),
        (
            "`validate (<os>)` not waiting for macOS's checks",
            in_job("validate", "      - validate-macos\n", ""),
        ),
        (
            "`fit slice (<os>)` asking for nine passes",
            in_job("fit-slice", "= \"success success ", "= \"success "),
        ),
        (
            "`fit slice (<os>)` skipped when a part fails",
            in_job("fit-slice", "    if: always()\n", ""),
        ),
        (
            "`validate (<os>)` passing with its step turned off",
            in_job(
                "validate",
                " checks passed\n",
                " checks passed\n        if: github.event_name == 'push'\n",
            ),
        ),
        (
            "`phone (ios)` passing with its step turned off",
            in_job(
                "phone-ios",
                "        run: test",
                "        if: false\n        run: test",
            ),
        ),
        (
            "every step skipped for a change to any page",
            in_job("scope", "'^docs/research/'", "'^docs/'"),
        ),
        (
            "every step skipped when a pull request's last commit is to notes alone",
            in_job(
                "scope",
                "BASE: ${{ github.event.pull_request.base.sha }}",
                "BASE: ${{ github.event.before }}",
            ),
        ),
        (
            "the optimized build without its assertions, by a compiler flag",
            in_job(
                "optimized-ubuntu",
                "    env: &optimized-env\n",
                "    env: &optimized-env\n      RUSTFLAGS: -C debug-assertions=off\n",
            ),
        ),
        (
            "`validate (<os>)` not waiting for the whole census",
            in_job("validate", "      - synthetic\n", ""),
        ),
        (
            "a set of the whole census left out",
            in_job("synthetic-part", "\"b,calibration\"]", "\"b\"]"),
        ),
        (
            "the slice in place of the whole census",
            in_job("synthetic-part", "synthetic --check ", "synthetic --slice "),
        ),
        (
            "the whole census passing though a part of it failed",
            in_job(
                "synthetic",
                " && 'skipped' || 'success' }}",
                " && 'skipped' || 'failure' }}",
            ),
        ),
        (
            "the whole census passing for a `scope` that said nothing",
            in_job("synthetic", "synthetic == 'false'", "synthetic != 'true'"),
        ),
        (
            "the whole census never asked for",
            in_job(
                "scope",
                "      synthetic: ${{ steps.scope.outputs.synthetic }}\n",
                "",
            ),
        ),
        (
            "the whole census not flown for a change to the simulator",
            in_job("scope", "|motor|sim)/", "|motor)/"),
        ),
        (
            "the site deployed after a failure",
            in_job("deploy", "!contains(needs.*.result, 'failure') && ", ""),
        ),
        (
            "the optimized build without its checks",
            ci.replace(
                "  CARGO_INCREMENTAL: 0\n",
                "  CARGO_INCREMENTAL: 0\n  CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS: false\n",
            ),
        ),
        (
            "the deployment not waiting for the slice",
            ci.replace(
                " reports, fit-slice, fit-intervals, doc,",
                " reports, fit-intervals, doc,",
            ),
        ),
    ];
    for (what, broken) in probes {
        assert_ne!(broken, ci, "{what}: the edit changed nothing");
        let caught = std::panic::catch_unwind(|| layout(&broken)).is_err();
        assert!(caught, "{what} passed");
    }
}

/// What the census's own code takes from the rest of xtask that isn't its to be held by: the
/// repository's root, and the commas in a page's number, which every pull request's tests hold by
/// rendering the committed page
/// (`synthetic::tests::the_committed_report_reads_back_to_its_own_bytes_and_page`).
#[cfg(unix)]
const HELPERS: [&str; 2] = ["designs::root", "collection_errors::grouped"];

/// The files that set how the census is built, but for the `Cargo.toml`s, and the one that says when
/// it flies.
#[cfg(unix)]
const BUILD: [&str; 5] = [
    ".cargo/config.toml",
    ".github/workflows/ci.yml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "xtask/build.rs",
];

/// The code of a Rust file: its lines but for comments, up to its tests.
#[cfg(unix)]
fn code(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let code = text.split("\nmod tests {").next();
    code.unwrap_or_default()
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The names that follow `prefix` in `code`: small letters, digits, `_` and the characters of `more`.
#[cfg(unix)]
fn named(code: &str, prefix: &str, more: &str) -> std::collections::BTreeSet<String> {
    code.split(prefix)
        .skip(1)
        .map(|after| {
            let end = after.find(|c: char| {
                !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || more.contains(c))
            });
            after[..end.unwrap_or(after.len())].to_owned()
        })
        .collect()
}

/// The files of `tracked` that the synthetic flights' census is made from, worked out from the code
/// and not from `ci.yml`: xtask's modules that make it, from `synthetic` on; every workspace crate
/// they name or that one of those is built from, with the data it embeds; the designs it flies; its
/// committed report; and what sets the build, every `Cargo.toml` with it, since a crate there can turn
/// on another's features. The app's aren't among them: `apps/` is a workspace of its own (ADR-456).
#[cfg(unix)]
fn made_from(tracked: &[String]) -> std::collections::BTreeSet<String> {
    let root = crate::designs::root().unwrap();
    let mut modules = vec!["synthetic".to_owned()];
    let mut crates = std::collections::BTreeSet::new();
    let mut at = 0;
    while let Some(module) = modules.get(at).cloned() {
        at += 1;
        let text = std::fs::read_to_string(root.join(format!("xtask/src/{module}.rs"))).unwrap();
        let code = code(&text);
        // The two ways to name a file of the census that aren't read here.
        for unread in ["hpr::", "super::"] {
            assert!(!code.contains(unread), "xtask/src/{module}.rs: `{unread}`");
        }
        crates.extend(named(&code, "hpr_", "").iter().map(|n| n.replace('_', "-")));
        for path in named(&code, "crate::", ":") {
            let first = path.split("::").next().unwrap_or_default().to_owned();
            if !HELPERS.contains(&path.as_str()) && !modules.contains(&first) {
                modules.push(first);
            }
        }
    }
    // Every workspace crate those are built from. A package is its folder's name after a prefix.
    let workspace = crate::workspace::load(&root).unwrap();
    let mut reached: Vec<String> = crates
        .iter()
        .map(|name| format!("fusionspace-hpr-{name}"))
        .collect();
    let mut at = 0;
    while let Some(name) = reached.get(at).cloned() {
        at += 1;
        let package = workspace.packages.iter().find(|p| p.name == name);
        for dependency in &package.expect(&name).dependencies {
            let ours = workspace.packages.iter().any(|p| p.name == *dependency);
            if ours && !reached.contains(dependency) {
                reached.push(dependency.clone());
            }
        }
    }
    let designs: Vec<String> = hpr_forensics::synthetic::designs::DESIGNS
        .iter()
        .map(|design| format!("validation/designs/{}.json", design.name))
        .collect();
    let needed = |file: &str| {
        let of_a_crate = reached.iter().any(|name| {
            let folder = name.trim_start_matches("fusionspace-");
            let inside = file.strip_prefix(&format!("crates/{folder}/"));
            inside
                .is_some_and(|f| f == "build.rs" || f.starts_with("src/") || f.starts_with("data/"))
        });
        let of_xtask = modules.iter().any(|module| {
            let inside = file.strip_prefix(&format!("xtask/src/{module}"));
            inside.is_some_and(|f| f == ".rs" || f.starts_with('/'))
        });
        of_a_crate
            || of_xtask
            || designs.iter().any(|d| d == file)
            || file.starts_with("validation/reports/synthetic-flights.")
            || (file.rsplit('/').next() == Some("Cargo.toml") && !file.starts_with("apps/"))
            || BUILD.contains(&file)
    };
    tracked.iter().filter(|f| needed(f)).cloned().collect()
}

/// `scope`'s list of the files a whole census flies for: the shell lines that set it.
#[cfg(unix)]
fn census_lines(ci: &str) -> String {
    let scope = workflow_job(ci, "scope");
    let lines: Vec<&str> = scope
        .lines()
        .map(str::trim_start)
        .filter(|l| l.starts_with("census=") || l.starts_with("census+="))
        .collect();
    lines.join("\n")
}

/// The files of `tracked` that the list set by `lines` takes, by the `grep` that `scope` runs.
#[cfg(unix)]
fn chosen(lines: &str, tracked: &[String]) -> std::collections::BTreeSet<String> {
    use std::io::Write as _;
    let mut grep = std::process::Command::new("bash")
        .args(["-c", &format!("{lines}\ngrep -E \"$census\"")])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = grep.stdin.take().unwrap();
    let list = tracked.join("\n") + "\n";
    let feed = std::thread::spawn(move || stdin.write_all(list.as_bytes()).unwrap());
    let out = grep.wait_with_output().unwrap();
    feed.join().unwrap();
    assert!(out.status.success(), "grep: {}", out.status);
    let out = String::from_utf8(out.stdout).unwrap();
    out.lines().map(str::to_owned).collect()
}

/// The whole census flies for a change to every file it is made from, and for no other but a design
/// it doesn't fly: over every file git tracks, `scope`'s list and the files worked out from the code
/// are the same. A crate left out of the list, or one too many, is caught.
#[cfg(unix)]
#[test]
fn the_whole_census_flies_for_every_file_it_is_made_from_and_no_other() {
    let root = crate::designs::root().unwrap();
    let out = std::process::Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(out.status.success(), "git ls-files failed");
    let tracked: Vec<String> = String::from_utf8(out.stdout)
        .unwrap()
        .split('\0')
        .filter(|f| !f.is_empty())
        .map(str::to_owned)
        .collect();
    let needed = made_from(&tracked);
    // The files the list misses, and those it takes for nothing.
    let apart = |lines: &str| {
        let chosen = chosen(lines, &tracked);
        let missed: Vec<String> = needed.difference(&chosen).cloned().collect();
        let extra: Vec<String> = chosen
            .difference(&needed)
            .filter(|f| !(f.starts_with("validation/designs/") && f.ends_with(".json")))
            .cloned()
            .collect();
        (missed, extra)
    };
    let lines = census_lines(&committed_ci());
    assert_eq!(apart(&lines), (Vec::new(), Vec::new()));
    // The log reader and the simulator are there, and a page, the program and a test aren't.
    for file in [
        "crates/hpr-flightdata/src/readings.rs",
        "crates/hpr-flightdata/src/readings/canopies.rs",
        "crates/hpr-forensics/src/synthetic/logger.rs",
        "crates/hpr-sim/src/flight.rs",
        "xtask/src/synthetic.rs",
        "validation/reports/synthetic-flights.json",
    ] {
        assert!(needed.contains(file), "{file}");
    }
    for file in [
        "docs/VALIDATION.md",
        "crates/hpr-cli/src/analyze.rs",
        "crates/hpr-flightdata/tests/main.rs",
        "xtask/src/fit.rs",
        "apps/Cargo.toml",
        "apps/engine/Cargo.toml",
        "validation/reports/latest.json",
    ] {
        assert!(tracked.iter().any(|f| f == file), "{file}");
        assert!(!needed.contains(file), "{file}");
    }
    // What the crates embed is their own data, which the list takes, or a design.
    for file in needed
        .iter()
        .filter(|f| f.starts_with("crates/") && f.ends_with(".rs"))
    {
        let code = code(&std::fs::read_to_string(root.join(file)).unwrap());
        for embeds in ["include_str!", "include_bytes!"] {
            for after in code.split(embeds).skip(1) {
                let path = after.split('"').nth(1).unwrap_or_default();
                let listed = path.contains("/data/") || path.contains("validation/designs/");
                assert!(listed, "{file} embeds {path}");
            }
        }
    }
    // Each name in the list is needed, and a file more is seen.
    let folders = [
        "aero",
        "analysis",
        "atmos",
        "core",
        "design",
        "flightdata",
        "forensics",
        "motor",
        "sim",
    ];
    for folder in folders {
        let without = lines.replacen(folder, "none", 1);
        assert_ne!(without, lines, "{folder}");
        let (missed, extra) = apart(&without);
        let file = format!("crates/hpr-{folder}/src/lib.rs");
        assert!(missed.contains(&file), "{folder}: {missed:?}");
        assert_eq!(extra, Vec::<String>::new());
    }
    for (name, file) in [
        ("slice", "xtask/src/slice.rs"),
        ("build\\.rs|src", "xtask/build.rs"),
        ("data/", "crates/hpr-motor/data/openrocket-curves.json"),
        ("Cargo\\.toml", "crates/hpr-io/Cargo.toml"),
        ("rust-toolchain", "rust-toolchain.toml"),
        (
            "reports/synthetic-flights",
            "validation/reports/synthetic-flights.md",
        ),
        ("designs/", "validation/designs/rocketpy-valetudo.json"),
    ] {
        let without = lines.replacen(name, "none", 1);
        assert_ne!(without, lines, "{name}");
        assert!(apart(&without).0.iter().any(|f| f == file), "{name}");
    }
    let wider = lines.replacen("(aero|", "(aero|cli|", 1);
    let (missed, extra) = apart(&wider);
    assert_eq!(missed, Vec::<String>::new());
    assert!(extra.iter().any(|f| f == "crates/hpr-cli/src/analyze.rs"));
}

/// `scope`'s script, run as a Linux runner runs it, on changes of each kind: what it says of `full`,
/// `apps`, `notes` and `synthetic`. A stand-in for `gh` prints the changed files, or fails.
#[cfg(unix)]
#[test]
fn scope_asks_for_the_whole_census_when_it_could_move() {
    use std::os::unix::fs::PermissionsExt as _;
    let ci = committed_ci();
    let script = workflow_job(&ci, "scope")
        .split_once("        run: |\n")
        .unwrap()
        .1;
    let script: String = script
        .lines()
        .map(|l| format!("{}\n", l.strip_prefix("          ").unwrap_or(l)))
        .collect();
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    std::fs::write(dir.join("step.sh"), script).unwrap();
    let gh = dir.join("gh");
    std::fs::write(&gh, "#!/bin/sh\ntest -f \"$LIST\" && cat \"$LIST\"\n").unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    // The four outputs, for an event and the files GitHub lists; no list is one it can't give.
    let says = |event: &str, full: bool, before: &str, files: Option<&[&str]>| {
        let (list, output) = (dir.join("list"), dir.join("output"));
        let _ = std::fs::remove_file(&list);
        let _ = std::fs::remove_file(&output);
        if let Some(files) = files {
            let text: String = files.iter().map(|f| format!("{f}\n")).collect();
            std::fs::write(&list, text).unwrap();
        }
        let out = std::process::Command::new("bash")
            .args(["-e".as_ref(), dir.join("step.sh").as_os_str()])
            .env("PATH", &path)
            .env("LIST", &list)
            .env("GITHUB_OUTPUT", &output)
            .env("GITHUB_REPOSITORY", "owner/repository")
            .env("GITHUB_SHA", "c0")
            .env("EVENT", event)
            .env("FULL", full.to_string())
            .env("BASE", "a0")
            .env("HEAD", "b0")
            .env("BEFORE", before)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        std::fs::read_to_string(&output).unwrap()
    };
    let expect = |full, apps, notes, synthetic| {
        format!("full={full}\napps={apps}\nnotes={notes}\nsynthetic={synthetic}\n")
    };
    let reader = "crates/hpr-flightdata/src/readings/gaps.rs";
    let page = "docs/perf.md";
    let note = "docs/research/gps.md";
    let pull = |files: Option<&[&str]>| says("pull_request", false, "", files);
    assert_eq!(pull(Some(&[reader])), expect(false, false, false, true));
    assert_eq!(
        pull(Some(&[page, reader, note])),
        expect(false, false, false, true)
    );
    assert_eq!(pull(Some(&[page])), expect(false, false, false, false));
    assert_eq!(pull(Some(&[note])), expect(false, false, true, false));
    // Under research notes alone the census's jobs would run no step, so none is asked for.
    assert_eq!(
        pull(Some(&["docs/research/probe/Cargo.toml"])),
        expect(false, false, true, false)
    );
    assert_eq!(
        pull(Some(&["crates/hpr-cli/src/analyze.rs"])),
        expect(false, false, false, false)
    );
    // The app is a workspace of its own: its files and manifests ask for its windows, not the census.
    // This workflow's file asks for both.
    assert_eq!(
        pull(Some(&["apps/Cargo.toml", "apps/engine/src/lib.rs"])),
        expect(false, true, false, false)
    );
    assert_eq!(
        pull(Some(&[".github/workflows/ci.yml"])),
        expect(false, true, false, true)
    );
    // A file moved away: `scope` asks GitHub for its old name after its new one, and takes either.
    assert_eq!(
        pull(Some(&["crates/hpr-cli/src/gaps.rs", reader])),
        expect(false, false, false, true)
    );
    // No list, an empty one and one as long as GitHub gives: the census flies, whatever is in it.
    assert_eq!(pull(None), expect(false, true, false, true));
    assert_eq!(pull(Some(&[])), expect(false, true, false, true));
    assert_eq!(pull(Some(&[page; 299])), expect(false, false, false, false));
    assert_eq!(pull(Some(&[page; 300])), expect(false, true, false, true));
    // A push to main is read as a pull request is; a branch's first push has no commit before it.
    let push = |before: &str, files: &[&str]| says("push", false, before, Some(files));
    assert_eq!(push("a0", &[reader]), expect(false, false, false, true));
    assert_eq!(push("a0", &[page]), expect(false, false, false, false));
    assert_eq!(
        push("0000000000", &[page]),
        expect(false, true, false, true)
    );
    // The night's run flies it in `census`. One started by hand flies it here, a full one too: that
    // one's `census` jobs also do, but `validate` doesn't wait for them.
    assert_eq!(
        says("schedule", false, "", None),
        expect(true, true, false, false)
    );
    assert_eq!(
        says("workflow_dispatch", true, "", None),
        expect(true, true, false, true)
    );
    assert_eq!(
        says("workflow_dispatch", false, "", None),
        expect(false, true, false, true)
    );
}
