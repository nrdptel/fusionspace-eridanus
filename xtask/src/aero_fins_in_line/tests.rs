use super::*;

fn fixture() -> Value {
    let root = crate::designs::root().unwrap();
    read(&root, FIXTURE).unwrap()
}

fn rows(of: &Value) -> &Vec<Value> {
    of["rows"].as_array().unwrap()
}

fn get(value: &Value, key: &str) -> f64 {
    value[key]
        .as_f64()
        .unwrap_or_else(|| panic!("no {key} in {value}"))
}

/// Each of Grigsby's readings with the row it belongs to.
fn readings(fixture: &Value) -> Vec<(Value, Value)> {
    rows(&fixture["grigsby"])
        .iter()
        .flat_map(|row| {
            let measured = row["measured"].as_array().unwrap();
            measured.iter().map(|at| (row.clone(), at.clone()))
        })
        .collect()
}

#[test]
fn committed_fixture_is_current() {
    let root = crate::designs::root().unwrap();
    let (committed, fresh) = (fixture(), generate(&root).unwrap());
    assert!(
        crate::designs::same(&committed, &fresh),
        "{FIXTURE} differs from `cargo xtask aero`: {}",
        crate::designs::difference(&committed, &fresh).unwrap_or_default()
    );
}

#[test]
fn a_measured_margin_is_read_off_the_table_as_by_hand() {
    // Front set W1F with rear set T1 in line, at roll 0: lift 0.324 and moment 0.058 per degree,
    // least drag 0.605. C_N = 0.324 × 57.2958 + 0.605 = 19.1688 per radian and
    // C_m = 0.058 × 57.2958 = 3.32316, nose up, so the margin is −3.32316/19.1688 = −0.17336.
    let row = json!({ "lift_slope_per_deg": [0.324, 0.324], "least_drag": [0.605, 0.605],
                      "moment_slope_per_deg": [0.058, 0.095] });
    let slopes = Slopes::read(&row, 0).unwrap();
    assert!((slopes.force - 19.1688).abs() < 1e-4, "{}", slopes.force);
    assert!((slopes.margin_cal() + 0.173_36).abs() < 1e-5);
}

#[test]
fn the_parts_margin_takes_the_share_off_the_rear_set_alone() {
    // The body lifts 2, the front set makes it 10 at −1 of moment, the rear set makes it 12 at −31
    // (the body's own moment is +1). At half its lift the rear set adds 5 and −16.
    let slopes = |force, moment| Slopes {
        lift_per_deg: 0.0,
        force,
        moment,
    };
    let (body, front, rear) = (slopes(2.0, 1.0), slopes(10.0, -1.0), slopes(12.0, -31.0));
    let margin = parts_margin_cal(body, front, rear, 0.5);
    assert!((margin - 17.0 / 15.0).abs() < 1e-12, "{margin}");
}

/// Each share the low end uses is at or under the one that model measured, at either roll.
#[test]
fn no_share_is_over_the_one_its_model_measured() {
    let fixture = fixture();
    let readings = readings(&fixture);
    assert_eq!(readings.len(), 56);
    for (row, at) in &readings {
        assert!(
            get(row, "least_share") <= get(at, "measured_share"),
            "{row}"
        );
    }
    for row in rows(&fixture["hagerty"]) {
        assert!(get(&fixture["hagerty"], "least_share") <= get(row, "measured_share"));
    }
}

/// Counting each fin set as if alone reads high on every model of both tunnels, whichever slopes
/// it starts from: the side a margin must not err on.
#[test]
fn the_summed_margin_reads_high_on_every_model() {
    let fixture = fixture();
    for (row, at) in readings(&fixture) {
        assert!(get(&at, "margin_less_measured_cal") > 0.0, "{row}");
        let parts = get(&at, "tunnel_parts_sum_cal") - get(&at, "measured_margin_cal");
        assert!(parts > 0.0, "{row}");
    }
    for row in rows(&fixture["hagerty"]) {
        assert!(get(row, "margin_less_measured_cal") > 0.9, "{row}");
    }
}

/// The misses the fixture lists are all of them: each reading whose measured margin is below a low
/// end, by as much as it says.
#[test]
fn every_measured_margin_below_a_low_end_is_listed() {
    let fixture = fixture();
    let mut expected = Vec::new();
    for (row, at) in readings(&fixture) {
        let measured = get(&at, "measured_margin_cal");
        for (basis, end) in [
            ("hpr", get(&row, "low_end_cal")),
            ("tunnel_parts", get(&at, "tunnel_parts_low_end_cal")),
        ] {
            if end > measured {
                expected.push((
                    row["id"].clone(),
                    at["roll_deg"].clone(),
                    basis,
                    end - measured,
                ));
            }
        }
    }
    let listed = fixture["grigsby"]["misses"].as_array().unwrap();
    assert_eq!(listed.len(), expected.len());
    for (miss, (id, roll, basis, below_by)) in listed.iter().zip(expected) {
        assert_eq!((&miss["id"], &miss["roll_deg"]), (&id, &roll));
        assert_eq!(miss["basis"], basis);
        assert!((get(miss, "below_by_cal") - below_by).abs() < 1e-12);
    }
    // None is, on either tunnel's models.
    assert_eq!(fixture["grigsby"]["misses"], json!([]));
    assert_eq!(fixture["hagerty"]["misses"], json!([]));
}

/// The least and greatest of `values`, as the page prints a range: rounded outward to a hundredth, so
/// it never claims less error than there is. A part in 10⁹ is let go.
fn range(values: impl Iterator<Item = f64>) -> String {
    let (least, most) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(least, most), v| {
        (least.min(v), most.max(v))
    });
    let down = |value: f64| ((100.0 * value) + 1e-7).floor() / 100.0;
    format!("{:.2} to {:.2}", down(least), -down(-most))
}

/// The page's table of how well the low end does is the fixture's, row by row.
#[test]
fn the_pages_table_is_the_fixtures() {
    let fixture = fixture();
    let page =
        std::fs::read_to_string(crate::designs::root().unwrap().join("docs/physics/aero.md"))
            .unwrap();
    let line = |label: &str, of: &[Value]| {
        let column = |key: &str, sign: f64| range(of.iter().map(|at| sign * get(at, key)));
        format!(
            "| {label} | {} | {} | {} | {} |",
            of.len(),
            column("measured_share", 1.0),
            column("low_end_less_measured_cal", -1.0),
            column("margin_less_measured_cal", 1.0),
        )
    };
    let grigsby = |pointed: bool, turned: bool| -> Vec<Value> {
        readings(&fixture)
            .into_iter()
            .filter(|(row, _)| {
                let id = row["id"].as_str().unwrap();
                // Front sets W4 and W5 are the pointed ones (Table I).
                (id.starts_with("W4") || id.starts_with("W5")) == pointed
                    && id.ends_with("-45") == turned
            })
            .map(|(_, at)| at)
            .collect()
    };
    let hagerty = rows(&fixture["hagerty"]);
    for expected in [
        line("Hagerty, two-stage, in line, Mach 0.03", hagerty),
        line(
            "Grigsby, rectangular fins in line, Mach 1.62",
            &grigsby(false, false),
        ),
        line(
            "Grigsby, pointed fins in line, Mach 1.62",
            &grigsby(true, false),
        ),
        line(
            "Grigsby, rectangular fins turned 45°, Mach 1.62",
            &grigsby(false, true),
        ),
        line(
            "Grigsby, pointed fins turned 45°, Mach 1.62",
            &grigsby(true, true),
        ),
    ] {
        assert!(page.contains(&expected), "the page lacks: {expected}");
    }
}
