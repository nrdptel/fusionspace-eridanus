//! Tests that a crate's integration tests are one program, `tests/main.rs`, with every other file
//! of `tests/` a module of it (ADR-459).
//!
//! Cargo makes a program of each file in `tests/` unless the crate says `autotests = false`, and each
//! one links the crate and all it depends on again. With one program a crate, a file without its
//! `mod` line in `main.rs` would be compiled by nothing and its tests would never run, with no
//! message: that is what [`problems`] looks for.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// What keeps a file of `tests/` from running, one line each. `manifest` is the crate's `Cargo.toml`,
/// `main` its `tests/main.rs` if it has one, and `files` the names of its other files there, less
/// `.rs`, and of any `main.rs` a folder of `tests/` has, as `folder/main`.
fn problems(manifest: &str, main: Option<&str>, files: &BTreeSet<String>) -> Vec<String> {
    let manifest: toml::Table = manifest.parse().unwrap();
    let own_programs = (manifest.get("package").and_then(|p| p.get("autotests")))
        != Some(&toml::Value::Boolean(false));
    let Some(main) = main else {
        // One file is one program already.
        return match (files.len(), own_programs) {
            (0 | 1, true) => Vec::new(),
            (0, false) => vec!["`autotests = false`, with no tests/main.rs".to_owned()],
            (n, _) => vec![format!(
                "{n} files in tests/ and no tests/main.rs to name them"
            )],
        };
    };
    let mut found = Vec::new();
    if own_programs {
        found.push("no `autotests = false`, so each file is a program as well".to_owned());
    }
    // Its two keys and no other: `test = false` or a feature it needs would leave every test out.
    let only: toml::Table = "test = [{ name = 'integration', path = 'tests/main.rs' }]"
        .parse()
        .unwrap();
    if manifest.get("test") != only.get("test") {
        found.push(
            "its one [[test]] isn't `integration`, tests/main.rs, on no condition".to_owned(),
        );
    }
    // The file is modules, comments and two attributes: a module's path, which names a file that
    // isn't beside this one, and a feature, which leaves nothing out, since CI builds the tests with
    // every feature on. Anything else might turn a module off, a platform's condition say.
    let mut named = BTreeSet::new();
    let mut elsewhere = false;
    for line in main.lines() {
        if let Some(name) = line.strip_prefix("mod ").and_then(|l| l.strip_suffix(';')) {
            if !elsewhere {
                named.insert(name.to_owned());
            }
            elsewhere = false;
        } else if line.starts_with("#[path = \"") {
            elsewhere = true;
        } else if !(line.is_empty()
            || line.starts_with("//")
            || line.starts_with("#[cfg(feature = \"") && line.ends_with("\")]"))
        {
            found.push(format!(
                "tests/main.rs has `{line}`, which may leave tests out"
            ));
        }
    }
    for file in files.difference(&named) {
        found.push(format!(
            "tests/{file}.rs isn't named in tests/main.rs, so it never runs"
        ));
    }
    found
}

/// The line that puts a condition on a whole test file, if one does.
fn condition(text: &str) -> Option<&str> {
    text.lines().find(|l| {
        l.split_whitespace()
            .collect::<String>()
            .starts_with("#![cfg")
    })
}

/// The problems of each crate of the workspace, and how many crates have a `tests/main.rs`.
fn workspace_problems(root: &Path) -> (Vec<String>, usize) {
    let mut found = Vec::new();
    let mut programs = 0;
    for entry in fs::read_dir(root.join("crates")).unwrap() {
        let folder = entry.unwrap().path();
        let Ok(manifest) = fs::read_to_string(folder.join("Cargo.toml")) else {
            continue;
        };
        let mut files: BTreeSet<String> = fs::read_dir(folder.join("tests"))
            .into_iter()
            .flatten()
            .map(|e| e.unwrap().path())
            .filter_map(|p| {
                let name = p.file_stem()?.to_string_lossy().into_owned();
                let program = p.join("main.rs").is_file().then(|| format!("{name}/main"));
                program.or_else(|| p.extension().is_some_and(|e| e == "rs").then_some(name))
            })
            .collect();
        let main = files
            .remove("main")
            .then(|| fs::read_to_string(folder.join("tests/main.rs")).unwrap());
        programs += usize::from(main.is_some());
        let name = folder.file_name().unwrap().to_string_lossy().into_owned();
        let main = main.map(|m| m.replace("\r\n", "\n"));
        for file in &files {
            // An attribute of a whole file (`#![cfg(windows)]`) could leave its tests out unseen.
            let text = fs::read_to_string(folder.join(format!("tests/{file}.rs"))).unwrap();
            if let Some(line) = condition(&text) {
                found.push(format!("{name}: tests/{file}.rs has `{line}`"));
            }
        }
        for problem in problems(&manifest, main.as_deref(), &files) {
            found.push(format!("{name}: {problem}"));
        }
    }
    (found, programs)
}

#[test]
fn every_integration_test_file_is_in_its_crate_s_one_program() {
    let (found, programs) = workspace_problems(&crate::designs::root().unwrap());
    assert_eq!(found, Vec::<String>::new());
    assert!(programs >= 5, "{programs} crates with a tests/main.rs");
}

/// Each test that reads one of the evidence register's samples is where its row says. Only the
/// maintainer's gate has the samples, so only it runs those tests by name (`cargo xtask evidence
/// --samples`); this finds a name that would match none, on every platform.
#[test]
fn every_sample_s_test_is_where_its_row_says() {
    let root = crate::designs::root().unwrap();
    let text = fs::read_to_string(root.join(crate::evidence::REGISTER)).unwrap();
    let register = crate::evidence::Register::parse(&text).unwrap();
    // A test in a crate's library is named by its module, whatever `tests/` holds.
    let samples: Vec<_> = (register.row.iter())
        .flat_map(|row| &row.sample)
        .filter(|sample| sample.target != "lib")
        .collect();
    assert!(!samples.is_empty());
    for sample in samples {
        // A crate's folder is its package's name less the project's.
        let crate_name = sample.package.trim_start_matches("fusionspace-");
        let folder = root.join("crates").join(crate_name);
        let (file, test) = match (sample.target.as_str(), sample.test.split_once("::")) {
            ("integration", Some((file, test))) => (format!("tests/{file}.rs"), test),
            ("integration", None) => panic!("{}: no file named", sample.test),
            (target, _) => {
                assert!(!folder.join("tests/main.rs").is_file(), "{target}");
                (format!("tests/{target}.rs"), sample.test.as_str())
            }
        };
        let source = fs::read_to_string(folder.join(&file)).unwrap_or_default();
        let source = source.replace("\r\n", "\n");
        assert!(
            source.contains(&format!("#[test]\nfn {test}() {{")),
            "{}'s {file} has no test `{test}`",
            sample.package
        );
    }
}

/// Each way a test file could stop running, or become a program of its own again, is found.
#[test]
fn a_test_file_left_out_is_found() {
    let manifest = "[package]\nautotests = false\n\n[[test]]\nname = \"integration\"\npath = \
                    \"tests/main.rs\"\n\n[lints]\n";
    let main = "//! Tests.\n\n#[path = \"support/bin.rs\"]\nmod bin;\n\nmod a;\n#[cfg(feature = \
                \"http\")]\nmod b;\n";
    let files = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect();
    let held = |manifest: &str, main: Option<&str>, names: &[&str]| {
        problems(manifest, main, &files(names)).join("\n")
    };
    assert_eq!(held(manifest, Some(main), &["a", "b"]), "");
    assert_eq!(held("[package]\n", None, &["a"]), "");
    assert_eq!(held("[package]\n", None, &[]), "");
    let finds = |text: String, what: &str| assert!(text.contains(what), "{text:?}: {what}");
    finds(
        held(manifest, Some(main), &["a", "b", "c"]),
        "tests/c.rs isn't named",
    );
    // A `mod` line under `#[path]` names another file, not the one beside `main.rs`.
    finds(
        held(manifest, Some(main), &["a", "b", "bin"]),
        "tests/bin.rs isn't named",
    );
    let commented = main.replace("mod a;", "// mod a;");
    finds(
        held(manifest, Some(&commented), &["a", "b"]),
        "tests/a.rs isn't named",
    );
    let off = main.replace("mod a;", "#[cfg(windows)]\nmod a;");
    finds(
        held(manifest, Some(&off), &["a", "b"]),
        "tests/main.rs has `#[cfg(windows)]`",
    );
    // The same with a comment between the two.
    let apart = main.replace("mod a;", "#[cfg(windows)]\n// On Windows.\nmod a;");
    finds(
        held(manifest, Some(&apart), &["a", "b"]),
        "tests/main.rs has `#[cfg(windows)]`",
    );
    let whole = format!("#![cfg(windows)]\n{main}");
    finds(
        held(manifest, Some(&whole), &["a", "b"]),
        "tests/main.rs has `#![cfg(windows)]`",
    );
    // A folder's own `main.rs`, which Cargo would make a program of but for `autotests = false`.
    finds(
        held(manifest, Some(main), &["a", "b", "c/main"]),
        "tests/c/main.rs isn't named",
    );
    let both = main.replace("#[cfg(feature", "#[cfg(windows)]\n#[cfg(feature");
    finds(
        held(manifest, Some(&both), &["a", "b"]),
        "tests/main.rs has `#[cfg(windows)]`",
    );
    let auto = manifest.replace("autotests = false\n", "");
    finds(
        held(&auto, Some(main), &["a", "b"]),
        "each file is a program as well",
    );
    let conditioned = manifest.replace(
        "main.rs\"\n\n",
        "main.rs\"\nrequired-features = [\"x\"]\n\n",
    );
    finds(
        held(&conditioned, Some(main), &["a", "b"]),
        "on no condition",
    );
    // A blank line or a comment ends no table, so a key after one still counts.
    for key in [
        "test = false",
        "required-features = [\"x\"]",
        "harness = false",
    ] {
        for gap in ["\n", "\n# Why.\n", ""] {
            let more = manifest.replace("main.rs\"\n\n", &format!("main.rs\"\n{gap}{key}\n\n"));
            assert_ne!(more, manifest);
            finds(held(&more, Some(main), &["a", "b"]), "on no condition");
        }
    }
    let second = format!("{manifest}[[ test ]] # Another.\nname = \"a\"\n");
    finds(held(&second, Some(main), &["a", "b"]), "on no condition");
    assert_eq!(
        condition("//! Tests.\n\nuse a::b;\n#[cfg(windows)]\nfn c() {}\n"),
        None
    );
    for line in ["#![cfg(windows)]", "  #! [cfg_attr(unix, cfg(x))]"] {
        assert_eq!(
            condition(&format!("//! Tests.\n{line}\nuse a::b;\n")),
            Some(line)
        );
    }
    finds(held("[package]\n", None, &["a", "b"]), "no tests/main.rs");
    finds(
        held("[package]\nautotests = false\n", None, &[]),
        "with no tests/main.rs",
    );
}
