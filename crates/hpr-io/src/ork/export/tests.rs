//! Tests of writing a `.ork`: each read back as the design it was written from.
//!
//! Every design here is invented. Two of the tests pin Loft lessons, the mistakes an earlier
//! project's `.ork` export made (`docs/research/loft-lessons.md`): L67 and L68.

use std::io::{Cursor, Read as _};

use hpr_design::fins::FinPlanform;
use hpr_design::tree::Part;
use hpr_motor::Delay;

use super::super::document::Element;
use super::super::motors::{Ignition, IgnitionEvent};
use super::super::{Container, Kept, KeptAttribute, WarningKind, design, read};
use super::motors::tests::{assert_same, component};
use super::*;

/// Reads `bytes` as a `.ork` and returns its design.
fn design_of(bytes: &[u8]) -> Design {
    // A design written by hand here names its parts; the ids become UUIDs, as OpenRocket's are.
    let xml = std::str::from_utf8(bytes).map(super::rocket::tests::uuids);
    let bytes = xml.as_ref().map_or(bytes, |xml| xml.as_bytes());
    let file = read(bytes).expect("a readable .ork").value;
    design(&file).value
}

/// Every entry of the zip archive `bytes`, in the archive's order, as its name and contents.
fn entries(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("a zip archive");
    (0..archive.len())
        .map(|index| {
            let mut entry = archive.by_index(index).expect("an entry");
            let mut contents = Vec::new();
            entry.read_to_end(&mut contents).expect("the entry's bytes");
            (entry.name().expect("a name").into_owned(), contents)
        })
        .collect()
}

/// `design` written as a `.ork` file and read back: the design read, the text of the file's
/// `rocket.ork` exactly as written, and the export's warnings.
fn written_and_read(design: &Design) -> (Design, String, Vec<Warning>) {
    let written = write(design, &[]).expect("written");
    let entries = entries(&written.value);
    assert_eq!(entries.len(), 1, "only the design was written");
    assert_eq!(entries[0].0, DESIGN_ENTRY);
    let text = String::from_utf8(entries[0].1.clone()).expect("UTF-8");
    (design_of(&written.value), text, written.warnings)
}

/// The UUID a hand-written design's part named `name` is given ([`design_of`]).
fn uuid_of(name: &str) -> String {
    let tagged = super::rocket::tests::uuids(&format!("<id>{name}</id>"));
    tagged["<id>".len()..tagged.len() - "</id>".len()].to_owned()
}

/// The component a hand-written design names `name`, in `design`.
fn part<'a>(design: &'a Design, name: &str) -> &'a hpr_design::tree::Component {
    component(design, &uuid_of(name))
}

/// The element anywhere under `root` whose `<id>` is the UUID a hand-written design's part named
/// `id` is given.
fn by_id<'a>(root: &'a Element, id: &str) -> &'a Element {
    let id = &uuid_of(id);
    fn find<'a>(element: &'a Element, id: &str) -> Option<&'a Element> {
        if element
            .child("id")
            .is_some_and(|own| own.text().trim() == id)
        {
            return Some(element);
        }
        element.elements().find_map(|child| find(child, id))
    }
    find(root, id).expect("an element with that id")
}

/// The written document `text`, parsed back into elements.
fn root_of(text: &str) -> Element {
    read(text.as_bytes())
        .expect("the written text reads")
        .value
        .document
        .root
}

/// The text of `element`'s child `name`, if it has one.
fn text_of(element: &Element, name: &str) -> Option<String> {
    element.child(name).map(Element::text)
}

/// The child of `element` called `name` whose `configid` is `id`.
fn for_configuration<'a>(element: &'a Element, name: &str, id: &str) -> &'a Element {
    element
        .children_named(name)
        .find(|child| child.attribute("configid") == Some(id))
        .expect("a child for that configuration")
}

/// A document with nothing in it but a rocket's name is written as schema 1.10, in a zip with the
/// design as `rocket.ork`, and reads back as the same design.
#[test]
fn a_bare_rocket_round_trips() {
    let xml = br#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Sounder</name></rocket>
</openrocket>"#;
    let original = design_of(xml);
    let written = write(&original, &[]).expect("written").value;
    let file = read(&written).expect("readable").value;
    assert_eq!(file.container, Container::Zip);
    assert_eq!(file.design_entry.as_deref(), Some(DESIGN_ENTRY));
    assert_eq!(file.document.version, SCHEMA);
    assert_eq!(design(&file).value, original);
    // The entry is stamped with zip's zero date, 1980-01-01, never the clock's: the same design
    // is the same bytes whenever it is written.
    let mut archive = zip::ZipArchive::new(Cursor::new(&written)).expect("a zip archive");
    let stamp = archive
        .by_index(0)
        .expect("an entry")
        .last_modified()
        .expect("a date");
    assert_eq!(stamp, zip::DateTime::DEFAULT);
}

/// An Estes F15 for configuration `config`, with `delay` as its `<delay>`.
fn f15(config: &str, delay: &str) -> String {
    format!(
        "<motor configid=\"{config}\"><type>single</type><manufacturer>Estes</manufacturer>\
         <designation>F15</designation><diameter>0.029</diameter><length>0.114</length>\
         <delay>{delay}</delay></motor>"
    )
}

/// #1353: a motor's nozzle exit goes back as OpenRocket's development line writes it, at the end
/// of its `<motor>`, and reads back to the same nozzle.
#[test]
fn a_nozzle_exit_round_trips() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.11" creator="OpenRocket 26.xx">
  <rocket><name>Sounder</name>
    <motorconfiguration configid="c1" default="true"><name>F15</name></motorconfiguration>
    <subcomponents><stage><name>Sustainer</name><id>sustainer</id><subcomponents>
      <nosecone><name>Nose</name><id>nose</id>
        <material type="bulk" density="1000.0">Invented plastic</material>
        <length>0.15</length><thickness>0.002</thickness><shape>ogive</shape>
        <aftradius>0.0165</aftradius></nosecone>
      <bodytube><name>Body</name><id>body</id>
        <material type="bulk" density="680.0">Invented paper</material>
        <length>0.6</length><thickness>0.001</thickness><radius>0.0165</radius>
        <motormount><ignitionevent>automatic</ignitionevent><ignitiondelay>0.0</ignitiondelay>
          <overhang>0.0</overhang><motor configid="c1"><type>single</type>
          <manufacturer>Estes</manufacturer><designation>F15</designation>
          <diameter>0.029</diameter><length>0.114</length><delay>4.0</delay>
          <nozzleexitdiameter>0.0123</nozzleexitdiameter></motor></motormount></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#;
    let design = design_of(xml.as_bytes());
    let before = &design.motors.configurations[0].motors[0];
    assert_eq!(before.nozzle_exit_diameter_m, Some(0.0123));
    let (back, text, _) = written_and_read(&design);
    let squeezed: String = text.split_whitespace().collect();
    assert!(
        squeezed
            .contains("<delay>4</delay><nozzleexitdiameter>0.0123</nozzleexitdiameter></motor>"),
        "{text}"
    );
    let after = &back.motors.configurations[0].motors[0];
    assert_eq!(after.nozzle_exit_diameter_m, Some(0.0123));
    assert_eq!(
        after.curve.motor().and_then(hpr_motor::SolidMotor::nozzle),
        before.curve.motor().and_then(hpr_motor::SolidMotor::nozzle)
    );
}

/// The invented two-stage design of Loft lesson L67's test: three configurations; a sustainer
/// whose mount lights at its own default in one configuration and differently in the other two
/// (at the booster's burnout and half a second after it, and at its ejection charge and 1.25 s
/// after it); a booster whose motor is plugged in two configurations and has a 3 s delay in the
/// third; a mass override that covers the parts inside, a center-of-gravity override that does
/// not, and parts with no override at all; and a stored simulation with every launch condition.
fn staged_design() -> String {
    let upper = format!(
        "<ignitionevent>automatic</ignitionevent><ignitiondelay>0.0</ignitiondelay>\
         <overhang>0.005</overhang>{}\
         <ignitionconfiguration configid=\"one\"><ignitionevent>burnout</ignitionevent>\
         <ignitiondelay>0.5</ignitiondelay></ignitionconfiguration>{}{}\
         <ignitionconfiguration configid=\"three\"><ignitionevent>ejectioncharge</ignitionevent>\
         <ignitiondelay>1.25</ignitiondelay></ignitionconfiguration>",
        f15("one", "6"),
        f15("two", "4"),
        f15("three", "8"),
    );
    let lower = format!(
        "<ignitionevent>automatic</ignitionevent><ignitiondelay>0.0</ignitiondelay>\
         <overhang>0.01</overhang>{}{}{}",
        f15("one", "none"),
        f15("two", "3"),
        f15("three", "none"),
    );
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Invented two-stager</name><referencetype>maximum</referencetype>
    <motorconfiguration configid="one" default="true"><name>Staged</name></motorconfiguration>
    <motorconfiguration configid="two"/>
    <motorconfiguration configid="three"/>
    <subcomponents>
      <stage><name>Sustainer</name><id>upper</id><subcomponents>
        <nosecone><name>Nose</name><id>nose</id>
          <overridecg>0.0875</overridecg><overridesubcomponentscg>false</overridesubcomponentscg>
          <material type="bulk" density="1050.0">Invented plastic</material>
          <length>0.14</length><thickness>0.002</thickness><shape>ogive</shape>
          <shapeparameter>1.0</shapeparameter><aftradius>0.0195</aftradius></nosecone>
        <bodytube><name>Upper body</name><id>upper-body</id>
          <overridemass>0.2375</overridemass>
          <overridesubcomponentsmass>true</overridesubcomponentsmass>
          <material type="bulk" density="680.0">Invented card</material>
          <length>0.45</length><thickness>0.0008</thickness><radius>0.0195</radius>
          <subcomponents>
            <innertube><name>Upper mount</name><id>upper-mount</id>
              <axialoffset method="bottom">0.0</axialoffset>
              <material type="bulk" density="680.0">Invented card</material>
              <length>0.15</length><outerradius>0.0152</outerradius>
              <thickness>0.0005</thickness>
              <motormount>{upper}</motormount></innertube>
          </subcomponents></bodytube>
      </subcomponents></stage>
      <stage><name>Booster</name><id>lower</id>
        <separationevent>burnout</separationevent><separationdelay>0.0</separationdelay>
        <subcomponents>
          <bodytube><name>Booster body</name><id>lower-body</id>
            <material type="bulk" density="680.0">Invented card</material>
            <length>0.3</length><thickness>0.0008</thickness><radius>0.0195</radius>
            <motormount>{lower}</motormount></bodytube>
      </subcomponents></stage>
    </subcomponents></rocket>
  <simulations>
    <simulation status="uptodate"><name>Breezy field</name>
      <simulator>RK4Simulator</simulator><calculator>BarrowmanCalculator</calculator>
      <conditions>
        <configid>one</configid><launchrodlength>1.83</launchrodlength>
        <launchintowind>false</launchintowind><launchrodangle>4.5</launchrodangle>
        <launchroddirection>200.0</launchroddirection><windaverage>3.6</windaverage>
        <windturbulence>0.12</windturbulence><winddirection>0.35</winddirection>
        <wind model="average"><speed>3.6</speed><direction>0.35</direction>
          <standarddeviation>0.432</standarddeviation></wind>
        <windmodeltype>Average</windmodeltype>
        <launchaltitude>1401.5</launchaltitude><launchlatitude>40.5</launchlatitude>
        <launchlongitude>-104.25</launchlongitude><geodeticmethod>spherical</geodeticmethod>
        <atmosphere model="extendedisa"><basetemperature>295.4</basetemperature>
          <basepressure>86000.0</basepressure></atmosphere>
        <timestep>0.01</timestep><maxtime>600.0</maxtime>
      </conditions>
      <flightdata maxaltitude="412.5" maxvelocity="98.25" timetoapogee="9.75"/>
    </simulation>
  </simulations>
</openrocket>"#
    )
}

/// Loft lesson L67. Loft's `.ork` export lost four things a design says and made up a fifth: it
/// wrote a plugged motor's delay as 0 s, which OpenRocket reads as an ejection charge at burnout
/// (42 motors in its corpus); it wrote when a motor lights only at the mount, so every
/// configuration lit the same way; it wrote no launch conditions for a stored simulation; and it
/// wrote the masses it had worked out as overrides, so a part nobody had overridden came back
/// overridden.
///
/// Here a two-stage design with three configurations is written with `write` and read back. The
/// whole design comes back equal; the plugged booster reads back plugged, not as a 0 s delay; the
/// sustainer lights three different ways in three configurations; the simulation's conditions
/// come back one by one; and the only overrides in the written file are the two the design had,
/// each with its own flag as given.
#[test]
fn round_trip_keeps_delays_ignition_conditions_and_override_flags() {
    let original = design_of(staged_design().as_bytes());
    let ids: Vec<&str> = original
        .motors
        .configurations
        .iter()
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!(ids, ["one", "two", "three"], "the design is as meant");

    let (back, text, warnings) = written_and_read(&original);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_same(&original, &back);
    assert_eq!(back, original);

    // The motor in `mount` in configuration `id`, in `design`.
    let motor = |design: &Design, id: &str, mount: &str| {
        design
            .motors
            .configurations
            .iter()
            .find(|c| c.id == id)
            .and_then(|c| c.motors.iter().find(|m| m.mount == uuid_of(mount)))
            .cloned()
            .expect("the motor")
    };

    // Plugged is plugged, and a delay is its seconds, in the design read back.
    for (id, delay) in [
        ("one", Delay::Plugged),
        ("two", Delay::Seconds(3.0)),
        ("three", Delay::Plugged),
    ] {
        assert_eq!(
            motor(&original, id, "lower-body").delay,
            Some(delay),
            "{id}"
        );
        assert_eq!(motor(&back, id, "lower-body").delay, Some(delay), "{id}");
    }
    // And in the file: `none`, never a 0 s delay.
    let root = root_of(&text);
    let lower = by_id(&root, "lower-body")
        .child("motormount")
        .expect("the booster's mount");
    for (id, delay) in [("one", "none"), ("two", "3"), ("three", "none")] {
        let written = for_configuration(lower, "motor", id);
        assert_eq!(text_of(written, "delay").as_deref(), Some(delay), "{id}");
    }
    assert!(!text.contains("<delay>0</delay>"), "{text}");
    assert!(!text.contains("<delay>0.0</delay>"), "{text}");

    // Each configuration lights the sustainer its own way.
    for (id, event, delay_s) in [
        ("one", IgnitionEvent::Burnout, 0.5),
        ("two", IgnitionEvent::Automatic, 0.0),
        ("three", IgnitionEvent::EjectionCharge, 1.25),
    ] {
        let ignition = Ignition { event, delay_s };
        assert_eq!(
            motor(&original, id, "upper-mount").ignition,
            ignition,
            "{id}"
        );
        assert_eq!(motor(&back, id, "upper-mount").ignition, ignition, "{id}");
    }
    // In the file, each configuration states its own; the mount's own is OpenRocket's default,
    // since its motors differ.
    let upper = by_id(&root, "upper-mount")
        .child("motormount")
        .expect("the sustainer's mount");
    assert_eq!(
        text_of(upper, "ignitionevent").as_deref(),
        Some("automatic")
    );
    assert_eq!(text_of(upper, "ignitiondelay").as_deref(), Some("0"));
    for (id, event, delay) in [
        ("one", "burnout", "0.5"),
        ("two", "automatic", "0"),
        ("three", "ejectioncharge", "1.25"),
    ] {
        let written = for_configuration(upper, "ignitionconfiguration", id);
        assert_eq!(text_of(written, "ignitionevent").as_deref(), Some(event));
        assert_eq!(text_of(written, "ignitiondelay").as_deref(), Some(delay));
    }

    // The launch conditions, one by one, to the bit.
    let conditions = |design: &Design| {
        design.simulations[0]
            .conditions
            .clone()
            .expect("the conditions")
    };
    let (was, is) = (conditions(&original), conditions(&back));
    let bits = |value: Option<f64>| value.expect("a stated condition").to_bits();
    for (name, was, is) in [
        ("rod length", was.rod_length_m, is.rod_length_m),
        ("rod angle", was.rod_angle_rad, is.rod_angle_rad),
        ("rod direction", was.rod_direction_rad, is.rod_direction_rad),
        ("wind speed", was.wind_speed_m_s, is.wind_speed_m_s),
        ("turbulence", was.wind_turbulence, is.wind_turbulence),
        ("wind direction", was.wind_from_rad, is.wind_from_rad),
        ("altitude", was.launch_altitude_m, is.launch_altitude_m),
        ("latitude", was.latitude_deg, is.latitude_deg),
        ("longitude", was.longitude_deg, is.longitude_deg),
        ("time step", was.time_step_s, is.time_step_s),
        ("maximum time", was.max_time_s, is.max_time_s),
    ] {
        assert_eq!(bits(was), bits(is), "{name}");
    }
    assert_eq!(was.rod_angle_rad, Some(4.5_f64.to_radians()));
    assert_eq!(was.configuration.as_deref(), Some("one"));
    assert_eq!(is.configuration, was.configuration);
    assert_eq!(is.into_wind, Some(false));
    assert_eq!(is.wind_model, was.wind_model);
    assert_eq!(is.wind_levels, was.wind_levels);
    assert_eq!(is.wind_levels_above, was.wind_levels_above);
    assert_eq!(is.geodetic_method.as_deref(), Some("spherical"));
    assert!(was.atmosphere.is_some());
    assert_eq!(is.atmosphere, was.atmosphere);
    for written in [
        "<configid>one</configid>",
        "<launchrodangle>4.5</launchrodangle>",
        "<launchroddirection>200</launchroddirection>",
        "<windaverage>3.6</windaverage>",
        "<standarddeviation>0.432</standarddeviation>",
        "<launchlongitude>-104.25</launchlongitude>",
        "<timestep>0.01</timestep>",
    ] {
        assert!(text.contains(written), "{written} in {text}");
    }

    // The overrides are the design's two, each with its flag as given; nothing is overridden
    // that was not.
    let nose = by_id(&root, "nose");
    assert_eq!(text_of(nose, "overridecg").as_deref(), Some("0.0875"));
    assert_eq!(
        text_of(nose, "overridesubcomponentscg").as_deref(),
        Some("false")
    );
    assert_eq!(text_of(nose, "overridemass"), None);
    assert_eq!(text_of(nose, "overridesubcomponentsmass"), None);
    let body = by_id(&root, "upper-body");
    assert_eq!(text_of(body, "overridemass").as_deref(), Some("0.2375"));
    assert_eq!(
        text_of(body, "overridesubcomponentsmass").as_deref(),
        Some("true")
    );
    assert_eq!(text_of(body, "overridecg"), None);
    assert_eq!(text_of(body, "overridesubcomponentscg"), None);
    for id in ["upper", "lower", "upper-mount", "lower-body"] {
        let element = by_id(&root, id);
        let overrides: Vec<&str> = element
            .elements()
            .map(|child| child.name.as_str())
            .filter(|name| name.starts_with("override"))
            .collect();
        assert!(overrides.is_empty(), "{id} has {overrides:?}");
    }
    assert_eq!(text.matches("<overridemass>").count(), 1, "{text}");
    assert_eq!(text.matches("<overridecg>").count(), 1, "{text}");
    assert!(!part(&back, "nose").overrides_include_children);
    assert!(part(&back, "upper-body").overrides_include_children);
    assert!(part(&back, "lower-body").overrides.is_empty());
}

/// A freeform fin's outline, `[x, h]` from the root leading edge in meters: numbers whose
/// shortest decimals run to 16 and 17 significant digits, such as `0.1 + 0.2` and a third.
fn awkward_outline() -> Vec<[f64; 2]> {
    vec![
        [0.0, 0.0],
        [0.0254 * 7.0 / 16.0, (0.1 + 0.2) / 3.0],
        [0.1 + 0.2 / 3.0, 0.123_456_789_012_345_68],
        [0.187_654_321_098_765_43, 0.098_765_432_109_876_54],
        [0.2 + 0.1 * 0.7, 0.0],
    ]
}

/// Loft lesson L68. Loft's `.ork` export wrote a freeform fin set as the trapezoid of the same
/// area, which OpenRocket then flew with fins 42% too big; it dropped a cluster's scale and
/// rotation, so the motor tubes moved; and it rounded every number to six decimals.
///
/// Here a freeform fin set whose points have 16- and 17-digit coordinates, a four-tube cluster
/// spread by 1.15 and turned 22.5°, and lengths and walls in fractions of an inch are written and
/// read back. The design comes back equal; the fin's points and the cluster's places come back to
/// the bit; the cluster is written with its own scale and rotation, and the tube's roll angle,
/// which turns the pattern too, under `radialdirection`, the name OpenRocket 24.12 reads on an
/// inner tube (it ignores `angleoffset` there, as the small design's test says); and every number
/// in the written file parses to exactly the design's.
#[test]
fn fin_points_clusters_and_floats_round_trip_exactly() {
    let outline = awkward_outline();
    let points: String = outline
        .iter()
        .map(|[x, h]| format!("<point x=\"{x}\" y=\"{h}\"/>"))
        .collect();
    let body_length_m: f64 = 0.3048 * 2.0 + 0.1 * 3.0;
    let body_radius_m: f64 = 0.0254 * 3.0 / 2.0;
    let fin_thickness_m: f64 = 0.0254 / 16.0;
    let mount_length_m: f64 = 0.0254 * 9.5;
    let mount_wall_m: f64 = 0.0254 / 64.0;
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Invented awkward numbers</name><referencetype>maximum</referencetype>
    <subcomponents><stage><name>Sustainer</name><id>stage</id><subcomponents>
      <nosecone><name>Nose</name><id>nose</id>
        <material type="bulk" density="1050.0">Invented plastic</material>
        <length>0.3</length><thickness>0.002</thickness><shape>conical</shape>
        <aftradius>{body_radius_m}</aftradius></nosecone>
      <bodytube><name>Body</name><id>body</id>
        <material type="bulk" density="680.0">Invented card</material>
        <length>{body_length_m}</length><thickness>0.0015</thickness>
        <radius>{body_radius_m}</radius>
        <subcomponents>
          <freeformfinset><name>Fins</name><id>fins</id>
            <instancecount>4</instancecount><axialoffset method="bottom">0.0</axialoffset>
            <material type="bulk" density="1200.0">Invented plywood</material>
            <thickness>{fin_thickness_m}</thickness><crosssection>square</crosssection>
            <finpoints>{points}</finpoints></freeformfinset>
          <innertube><name>Cluster</name><id>cluster</id>
            <axialoffset method="bottom">0.0</axialoffset>
            <material type="bulk" density="680.0">Invented card</material>
            <length>{mount_length_m}</length><outerradius>0.0127</outerradius>
            <thickness>{mount_wall_m}</thickness><radialposition>0.0</radialposition>
            <angleoffset>10.0</angleoffset>
            <clusterconfiguration>4-ring</clusterconfiguration>
            <clusterscale>1.15</clusterscale><clusterrotation>22.5</clusterrotation></innertube>
        </subcomponents></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#
    );
    let original = design_of(xml.as_bytes());

    // The fin's points and the cluster's places, as a design holds them.
    let outline_of = |design: &Design| match &part(design, "fins").part {
        Part::FinSet(fins) => match &fins.planform {
            FinPlanform::Freeform { points_m, .. } => points_m.clone(),
            other => panic!("a freeform fin, not {other:?}"),
        },
        other => panic!("a fin set, not {other:?}"),
    };
    let places_of = |design: &Design| match &part(design, "cluster").part {
        Part::InnerTube(tube) => tube.cluster_m.clone(),
        other => panic!("an inner tube, not {other:?}"),
    };
    let bits = |points: &[[f64; 2]]| -> Vec<[u64; 2]> {
        points
            .iter()
            .map(|[x, y]| [x.to_bits(), y.to_bits()])
            .collect()
    };
    // The reader took the outline exactly as it was written, and made a cluster of four.
    assert_eq!(bits(&outline_of(&original)), bits(&outline));
    assert_eq!(places_of(&original).len(), 4);

    let (back, text, warnings) = written_and_read(&original);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_same(&original, &back);
    assert_eq!(back, original);
    assert_eq!(bits(&outline_of(&back)), bits(&outline));
    assert_eq!(bits(&places_of(&back)), bits(&places_of(&original)));

    // The outline is written as points, not as some trapezoid, and each coordinate parses to the
    // same bits. None of them survives rounding to six decimals, so none was rounded.
    let root = root_of(&text);
    let fins = by_id(&root, "fins");
    assert_eq!(fins.name, "freeformfinset");
    for name in ["rootchord", "tipchord", "sweeplength", "height"] {
        assert_eq!(text_of(fins, name), None, "{name}");
    }
    let written: Vec<[f64; 2]> = fins
        .child("finpoints")
        .expect("the outline")
        .children_named("point")
        .map(|point| {
            let number = |name: &str| -> f64 {
                point
                    .attribute(name)
                    .expect("a coordinate")
                    .parse()
                    .expect("a number")
            };
            [number("x"), number("y")]
        })
        .collect();
    assert_eq!(bits(&written), bits(&outline));
    let six = |value: f64| format!("{value:.6}").parse::<f64>().expect("a number");
    for [x, h] in &outline[1..outline.len() - 1] {
        assert_ne!(six(*x).to_bits(), x.to_bits(), "{x} is awkward");
        assert_ne!(six(*h).to_bits(), h.to_bits(), "{h} is awkward");
    }

    // The cluster keeps its pattern, and its scale and rotation are written, not 1 and 0.
    let cluster = by_id(&root, "cluster");
    assert_eq!(
        text_of(cluster, "clusterconfiguration").as_deref(),
        Some("4-ring")
    );
    assert_eq!(text_of(cluster, "clusterscale").as_deref(), Some("1.15"));
    assert_eq!(text_of(cluster, "clusterrotation").as_deref(), Some("22.5"));
    assert_eq!(text_of(cluster, "radialdirection").as_deref(), Some("10"));
    assert_eq!(text_of(cluster, "angleoffset"), None);

    // The lengths and walls, each needing more than six decimals, parse to the same bits.
    let body = by_id(&root, "body");
    for (element, name, value) in [
        (body, "length", body_length_m),
        (body, "radius", body_radius_m),
        (fins, "thickness", fin_thickness_m),
        (cluster, "length", mount_length_m),
        (cluster, "thickness", mount_wall_m),
    ] {
        let written: f64 = text_of(element, name)
            .expect("the tag")
            .parse()
            .expect("a number");
        assert_eq!(written.to_bits(), value.to_bits(), "{name}");
    }
    assert_ne!(six(mount_wall_m).to_bits(), mount_wall_m.to_bits());
    assert_ne!(six(fin_thickness_m).to_bits(), fin_thickness_m.to_bits());
}

/// A small one-stage design with nothing in it hpr keeps unread: a nose cone, and a body tube
/// holding a parachute, a fin set and an inner tube that mounts a C6 in the design's one
/// configuration.
const SMALL: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Invented small rocket</name><referencetype>maximum</referencetype>
    <motorconfiguration configid="00000000-0000-4000-8000-0000000000c1" default="true"/>
    <subcomponents><stage><name>Sustainer</name><id>00000000-0000-4000-8000-000000000001</id><subcomponents>
      <nosecone><name>Nose cone</name><id>00000000-0000-4000-8000-000000000002</id><finish>normal</finish>
        <material type="bulk" density="1050.0">Invented plastic</material>
        <length>0.09</length><thickness>0.002</thickness><shape>ogive</shape>
        <shapeparameter>1.0</shapeparameter><aftradius>0.0124</aftradius>
        <isflipped>false</isflipped></nosecone>
      <bodytube><name>Body tube</name><id>00000000-0000-4000-8000-000000000003</id><finish>smooth</finish>
        <material type="bulk" density="680.0">Invented card</material>
        <length>0.28</length><thickness>0.0008</thickness><radius>0.0124</radius>
        <subcomponents>
          <parachute><name>Parachute</name><id>00000000-0000-4000-8000-000000000004</id>
            <axialoffset method="top">0.03</axialoffset>
            <packedlength>0.04</packedlength><packedradius>0.009</packedradius>
            <radialposition>0.0</radialposition><cd>auto</cd>
            <material type="surface" density="0.05">Invented nylon</material>
            <deployevent>ejection</deployevent><deployaltitude>200.0</deployaltitude>
            <deploydelay>0.0</deploydelay><diameter>0.3</diameter><linecount>6</linecount>
            <linelength>0.25</linelength>
            <linematerial type="line" density="0.002">Invented cord</linematerial></parachute>
          <trapezoidfinset><name>Fins</name><id>00000000-0000-4000-8000-000000000005</id><instancecount>3</instancecount>
            <axialoffset method="bottom">0.0</axialoffset><finish>normal</finish>
            <material type="bulk" density="680.0">Invented card</material>
            <thickness>0.002</thickness><crosssection>rounded</crosssection><cant>0.0</cant>
            <rootchord>0.05</rootchord><tipchord>0.025</tipchord>
            <sweeplength>0.03</sweeplength><height>0.035</height></trapezoidfinset>
          <innertube><name>Motor mount</name><id>00000000-0000-4000-8000-000000000006</id>
            <axialoffset method="bottom">0.004</axialoffset>
            <material type="bulk" density="680.0">Invented card</material>
            <length>0.07</length><outerradius>0.0095</outerradius><thickness>0.0005</thickness>
            <radialposition>0.0</radialposition>
            <motormount><ignitionevent>automatic</ignitionevent>
              <ignitiondelay>0.0</ignitiondelay><overhang>0.004</overhang>
              <motor configid="00000000-0000-4000-8000-0000000000c1"><type>single</type><manufacturer>Estes</manufacturer>
                <designation>C6</designation><diameter>0.018</diameter><length>0.07</length>
                <delay>5.0</delay></motor>
              <ignitionconfiguration configid="00000000-0000-4000-8000-0000000000c1"><ignitionevent>automatic</ignitionevent>
                <ignitiondelay>0.0</ignitiondelay></ignitionconfiguration></motormount>
          </innertube>
        </subcomponents></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#;

/// The written document for the small design, in full. Each element is one the readers ask for,
/// under the name and in the form OpenRocket 24.12 writes it, derived by hand from the readers'
/// tags: a stage, its parts in the order it holds them, a material with its kind of density, a
/// position with the end it is measured from, the motor in its configuration followed by that
/// configuration's ignition, and the parachute's drag and deployment. A number is its shortest
/// decimal (`5`, not `5.0`), which OpenRocket reads as the same number.
///
/// A part's roll angle is under the name OpenRocket 24.12 reads for its kind: `angleoffset` on a
/// fin set, and `radialdirection` on a parachute and an inner tube. Loaded as an external oracle,
/// OpenRocket 24.12 warns "Unknown parameter type 'angleoffset' for Parachute, ignoring" (and the
/// same for an inner tube, coupler, engine block, streamer, shock cord and mass component) and
/// leaves the angle at zero; it reads `radialdirection` on each of those. The ids are UUIDs
/// because OpenRocket refuses a file whose ids are not.
const SMALL_WRITTEN: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="FusionSpace HPR VERSION · FS-ACHERNAR · SW · TOOL 001">
  <rocket>
    <name>Invented small rocket</name>
    <referencetype>maximum</referencetype>
    <motorconfiguration configid="00000000-0000-4000-8000-0000000000c1" default="true"/>
    <subcomponents>
      <stage>
        <name>Sustainer</name>
        <id>00000000-0000-4000-8000-000000000001</id>
        <subcomponents>
          <nosecone>
            <name>Nose cone</name>
            <id>00000000-0000-4000-8000-000000000002</id>
            <length>0.09</length>
            <aftradius>0.0124</aftradius>
            <thickness>0.002</thickness>
            <shape>ogive</shape>
            <shapeparameter>1</shapeparameter>
            <material type="bulk" density="1050">Invented plastic</material>
            <isflipped>false</isflipped>
            <finish>normal</finish>
          </nosecone>
          <bodytube>
            <name>Body tube</name>
            <id>00000000-0000-4000-8000-000000000003</id>
            <length>0.28</length>
            <radius>0.0124</radius>
            <thickness>0.0008</thickness>
            <material type="bulk" density="680">Invented card</material>
            <finish>smooth</finish>
            <subcomponents>
              <parachute>
                <name>Parachute</name>
                <id>00000000-0000-4000-8000-000000000004</id>
                <axialoffset method="top">0.03</axialoffset>
                <diameter>0.3</diameter>
                <material type="surface" density="0.05">Invented nylon</material>
                <linecount>6</linecount>
                <linelength>0.25</linelength>
                <linematerial type="line" density="0.002">Invented cord</linematerial>
                <packedlength>0.04</packedlength>
                <packedradius>0.009</packedradius>
                <radialposition>0</radialposition>
                <radialdirection>0</radialdirection>
                <cd>auto</cd>
                <deployevent>ejection</deployevent>
                <deployaltitude>200</deployaltitude>
                <deploydelay>0</deploydelay>
              </parachute>
              <trapezoidfinset>
                <name>Fins</name>
                <id>00000000-0000-4000-8000-000000000005</id>
                <axialoffset method="bottom">0</axialoffset>
                <instancecount>3</instancecount>
                <radiusoffset>0</radiusoffset>
                <angleoffset>0</angleoffset>
                <material type="bulk" density="680">Invented card</material>
                <thickness>0.002</thickness>
                <crosssection>rounded</crosssection>
                <cant>0</cant>
                <rootchord>0.05</rootchord>
                <tipchord>0.025</tipchord>
                <sweeplength>0.03</sweeplength>
                <height>0.035</height>
                <finish>normal</finish>
              </trapezoidfinset>
              <innertube>
                <name>Motor mount</name>
                <id>00000000-0000-4000-8000-000000000006</id>
                <axialoffset method="bottom">0.004</axialoffset>
                <length>0.07</length>
                <outerradius>0.0095</outerradius>
                <thickness>0.0005</thickness>
                <radialposition>0</radialposition>
                <radialdirection>0</radialdirection>
                <material type="bulk" density="680">Invented card</material>
                <motormount>
                  <ignitionevent>automatic</ignitionevent>
                  <ignitiondelay>0</ignitiondelay>
                  <overhang>0.004</overhang>
                  <motor configid="00000000-0000-4000-8000-0000000000c1">
                    <type>single</type>
                    <manufacturer>Estes</manufacturer>
                    <designation>C6</designation>
                    <diameter>0.018</diameter>
                    <length>0.07</length>
                    <delay>5</delay>
                  </motor>
                  <ignitionconfiguration configid="00000000-0000-4000-8000-0000000000c1">
                    <ignitionevent>automatic</ignitionevent>
                    <ignitiondelay>0</ignitiondelay>
                  </ignitionconfiguration>
                </motormount>
              </innertube>
            </subcomponents>
          </bodytube>
        </subcomponents>
      </stage>
    </subcomponents>
  </rocket>
</openrocket>
"#;

/// The small design is written as exactly the document above, and reads back as itself.
#[test]
fn a_small_design_is_written_as_expected() {
    let original = design_of(SMALL.as_bytes());
    assert!(
        original.extensions.x_openrocket.tags.is_empty()
            && original.extensions.x_openrocket.attributes.is_empty()
            && original.extensions.x_openrocket.sections.is_empty(),
        "the design keeps nothing unread: {:?}",
        original.extensions
    );
    let written = document(&original);
    assert!(written.warnings.is_empty(), "{:?}", written.warnings);
    let text = written.value.to_xml();
    let expected = SMALL_WRITTEN.replace("VERSION", env!("CARGO_PKG_VERSION"));
    assert_eq!(text, expected);
    assert_eq!(design_of(text.as_bytes()), original);
}

/// The `creator` names the program, its version and its designation in the FusionSpace product
/// system, as every file hpr writes does; a `.ork` read back keeps it as written, and writing
/// that design again puts one stamp there, not two.
#[test]
fn the_creator_names_the_program_version_and_designation() {
    let original = design_of(SMALL.as_bytes());
    let text = document(&original).value.to_xml();
    let creator = format!(
        "creator=\"FusionSpace HPR {} · FS-ACHERNAR · SW · TOOL 001\"",
        env!("CARGO_PKG_VERSION")
    );
    assert!(text.contains(&creator), "{text}");
    assert_eq!(creator, format!("creator=\"{}\"", hpr_core::tool::stamp()));
    let file = read(text.as_bytes()).expect("a readable .ork").value;
    assert_eq!(
        file.document.creator.as_deref(),
        Some(hpr_core::tool::stamp().as_str())
    );
    let again = document(&design(&file).value).value.to_xml();
    assert_eq!(again.matches("TOOL 001").count(), 1, "{again}");
    assert!(!again.contains("TOOL 005"), "{again}");
    assert_eq!(again, text);
    // A file stamped under the name written before ADR-199, `hpr-sim`, with either designation
    // (`FS · SW · TOOL 005` was written before ADR-198), reads, and its design writes back with
    // this build's stamp alone.
    for designation in ["FS · SW · TOOL 005", "FS-ACHERNAR · SW · TOOL 001"] {
        let old = text.replace(
            &hpr_core::tool::stamp(),
            &format!("hpr-sim {} · {designation}", env!("CARGO_PKG_VERSION")),
        );
        assert_ne!(old, text);
        let file = read(old.as_bytes()).expect("a readable .ork").value;
        assert_eq!(document(&design(&file).value).value.to_xml(), text);
    }
}

/// `write` puts the design first, as `rocket.ork`, and then each attachment in the order given,
/// byte for byte; an attachment called `rocket.ork` would be a second design, so it is left out
/// with a warning. Reading the file back gives the same attachments and the same design.
#[test]
fn attachments_follow_the_design_and_one_named_like_it_is_skipped() {
    let original = design_of(SMALL.as_bytes());
    let attachment = |name: &str, bytes: &[u8]| Attachment {
        name: name.to_owned(),
        bytes: bytes.to_vec(),
    };
    let curve = attachment(
        "thrustcurves/Invented_G42.rse",
        b"<engine-database>an invented curve</engine-database>",
    );
    let image = attachment("preview.png", b"\x89PNG\r\n\x1a\n\x00\xffinvented pixels");
    let impostor = attachment(DESIGN_ENTRY, b"<openrocket version=\"1.10\"/>");
    let empty = attachment("decals/empty.png", b"");
    let written = write(
        &original,
        &[curve.clone(), impostor, image.clone(), empty.clone()],
    )
    .expect("written");

    assert_eq!(written.warnings.len(), 1, "{:?}", written.warnings);
    let warning = &written.warnings[0];
    assert_eq!(warning.at, DESIGN_ENTRY);
    assert_eq!(warning.kind, super::super::WarningKind::Skipped);
    assert!(warning.message.contains("rocket.ork"), "{warning:?}");

    let entries = entries(&written.value);
    let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [DESIGN_ENTRY, &curve.name, &image.name, &empty.name],
        "the design first, the impostor left out"
    );
    assert_eq!(
        entries[0].1,
        document(&original).value.to_xml().into_bytes(),
        "the design entry is the design's document"
    );

    let file = read(&written.value).expect("readable").value;
    assert_eq!(file.design_entry.as_deref(), Some(DESIGN_ENTRY));
    assert_eq!(file.attachments, [curve, image, empty]);
    assert_eq!(design(&file).value, original);
}

/// OpenRocket 24.12 will not open a file holding an id that is not a UUID, so the export leaves
/// such an id out and OpenRocket gives the part one of its own. A part the file gave no id reads
/// with an id the reader invents, and reading the export invents the same one again, so that one
/// goes unremarked; a part the file named some other way reads back under an invented id instead,
/// and the export warns of it.
#[test]
fn ids_openrocket_would_refuse_are_left_out() {
    let xml = br#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Probe</name><referencetype>maximum</referencetype>
    <subcomponents><stage><name>Sustainer</name><id>sustainer</id><subcomponents>
      <nosecone><name>Nose</name>
        <material type="bulk" density="1000.0">Invented plastic</material>
        <length>0.2</length><thickness>0.002</thickness><shape>conical</shape>
        <aftradius>0.02</aftradius></nosecone>
      <bodytube><name>Tube</name><id>0f0e0d0c-0b0a-4900-8800-070605040302</id>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.5</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#;
    let file = read(xml).expect("readable").value;
    let original = design(&file).value;
    let written = document(&original);
    let text = written.value.to_xml();
    assert!(!text.contains("<id>sustainer</id>"), "{text}");
    // One warning, for the stage's id; none for the nose cone's, which the reader invented.
    assert_eq!(written.warnings.len(), 1, "{:?}", written.warnings);
    let warning = &written.warnings[0];
    assert_eq!(warning.at, "openrocket/rocket/stage[0]");
    assert_eq!(warning.kind, super::super::WarningKind::Dropped);
    assert!(
        warning.message.contains("the id `sustainer` is not a UUID"),
        "{}",
        warning.message
    );
    assert_eq!(text.matches("<id>").count(), 1, "{text}");
    let back = design(&read(text.as_bytes()).expect("readable").value).value;
    let (was, is) = (&original.rocket.stages[0], &back.rocket.stages[0]);
    assert_eq!(was.id, "sustainer");
    assert_ne!(is.id, was.id);
    let ids = |stage: &hpr_design::tree::Stage| {
        stage
            .components
            .iter()
            .map(|c| c.id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(is), ids(was));
    assert_eq!(ids(was)[1], "0f0e0d0c-0b0a-4900-8800-070605040302");
}

/// A design whose parts list their configurations' tags `b`'s first, while the rocket declares
/// configuration `a` before `b`, the order the export writes them in. Each tag for `b` may hold
/// something the reader drops, and so keeps: `b_motor` in its motor, `b_ignition` in its
/// ignition, and `b_deploy` in its parachute's deployment.
fn configurations_listed_backwards(b_motor: &str, b_ignition: &str, b_deploy: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Probe</name><referencetype>maximum</referencetype>
    <motorconfiguration configid="a" default="true"><name>First</name></motorconfiguration>
    <motorconfiguration configid="b"><name>Second</name></motorconfiguration>
    <subcomponents><stage><name>Sustainer</name><id>sustainer</id><subcomponents>
      <nosecone><name>Nose</name><id>nose</id>
        <length>0.25</length><thickness>0.002</thickness><shape>conical</shape>
        <aftradius>auto</aftradius></nosecone>
      <bodytube><name>Tube</name><id>tube</id>
        <length>0.8</length><thickness>0.0015</thickness><radius>0.05</radius>
        <motormount><ignitionevent>automatic</ignitionevent><ignitiondelay>0.0</ignitiondelay>
          <overhang>0.005</overhang>
          <motor configid="b"><type>single</type><manufacturer>Estes</manufacturer>
            <designation>F15</designation><diameter>0.029</diameter><length>0.114</length>
            {b_motor}</motor>
          <motor configid="a"><type>single</type><manufacturer>Estes</manufacturer>
            <designation>F15</designation><diameter>0.029</diameter><length>0.114</length>
            <delay>none</delay></motor>
          <ignitionconfiguration configid="b">{b_ignition}</ignitionconfiguration>
          <ignitionconfiguration configid="a"><ignitionevent>burnout</ignitionevent>
            <ignitiondelay>0.5</ignitiondelay></ignitionconfiguration>
        </motormount>
        <subcomponents>
          <parachute><name>Main</name><id>main</id>
            <axialoffset method="top">0.02</axialoffset>
            <packedlength>0.08</packedlength><packedradius>0.02</packedradius>
            <material type="surface" density="0.067">Invented nylon</material>
            <deployevent>apogee</deployevent><deploydelay>0.0</deploydelay>
            <deploymentconfiguration configid="b">{b_deploy}</deploymentconfiguration>
            <deploymentconfiguration configid="a"><deployevent>altitude</deployevent>
              <deployaltitude>200.0</deployaltitude></deploymentconfiguration>
            <diameter>0.9</diameter><linecount>8</linecount><linelength>0.8</linelength>
            <linematerial type="line" density="0.0023">Invented line</linematerial></parachute>
        </subcomponents></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#
    )
}

/// A tag that belongs to one configuration is kept by that configuration, not by its place in
/// the file. Here each part lists configuration `b`'s tag before `a`'s, and the export writes
/// `a`'s first, in the design's order; what the reader kept from `b`'s tag (an empty deployment
/// event, an unreadable motor delay or ignition delay) must go back into `b`'s tag, where it
/// changes nothing `a` says. Counted by place, it would land in `a`'s and replace what `a` says:
/// `a`'s parachute would open at apogee, its motor would lose its plug, or its ignition its
/// delay. The design and the reader's warnings come back the same, and it is written the same
/// again.
#[test]
fn a_configurations_kept_tags_go_back_to_that_configuration() {
    for (b_motor, b_ignition, b_deploy) in [
        (
            "<delay>4</delay>",
            "<ignitionevent>ejection</ignitionevent>",
            "<deployevent></deployevent>",
        ),
        (
            "<delay>soon</delay>",
            "<ignitionevent>ejection</ignitionevent>",
            "<deployevent>altitude</deployevent><deployaltitude>150</deployaltitude>",
        ),
        (
            "<delay>4</delay>",
            "<ignitionevent>ejection</ignitionevent><ignitiondelay>soon</ignitiondelay>",
            "<deployevent>altitude</deployevent><deployaltitude>150</deployaltitude>",
        ),
    ] {
        // The readers trim a configuration's id; a path to a tag of one must too.
        for padded in [false, true] {
            let xml = configurations_listed_backwards(b_motor, b_ignition, b_deploy);
            let xml = if padded {
                xml.replace(r#"configid="b""#, r#"configid=" b ""#)
            } else {
                xml
            };
            let xml = super::rocket::tests::uuids(&xml);
            let original = design(&read(xml.as_bytes()).expect("readable").value);
            assert!(!original.warnings.is_empty(), "b's tag drops something");
            assert!(!original.value.extensions.x_openrocket.tags.is_empty());
            let written = document(&original.value);
            assert!(written.warnings.is_empty(), "{:?}", written.warnings);
            let text = written.value.to_xml();
            let back = design(&read(text.as_bytes()).expect("readable").value);
            assert_eq!(back.value, original.value, "{text}");
            assert_eq!(back.warnings, original.warnings, "{text}");
            assert_eq!(document(&back.value).value.to_xml(), text);
            // `a` still says what it said.
            let root = root_of(&text);
            let parachute = by_id(&root, "main");
            let a = for_configuration(parachute, "deploymentconfiguration", "a");
            assert_eq!(text_of(a, "deployevent").as_deref(), Some("altitude"));
            let mount = by_id(&root, "tube").child("motormount").expect("a mount");
            let a = for_configuration(mount, "motor", "a");
            assert_eq!(text_of(a, "delay").as_deref(), Some("none"));
            let a = for_configuration(mount, "ignitionconfiguration", "a");
            assert_eq!(text_of(a, "ignitiondelay").as_deref(), Some("0.5"));
        }
    }
}

/// A design edited or built by hand, or read from JSON, can hold a kept path whose count no file
/// gave: a stage flag or a copy of a tag two million, or `usize::MAX`, places in. The export
/// writes no more than it could fill; what is kept there is left out with the warning that it has
/// no place, and nothing overflows.
#[test]
fn a_kept_path_counting_past_anything_written_is_left_out() {
    let xml = configurations_listed_backwards("", "", "");
    let xml = super::rocket::tests::uuids(&xml);
    let original = design(&read(xml.as_bytes()).expect("readable").value).value;
    let plain = document(&original).value.to_xml().len();
    let tube = "openrocket/rocket/stage[0]/bodytube[1]";
    for index in [2_000_000, usize::MAX] {
        // A stage flag's number, and a second copy of the tube's length.
        let flag = format!("openrocket/rocket/@motorconfiguration(a)[0]/@stage[{index}]");
        let copy = format!("{tube}/@length[{index}]");
        for (at, attribute) in [(flag, true), (copy, false)] {
            let mut edited = original.clone();
            let extension = &mut edited.extensions.x_openrocket;
            if attribute {
                extension.attributes.push(KeptAttribute {
                    at: at.clone(),
                    name: "number".to_owned(),
                    value: "1".to_owned(),
                });
            } else {
                extension.tags.push(Kept {
                    at: at.clone(),
                    element: xml::tag("length", "0.8"),
                });
            }
            let written = document(&edited);
            let size = written.value.to_xml().len();
            assert!(size < plain + 200, "{at}: {size} bytes against {plain}");
            assert!(
                written
                    .warnings
                    .iter()
                    .any(|w| w.at == at && w.message.contains("has no place")),
                "{at}: {:?}",
                written.warnings
            );
        }
    }
}

/// OpenRocket applies a part's catalog preset where it reads the `<preset>` tag, over the sizes
/// and material read before it. hpr keeps the tag unread, and written after the part's own sizes it
/// had OpenRocket fly the catalog's part instead: a design flew 11% low. So a kept preset is
/// written first, after the part's name and id, where OpenRocket writes it.
#[test]
fn a_preset_is_written_before_the_parts_own_sizes() {
    let xml = br#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Probe</name><referencetype>maximum</referencetype>
    <subcomponents><stage><name>Sustainer</name><subcomponents>
      <bodytube><name>Tube</name><id>0f0e0d0c-0b0a-4900-8800-070605040302</id>
        <preset type="BODY_TUBE" manufacturer="Invented" partno="IT-1" digest="0123abcd"/>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.5</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#;
    let original = design_of(xml);
    let text = document(&original).value.to_xml();
    let at = |tag: &str| text.find(tag).unwrap_or_else(|| panic!("{tag} in {text}"));
    assert!(at("<id>") < at("<preset "), "{text}");
    for own in ["<length>", "<thickness>", "<radius>", "<material "] {
        assert!(at("<preset ") < at(own), "{own} in {text}");
    }
    assert_eq!(design_of(text.as_bytes()), original);
}

/// Two parts that share an id that is not a UUID: the second reads under a new one, and the file's
/// own is kept. OpenRocket 24.12 refuses a whole file over such an id, so neither is written, and
/// each is warned of.
#[test]
fn a_repeated_id_that_is_not_a_uuid_is_not_written() {
    let tube = r#"<bodytube><name>Tube</name><id>tube</id>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.3</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>"#;
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Probe</name><referencetype>maximum</referencetype>
    <subcomponents><stage><name>Sustainer</name><subcomponents>{tube}{tube}
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#
    );
    let file = read(xml.as_bytes()).expect("readable").value;
    let original = design(&file).value;
    let written = document(&original);
    let text = written.value.to_xml();
    assert!(!text.contains("<id>tube"), "{text}");
    let about_ids = written
        .warnings
        .iter()
        .filter(|w| w.message.contains("is not a UUID"))
        .count();
    assert_eq!(about_ids, 2, "{:?}", written.warnings);
}

/// Two kept presets go back in the file's order, both before the part's own sizes: OpenRocket
/// applies each where it reads it.
#[test]
fn two_presets_go_back_in_order() {
    let xml = br#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Probe</name><referencetype>maximum</referencetype>
    <subcomponents><stage><name>Sustainer</name><subcomponents>
      <bodytube><name>Tube</name><id>0f0e0d0c-0b0a-4900-8800-070605040302</id>
        <preset type="BODY_TUBE" manufacturer="Invented" partno="IT-1" digest="01"/>
        <preset type="BODY_TUBE" manufacturer="Invented" partno="IT-2" digest="02"/>
        <length>0.5</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#;
    let original = design_of(xml);
    let text = document(&original).value.to_xml();
    let at = |tag: &str| text.find(tag).unwrap_or_else(|| panic!("{tag} in {text}"));
    assert!(
        at("IT-1") < at("IT-2") && at("IT-2") < at("<length>"),
        "{text}"
    );
    assert_eq!(design_of(text.as_bytes()), original);
}

/// M4.5g4 (ADR-166): a freeform fin on a nose cone is written as its outline alone, as OpenRocket
/// writes it, since OpenRocket draws the root from the body; read back, its root follows the
/// surface again, point for point.
#[test]
fn a_fin_on_a_nose_cone_round_trips_as_its_outline() {
    // A conical nose 0.3 m long of base radius 0.04 m: over its last 0.05 m the surface rises
    // 0.04 × 0.05 / 0.3 m.
    let rise = 0.04 * 0.05 / 0.3;
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Invented cockpit</name><referencetype>maximum</referencetype>
    <subcomponents><stage><name>Sustainer</name><id>stage</id><subcomponents>
      <nosecone><name>Nose</name><id>nose</id>
        <material type="bulk" density="1050.0">Invented plastic</material>
        <length>0.3</length><thickness>0.002</thickness><shape>conical</shape>
        <aftradius>0.04</aftradius>
        <subcomponents>
          <freeformfinset><name>Cockpit</name><id>cockpit</id>
            <instancecount>1</instancecount><axialoffset method="bottom">0.0</axialoffset>
            <material type="bulk" density="170.0">Invented balsa</material>
            <thickness>0.005</thickness><crosssection>square</crosssection>
            <finpoints><point x="0.0" y="0.0"/><point x="0.01" y="0.012"/>
              <point x="0.05" y="{rise:?}"/></finpoints></freeformfinset>
        </subcomponents></nosecone>
      <bodytube><name>Body</name><id>body</id>
        <material type="bulk" density="680.0">Invented card</material>
        <length>0.5</length><thickness>0.0015</thickness><radius>0.04</radius></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#
    );
    let original = design_of(xml.as_bytes());
    let root_of_fin = |design: &Design| match &part(design, "cockpit").part {
        Part::FinSet(fins) => match &fins.planform {
            FinPlanform::Freeform { points_m, root_m } => (points_m.len(), root_m.clone()),
            other => panic!("a freeform fin, not {other:?}"),
        },
        other => panic!("a fin set, not {other:?}"),
    };
    let (outline, root) = root_of_fin(&original);
    assert_eq!((outline, root.len()), (3, 63));
    original.rocket.layout().expect("a design that lays out");

    let (back, text, warnings) = written_and_read(&original);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(back, original);
    let root = root_of(&text);
    let written = by_id(&root, "cockpit")
        .child("finpoints")
        .expect("the outline")
        .children_named("point")
        .count();
    assert_eq!(written, 3, "the outline alone");
}

/// A stage whose `<overridecg>` covers none of its parts, with no mass override, as OpenRocket
/// 24.12 can save one: the design holds no center for it and keeps the tag as written.
fn a_stage_with_a_center_of_its_own() -> Design {
    a_stage_overridden(
        "<overridecg>0.45</overridecg><overridesubcomponentscg>false</overridesubcomponentscg>",
    )
}

/// A one-stage design, a nose and a tube, whose stage carries `overrides` as written.
fn a_stage_overridden(overrides: &str) -> Design {
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Invented centered stage</name><referencetype>maximum</referencetype>
    <subcomponents><stage><name>Sustainer</name><id>stage</id>
      {overrides}
      <subcomponents>
      <nosecone><name>Nose</name><id>nose</id>
        <material type="bulk" density="1050.0">Invented plastic</material>
        <length>0.2</length><thickness>0.002</thickness><shape>conical</shape>
        <aftradius>0.04</aftradius></nosecone>
      <bodytube><name>Body</name><id>body</id>
        <material type="bulk" density="680.0">Invented card</material>
        <length>0.6</length><thickness>0.0015</thickness><radius>0.04</radius></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#
    );
    design_of(xml.as_bytes())
}

/// Issue #1479: a stage's `<overridecg>` the design keeps as written gives way to a center or an
/// added mass the design is edited to state. Left in, it went back over the written one, and the
/// stage read back with the file's old center, or its added mass at the old station.
#[test]
fn a_kept_stage_center_gives_way_to_an_edited_center_or_added_mass() {
    let original = a_stage_with_a_center_of_its_own();
    let stage = &original.rocket.stages[0];
    assert!(stage.overrides.is_empty(), "{:?}", stage.overrides);
    assert_eq!(stage.added_mass, None);
    let kept_center = |design: &Design| {
        design
            .extensions
            .x_openrocket
            .tags
            .iter()
            .filter(|kept| kept.at.ends_with("stage[0]/@overridecg[0]"))
            .count()
    };
    assert_eq!(kept_center(&original), 1, "the tag is kept as written");
    // Unedited, the kept center goes back as it was.
    let (back, text, warnings) = written_and_read(&original);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(back, original);
    assert_eq!(
        text.matches("<overridecg>0.45</overridecg>").count(),
        1,
        "{text}"
    );

    // Edited to a center that covers the parts: it reads back as edited, and once.
    let mut centered = original.clone();
    centered.rocket.stages[0].overrides.cg_aft_m = Some(0.3);
    centered.rocket.stages[0].override_rule = hpr_design::StageOverrideRule::PartsInPlace;
    let (back, text, warnings) = written_and_read(&centered);
    assert!(warnings.is_empty(), "{warnings:?}");
    let stage = &back.rocket.stages[0];
    assert_eq!(stage.overrides.cg_aft_m, Some(0.3), "{text}");
    assert_eq!(stage.added_mass, None);
    assert_eq!(text.matches("<overridecg>").count(), 1, "{text}");
    assert!(!text.contains("0.45"), "the kept center is dropped: {text}");
    assert_eq!(kept_center(&back), 0);

    // Edited to an added mass at a station: it reads back at that station.
    let mut added = original.clone();
    added.rocket.stages[0].added_mass = Some(hpr_design::AddedMass {
        mass_kg: 0.25,
        cg_aft_m: Some(0.1),
    });
    let (back, text, warnings) = written_and_read(&added);
    assert!(warnings.is_empty(), "{warnings:?}");
    let stage = &back.rocket.stages[0];
    assert_eq!(
        stage.added_mass,
        Some(hpr_design::AddedMass {
            mass_kg: 0.25,
            cg_aft_m: Some(0.1),
        }),
        "{text}"
    );
    assert!(stage.overrides.is_empty(), "{:?}", stage.overrides);
    assert!(!text.contains("0.45"), "the kept center is dropped: {text}");

    // And to an added mass with no station: it reads back with none, not at the old one.
    let mut unplaced = original.clone();
    unplaced.rocket.stages[0].added_mass = Some(hpr_design::AddedMass {
        mass_kg: 0.25,
        cg_aft_m: None,
    });
    let (back, text, warnings) = written_and_read(&unplaced);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(
        back.rocket.stages[0].added_mass, unplaced.rocket.stages[0].added_mass,
        "{text}"
    );
    assert!(!text.contains("<overridecg>"), "{text}");

    // And to a stage mass alone: the kept center and its flag don't put the mass at 0.45 m.
    let mut weighed = original.clone();
    weighed.rocket.stages[0].overrides.mass_kg = Some(1.0);
    weighed.rocket.stages[0].override_rule = hpr_design::StageOverrideRule::PartsInPlace;
    let (back, text, warnings) = written_and_read(&weighed);
    assert!(warnings.is_empty(), "{warnings:?}");
    let stage = &back.rocket.stages[0];
    assert_eq!(
        stage.overrides,
        hpr_design::Overrides {
            mass_kg: Some(1.0),
            ..hpr_design::Overrides::default()
        },
        "{text}"
    );
    assert_eq!(stage.added_mass, None, "{text}");
    assert!(!text.contains("0.45"), "the kept center is dropped: {text}");

    // A center and its flag kept twice give way once each: no copy of the written ones.
    let mut twice = a_stage_overridden(
        "<overridecg>0.45</overridecg><overridecg>0.45</overridecg>\
         <overridesubcomponentscg>false</overridesubcomponentscg>\
         <overridesubcomponentscg>false</overridesubcomponentscg>",
    );
    twice.rocket.stages[0].overrides.cg_aft_m = Some(0.3);
    twice.rocket.stages[0].override_rule = hpr_design::StageOverrideRule::PartsInPlace;
    let (back, text, warnings) = written_and_read(&twice);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(
        back.rocket.stages[0].overrides.cg_aft_m,
        Some(0.3),
        "{text}"
    );
    assert_eq!(text.matches("<overridecg>").count(), 1, "{text}");
    assert_eq!(
        text.matches("<overridesubcomponentscg>").count(),
        1,
        "{text}"
    );
}

/// A stage center kept because it isn't a number, beside a mass override that covers the parts,
/// goes back unedited; a center the design is edited to state replaces it (#1479).
#[test]
fn a_kept_stage_center_that_is_no_number_goes_back_beside_a_mass() {
    let original = a_stage_overridden(
        "<overridemass>2</overridemass>\
         <overridesubcomponentsmass>true</overridesubcomponentsmass>\
         <overridecg>abc</overridecg>",
    );
    let stage = &original.rocket.stages[0];
    assert_eq!(stage.overrides.mass_kg, Some(2.0));
    assert_eq!(stage.overrides.cg_aft_m, None);
    let (back, text, _) = written_and_read(&original);
    assert_eq!(back, original, "{text}");
    assert_eq!(
        text.matches("<overridecg>abc</overridecg>").count(),
        1,
        "{text}"
    );

    let mut centered = original.clone();
    centered.rocket.stages[0].overrides.cg_aft_m = Some(0.3);
    let (back, text, _) = written_and_read(&centered);
    assert_eq!(
        back.rocket.stages[0].overrides.cg_aft_m,
        Some(0.3),
        "{text}"
    );
    assert!(!text.contains("abc"), "{text}");
    assert_eq!(text.matches("<overridecg>").count(), 1, "{text}");
}

/// A nose cone and a tube holding two rings and a motor mount, the nose cone and each ring with
/// something the reader keeps unread: an invented tag, a row of three (`<instancecount>`) and
/// another invented tag.
const RINGS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Probe</name><referencetype>maximum</referencetype>
    <subcomponents><stage><name>Sustainer</name><id>sustainer</id><subcomponents>
      <nosecone><name>Nose</name><id>nose</id>
        <material type="bulk" density="1000.0">Invented plastic</material>
        <length>0.25</length><thickness>0.002</thickness><shape>conical</shape>
        <aftradius>auto</aftradius><mystery>nose</mystery></nosecone>
      <bodytube><name>Tube</name><id>tube</id>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.8</length><thickness>0.0015</thickness><radius>0.05</radius>
        <subcomponents>
          <centeringring><name>Row</name><id>row</id>
            <axialoffset method="bottom">-0.05</axialoffset>
            <material type="bulk" density="600.0">Invented plywood</material>
            <length>0.005</length><outerradius>0.0485</outerradius><innerradius>0.0127</innerradius>
            <instancecount>3</instancecount></centeringring>
          <centeringring><name>Last</name><id>last</id>
            <axialoffset method="bottom">-0.15</axialoffset>
            <material type="bulk" density="600.0">Invented plywood</material>
            <length>0.005</length><outerradius>0.0485</outerradius><innerradius>0.0127</innerradius>
            <mystery>last</mystery></centeringring>
          <innertube><name>Mount</name><id>mount</id>
            <axialoffset method="bottom">0.0</axialoffset>
            <material type="bulk" density="700.0">Invented paper</material>
            <length>0.2</length><outerradius>0.0127</outerradius><thickness>0.0005</thickness>
            </innertube>
        </subcomponents></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#;

/// The parts inside the tube of [`RINGS`], to edit.
fn children(design: &mut Design) -> &mut Vec<hpr_design::tree::Component> {
    &mut design.rocket.stages[0].components[1].children
}

/// The text of the written element of the part named `name`: from its tag to the next part's.
fn written_part<'a>(text: &'a str, name: &str) -> &'a str {
    let at = text
        .find(&format!("<name>{name}</name>"))
        .unwrap_or_else(|| panic!("{name} is written: {text}"));
    let end = text[at + 1..]
        .find("<name>")
        .map_or(text.len(), |next| at + 1 + next);
    &text[at..end]
}

/// Issue #1240: what the design keeps of a part follows the part by its id. A part inserted,
/// taken out, swapped or turned into another kind no longer carries another part's tags onto the
/// one now in its place: what was kept on a part the design no longer has, or one of another
/// kind now, is left out with a warning.
#[test]
fn a_kept_tag_follows_its_part_by_id_or_is_left_out_with_a_warning() {
    let original = design_of(RINGS.as_bytes());
    let row = uuid_of("row");
    let tube = "openrocket/rocket/stage[0]/bodytube[1]";
    // The extension names each part something kept lies on or in, by its id.
    let owners = &original.extensions.x_openrocket.owners;
    let row_at = format!("{tube}/centeringring[0]");
    // In file order: the nose cone before the tube, though `bodytube` sorts first by name.
    let listed: Vec<(String, String)> = owners
        .iter()
        .map(|owner| (owner.id.clone(), owner.at.clone()))
        .collect();
    let stage = "openrocket/rocket/stage[0]";
    let wanted = [
        (uuid_of("sustainer"), stage.to_owned()),
        (uuid_of("nose"), format!("{stage}/nosecone[0]")),
        (uuid_of("tube"), tube.to_owned()),
        (row.clone(), row_at.clone()),
        (uuid_of("last"), format!("{tube}/centeringring[1]")),
    ];
    assert_eq!(listed, wanted);
    let count = "<instancecount>3</instancecount>";
    let mystery = "<mystery>last</mystery>";

    // Unedited, it reads back the same, with no warning.
    let (back, text, warnings) = written_and_read(&original);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(back, original, "{text}");

    // A ring inserted before the row: the row keeps its count, and the new ring gets none.
    let mut inserted = original.clone();
    let mut ring = part(&original, "last").clone();
    ring.id = "00000000-0000-4000-8000-0000000000aa".to_owned();
    ring.name = "Inserted".to_owned();
    children(&mut inserted).insert(0, ring);
    let (back, text, warnings) = written_and_read(&inserted);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(written_part(&text, "Row").contains(count), "{text}");
    assert!(written_part(&text, "Last").contains(mystery), "{text}");
    let new = written_part(&text, "Inserted");
    assert!(!new.contains(count) && !new.contains(mystery), "{text}");
    assert_eq!(back.rocket, inserted.rocket, "{text}");

    // The two rings swapped: each takes its own back.
    let mut swapped = original.clone();
    children(&mut swapped).swap(0, 1);
    let (back, text, warnings) = written_and_read(&swapped);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(written_part(&text, "Row").contains(count), "{text}");
    assert!(written_part(&text, "Last").contains(mystery), "{text}");
    assert!(!written_part(&text, "Last").contains(count), "{text}");
    assert_eq!(back.rocket, swapped.rocket, "{text}");

    // The row taken out: its count isn't put on the ring now in its place, and that is said.
    let mut removed = original.clone();
    children(&mut removed).remove(0);
    let (_, text, warnings) = written_and_read(&removed);
    assert!(!text.contains("<instancecount>"), "{text}");
    assert!(written_part(&text, "Last").contains(mystery), "{text}");
    let gone = |warnings: &[Warning], id: &str, what: &str| {
        assert!(
            warnings.iter().any(|w| w.kind == WarningKind::Dropped
                && w.at == row_at
                && w.message
                    .contains(&format!("no part of the design has the id `{id}`"))
                && w.message.contains(what)
                && w.message
                    .contains("left out rather than put on the part now in its place")),
            "{warnings:?}"
        );
    };
    gone(&warnings, &row, "(`<instancecount>`)");
    assert_eq!(warnings.len(), 1, "{warnings:?}");

    // The row's id changed: it is another part now, so the same.
    let mut renamed = original.clone();
    children(&mut renamed)[0].id = "00000000-0000-4000-8000-0000000000bb".to_owned();
    let (_, text, warnings) = written_and_read(&renamed);
    assert!(!text.contains("<instancecount>"), "{text}");
    gone(&warnings, &row, "(`<instancecount>`)");

    // The row turned into a tube inside the tube, under its id: its count isn't written on a
    // part of another kind.
    let mut turned = original.clone();
    let mount = part(&original, "mount").part.clone();
    children(&mut turned)[0].part = mount;
    let (_, text, warnings) = written_and_read(&turned);
    assert!(!written_part(&text, "Row").contains(count), "{text}");
    assert!(
        warnings.iter().any(|w| w.kind == WarningKind::Dropped
            && w.at == format!("{tube}/innertube[0]")
            && w.message.contains(&format!(
                "the part `{row}` is written as a `<innertube>` now, not the `<centeringring>` \
                 it was read from"
            ))
            && w.message
                .contains("left out rather than put on another kind of part")),
        "{warnings:?}"
    );

    // A document written before the parts were named puts what is kept back by its path, as
    // every document did before: the count lands on the ring now in the row's place, the one
    // inserted before it, or the next ring once the row is taken out.
    for (edited, onto) in [(&inserted, "Inserted"), (&removed, "Last")] {
        let mut older = edited.clone();
        older.extensions.x_openrocket.owners.clear();
        let text = document(&older).value.to_xml();
        assert!(written_part(&text, onto).contains(count), "{text}");
        if onto == "Inserted" {
            assert!(!written_part(&text, "Row").contains(count), "{text}");
        }
    }
}

/// A design whose tube lists its parts in two `<subcomponents>` is written with one, each part and
/// each tag kept on it there once, as the same design in one list is.
#[test]
fn parts_read_from_two_lists_are_written_in_one() {
    let last = "<centeringring><name>Last</name>";
    assert_eq!(RINGS.matches(last).count(), 1);
    let two = RINGS.replace(last, &format!("</subcomponents><subcomponents>{last}"));
    let original = design_of(two.as_bytes());
    assert_eq!(original.extensions, design_of(RINGS.as_bytes()).extensions);
    let (back, text, warnings) = written_and_read(&original);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(back, original, "{text}");
    assert_eq!(text, document(&design_of(RINGS.as_bytes())).value.to_xml());
    // The rocket's, the stage's and the tube's.
    assert_eq!(text.matches("<subcomponents>").count(), 3, "{text}");
    for once in ["Row", "Last", "Mount"] {
        assert_eq!(text.matches(&format!("<name>{once}</name>")).count(), 1);
    }
    assert_eq!(text.matches("<mystery>last</mystery>").count(), 1);
}

/// What is kept goes back in one pass of the document: 40,000 kept tags, a file of 361 bytes
/// packed, took 20 s to write. Each goes back in its order, at its part, with its attributes.
#[test]
fn many_kept_tags_go_back_in_linear_time() {
    const TAGS: usize = 20_000;
    let original = holding_marks(TAGS);
    let kept = &original.extensions.x_openrocket;
    assert_eq!(
        kept.tags
            .iter()
            .filter(|kept| kept.element.name == "mark")
            .count(),
        TAGS
    );
    let written = document(&original);
    assert!(
        written.warnings.is_empty(),
        "{:?}",
        written.warnings.first()
    );
    let text = written.value.to_xml();
    let numbers: Vec<usize> = text
        .split("<mark n=\"")
        .skip(1)
        .map(|rest| {
            rest[..rest.find('"').expect("its end")]
                .parse()
                .expect("a number")
        })
        .collect();
    assert!(numbers.into_iter().eq(0..TAGS), "in their order");
    assert!(
        text.find("<mark ") < text.find("<bodytube>"),
        "in the nose cone"
    );
    assert_eq!(design_of(text.as_bytes()), original);
    let quarter = holding_marks(TAGS / 4);
    super::super::tests::assert_grows_with_its_size("kept tags", TAGS, 5.0, |n| {
        document(if n == TAGS { &original } else { &quarter });
    });
}

/// Each part's kept override flags are looked up at the part, not among every part's: a design of
/// many parts, each with ten flags beside a drag override, is written in time that grows with them.
#[test]
fn many_kept_override_flags_go_back_in_linear_time() {
    const EACH: usize = 10;
    const FLAGS: usize = 40_000;
    let flags = "<overridesubcomponents>false</overridesubcomponents>".repeat(EACH);
    let flagged = |n: usize| {
        let rings: String = (0..n / EACH)
            .map(|i| {
                format!(
                    "<centeringring><name>Ring {i}</name><id>ring{i}</id>\
                     {flags}<overridecd>0.4</overridecd>\
                     <axialoffset method=\"top\">0.1</axialoffset>\
                     <material type=\"bulk\" density=\"600.0\">Invented plywood</material>\
                     <length>0.005</length><outerradius>0.0485</outerradius>\
                     <innerradius>0.0127</innerradius></centeringring>"
                )
            })
            .collect();
        let list = "<subcomponents>\n          <centeringring>";
        assert_eq!(RINGS.matches(list).count(), 1);
        let xml = RINGS.replace(list, &format!("<subcomponents>{rings}<centeringring>"));
        design_of(xml.as_bytes())
    };
    let (whole, quarter) = (flagged(FLAGS), flagged(FLAGS / 4));
    let text = document(&whole).value.to_xml();
    assert_eq!(
        text.matches("<overridesubcomponents>false<").count(),
        FLAGS,
        "each goes back"
    );
    super::super::tests::assert_grows_with_its_size("kept flags", FLAGS, 1.0, |n| {
        document(if n == FLAGS { &whole } else { &quarter });
    });
}

/// A design of `n` configurations, each with a motor of its own that flies, and a main parachute
/// set for each of them and for two the rocket has no configuration of, listed last to first.
fn flying_configurations(n: usize) -> Design {
    let each = |tag: fn(usize) -> String| (0..n).map(tag).collect::<String>();
    let configurations = each(|i| format!("<motorconfiguration configid='c{i:06}'/>"));
    let motors = each(|i| {
        format!(
            "<motor configid='c{i:06}'><type>single</type><manufacturer>Nobody</manufacturer>\
             <digest>d1935f00</digest><designation>G100T</designation>\
             <diameter>0.029</diameter><length>0.124</length><delay>6.0</delay></motor>"
        )
    });
    let settings: String = (0..n + 2)
        .rev()
        .map(|i| {
            format!(
                "<deploymentconfiguration configid='c{i:06}'><deployevent>ejection</deployevent>\
                 </deploymentconfiguration>"
            )
        })
        .collect();
    let xml = super::super::tests::motor_design(
        &configurations,
        &motors,
        &format!(
            "<parachute><name>Main</name><id>main</id>\
             <axialoffset method='top'>0.1</axialoffset><cd>0.8</cd>\
             <packedlength>0.05</packedlength><packedradius>0.012</packedradius>\
             <material type='surface' density='0.067'>Nylon</material>\
             <deployevent>apogee</deployevent>{settings}<diameter>0.5</diameter>\
             <linecount>6</linecount></parachute>"
        ),
    );
    let xml = super::rocket::tests::uuids(&xml);
    let archive = super::super::tests::zip_of(&[
        ("rocket.ork", xml.as_bytes()),
        (
            "thrustcurves/d1935f00.rse",
            super::super::tests::SYNTHETIC_RSE.as_bytes(),
        ),
    ]);
    design(&read(&archive).expect("a readable archive").value).value
}

/// Each configuration is looked up by its id when a `.ork` is written, in the design's flown list,
/// among a mount's motors and in the order a parachute's settings go back in: a file of 636 kB with
/// 83,000 that fly took 130 s to write again. The settings go back in the configurations' order,
/// then those of no configuration, by id.
#[test]
fn many_configurations_that_fly_are_written_in_linear_time() {
    const FLYING: usize = 60_000;
    let original = flying_configurations(FLYING);
    assert_eq!(
        original.rocket.configurations.len(),
        FLYING,
        "each flies: {:?}",
        original.motors.configurations[0].left_out
    );
    let written = document(&original);
    assert!(
        written.warnings.is_empty(),
        "{:?}",
        written.warnings.first()
    );
    let text = written.value.to_xml();
    for tag in ["motorconfiguration", "motor", "deploymentconfiguration"] {
        let ids: Vec<&str> = text
            .split(&format!("<{tag} configid=\"c"))
            .skip(1)
            .map(|rest| &rest[..6])
            .collect();
        let more = if tag == "deploymentconfiguration" {
            2
        } else {
            0
        };
        let wanted: Vec<String> = (0..FLYING + more).map(|i| format!("{i:06}")).collect();
        assert_eq!(ids, wanted, "{tag}");
    }
    let quarter = flying_configurations(FLYING / 4);
    super::super::tests::assert_grows_with_its_size("configurations that fly", FLYING, 1.0, |n| {
        document(if n == FLYING { &original } else { &quarter });
    });
}

/// A warning's place holds a long configuration's id only in part, since each motor past the first
/// in a mount has a warning of its own.
#[test]
fn a_long_configuration_id_is_cut_in_each_warnings_place() {
    let mut design = flying_configurations(1);
    let id = "c".repeat(400_000);
    design.rocket.configurations[0].id.clone_from(&id);
    let listed = &mut design.motors.configurations[0];
    listed.id = id;
    listed.motors = vec![listed.motors[0].clone(); 20];
    let warnings = super::motors::warnings(&design);
    let seconds = warnings
        .iter()
        .filter(|warning| warning.message.contains("a second motor"))
        .count();
    assert_eq!(seconds, 19);
    for warning in &warnings {
        assert!(warning.at.starts_with("configuration `ccc"));
        assert_eq!(
            warning.at.chars().count(),
            super::super::MAX_MESSAGE_CHARS + 1
        );
    }
}

/// The fixture with `tags` numbered tags no reader knows in its nose cone, and a tenth as many
/// centering rings in its tube, each with an unread attribute on a tag that is read.
fn holding_marks(tags: usize) -> Design {
    let marks: String = (0..tags).map(|i| format!("<mark n=\"{i}\"/>")).collect();
    let rings: String = (0..tags / 10)
        .map(|i| {
            format!(
                "<centeringring><name>Ring {i}</name><id>ring{i}</id>\
                 <axialoffset method=\"top\">0.1</axialoffset>\
                 <material type=\"bulk\" density=\"600.0\" group=\"g{i}\">Invented plywood</material>\
                 <length>0.005</length><outerradius>0.0485</outerradius>\
                 <innerradius>0.0127</innerradius><mystery>{i}</mystery></centeringring>"
            )
        })
        .collect();
    let xml = RINGS
        .replacen("<mystery>nose</mystery>", &marks, 1)
        .replacen(
            "<subcomponents>\n          <centeringring>",
            &format!("<subcomponents>{rings}<centeringring>"),
            1,
        );
    design_of(xml.as_bytes())
}

/// A `.ork` is written with at most the 50,000 things of its source a `.hpr` keeps, refused before any
/// is put back: a file of 4,081 bytes holding a million `<a/>` took 620 MB to write again.
#[test]
fn a_design_that_keeps_too_much_is_not_written() {
    let keeping = |n: usize| {
        let mut built = design_of(RINGS.as_bytes());
        let others = built.extensions.x_openrocket.count();
        built
            .extensions
            .x_openrocket
            .sections
            .extend((0..n - others).map(|index| Kept {
                at: format!("openrocket/a[{index}]"),
                element: xml::element("a"),
            }));
        write(&built, &[])
    };
    let written = keeping(50_000).expect("written").value;
    let back = read(&written).expect("readable").value;
    assert_eq!(
        back.document
            .root
            .children_named("a")
            .nth(49_000)
            .map(|a| &*a.name),
        Some("a")
    );
    assert_eq!(
        keeping(50_001),
        Err(OrkError::TooManyKept {
            limit: 50_000,
            count: 50_001
        })
    );
}

/// A `.ork` is never written with an id or an event word its reader refuses: past 256 bytes, each is
/// refused by the reader's own rule, wherever it stands. A document can hold a longer one, and
/// `hpr convert` used to say it had written the file.
#[test]
fn a_word_the_reader_refuses_is_not_written() {
    let word = |n: usize| "w".repeat(n);
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Sounder</name>
    <motorconfiguration configid="c1"><name>F15</name></motorconfiguration>
    <subcomponents><stage><name>Sustainer</name><id>sustainer</id><subcomponents>
      <bodytube><name>Body</name><id>body</id>
        <material type="bulk" density="680.0">Invented paper</material>
        <length>0.6</length><thickness>0.001</thickness><radius>0.0165</radius>
        <motormount><ignitionevent>automatic</ignitionevent>{}</motormount>
        <subcomponents><parachute><name>Main</name><id>main</id>
          <packedlength>0.05</packedlength><packedradius>0.01</packedradius>
          <diameter>0.3</diameter><deployevent>apogee</deployevent></parachute></subcomponents>
      </bodytube></subcomponents></stage>
      <stage><name>Booster</name><id>booster</id><separationevent>burnout</separationevent>
        <subcomponents><bodytube><name>Lower</name><id>lower</id>
          <material type="bulk" density="680.0">Invented paper</material>
          <length>0.3</length><thickness>0.001</thickness><radius>0.0165</radius></bodytube>
        </subcomponents></stage></subcomponents></rocket>
</openrocket>"#,
        f15("c1", "4.0")
    );
    let original = design_of(xml.as_bytes());
    assert_eq!(original.recovery.devices.len(), 1);
    assert_eq!(original.recovery.separations.len(), 1);
    type Put = fn(&mut Design, String);
    let words: [(&str, Put); 5] = [
        ("configid", |design, word| {
            design.motors.configurations[0].id = word;
        }),
        ("ignitionevent", |design, word| {
            design.motors.configurations[0].motors[0].ignition.event = IgnitionEvent::Other(word);
        }),
        ("deployevent", |design, word| {
            design.recovery.devices[0].deployment.event =
                Some(super::super::DeployEvent::Other(word));
        }),
        ("separationevent", |design, word| {
            design.recovery.separations[0].separation.event =
                Some(super::super::SeparationEvent::Other(word));
        }),
        // An id inside something kept of the source file.
        ("id", |design, word| {
            let mut element = xml::element("mystery");
            element.leaf("id", word);
            design.extensions.x_openrocket.sections.push(Kept {
                at: "openrocket/mystery[0]".to_owned(),
                element,
            });
        }),
    ];
    for (what, put) in words {
        let with = |n: usize| {
            let mut design = original.clone();
            put(&mut design, word(n));
            write(&design, &[])
        };
        let written = with(256).expect("written").value;
        let back = read(&written).expect(what).value;
        assert!(back.document.to_xml().contains(&word(256)), "{what}");
        assert_eq!(
            with(257),
            Err(OrkError::TooLong {
                what,
                limit: 256,
                bytes: 257
            })
        );
    }
}

/// The single older override flag, kept beside a drag override, gives way to an edited override it
/// contradicts, on a part and on a stage; unedited it goes back as written.
#[test]
fn an_edited_override_beside_the_single_older_flag_is_written() {
    let xml = RINGS.replace(
        "<radius>0.05</radius>",
        "<radius>0.05</radius><overridesubcomponents>false</overridesubcomponents>\
         <overridecd>0.4</overridecd>",
    );
    let original = design_of(xml.as_bytes());
    let (back, text, _) = written_and_read(&original);
    assert_eq!(back, original, "{text}");
    assert_eq!(
        text.matches("<overridesubcomponents>false<").count(),
        1,
        "{text}"
    );
    // Weighed with its parts in it.
    let mut weighed = original.clone();
    let tube = &mut weighed.rocket.stages[0].components[1];
    tube.overrides.mass_kg = Some(1.2);
    tube.overrides_include_children = true;
    let (back, text, _) = written_and_read(&weighed);
    assert_eq!(back.rocket, weighed.rocket, "{text}");
    // Its drag override alone edited to cover them (#2085).
    let mut covering = original.clone();
    let tube = &mut covering.rocket.stages[0].components[1];
    tube.drag_override.as_mut().unwrap().include_children = true;
    let (back, text, _) = written_and_read(&covering);
    assert_eq!(back.rocket, covering.rocket, "{text}");

    let original = a_stage_overridden(
        "<overridesubcomponents>true</overridesubcomponents><overridecd>0.4</overridecd>",
    );
    let (back, text, _) = written_and_read(&original);
    assert_eq!(back, original, "{text}");
    let mut added = original.clone();
    added.rocket.stages[0].added_mass = Some(hpr_design::AddedMass {
        mass_kg: 0.25,
        cg_aft_m: None,
    });
    let (back, text, _) = written_and_read(&added);
    assert_eq!(back.rocket, added.rocket, "{text}");
    // Its drag override alone edited, to leave the stage's parts their own.
    let mut alone = original.clone();
    let drag = alone.rocket.stages[0].drag_override.as_mut().unwrap();
    drag.include_children = !drag.include_children;
    let (back, text, _) = written_and_read(&alone);
    assert_eq!(back.rocket, alone.rocket, "{text}");
}
