//! The committed bindings are current, the C example's constants are the validation report's, and
//! the header generator writes what C reads as the Rust, or refuses.

use super::header::header;
use super::*;

fn root() -> PathBuf {
    crate::designs::root().unwrap()
}

#[test]
fn the_committed_bindings_are_current() {
    check_all(&root()).unwrap();
}

/// The C example can't read the report without a JSON reader, so it carries its own copy of
/// RocketPy's numbers and the bounds: each is the report's.
#[test]
fn the_c_example_s_numbers_are_the_report_s() {
    let source = read(&root(), C_EXAMPLE).unwrap();
    let report: Value =
        serde_json::from_str(&read(&root(), "validation/reports/latest.json").unwrap()).unwrap();
    let rows: Vec<&Value> = report["comparisons"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["case"] == format!("flight-{CASE}"))
        .collect();
    let table = source.split_once("METRICS[] = {\n").unwrap().1;
    let table = table.split_once("\n};").unwrap().0;
    let mut metrics = 0;
    for line in table.lines() {
        let cells: Vec<&str> = line
            .trim()
            .trim_start_matches('{')
            .trim_end_matches("},")
            .split(", ")
            .collect();
        let [name, rocketpy, bound] = cells.as_slice() else {
            panic!("{line}");
        };
        let name = name.trim_matches('"');
        let row = rows.iter().find(|row| row["metric"] == name).unwrap();
        assert_eq!(row["reference"], rocketpy.parse::<f64>().unwrap(), "{name}");
        assert_eq!(
            row["tolerance"]["relative"],
            bound.parse::<f64>().unwrap(),
            "{name}"
        );
        metrics += 1;
    }
    assert_eq!(metrics, 8);
}

/// Both examples measure heights from where the request's main parachute says the reference does.
#[test]
fn the_examples_start_height_is_the_request_s() {
    let request: Value = serde_json::from_str(&read(&root(), REQUEST).unwrap()).unwrap();
    let main_m = request["parachutes"][1]["trigger"]["height_above_ground_m"]
        .as_f64()
        .unwrap();
    let start_m = ((main_m - 800.0) * 1000.0).round() / 1000.0;
    let c = read(&root(), C_EXAMPLE).unwrap();
    assert!(
        c.contains(&format!("#define START_M {start_m:.3}\n")),
        "{start_m}"
    );
    let ts = read(&root(), "crates/hpr-wasm/tests/calisto.test.ts").unwrap();
    assert!(
        ts.contains(&format!("const START_M = {start_m};\n")),
        "{start_m}"
    );
}

/// The request the guide's page shows, with a design in the place it leaves for one, is a request:
/// every key it teaches is read, and the flight flies.
#[test]
fn the_page_s_request_flies() {
    let page = read(&root(), "docs/c-and-the-browser.md").unwrap();
    let (_, block) = page.split_once("```json\n").unwrap();
    let (block, _) = block.split_once("```").unwrap();
    let mut request: Value = serde_json::from_str(block).unwrap();
    let design = read(&root(), "validation/designs/rocketpy-valetudo.json").unwrap();
    request["design"] = serde_json::from_str(&design).unwrap();
    let flown = FlightRequest::from_json(&request.to_string())
        .unwrap()
        .fly()
        .unwrap();
    let opened = flown
        .report
        .events
        .iter()
        .filter(|e| e.kind == "deployment");
    assert_eq!(opened.count(), 2);
    // The page names every key a request has.
    let schema = hpr::request::request_schema();
    for key in schema["properties"].as_object().unwrap().keys() {
        assert!(
            page.contains(&format!("`{key}`")),
            "the page doesn't name `{key}`"
        );
    }
}

/// CI installs the `wasm-bindgen` program by a version of its own, which must be the crate's.
#[test]
fn ci_installs_the_wasm_bindgen_the_module_is_built_with() {
    let locked = package::locked_version(&read(&root(), "Cargo.lock").unwrap()).unwrap();
    let ci = read(&root(), ".github/workflows/ci.yml").unwrap();
    let pinned: Vec<&str> = ci
        .lines()
        .filter_map(|line| line.trim().strip_prefix("tool: wasm-bindgen@"))
        .collect();
    assert_eq!(pinned, [locked.as_str()]);
}

#[test]
fn a_header_declares_each_kind_of_item() {
    let written = header(
        r#"
        /// It worked.
        pub const HPR_OK: i32 = 0;
        /// A thing.
        pub struct HprThing { inner: u8 }
        /// Watches.
        pub type HprWatch = Option<unsafe extern "C" fn(row: *const f64, user_data: *mut c_void) -> i32>;
        /// Makes one.
        ///
        /// # Safety
        ///
        /// `text` ends in a zero byte.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn hpr_make(text: *const c_char, out: *mut *mut HprThing) -> i32 { 0 }
        #[unsafe(no_mangle)]
        pub extern "C" fn hpr_count() -> usize { 0 }
        fn private(_: &str) {}
        "#,
    )
    .unwrap();
    for line in [
        "#define HPR_OK 0",
        "typedef struct hpr_thing hpr_thing;",
        "typedef int32_t (*hpr_watch)(const double *row, void *user_data);",
        "int32_t hpr_make(const char *text, hpr_thing **out);",
        "size_t hpr_count(void);",
        " * The caller's part:",
    ] {
        assert!(
            written.lines().any(|l| l == line),
            "no `{line}` in:\n{written}"
        );
    }
    assert!(!written.contains("private"));
}

/// A signature C would read another way than Rust, or not at all, never reaches the header.
#[test]
fn a_header_refuses_what_c_would_not_read_alike() {
    for (source, says) in [
        (
            "#[unsafe(no_mangle)] pub extern \"C\" fn f(text: &str) {}",
            "`text`",
        ),
        (
            "#[unsafe(no_mangle)] pub extern \"C\" fn f(yes: bool) {}",
            "`yes`",
        ),
        (
            "#[unsafe(no_mangle)] pub extern \"C\" fn f(a: *const *const f64) {}",
            "`a`",
        ),
        ("#[unsafe(no_mangle)] pub fn f() {}", "extern"),
        ("pub extern \"C\" fn f() {}", "no_mangle"),
        ("pub const F: f64 = 1.0;", "whole number"),
        ("pub enum E { A }", "the header can't"),
        ("pub use elsewhere::hpr_more;", "the header can't"),
        ("pub type T = Option<fn(row: *const f64)>;", "extern"),
    ] {
        let why = header(source).unwrap_err();
        assert!(why.contains(says), "{source}: {why}");
    }
}
