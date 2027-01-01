//! hpr held to OpenRocket's own answers ([M2.2][m2-2]): the tests, and one rule of OpenRocket's
//! that `cargo xtask ork` needs to explain a gap, [`openrocket_fin_set_roll_kg_m2`].
//!
//! `validation/fixtures/ork/openrocket-conventions.json` is OpenRocket 24.12 reading small probe
//! designs, each asking one question a `.ork` leaves to its reader. What does a shoulder written
//! with no wall weigh? What is a part that names no material made of? Where is a center of gravity
//! override measured from? Which override wins when a part and the parts inside it both have one?
//! The record is written by `validation/oracles/openrocket/conventions.py`, which runs OpenRocket
//! and never reads it ([ADR-061][adr-061]). These tests read the same documents with `hpr_io::ork`
//! and hold hpr's structure to OpenRocket's. Where hpr keeps a rule of its own, a *departure*, the
//! test pins how far apart the two are, so a change on either side shows.
//!
//! [m2-2]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2
//! [adr-061]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-061-what-a-ork-leaves-unsaid-read-as-openrocket-reads-it-overrides-measured-two-departures-kept-2026-09-21

use hpr_design::fins::FinSet;

/// The roll inertia OpenRocket 24.12 gives a fin set about its own center of mass, kg·m², **inferred
/// from its output, not taken from its source** (which is GPL and not read). For two or more fins,
/// whose center is on the rocket's axis, it is the set's mass `m` spread evenly along a thin rod
/// from the body at `R` out to `R + hₑ`,
///
/// ```text
/// I = m (R² + R hₑ + hₑ²/3),   hₑ² = A h / c_r,
/// ```
///
/// where `A` is one fin's planform area, `h` its span and `c_r` its root chord: a rectangle's own
/// span, shorter for a fin that narrows outward. For one fin it is the same rod about its own
/// middle, `m hₑ²/12`. `validation/oracles/openrocket/conventions.py` measured it on rectangles of
/// two chords, two spans and two body radii, a trapezoid, a triangle, an ellipse (OpenRocket's
/// 30-sided polygon), one fin, and fins with a rounded or airfoil section, a tab or fillets: every
/// one to 1e-12 on the probe's structure but the ellipse (by its polygon) and a cant (2.66e-5). A
/// tab's mass takes the planform's value, and the section and thickness play no part. hpr's own is
/// the exact integral of `r²` over the fin ([`FinSet::mass_properties`]); the two agree on a
/// rectangle without a tab, but for the thickness ([ADR-062][adr-062]).
///
/// `mass_kg` is the set's, all fins together. `None` for a planform `hpr-design` refuses, a count
/// of zero, or a radius or mass that is negative or not finite.
///
/// [adr-062]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-062-fins-and-rail-buttons-against-openrocket-roll-inertia-explained-2026-09-21
#[must_use]
pub fn openrocket_fin_set_roll_kg_m2(
    fins: &FinSet,
    body_radius_m: f64,
    mass_kg: f64,
) -> Option<f64> {
    let area_m2 = fins.planform.geometry().ok()?.area_m2;
    rod_roll_kg_m2(
        fins.count,
        area_m2,
        fins.planform.span_m(),
        fins.planform.root_chord_m(),
        body_radius_m,
        mass_kg,
    )
}

/// [`openrocket_fin_set_roll_kg_m2`] from the numbers it uses, so that a test can give it
/// OpenRocket's polygon for an ellipse.
fn rod_roll_kg_m2(
    count: u32,
    area_m2: f64,
    span_m: f64,
    root_m: f64,
    body_radius_m: f64,
    mass_kg: f64,
) -> Option<f64> {
    let usable = |x: f64| x.is_finite() && x >= 0.0;
    if count == 0
        || !(usable(area_m2) && usable(span_m) && usable(body_radius_m) && usable(mass_kg))
        || !(root_m.is_finite() && root_m > 0.0)
    {
        return None;
    }
    let reach2 = area_m2 * span_m / root_m;
    if count == 1 {
        return Some(mass_kg * reach2 / 12.0);
    }
    let r = body_radius_m;
    Some(mass_kg * (r * r + r * reach2.sqrt() + reach2 / 3.0))
}

#[cfg(test)]
mod tests {
    use hpr_design::tree::{Layout, Part};
    use hpr_io::ork::{self, StoredReferenceExclusion, StoredSimulation};
    use serde_json::Value;

    fn record() -> Value {
        let text = include_str!("../../../validation/fixtures/ork/openrocket-conventions.json");
        serde_json::from_str(text).expect("the committed record is JSON")
    }

    fn probe<'a>(record: &'a Value, question: &str) -> &'a Value {
        let probe = &record["probes"][question];
        assert!(probe.is_object(), "no probe asks {question:?}");
        probe
    }

    /// hpr's layout of a probe, and the warnings it raised reading it.
    fn hpr(probe: &Value) -> (Layout, Vec<String>) {
        let document = probe["document"].as_str().expect("the probe's document");
        let read = ork::read(document.as_bytes()).expect("a probe reads");
        let spine = ork::rocket(&read.value.document);
        let layout = spine.value.layout().expect("a probe lays out");
        let warnings = spine.warnings.iter().map(|w| w.message.clone()).collect();
        (layout, warnings)
    }

    /// Mass (kg), the center of mass's station aft of the tip (m), and the roll and pitch inertias
    /// about it (kg·m²): hpr's and OpenRocket's. Pitch is the mean of the two inertias across the
    /// axis, and OpenRocket's `ixx` is roll: both as `cargo xtask ork` measured on its probe tube
    /// (ADR-060).
    fn both(probe: &Value) -> ([f64; 4], [f64; 4], Vec<String>) {
        let (layout, warnings) = hpr(probe);
        let s = &layout.structure;
        let i = s.inertia_kg_m2;
        let ours = [
            s.mass_kg,
            // hpr's `+z` points at the nose from the tip, so a station aft of it is `-z`.
            -s.cg_m.z,
            i.z_axis.z,
            (i.x_axis.x + i.y_axis.y) / 2.0,
        ];
        let or = &probe["structure"];
        let number = |key: &str| or[key].as_f64().expect("a number");
        let theirs = [
            number("mass_kg"),
            number("cm_x_m"),
            number("ixx"),
            (number("iyy") + number("izz")) / 2.0,
        ];
        (ours, theirs, warnings)
    }

    fn relative(ours: f64, theirs: f64) -> f64 {
        (ours - theirs) / theirs
    }

    fn stored(status: &str, results_xml: Option<&str>) -> StoredSimulation {
        let xml = format!(
            r#"<openrocket version="1.10"><rocket><name>R</name></rocket><simulations>
              <simulation status="{status}"><name>stored</name><simulator>RK4Simulator</simulator><calculator>BarrowmanCalculator</calculator>{results}</simulation>
            </simulations></openrocket>"#,
            results = results_xml.unwrap_or_default(),
        );
        ork::design(
            &ork::read(xml.as_bytes())
                .expect("stored fixture reads")
                .value,
        )
        .value
        .simulations
        .into_iter()
        .next()
        .expect("stored simulation")
    }

    fn plausible_results_xml() -> &'static str {
        r#"<flightdata maxaltitude="100" maxvelocity="80" maxacceleration="120" maxmach="0.23" timetoapogee="5" flighttime="20"/>"#
    }

    fn stored_with_provenance(
        simulator: Option<&str>,
        calculator: Option<&str>,
    ) -> StoredSimulation {
        let simulator = simulator.map_or_else(String::new, |value| {
            format!("<simulator>{value}</simulator>")
        });
        let calculator = calculator.map_or_else(String::new, |value| {
            format!("<calculator>{value}</calculator>")
        });
        let xml = format!(
            r#"<openrocket version="1.10"><rocket><name>R</name></rocket><simulations>
              <simulation status="uptodate"><name>stored</name>{simulator}{calculator}{results}</simulation>
            </simulations></openrocket>"#,
            results = plausible_results_xml(),
        );
        ork::design(
            &ork::read(xml.as_bytes())
                .expect("stored fixture reads")
                .value,
        )
        .value
        .simulations
        .into_iter()
        .next()
        .expect("stored simulation")
    }

    fn stored_with_results(results_xml: &str) -> StoredSimulation {
        stored("uptodate", Some(results_xml))
    }

    fn results_with_branches(apogee: &str, branches: &str) -> String {
        format!(
            r#"<flightdata maxaltitude="{apogee}" maxvelocity="80" maxacceleration="120" maxmach="0.23" timetoapogee="5" flighttime="20">{branches}</flightdata>"#
        )
    }

    /// Stored results remain readable, but stale, missing and physically contradictory values are
    /// not allowed to become validation references or inflate a reference census.
    #[test]
    fn stale_and_implausible_stored_results_are_excluded_from_gates_and_census() {
        let cases = [
            (stored("uptodate", Some(plausible_results_xml())), None),
            (
                stored(
                    "uptodate",
                    Some(
                        r#"<flightdata maxaltitude="100" maxvelocity="80" maxacceleration="120" maxmach="0.23" timetoapogee="5" flighttime="20"><databranch name="Sustainer" types="Time,Altitude"><datapoint>1,1</datapoint><datapoint>2,1</datapoint></databranch></flightdata>"#,
                    ),
                ),
                Some(StoredReferenceExclusion::InconsistentResults),
            ),
            (
                stored(
                    "uptodate",
                    Some(
                        r#"<flightdata maxaltitude="100" maxvelocity="80" maxacceleration="120" maxmach="0.23" timetoapogee="5" flighttime="20"><databranch name="Sustainer" types="Time,Altitude"><datapoint>1,100</datapoint><datapoint>2,100.05</datapoint></databranch></flightdata>"#,
                    ),
                ),
                None,
            ),
            (
                stored(
                    "uptodate",
                    Some(
                        r#"<flightdata maxaltitude="100" maxvelocity="80" maxacceleration="120" maxmach="0.23" timetoapogee="5" flighttime="20"><databranch name="Sustainer" types="Time,Altitude"><datapoint>1,100</datapoint><datapoint>2,100.2</datapoint></databranch></flightdata>"#,
                    ),
                ),
                Some(StoredReferenceExclusion::InconsistentResults),
            ),
            (
                stored("outdated", Some(plausible_results_xml())),
                Some(StoredReferenceExclusion::Outdated),
            ),
            (
                stored("notsimulated", Some(plausible_results_xml())),
                Some(StoredReferenceExclusion::NotSimulated),
            ),
            (
                stored("uptodate", None),
                Some(StoredReferenceExclusion::MissingResults),
            ),
            (
                stored(
                    "uptodate",
                    Some(
                        r#"<flightdata maxaltitude="-1" maxvelocity="80" maxacceleration="120" maxmach="0.23" timetoapogee="5" flighttime="20"/>"#,
                    ),
                ),
                Some(StoredReferenceExclusion::ImpossibleSummary),
            ),
            (
                stored(
                    "uptodate",
                    Some(
                        r#"<flightdata maxaltitude="NaN" maxvelocity="80" maxacceleration="120" maxmach="0.23" timetoapogee="5" flighttime="20"/>"#,
                    ),
                ),
                Some(StoredReferenceExclusion::MissingSummary),
            ),
            (
                stored(
                    "uptodate",
                    Some(
                        r#"<flightdata maxaltitude="100" maxvelocity="80" maxacceleration="120" maxmach="0.23" timetoapogee="5" flighttime="20"><databranch name="Sustainer" types="Time,Altitude"><datapoint>2,10</datapoint><datapoint>1,20</datapoint></databranch></flightdata>"#,
                    ),
                ),
                Some(StoredReferenceExclusion::InconsistentResults),
            ),
            (
                stored(
                    "uptodate",
                    Some(
                        r#"<flightdata maxaltitude="100" maxvelocity="80" maxacceleration="120" maxmach="0.23" timetoapogee="5" flighttime="20"><databranch name="Sustainer" types="Time,Altitude"><datapoint>1,-1</datapoint><datapoint>2,20</datapoint></databranch></flightdata>"#,
                    ),
                ),
                Some(StoredReferenceExclusion::ImpossibleSummary),
            ),
        ];
        let classified = cases
            .iter()
            .filter(|(simulation, exclusion)| simulation.reference_exclusion() == *exclusion)
            .count();
        assert_eq!(classified, cases.len());
        assert_eq!(
            cases
                .iter()
                .filter(|(_, exclusion)| exclusion.is_none())
                .count(),
            2
        );
        assert_eq!(
            StoredReferenceExclusion::Outdated.reason(),
            "status-outdated"
        );
        assert_eq!(
            StoredReferenceExclusion::MissingResults.reason(),
            "missing-results"
        );
        assert_eq!(
            stored_with_provenance(None, Some("BarrowmanCalculator")).reference_exclusion(),
            Some(StoredReferenceExclusion::MissingSimulator)
        );
        assert_eq!(
            stored_with_provenance(Some("OtherSimulator"), Some("BarrowmanCalculator"))
                .reference_exclusion(),
            Some(StoredReferenceExclusion::UnsupportedSimulator)
        );
        assert_eq!(
            stored_with_provenance(Some("RK4Simulator"), None).reference_exclusion(),
            Some(StoredReferenceExclusion::MissingCalculator)
        );
        assert_eq!(
            stored_with_provenance(Some("RK4Simulator"), Some("OtherCalculator"))
                .reference_exclusion(),
            Some(StoredReferenceExclusion::UnsupportedCalculator)
        );
    }

    /// The apogee summary maps to OpenRocket's primary branch, not whichever branch happens to
    /// have the numerically closest maximum. Secondary stages may also record apogee events.
    #[test]
    fn stored_apogee_uses_the_first_apogee_branch() {
        let branches = r#"
          <databranch name="Sustainer" types="Time,Altitude">
            <event time="5" type="apogee"/><datapoint>0,0</datapoint><datapoint>5,100</datapoint>
          </databranch>
          <databranch name="Booster" types="Time,Altitude">
            <event time="4" type="apogee"/><datapoint>0,0</datapoint><datapoint>4,99.9</datapoint>
          </databranch>"#;
        let simulation = stored_with_results(&results_with_branches("100", branches));
        assert_eq!(simulation.reference_exclusion(), None);
    }

    /// A single altitude-bearing branch identifies the summary without an apogee event, but two
    /// such branches do not give enough information to identify which series owns it.
    #[test]
    fn stored_apogee_branch_requires_unambiguous_branch_evidence() {
        let single = r#"<databranch name="Sustainer" types="Time,Altitude">
          <datapoint>0,0</datapoint><datapoint>5,100</datapoint>
        </databranch>"#;
        assert_eq!(
            stored_with_results(&results_with_branches("100", single)).reference_exclusion(),
            None
        );
        let multiple = format!(
            r#"{single}<databranch name="Booster" types="Time,Altitude"><datapoint>0,0</datapoint><datapoint>5,99</datapoint></databranch>"#
        );
        assert_eq!(
            stored_with_results(&results_with_branches("100", &multiple)).reference_exclusion(),
            Some(StoredReferenceExclusion::UninspectableSeries)
        );
    }

    /// A stored maximum matches at the exact allowance boundary; just beyond it does not. The
    /// relative allowance takes over at 1 m, where it equals the fixed 1 mm allowance.
    #[test]
    fn stored_apogee_comparison_uses_the_two_sided_allowance() {
        let check = |apogee: &str, series: &str| {
            let branch = format!(
                r#"<databranch name="Sustainer" types="Time,Altitude"><datapoint>0,0</datapoint><datapoint>5,{series}</datapoint></databranch>"#
            );
            stored_with_results(&results_with_branches(apogee, &branch)).reference_exclusion()
        };
        assert_eq!(check("100", "100.1"), None);
        assert_eq!(
            check("100", "100.1000001"),
            Some(StoredReferenceExclusion::InconsistentResults)
        );
        assert_eq!(check("1", "1.001"), None);
        assert_eq!(
            check("1", "1.0010001"),
            Some(StoredReferenceExclusion::InconsistentResults)
        );
        assert_eq!(
            check("0.5", "0.501"),
            Some(StoredReferenceExclusion::InconsistentResults)
        );
        assert_eq!(check("0.5", "0.5009999"), None);
        assert_eq!(check("100", "99.9"), None);
        assert_eq!(
            check("100", "99.8999999"),
            Some(StoredReferenceExclusion::InconsistentResults)
        );
    }

    #[test]
    fn stored_times_agree_with_flight_and_apogee_summaries() {
        let branch = |last_time: &str, apogee_time: &str| {
            format!(
                r#"<databranch name="Sustainer" types="Time,Altitude"><event time="{apogee_time}" type="apogee"/><datapoint>0,0</datapoint><datapoint>{last_time},100</datapoint></databranch>"#
            )
        };
        let run = |last_time: &str, apogee_time: &str| {
            stored_with_results(&results_with_branches(
                "100",
                &branch(last_time, apogee_time),
            ))
            .reference_exclusion()
        };
        assert_eq!(run("20.0009", "5"), None);
        assert_eq!(run("20", "5.0009"), None);
        assert_eq!(
            run("20.0011", "5"),
            Some(StoredReferenceExclusion::InconsistentResults)
        );
        assert_eq!(
            run("20", "5.0011"),
            Some(StoredReferenceExclusion::InconsistentResults)
        );
    }

    #[test]
    fn non_finite_event_times_exclude_stored_results() {
        let mut simulation = stored_with_results(&results_with_branches(
            "100",
            r#"<databranch name="Sustainer" types="Time,Altitude"><event time="5" type="launch"/><datapoint>0,0</datapoint><datapoint>5,100</datapoint></databranch>"#,
        ));
        simulation.results.as_mut().unwrap().branches[0].events[0].time_s = f64::NAN;
        assert_eq!(
            simulation.reference_exclusion(),
            Some(StoredReferenceExclusion::ImpossibleSummary)
        );
    }

    #[test]
    fn fatal_events_and_events_outside_the_flight_exclude_stored_results() {
        let with_event = |time: &str, kind: &str| {
            let branch = format!(
                r#"<databranch name="Sustainer" types="Time,Altitude"><event time="{time}" type="{kind}"/><datapoint>0,0</datapoint><datapoint>5,100</datapoint></databranch>"#
            );
            stored_with_results(&results_with_branches("100", &branch)).reference_exclusion()
        };
        assert_eq!(
            with_event("6", "SIM_ABORT"),
            Some(StoredReferenceExclusion::FatalEvent)
        );
        assert_eq!(
            with_event("6", "Simulation-Abort"),
            Some(StoredReferenceExclusion::FatalEvent)
        );
        assert_eq!(
            with_event("-0.1", "launch"),
            Some(StoredReferenceExclusion::ImpossibleSummary)
        );
        assert_eq!(
            with_event("21", "simulationend"),
            Some(StoredReferenceExclusion::InconsistentResults)
        );
    }

    /// The override probes, each with how far hpr's center of mass is from OpenRocket's, in meters
    /// (hpr's station less OpenRocket's). A zero is agreement; the last two are the departure
    /// ADR-061 keeps for a mass override that covers the parts inside and states no center.
    const PRECEDENCE: [(&str, f64); 12] = [
        (
            "a centre of gravity override on a nose with a shoulder",
            0.0,
        ),
        (
            "a centre of gravity override on a transition with a fore shoulder",
            0.0,
        ),
        ("a mass override on a nose with a shoulder", 0.0),
        ("a mass override on a tube, not the part inside", 0.0),
        ("a mass override on the part inside only", 0.0),
        (
            "a centre of gravity override on a tube, not the part inside",
            0.0,
        ),
        (
            "a centre of gravity override on a tube and the part inside",
            0.0,
        ),
        ("a mass override on the stage", 0.0),
        ("both overrides on the stage", 0.0),
        ("a stage override over a part's own", 0.0),
        ("a mass override on a tube and the part inside", -0.003686),
        (
            "a mass override on a tube and the part inside, which has its own",
            -0.019690,
        ),
    ];

    /// Both overrides on one part, with flags that disagree, and the center's distance as above.
    const DISAGREEING: [(&str, f64); 2] = [
        (
            "both overrides on a tube, the centre covering the part inside and the mass not",
            0.004672,
        ),
        (
            "both overrides on a tube, the mass covering the part inside and the centre not",
            0.0,
        ),
    ];

    /// Loft lesson L51: Loft's rule for which center-of-gravity override wins came from
    /// OpenRocket's source and was unsettled by up to 133 mm. Here it is measured.
    ///
    /// On every override probe hpr's mass is OpenRocket's, so the winning mass override is the
    /// same one: a parent's override that covers its children wins over a child's own, and a
    /// stage's over everything in it. A center of gravity override is measured from the part's
    /// front, not its shoulder's, and moves the shoulder with the part. A center of gravity override
    /// alone that covers the parts inside sets the assembly's center in both programs (how each
    /// places the parts inside differs, which shows only in the inertia: see
    /// `inertia_under_an_override_departs_as_written`).
    ///
    /// Two cases are hpr's own rule, written in ADR-061 and pinned here in meters:
    ///
    /// - a mass override that covers the parts inside and states no center: OpenRocket puts the
    ///   center at the overriding part's own, leaving out the parts inside; hpr keeps the
    ///   assembly's, as its parts lay it out;
    /// - both overrides, with flags that disagree: hpr states one scope and takes the mass's, and
    ///   says so.
    #[test]
    fn override_precedence_matches_oracle() {
        let record = record();
        for (question, apart_m) in PRECEDENCE {
            let (ours, theirs, warnings) = both(probe(&record, question));
            assert!(
                relative(ours[0], theirs[0]).abs() < 1e-5,
                "{question}: mass {ours:?} {theirs:?}"
            );
            assert!(
                (ours[1] - theirs[1] - apart_m).abs() < 1e-6,
                "{question}: center {} m apart, not {apart_m}",
                ours[1] - theirs[1]
            );
            assert!(warnings.is_empty(), "{question}: {warnings:?}");
        }
        // Flags that disagree cannot be said in `hpr-design`; the mass flag decides, out loud.
        // Where the mass covers the parts inside, the center lands on OpenRocket's anyway.
        for (question, apart_m) in DISAGREEING {
            let (ours, theirs, warnings) = both(probe(&record, question));
            assert!(relative(ours[0], theirs[0]).abs() < 1e-9, "{question}");
            assert!(
                (ours[1] - theirs[1] - apart_m).abs() < 1e-6,
                "{question}: center {} m apart, not {apart_m}",
                ours[1] - theirs[1]
            );
            assert_eq!(warnings.len(), 1, "{question}: {warnings:?}");
            assert!(
                warnings[0].contains("the mass flag was taken"),
                "{warnings:?}"
            );
        }
    }

    /// Stages whose mass override doesn't cover their parts, or whose center of gravity override
    /// doesn't, with no override that covers them: by a flag of `false`, by none written, and by
    /// the single older flag; on one stage and on a rocket of two; over a part with an override of
    /// its own; a mass of nothing; a center ahead of the tip; and both overrides with only one
    /// flag written, `false`. One is the rocket of two stages with no override at all: what the
    /// two tools weigh before any of this applies.
    const STAGE_ADDS: [&str; 19] = [
        "a mass override on the stage, not its parts",
        "a centre of gravity override on the stage, not its parts",
        "both overrides on the stage, not its parts",
        "a mass override on the stage with no flag",
        "both overrides on the stage with no flag",
        "a center of gravity override on the stage with no flag",
        "a mass override on the stage, not its parts, over a part's own",
        "both overrides on the stage, not its parts, over a part's own",
        "a mass override of nothing on the stage, not its parts",
        "both overrides on the stage, not its parts, the center ahead of the tip",
        "both overrides on the stage, only the mass flag written, false",
        "both overrides on the stage, only the center flag written, false",
        "the old flag, false, on a stage's mass override, schema 1.4",
        "the old flag, false, on both of a stage's overrides, schema 1.4",
        "two stages with no override",
        "a lower stage's mass override, not its parts",
        "a lower stage's overrides, not its parts",
        "an upper stage's mass override, not its parts, above another stage",
        "two stages' overrides, not their parts",
    ];

    /// Stages with an override that covers their parts, held to OpenRocket 24.12's mass, center
    /// and both inertias: a center of gravity override alone, a mass override alone, both, a mass
    /// override alone over a part's own, a center beside a mass override that doesn't cover the
    /// parts, a mass override beside a center of gravity override that doesn't, and the two
    /// pairings with only one flag written, `true`.
    const STAGE_WHOLE: [&str; 8] = [
        "a center of gravity override on the stage",
        "a mass override on the stage",
        "both overrides on the stage",
        "a stage override over a part's own",
        "a mass override on the stage, not its parts, and a center that covers them",
        "both overrides on the stage, only the center flag written, true",
        "both overrides on the stage, only the mass flag written, true",
        "a mass override that covers the stage's parts and a center that doesn't",
    ];

    /// The same overrides on the lower of two stages, with how far hpr's roll and pitch inertias
    /// are from OpenRocket's (relative): the rocket's inertias, which OpenRocket sums in a way no
    /// stage that keeps its parts in place gives (ADR-340, and
    /// `openrockets_lower_stage_sum_is_below_its_parts_in_place`).
    const STAGE_WHOLE_BELOW: [(&str, [f64; 2]); 2] = [
        (
            "a lower stage's mass override, not its parts, and a center that covers them",
            [0.0, 0.0495],
        ),
        (
            "a lower stage's mass override that covers its parts and a center that doesn't",
            [0.0, 0.0333],
        ),
    ];

    /// Where a stage's override covers its parts, HPR Sim leaves the parts where the design puts
    /// them ([`hpr_design::StageOverrideRule::PartsInPlace`], ADR-340), as OpenRocket 24.12
    /// does: the stage's inertia is its parts' about the stage's center, and the mass an override
    /// adds sits at that center. Its mass, center and inertias are OpenRocket's, and nothing is
    /// warned of:
    ///
    /// - A mass override that doesn't cover the parts, beside a center of gravity override that
    ///   does: the mass is added to the parts, at the override's center.
    /// - A mass override that covers the parts, beside a center of gravity override that doesn't:
    ///   OpenRocket weighs it exactly as it does both covering them (the first assertion below),
    ///   and so does HPR Sim.
    ///
    /// On the lower of two stages the mass and the center are OpenRocket's, and the inertias are
    /// pinned ([`STAGE_WHOLE_BELOW`]).
    #[test]
    fn a_stage_override_covering_its_parts_beside_one_that_does_not() {
        let record = record();
        let structure = |question: &str| both(probe(&record, question)).1;
        assert_eq!(
            structure("a mass override that covers the stage's parts and a center that doesn't"),
            structure("both overrides on the stage")
        );
        // A flag that isn't written reads as `false` beside one that is: OpenRocket weighs each
        // of these four exactly as it does a pairing with both flags written, the missing one
        // `false` (a mass that covers the parts weighs the same whatever the center's flag says,
        // the assertion above).
        for (one_flag, both_flags) in [
            (
                "both overrides on the stage, only the mass flag written, true",
                "both overrides on the stage",
            ),
            (
                "both overrides on the stage, only the center flag written, true",
                "a mass override on the stage, not its parts, and a center that covers them",
            ),
            (
                "both overrides on the stage, only the mass flag written, false",
                "both overrides on the stage, not its parts",
            ),
            (
                "both overrides on the stage, only the center flag written, false",
                "both overrides on the stage, not its parts",
            ),
        ] {
            assert_eq!(structure(one_flag), structure(both_flags), "{one_flag}");
        }
        // The probes can tell the two rules apart: on each, the stage's parts moved whole, or
        // their inertia scaled with a mass that covers them, is more than 10% from OpenRocket's
        // inertia across the axis.
        for question in STAGE_WHOLE {
            let (layout, warnings) = hpr(probe(&record, question));
            assert!(warnings.is_empty(), "{question}: {warnings:?}");
            let (ours, theirs, _) = both(probe(&record, question));
            assert!(
                relative(ours[0], theirs[0]).abs() < 5e-7,
                "{question}: mass {ours:?} {theirs:?}"
            );
            assert!(
                (ours[1] - theirs[1]).abs() < 2e-7,
                "{question}: center {ours:?} {theirs:?}"
            );
            for k in [2, 3] {
                assert!(
                    relative(ours[k], theirs[k]).abs() < 3e-6,
                    "{question}: inertia {k} {ours:?} {theirs:?}"
                );
            }
            let rescaled = rescaled_pitch(&record, question, &layout);
            assert!(
                relative(rescaled, theirs[3]).abs() > 0.10,
                "{question}: {rescaled} against {}",
                theirs[3]
            );
        }
        for (question, pinned) in STAGE_WHOLE_BELOW {
            let (ours, theirs, warnings) = both(probe(&record, question));
            assert!(warnings.is_empty(), "{question}: {warnings:?}");
            assert!(
                relative(ours[0], theirs[0]).abs() < 5e-7,
                "{question}: mass {ours:?} {theirs:?}"
            );
            assert!(
                (ours[1] - theirs[1]).abs() < 2e-7,
                "{question}: center {ours:?} {theirs:?}"
            );
            let found = [2, 3].map(|k| (relative(ours[k], theirs[k]) * 1e4).round() / 1e4);
            assert_eq!(found, pinned, "{question}");
            assert!(
                relative(ours[2], theirs[2]).abs() < 3e-6,
                "{question}: roll {ours:?} {theirs:?}"
            );
        }
    }

    /// The pitch inertia `layout` would have under the rule `hpr-design` gives a stage by default
    /// ([`hpr_design::StageOverrideRule::Rescaled`]): the same design read from `question`'s
    /// document, its one stage's rule switched.
    fn rescaled_pitch(record: &Value, question: &str, layout: &Layout) -> f64 {
        let document = probe(record, question)["document"]
            .as_str()
            .expect("the probe's document");
        let read = ork::read(document.as_bytes()).expect("a probe reads");
        let mut design = ork::rocket(&read.value.document).value;
        let mut switched = 0;
        for stage in &mut design.stages {
            if !stage.override_rule.is_rescaled() {
                stage.override_rule = hpr_design::StageOverrideRule::Rescaled;
                switched += 1;
            }
        }
        assert_eq!(switched, 1, "{question}");
        let rescaled = design.layout().expect("a probe lays out").structure;
        assert_eq!(rescaled.mass_kg, layout.structure.mass_kg, "{question}");
        let i = rescaled.inertia_kg_m2;
        (i.x_axis.x + i.y_axis.y) / 2.0
    }

    /// Why the lower-stage probes keep a difference. OpenRocket 24.12's inertia across the axis
    /// on each is, to 1e-12, the sum about the rocket's center `X` of every part at its own place
    /// and the stage's override mass `m_o` (2 kg) as a point at the stage's stated center `c`:
    /// `I = Σ (I_i + m_i (x_i − X)²) + m_o (c − X)²`. No stage that keeps its parts where the
    /// design puts them gives that:
    ///
    /// - Read as the lower stage's own inertia about its stated center `c`, the sum is less than
    ///   the stage's tube alone has about `c`. A stage that keeps the tube in place has at least
    ///   that, whatever the rest of its mass does; HPR Sim's rule gives exactly that.
    /// - Under a center that covers the parts beside an added mass, it is less even than the
    ///   tube has about the tube's own center: no body that holds the tube has it.
    /// - Under a mass that covers the parts, `m_o` is the whole stage's mass, so the lower tube is
    ///   counted twice: the sum carries more mass than the rocket weighs.
    ///
    /// On one stage `X = c` and the sum is the parts' inertia about `c`, which is HPR Sim's rule.
    #[test]
    fn openrockets_lower_stage_sum_is_below_its_parts_in_place() {
        let record = record();
        let structure = |question: &str| {
            let or = &probe(&record, question)["structure"];
            ["mass_kg", "cm_x_m", "iyy"].map(|key| or[key].as_f64().expect("a number"))
        };
        // The upper stage alone, from the one-stage probe whose 2 kg sits at its parts' center,
        // and the lower stage's tube, from the two stages with no override.
        let [added_kg, upper_m, upper_i] = structure("a mass override on the stage, not its parts");
        let upper_kg = added_kg - 2.0;
        let [both_kg, both_m, both_i] = structure("two stages with no override");
        let tube_kg = both_kg - upper_kg;
        let tube_m = (both_kg * both_m - upper_kg * upper_m) / tube_kg;
        let tube_i = both_i
            - upper_i
            - upper_kg * (upper_m - both_m).powi(2)
            - tube_kg * (tube_m - both_m).powi(2);
        assert!((tube_m - 1.05).abs() < 1e-9, "{tube_m}");
        // The lower stage starts 0.8 m aft of the tip, and its center override is 0.4 m.
        let center_m = 1.2;
        for (question, _) in STAGE_WHOLE_BELOW {
            let [kg, at_m, inertia] = structure(question);
            let sum = upper_i
                + upper_kg * (upper_m - at_m).powi(2)
                + tube_i
                + tube_kg * (tube_m - at_m).powi(2)
                + 2.0 * (center_m - at_m).powi(2);
            assert!(
                relative(sum, inertia).abs() < 1e-12,
                "{question}: {sum} {inertia}"
            );
            // The rocket's center is the stated one's: the stage weighs `kg − upper_kg` at 1.2 m.
            let stage_kg = kg - upper_kg;
            assert!(
                ((kg * at_m - upper_kg * upper_m) / stage_kg - center_m).abs() < 1e-9,
                "{question}"
            );
            // The lower stage's own inertia about its stated center, read from OpenRocket's.
            let rigid = inertia
                - upper_i
                - upper_kg * (upper_m - at_m).powi(2)
                - stage_kg * (center_m - at_m).powi(2);
            // What its tube alone has about that center, in place: the least a stage that keeps
            // it there can have, and HPR Sim's figure (0.0137 kg·m², against 0.0038 and 0.0070).
            let in_place = tube_i + tube_kg * (tube_m - center_m).powi(2);
            assert!(
                rigid < 0.6 * in_place,
                "{question}: {rigid} against {in_place}"
            );
            if (stage_kg - 2.0).abs() < 1e-12 {
                // The mass covers the parts: the sum holds the tube and 2 kg in a 2 kg stage.
                assert!(tube_kg + 2.0 > stage_kg + 0.3, "{question}: {tube_kg}");
            } else {
                assert!(
                    (stage_kg - tube_kg - 2.0).abs() < 1e-12,
                    "{question}: {stage_kg}"
                );
                assert!(rigid < 0.6 * tube_i, "{question}: {rigid} against {tube_i}");
            }
        }
    }

    /// OpenRocket 24.12 adds a stage's mass override that doesn't cover the stage's parts to what
    /// the parts weigh, whether its flag is `false` or not written: as a point at the center of
    /// that stage's own parts, or, beside a center of gravity override that doesn't cover the
    /// parts either, at that override's station from the stage's forward end. A center of gravity
    /// override alone that doesn't cover the parts changes nothing. HPR Sim reads each the same
    /// way ([`hpr_design::AddedMass`], ADR-335), so the mass, the center and both inertias are
    /// OpenRocket's, and nothing is warned of: the design flies.
    #[test]
    fn a_stage_override_not_covering_its_parts_adds_to_them() {
        let record = record();
        for question in STAGE_ADDS {
            let (ours, theirs, warnings) = both(probe(&record, question));
            assert!(warnings.is_empty(), "{question}: {warnings:?}");
            assert!(
                relative(ours[0], theirs[0]).abs() < 5e-7,
                "{question}: mass {ours:?} {theirs:?}"
            );
            assert!(
                (ours[1] - theirs[1]).abs() < 2e-7,
                "{question}: center {ours:?} {theirs:?}"
            );
            for k in [2, 3] {
                assert!(
                    relative(ours[k], theirs[k]).abs() < 3e-6,
                    "{question}: inertia {ours:?} {theirs:?}"
                );
            }
        }
        // What OpenRocket adds is the override's 2 kg, and the 1 kg of the lower stage's beside it.
        let structure = |question: &str| both(probe(&record, question)).1;
        let parts = structure("a center of gravity override on the stage with no flag");
        let added = structure("a mass override on the stage, not its parts");
        assert!((added[0] - parts[0] - 2.0).abs() < 1e-12, "{added:?}");
        // With no center stated the mass sits at the parts' center, and moves nothing.
        assert_eq!(added[1..], parts[1..]);
        let two = structure("two stages with no override");
        let both_add = structure("two stages' overrides, not their parts");
        assert!((both_add[0] - two[0] - 3.0).abs() < 1e-12, "{both_add:?}");
    }

    /// A stage of a nose and a tube with no wall, which weigh nothing, under a 2 kg mass override
    /// that doesn't cover them.
    const STAGE_ADDS_TO_NOTHING: &str =
        "a mass override on a stage of parts that weigh nothing, not its parts";

    /// Parts that weigh nothing have no center of mass for an added mass to sit at. OpenRocket
    /// 24.12 weighs the stage at the override's 2 kg and reports its center at a station of zero,
    /// the tip. One probe doesn't say whether that is the stage's forward end or a number left
    /// unset, so HPR Sim doesn't take it as a rule: the layout refuses the design, naming why.
    #[test]
    fn a_stages_added_mass_on_parts_that_weigh_nothing_is_refused() {
        let record = record();
        let probe = probe(&record, STAGE_ADDS_TO_NOTHING);
        let theirs = &probe["structure"];
        assert_eq!(theirs["mass_kg"], 2.0);
        assert_eq!(theirs["cm_x_m"], 0.0);
        let document = probe["document"].as_str().expect("the probe's document");
        let read = ork::read(document.as_bytes()).expect("a probe reads");
        let spine = ork::rocket(&read.value.document);
        assert!(spine.warnings.is_empty(), "{:?}", spine.warnings);
        let refused = spine.value.layout().expect_err("no center to sit at");
        let hpr_design::DesignError::InComponent { id, source } = &refused else {
            panic!("{refused:?}");
        };
        assert_eq!(id, &spine.value.stages[0].id);
        assert!(
            matches!(
                **source,
                hpr_design::DesignError::Domain { what, value }
                    if what == "added mass with no station, on parts that weigh nothing (kg)"
                        && value == 2.0
            ),
            "{refused:?}"
        );
    }

    /// `openrocket-added-mass-placement.json`, held to the scripts that wrote it.
    fn placement_record() -> Value {
        let text =
            include_str!("../../../validation/fixtures/ork/openrocket-added-mass-placement.json");
        let record: Value = serde_json::from_str(text).expect("the committed record is JSON");
        assert_eq!(record["openrocket"], "24.12");
        for (name, bytes) in [
            (
                "added_mass_placement.py",
                include_bytes!("../../../validation/oracles/openrocket/added_mass_placement.py")
                    .as_slice(),
            ),
            (
                "pod_probes.py",
                include_bytes!("../../../validation/oracles/openrocket/pod_probes.py").as_slice(),
            ),
            (
                "conventions.py",
                include_bytes!("../../../validation/oracles/openrocket/conventions.py").as_slice(),
            ),
            (
                "events.py",
                include_bytes!("../../../validation/oracles/openrocket/events.py").as_slice(),
            ),
            (
                "automatic_radius.py",
                include_bytes!("../../../validation/oracles/openrocket/automatic_radius.py")
                    .as_slice(),
            ),
        ] {
            assert_eq!(
                record["inputs_sha256"][name],
                crate::real_flight::sha256_hex(bytes).as_str(),
                "{name} changed since the record was written: rerun it"
            );
        }
        record
    }

    /// One body as a placement probe weighs it: mass (kg), the center's station aft of the tip
    /// and its distance off the axis (m), and the inertias about the axis and across it (kg·m²).
    type Body = [f64; 5];

    /// One of OpenRocket's bodies in a placement probe's record.
    fn their_body(or: &Value) -> Body {
        let number = |key: &str| or[key].as_f64().expect("a number");
        [
            number("mass_kg"),
            number("cm_x_m"),
            number("cm_y_m").hypot(number("cm_z_m")),
            number("ixx"),
            (number("iyy") + number("izz")) / 2.0,
        ]
    }

    /// One of hpr's bodies. OpenRocket gives one inertia across the axis, the one about its y
    /// axis, as both `iyy` and `izz`. A probe's one booster hangs off the axis along that
    /// axis, so how far off it is adds nothing to OpenRocket's figure. hpr's inertia about the
    /// body axis the booster lies along has no such term either: it is the smaller of the two
    /// across the axis. A probe's body centered on the axis is the same all the way round it
    /// (three boosters, three fins), so its two are equal, which this holds: taking the
    /// smaller hides nothing there.
    fn our_body(mass: &hpr_design::MassProperties) -> Body {
        let i = mass.inertia_kg_m2;
        if mass.cg_m.x.hypot(mass.cg_m.y) < 1e-12 {
            assert!(
                (i.x_axis.x - i.y_axis.y).abs() <= 1e-10 * i.x_axis.x.abs(),
                "a body on the axis, unequal across it: {i:?}"
            );
        }
        [
            mass.mass_kg,
            -mass.cg_m.z,
            mass.cg_m.x.hypot(mass.cg_m.y),
            i.z_axis.z,
            i.x_axis.x.min(i.y_axis.y),
        ]
    }

    /// A placement probe as each tool weighs it: the rocket, then each stage alone.
    struct Placement {
        rocket: Body,
        alone: [Body; 2],
    }

    /// hpr's design of a placement probe, read with no warning.
    fn placement_design(record: &Value, question: &str) -> hpr_design::Rocket {
        let document = probe(record, question)["document"]
            .as_str()
            .expect("the probe's document");
        let read = ork::read(document.as_bytes()).expect("a probe reads");
        let spine = ork::rocket(&read.value.document);
        assert!(
            spine.warnings.is_empty(),
            "{question}: {:?}",
            spine.warnings
        );
        spine.value
    }

    fn our_placement(layout: &Layout) -> Placement {
        assert_eq!(layout.stages.len(), 2);
        Placement {
            rocket: our_body(&layout.structure),
            alone: [0, 1].map(|k| our_body(&layout.stages[k].mass)),
        }
    }

    /// hpr's and OpenRocket's weighing of a placement probe hpr lays out.
    fn placements(record: &Value, question: &str) -> (Placement, Placement) {
        let layout = placement_design(record, question)
            .layout()
            .unwrap_or_else(|e| panic!("{question}: {e}"));
        (our_placement(&layout), their_placement(record, question))
    }

    fn their_placement(record: &Value, question: &str) -> Placement {
        let probe = probe(record, question);
        Placement {
            rocket: their_body(&probe["structure"]),
            alone: [0, 1].map(|k| their_body(&probe["alone"][k])),
        }
    }

    /// The mass within 5 parts in 10 million, and the center within 0.2 µm along the axis and
    /// off it: the bounds the stage probes above hold.
    fn same_mass_and_center(ours: &Body, theirs: &Body, what: &str) {
        assert!(
            relative(ours[0], theirs[0]).abs() < 5e-7,
            "{what}: mass {ours:?} {theirs:?}"
        );
        for k in [1, 2] {
            assert!(
                (ours[k] - theirs[k]).abs() < 2e-7,
                "{what}: center {ours:?} {theirs:?}"
            );
        }
    }

    /// Both inertias within 3 parts in a million.
    fn same_inertias(ours: &Body, theirs: &Body, what: &str) {
        for k in [3, 4] {
            assert!(
                relative(ours[k], theirs[k]).abs() < 3e-6,
                "{what}: inertia {ours:?} {theirs:?}"
            );
        }
    }

    /// What an override adds to both inertias, against the same probe with none, within 5
    /// parts in 10 million of what it adds in OpenRocket, or within 1e-9 kg·m² where it adds
    /// less than 0.002 kg·m². The probes' airframe has fins, whose inertia hpr and OpenRocket
    /// don't weigh alike (`hpr_s_own_fin_roll_departs_as_pinned`), so the airframe's inertias
    /// are held by what is added to them.
    ///
    /// The probes with pods and with a motor aboard hold 1e-9 kg·m² flat, each in its own
    /// test, on overrides that add 0.00071 kg·m² and less
    /// (`a_stages_added_mass_sits_among_its_pods_and_level_with_their_center`,
    /// `a_motor_aboard_does_not_move_a_stages_added_mass`). A 2 kg mass on boosters adds more
    /// than 0.018 kg·m², and the flat bound doesn't hold there
    /// (`a_parallel_stages_override_not_covering_its_parts_adds_to_them` pins by how much). What
    /// a point adds is its mass times a distance squared, and the two tools' masses agree
    /// within 5 parts in 10 million (`same_mass_and_center`), so that share of what is added is
    /// the bound, with the flat one as its floor (ADR-341 decision 3).
    fn adds_the_same_inertias(ours: [&Body; 2], theirs: [&Body; 2], what: &str) {
        for k in [3, 4] {
            let (ours_adds, theirs_adds) = (ours[0][k] - ours[1][k], theirs[0][k] - theirs[1][k]);
            assert!(
                (ours_adds - theirs_adds).abs() < (5e-7 * theirs_adds.abs()).max(1e-9),
                "{what}: inertia {k} gains {ours_adds:e}, OpenRocket's {theirs_adds:e}"
            );
        }
    }

    /// The two parallel stages `added_mass_placement.py` asks about: how it names each, and how
    /// far off the axis the boosters' center is.
    const BOOSTERS: [(&str, f64); 2] = [("three boosters", 0.0), ("one booster", 0.052)];

    /// A parallel stage's overrides that don't cover its parts and sit beside none that does.
    const ADDS_TO_THE_BOOSTERS: [&str; 2] = [
        "a mass override on the parallel stage, not its parts",
        "both overrides on the parallel stage, not its parts",
    ];
    /// The same two with no flag written, asked with three boosters.
    const ADDS_WITH_NO_FLAG: [(&str, &str); 2] = [
        (
            "three boosters and a mass override on the parallel stage with no flag",
            "three boosters and a mass override on the parallel stage, not its parts",
        ),
        (
            "three boosters and both overrides on the parallel stage with no flag",
            "three boosters and both overrides on the parallel stage, not its parts",
        ),
    ];
    /// A parallel stage's added mass beside a center that covers its parts. The numbers are
    /// what the whole rocket's inertia gains in HPR Sim less what it gains in OpenRocket, as a
    /// share of OpenRocket's inertia: across the axis with three boosters and with one, then
    /// about the axis with one (with three, the two gain the same).
    const ADDS_BESIDE_A_COVERING_CENTER: (&str, [f64; 2], f64) = (
        "a mass override on the parallel stage, not its parts, and a center that covers them",
        [-0.006_289, -0.002_172],
        0.0,
    );
    /// A parallel stage's overrides with no added mass, where one covers its parts, and the
    /// same shares under each.
    const COVERS_THE_BOOSTERS: [(&str, [f64; 2], f64); 4] = [
        (
            "a mass override on the parallel stage",
            [-0.002_091, -0.000_703],
            -0.001_025,
        ),
        (
            "both overrides on the parallel stage",
            [-0.007_879, -0.002_676],
            -0.001_025,
        ),
        (
            "a mass override that covers the parallel stage's parts and a center that doesn't",
            [-0.007_879, -0.002_676],
            -0.001_025,
        ),
        (
            "a center of gravity override on the parallel stage",
            [-0.046_730, -0.018_921],
            0.0,
        ),
    ];
    const A_CENTER_ALONE_NOT_COVERING: &str =
        "a center of gravity override on the parallel stage, not its parts";

    /// A parallel stage's mass override that doesn't cover its parts adds to them, as an axial
    /// stage's does (ADR-341, M2.3d10). On OpenRocket 24.12's probes the 2 kg is added once to
    /// the set of boosters, not to each. With no center stated it sits at the boosters' center
    /// and leaves the parallel stage's center and inertias the boosters' own. With a center
    /// override that doesn't cover the parts either, it sits at that station, measured from the
    /// parallel stage's forward end, as far off the axis as the boosters' center is: one
    /// booster's center is 52 mm off, and stays there. The stage the boosters hang on is as it
    /// was. A flag not written reads as `false`.
    ///
    /// HPR Sim reads each with no warning. The parallel stage alone has OpenRocket's mass,
    /// center and both inertias; the stage it hangs on, and the whole rocket, have OpenRocket's
    /// mass and center, and the override adds what it adds in OpenRocket to both of the
    /// rocket's inertias.
    #[test]
    fn a_parallel_stages_override_not_covering_its_parts_adds_to_them() {
        let record = placement_record();
        for (boosters, off_axis_m) in BOOSTERS {
            let none = format!("{boosters} and no override");
            let (bare_ours, bare_theirs) = placements(&record, &none);
            assert!((bare_theirs.alone[1][2] - off_axis_m).abs() < 1e-12);
            same_mass_and_center(&bare_ours.rocket, &bare_theirs.rocket, &none);
            same_mass_and_center(&bare_ours.alone[0], &bare_theirs.alone[0], &none);
            same_mass_and_center(&bare_ours.alone[1], &bare_theirs.alone[1], &none);
            same_inertias(&bare_ours.alone[1], &bare_theirs.alone[1], &none);

            for (k, question) in ADDS_TO_THE_BOOSTERS.into_iter().enumerate() {
                let question = format!("{boosters} and {question}");
                let (ours, theirs) = placements(&record, &question);

                // What OpenRocket does: 2 kg more, once; the boosters' center kept with no
                // station, and moved toward the station with one, along the axis only.
                let [stage, bare] = [theirs.alone[1], bare_theirs.alone[1]];
                assert!((stage[0] - bare[0] - 2.0).abs() < 1e-12, "{question}");
                assert!((stage[2] - bare[2]).abs() < 1e-12, "{question}");
                if k == 0 {
                    assert!((stage[1] - bare[1]).abs() < 1e-12, "{question}");
                    assert_eq!([stage[3], stage[4]], [bare[3], bare[4]], "{question}");
                } else {
                    // The parallel stage's forward end is 0.45 m aft of the tip (a nose of
                    // 0.2 m and 0.25 m down the tube), so its 0.1 m station is 0.55 m aft.
                    let want = (bare[0] * bare[1] + 2.0 * 0.55) / (bare[0] + 2.0);
                    assert!((stage[1] - want).abs() < 1e-12, "{question}: {stage:?}");
                    assert!(bare[1] - stage[1] > 0.06, "{question}: {stage:?}");
                }
                assert_eq!(theirs.alone[0], bare_theirs.alone[0], "{question}");

                // HPR Sim's is the same.
                same_mass_and_center(&ours.alone[1], &theirs.alone[1], &question);
                same_inertias(&ours.alone[1], &theirs.alone[1], &question);
                assert_eq!(ours.alone[0], bare_ours.alone[0], "{question}");
                same_mass_and_center(&ours.rocket, &theirs.rocket, &question);
                // The bound below can tell: the override adds 9e-3 kg·m² and more across the
                // axis.
                assert!(
                    theirs.rocket[4] - bare_theirs.rocket[4] > 9e-3,
                    "{question}"
                );
                adds_the_same_inertias(
                    [&ours.rocket, &bare_ours.rocket],
                    [&theirs.rocket, &bare_theirs.rocket],
                    &question,
                );
                // The flat 1e-9 kg·m² of the probes with pods doesn't hold on the mass alone,
                // which adds 0.018 kg·m² and more: the two differ by 1.4e-9 and 1.5e-9 there,
                // under 8 parts in 100 million of what is added.
                if k == 0 {
                    let adds = |body: &Placement, bare: &Placement| body.rocket[4] - bare.rocket[4];
                    let (ours_adds, theirs_adds) =
                        (adds(&ours, &bare_ours), adds(&theirs, &bare_theirs));
                    let apart = (ours_adds - theirs_adds).abs();
                    assert!(theirs_adds > 0.018, "{question}: {theirs_adds}");
                    assert!(apart > 1.3e-9 && apart < 1.6e-9, "{question}: {apart:e}");
                    assert!(apart < 8e-8 * theirs_adds, "{question}: {apart:e}");
                }
            }
        }
        for (unflagged, flagged) in ADDS_WITH_NO_FLAG {
            let (ours, theirs) = placements(&record, unflagged);
            let (flagged_ours, flagged_theirs) = placements(&record, flagged);
            assert_eq!(theirs.rocket, flagged_theirs.rocket, "{unflagged}");
            assert_eq!(theirs.alone, flagged_theirs.alone, "{unflagged}");
            assert_eq!(ours.rocket, flagged_ours.rocket, "{unflagged}");
            assert_eq!(ours.alone, flagged_ours.alone, "{unflagged}");
        }
    }

    /// The parallel stage of a placement probe laid out under `hpr-design`'s default rule,
    /// which rescales and moves a stage as one body: its inertia across the axis.
    fn rescaled_boosters(record: &Value, question: &str) -> f64 {
        let mut design = placement_design(record, question);
        assert_eq!(
            design.stages[1].override_rule,
            hpr_design::StageOverrideRule::PartsInPlace,
            "{question}"
        );
        design.stages[1].override_rule = hpr_design::StageOverrideRule::Rescaled;
        let layout = design
            .layout()
            .expect("the probe lays out under either rule");
        our_body(&layout.stages[1].mass)[4]
    }

    /// A parallel stage's override that covers its parts leaves them in place, as an axial
    /// stage's does (ADR-340, extended to a parallel stage by ADR-341). On OpenRocket 24.12's
    /// probes the parallel stage alone weighs what a covering mass says, balances where a
    /// covering center says, and has its boosters' inertia about that center: under a mass
    /// alone the boosters' own, under a center their own and their mass times the square of
    /// how far the center moved. An added mass beside a covering center sits at that center
    /// and adds none. A center alone that doesn't cover the parts changes nothing.
    ///
    /// HPR Sim reads each with no warning and gives the parallel stage the parts-in-place rule.
    /// The parallel stage alone has OpenRocket's mass, center and both inertias, where the
    /// default rule's inertia across the axis is more than a third off. The whole rocket has
    /// OpenRocket's mass and center.
    ///
    /// The rocket's inertia across the axis is not OpenRocket's on these probes, and each
    /// shortfall is pinned: from 0.070% to 4.673% of OpenRocket's. OpenRocket sums each booster
    /// about the rocket's center from where the design puts it, with its own mass, and adds a
    /// point at the stage's stated center: the whole stated mass under a mass that covers the
    /// boosters, and what the stage weighs more than they do otherwise. It takes the rocket's
    /// center from the stage as overridden. A stage weighed as one body can't give that sum
    /// and OpenRocket's inertia for the stage alone
    /// (`openrockets_sum_with_a_parallel_stages_covering_center_is_no_bodys`). About the axis
    /// the rocket gains what OpenRocket's does, but for one booster under a mass that covers
    /// it: OpenRocket's sum there counts the booster's own mass beside the stated one, and HPR
    /// Sim's is 0.103% short, pinned.
    #[test]
    fn a_parallel_stages_override_covering_its_parts_leaves_them_in_place() {
        let record = placement_record();
        for (n, (boosters, _)) in BOOSTERS.into_iter().enumerate() {
            let none = format!("{boosters} and no override");
            let (bare_ours, bare_theirs) = placements(&record, &none);

            let alone = format!("{boosters} and {A_CENTER_ALONE_NOT_COVERING}");
            let (ours, theirs) = placements(&record, &alone);
            assert_eq!(theirs.rocket, bare_theirs.rocket, "{alone}");
            assert_eq!(theirs.alone, bare_theirs.alone, "{alone}");
            assert_eq!(ours.rocket, bare_ours.rocket, "{alone}");
            assert_eq!(ours.alone, bare_ours.alone, "{alone}");

            let covering =
                std::iter::once(ADDS_BESIDE_A_COVERING_CENTER).chain(COVERS_THE_BOOSTERS);
            for (question, across, about_with_one) in covering {
                let question = format!("{boosters} and {question}");
                let (ours, theirs) = placements(&record, &question);

                // What OpenRocket does to the parallel stage alone.
                let [stage, bare] = [theirs.alone[1], bare_theirs.alone[1]];
                assert_eq!(stage[3], bare[3], "{question}");
                let moved = stage[1] - bare[1];
                let in_place = bare[4] + bare[0] * moved * moved;
                assert!(
                    relative(stage[4], in_place).abs() < 1e-12,
                    "{question}: {stage:?} against {in_place}"
                );
                assert_eq!(theirs.alone[0], bare_theirs.alone[0], "{question}");

                // HPR Sim's parallel stage is the same, and its default rule's is not.
                same_mass_and_center(&ours.alone[1], &theirs.alone[1], &question);
                same_inertias(&ours.alone[1], &theirs.alone[1], &question);
                let rescaled = rescaled_boosters(&record, &question);
                assert!(
                    relative(rescaled, stage[4]).abs() > 0.37,
                    "{question}: {rescaled} against {stage:?}"
                );
                assert_eq!(ours.alone[0], bare_ours.alone[0], "{question}");

                // The whole rocket: mass, center, and what the override adds about the axis.
                same_mass_and_center(&ours.rocket, &theirs.rocket, &question);
                let roll = (ours.rocket[3] - bare_ours.rocket[3])
                    - (theirs.rocket[3] - bare_theirs.rocket[3]);
                if n == 0 || about_with_one == 0.0 {
                    assert!(
                        roll.abs() < 1e-9,
                        "{question}: roll gains differ by {roll:e}"
                    );
                } else {
                    let short = roll / theirs.rocket[3];
                    assert!(
                        (short - about_with_one).abs() < 5e-6,
                        "{question}: about the axis {short} against {about_with_one}"
                    );
                }
                // Across the axis, pinned: what the override adds short of OpenRocket's, as a
                // share of OpenRocket's inertia.
                let short = ((ours.rocket[4] - bare_ours.rocket[4])
                    - (theirs.rocket[4] - bare_theirs.rocket[4]))
                    / theirs.rocket[4];
                assert!(
                    (short - across[n]).abs() < 5e-6,
                    "{question}: across the axis {short} against {}",
                    across[n]
                );
            }
        }
    }

    /// Why no stage weighed as one body gives OpenRocket 24.12's inertia across the axis beside
    /// a parallel stage whose center override covers its parts. From OpenRocket's own records,
    /// with three boosters: its figure for the rocket is the stage the boosters hang on about
    /// the rocket's center, the boosters about that center from where the design puts them,
    /// 0.62 m aft of the tip, and the 2 kg added mass as a point at the stated center, 0.55 m
    /// aft. The rocket's center, though, is taken with the boosters' mass at 0.55 m. A body's
    /// inertia about a point goes with where its mass is, so the stage as OpenRocket weighs it
    /// alone, taken as one body, can't give that sum. The sum
    /// is more than that body's by `2 m (x − c)(c − X)`, with the boosters' mass `m`, their
    /// center `x`, the stated center `c` and the rocket's center `X`: the shortfall the test
    /// above pins. Closing it means composing the inertia at the rocket's level, as M2.3d14
    /// plans (ADR-341).
    ///
    /// The second half holds the same sum on all ten probes whose override covers the boosters.
    /// Under a mass that covers them, OpenRocket's point is the whole stated mass, beside the
    /// boosters' own: their mass is counted twice, which is why those rows fall short even
    /// where the center doesn't move.
    #[test]
    fn openrockets_sum_with_a_parallel_stages_covering_center_is_no_bodys() {
        let record = placement_record();
        let bare = their_placement(&record, "three boosters and no override");
        let question = format!("three boosters and {}", ADDS_BESIDE_A_COVERING_CENTER.0);
        let theirs = their_placement(&record, &question);
        let [core, boosters] = bare.alone;
        let (at, center) = (theirs.rocket[1], 0.55);
        assert!((theirs.alone[1][1] - center).abs() < 1e-12);
        let about = |body: &Body| body[4] + body[0] * (body[1] - at).powi(2);
        let sum = about(&core) + about(&boosters) + 2.0 * (center - at).powi(2);
        assert!(
            relative(sum, theirs.rocket[4]).abs() < 1e-12,
            "{sum} against {:?}",
            theirs.rocket
        );
        // One body: the parallel stage as OpenRocket weighs it alone, about the same center.
        let body = about(&core) + about(&theirs.alone[1]);
        let more = 2.0 * boosters[0] * (boosters[1] - center) * (center - at);
        assert!((sum - body - more).abs() < 1e-12, "{sum} {body} {more}");
        assert!(
            (more / theirs.rocket[4] + ADDS_BESIDE_A_COVERING_CENTER.1[0]).abs() < 5e-6,
            "{more} of {:?}",
            theirs.rocket
        );

        // About the axis, with one booster under a mass that covers it, the same sum holds: the
        // stage the booster hangs on, the booster where the design puts it with its own mass,
        // and the stated mass as a point at the stage's center, each as far from the rocket's
        // center as it is off the axis. One body leaves the booster's own mass out.
        for (question, _, about_with_one) in COVERS_THE_BOOSTERS {
            if about_with_one == 0.0 {
                continue;
            }
            let bare = their_placement(&record, "one booster and no override");
            let theirs = their_placement(&record, &format!("one booster and {question}"));
            let ([core, pod], stage, off) = (bare.alone, theirs.alone[1], theirs.rocket[2]);
            let about = |body: &Body| body[3] + body[0] * (body[2] - off).powi(2);
            let sum = about(&core) + about(&pod) + stage[0] * (stage[2] - off).powi(2);
            assert!(
                relative(sum, theirs.rocket[3]).abs() < 1e-11,
                "{question}: {sum} against {:?}",
                theirs.rocket
            );
            let body = about(&core) + about(&stage);
            assert!(
                ((body - sum) / theirs.rocket[3] - about_with_one).abs() < 5e-6,
                "{question}: {body} {sum}"
            );
        }

        // The same sum on each probe whose override covers the boosters, with three and with
        // one: the stage they hang on and each booster where the design puts it, with its own
        // mass, and a point at the parallel stage's center. Where the mass override doesn't
        // cover the boosters, the point is what the stage weighs more than they do. Where it
        // does, the point is the whole stated mass, so the boosters' own is counted beside it.
        let covering = std::iter::once(ADDS_BESIDE_A_COVERING_CENTER).chain(COVERS_THE_BOOSTERS);
        for (k, (question, _, _)) in covering.enumerate() {
            let covers_the_mass = matches!(k, 1..=3);
            assert_eq!(
                covers_the_mass,
                !question.contains("not its parts") && question.contains("mass")
                    || question.starts_with("both"),
                "{question}"
            );
            for (boosters, _) in BOOSTERS {
                let bare = their_placement(&record, &format!("{boosters} and no override"));
                let theirs = their_placement(&record, &format!("{boosters} and {question}"));
                let ([core, pods], stage, at) = (bare.alone, theirs.alone[1], theirs.rocket[1]);
                let about = |body: &Body| body[4] + body[0] * (body[1] - at).powi(2);
                let point_kg = if covers_the_mass {
                    assert_eq!(stage[0], 2.0, "{boosters} and {question}");
                    stage[0]
                } else {
                    stage[0] - pods[0]
                };
                let sum = about(&core) + about(&pods) + point_kg * (stage[1] - at).powi(2);
                assert!(
                    relative(sum, theirs.rocket[4]).abs() < 1e-11,
                    "{boosters} and {question}: {sum} against {:?}",
                    theirs.rocket
                );
            }
        }
    }

    /// An added mass at a station, on the stage a parallel stage hangs on (ADR-341, M2.3d10).
    /// On OpenRocket 24.12's probes with three boosters, 2 kg at 0.4 m on that stage leaves the
    /// parallel stage as it was, and the stage alone is its parts and a point 0.4 m aft of the
    /// tip. HPR Sim reads each with no warning: both stages alone and the whole rocket have
    /// OpenRocket's mass and center, the parallel stage OpenRocket's inertias, and the override
    /// adds what it adds in OpenRocket to the inertias of the stage and of the rocket.
    ///
    /// With one booster, off the axis, HPR Sim refuses the layout. OpenRocket's rocket is then
    /// as far off the axis as it was with no override, 2.7 mm, where a 2 kg point on the axis
    /// would pull it in to 0.4 mm: with the booster hanging there, OpenRocket's point sits off
    /// the axis with the rocket's center, and on the axis once the booster is gone. With 2 kg
    /// on the booster as well, the rocket stays 44 mm off the axis, not 24 mm.
    #[test]
    fn an_added_mass_at_a_station_on_the_stage_boosters_hang_on() {
        let record = placement_record();
        let none = "three boosters and no override";
        let (bare_ours, bare_theirs) = placements(&record, none);
        for (question, on_boosters) in [
            (
                "both overrides on the stage they hang on, not its parts",
                "no override",
            ),
            (
                "both overrides on each stage, not its parts",
                ADDS_TO_THE_BOOSTERS[1],
            ),
        ] {
            let question = format!("three boosters and {question}");
            let (ours, theirs) = placements(&record, &question);
            let (beside_ours, beside_theirs) =
                placements(&record, &format!("three boosters and {on_boosters}"));

            let [stage, bare] = [theirs.alone[0], bare_theirs.alone[0]];
            let want = (bare[0] * bare[1] + 2.0 * 0.4) / (bare[0] + 2.0);
            assert!((stage[0] - bare[0] - 2.0).abs() < 1e-12, "{question}");
            assert!((stage[1] - want).abs() < 1e-12, "{question}: {stage:?}");
            assert_eq!(theirs.alone[1], beside_theirs.alone[1], "{question}");

            same_mass_and_center(&ours.alone[0], &theirs.alone[0], &question);
            assert!(stage[4] - bare[4] > 8e-4, "{question}: {stage:?}");
            adds_the_same_inertias(
                [&ours.alone[0], &bare_ours.alone[0]],
                [&theirs.alone[0], &bare_theirs.alone[0]],
                &question,
            );
            assert_eq!(ours.alone[1], beside_ours.alone[1], "{question}");
            same_mass_and_center(&ours.alone[1], &theirs.alone[1], &question);
            same_inertias(&ours.alone[1], &theirs.alone[1], &question);
            same_mass_and_center(&ours.rocket, &theirs.rocket, &question);
            adds_the_same_inertias(
                [&ours.rocket, &bare_ours.rocket],
                [&theirs.rocket, &bare_theirs.rocket],
                &question,
            );
        }

        let bare = their_placement(&record, "one booster and no override");
        for question in [
            "one booster and both overrides on the stage they hang on, not its parts",
            "one booster and both overrides on each stage, not its parts",
        ] {
            let refused = placement_design(&record, question)
                .layout()
                .expect_err("one booster off the axis");
            assert!(
                refused.to_string().contains("one pod off the axis"),
                "{question}: {refused}"
            );
        }
        let theirs = their_placement(
            &record,
            "one booster and both overrides on the stage they hang on, not its parts",
        );
        assert!((theirs.rocket[2] - bare.rocket[2]).abs() < 1e-12);
        assert!(
            (bare.rocket[2] - 0.002_749).abs() < 1e-6,
            "{:?}",
            bare.rocket
        );
        let on_the_axis = bare.rocket[0] * bare.rocket[2] / theirs.rocket[0];
        assert!((on_the_axis - 0.000_441).abs() < 1e-6, "{on_the_axis}");
        assert_eq!(theirs.alone[0][2], 0.0);
        // With 2 kg at a station on the booster too, the rocket is as far off the axis as
        // with that override alone, 44 mm, where a point on the axis would pull it in to 24 mm.
        let each = their_placement(
            &record,
            "one booster and both overrides on each stage, not its parts",
        );
        let beside = their_placement(
            &record,
            &format!("one booster and {}", ADDS_TO_THE_BOOSTERS[1]),
        );
        assert!((each.rocket[2] - beside.rocket[2]).abs() < 1e-12);
        assert!(
            (beside.rocket[2] - 0.044_105).abs() < 1e-6,
            "{:?}",
            beside.rocket
        );
        let on_the_axis = beside.rocket[0] * beside.rocket[2] / each.rocket[0];
        assert!((on_the_axis - 0.023_974).abs() < 1e-6, "{on_the_axis}");
        assert_eq!(each.alone[0][2], 0.0);
    }

    /// The overrides `added_mass_placement.py` puts on the stage the boosters hang on that HPR
    /// Sim still refuses, each with the words of the refusal.
    const STILL_REFUSED_ON_THE_CORE: [(&str, &str); 6] = [
        (
            "a mass override on the stage they hang on, not its parts",
            "carries an added mass with no station",
        ),
        (
            "a mass override on each stage, not its parts",
            "carries an added mass with no station",
        ),
        (
            "a mass override on the stage they hang on, not its parts, and a center that covers them",
            "carries an added mass with no station",
        ),
        (
            "a mass override on the stage they hang on",
            "under a mass override that covers",
        ),
        (
            "both overrides on the stage they hang on",
            "under a mass override that covers",
        ),
        (
            "a center of gravity override on the stage they hang on",
            "under a mass override that covers",
        ),
    ];

    /// What OpenRocket 24.12 does where HPR Sim still refuses the layout (ADR-341): the stage a
    /// parallel stage hangs on is weighed with the boosters while they hang there, and without
    /// them once they are gone.
    ///
    /// - A 2 kg mass that doesn't cover the parts, with no center stated, leaves the rocket's
    ///   center where it was with no override: the point sits at the center of the stage and
    ///   its boosters together. The stage alone keeps its own parts' center, 39 mm forward of
    ///   that with three boosters and 14 mm with one. So the point moves when the boosters
    ///   drop. With 2 kg on the parallel stage too, it sits at the center of all the rest.
    /// - A center that covers the parts is the rocket's center with the boosters, and the
    ///   stage's without them. A mass that covers the parts is the rocket's mass with the
    ///   boosters, and the stage's without them: the rocket weighs 2 kg either way, and the
    ///   boosters alone their own 61 g or 20 g.
    ///
    /// HPR Sim weighs each stage as one body that keeps its mass and its center when another
    /// drops, so it refuses these, by the words named. M2.3d11 is the work.
    #[test]
    fn the_stage_boosters_hang_on_is_weighed_with_them_in_openrocket() {
        let record = placement_record();
        for (boosters, gap_m) in [("three boosters", 0.039), ("one booster", 0.014)] {
            for (question, says) in STILL_REFUSED_ON_THE_CORE {
                let question = format!("{boosters} and {question}");
                let refused = placement_design(&record, &question)
                    .layout()
                    .expect_err("refused");
                assert!(refused.to_string().contains(says), "{question}: {refused}");
            }
            let asked =
                |question: &str| their_placement(&record, &format!("{boosters} and {question}"));
            let bare = asked("no override");
            let [added, each, beside, whole, both, center] =
                STILL_REFUSED_ON_THE_CORE.map(|(question, _)| asked(question));
            // An added mass with no station: at the center of everything that hangs together.
            assert!((added.rocket[0] - bare.rocket[0] - 2.0).abs() < 1e-12);
            for k in [1, 2] {
                assert!(
                    (added.rocket[k] - bare.rocket[k]).abs() < 1e-12,
                    "{boosters}"
                );
                assert!(
                    (added.alone[0][k] - bare.alone[0][k]).abs() < 1e-12,
                    "{boosters}"
                );
            }
            let moves = added.rocket[1] - added.alone[0][1];
            assert!((moves - gap_m).abs() < 5e-4, "{boosters}: {moves}");
            assert_eq!(added.alone[1], bare.alone[1]);
            let rest = asked(ADDS_TO_THE_BOOSTERS[0]);
            assert!((each.rocket[0] - rest.rocket[0] - 2.0).abs() < 1e-12);
            for k in [1, 2] {
                assert!(
                    (each.rocket[k] - rest.rocket[k]).abs() < 1e-12,
                    "{boosters}"
                );
            }
            // A center that covers the parts: the rocket's with the boosters, the stage's
            // without. Off the axis the rocket stays where it was.
            for covered in [&beside, &both, &center] {
                assert!((covered.rocket[1] - 0.4).abs() < 1e-12, "{boosters}");
                assert!((covered.alone[0][1] - 0.4).abs() < 1e-12, "{boosters}");
                assert!(
                    (covered.rocket[2] - bare.rocket[2]).abs() < 1e-12,
                    "{boosters}"
                );
                assert_eq!(covered.alone[1], bare.alone[1]);
            }
            assert!((beside.rocket[0] - bare.rocket[0] - 2.0).abs() < 1e-12);
            assert!((center.rocket[0] - bare.rocket[0]).abs() < 1e-12);
            // A mass that covers the parts: the rocket's with the boosters, the stage's without.
            for covered in [&whole, &both] {
                assert_eq!(covered.rocket[0], 2.0, "{boosters}");
                assert_eq!(covered.alone[0][0], 2.0, "{boosters}");
                assert_eq!(covered.alone[1], bare.alone[1]);
            }
        }
    }

    /// `added_mass_placement.py`'s stages that weigh nothing, each with an added mass and no
    /// station: the question, and the stage that carries the mass.
    const NO_PLACE_TO_SIT: [(&str, usize); 8] = [
        (
            "a lower stage that weighs nothing, a mass override on it, not its parts",
            1,
        ),
        (
            "a lower stage that weighs nothing, a mass override on it, not its parts, and a center that covers them",
            1,
        ),
        (
            "an upper stage that weighs nothing, a mass override on it, not its parts",
            0,
        ),
        (
            "an upper stage that weighs nothing, a mass override on it, not its parts, and a center that covers them",
            0,
        ),
        (
            "two stages that weigh nothing, a mass override on the lower, not its parts",
            1,
        ),
        (
            "two stages that weigh nothing, a mass override on the upper, not its parts",
            0,
        ),
        (
            "two stages that weigh nothing, a mass override on each, not its parts",
            0,
        ),
        (
            "three boosters that weigh nothing and a mass override on the parallel stage, not its parts",
            1,
        ),
    ];

    /// Where OpenRocket 24.12 puts an added mass with no station on parts that weigh nothing
    /// (ADR-341), on six of the eight probes: at the rocket's tip, on the axis, whichever
    /// stage carries it. A lower stage that starts 0.8 m aft of the tip and boosters that start
    /// 0.45 m aft, 52 mm off the axis, each weigh their 2 kg at the tip, alone as with the other
    /// stage: the rocket's center is its stages' alone, summed. On the other two a center that
    /// covers the parts is beside the mass, and the 2 kg is at that center: 0.4 m aft of the
    /// stage's forward end.
    ///
    /// HPR Sim refuses each: a mass at the tip of the rocket is the placement that reads the
    /// stability margin highest. M2.3d12 is the work. With a station of its own the mass has a
    /// place, and on the one probe of it, a lower stage that weighs nothing, HPR Sim's stage is
    /// OpenRocket's.
    #[test]
    fn an_added_mass_on_parts_that_weigh_nothing_sits_at_the_tip_in_openrocket() {
        let record = placement_record();
        for (question, stage) in NO_PLACE_TO_SIT {
            let design = placement_design(&record, question);
            let refused = design.layout().expect_err("no center to sit at");
            let hpr_design::DesignError::InComponent { id, source } = &refused else {
                panic!("{question}: {refused:?}");
            };
            assert_eq!(id, &design.stages[stage].id, "{question}");
            assert!(
                matches!(
                    **source,
                    hpr_design::DesignError::Domain { what, value }
                        if what == "added mass with no station, on parts that weigh nothing (kg)"
                            && value == 2.0
                ),
                "{question}: {refused:?}"
            );
            let theirs = their_placement(&record, question).alone[stage];
            let covered = question.ends_with("a center that covers them");
            let station = match (covered, stage) {
                (false, _) => 0.0,
                (true, 0) => 0.4,
                (true, _) => 1.2,
            };
            assert!(
                (theirs[1] - station).abs() < 1e-12,
                "{question}: {theirs:?}"
            );
            // With the other stage, the mass sits where it sits alone.
            let whole = their_placement(&record, question);
            let moment = |body: &Body| body[0] * body[1];
            let summed: f64 = whole.alone.iter().map(moment).sum();
            assert!(
                (moment(&whole.rocket) - summed).abs() < 1e-12,
                "{question}: {whole_rocket:?}",
                whole_rocket = whole.rocket
            );
            let weighed: f64 = whole.alone.iter().map(|body| body[0]).sum();
            assert!((whole.rocket[0] - weighed).abs() < 1e-12, "{question}");
            assert_eq!(
                [theirs[0], theirs[2], theirs[3], theirs[4]],
                [2.0, 0.0, 0.0, 0.0],
                "{question}"
            );
        }
        // The weightless stages do start aft of the tip: the lower stage's 2 kg at a station
        // 0.4 m aft of its forward end is 1.2 m aft of the tip, in both tools.
        let none = "a lower stage that weighs nothing, with no override";
        let (ours, theirs) = placements(&record, none);
        assert_eq!(theirs.alone[1], [0.0; 5]);
        assert_eq!(ours.alone[1][0], 0.0);
        same_mass_and_center(&ours.rocket, &theirs.rocket, none);
        same_inertias(&ours.rocket, &theirs.rocket, none);
        let stationed = "a lower stage that weighs nothing, both overrides on it, not its parts";
        let (ours, theirs) = placements(&record, stationed);
        for alone in [theirs.alone[1], ours.alone[1]] {
            assert!((alone[1] - 1.2).abs() < 1e-12, "{alone:?}");
            assert_eq!(
                [alone[0], alone[2], alone[3], alone[4]],
                [2.0, 0.0, 0.0, 0.0]
            );
        }
        same_mass_and_center(&ours.rocket, &theirs.rocket, stationed);
        same_inertias(&ours.rocket, &theirs.rocket, stationed);
    }

    /// `added_mass_placement.py`'s probes with the airframe's motor aboard, beside the first:
    /// three boosters and no override.
    const BOOSTERS_WITH_A_MOTOR: [&str; 3] = [
        "three boosters, a motor in the airframe and no override",
        "three boosters, a motor in the airframe and a mass override on the parallel stage, not its parts",
        "three boosters, a motor in the airframe and both overrides on the parallel stage, not its parts",
    ];

    /// A motor aboard doesn't move a parallel stage's added mass, as it doesn't move an axial
    /// stage's (`a_motor_aboard_does_not_move_a_stages_added_mass`). The motor is what launch,
    /// or burnout, adds to OpenRocket 24.12's structure with no override, and under each
    /// override its launch and burnout are that same motor added to the overridden structure.
    /// HPR Sim's structure of each probe has OpenRocket's mass and center, the parallel stage
    /// alone both of OpenRocket's inertias, and the override adds what it adds in OpenRocket
    /// to the rocket's inertias. OpenRocket's launch and burnout are held by mass and center
    /// only. These are the designs the command line's test flies.
    #[test]
    fn a_motor_aboard_does_not_move_a_parallel_stages_added_mass() {
        let record = placement_record();
        let weighed = |question: &str, when: &str| {
            let body = &probe(&record, question)[when];
            ["mass_kg", "cm_x_m"].map(|key| body[key].as_f64().expect("a number"))
        };
        let none = BOOSTERS_WITH_A_MOTOR[0];
        let [bare_kg, bare_m] = weighed(none, "structure");
        for when in ["launch", "burnout"] {
            let [with_kg, with_m] = weighed(none, when);
            let motor_kg = with_kg - bare_kg;
            let motor_m = (with_kg * with_m - bare_kg * bare_m) / motor_kg;
            assert!(motor_kg > 0.05 && motor_m > bare_m, "{motor_kg} {motor_m}");
            for question in &BOOSTERS_WITH_A_MOTOR[1..] {
                let [structure_kg, structure_m] = weighed(question, "structure");
                let [got_kg, got_m] = weighed(question, when);
                assert!(
                    (got_kg - (structure_kg + motor_kg)).abs() < 1e-12,
                    "{question} at {when}: {got_kg}"
                );
                let want_m =
                    (structure_kg * structure_m + motor_kg * motor_m) / (structure_kg + motor_kg);
                assert!(
                    (got_m - want_m).abs() < 1e-12,
                    "{question} at {when}: {got_m} against {want_m}"
                );
            }
            // The test can tell: the motor moves the rocket's center 6 cm and more, so a mass
            // that followed a center with the motor counted would move too.
            assert!(with_m - bare_m > 0.06, "{when}: {with_m} {bare_m}");
        }
        let (bare_ours, bare_theirs) = placements(&record, none);
        for question in BOOSTERS_WITH_A_MOTOR {
            let (ours, theirs) = placements(&record, question);
            same_mass_and_center(&ours.rocket, &theirs.rocket, question);
            same_mass_and_center(&ours.alone[1], &theirs.alone[1], question);
            same_inertias(&ours.alone[1], &theirs.alone[1], question);
            adds_the_same_inertias(
                [&ours.rocket, &bare_ours.rocket],
                [&theirs.rocket, &bare_theirs.rocket],
                question,
            );
        }
    }

    /// Every probe `added_mass_placement.py` recorded is read by one of the tests above.
    #[test]
    fn every_placement_probe_is_checked() {
        let record = placement_record();
        let mut read: Vec<String> = Vec::new();
        for (boosters, _) in BOOSTERS {
            read.push(format!("{boosters} and no override"));
            let on_the_boosters = ADDS_TO_THE_BOOSTERS
                .into_iter()
                .chain([ADDS_BESIDE_A_COVERING_CENTER.0, A_CENTER_ALONE_NOT_COVERING])
                .chain(COVERS_THE_BOOSTERS.map(|(question, ..)| question));
            let on_the_core = [
                "both overrides on the stage they hang on, not its parts",
                "both overrides on each stage, not its parts",
            ]
            .into_iter()
            .chain(STILL_REFUSED_ON_THE_CORE.map(|(question, _)| question));
            read.extend(
                on_the_boosters
                    .chain(on_the_core)
                    .map(|question| format!("{boosters} and {question}")),
            );
        }
        read.extend(ADDS_WITH_NO_FLAG.map(|(unflagged, _)| unflagged.to_owned()));
        read.extend(NO_PLACE_TO_SIT.map(|(question, _)| question.to_owned()));
        read.extend(
            [
                "a lower stage that weighs nothing, with no override",
                "a lower stage that weighs nothing, both overrides on it, not its parts",
            ]
            .map(str::to_owned),
        );
        read.extend(BOOSTERS_WITH_A_MOTOR.map(str::to_owned));
        read.sort_unstable();
        let mut recorded: Vec<&str> = record["probes"]
            .as_object()
            .expect("the record's probes")
            .keys()
            .map(String::as_str)
            .collect();
        recorded.sort_unstable();
        assert_eq!(read, recorded);
        // HPR Sim lays out 27 of the 49 and refuses 22: 12 with an override on the stage the
        // boosters hang on, 2 with a mass at a station there beside one booster, and 8 with
        // no place for the mass to sit.
        let laid_out = recorded
            .iter()
            .filter(|question| placement_design(&record, question).layout().is_ok())
            .count();
        assert_eq!((recorded.len(), laid_out), (49, 27));
        // 25 of the 27 carry boosters; the other two are a lower stage that weighs nothing.
        let with_boosters = recorded
            .iter()
            .map(|question| placement_design(&record, question))
            .filter(|design| design.stages.iter().any(|stage| stage.parallel.is_some()))
            .filter(|design| design.layout().is_ok())
            .count();
        assert_eq!(with_boosters, 25);
        assert_eq!(
            2 * STILL_REFUSED_ON_THE_CORE.len() + 2 + NO_PLACE_TO_SIT.len(),
            22
        );
    }

    /// `openrocket-covering-override.json`, held to the scripts that wrote it.
    fn covering_override_record() -> Value {
        let text =
            include_str!("../../../validation/fixtures/ork/openrocket-covering-override.json");
        let record: Value = serde_json::from_str(text).expect("the committed record is JSON");
        assert_eq!(record["openrocket"], "24.12");
        macro_rules! scripts {
            ($($name:literal),+) => {
                [$((
                    $name,
                    include_bytes!(concat!("../../../validation/oracles/openrocket/", $name))
                        .as_slice(),
                )),+]
            };
        }
        for (name, bytes) in scripts![
            "covering_override.py",
            "stage_added_mass.py",
            "pod_probes.py",
            "mass.py",
            "conventions.py",
            "events.py",
            "automatic_radius.py"
        ] {
            assert_eq!(
                record["inputs_sha256"][name],
                crate::real_flight::sha256_hex(bytes).as_str(),
                "{name} changed since the record was written: rerun it"
            );
        }
        record
    }

    /// What the 1 m tube of `covering_override.py`'s 1.2 m rocket holds besides its fins and motor
    /// mount, and how far aft of OpenRocket 24.12's center of mass HPR Sim's structure has its own
    /// once the tube's mass override covers them, m: at the mass as drawn, then 20% over it.
    const COVERED: [(&str, [f64; 2]); 2] = [
        ("contents aft", [0.190_365, 0.201_335]),
        ("contents forward", [-0.167_443, -0.175_352]),
    ];

    /// The covering overrides of `covering_override.py`, in [`COVERED`]'s order.
    const COVERING: [&str; 2] = [
        "a covering override at the drawn mass",
        "a covering override 20% over the drawn mass",
    ];

    /// The center of a tube whose mass override covers the parts in it and states no center, on a
    /// rocket (#1486): the departure ADR-061 keeps, at the size a design meets it.
    ///
    /// - With no override the two programs' mass and center are the same.
    /// - An override at what the tube and its parts already weigh changes nothing in HPR Sim. It moves
    ///   OpenRocket's center by 190 mm toward the nose where the contents sit aft, and 167 mm
    ///   toward the tail where they sit forward: 16% and 14% of the rocket's length, against the 1%
    ///   ADR-060 holds a design to. No part moved, so HPR Sim's reading is kept.
    /// - OpenRocket's is the override's whole mass at the tube's own center, on both.
    /// - So HPR Sim's margin is the smaller where the contents sit aft and the larger where they sit
    ///   forward: neither sign can be promised from the override alone.
    #[test]
    fn a_covering_mass_override_keeps_the_center_its_parts_lay_out() {
        const LENGTH_M: f64 = 1.2;
        let record = covering_override_record();
        for (contents, apart_m) in COVERED {
            let (drawn, theirs, warnings) =
                both(probe(&record, &format!("{contents}, no override")));
            assert!(warnings.is_empty(), "{contents}: {warnings:?}");
            assert!(relative(drawn[0], theirs[0]).abs() < 1e-6, "{contents}");
            assert!(
                (drawn[1] - theirs[1]).abs() < 1e-6,
                "{contents}: center {} m against {}",
                drawn[1],
                theirs[1]
            );
            for (question, apart_m) in COVERING.into_iter().zip(apart_m) {
                let probe = probe(&record, &format!("{contents}, {question}"));
                let (ours, theirs, warnings) = both(probe);
                let what = format!("{contents}, {question}");
                assert!(warnings.is_empty(), "{what}: {warnings:?}");
                assert!(relative(ours[0], theirs[0]).abs() < 1e-6, "{what}");
                assert!(
                    (ours[1] - theirs[1] - apart_m).abs() < 1e-6,
                    "{what}: center {} m apart, not {apart_m}",
                    ours[1] - theirs[1]
                );
                assert!((ours[1] - theirs[1]).abs() > 0.13 * LENGTH_M, "{what}");
                if question == COVERING[0] {
                    assert!(
                        (ours[1] - drawn[1]).abs() < 1e-9,
                        "{what}: HPR Sim's center moved, {} from {}",
                        ours[1],
                        drawn[1]
                    );
                }
                // OpenRocket's rule, on HPR Sim's own parts: the tube's covered mass goes from the
                // center of what it covers to the tube's own.
                let (layout, _) = hpr(probe);
                let tube = layout
                    .components
                    .iter()
                    .find(|component| component.id.ends_with("000000000002"))
                    .expect("the tube");
                let moved = tube.with_children.mass_kg / ours[0]
                    * (tube.with_children.cg_m.z - tube.own.cg_m.z);
                assert!(
                    (ours[1] + moved - theirs[1]).abs() < 1e-6,
                    "{what}: {} against {}",
                    ours[1] + moved,
                    theirs[1]
                );
            }
        }
    }

    /// Which way HPR Sim errs under an override *heavier* than its parts, on the same rockets at
    /// launch (#1486): it takes the extra to sit as the parts do. So extra weight that is really
    /// near the tube's aft end leaves the center drawn too far forward and the stability margin
    /// reading high, the flattering side, by 1.20 calibers on the rocket whose contents sit forward.
    /// Extra near the top leaves it reading low.
    #[test]
    fn extra_weight_near_a_covered_tubes_aft_end_reads_the_margin_high() {
        const DIAMETER_M: f64 = 0.06;
        // 50 mm in from the ends of a tube that runs from 0.2 m to 1.2 m aft of the nose's tip.
        const NEAR_THE_END_M: f64 = 1.15;
        const NEAR_THE_TOP_M: f64 = 0.25;
        let record = covering_override_record();
        for (contents, high_by) in [
            ("contents aft", [0.265, -1.163]),
            ("contents forward", [1.200, -0.389]),
        ] {
            let of = |question: &str| probe(&record, &format!("{contents}, {question}"));
            let (drawn, _, _) = both(of("no override"));
            let (heavier, _, _) = both(of(COVERING[1]));
            let extra_kg = heavier[0] - drawn[0];
            assert!((extra_kg / drawn[0] - 0.13).abs() < 0.02, "{extra_kg}");
            let launch_kg = of(COVERING[1])["launch"]["mass_kg"]
                .as_f64()
                .expect("a number");
            for (at_m, want) in [NEAR_THE_END_M, NEAR_THE_TOP_M].into_iter().zip(high_by) {
                let true_m = (drawn[0] * drawn[1] + extra_kg * at_m) / heavier[0];
                // The motor is at the same station either way, so it only thins the distance.
                let high = (true_m - heavier[1]) * heavier[0] / launch_kg / DIAMETER_M;
                assert!((high - want).abs() < 1e-3, "{contents}, {at_m} m: {high}");
            }
        }
    }

    /// The same rockets with their H128W aboard, full and spent. An override on the tube that holds
    /// the motor's mount moves no motor in either program: the motor is what launch, or burnout,
    /// adds to the structure, the same mass at the same station under every override. HPR Sim and
    /// OpenRocket put it at the same station too, half its length from the mount's end, so the
    /// loaded centers are apart by the structure's distance alone, thinned by the motor's mass.
    #[test]
    fn a_covering_mass_override_moves_no_motor() {
        let record = covering_override_record();
        // The motor's mass and station: what `when` adds to the structure in OpenRocket.
        let theirs = |question: &str, when: &str| {
            let weighed = |when: &str| {
                let body = &probe(&record, question)[when];
                ["mass_kg", "cm_x_m"].map(|key| body[key].as_f64().expect("a number"))
            };
            let ([bare_kg, bare_m], [with_kg, with_m]) = (weighed("structure"), weighed(when));
            let motor_kg = with_kg - bare_kg;
            (motor_kg, (with_kg * with_m - bare_kg * bare_m) / motor_kg)
        };
        for (contents, _) in COVERED {
            for question in std::iter::once("no override").chain(COVERING) {
                let question = format!("{contents}, {question}");
                let document = probe(&record, &question)["document"]
                    .as_str()
                    .expect("the probe's document");
                let read = ork::read(document.as_bytes()).expect("a probe reads");
                let design = ork::design(&read.value).value;
                let id = &design
                    .motors
                    .default_configuration()
                    .expect("the probe's configuration")
                    .id;
                let assembly = design.rocket.assemble(id).expect("the H128W is bundled");
                let [motor] = &assembly.motors[..] else {
                    panic!("{question}: {} motors", assembly.motors.len());
                };
                for (when, t_s) in [("launch", 0.0), ("burnout", 1e3)] {
                    let (motor_kg, motor_m) = theirs(&question, when);
                    let ours = motor.mass_properties(t_s);
                    assert!(
                        relative(ours.mass_kg, motor_kg).abs() < 1e-3,
                        "{question}, {when}: the motor weighs {} against {motor_kg}",
                        ours.mass_kg
                    );
                    assert!(
                        (-ours.cg_m.z - 1.103).abs() < 1e-9 && (motor_m - 1.103).abs() < 1e-9,
                        "{question}, {when}: the motor's center at {} against {motor_m}",
                        -ours.cg_m.z
                    );
                }
            }
        }
    }

    /// `openrocket-stage-added-mass.json`, held to the scripts that wrote it.
    fn added_mass_record() -> Value {
        let text =
            include_str!("../../../validation/fixtures/ork/openrocket-stage-added-mass.json");
        let record: Value = serde_json::from_str(text).expect("the committed record is JSON");
        assert_eq!(record["openrocket"], "24.12");
        for (name, bytes) in [
            (
                "stage_added_mass.py",
                include_bytes!("../../../validation/oracles/openrocket/stage_added_mass.py")
                    .as_slice(),
            ),
            (
                "pod_probes.py",
                include_bytes!("../../../validation/oracles/openrocket/pod_probes.py").as_slice(),
            ),
            (
                "conventions.py",
                include_bytes!("../../../validation/oracles/openrocket/conventions.py").as_slice(),
            ),
            (
                "events.py",
                include_bytes!("../../../validation/oracles/openrocket/events.py").as_slice(),
            ),
            (
                "automatic_radius.py",
                include_bytes!("../../../validation/oracles/openrocket/automatic_radius.py")
                    .as_slice(),
            ),
        ] {
            assert_eq!(
                record["inputs_sha256"][name],
                crate::real_flight::sha256_hex(bytes).as_str(),
                "{name} changed since the record was written: rerun it"
            );
        }
        record
    }

    /// `stage_added_mass.py`'s probes on the airframe with pods: the airframe with no override,
    /// then that airframe under each override.
    const ADDED_WITH_PODS: [(&str, &[&str]); 2] = [
        (
            "three pods and no override",
            &["three pods and a mass override on the stage, not its parts"],
        ),
        (
            "one pod and no override",
            &[
                "one pod and a mass override on the stage, not its parts",
                "one pod and both overrides on the stage, not its parts",
                "one pod and a mass override on the stage, not its parts, and a center that covers them",
            ],
        ),
    ];

    /// A stage's pods are among the parts its added mass sits among, and a station moves the
    /// added mass along the axis only (ADR-335). Three pods move the parts' center aft, and
    /// OpenRocket 24.12's added mass with no station leaves the center there: it sits at the
    /// center with the pods counted. One pod pulls the parts' center off the axis, and under every
    /// override OpenRocket's center stays that far off it: an added mass at a station sits as far
    /// off the axis as the parts' center, not on it, as a center override moves a stage along
    /// the axis only. HPR Sim's structure of each probe has OpenRocket's mass, its center along
    /// the axis and its distance off it, and the inertia the override adds, under a center that
    /// covers the parts too (ADR-340).
    #[test]
    fn a_stages_added_mass_sits_among_its_pods_and_level_with_their_center() {
        let record = added_mass_record();
        let theirs = |question: &str, key: &str| {
            probe(&record, question)["structure"][key]
                .as_f64()
                .expect("a number")
        };
        let off_axis_m =
            |question: &str| theirs(question, "cm_y_m").hypot(theirs(question, "cm_z_m"));
        // Three pods: the parts' center is centimeters aft of the airframe's with none, and the
        // added mass doesn't move it.
        let [three, three_added] = [
            "three pods and no override",
            "three pods and a mass override on the stage, not its parts",
        ];
        assert!(theirs(three, "cm_x_m") - theirs("no override", "cm_x_m") > 0.03);
        assert!((theirs(three_added, "cm_x_m") - theirs(three, "cm_x_m")).abs() < 1e-12);
        assert!((theirs(three_added, "mass_kg") - theirs(three, "mass_kg") - 2.0).abs() < 1e-12);
        // One pod: the parts' center is millimeters off the axis, and stays there under each
        // override. On the axis, a 2 kg point would pull it most of the way back.
        let (one, one_added) = ADDED_WITH_PODS[1];
        assert!(off_axis_m(one) > 0.0025, "{}", off_axis_m(one));
        for question in one_added {
            assert!(
                (off_axis_m(question) - off_axis_m(one)).abs() < 1e-12,
                "{question}: {}",
                off_axis_m(question)
            );
        }

        // Every probe in the record is read, here or with the motor above.
        let mut read: Vec<&str> = std::iter::once("no override")
            .chain(ADDED_WITH_A_MOTOR)
            .collect();
        for (bare, added) in ADDED_WITH_PODS {
            read.push(bare);
            read.extend(added);
        }
        read.sort_unstable();
        let mut recorded: Vec<&str> = record["probes"]
            .as_object()
            .expect("the record's probes")
            .keys()
            .map(String::as_str)
            .collect();
        recorded.sort_unstable();
        assert_eq!(read, recorded);

        // The station's probe gains an inertia across the axis that the bound below can tell
        // from none: 2.9e-4 kg·m², against a bound of 1e-9.
        let gained = (theirs(one_added[1], "iyy") + theirs(one_added[1], "izz")) / 2.0
            - (theirs(one, "iyy") + theirs(one, "izz")) / 2.0;
        assert!(gained > 2.9e-4, "{gained:e}");
        for (bare, added) in ADDED_WITH_PODS {
            let (bare_ours, bare_theirs, _) = both(probe(&record, bare));
            for question in std::iter::once(bare).chain(added.iter().copied()) {
                let (layout, warnings) = hpr(probe(&record, question));
                let (ours, theirs_, _) = both(probe(&record, question));
                assert!(warnings.is_empty(), "{question}: {warnings:?}");
                assert!(
                    relative(ours[0], theirs_[0]).abs() < 5e-7,
                    "{question}: mass {ours:?} {theirs_:?}"
                );
                assert!(
                    (ours[1] - theirs_[1]).abs() < 2e-7,
                    "{question}: center {ours:?} {theirs_:?}"
                );
                let center = layout.structure.cg_m;
                assert!(
                    (center.x.hypot(center.y) - off_axis_m(question)).abs() < 2e-7,
                    "{question}: {center:?} against {}",
                    off_axis_m(question)
                );
                // What the override adds to the inertia, against the same airframe with none.
                // Under a center that covers the parts, OpenRocket adds the parts' inertia about
                // the overridden center, 1.2% of its inertia across the axis there, which the
                // bound below can tell from none (ADR-340).
                if question.ends_with("a center that covers them") {
                    let adds = theirs_[3] - bare_theirs[3];
                    assert!((adds - 3.490e-4).abs() < 1e-7, "{question}: {adds:e}");
                }
                for k in [2, 3] {
                    let (ours_adds, theirs_adds) =
                        (ours[k] - bare_ours[k], theirs_[k] - bare_theirs[k]);
                    assert!(
                        (ours_adds - theirs_adds).abs() < 1e-9,
                        "{question}: inertia {k} gains {ours_adds:e}, OpenRocket's {theirs_adds:e}"
                    );
                }
            }
        }
    }

    /// The overrides `stage_added_mass.py` gives its airframe's stage, beside `no override`.
    const ADDED_WITH_A_MOTOR: [&str; 3] = [
        "a mass override on the stage, not its parts",
        "both overrides on the stage, not its parts",
        "a mass override on the stage, not its parts, and a center that covers them",
    ];

    /// A motor aboard doesn't move the mass OpenRocket 24.12 adds for a stage's override. With no
    /// center stated that mass sits at the center of the stage's parts, and the probes above
    /// carry no motor, so they can't tell the parts' center from the parts' and the motor's
    /// together. This record can: the motor is what launch, or burnout, adds to the structure
    /// with no override, and under each override OpenRocket's launch and burnout are that same
    /// motor added to the overridden structure. HPR Sim's layout holds no motor, so its added mass
    /// sits among the structure's parts ([`hpr_design::AddedMass`], ADR-335), and its structure's
    /// mass, center and the inertia the override adds on each probe are OpenRocket's.
    #[test]
    fn a_motor_aboard_does_not_move_a_stages_added_mass() {
        let record = added_mass_record();
        let weighed = |question: &str, when: &str| {
            let body = &probe(&record, question)[when];
            ["mass_kg", "cm_x_m"].map(|key| body[key].as_f64().expect("a number"))
        };
        let [bare_kg, bare_m] = weighed("no override", "structure");
        for when in ["launch", "burnout"] {
            let [with_kg, with_m] = weighed("no override", when);
            let motor_kg = with_kg - bare_kg;
            let motor_m = (with_kg * with_m - bare_kg * bare_m) / motor_kg;
            assert!(motor_kg > 0.05 && motor_m > bare_m, "{motor_kg} {motor_m}");
            for question in ADDED_WITH_A_MOTOR {
                let [structure_kg, structure_m] = weighed(question, "structure");
                let [got_kg, got_m] = weighed(question, when);
                assert!(
                    (got_kg - (structure_kg + motor_kg)).abs() < 1e-12,
                    "{question} at {when}: {got_kg}"
                );
                let want_m =
                    (structure_kg * structure_m + motor_kg * motor_m) / (structure_kg + motor_kg);
                assert!(
                    (got_m - want_m).abs() < 1e-12,
                    "{question} at {when}: {got_m} against {want_m}"
                );
            }
            // The test can tell: had the 2 kg sat at the center of the parts and the motor
            // together, the center would be the unoverridden rocket's, centimeters aft of this.
            let [_, got_m] = weighed(ADDED_WITH_A_MOTOR[0], when);
            assert!(with_m - got_m > 0.05, "{when}: {with_m} {got_m}");
        }
        // hpr's structure of each probe is OpenRocket's: the 2 kg added, where OpenRocket has it.
        let (bare_ours, bare_theirs, _) = both(probe(&record, "no override"));
        for question in std::iter::once("no override").chain(ADDED_WITH_A_MOTOR) {
            let (ours, theirs, warnings) = both(probe(&record, question));
            assert!(warnings.is_empty(), "{question}: {warnings:?}");
            assert!(
                relative(ours[0], theirs[0]).abs() < 5e-7,
                "{question}: mass {ours:?} {theirs:?}"
            );
            assert!(
                (ours[1] - theirs[1]).abs() < 2e-7,
                "{question}: center {ours:?} {theirs:?}"
            );
            // And so is the inertia the override adds to this airframe's. Under a center that
            // covers the parts, OpenRocket adds the parts' inertia about the overridden center,
            // 2.4% of its inertia across the axis there, which the bound below can tell from none
            // (ADR-340).
            if question == ADDED_WITH_A_MOTOR[2] {
                let adds = theirs[3] - bare_theirs[3];
                assert!((adds - 7.006e-4).abs() < 1e-7, "{question}: {adds:e}");
            }
            for k in [2, 3] {
                let (ours_adds, theirs_adds) = (ours[k] - bare_ours[k], theirs[k] - bare_theirs[k]);
                assert!(
                    (ours_adds - theirs_adds).abs() < 1e-9,
                    "{question}: inertia {k} gains {ours_adds:e}, OpenRocket's {theirs_adds:e}"
                );
            }
        }
        let gained = both(probe(&record, ADDED_WITH_A_MOTOR[1])).1[3] - bare_theirs[3];
        assert!(gained > 5.9e-4, "{gained:e}");
        let [added_kg, _] = weighed(ADDED_WITH_A_MOTOR[0], "structure");
        assert!((added_kg - bare_kg - 2.0).abs() < 1e-12, "{added_kg}");
    }

    /// With a motor aboard, OpenRocket 24.12's inertia across the axis at launch and at burnout is
    /// the same sum as on the lower of two stages
    /// (`openrockets_lower_stage_sum_is_below_its_parts_in_place`):
    /// each part at its own place, the stage's 2 kg as a point at the stage's center, and the
    /// motor, about the rocket's center, to 1e-12 on each of the three probes. Under a center that
    /// covers the parts beside an added mass, HPR Sim's rule (ADR-340), the parts' inertia about
    /// the stage's stated center with the rest of its mass there, gives 1.6% less at launch and
    /// 1.1% less at burnout. Both readings take the motor's term from OpenRocket's own records.
    #[test]
    fn openrockets_inertia_with_a_motor_aboard_is_the_same_sum() {
        let record = added_mass_record();
        let body = |question: &str, when: &str| {
            let body = &probe(&record, question)[when];
            ["mass_kg", "cm_x_m", "iyy"].map(|key| body[key].as_f64().expect("a number"))
        };
        let [parts_kg, parts_m, parts_i] = body("no override", "structure");
        // The 2 kg sits at the parts' center, at the center override's 0.4 m station from the
        // tip where the stage starts, and at the same station beside a center that covers them.
        let at_m = [parts_m, 0.4, 0.4];
        for when in ["launch", "burnout"] {
            let [with_kg, with_m, with_i] = body("no override", when);
            let motor_kg = with_kg - parts_kg;
            let motor_m = (with_kg * with_m - parts_kg * parts_m) / motor_kg;
            let motor_i = with_i
                - parts_i
                - parts_kg * (parts_m - with_m).powi(2)
                - motor_kg * (motor_m - with_m).powi(2);
            for (question, point_m) in ADDED_WITH_A_MOTOR.into_iter().zip(at_m) {
                let [_, x_m, inertia] = body(question, when);
                let sum = parts_i
                    + parts_kg * (parts_m - x_m).powi(2)
                    + 2.0 * (point_m - x_m).powi(2)
                    + motor_i
                    + motor_kg * (motor_m - x_m).powi(2);
                assert!(
                    relative(sum, inertia).abs() < 1e-12,
                    "{question} at {when}: {sum} {inertia}"
                );
            }
            // A rigid stage at its stated center, the motor added to it.
            let question = ADDED_WITH_A_MOTOR[2];
            let [stage_kg, stage_m, stage_i] = body(question, "structure");
            let [_, x_m, inertia] = body(question, when);
            let rigid = stage_i
                + stage_kg * (stage_m - x_m).powi(2)
                + motor_i
                + motor_kg * (motor_m - x_m).powi(2);
            let apart = (relative(rigid, inertia) * 1e3).round() / 1e3;
            assert_eq!(
                apart,
                if when == "launch" { -0.016 } else { -0.011 },
                "{when}"
            );
        }
    }

    /// The single subcomponent-override flag written before schema 1.9, and how far hpr's center
    /// of mass is from OpenRocket's, in meters, on each probe of it.
    const OLD_FLAG: [(&str, f64); 11] = [
        (
            "the old flag on both of a stage's overrides, schema 1.4",
            0.0,
        ),
        (
            "the old flag on a tube's mass override, schema 1.4",
            -0.003686,
        ),
        (
            "the old flag on a tube's mass override, schema 1.8",
            -0.003686,
        ),
        (
            "the old flag, false, on a tube's mass override, schema 1.8",
            0.0,
        ),
        (
            "the old flag on a tube's mass override, schema 1.10",
            -0.003686,
        ),
        ("the old flag after a mass flag that says false", -0.003686),
        ("the old flag before a mass flag that says false", 0.0),
        ("the old flag before a drag flag that says false", -0.003686),
        ("the old flag after a drag flag that says false", -0.003686),
        (
            "the old flag, false, after a centre flag that says true",
            0.0,
        ),
        (
            "the old flag, false, before a centre flag that says true",
            0.0,
        ),
    ];

    /// The element at or under `element` whose `<id>` is `id`.
    fn with_id<'a>(element: &'a ork::Element, id: &str) -> Option<&'a ork::Element> {
        if element
            .child("id")
            .is_some_and(|own| own.text().trim() == id)
        {
            return Some(element);
        }
        element.elements().find_map(|child| with_id(child, id))
    }

    /// OpenRocket 24.12 reads the single flag the three per-quantity ones replaced before schema
    /// 1.9 as setting all three, in schema 1.4, 1.8 and 1.10 alike, and where a part writes both
    /// forms the later one wins, quantity by quantity. hpr reads it so (M2.2e6): part by part, the
    /// three flags are OpenRocket's, nothing is warned of, the mass is OpenRocket's, and the center
    /// is OpenRocket's but where a mass override covering the parts inside states no center, which
    /// is ADR-061's departure, the same 3.686 mm as the per-quantity flag's probe above.
    #[test]
    fn the_old_subcomponent_flag_reads_as_openrocket_reads_it() {
        let record = record();
        for (question, apart_m) in OLD_FLAG {
            let probe = probe(&record, question);
            let (ours, theirs, warnings) = both(probe);
            assert!(
                relative(ours[0], theirs[0]).abs() < 1e-9,
                "{question}: mass {ours:?} {theirs:?}"
            );
            assert!(
                (ours[1] - theirs[1] - apart_m).abs() < 1e-6,
                "{question}: center {} m apart, not {apart_m}",
                ours[1] - theirs[1]
            );
            assert!(warnings.is_empty(), "{question}: {warnings:?}");

            let document = probe["document"].as_str().expect("the probe's document");
            let parsed = ork::read(document.as_bytes()).expect("a probe reads");
            let flags = probe["override_flags"].as_object().expect("the flags");
            assert!(flags.len() >= 3, "{question}: {flags:?}");
            for (id, recorded) in flags {
                let element = with_id(&parsed.value.document.root, id).expect("the part");
                let mut part_warnings = Vec::new();
                let overrides = ork::Values::new(element, "probe", &mut part_warnings).overrides();
                let flags_ours = [
                    overrides.subcomponents_mass,
                    overrides.subcomponents_cg,
                    overrides.subcomponents_cd,
                ]
                .map(Option::unwrap_or_default);
                let flags_theirs =
                    ["mass", "cg", "cd"].map(|k| recorded[k].as_bool().expect("a flag"));
                assert_eq!(flags_ours, flags_theirs, "{question}: {id}");
                assert!(part_warnings.is_empty(), "{question}: {part_warnings:?}");
            }
        }
    }

    /// The probes whose inertias are compared, with hpr's roll and pitch relative to OpenRocket's.
    const INERTIA: [(&str, [f64; 2]); 8] = [
        ("a mass override on a nose with a shoulder", [0.0, 0.0]),
        ("a mass override on a tube, not the part inside", [0.0, 0.0]),
        ("a mass override on the part inside only", [0.0, 0.0]),
        (
            "a mass override on a tube and the part inside",
            [-0.0693, -0.0667],
        ),
        (
            "a mass override on a tube and the part inside, which has its own",
            [-0.3713, -0.3724],
        ),
        (
            "a centre of gravity override on a tube and the part inside",
            [0.0, -0.0265],
        ),
        (
            "both overrides on a tube, the centre covering the part inside and the mass not",
            [0.0, -0.0010],
        ),
        (
            "both overrides on a tube, the mass covering the part inside and the centre not",
            [-0.0693, -0.0818],
        ),
    ];

    /// Inertia under a part's override is hpr's own rule, a departure written in ADR-061 (a
    /// stage's follows OpenRocket since ADR-340: [`STAGE_WHOLE`]). hpr scales a mass override's
    /// inertia with its mass, over everything the override covers, so the extra mass sits where
    /// the parts' does; OpenRocket scales only the overriding part's own inertia, keeps the
    /// inertias of the parts inside, and leaves the covered parts' masses out. For a center of gravity override that covers the
    /// parts inside, hpr moves the assembly whole; OpenRocket moves the part alone and adds the
    /// parts inside where they were. On a lone part both scale, and agree. The relative
    /// differences, hpr's to OpenRocket's, are pinned here as roll and pitch.
    #[test]
    fn inertia_under_an_override_departs_as_written() {
        let record = record();
        for (question, pinned) in INERTIA {
            let (ours, theirs, _) = both(probe(&record, question));
            let found = [2, 3].map(|k| (relative(ours[k], theirs[k]) * 1e4).round() / 1e4);
            assert_eq!(found, pinned, "{question}");
        }
    }

    /// The probes whose readings hpr takes from OpenRocket, where no rule of hpr's own is in play.
    const READINGS: [&str; 18] = [
        "a nose with no shoulder",
        "a nose with a walled shoulder",
        "a nose whose shoulder has no wall",
        "a nose whose shoulder has no wall, capped",
        "a filled nose whose shoulder has no wall",
        "a filled nose with a walled shoulder",
        "a transition whose shoulders have no wall",
        "a nose of no wall",
        "a transition of no wall",
        "a tube of no wall",
        "a tube holding an inner tube, a coupler and a lug of no wall",
        "a mass override on a nose of no wall",
        "a nose, a shoulder and a tube that write no thickness at all",
        "a narrower nose and tube that write no thickness at all",
        "a transition that writes no thickness at all",
        "a nose and a tube that name no material, with one part of each kind inside",
        "a transition, and more kinds inside a tube, that name no material",
        // Not a reading hpr takes: pinned below.
        "a tube holding an inner tube, a coupler and a lug that write no thickness",
    ];

    /// The gaps a reading probe shows, each pinned rather than hidden: a part's class, and how far
    /// hpr's is from OpenRocket's, as its mass relative to OpenRocket's and its station in meters.
    ///
    /// - An elliptical fin set: hpr's planform is the exact ellipse, `π c h / 4`; OpenRocket's
    ///   weighs 0.18% less, which matches a 30-sided polygon inscribed at equal angles,
    ///   `(π/30) / sin(π/30) − 1`, to 13 digits: an inference from its output, not its source
    ///   (M2.2b2, with the fins).
    const PART_GAPS: [(&str, f64, f64); 1] = [("EllipticalFinSet", 0.001830, 0.0)];

    /// hpr reads OpenRocket's words for walls, shoulders and materials as OpenRocket 24.12 does
    /// (ADR-061): a wall or a shoulder of no thickness weighs nothing, capped or not, on a filled
    /// nose or a hollow one, and so does an inner tube, coupler or lug of no wall; a nose,
    /// transition or tube that writes no thickness has a 2 mm wall, and a shoulder that writes none
    /// has no wall; a part that names no material is made of OpenRocket's cardboard, ripstop nylon,
    /// elastic cord or (a rail button) Delrin; and a mass override on a part that weighs nothing is
    /// a point mass at the middle of its length, unless the part is packed (ADR-063, below). So the
    /// mass and the center of mass agree, part by part as well as whole, and nothing is warned of;
    /// where no fin, rail button or recovery part is in the probe, the inertias agree as well.
    ///
    /// The worst mass is a transition's, 2.9e-6 from OpenRocket's (hpr measures its wall normal to
    /// the surface); the worst center, 1.5e-7 m. The bounds are a few times those. The two gaps in
    /// [`PART_GAPS`] are pinned, and so is the one reading hpr does not take: an inner tube or lug
    /// that writes no thickness, which OpenRocket gives a wall of its own (0.5 mm on the 20 mm
    /// inner tube, 1 mm on the 5 mm lug, none on the coupler) and hpr reads as none, with a warning.
    #[test]
    fn walls_shoulders_and_unnamed_materials_read_as_openrocket_does() {
        let record = record();
        for question in READINGS {
            let probe = probe(&record, question);
            let unwritten = question.ends_with("that write no thickness");
            let (ours, theirs, warnings) = both(probe);
            if unwritten {
                assert_eq!(warnings.len(), 3, "{question}: {warnings:?}");
            } else {
                assert!(warnings.is_empty(), "{question}: {warnings:?}");
            }
            if theirs[0] == 0.0 {
                // A structure that weighs nothing has no center to compare.
                assert_eq!(ours[0], 0.0, "{question}");
                assert!(ours[1].is_finite(), "{question}");
                continue;
            }
            let (layout, _) = hpr(probe);
            // The whole is the parts: whatever the parts' gaps add up to, and nothing more.
            let mut gap_kg = 0.0;
            let mut gap_moment = 0.0;
            let mut plain = true;
            for part in probe["parts"].as_array().expect("parts") {
                let class = part["class"].as_str().expect("a class");
                if matches!(class, "Rocket" | "AxialStage") {
                    continue; // they weigh nothing of their own, and hpr lays out no part for them
                }
                let id = part["id"].as_str().expect("an id");
                let (_, placed) = layout
                    .find(id)
                    .unwrap_or_else(|| panic!("{question}: no part {id} in hpr"));
                let mass = part["mass_kg"].as_f64().expect("a mass");
                let station = part["cm_x_m"].as_f64().expect("a station");
                plain &= !matches!(
                    class,
                    "TrapezoidFinSet"
                        | "EllipticalFinSet"
                        | "FreeformFinSet"
                        | "RailButton"
                        | "Parachute"
                        | "Streamer"
                        | "ShockCord"
                );
                let (mass_gap, station_gap) =
                    if unwritten && matches!(class, "InnerTube" | "LaunchLug") {
                        // OpenRocket's own wall, which hpr does not give: all of the part's mass.
                        (-1.0, 0.0)
                    } else {
                        PART_GAPS
                            .iter()
                            .find(|(kind, _, _)| *kind == class)
                            .map_or((0.0, 0.0), |(_, m, z)| (*m, *z))
                    };
                if mass == 0.0 {
                    assert_eq!(placed.own.mass_kg, 0.0, "{question}: {id}");
                    continue;
                }
                let found = relative(placed.own.mass_kg, mass);
                assert!(
                    (found - mass_gap).abs() < 1e-5,
                    "{question}: {id} is {found} from OpenRocket's mass, not {mass_gap}"
                );
                if placed.own.mass_kg > 0.0 {
                    let apart_m = -placed.own.cg_m.z - station;
                    assert!(
                        (apart_m - station_gap).abs() < 1e-6,
                        "{question}: {id} is {apart_m} m from OpenRocket's station"
                    );
                }
                gap_kg += placed.own.mass_kg - mass;
                gap_moment += placed.own.mass_kg * (-placed.own.cg_m.z) - mass * station;
            }
            assert!(
                (ours[0] - theirs[0] - gap_kg).abs() < 1e-5 * theirs[0],
                "{question}: mass {ours:?} {theirs:?}"
            );
            let expected_m = (theirs[0] * theirs[1] + gap_moment) / (theirs[0] + gap_kg);
            assert!(
                (ours[1] - expected_m).abs() < 1e-6,
                "{question}: center {ours:?} {theirs:?}"
            );
            if plain && !unwritten {
                for k in [2, 3] {
                    let (a, b) = (ours[k], theirs[k]);
                    assert!(
                        (a - b).abs() <= 1e-5 * b.abs().max(1e-12),
                        "{question}: inertia {ours:?} {theirs:?}"
                    );
                }
            }
        }
    }

    /// The probes of one tube and one part (M2.2b2, [ADR-062][adr-062]), each with how far hpr's
    /// structure is from OpenRocket's: the mass (relative), the center of mass (meters, hpr's less
    /// OpenRocket's), the roll inertia (relative) with OpenRocket's fin rule on OpenRocket's own fin
    /// mass in place of hpr's ([`super::openrocket_fin_set_roll_kg_m2`]), and the pitch inertia
    /// (relative). Each is pinned to three figures, and a zero to 1e-12. The tube alone is
    /// OpenRocket's, so each row is its one part's:
    ///
    /// - A bulkhead, centering ring, inner tube, mass component, parachute (under an override too),
    ///   shock cord and streamer: OpenRocket's in all four.
    /// - A fin set: its roll is OpenRocket's rule exactly, whatever its outline, section, tab or
    ///   fillets, but for an ellipse (OpenRocket's is a 30-sided polygon) and a cant (−2.66e-5).
    ///   Its mass is OpenRocket's but for a rounded or airfoil section
    ///   ([`a_fin_section_is_weighed_as_pinned`]), an ellipse, and a cant (−4.19e-5, not traced).
    ///   Its pitch inertia is apart by up to 0.11% where the masses agree (0.406% on a single fin,
    ///   below): OpenRocket's pitch rule for fins is not measured here.
    /// - Fillets (M2.2e7, [ADR-096][adr-096]): OpenRocket's in mass and center to 1e-15 (held
    ///   here to 1e-12), in their own material or cardboard's when none is named, on any outline,
    ///   count or tube; before, hpr left them out (−0.808% and −2.79% of the probe's mass at 5 and
    ///   10 mm). The pitch inertia is apart by −0.0077% to −0.638%, largest with the 30 mm fillets,
    ///   and +0.425% on a single fin: hpr's is the exact prism, and OpenRocket's pitch rule for fins
    ///   is not measured.
    /// - A rail button, one or a row, from any end: OpenRocket's in mass and center (#151), its
    ///   inertias apart by 7.16e-6 and 9.23e-5 (one), 1.43e-5 and 4.99e-4 (two).
    /// - A launch lug: its pitch inertia is apart by 3.13e-4.
    /// - A packed part that writes no packed size, or only half of one: OpenRocket packs it 25 mm
    ///   long and 12.5 mm in radius, whatever the tube, and so does hpr now (ADR-063; before, hpr
    ///   read zero and was 0.611 mm off in the center, −0.167% in roll).
    /// - A packed part that weighs nothing, under a mass override: OpenRocket spreads the override
    ///   over its packing, `m r²/2` in roll, and so does hpr now (ADR-063; before, a point mass,
    ///   −0.805%).
    /// - A single fin: the rule about the fin's own center, `m hₑ²/12`, agrees; its pitch is
    ///   apart by 0.406%.
    /// - A 3-ring clustered inner tube: hpr reads all three tubes (M1.9b), so the mass and center
    ///   agree; the roll inertia is +5.11% and the pitch +0.273%, the tubes' parallel-axis terms
    ///   `3 m d²` and half of it, which OpenRocket leaves out (ADR-075). Before M1.9b hpr read one
    ///   tube: −12.85% mass, +5.95 mm center, −2.43% roll and −3.68% pitch.
    ///
    /// [adr-062]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-062-fins-and-rail-buttons-against-openrocket-roll-inertia-explained-2026-09-21
    /// [adr-064]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-064-clusters-fillets-and-unread-parts-remain-visible-departures-2026-09-22
    /// [adr-096]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-096-fin-fillets-and-an-automatic-radius-inside-a-nose-cone-read-as-openrocket-reads-them-2026-09-28
    const ALONE: [(&str, [f64; 4]); 50] = [
        ("a tube and a bulkhead", [0.0, 0.0, 0.0, 0.0]),
        (
            "a tube and a canted fin set",
            [-4.19e-5, -4.54e-6, -2.66e-5, 7.58e-5],
        ),
        ("a tube and a centering ring", [0.0, 0.0, 0.0, 0.0]),
        (
            "a tube and a fin set of airfoil section",
            [-0.0165, 0.000935, 0.0, -0.00488],
        ),
        (
            "a tube and a fin set of rounded section",
            [0.00014, -1.24e-5, 0.0, 7.37e-5],
        ),
        (
            "a tube and a fin set of square section",
            [0.0, 0.0, 0.0, 4.57e-5],
        ),
        ("a tube and a fin set with a tab", [0.0, 0.0, 0.0, -0.00109]),
        (
            "a tube and a fin set with fillets",
            [0.0, 0.0, 0.0, -0.00035],
        ),
        (
            "a tube and a fin set with wider fillets",
            [0.0, 0.0, 0.0, -0.00129],
        ),
        (
            "a tube and a fin set with fillets of 30 mm",
            [0.0, 0.0, 0.0, -0.00638],
        ),
        (
            "a tube and a fin set with fillets of their own material",
            [0.0, 0.0, 0.0, -0.000749],
        ),
        (
            "a tube and a fin set with fillets that name no material",
            [0.0, 0.0, 0.0, -0.000223],
        ),
        (
            "a tube and a single fin with fillets",
            [0.0, 0.0, 7.78e-6, 0.00425],
        ),
        (
            "a tube and four fins of rounded section with fillets",
            [0.000179, -1.52e-5, 0.0, -0.000428],
        ),
        (
            "a tube and a freeform fin set with fillets",
            [0.0, 0.0, 0.0, -7.74e-5],
        ),
        (
            "a wider tube and a fin set with fillets",
            [0.0, 0.0, 0.0, -0.00123],
        ),
        ("a tube and a freeform fin set", [0.0, 0.0, 0.0, 4.57e-5]),
        ("a tube and a launch lug", [0.0, 0.0, 0.0, 0.000313]),
        ("a tube and a mass component", [0.0, 0.0, 0.0, 0.0]),
        ("a tube and a parachute", [0.0, 0.0, 0.0, 0.0]),
        (
            "a tube and a parachute that writes no packed size",
            [0.0, 0.0, 0.0, 0.0],
        ),
        (
            "a tube and a parachute that writes only a packed length",
            [0.0, 0.0, 0.0, 0.0],
        ),
        (
            "a tube and a parachute that writes only a packed radius",
            [0.0, 0.0, 0.0, 0.0],
        ),
        (
            "a tube and a streamer that writes no packed size",
            [0.0, 0.0, 0.0, 0.0],
        ),
        (
            "a tube and a shock cord that writes no packed size",
            [0.0, 0.0, 0.0, 0.0],
        ),
        (
            "a tube and a mass component that writes no packed size",
            [0.0, 0.0, 0.0, 0.0],
        ),
        (
            "a tube and a mass component of no mass, under a mass override",
            [0.0, 0.0, 0.0, 0.0],
        ),
        (
            "a tube and a shock cord of no length, under a mass override",
            [0.0, 0.0, 0.0, 0.0],
        ),
        (
            "a wider tube and a parachute that writes no packed size",
            [0.0, 0.0, 0.0, 0.0],
        ),
        (
            "a narrow tube and a parachute that writes no packed size",
            [0.0, 0.0, 0.0, 0.0],
        ),
        (
            "a tube and a parachute with a mass override",
            [0.0, 0.0, 0.0, 0.0],
        ),
        ("a tube and a rail button", [0.0, 0.0, 7.16e-6, 9.23e-5]),
        (
            "a tube and a rail button from the bottom",
            [0.0, 0.0, 7.16e-6, 9.23e-5],
        ),
        (
            "a tube and a rail button from the middle",
            [0.0, 0.0, 7.16e-6, 9.24e-5],
        ),
        (
            "a tube and a row of two rail buttons from the bottom",
            [0.0, 0.0, 1.43e-5, 0.000497],
        ),
        (
            "a tube and a row of two rail buttons from the middle",
            [0.0, 0.0, 1.43e-5, 0.000499],
        ),
        (
            "a tube and a row of two rail buttons from the top",
            [0.0, 0.0, 1.43e-5, 0.000499],
        ),
        ("a tube and a shock cord", [0.0, 0.0, 0.0, 0.0]),
        ("a tube and a streamer", [0.0, 0.0, 0.0, 0.0]),
        (
            "a tube and a thicker fin set of airfoil section",
            [-0.0305, 0.00155, 0.0, -0.00842],
        ),
        (
            "a tube and an elliptical fin set",
            [0.000188, -1.69e-5, 0.000122, -0.000328],
        ),
        ("a tube and an inner tube", [0.0, 0.0, 0.0, 0.0]),
        (
            "a tube and a clustered inner tube",
            [0.0, 0.0, 0.0511, 0.00273],
        ),
        ("a tube and rectangular fins", [0.0, 0.0, 0.0, 2.3e-6]),
        (
            "a tube and rectangular fins of twice the chord",
            [0.0, 0.0, 0.0, 4.49e-6],
        ),
        (
            "a tube and rectangular fins of twice the span",
            [0.0, 0.0, 0.0, 4.2e-6],
        ),
        ("a tube and a single fin", [0.0, 0.0, 0.0, 0.00406]),
        (
            "a tube and a parachute of no canopy, under a mass override",
            [0.0, 0.0, 0.0, 0.0],
        ),
        ("a tube and triangular fins", [0.0, 0.0, 0.0, 0.00028]),
        ("a wider tube and rectangular fins", [0.0, 0.0, 0.0, 1e-6]),
    ];

    #[test]
    fn each_part_alone_is_openrocket_s_or_pinned() {
        let record = record();
        for (question, pinned) in ALONE {
            let probe = probe(&record, question);
            let (ours, theirs, warnings) = both(probe);
            assert!(warnings.is_empty(), "{question}: {warnings:?}");
            let (layout, _) = hpr(probe);
            let mut roll = ours[2];
            for part in probe["parts"].as_array().expect("parts") {
                let Some((_, placed)) = part["id"].as_str().and_then(|id| layout.find(id)) else {
                    continue;
                };
                if let Part::FinSet(fins) = &placed.part {
                    let mass_kg = part["mass_kg"].as_f64().expect("a mass");
                    let radius_m = placed.body_radius_m.expect("fins sit on a tube");
                    let rule = super::openrocket_fin_set_roll_kg_m2(fins, radius_m, mass_kg)
                        .expect("three fins");
                    roll += rule - placed.own.inertia_kg_m2.z_axis.z;
                }
            }
            let found = [
                relative(ours[0], theirs[0]),
                ours[1] - theirs[1],
                relative(roll, theirs[2]),
                relative(ours[3], theirs[3]),
            ];
            for (k, (found, pinned)) in found.iter().zip(pinned).enumerate() {
                let bound = if pinned == 0.0 {
                    1e-12
                } else {
                    5e-3 * pinned.abs()
                };
                assert!(
                    (found - pinned).abs() <= bound,
                    "{question}: quantity {k} is {found:e}, not {pinned:e}"
                );
            }
        }
    }

    /// The fin-tab probes (#1067): the words each writes, the method OpenRocket 24.12 applies,
    /// where it puts the tab's front edge, m aft of the root's leading edge, and the two words it
    /// saves the place with. The last probe's two numbers differ: OpenRocket applies the second
    /// and saves it in both.
    const TAB_PLACES: [(&str, &str, f64, [&str; 2]); 9] = [
        ("`center`", "MIDDLE", 0.045, ["center", "middle"]),
        ("`end`", "BOTTOM", 0.07, ["end", "bottom"]),
        ("`absolute`", "ABSOLUTE", 0.02, ["center", "absolute"]),
        ("`after`", "AFTER", 0.03, ["center", "after"]),
        (
            "`center`, then `absolute`",
            "ABSOLUTE",
            0.02,
            ["center", "absolute"],
        ),
        (
            "`absolute`, then `center`",
            "MIDDLE",
            0.045,
            ["center", "middle"],
        ),
        (
            "`front`, then `center`",
            "MIDDLE",
            0.045,
            ["center", "middle"],
        ),
        ("`center`, then `front`", "TOP", 0.02, ["front", "top"]),
        (
            "`front` at 10 mm, then `top` at 20 mm",
            "TOP",
            0.02,
            ["front", "top"],
        ),
    ];

    /// The question each fin-tab probe asks.
    fn tab_question(place: &str) -> String {
        format!("a tube and a fin set with a tab placed by {place}")
    }

    /// The mass-override probes (#916): the part, it as OpenRocket saves it, and it saved with the
    /// override cleared.
    const MASS_OVERRIDES: [&str; 3] = [
        "a tube and a mass component of 0.1 kg under a 0.5 kg override",
        "a tube and a mass component as OpenRocket saves one under an override",
        "a tube and a mass component as OpenRocket saves one whose override was cleared",
    ];

    /// #1067: OpenRocket 24.12 places a fin tab by the last `<tabposition>` a file writes, and
    /// each word measures from where `hpr_io::ork`'s reader says. On each probe, a 50 mm tab 20 mm
    /// from each word in turn on a 0.1 m root (70 mm ahead of `after`, to keep the tab on the
    /// root), HPR Sim's tab starts at the front edge OpenRocket gives (to 1e-12 m), and the
    /// probe's mass and center of mass are OpenRocket's (to 1e-12).
    /// Before, the reader took the first copy and refused `absolute` and `after`: the `center`
    /// then `absolute` pair OpenRocket writes for an `absolute` tab sat 25 mm aft of OpenRocket's.
    #[test]
    fn a_fin_tab_is_where_openrocket_puts_it() {
        let record = record();
        let fins_id = "00000000-0000-4000-8000-000000000005";
        let asked = record["probes"]
            .as_object()
            .expect("probes")
            .keys()
            .filter(|question| question.starts_with("a tube and a fin set with a tab placed by"))
            .count();
        assert_eq!(
            asked,
            TAB_PLACES.len(),
            "a tab probe this test doesn't hold"
        );
        // The probe of one tab placed by `front`, read with the other readings, is applied as
        // `top` with the tab 20 mm aft of the root's leading edge and saved as `front`, then `top`.
        let single = &record["probes"]["a tube and a fin set with a tab"];
        assert_eq!(single["tabs"][fins_id]["method"], "TOP");
        assert_eq!(single["tabs"][fins_id]["front_edge_m"], 0.02);
        assert_eq!(
            single["saved_tabs"][fins_id],
            serde_json::json!([["front", "0.02"], ["top", "0.02"]])
        );
        for (place, method, front_edge_m, saved) in TAB_PLACES {
            let question = tab_question(place);
            let probe = probe(&record, &question);
            let theirs = &probe["tabs"][fins_id];
            assert_eq!(theirs["method"], method, "{question}");
            // OpenRocket saves the place twice, the older word first, with one number.
            let copies = probe["saved_tabs"][fins_id]
                .as_array()
                .expect("the saved copies");
            let words: Vec<&str> = copies.iter().filter_map(|copy| copy[0].as_str()).collect();
            assert_eq!(words, saved, "{question}");
            assert_eq!(copies[0][1], copies[1][1], "{question}");
            let edge = theirs["front_edge_m"].as_f64().expect("a front edge");
            assert!((edge - front_edge_m).abs() < 1e-12, "{question}: {edge}");
            let (ours, theirs, warnings) = both(probe);
            assert!(warnings.is_empty(), "{question}: {warnings:?}");
            let (layout, _) = hpr(probe);
            let Some((_, placed)) = layout.find(fins_id) else {
                panic!("{question}: no fins");
            };
            let Part::FinSet(fins) = &placed.part else {
                panic!("{question}: not a fin set");
            };
            let offset_m = fins.tab.as_ref().expect("a tab").offset_m;
            assert!((offset_m - edge).abs() < 1e-12, "{question}: {offset_m} m");
            assert!(
                relative(ours[0], theirs[0]).abs() < 1e-12,
                "{question}: mass"
            );
            assert!((ours[1] - theirs[1]).abs() < 1e-12, "{question}: center");
        }
    }

    /// #916 ([openrocket/openrocket#3398]): OpenRocket 24.12 saves a mass component under an
    /// override with the override's value in `<mass>` too. A 0.1 kg part under a 0.5 kg override
    /// is written `<overridemass>0.5`, then `<mass>0.5`, so the part's own 0.1 kg is gone from the
    /// file: cleared before the save it flies 0.1 kg, but cleared in the saved file it flies
    /// 0.5 kg. HPR Sim reads `<mass>` as the part's own mass and `<overridemass>` as the override,
    /// as OpenRocket does, so on all three probes (the part, it as saved, and it saved with the
    /// override cleared) its mass and center of mass are OpenRocket's.
    ///
    /// [openrocket/openrocket#3398]: https://github.com/openrocket/openrocket/issues/3398
    #[test]
    fn a_mass_override_saved_into_the_mass_is_read_as_openrocket_reads_it() {
        let record = record();
        let id = "00000000-0000-4000-8000-000000000017";
        let tags = |probe: &Value, key: &str| -> Vec<(String, String)> {
            probe[key][id]
                .as_array()
                .expect("the tags written")
                .iter()
                .map(|pair| {
                    let text = |k: usize| pair[k].as_str().expect("a word").to_owned();
                    (text(0), text(1))
                })
                .collect()
        };
        let pairs = |list: &[(&str, &str)]| -> Vec<(String, String)> {
            list.iter()
                .map(|(tag, text)| ((*tag).to_owned(), (*text).to_owned()))
                .collect()
        };
        let saved_overridden = pairs(&[
            ("overridemass", "0.5"),
            ("overridesubcomponentsmass", "false"),
            ("mass", "0.5"),
        ]);
        for (question, own_kg, override_kg, saved, cleared) in [
            (
                MASS_OVERRIDES[0],
                0.1,
                Some(0.5),
                saved_overridden.clone(),
                Some(pairs(&[("mass", "0.1")])),
            ),
            (
                MASS_OVERRIDES[1],
                0.5,
                Some(0.5),
                saved_overridden.clone(),
                Some(pairs(&[("mass", "0.5")])),
            ),
            (
                MASS_OVERRIDES[2],
                0.5,
                None,
                pairs(&[("mass", "0.5")]),
                None,
            ),
        ] {
            let probe = probe(&record, question);
            assert_eq!(tags(probe, "saved_mass_component"), saved, "{question}");
            match cleared {
                Some(cleared) => assert_eq!(
                    tags(probe, "saved_mass_component_cleared"),
                    cleared,
                    "{question}"
                ),
                None => assert!(probe["saved_mass_component_cleared"].is_null()),
            }
            let document = probe["document"].as_str().expect("the probe's document");
            let read = ork::read(document.as_bytes()).expect("a probe reads");
            let rocket = ork::rocket(&read.value.document).value;
            let part = rocket.stages[0].components[0]
                .children
                .iter()
                .find(|child| child.id == id)
                .expect("the mass component");
            let Part::MassComponent(mass) = &part.part else {
                panic!("{question}: not a mass component");
            };
            assert_eq!(mass.mass_kg, own_kg, "{question}");
            assert_eq!(part.overrides.mass_kg, override_kg, "{question}");
            let (ours, theirs, warnings) = both(probe);
            assert!(warnings.is_empty(), "{question}: {warnings:?}");
            assert!(
                relative(ours[0], theirs[0]).abs() < 1e-12,
                "{question}: mass"
            );
            assert!((ours[1] - theirs[1]).abs() < 1e-9, "{question}: center");
            let tube_kg = 0.307_876_080_051_800_2;
            assert!(
                (theirs[0] - tube_kg - 0.5).abs() < 1e-12,
                "{question}: {theirs:?}"
            );
        }
    }

    /// hpr's own fin roll inertia against OpenRocket's, set by set: the departure
    /// [ADR-062][adr-062] keeps. OpenRocket's set is its structure's roll inertia less everything
    /// else, which is hpr's (every other part of these probes is OpenRocket's to 1e-15). Pinned to
    /// three figures: the guide's table quotes them.
    ///
    /// [adr-062]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-062-fins-and-rail-buttons-against-openrocket-roll-inertia-explained-2026-09-21
    #[test]
    fn hpr_s_own_fin_roll_departs_as_pinned() {
        let record = record();
        let departures = [
            ("a tube and rectangular fins", 0.000_129),
            ("a tube and a fin set of square section", 0.0241),
            ("a tube and triangular fins", -0.0214),
            ("a tube and a fin set with a tab", -0.0512),
        ];
        for (question, pinned) in departures {
            let probe = probe(&record, question);
            let (ours, theirs, _) = both(probe);
            let (layout, _) = hpr(probe);
            let fins = layout
                .components
                .iter()
                .find(|placed| matches!(placed.part, Part::FinSet(_)))
                .expect("a fin set");
            let hpr_fins = fins.own.inertia_kg_m2.z_axis.z;
            let their_fins = theirs[2] - (ours[2] - hpr_fins);
            let found = relative(hpr_fins, their_fins);
            assert!(
                (found - pinned).abs() <= 5e-3 * pinned.abs(),
                "{question}: {found:e}, not {pinned:e}"
            );
        }
    }

    /// OpenRocket weighs a fin set as its outline times its thickness times a factor for its
    /// section, whatever the thickness: 1 for square, 0.99 for rounded and 0.85 for airfoil (read from
    /// its output, at 3 mm and 6 mm for the airfoil). hpr integrates the section: a rounded edge is a
    /// semicircle, and an airfoil is NACA's four-digit section, `0.6851 t c` (Abbott and von
    /// Doenhoff). hpr keeps its own ([ADR-062][adr-062]); the ratios are pinned.
    ///
    /// [adr-062]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-062-fins-and-rail-buttons-against-openrocket-roll-inertia-explained-2026-09-21
    #[test]
    fn a_fin_section_is_weighed_as_pinned() {
        let record = record();
        let fins = |question: &str| -> (f64, f64) {
            let probe = probe(&record, question);
            let (layout, _) = hpr(probe);
            let theirs = probe["parts"]
                .as_array()
                .expect("parts")
                .iter()
                .find(|part| part["class"] == "TrapezoidFinSet")
                .expect("a fin set");
            let id = theirs["id"].as_str().expect("an id");
            let (_, ours) = layout.find(id).expect("hpr's fin set");
            (
                ours.own.mass_kg,
                theirs["mass_kg"].as_f64().expect("a mass"),
            )
        };
        let square = fins("a tube and a fin set of square section");
        assert!((square.0 - square.1).abs() < 1e-15, "{square:?}");
        let sections = [
            (
                "a tube and a fin set of rounded section",
                1.0,
                0.99,
                0.991_416,
            ),
            (
                "a tube and a fin set of airfoil section",
                1.0,
                0.85,
                0.685_083,
            ),
            (
                "a tube and a thicker fin set of airfoil section",
                2.0,
                0.85,
                0.685_083,
            ),
        ];
        for (question, thickness, openrocket, ours) in sections {
            let (hpr, theirs) = fins(question);
            let slab = thickness * square.1;
            assert!(
                (theirs / slab - openrocket).abs() < 1e-12,
                "{question}: {}",
                theirs / slab
            );
            assert!(
                (hpr / slab - ours).abs() < 1e-6,
                "{question}: {}",
                hpr / slab
            );
        }
    }

    /// Loft's `demo-boattail.ork`, whose roll inertia is 2.64% from OpenRocket's, 0.093% with
    /// OpenRocket's fin rule in place of hpr's (`cargo xtask ork`). Its fins are elliptical, and
    /// OpenRocket's ellipse is a 30-sided polygon, of `sin(π/30) / (π/30)` the area and so the
    /// mass: with that in the rule too, the two are 1.5e-6 apart. The design and OpenRocket's
    /// record of it are both committed (ADR-060).
    #[test]
    fn the_loft_boattail_s_roll_is_the_rule_on_openrocket_s_ellipse() {
        let text = include_str!("../../../validation/fixtures/ork/openrocket-mass-loft-demo.json");
        let record: Value = serde_json::from_str(text).expect("the committed record is JSON");
        let file = "validation/fixtures/ork/loft-demo/demo-boattail.ork";
        let design = record["designs"]
            .as_array()
            .expect("designs")
            .iter()
            .find(|design| design["file"] == file)
            .expect("the boattail's record");
        let theirs = design["structure"]["ixx"].as_f64().expect("a roll inertia");
        let bytes = include_bytes!("../../../validation/fixtures/ork/loft-demo/demo-boattail.ork");
        let read = ork::read(bytes.as_slice()).expect("the design reads");
        let layout = ork::design(&read.value)
            .value
            .rocket
            .layout()
            .expect("it lays out");
        let polygon = (std::f64::consts::PI / 30.0).sin() / (std::f64::consts::PI / 30.0);
        let mut ours = layout.structure.inertia_kg_m2.z_axis.z;
        let mut fins = 0;
        for placed in &layout.components {
            let Part::FinSet(set) = &placed.part else {
                continue;
            };
            assert!(matches!(
                set.planform,
                hpr_design::fins::FinPlanform::Elliptical { .. }
            ));
            // The rule on the polygon: its mass, and its area in `hₑ² = A h / c_r`.
            let rule = super::rod_roll_kg_m2(
                set.count,
                set.planform.geometry().expect("an outline").area_m2 * polygon,
                set.planform.span_m(),
                set.planform.root_chord_m(),
                placed.body_radius_m.expect("fins sit on a tube"),
                placed.own.mass_kg * polygon,
            )
            .expect("three fins");
            ours += rule - placed.own.inertia_kg_m2.z_axis.z;
            fins += 1;
        }
        assert_eq!(fins, 1);
        let apart = relative(ours, theirs);
        assert!(apart.abs() < 2e-6, "{apart:e}");
    }

    fn pods() -> Value {
        let text = include_str!("../../../validation/fixtures/ork/openrocket-pods.json");
        serde_json::from_str(text).expect("the committed record is JSON")
    }

    /// Every part inside every pod OpenRocket 24.12 was asked about sits where OpenRocket puts it:
    /// each copy across the axis to 1e-15 m, with OpenRocket's `(y, z)` read as hpr's `(x, y)`,
    /// and along it to 1e-15 m. That holds the reader's distance from the axis for each
    /// `radiusoffset` method (`relative`, `surface`, `free`), a pod whose widest part is in its
    /// middle, one, two and three pods, a negative angle, every angle method, and a pod set placed
    /// from its tube's bottom (M1.13b). A pod of no length holds its fins and its lug on a tube of
    /// its own radius, most often none, turned with the pod: each fin's root and the lug's axis are
    /// where OpenRocket puts them, matched as sets, since OpenRocket lists a fin set's fins across
    /// its pods in an order of its own. On a tube 10 mm in radius, two pods at 30° with three fins
    /// each at 20° show every fin turned with its pod (M1.13b2).
    #[test]
    fn every_pod_is_where_openrocket_puts_it() {
        let record = pods();
        let probes = record["probes"].as_object().expect("probes");
        assert_eq!(probes.len(), 18);
        for (question, probe) in probes {
            let (layout, warnings) = hpr(probe);
            if question.ends_with("its mass overridden to 0.1 kg") {
                assert_eq!(warnings.len(), 1, "{question}: {warnings:?}");
                assert!(warnings[0].contains("at the rocket's tip"), "{warnings:?}");
            } else {
                assert!(warnings.is_empty(), "{question}: {warnings:?}");
            }
            let mut inside = 0;
            for (id, theirs) in probe["components"].as_object().expect("components") {
                let Some((_, placed)) = layout.find(id) else {
                    continue;
                };
                if !in_a_pod(&layout, id) {
                    continue;
                }
                inside += 1;
                let theirs: Vec<[f64; 3]> = theirs["locations_m"]
                    .as_array()
                    .expect("locations")
                    .iter()
                    .map(|l| {
                        let at = |k: usize| l[k].as_f64().expect("a number");
                        [at(1), at(2), at(0)]
                    })
                    .collect();
                let ours = where_hpr_puts(placed);
                assert_eq!(ours.len(), theirs.len(), "{question}: {id}");
                let near = |a: &[f64; 3], b: &[f64; 3]| {
                    (a[0] - b[0]).hypot(a[1] - b[1]) <= 1e-15 && (a[2] - b[2]).abs() <= 1e-15
                };
                if matches!(placed.part, Part::FinSet(_)) {
                    let mut left = ours.clone();
                    for place in &theirs {
                        let k = left.iter().position(|o| near(o, place));
                        let k = k.unwrap_or_else(|| panic!("{question}: {id} {place:?} {ours:?}"));
                        left.swap_remove(k);
                    }
                } else {
                    for (o, t) in ours.iter().zip(&theirs) {
                        assert!(near(o, t), "{question}: {id} {o:?} vs {t:?}");
                    }
                }
            }
            let least = if question.starts_with("an empty") {
                0
            } else {
                2
            };
            assert!(inside >= least, "{question}: {inside} parts in the pod");
        }
    }

    /// Whether the part `id` hangs, at any depth, from a pod set.
    fn in_a_pod(layout: &Layout, id: &str) -> bool {
        let mut at = layout.find(id).expect("the part").1.parent;
        while let Some(index) = at {
            let parent = &layout.components[index];
            if matches!(parent.part, Part::PodSet(_)) {
                return true;
            }
            at = parent.parent;
        }
        false
    }

    /// Where hpr puts a part in a pod, as OpenRocket's component locations name it: `[x, y]`
    /// across the axis and the station along it, for every copy. A body component is its fore
    /// end on its pod's axis; a fin is its root's leading edge, on its tube's surface at its own
    /// angle; a lug is its axis's fore end, its own radius out from its tube's surface. What a pod
    /// holds turns with its pod.
    fn where_hpr_puts(placed: &hpr_design::tree::PlacedComponent) -> Vec<[f64; 3]> {
        let fore = placed.fore_station_m;
        let out = |offset: [f64; 2], radius: f64, angle: f64| {
            [
                offset[0] + radius * angle.cos(),
                offset[1] + radius * angle.sin(),
                fore,
            ]
        };
        let body = placed.body_radius_m.unwrap_or_default();
        let mut places = Vec::new();
        for copy in &placed.copies {
            match &placed.part {
                Part::FinSet(set) => {
                    let step = std::f64::consts::TAU / f64::from(set.count);
                    for k in 0..set.count {
                        let angle = copy.roll_rad + set.base_angle_rad + step * f64::from(k);
                        places.push(out(copy.offset_m, body, angle));
                    }
                }
                Part::LaunchLug(lug) => {
                    let angle = copy.roll_rad + lug.angle_rad;
                    places.push(out(copy.offset_m, body + lug.outer_radius_m, angle));
                }
                _ => places.push(out(copy.offset_m, 0.0, 0.0)),
            }
        }
        places
    }

    /// A design with pods weighs what OpenRocket 24.12 says, on every probe.
    ///
    /// - **Part by part.** Every part OpenRocket weighs in a pod, and the pod set itself, is found
    ///   in hpr with OpenRocket's mass, all its copies together, and its center along the axis: a
    ///   tube, a fin set or a lug within 2e-15, relative (9.5e-16 at worst), so each pod is
    ///   weighed where it sits (ADR-089), a pod of no length and an empty pod set weigh nothing,
    ///   and a pod's fins and lug weigh what OpenRocket's do. A pod's nose cone is 8.3e-8 from
    ///   OpenRocket's in mass and 4.0e-9 in its center, held within 1e-7 and 5e-9. OpenRocket
    ///   weighs a nose cone differently from hpr: the probes' own nose, on the airframe, is
    ///   5.10e-7 apart in mass and −4.64e-7 in its center, pinned here to 0.5%, and the
    ///   airframe's tube agrees to 2e-15.
    /// - **The whole.** The empty pod set's probe is the bare airframe: 1.17e-7 from OpenRocket's
    ///   in mass and −1.125e-7 in the center, relative, pinned. No probe's mass
    ///   or center is further from OpenRocket's than that, so no pod here adds a gap of its own.
    ///   The mass is within 1.2e-7 on every probe; the center within 1.1e-7 where the pods have
    ///   a length (M1.13b1's), and within 1.13e-7 where they have none and weigh little.
    /// - **Roll**, within 2e-9, with each fin set in a pod given OpenRocket's own roll inertia
    ///   about its pod's axis ([`super::openrocket_fin_set_roll_kg_m2`], ADR-062) in place of hpr's.
    /// - **Pitch.** OpenRocket gives one pitch inertia, the same number as `iyy` and `izz`. Where
    ///   the pods hold no fins it is hpr's inertia about `x_B` (OpenRocket's `y`) within 6.1e-7,
    ///   and so the mean across the axis only where the pods leave the two equal (three pods):
    ///   with one or two of M1.13b1's pods, OpenRocket's `izz` is not the inertia about its `z`
    ///   axis, and hpr's is, 0.3% to 1.1% apart. Where they hold fins, the gap about `x_B` is
    ///   pinned to 0.5% of itself, as on the airframe: OpenRocket's pitch rule for fins is not
    ///   measured.
    /// - **An override on an empty pod set.** OpenRocket adds its mass at the rocket's tip, on the
    ///   axis: its structure is the bare airframe's but 0.1 kg heavier, with the same first
    ///   moment and roll inertia. hpr's reader drops the override, with a warning, so hpr's is the
    ///   bare airframe exactly.
    #[test]
    fn pods_weigh_as_openrocket_s() {
        // Mass and center, relative: every tube, fin set and lug in a pod; a pod's nose cone.
        const PART: (f64, f64) = (2e-15, 2e-15);
        const NOSE: (f64, f64) = (1e-7, 5e-9);
        // hpr's pitch about `x_B` less OpenRocket's, relative, where the pods hold fins.
        const FIN_PITCH: [(&str, f64); 4] = [
            (
                "one pod of no length 0.01 in radius, relative 0.02, two fins at 90",
                3.35e-5,
            ),
            (
                "one pod of no length, relative 0.03, bottom 0.0, two fins at 90",
                9.35e-6,
            ),
            (
                "two pods of no length 0.01 in radius, relative 0.02, at 30, three fins at 20",
                2.58e-7,
            ),
            (
                "two pods of no length, relative 0.02, at 45, three fins",
                -9.05e-7,
            ),
        ];
        let pinned = |got: f64, want: f64| (got - want).abs() <= 0.005 * want.abs();
        let record = pods();
        let probes = record["probes"].as_object().expect("probes");
        let empty = &probes["an empty pod set, relative 0.004"];
        let (ours, theirs, _) = both(empty);
        let bare = [relative(ours[0], theirs[0]), relative(ours[1], theirs[1])];
        assert!(pinned(bare[0], 1.17e-7), "{bare:?}");
        assert!(pinned(bare[1], -1.125e-7), "{bare:?}");
        let (layout, _) = hpr(empty);
        let nose = &empty["parts"][0];
        assert_eq!(nose["class"], "NoseCone");
        let (_, placed) = layout.find(conventions_id(1)).expect("the nose");
        let apart = relative(
            placed.own.mass_kg,
            nose["mass_kg"].as_f64().expect("a mass"),
        );
        assert!(pinned(apart, 5.10e-7), "{apart:e}");
        let apart = relative(
            -placed.own.cg_m.z,
            nose["cm_x_m"].as_f64().expect("a station"),
        );
        assert!(pinned(apart, -4.64e-7), "{apart:e}");
        // The tube is OpenRocket's, so the nose is all of the bare airframe's gap.
        let tube = &empty["parts"][1];
        assert_eq!(tube["class"], "BodyTube");
        let (_, placed) = layout.find(conventions_id(2)).expect("the tube");
        let apart = relative(
            placed.own.mass_kg,
            tube["mass_kg"].as_f64().expect("a mass"),
        );
        assert!(apart.abs() < PART.0, "{apart:e}");

        for (question, probe) in probes {
            let (ours, theirs, _) = both(probe);
            let (layout, _) = hpr(probe);
            if question.ends_with("its mass overridden to 0.1 kg") {
                let (bare_ours, bare_theirs, _) = both(empty);
                assert_eq!(ours, bare_ours, "{question}");
                let mass = theirs[0] - bare_theirs[0];
                assert!((mass - 0.1).abs() < 1e-15, "{question}: {mass:e}");
                let moment = theirs[0] * theirs[1] - bare_theirs[0] * bare_theirs[1];
                assert!(moment.abs() < 1e-15, "{question}: {moment:e}");
                assert_eq!(theirs[2], bare_theirs[2], "{question}");
                continue;
            }
            let airframe = [conventions_id(1), conventions_id(2)];
            let mut weighed = 0;
            let mut in_pods = 0;
            for part in probe["parts"].as_array().expect("parts") {
                let id = part["id"].as_str().expect("an id");
                let class = part["class"].as_str().expect("a class");
                if matches!(class, "Rocket" | "AxialStage") || airframe.contains(&id) {
                    continue;
                }
                in_pods += 1;
                let (_, placed) = layout
                    .find(id)
                    .unwrap_or_else(|| panic!("{question}: no part {id} in hpr"));
                assert!(
                    in_a_pod(&layout, id) || matches!(placed.part, Part::PodSet(_)),
                    "{question}: {id}"
                );
                weighed += 1;
                let mass = part["mass_kg"].as_f64().expect("a mass");
                let own = placed.own;
                if mass == 0.0 {
                    assert_eq!(own.mass_kg, 0.0, "{question}: {id}");
                    continue;
                }
                let (mass_bound, center_bound) = if matches!(placed.part, Part::NoseCone(_)) {
                    NOSE
                } else {
                    PART
                };
                let apart = relative(own.mass_kg, mass);
                assert!(apart.abs() < mass_bound, "{question}: {id} mass {apart:e}");
                let station = part["cm_x_m"].as_f64().expect("a station");
                let apart = relative(-own.cg_m.z, station);
                assert!(
                    apart.abs() < center_bound,
                    "{question}: {id} center {apart:e}"
                );
            }
            assert_eq!(weighed, in_pods, "{question}");
            let holds_nothing = question.starts_with("an empty");
            let least = if holds_nothing { 1 } else { 3 };
            assert!(in_pods >= least, "{question}: {in_pods}");

            let of_length = !(holds_nothing || question.contains("of no length"));
            let center_bound = if of_length { 1.1e-7 } else { 1.13e-7 };
            for (k, bound) in [(0, 1.2e-7), (1, center_bound)] {
                let apart = relative(ours[k], theirs[k]);
                assert!(apart.abs() < bound, "{question}: quantity {k}, {apart:e}");
                assert!(
                    apart.abs() <= bare[k].abs(),
                    "{question}: quantity {k}, {apart:e}"
                );
            }

            let mut roll = ours[2];
            for placed in &layout.components {
                let Part::FinSet(set) = &placed.part else {
                    continue;
                };
                let radius = placed.body_radius_m.expect("fins sit on a tube");
                let one = placed
                    .part
                    .mass_properties(Some(radius))
                    .expect("a fin set");
                let copies = f64::from(u32::try_from(placed.copies.len()).expect("a few pods"));
                let rule = super::openrocket_fin_set_roll_kg_m2(set, radius, one.mass_kg)
                    .expect("two or more fins");
                roll += copies * (rule - one.inertia_kg_m2.z_axis.z);
            }
            let apart = relative(roll, theirs[2]);
            assert!(apart.abs() < 2e-9, "{question}: roll {apart:e}");

            let i = layout.structure.inertia_kg_m2;
            let pitch = probe["structure"]["iyy"].as_f64().expect("a number");
            assert_eq!(
                probe["structure"]["izz"].as_f64(),
                Some(pitch),
                "{question}"
            );
            let about_x = relative(i.x_axis.x, pitch);
            if let Some((_, want)) = FIN_PITCH.iter().find(|(q, _)| q == question) {
                assert!(pinned(about_x, *want), "{question}: {about_x:e}");
                continue;
            }
            assert!(
                !layout
                    .components
                    .iter()
                    .any(|c| matches!(c.part, Part::FinSet(_))),
                "{question}: fins not pinned"
            );
            assert!(about_x.abs() < 6.1e-7, "{question}: {about_x:e}");
            let about_y = relative(i.y_axis.y, pitch);
            if question.starts_with("three") {
                assert!(about_y.abs() < 6.1e-7, "{question}: {about_y:e}");
            } else if of_length {
                assert!((0.002..0.011).contains(&about_y), "{question}: {about_y:e}");
            }
        }
    }

    /// The probes' fixed ids, as `conventions.py` writes them.
    fn conventions_id(n: u32) -> &'static str {
        match n {
            1 => "00000000-0000-4000-8000-000000000001",
            2 => "00000000-0000-4000-8000-000000000002",
            _ => unreachable!("only the probes' nose and tube are asked for"),
        }
    }

    fn clusters() -> Value {
        let text = include_str!("../../../validation/fixtures/ork/openrocket-clusters.json");
        serde_json::from_str(text).expect("the committed record is JSON")
    }

    /// Every tube of every cluster OpenRocket 24.12 was asked about sits where OpenRocket puts it,
    /// to 1e-15 m: each of its fourteen patterns at scale 1, a scale, a rotation, a radial offset,
    /// and all three at once, with OpenRocket's `(y, z)` read as hpr's `(x, y)` (ADR-075). A
    /// pattern OpenRocket has no name for is one tube, as OpenRocket reads it, with a warning.
    #[test]
    fn every_tube_of_a_cluster_is_where_openrocket_puts_it() {
        let record = clusters();
        let patterns = record["patterns"].as_object().expect("patterns");
        assert_eq!(patterns.len(), 14);
        for name in patterns.keys() {
            assert!(
                record["probes"][format!("{name} at scale 1")].is_object(),
                "no probe of {name}"
            );
        }
        for (question, probe) in record["probes"].as_object().expect("probes") {
            let (layout, warnings) = hpr(probe);
            let unnamed = question == "a pattern OpenRocket has no name for";
            assert_eq!(
                warnings.len(),
                usize::from(unnamed),
                "{question}: {warnings:?}"
            );
            if unnamed {
                assert!(
                    warnings[0].contains("is not one of OpenRocket's cluster patterns"),
                    "{warnings:?}"
                );
            }
            for (id, tube) in probe["tubes"].as_object().expect("tubes") {
                let (_, placed) = layout.find(id).expect("the tube");
                let Part::InnerTube(inner) = &placed.part else {
                    panic!("{question}: {id} is not an inner tube");
                };
                let [x, y] = placed.part.axis_offset_m();
                let ours: Vec<[f64; 2]> = inner
                    .tubes_m()
                    .expect("finite")
                    .iter()
                    .map(|[u, v]| [x + u, y + v])
                    .collect();
                let theirs: Vec<[f64; 2]> = tube["instance_offsets_m"]
                    .as_array()
                    .expect("offsets")
                    .iter()
                    .map(|c| [c[1].as_f64().expect("y"), c[2].as_f64().expect("z")])
                    .collect();
                assert_eq!(ours.len(), theirs.len(), "{question}");
                assert_eq!(
                    tube["count"].as_u64(),
                    Some(ours.len() as u64),
                    "{question}"
                );
                for (ours, theirs) in ours.iter().zip(&theirs) {
                    let apart = (ours[0] - theirs[0]).hypot(ours[1] - theirs[1]);
                    assert!(apart <= 1e-15, "{question}: {ours:?} vs {theirs:?}");
                }
            }
        }
    }

    /// A cluster weighs what OpenRocket 24.12 says, but for the spread of its own tubes about the
    /// cluster's axis. The mass and center agree to 1e-12 on every probe: every tube counted, an
    /// engine block inside counted once in each tube, a mass override on the cluster its whole
    /// mass, and an automatic ring's bore the tube's own radius, as if the cluster were one tube on
    /// the axis. OpenRocket weighs a cluster's tubes stacked on its axis (a 3-ring at scale 1 and at
    /// 1.5 have the same inertias), while hpr places each where it is: so on every cluster on the
    /// body's axis, hpr's roll inertia is OpenRocket's plus `Σ m |c|²` over the tubes, `c` each
    /// tube's offset and `m` its mass, and the pitch inertia (the mean across the axis) plus half
    /// of it, to 1e-12, worked here by hand (ADR-075). Off the axis the roll rule still holds for a
    /// cluster, but three departures are left, pinned as measured, less the spread: a lone tube
    /// 10 mm off the axis, whose offset OpenRocket leaves out of both inertias, and the pitch of
    /// two clusters off the axis, 0.015% and 0.021%, which hpr has not traced.
    #[test]
    fn a_cluster_weighs_as_openrocket_s_but_for_its_tubes_spread() {
        const OFF_AXIS: [(&str, [f64; 2]); 3] = [
            (
                "an unclustered tube 10 mm off the axis at 30",
                [0.00303, 0.000164],
            ),
            ("a 2-row 10 mm off the axis at 30", [0.0, 0.00015]),
            (
                "a 3-ring 10 mm off the axis at 30, turned 20",
                [0.0, 0.000206],
            ),
        ];
        let record = clusters();
        for (question, probe) in record["probes"].as_object().expect("probes") {
            let (ours, theirs, _) = both(probe);
            assert!(
                relative(ours[0], theirs[0]).abs() <= 1e-12,
                "{question}: mass"
            );
            assert!((ours[1] - theirs[1]).abs() <= 1e-12, "{question}: center");
            let (layout, _) = hpr(probe);
            let mut spread = 0.0;
            for id in probe["tubes"].as_object().expect("tubes").keys() {
                let (_, placed) = layout.find(id).expect("the tube");
                let Part::InnerTube(inner) = &placed.part else {
                    panic!("{question}: {id} is not an inner tube");
                };
                let tubes = inner.tubes_m().expect("finite");
                let each_kg = placed.own.mass_kg / tubes.len() as f64;
                spread += tubes
                    .iter()
                    .map(|[u, v]| each_kg * (u * u + v * v))
                    .sum::<f64>();
            }
            // Roll and pitch less the spread, against OpenRocket's.
            let found = [
                relative(ours[2] - spread, theirs[2]),
                relative(ours[3] - spread / 2.0, theirs[3]),
            ];
            let pinned = OFF_AXIS
                .iter()
                .find(|(q, _)| q == question)
                .map_or([0.0, 0.0], |(_, pinned)| *pinned);
            for (k, (found, pinned)) in found.iter().zip(pinned).enumerate() {
                let bound = if pinned == 0.0 {
                    1e-12
                } else {
                    5e-3 * pinned.abs()
                };
                assert!(
                    (found - pinned).abs() <= bound,
                    "{question}: inertia {k} less the spread is {found:e}, not {pinned:e}"
                );
            }
        }
    }

    /// The cluster record was written by the script it names, from OpenRocket 24.12, and every
    /// probe in it is one the tests above read, which read them all.
    #[test]
    fn the_cluster_record_is_openrocket_s() {
        let record = clusters();
        assert_eq!(record["openrocket"], "24.12");
        assert_eq!(
            record["source"],
            "validation/oracles/openrocket/clusters.py"
        );
        assert!(record["probes"].as_object().expect("probes").len() >= 22);
    }

    /// The probes of an automatic outer radius inside a nose cone or transition, and of an inner
    /// tube written `auto` (M2.2e7).
    const BORES: [&str; 13] = [
        "a nose holding a coupler of automatic radius at its bottom",
        "an ogive nose holding a coupler of automatic radius at its bottom",
        "a nose holding a coupler of automatic radius past its base",
        "a nose with a shoulder, holding a coupler of automatic radius past its base",
        "a nose holding a long coupler of automatic radius from its middle",
        "a nose holding an engine block of automatic radius",
        "a nose holding a centering ring and a bulkhead of automatic radius",
        "a nose holding a coupler of automatic radius and a wall thicker than its bore",
        "a nose holding a coupler of automatic radius with a mass inside",
        "a transition holding a coupler of automatic radius",
        "a tube holding a coupler of automatic radius and a wall thicker than its bore",
        "a tube holding an inner tube of automatic radius",
        "a nose holding an inner tube of automatic radius",
    ];

    /// The one bore probe hpr refuses: a coupler at the tip, where the cone's wall meets the axis.
    const BORE_REFUSED: &str = "a nose holding a coupler of automatic radius at its tip";

    /// M2.2e7 ([ADR-096][adr-096]): inside a hollow nose cone or transition, an automatic outer
    /// radius is the parent's outer radius at the part's narrower end less its wall, the shoulder
    /// left out; a wall thicker than that is the tube solid, in a body tube too; and an
    /// `innertube` written `auto` keeps 9.5 mm, with no warning, as OpenRocket reads it. So every
    /// coupler, engine block, inner tube, ring and bulkhead weighs OpenRocket's mass to 1e-14 at
    /// OpenRocket's station to 1e-15.
    ///
    /// The nose cones and the transition carry the gaps their walls already had: 5.1e-7 of the
    /// cone's mass, 3.93e-5 of the ogive's and 2.85e-6 of the transition's, and centers within
    /// 2.5e-6 m (hpr measures a wall normal to the surface). One mass component is pinned apart: packed with an
    /// automatic radius inside the coupler, OpenRocket shortens it to 8.49 mm, keeping the volume
    /// of its 12.5 mm by 50 mm default, and hpr keeps its written 50 mm, 20.75 mm further aft of
    /// its center ([#186][i186]). A coupler at the tip, where the wall meets the axis, has no
    /// radius: OpenRocket weighs it as nothing, and hpr refuses the design.
    ///
    /// [adr-096]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-096-fin-fillets-and-an-automatic-radius-inside-a-nose-cone-read-as-openrocket-reads-them-2026-09-28
    /// [i186]: https://github.com/nrdptel/fusionspace-eridanus/issues/186
    #[test]
    fn an_automatic_radius_inside_a_nose_reads_as_openrocket_does() {
        let record = record();
        for question in BORES {
            let probe = probe(&record, question);
            let (layout, warnings) = hpr(probe);
            assert!(warnings.is_empty(), "{question}: {warnings:?}");
            for part in probe["parts"].as_array().expect("parts") {
                let class = part["class"].as_str().expect("a class");
                if matches!(class, "Rocket" | "AxialStage") {
                    continue;
                }
                let id = part["id"].as_str().expect("an id");
                let (_, placed) = layout
                    .find(id)
                    .unwrap_or_else(|| panic!("{question}: no part {id} in hpr"));
                let mass = part["mass_kg"].as_f64().expect("a mass");
                let station = part["cm_x_m"].as_f64().expect("a station");
                let (mass_bound, station_gap, station_bound) = match class {
                    "NoseCone" | "Transition" => (5e-5, 0.0, 5e-6),
                    "MassComponent" => (1e-15, 0.020755, 1e-6),
                    _ => (1e-14, 0.0, 1e-15),
                };
                let found = relative(placed.own.mass_kg, mass);
                assert!(
                    found.abs() <= mass_bound,
                    "{question}: {class} {id} is {found:e} from OpenRocket's mass"
                );
                let apart_m = -placed.own.cg_m.z - station;
                assert!(
                    (apart_m - station_gap).abs() <= station_bound,
                    "{question}: {class} {id} is {apart_m:e} m from OpenRocket's station"
                );
            }
        }

        let probe = probe(&record, BORE_REFUSED);
        let coupler = probe["parts"]
            .as_array()
            .expect("parts")
            .iter()
            .find(|part| part["class"] == "TubeCoupler")
            .expect("the coupler");
        assert_eq!(coupler["mass_kg"].as_f64(), Some(0.0));
        let document = probe["document"].as_str().expect("the probe's document");
        let read = ork::read(document.as_bytes()).expect("a probe reads");
        let error = ork::rocket(&read.value.document)
            .value
            .layout()
            .expect_err("a tube of no radius");
        assert!(
            matches!(
                &error,
                hpr_design::DesignError::InComponent { source, .. }
                    if matches!(
                        **source,
                        hpr_design::DesignError::Domain { what: "outer radius", value }
                            if value == 0.0
                    )
            ),
            "{error:?}"
        );
    }

    /// M2.2e8's probes: tube fin sets on a 50 mm or a 20 mm tube, most written `auto` (ADR-098).
    const TUBE_FINS: [&str; 19] = [
        "a tube and 1 tube fins of automatic radius",
        "a tube and 2 tube fins of automatic radius",
        "a tube and 3 tube fins of automatic radius",
        "a tube and 4 tube fins of automatic radius",
        "a tube and 5 tube fins of automatic radius",
        "a tube and 6 tube fins of automatic radius",
        "a tube and 8 tube fins of automatic radius",
        "a tube and 9 tube fins of automatic radius",
        "a tube and 12 tube fins of automatic radius",
        "a tube and 20 tube fins of automatic radius",
        "a tube and 6 tube fins of a stated radius",
        "a tube and 6 tube fins of automatic radius and a wall thicker than it",
        "a tube and 6 tube fins of a stated radius, offset from the body",
        "a tube of automatic radius and 4 tube fins of automatic radius",
        "a tube and 12 tube fins of a stated radius",
        "a tube and 100 tube fins of automatic radius",
        "a 20 mm tube and 1 tube fins of automatic radius",
        "a 20 mm tube and 2 tube fins of automatic radius",
        "a 20 mm tube and 5 tube fins of automatic radius",
    ];

    /// A tube fin set written `auto` has the radius OpenRocket 24.12 works out, the ring closed
    /// around the body for three tubes or more and the body's radius for one or two; a wall thicker
    /// than it is cut to it; more than 8 tubes are 8; and the tubes weigh what OpenRocket's do,
    /// centered where its are (ADR-098). A written radial offset moves nothing in OpenRocket, and
    /// hpr does not read one. Two inertias depart, and hpr keeps its hollow tubes at `R_b + r`:
    /// OpenRocket's roll exceeds what any mass inside the ring can have, `(R_b + 2r)²` a unit of
    /// mass, and its pitch is `N` times one tube's own, with no term for the ring's spread.
    #[test]
    fn a_tube_fin_sets_automatic_radius_reads_as_openrocket_does() {
        let record = record();
        for question in TUBE_FINS {
            let probe = probe(&record, question);
            let (layout, warnings) = hpr(probe);
            // More than 8 tubes are read as 8 out loud; an offset from the body is read as none,
            // out loud, which is also what OpenRocket's numbers show.
            let capped = ["9", "12", "20", "100"]
                .iter()
                .any(|n| question.contains(&format!(" and {n} tube fins")));
            let offset = question.contains("offset");
            assert_eq!(
                warnings.len(),
                usize::from(capped || offset),
                "{question}: {warnings:?}"
            );
            let said = if offset {
                "read sitting on it"
            } else {
                "reads at most 8"
            };
            assert!(
                warnings.iter().all(|w| w.contains(said)),
                "{question}: {warnings:?}"
            );
            for part in probe["parts"].as_array().expect("parts") {
                let class = part["class"].as_str().expect("a class");
                if matches!(class, "Rocket" | "AxialStage") {
                    continue;
                }
                let id = part["id"].as_str().expect("an id");
                let (_, placed) = layout
                    .find(id)
                    .unwrap_or_else(|| panic!("{question}: no part {id} in hpr"));
                // A nose cone's shell is the bore probes' bound (the nose is only on one probe).
                let (mass_bound, station_bound) = match class {
                    "NoseCone" => (5e-5, 5e-6),
                    _ => (1e-14, 1e-15),
                };
                let mass = part["mass_kg"].as_f64().expect("a mass");
                let found = relative(placed.own.mass_kg, mass);
                assert!(
                    found.abs() <= mass_bound,
                    "{question}: {class} is {found:e} from OpenRocket's mass"
                );
                let apart_m = -placed.own.cg_m.z - part["cm_x_m"].as_f64().expect("a station");
                assert!(
                    apart_m.abs() <= station_bound,
                    "{question}: {class} is {apart_m:e} m from OpenRocket's"
                );
            }
            let (id, theirs) = probe["tube_fins"]
                .as_object()
                .and_then(|sets| sets.iter().next())
                .expect("one tube fin set");
            let (_, placed) = layout.find(id).expect("the tube fin set");
            let Part::TubeFinSet(ours) = &placed.part else {
                panic!("{question}: {:?}", placed.part);
            };
            let number = |key: &str| theirs[key].as_f64().expect(key);
            assert_eq!(
                theirs["automatic"].as_bool(),
                Some(!question.contains("stated"))
            );
            assert_eq!(
                Some(u64::from(ours.count)),
                theirs["count"].as_u64(),
                "{question}"
            );
            let r = number("outer_radius_m");
            assert!(
                relative(ours.outer_radius_m, r).abs() <= 1e-15,
                "{question}: radius {} against OpenRocket's {r}",
                ours.outer_radius_m
            );
            assert!(
                relative(ours.thickness_m, number("thickness_m")).abs() <= 1e-15,
                "{question}: wall {} against {}",
                ours.thickness_m,
                number("thickness_m")
            );
            let body_radius_m = number("body_radius_m");
            assert_eq!(placed.body_radius_m, Some(body_radius_m), "{question}");
            // Per unit mass, about the set's center: one tube's own inertias, across and about its
            // axis, and how far its axis is from the body's.
            let (r_i, length_m) = (number("inner_radius_m"), 0.1);
            let across = (r * r + r_i * r_i) / 4.0 + length_m * length_m / 12.0;
            let about = (r * r + r_i * r_i) / 2.0;
            let d2 = (body_radius_m + r).powi(2);
            let unit = |i: f64| i / placed.own.mass_kg;
            let inertia = &placed.own.inertia_kg_m2;
            // OpenRocket's pitch is each tube's own inertia across it, times the count, with no term
            // for the tubes' distance from the axis: a second departure (ADR-098).
            let their_pitch = number("longitudinal_unit_inertia_m2");
            let n = f64::from(ours.count);
            assert!(
                relative(their_pitch, n * across).abs() <= 1e-14,
                "{question}: {their_pitch}"
            );
            if ours.count == 1 {
                // One tube: its center `R_b + r` off the axis, and its own roll, in both codes.
                let [_, y, z] =
                    [0, 1, 2].map(|k| theirs["component_cg_xyz_m"][k].as_f64().expect("a center"));
                let off = y.hypot(z);
                assert!(
                    (off - (body_radius_m + r)).abs() <= 1e-15,
                    "{question}: {off}"
                );
                let ours_off = placed.own.cg_m.x.hypot(placed.own.cg_m.y);
                assert!(
                    (ours_off - off).abs() <= 1e-15,
                    "{question}: hpr's center {ours_off}"
                );
                let roll = number("rotational_unit_inertia_m2");
                assert!(relative(roll, about).abs() <= 1e-15, "{question}: {roll}");
                assert!(
                    relative(unit(inertia.z_axis.z), roll).abs() <= 1e-14,
                    "{question}"
                );
                // And its own pitch, about its own center: the one count where the two agree.
                assert!(
                    relative(unit(inertia.x_axis.x), across).abs() <= 1e-13,
                    "{question}"
                );
                assert!(relative(their_pitch, across).abs() <= 1e-14, "{question}");
            } else {
                // A ring: hpr's tubes at `R_b + r`, which OpenRocket's roll exceeds past any mass
                // inside `R_b + 2r`.
                assert!(
                    relative(unit(inertia.z_axis.z), about + d2).abs() <= 1e-13,
                    "{question}"
                );
                let bound = (body_radius_m + 2.0 * r).powi(2);
                let roll = number("rotational_unit_inertia_m2");
                assert!(
                    roll > bound,
                    "{question}: OpenRocket's {roll} within {bound}"
                );
                if ours.count >= 3 {
                    let pitch = unit(inertia.x_axis.x);
                    assert!(
                        relative(pitch, across + d2 / 2.0).abs() <= 1e-13,
                        "{question}: {pitch}"
                    );
                    assert!(
                        relative(unit(inertia.y_axis.y), pitch).abs() <= 1e-13,
                        "{question}"
                    );
                    assert!(
                        their_pitch > pitch * 1.2,
                        "{question}: {their_pitch} against hpr's {pitch}"
                    );
                }
            }
        }
    }

    /// The record was written by the script it names, from OpenRocket 24.12 with no default
    /// materials saved in its preferences, and every probe it holds is one a test here reads: a
    /// probe added to the script and not to a test would be a question nobody checks the answer
    /// to.
    #[test]
    fn every_probe_is_checked() {
        let record = record();
        assert_eq!(record["openrocket"], "24.12");
        assert_eq!(
            record["source"],
            "validation/oracles/openrocket/conventions.py"
        );
        assert_eq!(record["saved_default_materials"], serde_json::json!({}));
        let mut read: Vec<&str> = READINGS.to_vec();
        read.extend(PRECEDENCE.iter().map(|(question, _)| *question));
        read.extend(DISAGREEING.iter().map(|(question, _)| *question));
        read.extend(INERTIA.iter().map(|(question, _)| *question));
        read.extend(ALONE.iter().map(|(question, _)| *question));
        read.extend(OLD_FLAG.iter().map(|(question, _)| *question));
        read.extend(STAGE_ADDS);
        read.push(STAGE_ADDS_TO_NOTHING);
        read.extend(STAGE_WHOLE);
        read.extend(STAGE_WHOLE_BELOW.iter().map(|(question, _)| *question));
        read.extend(BORES);
        read.push(BORE_REFUSED);
        read.extend(TUBE_FINS);
        let tabs: Vec<String> = TAB_PLACES
            .iter()
            .map(|(place, ..)| tab_question(place))
            .collect();
        read.extend(tabs.iter().map(String::as_str));
        read.extend(MASS_OVERRIDES);
        let probes: Vec<&str> = record["probes"]
            .as_object()
            .expect("probes")
            .keys()
            .map(String::as_str)
            .collect();
        for question in &probes {
            assert!(
                read.contains(question),
                "no test reads the probe {question:?}"
            );
        }
        for question in &read {
            assert!(probes.contains(question), "no probe asks {question:?}");
        }
    }

    /// Where hpr puts a tube fin set, against OpenRocket 24.12 (Loft lesson L19, ADR-102).
    struct TubeFinsSeen {
        probe: String,
        mach: f64,
        /// OpenRocket's set slope over hpr's.
        slope_ratio: f64,
        /// OpenRocket's set slope over `N π d²/A_ref`, the long-ring limit of `N` isolated rings.
        over_long_ring_limit: f64,
        /// hpr's rocket center of pressure less OpenRocket's, calibers.
        gap_cal: f64,
        /// How far hpr's center moves, calibers, with the tubes at OpenRocket's center alone, and
        /// with OpenRocket's slope alone.
        center_only_cal: f64,
        slope_only_cal: f64,
    }

    /// `openrocket-tube-fin-aero.json`, held to the scripts that wrote it.
    fn tube_fin_record() -> Value {
        let text = include_str!("../../../validation/fixtures/ork/openrocket-tube-fin-aero.json");
        let record: Value = serde_json::from_str(text).expect("the committed record is JSON");
        for (name, bytes) in [
            (
                "tube_fin_aero.py",
                include_bytes!("../../../validation/oracles/openrocket/tube_fin_aero.py")
                    .as_slice(),
            ),
            (
                "automatic_radius.py",
                include_bytes!("../../../validation/oracles/openrocket/automatic_radius.py")
                    .as_slice(),
            ),
        ] {
            assert_eq!(
                record["inputs_sha256"][name],
                crate::real_flight::sha256_hex(bytes).as_str(),
                "{name} changed since the record was written: rerun it"
            );
        }
        record
    }

    /// Every probe of `record` at each Mach number below the tube-fin model's limit, with the
    /// checks that hold whatever the two codes' models: the same geometry, the same nose and body,
    /// and OpenRocket's rule as its record shows it.
    fn tube_fins_seen(record: &Value) -> Vec<TubeFinsSeen> {
        let number = |value: &Value| value.as_f64().expect("a number");
        let mut seen = Vec::new();
        let probes = record["probes"].as_object().expect("probes");
        assert_eq!(probes.len(), 14);
        for (name, probe) in probes {
            let document = probe["document"].as_str().expect("the probe's document");
            let read = ork::read(document.as_bytes()).expect("a probe reads");
            let layout = ork::rocket(&read.value.document)
                .value
                .layout()
                .expect("a probe lays out");
            let model = hpr_aero::AeroModel::new(&layout).expect("hpr models the probe");
            let [set] = model.tube_fin_sets() else {
                panic!("{name}: not one tube fin set in hpr");
            };
            let mut slopes = Vec::new();
            for asked in probe["machs"].as_array().expect("machs") {
                let mach = number(&asked["mach"]);
                let cal = number(&asked["reference_length_m"]);
                let components = asked["components"].as_object().expect("components");
                let of = |class: &str| {
                    let mut found = components.values().filter(|c| c["class"] == class);
                    let one = found.next().expect("the component");
                    assert!(found.next().is_none(), "{name}: two of {class}");
                    one
                };
                let rocket = of("Rocket");
                let tubes = &components[&set.id];
                assert_eq!(tubes["class"], "TubeFinSet", "{name}");
                // The same rocket: reference area, the tubes' count, radii, leading edge and
                // length.
                let (outer, inner) = (
                    number(&tubes["outer_radius_m"]),
                    number(&tubes["inner_radius_m"]),
                );
                assert!(
                    (set.mean_diameter_m - (outer + inner)).abs() <= 1e-12,
                    "{name}"
                );
                let axis = number(&tubes["body_radius_m"]) + outer;
                assert!((set.axis_radius_m - axis).abs() <= 1e-12, "{name}");
                assert!(
                    (model.reference_area_m2() / number(&asked["reference_area_m2"]) - 1.0).abs()
                        <= 1e-12,
                    "{name}"
                );
                assert_eq!(
                    tubes["count"].as_u64(),
                    Some(u64::from(set.count)),
                    "{name}"
                );
                let fore_m = number(&tubes["leading_edge_x_m"]);
                let length_m = number(&tubes["length_m"]);
                assert!((set.fore_station_m - fore_m).abs() <= 1e-12, "{name}");
                assert!((set.length_m - length_m).abs() <= 1e-12, "{name}");
                // OpenRocket's rule, as its record shows it: one slope at every Mach number, and
                // the center a quarter of the length aft of the leading edge up to Mach 0.5, at
                // the leading edge from Mach 0.6.
                let (theirs, their_x) = (number(&tubes["cna_per_rad"]), number(&tubes["cp_x_m"]));
                slopes.push(theirs);
                let quarter = if mach <= 0.5 { 0.25 } else { 0.0 };
                assert!(
                    ((their_x - fore_m) / length_m - quarter).abs() <= 1e-9,
                    "{name} at Mach {mach}"
                );
                if mach >= hpr_aero::tube_fins::TUBE_FIN_MACH_LIMIT {
                    continue;
                }
                let (ours, our_x) = set.loading(mach).expect("below the limit");
                let whole = model
                    .normal_force(&hpr_aero::Flow::new(mach, 0.0, 0.0))
                    .expect("hpr's normal force");
                let our_cp = whole.cp_station_m.expect("a center of pressure");
                let (their_whole, their_cp) =
                    (number(&rocket["cna_per_rad"]), number(&rocket["cp_x_m"]));
                // The rest of the rocket, the nose and the body, is nearly the same in both
                // codes: OpenRocket gives the body tube a slope of 0.003 at its middle, hpr none,
                // which puts their center 0.015 calibers aft of hpr's nose's.
                let rest = whole.slope_per_rad - ours;
                let rest_moment = whole.moment_slope_m - ours * our_x;
                let (their_rest, their_rest_moment) = (
                    their_whole - theirs,
                    their_whole * their_cp - theirs * their_x,
                );
                assert!(
                    (rest - their_rest).abs() <= 0.005,
                    "{name}: {rest} {their_rest}"
                );
                assert!(
                    (rest_moment / rest - their_rest_moment / their_rest).abs() <= 0.02 * cal,
                    "{name}"
                );
                let center = |slope: f64, x: f64| (rest_moment + slope * x) / (rest + slope);
                // So the gap is the tubes': hpr with OpenRocket's slope and center for them is
                // OpenRocket's rocket.
                assert!(
                    (center(theirs, their_x) - their_cp).abs() <= 0.01 * cal,
                    "{name} at Mach {mach}: {}",
                    (center(theirs, their_x) - their_cp) / cal
                );
                let pi_d2 = std::f64::consts::PI * set.mean_diameter_m * set.mean_diameter_m;
                seen.push(TubeFinsSeen {
                    probe: name.clone(),
                    mach,
                    slope_ratio: theirs / ours,
                    over_long_ring_limit: theirs
                        / (f64::from(set.count) * pi_d2 / model.reference_area_m2()),
                    gap_cal: (our_cp - their_cp) / cal,
                    center_only_cal: (center(ours, their_x) - our_cp) / cal,
                    slope_only_cal: (center(theirs, our_x) - our_cp) / cal,
                });
            }
            assert!(
                slopes.iter().all(|s| (s / slopes[0] - 1.0).abs() <= 1e-12),
                "{name}: {slopes:?}"
            );
        }
        seen
    }

    /// hpr's rocket center of pressure less OpenRocket's on each probe, calibers, at Mach 0.05,
    /// 0.3, 0.5, 0.6 and 0.75, as measured when ADR-102 was written.
    const TUBE_FIN_GAPS_CAL: [(&str, [f64; 5]); 14] = [
        (
            "3 tubes of 6 mm radius",
            [-2.7269, -2.7278, -2.7294, -2.2099, -2.2126],
        ),
        (
            "4 tubes of 6 mm radius",
            [-2.5611, -2.5624, -2.5648, -2.0028, -2.0068],
        ),
        (
            "5 tubes of 6 mm radius",
            [-2.3960, -2.3976, -2.4007, -1.8097, -1.8147],
        ),
        (
            "6 tubes of 6 mm radius",
            [-2.2474, -2.2493, -2.2529, -1.6410, -1.6468],
        ),
        (
            "8 tubes of 6 mm radius",
            [-2.0048, -2.0070, -2.0115, -1.3712, -1.3784],
        ),
        (
            "six touching tubes",
            [-1.0427, -1.0501, -1.0647, -0.3634, -0.3867],
        ),
        (
            "six touching tubes 0.025 m long",
            [-0.4262, -0.4237, -0.4197, -0.1844, -0.1834],
        ),
        (
            "six touching tubes 0.05 m long",
            [-0.7755, -0.7816, -0.7937, -0.3301, -0.3502],
        ),
        (
            "six touching tubes 0.15 m long",
            [-1.7202, -1.7285, -1.7448, -0.3262, -0.3518],
        ),
        (
            "six touching tubes 0.3 m long",
            [-2.9728, -2.9815, -2.9984, -0.1432, -0.1699],
        ),
        (
            "six touching tubes with a 0.001 m wall",
            [-1.0252, -1.0323, -1.0463, -0.3486, -0.3710],
        ),
        (
            "six touching tubes with a 0.003 m wall",
            [-0.8964, -0.9026, -0.9150, -0.2324, -0.2521],
        ),
        (
            "six tubes of 0.004 m radius",
            [-2.8034, -2.8039, -2.8048, -2.3076, -2.3091],
        ),
        (
            "six tubes of 0.008 m radius",
            [-1.7089, -1.7124, -1.7194, -1.0576, -1.0688],
        ),
    ];

    /// Loft lesson L19: Loft put a tube fin set's center of pressure about 0.9 calibers forward of
    /// OpenRocket's. hpr's is further forward still, and the lesson's bar, a quarter caliber, is
    /// not met: this test measures the gap on OpenRocket 24.12's 14 probes, at five Mach numbers,
    /// and on its *Tube fin rocket*, and pins every one, so a change to either code shows
    /// (ADR-102).
    ///
    /// The whole gap is the tubes': the probes' geometry, nose and body agree, and with
    /// OpenRocket's slope and center for the tubes hpr's rocket is OpenRocket's. Both of
    /// OpenRocket's differ from hpr's cited ring wing (ADR-099). Its slope is 1.26 to 1.86 times
    /// hpr's, and 1.20 to 1.86 times the long-ring limit of as many isolated thin rings,
    /// `N π d²/A_ref`; its center is a quarter of the tube's length aft of the leading edge up to
    /// Mach 0.5, and the leading edge from Mach 0.6, a jump its maintainers call a bug and fixed
    /// after 24.12 (openrocket#3235).
    #[test]
    fn tube_fin_cp_against_the_oracle_measured_and_pinned() {
        let record = tube_fin_record();
        let seen = tube_fins_seen(&record);
        let close = |found: f64, pinned: f64, what: &str| {
            assert!(
                (found - pinned).abs() <= 5e-4,
                "{what}: {found} against {pinned}"
            );
        };
        // Every gap, probe by probe and Mach number by Mach number.
        assert_eq!(seen.len(), TUBE_FIN_GAPS_CAL.len() * 5);
        for (probe, gaps) in TUBE_FIN_GAPS_CAL {
            let found: Vec<&TubeFinsSeen> = seen.iter().filter(|s| s.probe == probe).collect();
            assert_eq!(found.len(), gaps.len(), "{probe}");
            for (s, gap) in found.iter().zip(gaps) {
                close(s.gap_cal, gap, &format!("{probe} at Mach {}", s.mach));
            }
        }
        let range = |values: Vec<f64>| {
            let least = values.iter().copied().fold(f64::INFINITY, f64::min);
            (
                least,
                values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            )
        };
        // OpenRocket's slope against hpr's, and against the long-ring limit of isolated rings.
        let (least, most) = range(seen.iter().map(|s| s.slope_ratio).collect());
        close(least, 1.2631, "the least slope ratio");
        close(most, 1.8638, "the largest slope ratio");
        let (least, most) = range(seen.iter().map(|s| s.over_long_ring_limit).collect());
        close(least, 1.2038, "the least share of the long-ring limit");
        close(most, 1.8556, "the largest share of the long-ring limit");
        // OpenRocket's slope per tube does not change with the count: it models no interference
        // that does (ADR-102).
        let per_tube: Vec<f64> = [3, 4, 5, 6, 8]
            .iter()
            .map(|count| {
                let asked = &record["probes"][format!("{count} tubes of 6 mm radius")]["machs"][0];
                let tubes = asked["components"]
                    .as_object()
                    .and_then(|all| all.values().find(|c| c["class"] == "TubeFinSet"))
                    .expect("the tubes");
                tubes["cna_per_rad"].as_f64().expect("a slope") / f64::from(*count)
            })
            .collect();
        assert!(
            per_tube
                .iter()
                .all(|s| (s / per_tube[0] - 1.0).abs() <= 1e-15),
            "{per_tube:?}"
        );
        // On the probe built like the *Tube fin rocket*, at Mach 0.05, what OpenRocket's center
        // alone and its slope alone would move hpr's by.
        let touching = seen
            .iter()
            .find(|s| s.probe == "six touching tubes")
            .expect("the probe");
        close(
            touching.center_only_cal,
            0.4952,
            "OpenRocket's center alone",
        );
        close(touching.slope_only_cal, 0.5319, "OpenRocket's slope alone");
        // Up to Mach 0.5, where OpenRocket takes the quarter length, no probe is within L19's
        // bar; from Mach 0.6, where it takes the leading edge, five of the 28 are. That jump is a
        // bug in 24.12, fixed after it (openrocket#3235).
        let within: Vec<(&str, f64)> = seen
            .iter()
            .filter(|s| s.gap_cal.abs() <= 0.25)
            .map(|s| (s.probe.as_str(), s.mach))
            .collect();
        assert_eq!(
            within,
            [
                ("six touching tubes 0.025 m long", 0.6),
                ("six touching tubes 0.025 m long", 0.75),
                ("six touching tubes 0.3 m long", 0.6),
                ("six touching tubes 0.3 m long", 0.75),
                ("six touching tubes with a 0.003 m wall", 0.6),
            ]
        );
        // OpenRocket's own *Tube fin rocket*: the probe record's example and the flight record's
        // are the same OpenRocket answer, and hpr's center, in the flight record, is 1.07
        // calibers forward of it at rod clearance.
        let flights: Value = serde_json::from_str(include_str!(
            "../../../validation/reports/openrocket-flights.json"
        ))
        .expect("the flight record");
        let flight = flights["flights"]
            .as_array()
            .and_then(|all| all.iter().find(|f| f["design"] == "Tube fin rocket"))
            .expect("the Tube fin rocket's flight");
        let at = &flight["at_rod_clearance"];
        let number = |value: &Value| value.as_f64().expect("a number");
        let example = &record["example"]["machs"][0];
        assert_eq!(number(&example["mach"]), 0.05);
        let rocket = example["components"]
            .as_object()
            .and_then(|all| all.values().find(|c| c["class"] == "Rocket"))
            .expect("the example's rocket");
        let theirs = number(&at["openrocket"]["cp_from_nose_m"]);
        // The flight record's is OpenRocket's flight data at rod clearance; it is 1.4e-5 m from
        // its calculator's answer asked directly.
        assert!((number(&rocket["cp_x_m"]) - theirs).abs() <= 1e-4);
        assert!(
            number(&at["mach"]) < 0.5,
            "OpenRocket's quarter-length center"
        );
        let gap = (number(&at["hpr"]["cp_from_nose_m"]) - theirs)
            / number(&at["openrocket"]["reference_length_m"]);
        close(gap, -1.0747, "the Tube fin rocket at rod clearance");
    }

    /// The *Tube fin rocket*'s margin at rod clearance with Fletcher's `A = 1/3` ring's center
    /// held below `A = 1/3`, against HPR Sim's line to the leading edge (#1738; ADR-099;
    /// `tube_fins.rs`). The design file isn't in the repository (THIRD-PARTY-NOTICES.md), so the
    /// rocket is rebuilt from committed records: its tubes from the probe record's example, the
    /// rest of the rocket (nose and body) as OpenRocket gives it, which is within 0.005 per
    /// radian of hpr's on the probes (`tube_fins_seen`), and hpr's center of gravity, reference
    /// and Mach number from the flight record. The rebuilt center must land on the flight
    /// record's before the other center rule is read from it. The aerodynamics page quotes the
    /// margins this prints (`-- --nocapture`).
    #[test]
    fn tube_fin_rocket_margin_with_fletchers_low_ring_center() {
        let record = tube_fin_record();
        let flights: Value = serde_json::from_str(include_str!(
            "../../../validation/reports/openrocket-flights.json"
        ))
        .expect("the flight record");
        let flight = flights["flights"]
            .as_array()
            .and_then(|all| all.iter().find(|f| f["design"] == "Tube fin rocket"))
            .expect("the Tube fin rocket's flight");
        let number = |value: &Value| value.as_f64().expect("a number");
        let at = &flight["at_rod_clearance"];
        let mach = number(&at["mach"]);
        let (cp, cg, cal) = (
            number(&at["hpr"]["cp_from_nose_m"]),
            number(&at["hpr"]["cg_from_nose_m"]),
            number(&at["hpr"]["reference_length_m"]),
        );
        let components = record["example"]["machs"][0]["components"]
            .as_object()
            .expect("the example's components");
        let class = |name: &str| {
            components
                .values()
                .find(|c| c["class"] == name)
                .unwrap_or_else(|| panic!("the example's {name}"))
        };
        let tubes = class("TubeFinSet");
        let (count, outer, inner, length, leading) = (
            number(&tubes["count"]),
            number(&tubes["outer_radius_m"]),
            number(&tubes["inner_radius_m"]),
            number(&tubes["length_m"]),
            number(&tubes["leading_edge_x_m"]),
        );
        // hpr's ring as `TubeFinSetAero::loading_at` takes it, which a test outside the crate
        // can't call on a rocket it can't lay out: Weissinger's slope on `d L` at `L/(β d)`, `d`
        // the tube's mean diameter, and the center at `β d / L` of the chord. A slip in this copy
        // would move the rebuilt center off the flight record's, which the check below catches
        // past 0.005 calibers.
        let beta = (1.0 - mach * mach).sqrt();
        let diameter = outer + inner;
        let reference_area = std::f64::consts::PI * (cal / 2.0).powi(2);
        let slope = count
            * hpr_aero::tube_fins::ring_lift_slope(length / (diameter * beta))
                .expect("hpr's ring slope at L/(β d)")
            / beta
            * diameter
            * length
            / reference_area;
        let aspect = beta * diameter / length;
        let ours = hpr_aero::tube_fins::ring_center_fraction(aspect)
            .expect("hpr's ring center at β d / L");
        // The ring is below `A = 1/3`, where the two rules part: there Fletcher's `A = 1/3`
        // ring's center, held, is his −0.11 of the chord.
        let fletcher = hpr_aero::tube_fins::FLETCHER_AERODYNAMIC_CENTER;
        assert!(aspect < fletcher[0].0, "{aspect}");
        let held = fletcher[0].1;
        let (nose, body) = (class("NoseCone"), class("BodyTube"));
        let rest = number(&nose["cna_per_rad"]) + number(&body["cna_per_rad"]);
        let rest_moment = number(&nose["cna_per_rad"]) * number(&nose["cp_x_m"])
            + number(&body["cna_per_rad"]) * number(&body["cp_x_m"]);
        let center =
            |fraction: f64| (rest_moment + slope * (leading + fraction * length)) / (rest + slope);
        eprintln!(
            "A = {aspect:.4}, slope {slope:.3}, rest {rest:.4}; hpr's fraction {ours:+.4}, held {held:+.4}"
        );
        eprintln!(
            "rebuilt cp {:.6} m against the record's {cp:.6} m ({:+.4} cal)",
            center(ours),
            (center(ours) - cp) / cal
        );
        let margin = |fraction: f64| (center(fraction) - cg) / cal;
        eprintln!(
            "margin at rod clearance: {:.4} cal with hpr's line (the record's {:.4}), {:.4} cal \
             with Fletcher's A = 1/3 center held below it",
            margin(ours),
            number(&flight["metrics"]["rod_clearance_margin_cal"]["hpr"]),
            margin(held)
        );
        // The rebuilt rocket is the flight record's: its center within 0.005 calibers.
        assert!((center(ours) - cp).abs() <= 0.005 * cal, "{}", center(ours));
        let close = |found: f64, pinned: f64, what: &str| {
            assert!(
                (found - pinned).abs() <= 5e-4,
                "{what}: {found} against {pinned}"
            );
        };
        close(margin(ours), 0.7937, "the margin with hpr's line");
        close(
            margin(held),
            0.2884,
            "the margin with Fletcher's center held",
        );
    }

    /// `openrocket-drag-override.json`, held to the scripts that wrote it.
    fn drag_override_record() -> Value {
        let text = include_str!("../../../validation/fixtures/ork/openrocket-drag-override.json");
        let record: Value = serde_json::from_str(text).expect("the committed record is JSON");
        for (name, bytes) in [
            (
                "drag_override.py",
                include_bytes!("../../../validation/oracles/openrocket/drag_override.py")
                    .as_slice(),
            ),
            (
                "automatic_radius.py",
                include_bytes!("../../../validation/oracles/openrocket/automatic_radius.py")
                    .as_slice(),
            ),
        ] {
            assert_eq!(
                record["inputs_sha256"][name],
                crate::real_flight::sha256_hex(bytes).as_str(),
                "{name} changed since the record was written: rerun it"
            );
        }
        record
    }

    /// hpr's zero-lift drag coefficient for a probe document at `mach`, at sea level.
    fn probe_drag(document: &str, mach: f64) -> f64 {
        // `V/ν` at sea level in the US Standard Atmosphere (a = 340.294 m/s, ν = 1.4607e-5 m²/s).
        let reynolds_per_m = mach * 340.294 / 1.4607e-5;
        let read = ork::read(document.as_bytes()).expect("a probe reads");
        let layout = ork::rocket(&read.value.document)
            .value
            .layout()
            .expect("a probe lays out");
        hpr_aero::AeroModel::new(&layout)
            .expect("hpr models the probe")
            .drag(
                &hpr_aero::Flow::axial(mach),
                &hpr_aero::DragConditions::coasting(reynolds_per_m),
            )
            .expect("hpr's drag")
            .zero_lift_coefficient
    }

    /// The documented method's pressure drag of a cone from Mach 1, on its base's area, for the sine
    /// of its half-angle: eq. B.6 and B.5 at Mach 1, eq. B.4 from Mach 1.3, and the cubic that meets
    /// both ends' values and slopes between them (Niskanen 2009, appendix B). OpenRocket 24.12's
    /// cone is this; hpr's was until ADR-490.
    fn documented_cone(sin_half_angle: f64, mach: f64) -> f64 {
        let supersonic = |mach: f64| {
            2.1 * sin_half_angle * sin_half_angle
                + 0.5 * sin_half_angle / (mach * mach - 1.0).sqrt()
        };
        if mach >= 1.3 {
            return supersonic(mach);
        }
        let from = sin_half_angle;
        let from_slope = 4.0 / 2.4 * (1.0 - 0.5 * sin_half_angle);
        let to = supersonic(1.3);
        let to_slope = -0.5 * sin_half_angle * 1.3 / (1.3_f64 * 1.3 - 1.0).powf(1.5);
        let (h, t) = (0.3, (mach - 1.0) / 0.3);
        (2.0 * t.powi(3) - 3.0 * t * t + 1.0) * from
            + (t.powi(3) - 2.0 * t * t + t) * h * from_slope
            + (3.0 * t * t - 2.0 * t.powi(3)) * to
            + (t.powi(3) - t * t) * h * to_slope
    }

    /// M4.5h (#165, ADR-167): a part's stated drag coefficient changes hpr's drag as it changes
    /// OpenRocket 24.12's, on every probe of `drag_override.py`: the change from the same airframe
    /// with nothing stated, hpr's against OpenRocket's.
    ///
    /// The stated coefficient is the same in both codes, so what is left is the difference between
    /// the two codes' own drag of the parts it replaces, and OpenRocket's raising the friction of
    /// the parts left when an aft part is stated (ADR-167). Below Mach 0.6, where hpr's buildup and
    /// OpenRocket's agree closely on bodies and fins, that is at most 0.0059 here (the probes stating
    /// the flare), and no more at any Mach number for all but the nose's and the boattail's, once the
    /// three rules hpr has since changed are taken off (below);
    /// a step's base drag charged to the wrong part would move it by 0.043 or more (the `step`
    /// airframe's, the smallest), and a fin set's coefficient counted once by 1.0. The nose's and
    /// the boattail's probes are held only up to Mach 0.6: faster, the two codes' own drag of
    /// those parts differs by up to 0.15 and 0.061, the buildups' difference, not the setting's.
    ///
    /// hpr's lugs and buttons drag more than OpenRocket's (0.036 and 0.032 more for the two of
    /// each here), so the probes that state them are held to 0.075; one instance counted wrong
    /// would move them by 0.5. The tube covering its children is held as a body is, once the lugs'
    /// and buttons' own gaps, from those probes, are taken off: a lug or a button left uncovered
    /// would move it by 0.03 or more. The stage covering its children is the whole drag in both
    /// codes: exactly 0.5. A stage's coefficient alone, and one on a part inside the body, change
    /// both codes' drag exactly as much at every Mach number, and the fins' agree within 1e-4.
    ///
    /// The two codes' base drags differ by rule, so stating a part that carries a base or a step
    /// down moves them apart by the difference. OpenRocket takes `0.12 + 0.13 M²` below Mach 1
    /// (Niskanen 2009, eq. 3.94); hpr takes measured bases' (ADR-491), and behind the probe's 8°
    /// boattail, 25 mm to 18 mm in radius, `d_B/d₁` of that below Mach 0.8 (ADR-362; NASA TR R-100,
    /// p. 11). Each part's difference is written out by hand, from OpenRocket's recorded base drag
    /// of the part, and taken off before the probe is held as before.
    ///
    /// Since M1.14d3 (ADR-490) hpr's conical flare takes the exact flow's drag from Mach 1.2, and
    /// OpenRocket's the documented method's, 0.062 more at Mach 1.2 and 0.009 more at Mach 2. So
    /// stating the flare moves hpr's drag by that much less. It is taken off the same way, from the
    /// probe's 9.43° cone, 0.1 mm to 25 mm in radius over 150 mm, and the exact cone's coefficients,
    /// worked from Taylor and Maccoll's equation apart from hpr's table.
    ///
    /// hpr's step in radius takes Gaudet and Winter's weighed law where it reads less than the flat
    /// face's or the base's drag, which OpenRocket's keeps. So stating the tube that carries a step
    /// moves hpr's drag by less: the step up's by 0.20 to 0.38, the steps down's by up to 0.010, at Mach 0.6. The
    /// law is written out again here from the report's table.
    #[test]
    fn a_stated_drag_coefficient_moves_the_drag_as_openrocket_s() {
        // hpr's flat-base coefficient at the record's Mach numbers: 0.15 (1 − M²)^(−1/8) to Mach
        // 0.82, its 0.1725 held to 0.9, and 0.25/M past Mach 1.05, where OpenRocket's is the same.
        let flat_base = |mach: f64| match mach {
            m if m <= 0.82 => 0.15 / (1.0 - m * m).powf(0.125),
            m if m <= 0.9 => 0.15 / (1.0_f64 - 0.82 * 0.82).powf(0.125),
            m => {
                assert!(m >= 1.05, "no probe is flown in the rise: Mach {m}");
                0.25 / m
            }
        };
        // It over OpenRocket's.
        let ours_over_theirs = |mach: f64| {
            if mach < 1.0 {
                flat_base(mach) / (0.12 + 0.13 * mach * mach)
            } else {
                1.0
            }
        };
        // The parts a probe states that carry a base or a step down: the tube ahead (`...02`) and
        // the last part (`...09`).
        let carries = |name: &str| -> Vec<&str> {
            let (tube, last) = (
                "00000000-0000-4000-8000-000000000002",
                "00000000-0000-4000-8000-000000000009",
            );
            let states = |part: &str| name.contains(&format!(", the {part}"));
            if states("tube and the flare") {
                vec![tube, last]
            } else if states("tube") || states("fore tube") {
                vec![tube]
            } else if states("aft tube") || states("flare") || states("boattail") {
                vec![last]
            } else {
                Vec::new()
            }
        };
        // OpenRocket's drag of the flare less hpr's, past Mach 1 (the probes' Mach 1.2 and 2).
        let (narrow, wide, length) = (0.0001_f64, 0.025_f64, 0.15_f64);
        let flare_excess = |mach: f64| {
            let (_, exact) = [(1.2_f64, 0.137_795), (2.0, 0.094_922)]
                .into_iter()
                .find(|(at, _)| (at - mach).abs() < 1e-12)
                .expect("an exact cone at the probe's Mach number");
            let sin_half_angle = (wide - narrow) / (wide - narrow).hypot(length);
            (documented_cone(sin_half_angle, mach) - exact) * (1.0 - (narrow / wide).powi(2))
        };
        // Gaudet and Winter's drag of a step on its own frontal area (RAE TM Aero 1538, p. 9: `C` and
        // `D` at Mach 0.2, 0.8, 1.4, 2.2 and 2.8), at sea level, behind the probes' 0.12 m nose and
        // 0.4 m tube.
        let wall_law = |table: [(f64, f64); 5], height: f64, mach: f64| {
            let machs = [0.2, 0.8, 1.4, 2.2, 2.8];
            let (reynolds_per_m, station, m2) = (mach * 340.294 / 1.4607e-5, 0.52, mach * mach);
            let friction = 0.036 * f64::powf(reynolds_per_m * station, -1.0 / 6.0)
                / f64::powf(1.0 + 0.15 * m2, 0.58);
            let height_plus = height
                * reynolds_per_m
                * (friction / 2.0).sqrt()
                * f64::powf(1.0 + 0.178 * m2, -1.26);
            let above = machs
                .iter()
                .position(|&at| at > mach)
                .expect("a Mach number under 2.8");
            let below = above.saturating_sub(1);
            let share = if above == below {
                0.0
            } else {
                (mach - machs[below]) / (machs[above] - machs[below])
            };
            let ((c, d), (c_above, d_above)) = (table[below], table[above]);
            friction
                * ((c + share * (c_above - c)) * height_plus.log10() + d + share * (d_above - d))
        };
        // The old rule's drag of a step less hpr's, on the area of the body's 25 mm radius: hpr's own
        // base drag facing back, as the two codes' base rules are taken apart above, and the stagnation
        // pressure's 0.85 on a flat face, which OpenRocket keeps (Niskanen 2009, eq. B.1 and B.2).
        let step_down_excess = |narrow: f64, mach: f64| {
            let law = wall_law(
                [
                    (16.0, -6.0),
                    (20.0, -13.0),
                    (48.0, -18.0),
                    (50.0, -30.0),
                    (35.0, -12.0),
                ],
                wide - narrow,
                mach,
            );
            (flat_base(mach) - law).max(0.0) * (1.0 - (narrow / wide).powi(2))
        };
        let step_up_excess = |narrow: f64, mach: f64| {
            let m2 = mach * mach;
            let stagnation = if mach < 1.0 {
                1.0 + m2 / 4.0 + m2 * m2 / 40.0
            } else {
                1.84 - 0.76 / m2 + 0.166 / m2.powi(2) + 0.035 / m2.powi(3)
            };
            let law = wall_law(
                [
                    (60.0, -80.0),
                    (60.0, -70.0),
                    (80.0, -65.0),
                    (80.0, -65.0),
                    (80.0, -65.0),
                ],
                wide - narrow,
                mach,
            );
            (0.85 * stagnation - law).max(0.0) * (1.0 - (narrow / wide).powi(2))
        };
        let record = drag_override_record();
        let variants = record["variants"].as_object().expect("variants");
        assert_eq!(variants.len(), 25);
        // Each probe's Mach numbers, with hpr's drag and the change in hpr's, the two base rules'
        // difference taken off, and OpenRocket's.
        let mut changes = std::collections::BTreeMap::new();
        for (name, variant) in variants {
            let airframe = &variants[variant["airframe"].as_str().expect("an airframe")];
            let document = variant["document"].as_str().expect("a document");
            let plain = airframe["document"].as_str().expect("a document");
            let mut rows = Vec::new();
            for (asked, plain_asked) in variant["machs"]
                .as_array()
                .expect("machs")
                .iter()
                .zip(airframe["machs"].as_array().expect("machs"))
            {
                let mach = asked["mach"].as_f64().expect("a Mach number");
                let cd = asked["rocket"]["cd"].as_f64().expect("a coefficient");
                let theirs = cd - plain_asked["rocket"]["cd"].as_f64().expect("a coefficient");
                let ours_cd = probe_drag(document, mach);
                let stated_base: f64 = carries(name)
                    .iter()
                    .map(|&part| {
                        plain_asked["components"][part]["base"]
                            .as_f64()
                            .expect("a base drag")
                    })
                    .sum();
                let kept = if name.starts_with("boattail, the boattail") && mach <= 0.8 {
                    18.0 / 25.0
                } else {
                    1.0
                };
                // Stating a part takes its own base drag off: OpenRocket's less hpr's is the gap.
                let base_gap = stated_base * (1.0 - kept * ours_over_theirs(mach));
                rows.push((
                    mach,
                    ours_cd,
                    cd,
                    ours_cd - probe_drag(plain, mach) - base_gap,
                    theirs,
                ));
            }
            changes.insert(name.as_str(), rows);
        }
        let gap_of = |name: &str, at: usize| {
            let (_, _, _, ours, theirs) = changes[name][at];
            ours - theirs
        };
        let mut largest_body_gap: f64 = 0.0;
        for (name, rows) in &changes {
            let exact = ["the stage at 0.5", "the inner tube", "the ring", "the mass"]
                .iter()
                .any(|part| name.ends_with(&format!("{part} at 0.5")) || name.ends_with(part));
            let lugs_or_buttons = name.contains("the lugs") || name.contains("the buttons");
            let subsonic_only = name.contains("the nose") || name.contains("the boattail at");
            for (at, &(mach, ours_cd, theirs_cd, ours, theirs)) in rows.iter().enumerate() {
                let mut gap = ours - theirs;
                let what =
                    format!("{name} at Mach {mach}: hpr {ours:+.5}, OpenRocket {theirs:+.5}");
                if *name == "flare, the stage at 0.5 with its children" {
                    assert!((ours_cd - 0.5).abs() <= 1e-12, "{what}: hpr {ours_cd}");
                    assert!(
                        (theirs_cd - 0.5).abs() <= 1e-12,
                        "{what}: OpenRocket {theirs_cd}"
                    );
                    continue;
                }
                if *name == "flare, the tube at 0.5 with its children" {
                    gap -= gap_of("flare, the lugs at 0.5", at)
                        + gap_of("flare, the buttons at 0.5", at);
                }
                if name.contains("the flare at") && mach > 1.0 {
                    gap -= flare_excess(mach);
                }
                // The tube ahead of a step down carries its drag, and the tube behind a step up.
                gap -= match *name {
                    name if name.starts_with("flare, the tube") => step_down_excess(narrow, mach),
                    "step, the fore tube at 0.3" => step_down_excess(0.02, mach),
                    "step up, the aft tube at 0.3" => step_up_excess(0.02, mach),
                    _ => 0.0,
                };
                if exact {
                    assert!(gap.abs() <= 1e-9, "{what}");
                } else if name.contains("the fins") {
                    assert!(gap.abs() <= 1e-4, "{what}");
                } else if lugs_or_buttons {
                    assert!(gap.abs() <= 0.075, "{what}");
                } else if mach <= 0.6 || !subsonic_only {
                    assert!(gap.abs() <= 0.0065, "{what}");
                    largest_body_gap = largest_body_gap.max(gap.abs());
                }
            }
        }
        assert!(
            (largest_body_gap - 0.0059).abs() < 1e-4,
            "{largest_body_gap}"
        );
    }

    /// `openrocket-nose-pressure-drag.json`, held to the scripts that wrote it.
    fn nose_pressure_drag_record() -> Value {
        let text =
            include_str!("../../../validation/fixtures/ork/openrocket-nose-pressure-drag.json");
        let record: Value = serde_json::from_str(text).expect("the committed record is JSON");
        for (name, bytes) in [
            (
                "nose_pressure_drag.py",
                include_bytes!("../../../validation/oracles/openrocket/nose_pressure_drag.py")
                    .as_slice(),
            ),
            (
                "automatic_radius.py",
                include_bytes!("../../../validation/oracles/openrocket/automatic_radius.py")
                    .as_slice(),
            ),
        ] {
            assert_eq!(
                record["inputs_sha256"][name],
                crate::real_flight::sha256_hex(bytes).as_str(),
                "{name} changed since the record was written: rerun it"
            );
        }
        record
    }

    /// hpr's pressure drag of the part `id` of a probe document at `mach`, at sea level and zero
    /// angle of attack, put on `area_m2` instead of the rocket's reference area.
    fn probe_part_pressure_drag(document: &str, id: &str, mach: f64, area_m2: f64) -> f64 {
        // `V/ν` at sea level in the US Standard Atmosphere (a = 340.294 m/s, ν = 1.4607e-5 m²/s).
        let reynolds_per_m = mach * 340.294 / 1.4607e-5;
        let read = ork::read(document.as_bytes()).expect("a probe reads");
        let layout = ork::rocket(&read.value.document)
            .value
            .layout()
            .expect("a probe lays out");
        let model = hpr_aero::AeroModel::new(&layout).expect("hpr models the probe");
        let parts = model
            .buildup_components(
                &hpr_aero::Flow::axial(mach),
                &hpr_aero::DragConditions::coasting(reynolds_per_m),
            )
            .expect("hpr's drag by part");
        let mut found = parts.iter().filter(|part| part.id == id);
        let part = found.next().expect("the part is in the buildup");
        assert!(found.next().is_none(), "one part of that id");
        part.drag.pressure * model.reference_area_m2() / area_m2
    }

    /// The nose `id` of a probe document as hpr reads it, and the largest aft radius of the
    /// document's transitions, m (0 with none).
    fn probe_nose(document: &str, id: &str) -> (hpr_design::NoseCone, f64) {
        let read = ork::read(document.as_bytes()).expect("a probe reads");
        let layout = ork::rocket(&read.value.document)
            .value
            .layout()
            .expect("a probe lays out");
        let nose = layout
            .components
            .iter()
            .find_map(|placed| match &placed.part {
                Part::NoseCone(nose) if placed.id == id => Some(nose.clone()),
                _ => None,
            })
            .expect("the nose");
        let widest_m = layout
            .components
            .iter()
            .filter_map(|placed| match &placed.part {
                Part::Transition(transition) => Some(transition.aft_radius_m),
                _ => None,
            })
            .fold(0.0, f64::max);
        (nose, widest_m)
    }

    /// M2.3c10 (ADR-273, ADR-349): a fineness-3 tangent ogive's pressure drag at Mach 1.3, 1.5
    /// and 2, on the nose's base area, in hpr and in OpenRocket 24.12, beside the documented
    /// method's.
    ///
    /// That method (Niskanen 2009, appendix B) gives a tangent ogive the drag of its equivalent
    /// cone, which has the nose's length and base diameter: its half-angle `ε` has
    /// `sin ε = 1/√(1 + 4f²)` for fineness `f`, and eq. B.4 gives it
    /// `2.1 sin² ε + 0.5 sin ε/√(M² − 1)` from Mach 1.3 up. Eq. B.8 multiplies that by
    /// `0.72 (κ − ½)² + 0.82` for an ogive, which is exactly 1 for a tangent ogive (`κ = 1`).
    ///
    /// - hpr's tangent ogive is the USAF DATCOM's chart (ADR-490): 0.11186, 0.10816 and 0.10151,
    ///   28%, 17% and 3% under the method. Its cone is the exact cone's, 0.12699, 0.11315 and
    ///   0.09552.
    /// - OpenRocket 24.12's cone, the control, is the same closed form, within 1e-12 at Mach 1.5
    ///   and 2 and 4.8e-6 below it at Mach 1.3: its per-component pressure column is the nose's
    ///   pressure drag alone.
    /// - The same cone on a body that widens behind it, where the reference area is 2.56 times
    ///   the nose's base, gives 1/2.56 of that: the column is on the rocket's reference area.
    /// - OpenRocket 24.12's tangent ogive is 0.00098, 0.00073 and 0.00047: under 1% of the
    ///   equivalent cone's at each. That is the defect OpenRocket's issue #3391
    ///   (<https://github.com/openrocket/openrocket/issues/3391>) reports; a fix was merged
    ///   after 24.12 (pull request #3431).
    ///
    /// Neither number is a measurement. `hpr_aero::tests::noses_against_measurements` scores hpr's
    /// nose against measured ones.
    #[test]
    fn a_tangent_ogive_s_pressure_drag_past_mach_1_beside_openrocket_24_12_s() {
        let record = nose_pressure_drag_record();
        assert_eq!(record["openrocket"], "24.12");
        assert_eq!(
            record["cites"],
            "https://github.com/openrocket/openrocket/issues/3391"
        );
        let number = |value: &Value| value.as_f64().expect("a number");
        let nose = record["nose_id"].as_str().expect("the nose's id");
        let base_area_m2 = number(&record["nose_base_area_m2"]);
        let fineness =
            number(&record["nose_length_m"]) / (2.0 * (base_area_m2 / std::f64::consts::PI).sqrt());
        assert!((fineness - 3.0).abs() < 1e-12, "fineness {fineness}");
        let sin_half_angle = 1.0 / (1.0 + 4.0 * fineness * fineness).sqrt();
        let equivalent_cone = |mach: f64| {
            2.1 * sin_half_angle * sin_half_angle
                + 0.5 * sin_half_angle / (mach * mach - 1.0).sqrt()
        };
        let designs = record["designs"].as_object().expect("designs");
        assert_eq!(
            designs.keys().map(String::as_str).collect::<Vec<_>>(),
            ["cone", "cone, wider body", "tangent ogive"]
        );
        // Each row: the Mach number, the equivalent cone's coefficient by eq. B.4, hpr's tangent
        // ogive and cone, and OpenRocket 24.12's tangent ogive, all on the nose's base area; then
        // OpenRocket's cone less the closed form, and how closely that is held. At Mach 1.5 and 2
        // OpenRocket's cone is the closed form within 1e-12; at Mach 1.3 it is 4.8e-6 below it
        // (0.003%).
        let pinned = [
            (1.3, 0.155_71, [0.111_86, 0.126_99], 0.000_98, -4.8e-6, 1e-7),
            (1.5, 0.130_28, [0.108_16, 0.113_15], 0.000_73, 0.0, 1e-12),
            (2.0, 0.104_21, [0.101_51, 0.095_52], 0.000_47, 0.0, 1e-12),
        ];
        // Each design's document and rows, with its reference area over the nose's base area:
        // 1 where the nose's tube is the widest, 2.56 where the body widens to 80 mm.
        let rows = |design: &str, area_ratio: f64| {
            let design = &designs[design];
            let document = design["document"].as_str().expect("a document").to_owned();
            let machs = design["machs"].as_array().expect("machs").clone();
            assert_eq!(machs.len(), pinned.len(), "one row a Mach number");
            for (row, pin) in machs.iter().zip(&pinned) {
                assert!((number(&row["mach"]) - pin.0).abs() < 1e-12);
                let ratio = number(&row["reference_area_m2"]) / base_area_m2;
                assert!((ratio - area_ratio).abs() < 1e-12, "area ratio {ratio}");
            }
            (document, machs)
        };
        let (ogive, ogive_rows) = rows("tangent ogive", 1.0);
        let (cone, cone_rows) = rows("cone", 1.0);
        let (wide, wide_rows) = rows("cone, wider body", 2.56);
        // Each document holds the nose its name says, as hpr reads it.
        for (document, shape, widest_m) in [
            (
                &ogive,
                hpr_design::NoseShape::Ogive { radius_ratio: 1.0 },
                0.0,
            ),
            (&cone, hpr_design::NoseShape::Conical {}, 0.0),
            (&wide, hpr_design::NoseShape::Conical {}, 0.04),
        ] {
            let (read, read_widest_m) = probe_nose(document, nose);
            assert_eq!(read.shape, shape);
            assert!((read.length_m - number(&record["nose_length_m"])).abs() < 1e-12);
            let read_base_m2 = std::f64::consts::PI * read.base_radius_m * read.base_radius_m;
            assert!((read_base_m2 - base_area_m2).abs() < 1e-12);
            assert!(
                (read_widest_m - widest_m).abs() < 1e-12,
                "the body widens to {read_widest_m} m"
            );
        }
        // OpenRocket's coefficient of the nose as it returns it, and put on the nose's base area.
        let column = |row: &Value| number(&row["components"][nose]["pressure"]);
        let theirs = |row: &Value| column(row) * number(&row["reference_area_m2"]) / base_area_m2;
        for (at, (mach, cone_pin, ours_pins, theirs_pin, cone_gap_pin, cone_gap_within)) in
            pinned.into_iter().enumerate()
        {
            let closed_form = equivalent_cone(mach);
            assert!(
                (closed_form - cone_pin).abs() < 5e-6,
                "{mach}: {closed_form}"
            );

            // hpr: each nose its own drag, the cone's the same on either body.
            for (document, pin) in [
                (&ogive, ours_pins[0]),
                (&cone, ours_pins[1]),
                (&wide, ours_pins[1]),
            ] {
                let ours = probe_part_pressure_drag(document, nose, mach, base_area_m2);
                assert!((ours - pin).abs() < 5e-6, "hpr at Mach {mach}: {ours}");
            }

            // OpenRocket 24.12: the cone is the closed form, so the column read is the nose's
            // pressure drag.
            let cone_gap = theirs(&cone_rows[at]) - closed_form;
            assert!(
                (cone_gap - cone_gap_pin).abs() < cone_gap_within,
                "OpenRocket's cone at Mach {mach}: {cone_gap:e} from the closed form"
            );
            // On the wider body the column is 1/2.56 of the cone's on its own tube, and the
            // closed form again once put on the nose's base: it is on the reference area.
            let wide_column = column(&wide_rows[at]);
            assert!(
                (wide_column * 2.56 - column(&cone_rows[at])).abs() < 1e-12,
                "OpenRocket's cone on the wider body at Mach {mach}: {wide_column}"
            );
            let wide_gap = theirs(&wide_rows[at]) - closed_form;
            assert!(
                (wide_gap - cone_gap_pin).abs() < cone_gap_within,
                "OpenRocket's cone on the wider body at Mach {mach}: {wide_gap:e}"
            );

            // The tangent ogive is under 1% of the equivalent cone's.
            let their_ogive = theirs(&ogive_rows[at]);
            assert!(
                (their_ogive - theirs_pin).abs() < 5e-6,
                "OpenRocket's tangent ogive at Mach {mach}: {their_ogive}"
            );
            assert!(
                their_ogive > 0.0 && their_ogive < 0.01 * closed_form,
                "OpenRocket's tangent ogive at Mach {mach}: {their_ogive} of {closed_form}"
            );
        }
    }

    /// `openrocket-nose-pressure-drag-transonic.json`, held to the scripts that wrote it.
    fn nose_pressure_drag_transonic_record() -> Value {
        let text = include_str!(
            "../../../validation/fixtures/ork/openrocket-nose-pressure-drag-transonic.json"
        );
        let record: Value = serde_json::from_str(text).expect("the committed record is JSON");
        for (name, bytes) in [
            (
                "nose_pressure_drag_transonic.py",
                include_bytes!(
                    "../../../validation/oracles/openrocket/nose_pressure_drag_transonic.py"
                )
                .as_slice(),
            ),
            (
                "nose_pressure_drag.py",
                include_bytes!("../../../validation/oracles/openrocket/nose_pressure_drag.py")
                    .as_slice(),
            ),
            (
                "automatic_radius.py",
                include_bytes!("../../../validation/oracles/openrocket/automatic_radius.py")
                    .as_slice(),
            ),
        ] {
            assert_eq!(
                record["inputs_sha256"][name],
                crate::real_flight::sha256_hex(bytes).as_str(),
                "{name} changed since the record was written: rerun it"
            );
        }
        record
    }

    /// #1500: the same fineness-3 tangent ogive and its conical control from Mach 1 to 1.3,
    /// every 0.01, in hpr and in OpenRocket 24.12, on the nose's base area (the rocket's
    /// reference area on these two designs).
    ///
    /// Niskanen's method gives a cone `sin ε` at Mach 1 and eq. B.4 from Mach 1.3, joined by the
    /// cubic that meets both ends' values and slopes (2009, appendix B, eq. B.3 to B.6); a
    /// tangent ogive takes its equivalent cone's value (eq. B.8). hpr keeps `sin ε` and the slope
    /// at Mach 1, and joins at Mach 1.2 to the exact cone or the DATCOM's ogive (ADR-490).
    ///
    /// - hpr's tangent ogive is 0.16440 at Mach 1, 0.19856 at Mach 1.05, the highest of the 31
    ///   rows, and 0.11186 at Mach 1.3. It is never above its cone.
    /// - OpenRocket 24.12's cone, the control, is the documented method's, worked here, within 5e-6
    ///   at every even hundredth, so the column read is again the nose's pressure drag. Each odd
    ///   hundredth of OpenRocket's, for both noses, is the mean of its two neighbors within 1e-15,
    ///   as if OpenRocket read its curve every 0.02 and drew straight lines between. That leaves its
    ///   cone within 0.00094 (0.53%) of the method's, the most at Mach 1.01. Against hpr's cone it
    ///   is 46% higher at Mach 1.18, the most, and level at Mach 1.
    /// - OpenRocket 24.12's tangent ogive is below hpr's at every row, by 0.064 to 0.163: 1.0%
    ///   of it at Mach 1, rising to 48.4% at Mach 1.14 (the hump OpenRocket's issue #3391
    ///   reports), and 0.9% at Mach 1.3.
    ///
    /// Neither number is a measurement; hpr-aero's `noses_against_measurements` has those.
    #[test]
    fn a_tangent_ogive_s_pressure_drag_from_mach_1_to_1_3_beside_openrocket_24_12_s() {
        let record = nose_pressure_drag_transonic_record();
        let first = nose_pressure_drag_record();
        assert_eq!(record["openrocket"], "24.12");
        for key in [
            "nose_id",
            "nose_length_m",
            "nose_base_area_m2",
            "cites",
            "jar_sha256",
            "java",
        ] {
            assert_eq!(record[key], first[key], "{key}");
        }
        let number = |value: &Value| value.as_f64().expect("a number");
        let nose = record["nose_id"].as_str().expect("the nose's id");
        let base_area_m2 = number(&record["nose_base_area_m2"]);
        let designs = record["designs"].as_object().expect("designs");
        assert_eq!(
            designs.keys().map(String::as_str).collect::<Vec<_>>(),
            ["cone", "tangent ogive"]
        );
        // The documents are the first probe's, whose test reads each with hpr and checks that it
        // holds the nose its name says.
        for name in ["cone", "tangent ogive"] {
            assert_eq!(
                designs[name]["document"],
                first["designs"][name]["document"]
            );
        }
        let rows = |name: &str| designs[name]["machs"].as_array().expect("machs").clone();
        let (ogive_rows, cone_rows) = (rows("tangent ogive"), rows("cone"));
        assert_eq!((ogive_rows.len(), cone_rows.len()), (31, 31));
        let column = |row: &Value| number(&row["components"][nose]["pressure"]);
        for (step, (ogive_row, cone_row)) in ogive_rows.iter().zip(&cone_rows).enumerate() {
            for row in [ogive_row, cone_row] {
                let mach = 1.0 + 0.01 * step as f64;
                assert!((number(&row["mach"]) - mach).abs() < 1e-12);
                assert!((number(&row["reference_area_m2"]) - base_area_m2).abs() < 1e-15);
            }
        }
        // The nose's column at Mach 1.3 is the first probe's.
        let first_at_1_3 = |name: &str| first["designs"][name]["machs"][0].clone();
        assert_eq!(number(&first_at_1_3("cone")["mach"]), 1.3);
        assert_eq!(
            column(&ogive_rows[30]),
            column(&first_at_1_3("tangent ogive"))
        );
        assert_eq!(column(&cone_rows[30]), column(&first_at_1_3("cone")));

        let document = |name: &str| designs[name]["document"].as_str().expect("a document");
        let (ogive, cone) = (document("tangent ogive"), document("cone"));
        // At Mach 1 the method gives the cone sin ε = 1/√37.
        let at_1 = probe_part_pressure_drag(cone, nose, 1.0, base_area_m2);
        let sin_half_angle = 37_f64.sqrt().recip();
        assert!((at_1 - sin_half_angle).abs() < 1e-12, "{at_1}");
        let method_cone = |mach: f64| documented_cone(sin_half_angle, mach);
        let (mut least_gap, mut most_gap) = (f64::INFINITY, f64::NEG_INFINITY);
        let mut least_share = (f64::INFINITY, 0.0);
        let mut most_share = (f64::NEG_INFINITY, 0.0);
        let (mut odd_gap, mut odd_share, mut odd_at) = (0.0_f64, 0.0_f64, 0.0);
        let mut highest = (f64::NEG_INFINITY, 0.0);
        let mut most_cone_excess = (f64::NEG_INFINITY, 0.0);
        for (step, (ogive_row, cone_row)) in ogive_rows.iter().zip(&cone_rows).enumerate() {
            let mach = number(&ogive_row["mach"]);
            let ours = probe_part_pressure_drag(ogive, nose, mach, base_area_m2);
            let ours_cone = probe_part_pressure_drag(cone, nose, mach, base_area_m2);
            assert!(ours <= ours_cone, "hpr's ogive at Mach {mach}: {ours}");
            let cone_excess = column(cone_row) / ours_cone - 1.0;
            if cone_excess > most_cone_excess.0 {
                most_cone_excess = (cone_excess, mach);
            }
            if ours > highest.0 {
                highest = (ours, mach);
            }
            // OpenRocket's cone: the method's at the even hundredths. At the odd ones each of its
            // columns is the mean of its two neighbors.
            let cone_gap = column(cone_row) - method_cone(mach);
            if step % 2 == 0 {
                assert!(cone_gap.abs() < 5e-6, "Mach {mach}: {cone_gap:e}");
            } else {
                for rows in [&ogive_rows, &cone_rows] {
                    let mean = 0.5 * (column(&rows[step - 1]) + column(&rows[step + 1]));
                    let off = column(&rows[step]) - mean;
                    assert!(off.abs() < 1e-15, "Mach {mach}: {off:e} from the mean");
                }
                if cone_gap.abs() > odd_gap {
                    (odd_gap, odd_at) = (cone_gap.abs(), mach);
                }
                odd_share = odd_share.max(cone_gap.abs() / method_cone(mach));
            }
            // OpenRocket's tangent ogive: below hpr's at every row.
            let gap = ours - column(ogive_row);
            assert!(gap > 0.0, "Mach {mach}");
            least_gap = least_gap.min(gap);
            most_gap = most_gap.max(gap);
            let share = column(ogive_row) / ours;
            if share < least_share.0 {
                least_share = (share, mach);
            }
            if share > most_share.0 {
                most_share = (share, mach);
            }
        }
        assert!((odd_gap - 0.000_94).abs() < 5e-6, "{odd_gap}");
        assert!((odd_at - 1.01_f64).abs() < 1e-12, "{odd_at}");
        assert!((highest.1 - 1.05_f64).abs() < 1e-12, "{highest:?}");
        assert!(
            (most_cone_excess.0 - 0.4613).abs() < 1e-3,
            "{most_cone_excess:?}"
        );
        assert!(
            (most_cone_excess.1 - 1.18_f64).abs() < 1e-12,
            "{most_cone_excess:?}"
        );
        assert!((odd_share - 0.0053).abs() < 5e-5, "{odd_share}");
        let share_at_1 = column(&ogive_rows[0]) / at_1;
        assert!((share_at_1 - 0.0099).abs() < 5e-5, "{share_at_1}");
        assert!((least_gap - 0.0640).abs() < 1e-4, "{least_gap}");
        assert!((most_gap - 0.1628).abs() < 1e-4, "{most_gap}");
        assert!((least_share.0 - 0.0088).abs() < 1e-4, "{least_share:?}");
        assert!((least_share.1 - 1.3_f64).abs() < 1e-12, "{least_share:?}");
        assert!((most_share.0 - 0.4841).abs() < 1e-4, "{most_share:?}");
        assert!((most_share.1 - 1.14_f64).abs() < 1e-12, "{most_share:?}");

        // The rows the aerodynamics page shows: Mach, hpr's tangent ogive and cone, then OpenRocket
        // 24.12's tangent ogive and its cone, all on the nose's base area.
        let shown = [
            (1.0, 0.164_40, 0.164_40, 0.001_62, 0.164_40),
            (1.05, 0.198_56, 0.204_64, 0.058_58, 0.217_41),
            (1.1, 0.174_48, 0.193_07, 0.075_51, 0.234_27),
            (1.15, 0.131_73, 0.160_75, 0.063_54, 0.224_12),
            (1.2, 0.109_91, 0.138_71, 0.038_24, 0.200_24),
            (1.25, 0.111_76, 0.132_16, 0.012_94, 0.173_63),
            (1.3, 0.111_86, 0.126_99, 0.000_98, 0.155_71),
        ];
        for (mach, ours_pin, ours_cone_pin, ogive_pin, cone_pin) in shown {
            let at = ((mach - 1.0) / 0.01_f64).round() as usize;
            assert!((number(&ogive_rows[at]["mach"]) - mach).abs() < 1e-12);
            let ours = probe_part_pressure_drag(ogive, nose, mach, base_area_m2);
            assert!((ours - ours_pin).abs() < 5e-6, "hpr at Mach {mach}: {ours}");
            let ours_cone = probe_part_pressure_drag(cone, nose, mach, base_area_m2);
            assert!(
                (ours_cone - ours_cone_pin).abs() < 5e-6,
                "hpr's cone at Mach {mach}: {ours_cone}"
            );
            let theirs = column(&ogive_rows[at]);
            assert!(
                (theirs - ogive_pin).abs() < 5e-6,
                "OpenRocket at Mach {mach}: {theirs}"
            );
            let theirs_cone = column(&cone_rows[at]);
            assert!(
                (theirs_cone - cone_pin).abs() < 5e-6,
                "OpenRocket's cone at Mach {mach}: {theirs_cone}"
            );
        }
    }

    /// `openrocket-edge-probes.json` (#1353, #879): OpenRocket's development line,
    /// `26.xx-SNAPSHOT-44feea394`, against HPR Sim on what only it writes. A 12.3 mm nozzle exit
    /// given to its example design's A8, saved, and flown in both programs with its random seed
    /// fixed, raises the apogee from 1,400 m by the same amount in each, to 0.05 m: the thrust
    /// gained in thinner air is the drop in pressure from a sea-level stand times the exit's area.
    /// From sea level it moves each by under 0.3 m. Tables saved on a simulation are written as
    /// `<draglookup>` and `<stabilitylookup>` in its `<conditions>`, and `hpr sim` refused that file
    /// with and without `--motor`, naming the drag table. The apogees are what each program gave
    /// when the record was written; the script reruns both.
    #[test]
    fn a_nozzle_exit_and_aerodynamic_tables_from_openrocket_26_are_read_as_it_writes_them() {
        let text = include_str!("../../../validation/fixtures/ork/openrocket-edge-probes.json");
        let record: Value = serde_json::from_str(text).expect("the committed record is JSON");
        assert_eq!(
            record["inputs_sha256"]["edge_probes.py"],
            crate::real_flight::sha256_hex(include_bytes!(
                "../../../validation/oracles/openrocket/edge_probes.py"
            ))
            .as_str(),
            "edge_probes.py changed since the record was written: rerun it"
        );
        assert_eq!(record["openrocket"], "26.xx-SNAPSHOT-44feea394");
        let nozzle = &record["nozzle_exit"];
        assert_eq!(
            nozzle["saved_exit_tags"],
            serde_json::json!(["<nozzleexitdiameter>0.0123</nozzleexitdiameter>"])
        );
        let apogee = |site_m: f64, exit_m: f64, who: &str| {
            nozzle["flights"]
                .as_array()
                .expect("the flights")
                .iter()
                .find(|flight| flight["site_m"] == site_m && flight["exit_m"] == exit_m)
                .and_then(|flight| flight[who].as_f64())
                .expect("a flight's apogee")
        };
        let gain = |site_m: f64, who: &str| apogee(site_m, 0.0123, who) - apogee(site_m, 0.0, who);
        let (theirs, ours) = (
            gain(1400.0, "openrocket_apogee_m"),
            gain(1400.0, "hpr_apogee_m"),
        );
        assert!(theirs > 50.0, "{theirs} m");
        assert!((ours - theirs).abs() < 0.05, "{ours} m against {theirs} m");
        for who in ["openrocket_apogee_m", "hpr_apogee_m"] {
            let moved = gain(0.0, who);
            assert!(moved > 0.0 && moved < 0.3, "{who}: {moved} m");
        }
        let tables = &record["tables"];
        assert_eq!(
            tables["conditions"]["draglookup"]["attributes"]["file"],
            "drag.csv"
        );
        assert_eq!(
            tables["conditions"]["stabilitylookup"]["attributes"]["file"],
            "stability.csv"
        );
        assert_eq!(tables["calculator"], "BarrowmanCalculator");
        for run in ["hpr_sim", "hpr_sim_with_motor"] {
            assert_eq!(tables[run]["exit_code"], 1, "{run}");
            let said = tables[run]["error"].as_str().expect("an error line");
            assert!(
                said.contains("flies on OpenRocket's drag table (`drag.csv`) and 1 more table"),
                "{run}: {said}"
            );
        }
        assert!(
            tables["hpr_sim_with_motor"]["error"]
                .as_str()
                .is_some_and(|said| said.contains("with a motor of your own"))
        );
    }
}
