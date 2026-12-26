//! The drawing holds the engine's own sizes, for every public design.

#![allow(clippy::panic_in_result_fn, reason = "a test fails by panicking")]

use std::path::Path;

use app_engine::{Design, Drawing, DrawnPart, Quantity, Shape};

type Failure = Box<dyn std::error::Error>;

fn drawing(file: &str) -> Result<Drawing, Failure> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../validation/fixtures/ork")
        .join(file);
    let design = Design::open(file, &std::fs::read(path)?)?;
    let first = design.opened().first.clone();
    Ok(design.drawing(first.as_deref())?)
}

fn part<'a>(drawing: &'a Drawing, kind: &str) -> Result<&'a DrawnPart, String> {
    drawing
        .parts
        .iter()
        .find(|part| part.kind == kind)
        .ok_or_else(|| format!("no {kind}"))
}

fn length(part: &DrawnPart, label: &str) -> Option<f64> {
    part.facts
        .iter()
        .find_map(|fact| match (&fact.value, fact.label == label) {
            (Quantity::Length(value), true) => Some(*value),
            _ => None,
        })
}

#[test]
fn the_level_1_guides_rocket_is_drawn_at_its_own_sizes() -> Result<(), Failure> {
    let drawing = drawing("guides/level-1.ork")?;
    let nose = part(&drawing, "nose_cone")?;
    let Shape::Turned(outline) = &nose.shape else {
        return Err("a nose cone turns".into());
    };
    let (first, last) = (
        outline.profile_m.first().ok_or("a tip")?,
        outline.profile_m.last().ok_or("a base")?,
    );
    assert!(
        first[0].abs() < 1e-12 && first[1].abs() < 1e-9,
        "the tip is the datum: {first:?}"
    );
    assert!((last[0] - nose.length_m).abs() < 1e-12);
    // Half the base diameter the facts state.
    let base = length(nose, "Base diameter").ok_or("a base diameter")?;
    assert!((2.0 * last[1] - base).abs() < 1e-9);

    let fins = part(&drawing, "fin_set")?;
    let Shape::Fins(shape) = &fins.shape else {
        return Err("fins".into());
    };
    let body = part(&drawing, "body_tube")?;
    let radius = length(body, "Outside diameter").ok_or("a diameter")? / 2.0;
    let (span, root) = (
        length(fins, "Span").ok_or("a span")?,
        length(fins, "Root chord").ok_or("a root")?,
    );
    let out = shape
        .outline_m
        .iter()
        .map(|point| point[1])
        .fold(0.0, f64::max);
    assert!(
        (out - radius - span).abs() < 1e-9,
        "the tip stands a span off the body"
    );
    let ends = (
        shape.outline_m.first().ok_or("a point")?,
        shape.outline_m.last().ok_or("a point")?,
    );
    assert!((ends.1[0] - ends.0[0] - root).abs() < 1e-9);
    // Evenly spaced.
    let step = std::f64::consts::TAU / shape.angles_rad.len() as f64;
    for pair in shape.angles_rad.windows(2) {
        assert!((pair[1] - pair[0] - step).abs() < 1e-12);
    }
    Ok(())
}

const LEVEL_1: &str = include_str!("../../../validation/fixtures/ork/guides/level-1.ork");

fn drawn(text: &str) -> Result<Drawing, Failure> {
    let design = Design::open("level-1.ork", text.as_bytes())?;
    let first = design.opened().first.clone();
    Ok(design.drawing(first.as_deref())?)
}

/// A motor tube off the axis, and a cluster of them: each tube is drawn where the engine places
/// the motor in it, by its own sums (`hpr_design`'s assembly), and so is the motor.
#[test]
fn a_motor_tube_off_the_axis_is_drawn_where_its_motors_are() -> Result<(), Failure> {
    let mount = "<motormount>";
    for (offset, cluster, tubes) in [
        ("0.012", "single", 1),
        ("0.0", "double", 2),
        ("0.012", "3-ring", 3),
    ] {
        let moved = LEVEL_1.replacen(
            mount,
            &format!(
                "<radialposition>{offset}</radialposition><radialdirection>50.0</radialdirection>\
                 <clusterconfiguration>{cluster}</clusterconfiguration>{mount}"
            ),
            1,
        );
        let drawing = drawn(&moved)?;
        let (tube, motor) = (part(&drawing, "inner_tube")?, part(&drawing, "motor")?);
        assert_eq!(tube.places.len(), tubes, "{cluster}");
        assert_eq!(motor.places.len(), tubes, "{cluster}");
        for (tube, motor) in tube.places.iter().zip(&motor.places) {
            for (tube, motor) in tube.offset_m.iter().zip(motor.offset_m) {
                assert!((tube - motor).abs() < 1e-12, "{cluster}: {drawing:?}");
            }
        }
        // The tubes' middle is the offset the file gives.
        let middle = |axis: usize| {
            tube.places
                .iter()
                .map(|place| place.offset_m[axis])
                .sum::<f64>()
                / tubes as f64
        };
        let out = middle(0).hypot(middle(1));
        assert!(
            (out - offset.parse::<f64>()?).abs() < 1e-9,
            "{cluster}: {out}"
        );
    }
    Ok(())
}

#[test]
fn a_file_with_no_end_of_parts_is_refused_and_not_drawn() -> Result<(), Failure> {
    let lugs: String = (0..400)
        .map(|index| {
            format!(
                "<launchlug><name>Lug</name><id>lug-{index}</id>\
                 <axialoffset method=\"top\">0.2</axialoffset><instancecount>64</instancecount>\
                 <instanceseparation>0.001</instanceseparation><length>0.01</length>\
                 <radius>0.005</radius><thickness>0.001</thickness>\
                 <material type=\"bulk\" density=\"680.0\">Cardboard</material></launchlug>"
            )
        })
        .collect();
    let many = LEVEL_1.replacen("<trapezoidfinset>", &format!("{lugs}<trapezoidfinset>"), 1);
    let refused = drawn(&many).err().ok_or("drawn")?.to_string();
    assert!(refused.contains("more than the app draws"), "{refused}");
    Ok(())
}

/// Few places, and too many points: a finely drawn fin, six of them on each of many pods.
#[test]
fn an_outline_with_no_end_of_points_is_refused_and_not_drawn() -> Result<(), Failure> {
    let with = |pods: usize, points: usize| {
        let outline: String = (0..=points)
            .map(|index| {
                let along = index as f64 / points as f64;
                let out = 0.02 * (std::f64::consts::PI * along).sin();
                format!("<point x=\"{:.6}\" y=\"{out:.6}\"/>", 0.05 * along)
            })
            .collect();
        LEVEL_1.replacen(
            "<trapezoidfinset>",
            &format!(
                "<podset><name>Pods</name><id>pods</id><instancecount>{pods}</instancecount>\
                 <radiusmethod>relative</radiusmethod><radiusoffset>0.0</radiusoffset>\
                 <angleoffset>0.0</angleoffset><axialoffset method=\"bottom\">0.0</axialoffset>\
                 <subcomponents><bodytube><name>Pod</name><id>pod</id>\
                 <material type=\"bulk\" density=\"950.0\">Kraft</material><length>0.1</length>\
                 <thickness>0.001</thickness><radius>0.01</radius><subcomponents>\
                 <freeformfinset><name>Fins</name><id>fine</id><instancecount>6</instancecount>\
                 <fincount>6</fincount><axialoffset method=\"bottom\">0.0</axialoffset>\
                 <material type=\"bulk\" density=\"630.0\">Birch</material>\
                 <thickness>0.001</thickness><crosssection>square</crosssection><cant>0.0</cant>\
                 <finpoints>{outline}</finpoints></freeformfinset></subcomponents></bodytube>\
                 </subcomponents></podset><trapezoidfinset>"
            ),
            1,
        )
    };
    // 2 pods of 6 fins at 101 points draw; 40 pods at 501 points are 120,240 points.
    assert!(drawn(&with(2, 100))?.parts.iter().any(|p| p.id == "fine"));
    let refused = drawn(&with(40, 500)).err().ok_or("drawn")?.to_string();
    assert!(refused.contains("100000 points"), "{refused}");
    Ok(())
}

#[test]
fn every_public_design_draws_whole_and_inside_its_own_length() -> Result<(), Failure> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../validation/fixtures/ork");
    let mut drawn = 0;
    for group in std::fs::read_dir(folder)? {
        let group = group?.path();
        if !group.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&group)? {
            let file = file?.path();
            if file.extension().is_none_or(|extension| extension != "ork") {
                continue;
            }
            let name = file
                .file_name()
                .ok_or("a name")?
                .to_string_lossy()
                .into_owned();
            let design = Design::open(&name, &std::fs::read(&file)?)?;
            let mut configurations = vec![None];
            configurations.extend(design.opened().choices.iter().map(|c| Some(c.id.as_str())));
            for configuration in configurations {
                let drawing = design.drawing(configuration)?;
                drawn += 1;
                assert!(drawing.reference_diameter_m > 0.0, "{name}");
                // A mass ready to fly has its motors in it, or it isn't given.
                let motors = drawing.parts.iter().any(|part| part.kind == "motor");
                assert_eq!(drawing.liftoff_mass_kg.is_some(), motors, "{name}");
                assert!(drawing.liftoff_mass_kg.is_none_or(|kg| kg > 0.0), "{name}");
                let mut ids: Vec<&str> =
                    drawing.parts.iter().map(|part| part.id.as_str()).collect();
                let all = ids.len();
                ids.sort_unstable();
                ids.dedup();
                assert_eq!(ids.len(), all, "{name}: a part drawn twice");
                for part in &drawing.parts {
                    check(&name, part, &drawing);
                }
            }
        }
    }
    assert!(drawn >= 40, "{drawn} drawings");
    Ok(())
}

fn check(file: &str, part: &DrawnPart, drawing: &Drawing) {
    let at = format!("{file}: {} ({})", part.name, part.kind);
    assert!(!part.name.is_empty(), "{at}: no name");
    assert!(part.facts.len() <= 8, "{at}: {} facts", part.facts.len());
    if part.kind != "stage" {
        assert_eq!(
            matches!(part.shape, Shape::Nothing),
            part.kind == "pod_set",
            "{at}"
        );
        assert!(!part.places.is_empty(), "{at}: nowhere");
    }
    // A radius, or a fin's height, past ten body lengths is a unit gone wrong.
    let points: Vec<[f64; 2]> = match &part.shape {
        Shape::Turned(turned) => turned.profile_m.clone(),
        Shape::Fins(fins) => fins.outline_m.clone(),
        Shape::Post(post) => vec![
            [post.station_m, post.foot_m],
            [post.station_m, post.foot_m + post.height_m],
        ],
        Shape::Nothing => Vec::new(),
    };
    for [station, out] in points {
        assert!(
            station.is_finite() && out.is_finite() && out >= -1e-9,
            "{at}: [{station}, {out}]"
        );
        assert!(out < drawing.length_m, "{at}: {out} m from the axis");
        assert!(
            (-drawing.length_m..=2.0 * drawing.length_m).contains(&station),
            "{at}: {station} m"
        );
    }
}
