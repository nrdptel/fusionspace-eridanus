//! Tests that `ci.yml` builds the optimized xtask once a platform and runs every check that takes
//! it, `validate`'s and the fit's slice, on every platform from that platform's own build (ADR-459).
//!
//! The parts they are made of: `optimized build (<os>)` builds the program and hands it on;
//! `validate (<os>, checks)` and `fit slice (<os>, K/N)` run it; and `validate (<os>)` and `fit slice
//! (<os>)`, the names branch protection requires, pass only when all of them did. [`layout`] reads
//! the file by hand, since the workspace takes no YAML reader, and a test breaks it one way at a
//! time to see each caught.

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
          echo "full=$full" >> "$GITHUB_OUTPUT"
          echo "apps=$apps" >> "$GITHUB_OUTPUT"
          echo "notes=$notes" >> "$GITHUB_OUTPUT"
          echo "full=$full, notes=$notes, apps=$apps: $count changed paths"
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
    holds(&checks, &["cargo deny --locked check", lints], "");
    holds(
        &checks,
        &["npm ci --ignore-scripts && npm run licenses"],
        ui,
    );
    let numbers = job("app-numbers");
    let schema = "target/debug/examples/schema > \"$RUNNER_TEMP/schema.json\"";
    holds(&numbers, &["cargo test --locked --workspace", schema], "");
    let types = "npm run types -- \"$RUNNER_TEMP/schema.json\" --check";
    holds(&numbers, &[types], ui);
    let page = job("app-page");
    assert!(page.contains(
        "        include:\n          - engine: chromium\n            browser: chromium-headless-shell\n          \
         - engine: webkit\n            browser: webkit\n"
    ));
    let built = "npm ci --ignore-scripts && npm run engine && npm run build && npm test";
    let suite = "npm run ui -- --project ${{ matrix.engine }}";
    holds(&page, &[built, suite], ui);
}

/// Panics unless `ci`, the text of `ci.yml`, builds the optimized xtask once a platform and runs
/// each check that takes it on every platform, from that build.
fn layout(ci: &str) {
    let scope = workflow_job(ci, "scope");
    assert!(scope.contains("      notes: ${{ steps.scope.outputs.notes }}\n"));
    assert!(scope.contains("      apps: ${{ steps.scope.outputs.apps }}\n"));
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
