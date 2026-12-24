//! The npm package, `@fusionspace/hpr`: built into `target/npm/hpr`, type-checked and tested in
//! Node.js. Nothing here publishes it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{OUTPUT, REQUEST, SHORT_OUTPUT, read, same_output, succeed, target_dir};
use crate::workspace;

/// The short example the guide's page shows, from the root.
const EXAMPLE: &str = "crates/hpr-wasm/examples/fly.mjs";
/// The package's hand-written files, copied as they are, but for the version in `package.json`.
const FILES: [&str; 3] = ["package.json", "node.js", "node.d.ts"];

/// Builds the package and returns its folder.
pub fn build(root: &Path) -> Result<PathBuf, String> {
    let program = wasm_bindgen(root)?;
    let mut command = Command::new(workspace::cargo());
    command.current_dir(root).args([
        "build",
        "--release",
        "--locked",
        "--quiet",
        "--target",
        crate::wasm_check::TARGET,
        "--package",
        "hpr-wasm",
    ]);
    succeed(&mut command, "build the WebAssembly module")?;
    let module = target_dir(root)?
        .join(crate::wasm_check::TARGET)
        .join("release/hpr_wasm.wasm");
    let out = root.join("target/npm/hpr");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    succeed(
        Command::new(program)
            .args([
                "--target",
                "web",
                "--out-name",
                "hpr",
                "--remove-name-section",
            ])
            .arg("--out-dir")
            .arg(&out)
            .arg(&module),
        "write the package's JavaScript",
    )?;
    for name in FILES {
        let text = read(root, &format!("crates/hpr-wasm/package/{name}"))?;
        let text = if name == "package.json" {
            versioned(&text)?
        } else {
            text
        };
        write(&out.join(name), &text)?;
    }
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "THIRD-PARTY-NOTICES.md"] {
        fs::copy(root.join(name), out.join(name)).map_err(|e| format!("{name}: {e}"))?;
    }
    fs::copy(
        root.join("crates/hpr-wasm/README.md"),
        out.join("README.md"),
    )
    .map_err(|e| format!("README.md: {e}"))?;
    let bytes = fs::metadata(out.join("hpr_bg.wasm"))
        .map_err(|e| format!("hpr_bg.wasm: {e}"))?
        .len();
    println!(
        "bindings: built the npm package into target/npm/hpr, its module {:.1} MB",
        bytes as f64 / 1.0e6
    );
    Ok(out)
}

/// `package.json` with the workspace's version, which its committed text leaves as 0.0.0.
fn versioned(text: &str) -> Result<String, String> {
    let placeholder = "\"version\": \"0.0.0\"";
    if text.matches(placeholder).count() != 1 {
        return Err("package.json doesn't say `\"version\": \"0.0.0\"` once".to_owned());
    }
    Ok(text.replace(
        placeholder,
        &format!("\"version\": \"{}\"", env!("CARGO_PKG_VERSION")),
    ))
}

/// Builds the package, installs it beside its test as npm would, type-checks the test against the
/// package's types with `tsc --strict`, and runs it.
pub fn test(root: &Path) -> Result<(), String> {
    super::check_all(root)?;
    let package = build(root)?;
    let dir = root.join("target/npm/test");
    let _ = fs::remove_dir_all(&dir);
    let installed = dir.join("node_modules/@fusionspace/hpr");
    fs::create_dir_all(&installed).map_err(|e| format!("{}: {e}", installed.display()))?;
    for entry in fs::read_dir(&package).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        fs::copy(entry.path(), installed.join(entry.file_name())).map_err(|e| e.to_string())?;
    }
    fs::copy(
        root.join("crates/hpr-wasm/tests/calisto.test.ts"),
        dir.join("calisto.test.ts"),
    )
    .map_err(|e| format!("calisto.test.ts: {e}"))?;
    write(&dir.join("package.json"), "{ \"type\": \"module\" }\n")?;
    write(&dir.join("node.d.ts"), NODE_DECLARATIONS)?;
    crate::format_types::tsc(
        &[
            "--lib",
            "es2023,dom,esnext.disposable",
            "calisto.test.ts",
            "node.d.ts",
        ],
        &dir,
    )?;
    let printed = dir.join("printed.txt");
    let output = succeed(
        Command::new("node")
            .current_dir(&dir)
            .args(["--test", "--test-reporter=spec", "calisto.test.ts"])
            .env("HPR_REPOSITORY", root)
            .env("HPR_PRINTED", &printed),
        "test the package in Node.js",
    )?;
    // The run's own count, so a test that ran nothing shows.
    for line in output
        .lines()
        .filter(|line| line.contains("tests ") || line.contains("pass "))
    {
        println!("bindings: node --test: {}", line.trim());
    }
    let printed =
        fs::read_to_string(&printed).map_err(|e| format!("the test wrote no table: {e}"))?;
    same_output(root, OUTPUT, &printed)?;
    println!("bindings: the package's test printed what {OUTPUT} says");
    fs::copy(root.join(EXAMPLE), dir.join("fly.mjs")).map_err(|e| format!("{EXAMPLE}: {e}"))?;
    let printed = succeed(
        Command::new("node")
            .current_dir(&dir)
            .arg("fly.mjs")
            .arg(root.join(REQUEST)),
        "run the package's example",
    )?;
    same_output(root, SHORT_OUTPUT, &printed)?;
    println!("bindings: {EXAMPLE} printed what {SHORT_OUTPUT} says");
    Ok(())
}

/// What the test uses of Node.js, declared for the compiler, which has no Node.js types here.
const NODE_DECLARATIONS: &str = "\
declare module \"node:fs\" {
  export function readFileSync(path: string, encoding: \"utf8\"): string;
  export function writeFileSync(path: string, text: string): void;
}
declare module \"node:test\" {
  export function test(name: string, run: () => void): void;
}
declare module \"node:assert/strict\" {
  const assert: {
    ok(value: unknown, message?: string): asserts value;
    equal<T>(actual: unknown, expected: T, message?: string): asserts actual is T;
    deepEqual(actual: unknown, expected: unknown, message?: string): void;
    throws(run: () => unknown, check: (error: unknown) => boolean): void;
  };
  export default assert;
}
declare const process: { env: Record<string, string | undefined> };
";

/// The `wasm-bindgen` program, at the version of the `wasm-bindgen` crate the module is built
/// with: another writes JavaScript that doesn't fit it.
fn wasm_bindgen(root: &Path) -> Result<String, String> {
    let wanted = locked_version(&read(root, "Cargo.lock")?)?;
    let program = std::env::var("WASM_BINDGEN").unwrap_or_else(|_| "wasm-bindgen".to_owned());
    let help = format!(
        "install it with `cargo install wasm-bindgen-cli --version {wanted} --locked`, or name it \
         in WASM_BINDGEN"
    );
    let version = succeed(
        Command::new(&program).arg("--version"),
        "ask wasm-bindgen for its version",
    )
    .map_err(|why| format!("{why}; {help}"))?;
    let found = version.split_whitespace().nth(1).unwrap_or_default();
    if found == wanted {
        Ok(program)
    } else {
        Err(format!(
            "wasm-bindgen is version {found}, and Cargo.lock has {wanted}; {help}"
        ))
    }
}

/// The version of the `wasm-bindgen` crate in `lock`, the text of `Cargo.lock`.
pub(super) fn locked_version(lock: &str) -> Result<String, String> {
    lock.split("[[package]]")
        .find(|package| package.contains("name = \"wasm-bindgen\"\n"))
        .and_then(|package| package.lines().find_map(|l| l.strip_prefix("version = \"")))
        .map(|version| version.trim_end_matches('"').to_owned())
        .ok_or_else(|| "Cargo.lock has no wasm-bindgen".to_owned())
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}
