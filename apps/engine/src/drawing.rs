//! A design as shapes to draw: the same few for the side view and the 3D view.
//!
//! Lengths are in meters. A station is measured aft from the nose tip along the rocket's axis. A
//! place across the axis is `[x, y]` in the design's body axes, and an angle turns from `x` toward
//! `y`, as `hpr-design` has them. The interface projects these and converts their units; it works
//! out no size of its own.

use hpr::hpr_design::{
    Assembly, Component, Density, FinPlanform, Part, PlacedComponent, PlacedMotor,
};
use schemars::JsonSchema;
use serde::Serialize;

use crate::{Design, Problem, printable};

/// How many points a curved outline is drawn with.
const CURVE_POINTS: u32 = 48;

/// The most places a drawing holds, over all its parts and their copies: many times any real
/// rocket's. A file can ask for millions in a few lines, and the window would hang on them.
const MAX_PLACES: usize = 20_000;

/// The most outline points a drawing holds, counting each fin and each copy: an outline of a few
/// kilobytes, in a few copies of copies, comes to millions.
const MAX_POINTS: usize = 100_000;

/// A design in one of its motor configurations, ready to draw.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Drawing {
    /// From the nose tip to the airframe's aft end, m.
    pub length_m: f64,
    /// The diameter its stability margins are counted in, m.
    pub reference_diameter_m: f64,
    /// The mass ready to fly, with its motors, kg. `None` where no motor is in it, so that a mass
    /// without them is never read as one with.
    pub liftoff_mass_kg: Option<f64>,
    /// Its parts in the tree's order, each followed by those on or in it.
    pub parts: Vec<DrawnPart>,
}

/// One part, or one motor in its mount.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct DrawnPart {
    /// Its id in the design. A motor's is its mount's with `/motor` after it.
    pub id: String,
    /// Its name, or what it is where it has none.
    pub name: String,
    /// What it is: `nose_cone`, `body_tube`, `fin_set`, `motor` and the rest, or `stage`.
    pub kind: String,
    /// How deep it sits in the tree: 0 for a stage.
    pub depth: usize,
    /// Its forward end's station, m.
    pub fore_station_m: f64,
    /// Its length along the axis, m.
    pub length_m: f64,
    /// Whether it is inside the airframe, where a drawing shows it dashed.
    pub inside: bool,
    /// What to draw, once at each of `places`.
    pub shape: Shape,
    /// Where its copies sit.
    pub places: Vec<Place>,
    /// Its numbers, at most eight, the ones a flyer looks for first.
    pub facts: Vec<Fact>,
}

/// Where one copy of a part sits.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct Place {
    /// How far its axis is from the rocket's, `[x, y]`, m.
    pub offset_m: [f64; 2],
    /// How far aft of the first of a row it sits, m: 0 for anything but a row of lugs or buttons.
    pub aft_m: f64,
    /// How far it is turned, rad.
    pub roll_rad: f64,
}

/// What to draw for a part.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Shape {
    /// Nothing of its own: a stage or a pod set, whose parts are drawn.
    Nothing,
    /// A body turned about its own axis.
    Turned(Turned),
    /// Flat fins around a body.
    Fins(FinDrawing),
    /// A round post standing out from a body: a rail button.
    Post(Post),
}

/// A round post standing straight out from a body.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Post {
    /// Its middle's station, m.
    pub station_m: f64,
    /// Its diameter, m.
    pub diameter_m: f64,
    /// From the body's axis to its foot, m.
    pub foot_m: f64,
    /// From its foot to its top, m.
    pub height_m: f64,
    /// Its angle around the body, rad.
    pub angle_rad: f64,
}

/// A body turned about its own axis: a nose cone, a tube, a ring, a packed parachute, a motor.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Turned {
    /// Its outline as `[station, radius]`, fore to aft, m.
    pub profile_m: Vec<[f64; 2]>,
}

/// A set of flat fins, spaced evenly around a body.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct FinDrawing {
    /// Each fin's angle around the body, rad.
    pub angles_rad: Vec<f64>,
    /// Their thickness, m.
    pub thickness_m: f64,
    /// Their turn about the span, rad: positive cant.
    pub cant_rad: f64,
    /// Where that turn's axis stands, the middle of the root chord, as a station, m.
    pub root_middle_m: f64,
    /// One fin's outline as `[station, distance from the body's axis]`, from the root's leading
    /// edge around to its trailing edge, m. It closes along the root.
    pub outline_m: Vec<[f64; 2]>,
}

/// One number or word about a part, in SI units, for the interface to convert and round.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Fact {
    /// What it is, as a flyer says it: `Length`, `Outside diameter`.
    pub label: String,
    /// Its value.
    pub value: Quantity,
}

/// A fact's value and what it measures.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "is", content = "value", rename_all = "snake_case")]
pub enum Quantity {
    /// A length, m.
    Length(f64),
    /// A mass, kg.
    Mass(f64),
    /// An angle, rad.
    Angle(f64),
    /// A material's density, kg/m³.
    Density(f64),
    /// A sheet's mass over its area, kg/m².
    ArealDensity(f64),
    /// A cord's mass over its length, kg/m.
    LineDensity(f64),
    /// How many.
    Count(u32),
    /// A word, such as a material's name.
    Text(String),
}

impl Design {
    /// The design as it stands on the rail in the configuration with the id `configuration`.
    ///
    /// # Errors
    ///
    /// A [`Problem`] for a design whose parts don't fit together, with the part that doesn't.
    pub fn drawing(&self, configuration: Option<&str>) -> Result<Drawing, Problem> {
        let rocket = &self.file().rocket;
        let cant = |why: String| {
            Problem::new(
                format!("Can’t draw {}", self.opened().name),
                printable(&why),
                "Open the file in the program that made it, and check the part the reason names.",
            )
        };
        // A configuration the reader left out has no motors to place: its airframe is still drawn.
        let assembly = match configuration.filter(|id| rocket.configuration(id).is_some()) {
            Some(id) => rocket
                .assemble(id)
                .map_err(|error| cant(error.to_string()))?,
            None => Assembly {
                configuration: String::new(),
                layout: rocket.layout().map_err(|error| cant(error.to_string()))?,
                motors: Vec::new(),
            },
        };
        let mut parts = Vec::new();
        for (index, stage) in rocket.stages.iter().enumerate() {
            let placed = assembly.layout.stages.get(index);
            parts.push(DrawnPart {
                id: stage.id.clone(),
                name: match printable(&stage.name) {
                    name if name.is_empty() => format!("Stage {}", index + 1),
                    name => name,
                },
                kind: "stage".to_owned(),
                depth: 0,
                fore_station_m: placed.map_or(0.0, |stage| stage.fore_station_m),
                length_m: placed.map_or(0.0, |s| s.aft_station_m - s.fore_station_m),
                inside: false,
                shape: Shape::Nothing,
                places: Vec::new(),
                facts: placed
                    .map(|stage| {
                        vec![fact(
                            "Mass without motors",
                            Quantity::Mass(stage.mass.mass_kg),
                        )]
                    })
                    .unwrap_or_default(),
            });
            for component in &stage.components {
                add(component, 1, &assembly, &mut parts).map_err(&cant)?;
            }
        }
        Ok(Drawing {
            length_m: assembly.layout.length_m,
            reference_diameter_m: assembly.layout.reference_diameter_m,
            liftoff_mass_kg: (!assembly.motors.is_empty())
                .then(|| assembly.mass_properties(0.0).mass_kg),
            parts,
        })
    }
}

/// Adds `component`, the motors in it, and what is on or in it.
fn add(
    component: &Component,
    depth: usize,
    assembly: &Assembly,
    parts: &mut Vec<DrawnPart>,
) -> Result<(), String> {
    let (_, placed) = assembly
        .layout
        .find(&component.id)
        .ok_or_else(|| format!("the part `{}` has no place", component.id))?;
    let places = places(placed)?;
    let drawn: usize = parts.iter().map(|part| part.places.len()).sum();
    if drawn + places.len() > MAX_PLACES {
        return Err(format!(
            "it has more than {MAX_PLACES} parts and copies of them, more than the app draws"
        ));
    }
    // Counted before the outline is built, from the part alone.
    let before: usize = parts.iter().map(points).sum();
    let own = points_in(&component.part).saturating_mul(places.len());
    if before.saturating_add(own) > MAX_POINTS {
        return Err(format!(
            "its outlines come to more than {MAX_POINTS} points, more than the app draws"
        ));
    }
    parts.push(DrawnPart {
        id: component.id.clone(),
        name: match printable(&component.name) {
            name if name.is_empty() => kind_words(&component.part).to_owned(),
            name => name,
        },
        kind: component.part.kind_name().to_owned(),
        depth,
        fore_station_m: placed.fore_station_m,
        length_m: placed.length_m,
        inside: inside(&component.part),
        shape: shape(placed)?,
        places,
        facts: facts(placed),
    });
    let mut motors: Vec<&PlacedMotor> = Vec::new();
    for motor in assembly.motors.iter().filter(|m| m.mount == component.id) {
        motors.push(motor);
    }
    if let Some(first) = motors.first() {
        parts.push(motor(first, &motors, depth + 1));
    }
    for child in &component.children {
        add(child, depth + 1, assembly, parts)?;
    }
    Ok(())
}

/// How many outline points one copy of `part` is drawn with.
fn points_in(part: &Part) -> usize {
    match part {
        Part::NoseCone(_) | Part::Transition(_) => CURVE_POINTS as usize + 1,
        Part::FinSet(part) => {
            let outline = match &part.planform {
                FinPlanform::Freeform { points_m, root_m } => points_m.len() + root_m.len(),
                _ => CURVE_POINTS as usize + 1,
            };
            outline.saturating_mul(part.count as usize)
        }
        _ => 2,
    }
}

/// How many outline points `part` is drawn with, over its copies.
fn points(part: &DrawnPart) -> usize {
    let one = match &part.shape {
        Shape::Nothing => 0,
        Shape::Turned(turned) => turned.profile_m.len(),
        Shape::Fins(fins) => fins.outline_m.len() * fins.angles_rad.len(),
        Shape::Post(_) => 2,
    };
    one * part.places.len()
}

/// The motors of one mount: one drawing, in every tube.
fn motor(first: &PlacedMotor, all: &[&PlacedMotor], depth: usize) -> DrawnPart {
    let mounted = &first.mounted;
    let (fore, aft) = (first.fore_station_m(), first.nozzle_station_m());
    let radius_m = mounted.diameter_m / 2.0;
    let loaded_kg = mounted.motor.state(0.0).total.mass_kg;
    let mut facts = vec![
        fact("Diameter", Quantity::Length(mounted.diameter_m)),
        fact("Length", Quantity::Length(mounted.length_m)),
        fact("Loaded mass", Quantity::Mass(loaded_kg)),
    ];
    if all.len() > 1 {
        // A cast: a cluster holds at most a few hundred tubes.
        facts.push(fact("Motors", Quantity::Count(all.len() as u32)));
    }
    DrawnPart {
        id: format!("{}/motor", first.mount),
        name: printable(&mounted.designation),
        kind: "motor".to_owned(),
        depth,
        fore_station_m: fore,
        length_m: mounted.length_m,
        inside: true,
        shape: Shape::Turned(Turned {
            profile_m: vec![[fore, radius_m], [aft, radius_m]],
        }),
        places: all
            .iter()
            .map(|motor| Place {
                offset_m: [motor.nozzle_m.x, motor.nozzle_m.y],
                aft_m: 0.0,
                roll_rad: 0.0,
            })
            .collect(),
        facts,
    }
}

fn fact(label: &str, value: Quantity) -> Fact {
    Fact {
        label: label.to_owned(),
        value,
    }
}

/// What a part is, in words, for one with no name.
fn kind_words(part: &Part) -> &'static str {
    match part {
        Part::NoseCone(_) => "Nose cone",
        Part::BodyTube(_) => "Body tube",
        Part::Transition(_) => "Transition",
        Part::InnerTube(_) => "Inner tube",
        Part::CenteringRing(_) => "Ring",
        Part::FinSet(_) => "Fins",
        Part::TubeFinSet(_) => "Tube fins",
        Part::LaunchLug(_) => "Launch lug",
        Part::RailButton(_) => "Rail button",
        Part::PodSet(_) => "Pods",
        Part::MassComponent(_) => "Mass",
        Part::Parachute(_) => "Parachute",
        Part::Streamer(_) => "Streamer",
        Part::ShockCord(_) => "Shock cord",
        _ => "Part",
    }
}

/// Whether the airframe hides it.
fn inside(part: &Part) -> bool {
    matches!(
        part,
        Part::InnerTube(_)
            | Part::CenteringRing(_)
            | Part::MassComponent(_)
            | Part::Parachute(_)
            | Part::Streamer(_)
            | Part::ShockCord(_)
    )
}

/// The copies a part is drawn at: its own, moved by where it sits across the axis.
fn places(placed: &PlacedComponent) -> Result<Vec<Place>, String> {
    let polar = |radius_m: f64, angle_rad: f64| {
        let (sin, cos) = angle_rad.sin_cos();
        [radius_m * cos, radius_m * sin]
    };
    // An inner tube's cluster is its own tubes; the other parts sit once in each copy.
    let copies = match &placed.part {
        Part::InnerTube(_) => placed.contents_copies().map_err(|e| e.to_string())?,
        _ => placed.copies.clone(),
    };
    let on_body = placed.body_radius_m.unwrap_or(0.0);
    let within: Vec<[f64; 2]> = match &placed.part {
        Part::LaunchLug(part) => vec![polar(on_body + part.outer_radius_m, part.angle_rad)],
        Part::TubeFinSet(part) => (0..part.count)
            .map(|index| {
                let turn = std::f64::consts::TAU * f64::from(index) / f64::from(part.count.max(1));
                polar(on_body + part.outer_radius_m, part.base_angle_rad + turn)
            })
            .collect(),
        // An inner tube's or a packed part's own offset: a cluster's tubes are placed from it.
        part => vec![part.axis_offset_m()],
    };
    let (row, spacing_m) = match &placed.part {
        Part::LaunchLug(part) => (part.count, part.spacing_m),
        Part::RailButton(part) => (part.count, part.spacing_m),
        _ => (1, 0.0),
    };
    let mut places = Vec::new();
    for copy in &copies {
        for offset in &within {
            for index in 0..row {
                places.push(Place {
                    offset_m: copy.point(*offset),
                    aft_m: f64::from(index) * spacing_m,
                    roll_rad: copy.roll_rad,
                });
            }
        }
    }
    Ok(places)
}

/// What to draw for a part, at the stations it sits at.
fn shape(placed: &PlacedComponent) -> Result<Shape, String> {
    let (fore, aft) = (placed.fore_station_m, placed.aft_station_m());
    let straight = |radius_m: f64| {
        Shape::Turned(Turned {
            profile_m: vec![[fore, radius_m], [aft, radius_m]],
        })
    };
    let curved = |profile: hpr::hpr_design::Profile| {
        let step = placed.length_m / f64::from(CURVE_POINTS);
        Shape::Turned(Turned {
            profile_m: (0..=CURVE_POINTS)
                .map(|index| {
                    let along = f64::from(index) * step;
                    [fore + along, profile.radius_m(along)]
                })
                .collect(),
        })
    };
    let read = |error: hpr::hpr_design::DesignError| error.to_string();
    Ok(match &placed.part {
        Part::NoseCone(part) => curved(part.profile().map_err(read)?),
        Part::Transition(part) => curved(part.profile().map_err(read)?),
        Part::BodyTube(part) => straight(part.outer_radius_m),
        Part::InnerTube(part) => straight(part.outer_radius_m),
        Part::CenteringRing(part) => straight(part.outer_radius_m),
        Part::TubeFinSet(part) => straight(part.outer_radius_m),
        // The part's own length, not its row's: `places` has the rest of the row.
        Part::LaunchLug(part) => Shape::Turned(Turned {
            profile_m: vec![
                [fore, part.outer_radius_m],
                [fore + part.length_m, part.outer_radius_m],
            ],
        }),
        Part::RailButton(part) => Shape::Post(Post {
            station_m: fore + part.outer_diameter_m / 2.0,
            diameter_m: part.outer_diameter_m,
            foot_m: placed.body_radius_m.unwrap_or(0.0),
            height_m: part.height_m,
            angle_rad: part.angle_rad,
        }),
        Part::MassComponent(part) => straight(part.packing.radius_m),
        Part::Parachute(part) => straight(part.packing.radius_m),
        Part::Streamer(part) => straight(part.packing.radius_m),
        Part::ShockCord(part) => straight(part.packing.radius_m),
        Part::FinSet(part) => {
            let root = placed.body_radius_m.unwrap_or(0.0);
            Shape::Fins(FinDrawing {
                angles_rad: (0..part.count)
                    .map(|index| {
                        let turn =
                            std::f64::consts::TAU * f64::from(index) / f64::from(part.count.max(1));
                        part.base_angle_rad + turn
                    })
                    .collect(),
                thickness_m: part.thickness_m,
                cant_rad: part.cant_rad,
                root_middle_m: fore + placed.length_m / 2.0,
                outline_m: outline(&part.planform)
                    .into_iter()
                    .map(|[along, out]| [fore + along, root + out])
                    .collect(),
            })
        }
        _ => Shape::Nothing,
    })
}

/// One fin's outline from its root's leading edge, `[aft, outward]`, m.
fn outline(planform: &FinPlanform) -> Vec<[f64; 2]> {
    match planform {
        FinPlanform::Trapezoidal {
            root_chord_m,
            tip_chord_m,
            span_m,
            sweep_m,
        } => vec![
            [0.0, 0.0],
            [*sweep_m, *span_m],
            [sweep_m + tip_chord_m, *span_m],
            [*root_chord_m, 0.0],
        ],
        FinPlanform::Elliptical {
            root_chord_m,
            span_m,
        } => (0..=CURVE_POINTS)
            .map(|index| {
                let angle = std::f64::consts::PI * f64::from(index) / f64::from(CURVE_POINTS);
                [
                    root_chord_m / 2.0 * (1.0 - angle.cos()),
                    span_m * angle.sin(),
                ]
            })
            .collect(),
        // The root's own points close it where it follows a cone.
        FinPlanform::Freeform { points_m, root_m } => {
            points_m.iter().chain(root_m).copied().collect()
        }
        _ => Vec::new(),
    }
}

/// A part's own numbers, at most eight.
fn facts(placed: &PlacedComponent) -> Vec<Fact> {
    let length = |label, value| fact(label, Quantity::Length(value));
    let mut facts = Vec::new();
    match &placed.part {
        Part::NoseCone(part) => {
            facts.push(length("Length", part.length_m));
            facts.push(length("Base diameter", 2.0 * part.base_radius_m));
            facts.extend(material(&part.material));
        }
        Part::BodyTube(part) => {
            facts.push(length("Length", part.length_m));
            facts.push(length("Outside diameter", 2.0 * part.outer_radius_m));
            facts.push(length("Wall", part.thickness_m));
            facts.extend(material(&part.material));
        }
        Part::Transition(part) => {
            facts.push(length("Length", part.length_m));
            facts.push(length("Fore diameter", 2.0 * part.fore_radius_m));
            facts.push(length("Aft diameter", 2.0 * part.aft_radius_m));
            facts.extend(material(&part.material));
        }
        Part::InnerTube(part) => {
            facts.push(length("Length", part.length_m));
            facts.push(length("Outside diameter", 2.0 * part.outer_radius_m));
            facts.push(length("Wall", part.thickness_m));
            facts.extend(material(&part.material));
        }
        Part::CenteringRing(part) => {
            facts.push(length("Thickness", part.length_m));
            facts.push(length("Outside diameter", 2.0 * part.outer_radius_m));
            facts.push(length("Inside diameter", 2.0 * part.inner_radius_m));
            facts.extend(material(&part.material));
        }
        Part::FinSet(part) => {
            facts.push(fact("Fins", Quantity::Count(part.count)));
            facts.push(length("Root chord", placed.length_m));
            match &part.planform {
                FinPlanform::Trapezoidal {
                    tip_chord_m,
                    span_m,
                    sweep_m,
                    ..
                } => {
                    facts.push(length("Tip chord", *tip_chord_m));
                    facts.push(length("Span", *span_m));
                    facts.push(length("Sweep", *sweep_m));
                }
                FinPlanform::Elliptical { span_m, .. } => facts.push(length("Span", *span_m)),
                FinPlanform::Freeform { points_m, .. } => {
                    let span_m = points_m.iter().map(|[_, out]| *out).fold(0.0, f64::max);
                    facts.push(length("Span", span_m));
                }
                _ => {}
            }
            facts.push(length("Thickness", part.thickness_m));
            if part.cant_rad != 0.0 {
                facts.push(fact("Cant", Quantity::Angle(part.cant_rad)));
            } else {
                facts.push(fact(
                    "Material",
                    Quantity::Text(printable(&part.material.name)),
                ));
            }
        }
        Part::TubeFinSet(part) => {
            facts.push(fact("Tubes", Quantity::Count(part.count)));
            facts.push(length("Length", part.length_m));
            facts.push(length("Outside diameter", 2.0 * part.outer_radius_m));
            facts.push(length("Wall", part.thickness_m));
            facts.extend(material(&part.material));
        }
        Part::LaunchLug(part) => {
            facts.push(length("Length", part.length_m));
            facts.push(length("Outside diameter", 2.0 * part.outer_radius_m));
            facts.push(fact("Lugs", Quantity::Count(part.count)));
        }
        Part::RailButton(part) => {
            facts.push(length("Diameter", part.outer_diameter_m));
            facts.push(length("Height", part.height_m));
            facts.push(fact("Buttons", Quantity::Count(part.count)));
        }
        Part::Parachute(part) => {
            facts.push(length("Diameter", part.diameter_m));
            facts.push(fact("Lines", Quantity::Count(part.line_count)));
            facts.push(length("Line length", part.line_length_m));
            facts.extend(material(&part.canopy_material));
        }
        Part::Streamer(part) => {
            facts.push(length("Length", part.length_m));
            facts.push(length("Width", part.width_m));
            facts.extend(material(&part.material));
        }
        Part::ShockCord(part) => {
            facts.push(length("Length", part.length_m));
            facts.extend(material(&part.material));
        }
        _ => {}
    }
    facts.push(fact("Mass", Quantity::Mass(placed.own.mass_kg)));
    facts
}

fn material(material: &hpr::hpr_design::Material) -> [Fact; 2] {
    [
        fact("Material", Quantity::Text(printable(&material.name))),
        fact(
            "Density",
            match material.density {
                Density::Bulk { kg_m3 } => Quantity::Density(kg_m3),
                Density::Surface { kg_m2 } => Quantity::ArealDensity(kg_m2),
                Density::Line { kg_m } => Quantity::LineDensity(kg_m),
            },
        ),
    ]
}
