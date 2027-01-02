//! A flight given as a JSON request ([`crate::request`]): the flight the builder makes from the
//! same numbers, bit for bit, each option of it on its own; and what a request is refused for.

use std::ops::ControlFlow;

use hpr_aero::DragTable;
use hpr_core::earth::GravityModel;
use hpr_sim::{CanopyType, Device, DeviceDrag, Trigger};
use serde_json::{Value, json};

use crate::request::{
    FlightRequest, Flown, RequestError, WarningKind, fly_json, report_schema, request_schema,
};
use crate::{Environment, Flight, FlightBuilder, Rocket};

/// RocketPy's Valetudo: one stage, one configuration, `example`.
const VALETUDO: &str = include_str!("../../../../validation/designs/rocketpy-valetudo.json");
/// An HPR design document of the format's version 0.1, with one motor and no recovery.
const OLD_DOCUMENT: &str = include_str!("../../../hpr-format/fixtures/embedded-curve-0.1.hpr");
/// An HPR design document whose stages separate.
const TWO_STAGE: &str = include_str!("../../../../validation/fixtures/ork/guides/two-stage.hpr");

/// The synthetic 54 mm rocket: one stage, one motor with an ejection delay.
const ONE_MOTOR: &str =
    include_str!("../../../../validation/designs/synthetic-54mm-three-fin.json");

/// A two-stage rocket alone, with no separations: it flies as one stack.
const TWO_ALONE: &str =
    include_str!("../../../../validation/designs/synthetic-two-stage-75mm-54mm.json");

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// A plain request: Valetudo from a 5 m rail, with one parachute.
fn plain() -> Value {
    json!({
        "design": parsed(VALETUDO),
        "site": {"latitude_deg": 32.99, "longitude_deg": -106.97, "elevation_m": 1400.0},
        "rail": {"length_m": 5.0, "inclination_deg": 85.0, "heading_deg": 30.0},
        "parachutes": [{"name": "main", "cd_s_m2": 0.8, "trigger": {"kind": "apogee"}}],
    })
}

/// [`plain`] with `value` at `pointer`, whose parent must be there.
fn with(pointer: &str, value: Value) -> Value {
    let mut request = plain();
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    request.pointer_mut(parent).unwrap()[key] = value;
    request
}

fn fly(request: &Value) -> Result<Flown, RequestError> {
    FlightRequest::from_json(&request.to_string())?.fly()
}

/// What `request` is refused with.
fn refusal(request: &Value) -> String {
    fly(request).unwrap_err().to_string()
}

/// The builder's flight of the same rocket, its devices and its launch `changed`.
fn built(
    devices: Vec<Device>,
    environment: impl FnOnce(Environment) -> Environment,
    changed: impl for<'a> FnOnce(FlightBuilder<'a>) -> FlightBuilder<'a>,
) -> Flight {
    let mut rocket =
        Rocket::from_design(serde_json::from_str(VALETUDO).unwrap(), "example").unwrap();
    for device in devices {
        rocket.add_parachute(device);
    }
    let environment = environment(Environment::new(32.99, -106.97, 1400.0).unwrap());
    let builder = Flight::builder(&rocket, &environment, 5.0)
        .inclination_deg(85.0)
        .heading_deg(30.0);
    changed(builder).fly().unwrap()
}

fn main_at_apogee() -> Vec<Device> {
    vec![Device::new(
        "main",
        DeviceDrag::DragArea { cd_s_m2: 0.8 },
        Trigger::Apogee,
    )]
}

/// Holds a request's report to a built flight: every metric and every event, bit for bit.
fn same(request: &Value, flight: &Flight, what: &str) {
    let report = fly(request)
        .unwrap_or_else(|error| panic!("{what}: {error}"))
        .report;
    assert_eq!(&report.summary, flight.summary(), "{what}");
    let events = &flight.result().events;
    assert_eq!(report.events.len(), events.len(), "{what}");
    for (ours, theirs) in report.events.iter().zip(events) {
        assert_eq!(
            ours.time_s.to_bits(),
            theirs.sample.time_s.to_bits(),
            "{what}"
        );
        assert_eq!(ours.cg_enu_m, theirs.sample.cg_enu_m.to_array(), "{what}");
    }
}

#[test]
fn each_option_flies_what_the_builder_flies() {
    let nothing = |environment: Environment| environment;
    let plain_flight = built(main_at_apogee(), nothing, |b| b);
    same(&plain(), &plain_flight, "plain");

    // Each change is one that moves the flight, so an option dropped on the way would show.
    let moved = |request: Value, flight: Flight, what: &str| {
        same(&request, &flight, what);
        assert_ne!(
            flight.summary(),
            plain_flight.summary(),
            "{what} moves nothing"
        );
    };
    moved(
        with("/wind", json!({"speed_m_s": 6.0, "from_deg": 250.0})),
        built(
            main_at_apogee(),
            |e| e.with_constant_wind(6.0, 250.0).unwrap(),
            |b| b,
        ),
        "wind",
    );
    for (name, model) in [
        ("vertical", GravityModel::Vertical),
        ("vertical_taylor", GravityModel::VerticalTaylor),
    ] {
        moved(
            with("/site/gravity", json!(name)),
            built(main_at_apogee(), |e| e.with_gravity(model).unwrap(), |b| b),
            name,
        );
    }
    moved(
        with("/rail/inclination_deg", json!(80.0)),
        built(main_at_apogee(), nothing, |b| b.inclination_deg(80.0)),
        "inclination",
    );
    moved(
        with("/rail/heading_deg", json!(120.0)),
        built(main_at_apogee(), nothing, |b| b.heading_deg(120.0)),
        "heading",
    );
    moved(
        with("/rail/tip_off", json!(false)),
        built(main_at_apogee(), nothing, |b| b.tip_off(false)),
        "tip-off",
    );
    moved(
        with(
            "/drag_table",
            json!({
                "power_off": [[0.0, 0.5], [2.0, 0.7]],
                "power_on": [[0.0, 0.4], [2.0, 0.6]],
                "reference_diameter_m": 0.1,
            }),
        ),
        built(main_at_apogee(), nothing, |b| {
            b.drag_table(
                DragTable::from_csv("0,0.5\n2,0.7\n", Some("0,0.4\n2,0.6\n"))
                    .unwrap()
                    .with_reference_diameter_m(0.1)
                    .unwrap(),
            )
        }),
        "drag table",
    );
}

#[test]
fn each_parachute_option_flies_what_the_builder_flies() {
    let nothing = |environment: Environment| environment;
    let area = |cd_s_m2: f64| DeviceDrag::DragArea { cd_s_m2 };
    let canopy = |drag_coefficient: f64, kind: Option<CanopyType>| DeviceDrag::Canopy {
        nominal_diameter_m: 1.1,
        drag_coefficient,
        kind,
    };
    let flat = CanopyType::FlatCircular;
    let cases = [
        // A size alone is a flat circular canopy at the library's coefficient for one.
        (
            json!([{"name": "a", "diameter_m": 1.1, "trigger": {"kind": "apogee"}}]),
            vec![Device::new(
                "a",
                canopy(flat.drag_coefficient(), Some(flat)),
                Trigger::Apogee,
            )],
        ),
        (
            json!([{"name": "a", "diameter_m": 1.1, "canopy": "cross",
                    "trigger": {"kind": "apogee"}}]),
            vec![Device::new(
                "a",
                canopy(
                    CanopyType::Cross.drag_coefficient(),
                    Some(CanopyType::Cross),
                ),
                Trigger::Apogee,
            )],
        ),
        (
            json!([{"name": "a", "diameter_m": 1.1, "drag_coefficient": 1.4,
                    "trigger": {"kind": "time", "time_s": 9.0}, "lag_s": 0.5}]),
            vec![
                Device::new("a", canopy(1.4, None), Trigger::Time { time_s: 9.0 }).with_lag_s(0.5),
            ],
        ),
        (
            json!([
                {"name": "drogue", "cd_s_m2": 0.1, "trigger": {"kind": "apogee"}, "released_by": 1},
                {"name": "main", "cd_s_m2": 1.5,
                 "trigger": {"kind": "altitude", "height_above_ground_m": 200.0}},
            ]),
            vec![
                Device::new("drogue", area(0.1), Trigger::Apogee).with_release_by(1),
                Device::new(
                    "main",
                    area(1.5),
                    Trigger::Altitude {
                        height_above_ground_m: 200.0,
                    },
                ),
            ],
        ),
    ];
    for (parachutes, devices) in cases {
        let what = parachutes.to_string();
        same(
            &with("/parachutes", parachutes),
            &built(devices, nothing, |b| b),
            &what,
        );
    }
    // Any other mix of sizes is refused, rather than one of them dropped.
    for size in [
        json!({}),
        json!({"cd_s_m2": 1.0, "diameter_m": 1.0}),
        json!({"cd_s_m2": 1.0, "drag_coefficient": 0.8}),
        json!({"cd_s_m2": 1.0, "canopy": "cross"}),
        json!({"canopy": "cross"}),
    ] {
        let mut parachute = json!({"name": "a", "trigger": {"kind": "apogee"}});
        for (key, value) in size.as_object().unwrap() {
            parachute[key] = value.clone();
        }
        let why = refusal(&with("/parachutes", json!([parachute])));
        assert!(why.contains("parachutes[0]"), "{size}: {why}");
    }
}

#[test]
fn a_key_the_request_does_not_know_is_refused_by_its_path() {
    // Flown at its default, each of these would be another flight than the one asked for.
    for (pointer, path) in [
        ("/winds", "winds"),
        ("/site/altitude_m", "site"),
        ("/rail/inclination", "rail"),
        ("/parachutes/0/lag", "parachutes[0]"),
        ("/parachutes/0/trigger/height_m", "parachutes[0].trigger"),
        ("/design/masses", "design"),
        ("/design/stages/0/mass", "design"),
    ] {
        let mut request = plain();
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        request.pointer_mut(parent).unwrap()[key] = json!(1.0);
        let why = refusal(&request);
        assert!(why.contains("unknown field"), "{pointer}: {why}");
        assert!(why.starts_with(path), "{pointer}: {why}");
        assert!(why.contains(key), "{pointer}: {why}");
    }
    let why = refusal(&with("/rail", json!({"inclination_deg": 85.0})));
    assert!(why.starts_with("rail: missing field `length_m`"), "{why}");
    // JSON has no NaN: JavaScript writes one as null.
    let why = refusal(&with("/rail/length_m", Value::Null));
    assert!(why.starts_with("rail.length_m"), "{why}");
}

/// What serde would read some other way than it is written, each of which would fly another flight.
#[test]
fn a_key_given_twice_a_list_for_an_object_and_a_second_request_are_refused() {
    let text = plain().to_string();
    let refused = |text: &str| FlightRequest::from_json(text).unwrap_err().to_string();
    for (once, twice, key) in [
        (
            "\"length_m\":5.0",
            "\"length_m\":50.0,\"length_m\":5.0",
            "length_m",
        ),
        // Inside the design too.
        ("\"stages\":[", "\"stages\":[],\"stages\":[", "stages"),
    ] {
        assert!(text.contains(once), "{once}");
        let why = refused(&text.replacen(once, twice, 1));
        assert!(
            why.contains(&format!("the key `{key}` is given twice")),
            "{why}"
        );
    }
    let why = refused(&format!("{text} {{}}"));
    assert!(why.contains("trailing characters"), "{why}");
    for (pointer, list, path) in [
        ("/wind", json!([270.0, 4.0]), "wind"),
        ("/rail", json!([5.0]), "rail"),
        ("/record", json!([]), "record"),
        (
            "/parachutes/0",
            json!(["main", 0.8, null, null, null, {"kind": "apogee"}]),
            "parachutes[0]",
        ),
    ] {
        let mut request = plain();
        match request.pointer_mut(pointer) {
            Some(there) => *there = list,
            None => request = with(pointer, list),
        }
        let why = refusal(&request);
        assert!(why.starts_with(path), "{pointer}: {why}");
        assert!(
            why.contains("a list, where an object belongs"),
            "{pointer}: {why}"
        );
    }
}

#[test]
fn what_cannot_be_flown_as_written_is_refused() {
    for (request, says) in [
        (with("/configuration", json!("none")), "none"),
        (
            with("/site/longitude_deg", json!(-1069.7)),
            "site.longitude_deg",
        ),
        (
            with("/record", json!({"interval_s": 0.0001})),
            "record.interval_s",
        ),
        (
            with("/record", json!({"interval_s": -1.0})),
            "record.interval_s",
        ),
        (
            with(
                "/drag_table",
                json!({"power_off": [[0.0, 0.5], [1.0, -0.1]]}),
            ),
            "drag_table.power_off[1]",
        ),
        (
            with(
                "/drag_table",
                json!({"power_off": [[1.0, 0.5], [0.0, 0.5]]}),
            ),
            "drag_table.power_off",
        ),
        (with("/parachutes/0/released_by", json!(7)), "releas"),
        (with("/rail/inclination_deg", json!(0.0)), "inclination"),
        // Stages that separate, which this call would otherwise fly as one stack.
        (with("/design", parsed(TWO_STAGE)), "separates"),
    ] {
        let why = refusal(&request);
        assert!(why.contains(says), "{says}: {why}");
    }
    // An unknown configuration's id is the request's fault, in either form of design.
    for design in [plain()["design"].clone(), parsed(OLD_DOCUMENT)] {
        let mut request = with("/design", design);
        request["configuration"] = json!("none");
        let error = fly(&request).unwrap_err();
        assert!(matches!(error, RequestError::Refused(_)), "{error:?}");
        assert!(error.to_string().contains("no motor configuration `none`"));
    }
    // Two configurations and no default: neither is guessed at.
    let mut two = plain();
    let mut other = two["design"]["configurations"][0].clone();
    other["id"] = json!("other");
    two["design"]["configurations"]
        .as_array_mut()
        .unwrap()
        .push(other);
    let why = refusal(&two);
    assert!(why.contains("example, other"), "{why}");
    two["configuration"] = json!("other");
    assert_eq!(fly(&two).unwrap().report.configuration, "other");
}

/// A document that keeps parts of its file aside flies the rest, and says so, as `hpr sim` does.
#[test]
fn a_document_with_parts_kept_aside_says_so() {
    let mut document = parsed(OLD_DOCUMENT);
    let aside = |document: &Value| {
        warnings(&with("/design", document.clone()), WarningKind::Design)
            .iter()
            .any(|said| said == crate::notes::KEPT_ASIDE)
    };
    assert!(!aside(&document));
    document["extensions"]["x-openrocket"]["parts"] = json!([
        {"at": "/openrocket[0]/rocket[0]/subcomponents[0]/parallelstage[0]", "element": {"name": "parallelstage", "attributes": [], "children": []}}
    ]);
    assert!(aside(&document));
}

/// The flown stack's warnings of `kind`.
fn warnings(request: &Value, kind: WarningKind) -> Vec<String> {
    fly(request)
        .unwrap()
        .report
        .warnings
        .into_iter()
        .filter(|warning| warning.kind == kind)
        .map(|warning| warning.message)
        .collect()
}

/// [`OLD_DOCUMENT`] with [`TWO_STAGE`]'s parachute in its body tube, stored to open 1 s after the
/// `event`.
fn with_a_stored_parachute(event: &str) -> Value {
    let other = parsed(TWO_STAGE);
    let mut device = other["recovery"]["devices"][0].clone();
    device["deployment"] = json!({"event": event, "altitude_m": null, "delay_s": 1.0});
    let part = other["rocket"]["stages"][0]["components"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|component| component["children"].as_array())
        .flatten()
        .find(|part| part["id"] == device["id"])
        .unwrap();
    let mut document = parsed(OLD_DOCUMENT);
    let tube = &mut document["rocket"]["stages"][0]["components"][1];
    tube["children"].as_array_mut().unwrap().push(part.clone());
    document["recovery"]["devices"] = json!([device]);
    document
}

#[test]
fn a_design_document_flies_its_own_recovery_unless_the_request_gives_others() {
    let opens_after_apogee_s = |request: &Value| {
        let report = fly(request).unwrap().report;
        let at = |kind: &str| {
            report
                .events
                .iter()
                .find(|e| e.kind == kind)
                .map(|e| e.time_s)
        };
        at("deployment").map(|opened_s| opened_s - at("apogee").unwrap())
    };
    let mut request = with("/design", with_a_stored_parachute("apogee"));
    let given = opens_after_apogee_s(&request).unwrap();
    assert!(
        given.abs() < 1e-9,
        "the request's opens at apogee, not {given} s after"
    );
    request["parachutes"] = json!([]);
    assert_eq!(opens_after_apogee_s(&request), None);
    request.as_object_mut().unwrap().remove("parachutes");
    let own = opens_after_apogee_s(&request).unwrap();
    assert!(
        (own - 1.0).abs() < 1e-9,
        "the design's opens 1 s after apogee, not {own} s"
    );
    // One its file sets never to open is named, and the fall is said.
    request["design"] = with_a_stored_parachute("never");
    assert_eq!(opens_after_apogee_s(&request), None);
    let said = warnings(&request, WarningKind::Recovery);
    assert!(
        said.iter()
            .any(|m| m.starts_with("`Parachute` never opens")),
        "{said:?}"
    );
    assert!(
        said.iter().any(|m| m.contains("no recovery device flies")),
        "{said:?}"
    );
}

#[test]
fn the_report_carries_every_warning_of_its_flight() {
    let flight = built(main_at_apogee(), |e| e, |b| b);
    let report = fly(&plain()).unwrap().report;
    let said: Vec<&str> = report.warnings.iter().map(|w| w.message.as_str()).collect();
    assert!(!flight.issue_warnings().is_empty());
    for issue in flight.issue_warnings() {
        assert!(
            said.contains(&issue.message().as_str()),
            "#{}",
            issue.number()
        );
    }
    for flag in flight.envelope_flags() {
        assert!(said.contains(&flag.message().as_str()), "{}", flag.name());
    }
    assert!(warnings(&plain(), WarningKind::Launch).is_empty());
    let windy = with("/wind", json!({"speed_m_s": 6.0, "from_deg": 250.0}));
    let said = warnings(&windy, WarningKind::Launch);
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with(crate::notes::ONE_HEIGHT_WIND));
    let calm = with("/wind", json!({"speed_m_s": 0.0, "from_deg": 250.0}));
    assert!(warnings(&calm, WarningKind::Launch).is_empty());
    // A drag table the flight outruns, whose last row holds.
    let rows = |end: f64| json!({"power_off": [[0.0, 0.5], [end, 0.5]]});
    let past = |request: &Value| {
        warnings(request, WarningKind::Envelope)
            .iter()
            .any(|m| m.contains("past a drag table's last row, at Mach 0.2"))
    };
    assert!(past(&with("/drag_table", rows(0.2))));
    assert!(!past(&with("/drag_table", rows(3.0))));
    // And one that starts above low speed, whose first row is flown from the pad.
    let starts = |power_off: f64, power_on: f64| {
        let table = json!({
            "power_off": [[power_off, 0.5], [3.0, 0.5]],
            "power_on": [[power_on, 0.5], [3.0, 0.5]],
        });
        warnings(&with("/drag_table", table), WarningKind::Envelope)
            .into_iter()
            .find_map(|m| {
                let rest = m.strip_prefix("a drag table starts at Mach ")?;
                Some(rest.split(',').next()?.to_owned())
            })
    };
    assert_eq!(starts(0.8, 0.0).as_deref(), Some("0.8"));
    assert_eq!(starts(0.0, 0.8).as_deref(), Some("0.8"));
    assert_eq!(starts(0.31, 0.0).as_deref(), Some("0.31"));
    assert_eq!(starts(0.01, 0.3), None);
    // A parachute set above the apogee opens at it: the descent is not the one asked for.
    let high = with(
        "/parachutes/0/trigger",
        json!({"kind": "altitude", "height_above_ground_m": 50_000.0}),
    );
    let said = warnings(&high, WarningKind::Recovery);
    assert!(
        said.iter().any(|m| m.contains("above the apogee")),
        "{said:?}"
    );
}

/// #730: on a rocket with one fin set behind another the margin reads high, so a report's every
/// margin holds its low end, ahead of the figure in the written document, and a warning says so.
#[test]
fn a_report_never_gives_the_high_margin_of_fins_in_line_alone() {
    let mut request = plain();
    request["design"] = parsed(TWO_ALONE);
    let flown = fly(&request).unwrap();
    let text = serde_json::to_string(&flown.report).unwrap();
    let summary = &parsed(&text)["summary"];
    for (margin, figure) in [
        (&summary["pad_stability"]["static_margin"], "margin_cal"),
        (&summary["pad_stability"]["flight_margin"], "margin_cal"),
        (
            &summary["rail_exit_stability"]["static_margin"],
            "margin_cal",
        ),
        (
            &summary["rail_exit_stability"]["flight_margin"],
            "margin_cal",
        ),
        (&summary["min_static_margin_cal"], "value"),
        (&summary["min_flight_margin_cal"], "value"),
        (&summary["min_powered_static_margin_cal"], "value"),
    ] {
        let low = margin["low_end"][figure].as_f64();
        let high = margin[figure].as_f64();
        assert!(low.unwrap() < high.unwrap(), "{margin}");
    }
    for (margin, figure) in [
        ("\"pad_stability\"", "\"margin_cal\""),
        ("\"min_static_margin_cal\"", "\"value\""),
    ] {
        let from = &text[text.find(margin).unwrap()..];
        assert!(from.find("\"low_end\"") < from.find(figure), "{from}");
    }
    let warned = flown.report.warnings.iter().any(|warning| {
        warning
            .message
            .contains("So the margin reads high. Read its low end, given first")
    });
    assert!(warned);
    // One fin set: no low end, on any margin.
    let summary = fly(&plain()).unwrap().report.summary;
    assert!(summary.min_static_margin_cal.unwrap().low_end.is_none());
    assert!(
        summary
            .pad_stability
            .unwrap()
            .static_margin
            .low_end
            .is_none()
    );
}

/// The one number [`Rocket::static_margin_cal`] gives is then the low end, never the high margin.
#[test]
fn one_number_for_the_margin_of_fins_in_line_is_its_low_end() {
    let stack = Rocket::from_design(serde_json::from_str(TWO_ALONE).unwrap(), "j760-i175").unwrap();
    let margin = stack.margin(0.0, 0.3).unwrap();
    let low = margin.low_end.unwrap().margin_cal.unwrap();
    assert!(low < margin.margin_cal.unwrap());
    assert_eq!(stack.static_margin_cal(0.0, 0.3).unwrap(), Some(low));
    let single = Rocket::from_design(serde_json::from_str(VALETUDO).unwrap(), "example").unwrap();
    let margin = single.margin(0.0, 0.3).unwrap();
    assert!(margin.low_end.is_none());
    assert_eq!(
        single.static_margin_cal(0.0, 0.3).unwrap(),
        margin.margin_cal
    );
}

/// The fall no parachute brakes: the report says its landing is no prediction, whichever way it
/// comes about. A soft landing carries no such words.
#[test]
fn a_parachute_that_never_opens_or_opens_late_is_said() {
    let recovery = |trigger: Value, lag_s: f64| {
        let mut request = with("/parachutes/0/trigger", trigger);
        request["parachutes"][0]["lag_s"] = json!(lag_s);
        warnings(&request, WarningKind::Recovery)
    };
    let braked = recovery(json!({"kind": "apogee"}), 0.5);
    assert_eq!(braked, Vec::<String>::new());
    for (trigger, lag_s) in [
        (json!({"kind": "time", "time_s": 5000.0}), 0.0),
        (json!({"kind": "apogee"}), 4000.0),
    ] {
        let said = recovery(trigger, lag_s);
        assert_eq!(said.len(), 2, "{said:?}");
        assert_eq!(said[0], "`main` never opened before the flight ended");
        assert!(said[1].starts_with("no recovery device opened"), "{said:?}");
        assert!(
            said[1].ends_with("The speed can read far too slow"),
            "{said:?}"
        );
    }
    let late = recovery(json!({"kind": "apogee"}), 3.0);
    assert_eq!(late.len(), 1, "{late:?}");
    assert!(late[0].starts_with("the rocket fell 3.0 s from apogee before `main` opened"));
    let mut without = with("/parachutes", json!([]));
    let none = warnings(&without, WarningKind::Recovery);
    assert_eq!(none.len(), 1, "{none:?}");
    assert!(none[0].starts_with("no recovery device flies"), "{none:?}");
    assert!(
        none[0].ends_with("The speed can read far too slow"),
        "{none:?}"
    );
    // A motor too weak to lift the rocket leaves nothing to fall, with a parachute or without.
    let mut with_one = plain();
    for request in [&mut without, &mut with_one] {
        // The same impulse, over a burn a hundred times as long.
        let motor = &mut request["design"]["configurations"][0]["motors"][0];
        scale(motor, "thrusts_n", 0.01);
        scale(motor, "times_s", 100.0);
        let report = fly(request).unwrap().report;
        assert_eq!(report.summary.termination, hpr_sim::Termination::NoLiftoff);
        assert!(report.summary.apogee.is_none());
        assert_eq!(
            warnings(request, WarningKind::Launch),
            ["the rocket never lifted off, so the report has no landing"]
        );
        assert_eq!(
            warnings(request, WarningKind::Recovery),
            Vec::<String>::new()
        );
    }
}

/// Multiplies one column of a motor's thrust curve.
fn scale(motor: &mut Value, column: &str, by: f64) {
    for value in motor["motor"]["curve"][column].as_array_mut().unwrap() {
        *value = json!(value.as_f64().unwrap() * by);
    }
}

/// The synthetic 54 mm rocket with its mount made three 21 mm tubes: a cluster of two, listed first,
/// and one tube beside it whose motor has a shorter delay. Each motor has a third of the thrust.
fn cluster_and_core() -> Value {
    let mut design = parsed(ONE_MOTOR);
    let parts = design["stages"][0]["components"][1]["children"]
        .as_array_mut()
        .unwrap();
    parts.retain(|part| !part["id"].as_str().unwrap().contains("ring"));
    let mount = parts
        .iter_mut()
        .find(|part| part["id"] == "sustainer-motor-mount")
        .unwrap();
    // The tube's own keys sit under its kind.
    let tube = mount.pointer_mut("/part/inner_tube").unwrap();
    tube["outer_radius_m"] = json!(0.0105);
    tube["thickness_m"] = json!(0.001);
    let mut core = mount.clone();
    // Three axes 12.5 mm from the body's, 120 degrees apart.
    let at = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        json!([0.0125 * cos, 0.0125 * sin])
    };
    mount["part"]["inner_tube"]["cluster_m"] = json!([at(90.0), at(210.0)]);
    core["part"]["inner_tube"]["cluster_m"] = json!([at(330.0)]);
    core["id"] = json!("core-mount");
    parts.push(core);
    let motors = design["configurations"][0]["motors"]
        .as_array_mut()
        .unwrap();
    motors[0]["diameter_m"] = json!(0.018);
    scale(&mut motors[0], "thrusts_n", 1.0 / 3.0);
    let mut second = motors[0].clone();
    second["mount"] = json!("core-mount");
    second["delay"] = json!({"kind": "seconds", "value": 10.0});
    motors.push(second);
    design
}

/// A motor is named by its place in the design's list, which holds a cluster once, though the
/// library counts each tube. The charge's parachute opens at that motor's delay after its burn ends.
#[test]
fn a_motor_s_delay_is_the_listed_motor_s_whatever_the_cluster_before_it() {
    let mut request = with("/design", cluster_and_core());
    request["parachutes"][0]["trigger"] = json!({"kind": "motor_delay", "motor": 1});
    let design: hpr_design::Rocket = serde_json::from_value(cluster_and_core()).unwrap();
    let motors = &design.configurations[0].motors;
    let placed = design
        .assemble(&design.configurations[0].id)
        .unwrap()
        .motors;
    assert!(
        motors.len() == 2 && placed.len() > 2,
        "a cluster listed before another motor"
    );
    assert_eq!(placed[1].mount, motors[0].mount);
    assert_eq!(motors[0].delay, Some(hpr_motor::Delay::Seconds(14.0)));
    assert_eq!(motors[1].delay, Some(hpr_motor::Delay::Seconds(10.0)));
    let opens_after = |request: &Value, delay_s: f64| {
        let wanted_s = motors[0].motor.burn_end_s() + delay_s;
        let report = fly(request).unwrap().report;
        let opened = report
            .events
            .iter()
            .find(|e| e.kind == "deployment")
            .unwrap();
        assert!(
            (opened.time_s - wanted_s).abs() < 1e-9,
            "{} s",
            opened.time_s
        );
    };
    opens_after(&request, 10.0);
    request["parachutes"][0]["trigger"]["motor"] = json!(2);
    let why = refusal(&request);
    assert!(why.contains("lists 2 motors"), "{why}");
    // The cluster's first tube fails: its second motor's charge opens the parachute. The thrust is
    // off to one side, so the flight is short, and so is the delay.
    request["parachutes"][0]["trigger"]["motor"] = json!(0);
    request["design"]["configurations"][0]["motors"][0]["failed_tubes"] = json!([0]);
    request["design"]["configurations"][0]["motors"][0]["delay"]["value"] = json!(1.0);
    opens_after(&request, 1.0);
    // Both fail, and no charge ever would.
    request["design"]["configurations"][0]["motors"][0]["failed_tubes"] = json!([0, 1]);
    let why = refusal(&request);
    assert!(why.contains("never lights in this configuration"), "{why}");
}

/// What `hpr sim` says of a motor known by its catalog data, of a charge nothing is set to and of
/// stages that stay on, the report says too; and not where it doesn't hold.
#[test]
fn the_motors_and_the_stages_own_cautions_are_in_the_report() {
    let says = |request: &Value, kind: WarningKind, words: &str| {
        warnings(request, kind).iter().any(|m| m.contains(words))
    };
    let mut one = with("/design", parsed(ONE_MOTOR));
    assert!(says(
        &one,
        WarningKind::Design,
        crate::notes::MID_LENGTH_NOTE
    ));
    assert!(!says(
        &plain(),
        WarningKind::Design,
        crate::notes::MID_LENGTH_NOTE
    ));
    assert!(says(&one, WarningKind::Recovery, "ejection charge fires"));
    one["parachutes"][0]["trigger"] = json!({"kind": "motor_delay"});
    assert!(!says(&one, WarningKind::Recovery, "ejection charge fires"));
    let two = with("/design", parsed(TWO_ALONE));
    assert!(says(
        &two,
        WarningKind::Design,
        "climbs higher than this apogee"
    ));
    assert!(says(
        &two,
        WarningKind::Design,
        "one part can land faster and another can drift farther"
    ));
    assert!(!says(&one, WarningKind::Design, "one stack"));
    // A case drawn past its mount's forward end sits further aft in the real rocket.
    let lower = "That alone would make the real static margin lower than this report's";
    assert!(!says(&one, WarningKind::Design, lower));
    // So does one drawn through an engine block, here a ring with no bore.
    let mut blocked = one.clone();
    let parts = &mut blocked["design"]["stages"][0]["components"][1]["children"];
    let mut block = parts[1].clone();
    assert!(block["part"].get("centering_ring").is_some());
    block["id"] = json!("block");
    block["position"] = json!({"from": "top", "aft_offset_m": 0.1});
    parts[0]["children"] = json!([block]);
    assert!(says(
        &blocked,
        WarningKind::Design,
        "forward of the aft face of"
    ));
    assert!(says(&blocked, WarningKind::Design, lower));
    let motor = &mut one["design"]["configurations"][0]["motors"][0];
    motor["length_m"] = json!(motor["length_m"].as_f64().unwrap() + 0.1);
    assert!(says(&one, WarningKind::Design, lower));
}

#[test]
fn another_configuration_s_fault_is_no_reason_to_refuse_this_one() {
    let mut request = plain();
    let mut wide = request["design"]["configurations"][0].clone();
    wide["id"] = json!("wide");
    wide["motors"][0]["diameter_m"] = json!(1.0);
    let configurations = request["design"]["configurations"].as_array_mut().unwrap();
    configurations.push(wide);
    request["configuration"] = json!("wide");
    let why = refusal(&request);
    assert!(
        why.starts_with("the design isn't flown, as its checks found an error: the motor in"),
        "{why}"
    );
    request["configuration"] = json!("example");
    same(&request, &built(main_at_apogee(), |e| e, |b| b), "example");
}

#[test]
fn the_watching_function_sees_each_row_and_can_stop_the_flight() {
    let request =
        FlightRequest::from_json(&with("/record", json!({"interval_s": 0.1})).to_string());
    let request = request.unwrap();
    let mut rows: Vec<Vec<f64>> = Vec::new();
    let flown = request
        .fly_watching(&mut |row| {
            rows.push(row.to_vec());
            ControlFlow::Continue(())
        })
        .unwrap();
    assert_eq!(rows.len(), flown.recording.rows());
    for (index, column) in flown.recording.values.iter().enumerate() {
        assert!(
            rows.iter()
                .zip(column)
                .all(|(row, value)| row[index] == *value)
        );
    }
    let mut seen = 0;
    let stopped = request.fly_watching(&mut |_| {
        seen += 1;
        if seen == 5 {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    });
    assert!(matches!(stopped, Err(RequestError::Stopped)), "{stopped:?}");
    assert_eq!(seen, 5, "it is not called again once it says stop");
}

#[test]
fn a_report_and_its_request_match_their_schemas() {
    let valid = |schema: &Value, value: &Value| {
        let checker = jsonschema::validator_for(schema).unwrap();
        let problems: Vec<String> = checker.iter_errors(value).map(|e| e.to_string()).collect();
        assert_eq!(problems, Vec::<String>::new());
    };
    let request = with("/record", json!({"interval_s": 0.5}));
    valid(&request_schema(), &request);
    let report = parsed(&fly_json(&request.to_string()).unwrap());
    valid(&report_schema(), &report);
    // The recording is in the text because the request asks for one.
    let time = report["recording"]["time_s"].as_array().unwrap();
    assert!(time.len() > 20);
    let report = parsed(&fly_json(&plain().to_string()).unwrap());
    assert!(report.get("recording").is_none());
    // The schema refuses what the reader refuses.
    let checker = jsonschema::validator_for(&request_schema()).unwrap();
    assert!(!checker.is_valid(&with("/rail/inclination", json!(85.0))));
}
