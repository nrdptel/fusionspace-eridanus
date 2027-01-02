// The types of a flight request and its report, as FusionSpace HPR reads and writes them.
// SPDX-License-Identifier: MIT OR Apache-2.0
// From https://github.com/nrdptel/fusionspace-eridanus
// Generated from schema/bindings/ by `cargo xtask bindings`.
// Don't edit by hand: the next run overwrites it, and CI fails while it is stale.

/**
 * One flight to simulate: a design, the place, the rail and the parachutes.
 *
 * Everything is in SI units but the angles, which are in degrees, except inside `design`, where a
 * key that ends in `_rad` is in radians.
 */
export interface FlightRequest {
  /**
   * The motor configuration to fly, by its id. Left out, the design's default, or its only
   * one; a design with several and no default is refused, with their ids.
   */
  configuration?: string | null;
  /**
   * The rocket and its motors: an HPR design document, as a `.hpr` file holds it, or a rocket
   * alone.
   */
  design: DesignInput;
  /** A drag coefficient against Mach number flown in place of HPR Sim's own drag. */
  drag_table?: DragTableInput | null;
  /**
   * The parachutes to fly, in place of the design's own; an empty list flies none. Left out,
   * an HPR design document's recovery devices fly, as `hpr sim` flies them.
   */
  parachutes?: ParachuteInput[] | null;
  /** The launch rail. */
  rail: RailInput;
  /**
   * How the flight is recorded. Left out, a flight that keeps its recording does so at every
   * step of the integrator, and a report as JSON text carries none.
   */
  record?: RecordInput | null;
  /** The launch site. */
  site: SiteInput;
  /** The wind, the same at every height. Left out, there is none. */
  wind?: WindInput | null;
}

/**
 * What a flight did, and where its figures deserve less trust.
 *
 * Heights are the center of gravity's, above the launch site: the rocket stands on the rail at
 * the start, so the first height isn't zero. Speeds are relative to the ground.
 */
export interface FlightReport {
  /** The motor configuration flown, by its id. */
  configuration: string;
  /** What happened, in order. */
  events: ReportEvent[];
  /**
   * The recording, each column's values by its name, where the request asked for one and the
   * report is the whole answer. A flight kept in memory gives its columns itself instead.
   */
  recording?: { [key: string]: number[] } | null;
  /** Every metric of the flight. */
  summary: FlightSummary;
  /** How far to trust the figures, in words to show beside them. */
  trust: string;
  /** The version of FusionSpace HPR that flew it. */
  version: string;
  /**
   * Where the figures deserve less trust, in words, one for each reason. Show them with the
   * figures.
   */
  warnings: ReportWarning[];
}

/**
 * Mass a stage carries beyond what its parts weigh, such as glue and paint weighed on the
 * finished rocket: a point mass added to the stage's parts, motors not counted.
 *
 * With parts of mass `m_p` whose center of mass is at station `x_p`, and an added mass `m_a`:
 *
 * - **No station** (`cg_aft_m` is `None`): the point sits at the parts' center of mass. The stage
 *   weighs `m_p + m_a`; its center and its inertia about that center are the parts'.
 * - **A station** `s` aft of the stage's forward end `x_0`: the point sits at `x_a = x_0 + s`
 *   along the axis, as far off the axis as the parts' center of mass is: on it when that center
 *   is, as on any rocket that is the same all the way round, and when the parts weigh nothing.
 *   The stage weighs `m_p + m_a`, its center is at
 *   `(m_p x_p + m_a x_a) / (m_p + m_a)`, and its inertia about that center is the parts' and the
 *   point's by the parallel-axis theorem (`MassProperties::combine`).
 *
 * The stage's `Overrides` apply afterward, to the parts and the added mass together.
 *
 * This is how OpenRocket 24.12 weighs a stage's mass override that doesn't cover the stage's
 * parts (`<overridesubcomponentsmass>false</overridesubcomponentsmass>`, or no flag written). Its
 * user guide says such a value "is added to the calculated value" ([Overrides and Surface
 * Finish][guide]); where the mass goes is measured on probe designs, which hold this rule's mass,
 * center and inertia to OpenRocket's structure ([the decision record][adr-335]): at the center of the stage's
 * own parts, or at the stage's center of gravity override when that doesn't cover the parts
 * either. A motor aboard doesn't move it in OpenRocket, and a `Layout` holds no motor.
 *
 * **A parallel stage's** added mass is one point for the whole set of pods, not one for each:
 * with no station at the pods' center, and with one that far aft of the parallel stage's
 * forward end, as far off the axis as the pods' center is. That is OpenRocket 24.12's too,
 * measured with three boosters and with one ([the decision record][adr-341]).
 *
 * **The stage a parallel stage hangs on** can carry an added mass at a station: a point among
 * that stage's own parts. `Rocket::layout` refuses one there with no station, and one at a
 * station beside a parallel stage of one pod off the axis. OpenRocket weighs such a stage with
 * what hangs on it. With no station its point sits at the center of the stage and its pods
 * together, and moves when the pods drop. At a station beside one pod off the axis it sits as
 * far off the axis as that center, and on the axis once the pod is gone. A stage here is one
 * body that keeps its center.
 *
 * An added mass of zero changes nothing. One above zero with no station, on a stage whose parts
 * weigh nothing, has no place to sit, and `Rocket::layout` refuses it.
 *
 * [guide]: https://openrocket.readthedocs.io/en/latest/user_guide/overrides_and_surface_finish.html
 * [adr-335]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0335-a-stage-s-added-mass-as-openrocket-weighs-it.md
 * [adr-341]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0341-m2-3d8-in-five-a-parallel-stage-s-added-mass-first.md
 */
export interface AddedMass {
  /**
   * How far aft of the stage's forward end it sits, m, as far off the axis as the center of
   * mass of the stage's parts is: on the axis when that center is. `None` puts it at that
   * center.
   */
  cg_aft_m?: number | null;
  /** The mass added, kg. */
  mass_kg: number;
}

/** A whole-rocket aerodynamic table a stored simulation flew on (#879). */
export interface AerodynamicTable {
  /** The CSV file it was read from, as the `file` attribute names it. */
  file?: string | null;
  /** What it gives. */
  kind: AerodynamicTableKind;
  /** How many `<row>`s it holds, the header among them. */
  rows: number;
}

/** What a whole-rocket aerodynamic table gives in place of the parts' aerodynamics. */
export type AerodynamicTableKind = "drag" | "stability";

/** The apogee of the flight's center of mass. */
export interface Apogee {
  /**
   * The rise of the center of mass from where it stood at launch, m: the height above the site
   * less `FlightSummary::launch_height_m`, as OpenRocket's altitude counts. `None` for a
   * flight started in the air (`Simulation::run_free`).
   */
  gain_m: number | null;
  /** The center of mass's ellipsoidal height above the launch site, m. */
  height_above_ground_m: number;
  /** When, s after launch. */
  time_s: number;
}

/** The atmosphere a stored simulation was flown in. */
export type Atmosphere =
  /** `isa`: the International Standard Atmosphere. */
  | {
    model: "isa";
  }
  /** `extendedisa`: the standard atmosphere from a temperature and pressure at the launch site. */
  | {
    model: "extended";
    /** `<basepressure>`, Pa. */
    pressure_pa?: number | null;
    /** `<basetemperature>`, K. */
    temperature_k?: number | null;
  }
  /** A model not listed here, or none, kept by name only. */
  | {
    model: "other";
    /** The `model` attribute; empty when there is none. */
    name: string;
  };

/** A dimension resolved from the tree instead of stored in the part. */
export type AutoDimension =
  /** A nose cone's base radius: the next body component's forward radius. */
  | "base_radius"
  /**
   * A body tube's outer radius: the previous body component's aft radius, or, when that can't
   * be resolved, the next one's forward radius. A centering ring's or inner tube's outer
   * radius: its parent's inner radius, which is how a coupler or an engine block fills the tube
   * it sits in; inside a hollow nose cone or transition, the parent's outer radius at the
   * narrower end of the part less the parent's wall, and never below zero, as OpenRocket 24.12
   * reads it ([ADR-096][adr-096]). An inner tube whose resolved radius is less than its wall
   * is laid out solid (its wall is cut to its radius), as OpenRocket weighs it; a stated radius
   * with too thick a wall is still refused. A tube fin set's outer radius: the radius at which
   * its tubes close the ring around the body tube they sit on,
   * `TubeFinSet::closing_radius_m`, its wall cut to that
   * radius when thicker, as OpenRocket 24.12 reads it ([ADR-098][adr-098]).
   *
   * [adr-098]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-098-a-tube-fin-sets-automatic-radius-read-as-openrocket-reads-it-2026-09-28
   * [adr-096]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-096-fin-fillets-and-an-automatic-radius-inside-a-nose-cone-read-as-openrocket-reads-them-2026-09-28
   */
  | "outer_radius"
  /** A transition's forward radius: the previous body component's aft radius. */
  | "fore_radius"
  /** A transition's aft radius: the next body component's forward radius. */
  | "aft_radius"
  /** A nose cone's shoulder outer radius: the inner radius of the body tube behind it. */
  | "shoulder_radius"
  /**
   * A transition's forward shoulder outer radius: the inner radius of the body tube ahead of it.
   */
  | "fore_shoulder_radius"
  /** A transition's aft shoulder outer radius: the inner radius of the body tube behind it. */
  | "aft_shoulder_radius"
  /**
   * A centering ring's inner radius: the outer radius of the widest on-axis inner tube among
   * its siblings that overlaps it along the axis, or zero when none does.
   */
  | "inner_radius"
  /**
   * A mass component's or recovery part's packed radius: its parent's inner radius less the
   * part's radial offset.
   */
  | "packed_radius";

/** A peak over one separated body's own flight, with where and when it came. */
export interface BodyPeak {
  /** Which body, numbered as `crate::BodyFlight::body` is: 0 keeps the nose. */
  body: number;
  /** That body's height above the launch site then, m. */
  height_above_ground_m: number;
  /** When it came, s after launch. */
  time_s: number;
  /** The peak value, in the quantity's own unit. */
  value: number;
}

/** An airframe tube. */
export interface BodyTube {
  /** Length, m. */
  length_m: number;
  /** Material (bulk). */
  material: Material;
  /** Outer radius, m. */
  outer_radius_m: number;
  /** Wall thickness, m. */
  thickness_m: number;
}

/**
 * A canopy type with printed data in Knacke's tables.
 *
 * Solid textile canopies come from Table 5-1 (printed page 5-3), slotted ones from Table 5-2
 * (5-4).
 */
export type CanopyType =
  /** Flat circular (solid textile). */
  | "flat_circular"
  /** Conical (solid textile). */
  | "conical"
  /** Biconical (solid textile). */
  | "biconical"
  /** Triconical or polyconical (solid textile). */
  | "triconical"
  /** Extended skirt, 10% flat (solid textile). */
  | "extended_skirt10_flat"
  /** Extended skirt, 14.3% full (solid textile). */
  | "extended_skirt14_full"
  /** Hemispherical (solid textile). */
  | "hemispherical"
  /** Annular (solid textile). */
  | "annular"
  /** Cross, or cruciform (solid textile). */
  | "cross"
  /** Flat (FIST) ribbon (slotted). */
  | "flat_ribbon"
  /** Conical ribbon (slotted). */
  | "conical_ribbon"
  /** Ringslot (slotted). */
  | "ringslot"
  /** Ringsail (slotted). */
  | "ringsail";

/** A flat annular ring, or a bulkhead when the inner radius is zero. */
export interface CenteringRing {
  /** Inner radius, m (zero for a bulkhead). */
  inner_radius_m: number;
  /** Thickness along the axis, m. */
  length_m: number;
  /** Material (bulk). */
  material: Material;
  /** Outer radius, m. */
  outer_radius_m: number;
}

/** A node of the design tree: a part, where it sits, and what hangs off it. */
export interface Component {
  /** Dimensions taken from neighbors or the parent instead of the part's stored values. */
  auto?: AutoDimension[];
  /** Attached parts, or a pod set's body components. */
  children?: Component[];
  /**
   * A drag coefficient stated in place of the drag the component's geometry gives
   * (`DragOverride`).
   */
  drag_override?: DragOverride | null;
  /**
   * The outer surface's finish, for skin friction; `None` means `Finish::default`. Parts
   * inside the body ignore it.
   */
  finish?: Finish | null;
  /** Unique id. */
  id: string;
  /** Makes a body tube or an inner tube a motor mount. */
  motor_mount?: MotorMount | null;
  /**
   * Name.
   *
   * Absent means `""`.
   */
  name?: string;
  /** Mass, center-of-mass and inertia overrides. */
  overrides?: Overrides;
  /**
   * Whether the overrides replace this component together with everything attached to it
   * (`true`), or this component alone (`false`).
   */
  overrides_include_children?: boolean;
  /** The part, with its geometry and material. */
  part: Part;
  /**
   * Where an attached part sits along its parent. Body components (a stage's own list) have
   * none: they stack.
   */
  position?: Position | null;
}

/**
 * A set of motors to fly with: at most one per mount. A mount that is a cluster
 * (`InnerTube::cluster_m`) takes its motor in every tube.
 */
export interface Configuration {
  /** Unique id among the configurations. */
  id: string;
  /** The motors. */
  motors: MountedMotor[];
  /**
   * Name.
   *
   * Absent means `""`.
   */
  name?: string;
}

/** A file's contents: text, or base64 for bytes that are not UTF-8. */
export type Content =
  /** UTF-8 text, as the file holds it. */
  | {
    text: string;
  }
  /** Any other bytes, in standard base64 with padding, which must decode. */
  | {
    base64: string;
  };

/** Where a `<motor>` element's thrust curve came from. */
export type Curve =
  /** The archive's own `thrustcurves/<digest>.rse` entry. */
  | {
    /** The archive entry, such as `thrustcurves/<digest>.rse`. */
    entry: string;
    /** The motor built from it. */
    motor: SolidMotor;
    source: "embedded";
  }
  /** A curve the caller supplied for the motor's digest (`SuppliedCurves`). */
  | {
    /** The digest the design records, which the curve was supplied for. */
    digest: string;
    /** Where the supplied curves came from (`SuppliedCurves::source`). */
    from: string;
    /** The motor supplied. */
    motor: SolidMotor;
    source: "supplied";
  }
  /** The bundled ThrustCurve.org catalog (`Catalog::bundled`). */
  | {
    /** The motor built from it. */
    motor: SolidMotor;
    /** ThrustCurve.org's motor id. */
    motor_id: string;
    /** ThrustCurve.org's id of the curve file flown. */
    simfile_id: string;
    source: "catalog";
  }
  /** No curve, and why. */
  | {
    /** The same, in words. */
    reason: string;
    source: "unresolved";
    /** Why no curve was found. */
    why: NoCurve;
  };

/**
 * One available delay setting. Serialized with a `kind` tag and the seconds as `value`:
 * `{"kind":"seconds","value":6.0}`, `{"kind":"plugged"}`.
 */
export type Delay =
  /**
   * The ejection charge fires this many seconds after the burn ends, where the thrust last falls
   * to 5% of its peak (`crate::SolidMotor::burn_end_s`), and no sooner than burnout: positive,
   * or zero where a file says so plainly, as a `.ork` does for a charge at burnout
   * (`hpr_io::ork`).
   */
  | {
    kind: "seconds";
    value: number;
  }
  /** No ejection charge: the forward closure is plugged. */
  | {
    kind: "plugged";
  }
  /**
   * A `0`: the RASP spec means an ejection charge at burnout, but most files mean plugged
   * (`docs/format/eng.md`). The user or the catalog has to settle which.
   */
  | {
    kind: "zero_or_plugged";
  };

/** A density, with its units in the variant. */
export type Density =
  /** Mass per volume. */
  | {
    /** kg/m³. */
    kg_m3: number;
    kind: "bulk";
  }
  /** Mass per area, for sheets and fabrics. */
  | {
    /** kg/m². */
    kg_m2: number;
    kind: "surface";
  }
  /** Mass per length, for cords and lines. */
  | {
    /** kg/m. */
    kg_m: number;
    kind: "line";
  };

/** What deploys a recovery device, as `<deployevent>` names it. */
export type DeployEvent =
  /** `launch`: at launch, plus the delay. */
  | "launch"
  /** `ejection`: the first ejection charge of the device's own stage. */
  | "ejection"
  /** `apogee`. */
  | "apogee"
  /** `altitude`: the height `<deployaltitude>` gives, above the ground, on the way down. */
  | "altitude"
  /** `lowerstageseparation`: the separation of the stage below. */
  | "lower_stage_separation"
  /** `never`. */
  | "never"
  /** A word not listed here, kept as written. */
  | {
    other: string;
  };

/** A rocket design in the HPR design format. */
export interface DesignFile {
  /**
   * What the source file holds that HPR Sim does not model, by namespace, kept for writing it
   * back.
   */
  extensions: Extensions;
  /** Always `hpr-design`. */
  format: Format;
  /** Every motor configuration, flown or not, with why one is not. */
  motors: Motors;
  /** Which program wrote the document, and from what. */
  provenance: Provenance;
  /** When each parachute and streamer opens and each stage separates. */
  recovery: Recovery;
  /** The rocket: its stages and their parts, with every configuration that flies. */
  rocket: Rocket;
  /** The simulations the source file stored, with their conditions and results. */
  simulations: StoredSimulation[];
  /**
   * The source file's other files, in the order it held them: a `.ork` archive's entries
   * besides the design, such as embedded thrust curves and decal images. Version 0.1 called
   * them `attachments`.
   */
  source_files: SourceFile[];
  /** The format's version, `major.minor`. */
  version: Version;
}

/**
 * A request's design: an HPR design document or a rocket alone, told apart by the document's
 * `format` key.
 */
export type DesignInput = DesignFile | Rocket;

/** Which kind of recovery device. */
export type DeviceKind = "parachute" | "streamer";

/** A number a `.ork` writes, which OpenRocket may be working out for itself. */
export type Dimension =
  /** A number the designer typed. */
  | {
    kind: "stated";
    /** The number, in whatever unit the tag is written in. */
    value: number;
  }
  /** A number OpenRocket works out from the neighboring components. */
  | {
    /**
     * What it last worked out, when the file says (`auto 0.0125`). A bare `auto` gives
     * `None`. Either way this is a cached answer, not an input: a reader that resolves the
     * dimension itself should prefer its own.
     */
    cached?: number | null;
    kind: "automatic";
  };

/**
 * A drag coefficient stated in place of the one a component's geometry gives: OpenRocket's
 * drag-coefficient override (`<overridecd>`, `<overridesubcomponentscd>`), as OpenRocket 24.12
 * flies it, measured on probe designs (`validation/oracles/openrocket/drag_override.py`,
 * [ADR-167][adr-167]):
 *
 * - The coefficient is on the rocket's reference area and is the same at every Mach number.
 * - It replaces all the component's own zero-lift drag: skin friction, pressure drag and the
 *   base drag of its aft face, whether that is the rocket's base or a step down to the part
 *   behind it. A step up at its fore end is its own face, and goes too.
 * - It counts once per instance: per fin of a fin set, per lug or button of a set.
 * - On a tube fin set, a pod set or a part in a pod, or covering a pod set, it was not measured,
 *   and `hpr-aero` refuses it by name.
 * - With `include_children`, the parts attached to the component have no drag of their own.
 * - On a part inside the body (an inner tube, a ring, a mass) it does nothing, as such a part
 *   has no drag.
 * - On a stage, it is added to the rocket's drag; with `include_children`, it replaces the
 *   drag of everything in the stage.
 *
 * [adr-167]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0167-a-part-s-drag-override-as-openrocket-flies-it.md
 */
export interface DragOverride {
  /**
   * The zero-lift drag coefficient, on the rocket's reference area, per instance. Zero is a
   * value: no drag at all.
   */
  coefficient: number;
  /**
   * Whether the parts attached to the component (or everything in the stage) lose their own
   * drag too.
   */
  include_children?: boolean;
}

/** A drag coefficient `C_D0` against Mach number. */
export interface DragTableInput {
  /**
   * `[Mach number, C_D0]` rows, the Mach numbers increasing, flown while no motor thrusts.
   * Between rows the coefficient is interpolated linearly; past the ends it is held, so start at
   * Mach 0.
   */
  power_off: number[][];
  /**
   * The rows flown while a motor thrusts. Left out, `power_off`'s fly the whole way. Drag is
   * usually lower under thrust, so leaving them out can read the apogee low.
   */
  power_on?: number[][] | null;
  /**
   * The diameter of the circle the coefficients are on, m. Left out, the rocket's own
   * reference area.
   */
  reference_diameter_m?: number | null;
}

/** An XML element: its name, its attributes in the order they were written, and its children. */
export interface Element {
  /** The attributes, in document order, as name and value. */
  attributes: Array<[string, string]>;
  /** The children, in document order. */
  children: Node[];
  /** The element's name, such as `nosecone`. */
  name: string;
}

/**
 * An event, a height for the events that need one, and a delay after it: when a device deploys
 * or a stage separates. Each is `None` where the file does not say.
 */
export interface EventSetting_for_DeployEvent {
  /** The height, m: above the ground for a deployment (measured; see the module docs). */
  altitude_m?: number | null;
  /** Seconds after the event, s. */
  delay_s?: number | null;
  /** The event. */
  event?: DeployEvent | null;
}

/**
 * An event, a height for the events that need one, and a delay after it: when a device deploys
 * or a stage separates. Each is `None` where the file does not say.
 */
export interface EventSetting_for_SeparationEvent {
  /** The height, m: above the ground for a deployment (measured; see the module docs). */
  altitude_m?: number | null;
  /** Seconds after the event, s. */
  delay_s?: number | null;
  /** The event. */
  event?: SeparationEvent | null;
}

/** The extensions a `.ork` design carries, by namespace. */
export interface Extensions {
  /**
   * What the design holds that HPR Sim does not model.
   *
   * Absent means `{"attributes":[],"parts":[],"sections":[],"tags":[]}`.
   */
  "x-openrocket"?: OpenRocketExtension;
}

/** The shape of a fin's section along its chord. */
export type FinCrossSection = "square" | "rounded" | "airfoil";

/** Fillets along each fin's root: a concave joint on both faces, running the root chord. */
export interface FinFillet {
  /** Material (bulk). */
  material: Material;
  /** Radius of the fillet's concave face, m. */
  radius_m: number;
}

/** The outline of one fin. */
export type FinPlanform =
  /** A trapezoid with its tip chord parallel to the root. */
  | {
    kind: "trapezoidal";
    /** Root chord, m. */
    root_chord_m: number;
    /** Span from the body surface to the tip, m. */
    span_m: number;
    /** Axial distance from the root leading edge aft to the tip leading edge, m. */
    sweep_m: number;
    /** Tip chord, m (zero for a pointed fin). */
    tip_chord_m: number;
  }
  /** Half an ellipse on the root chord. */
  | {
    kind: "elliptical";
    /** Root chord, m. */
    root_chord_m: number;
    /** Span, m. */
    span_m: number;
  }
  /**
   * A polygon given as `[x, h]` points from the root leading edge, which must be `[0, 0]`,
   * around to the root trailing edge `[c_r, h_r]` with `c_r > 0` and `h_r ≥ 0`, closed along
   * the root; `x` runs aft and `h` outward, in meters. On a body tube the root is level,
   * `h_r = 0`; on a nose cone or a transition it follows the surface, through `root_m`.
   */
  | {
    kind: "freeform";
    /** The outline, m. */
    points_m: number[][];
    /**
     * The root's points between its trailing and leading edges, aft to fore, m: none for a
     * straight root. The root is straight between them.
     */
    root_m?: number[][];
  };

/** A set of identical fins spaced evenly around the body. */
export interface FinSet {
  /**
   * Roll angle of the first fin from `x_B` toward `y_B`, rad.
   *
   * Absent means `0.0`.
   */
  base_angle_rad?: number;
  /**
   * Cant angle, rad.
   *
   * Absent means `0.0`.
   */
  cant_rad?: number;
  /** Number of fins, 1 to 64 (`FinSet::MAX_COUNT`). */
  count: number;
  /**
   * Section shape.
   *
   * Absent means `"square"`.
   */
  cross_section?: FinCrossSection;
  /** Optional fillets along each root. */
  fillet?: FinFillet | null;
  /** Material (bulk). */
  material: Material;
  /** Outline of each fin. */
  planform: FinPlanform;
  /**
   * Optional tab below each root.
   *
   * Absent means `null`.
   */
  tab?: FinTab | null;
  /** Maximum thickness, m. */
  thickness_m: number;
}

/**
 * A rectangular tab below a fin's root, reaching into the body.
 *
 * The tab is weighed as stated: it may start ahead of the root's leading edge (a negative
 * offset) or end past its trailing edge, as OpenRocket 24.12 weighs one (it trims only a few
 * rounding overhangs to the root on loading), so long as it meets the root over some length
 * ([ADR-309][adr-309]). `.ork` files state tabs that pass the root by rounding, by less than
 * 0.03 mm, and by design, by more than 0.8 mm.
 *
 * [adr-309]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0309-a-fin-tab-weighed-as-stated.md
 */
export interface FinTab {
  /** Depth below the root, m. */
  height_m: number;
  /** Length along the root, m. */
  length_m: number;
  /**
   * Distance from the root leading edge aft to the tab's leading edge, m; negative for a tab
   * that starts ahead of the root.
   */
  offset_m: number;
}

/** A surface finish, by its roughness height `R_s`. */
export type Finish =
  /** A mirror-like surface, 0 µm (Barrowman Table 4-1). */
  | {
    kind: "mirror";
  }
  /** Average glass, 0.1 µm. */
  | {
    kind: "average_glass";
  }
  /** A finished and polished surface, 0.5 µm. */
  | {
    kind: "polished";
  }
  /** An aircraft-type sheet-metal surface, 2 µm (Barrowman Table 4-1 only). */
  | {
    kind: "sheet_metal";
  }
  /** An optimum paint-sprayed surface, 5 µm. */
  | {
    kind: "optimum_paint";
  }
  /** Planed wooden boards, 15 µm. */
  | {
    kind: "planed_wood";
  }
  /** Paint in aircraft mass production, 20 µm. The default. */
  | {
    kind: "mass_production_paint";
  }
  /** Bare steel plating, 50 µm (Barrowman Table 4-1 only). */
  | {
    kind: "bare_steel";
  }
  /** A smooth cement surface, 50 µm. */
  | {
    kind: "smooth_cement";
  }
  /** A surface with an asphalt-type coating, 100 µm (Barrowman Table 4-1 only). */
  | {
    kind: "asphalt_coating";
  }
  /** A dip-galvanized metal surface, 150 µm. */
  | {
    kind: "dip_galvanized";
  }
  /** Incorrectly sprayed aircraft paint, 200 µm. */
  | {
    kind: "poor_paint";
  }
  /** The natural surface of cast iron, 250 µm (Barrowman Table 4-1 only). */
  | {
    kind: "cast_iron";
  }
  /** Raw wooden boards, 500 µm. */
  | {
    kind: "raw_wood";
  }
  /** An average concrete surface, 1000 µm. */
  | {
    kind: "concrete";
  }
  /** A given roughness height. */
  | {
    kind: "custom";
    /** Roughness height, m. */
    roughness_m: number;
  };

/** The metrics of one flight. Every field that may not have happened is an `Option`. */
export interface FlightSummary {
  /**
   * The apogee of the center of mass. A stack that comes apart at a separation before its
   * apogee (`Termination::Separated`) has the apogee of the part that keeps the nose, body 0,
   * when that part reaches it whole. There is none when an ejection (`crate::Ejection`) parts
   * the stack before its apogee, or parts body 0 after the split and before body 0's apogee:
   * from the charge on, body 0 is only what the charge leaves at the nose (the piece ahead of
   * the parted joint, often the nose cone alone, or the airframe without a payload it let out),
   * and its apogee is not the rocket's. An ejection at an apogee or after it keeps that apogee.
   */
  apogee: Apogee | null;
  /** Where each separated body landed, in body order; a body that didn't land is left out. */
  body_landings: Landing[];
  /**
   * Each separated body's own opening shock, m/s², in body order: the largest specific force
   * under that body's own devices over its whole flight as a point mass. That is the drag of
   * its open devices over its mass, `½ ρ v² (C_D S) / m` (`ρ` the air's density, `v` the
   * body's airspeed, `C_D S` its open devices' drag area, `m` its mass;
   * `BodyStep::specific_force_enu_m_s2`), found inside its steps as the flight's is.
   *
   * The mass is the body's at that instant. A body that lets a piece go at an ejection keeps
   * its number (`crate::BodyFlight::body`), so its figure is the largest from before the
   * piece left or after, each over the mass it then had. Body 0's can therefore be larger
   * than the flight's (`Self::max_descent_acceleration_m_s2`), which stops counting body 0
   * at such an ejection.
   *
   * A tumble (`crate::DeviceDrag::tumbling_stages`) is a device like any other. A part that
   * tumbles from a fast split has the tumble's drag there, which can be above its canopy's
   * opening later; that drag is far outside the tumble's fit, so it is no bound either way.
   * A canopy that opens after such a tumble likely reads low: the tumble slows the part more
   * than a real booster slows (`docs/physics/recovery.md`).
   *
   * A body that never had a device of its own open has no entry, and what a body's devices
   * did while it was still part of the stack is the flight's, not here. Empty when nothing
   * came apart, and in a summary written before this field was.
   *
   * Absent means `[]`.
   */
  body_max_descent_acceleration_m_s2: BodyPeak[];
  /** Where the flight itself landed: the stack, or after a powered separation the sustainer. */
  landing: Landing | null;
  /**
   * The motors lit after the flight's apogee, in the order they lit
   * ([#1236](https://github.com/nrdptel/fusionspace-eridanus/issues/1236)). Empty when none
   * did, and in a summary written before this field was.
   *
   * Absent means `[]`.
   */
  late_ignitions: LateIgnition[];
  /**
   * The center of mass's height above the launch site as the rocket stood at launch, m. `None`
   * for a flight started in the air (`Simulation::run_free`).
   */
  launch_height_m: number | null;
  /**
   * The largest acceleration of the nose tip (the body origin) relative to the launch frame
   * from liftoff until a recovery device opens, m/s²: the boost and the coast, from the
   * equations of motion.
   */
  max_acceleration_m_s2: Peak | null;
  /**
   * The largest angle of attack from the instant the rocket is first free to turn to
   * `HIGH_ANGLE_GRACE_S` after the rail exit, before apogee, rad. That instant is the start of
   * tip-off (`Phase::TipOff`), or the rail exit with no tip-off, or where the rocket starts from
   * rest on its last guide, as any wind meets it at 90° there. It is the window
   * `Self::max_angle_of_attack_rad` leaves out, where a crosswind turns a rocket just off the
   * rail ([#1538](https://github.com/nrdptel/fusionspace-eridanus/issues/1538)). Every instant
   * counts, whatever the normal force. Taken at each step's start, middle and end, not searched
   * between. A NaN angle is kept, and then nothing replaces it. `None` for a flight that never
   * left a rail (one begun in the air), and in a summary written before this field was.
   *
   * Absent means `null`.
   */
  max_angle_of_attack_off_rail_rad: Peak | null;
  /**
   * The largest angle of attack more than `HIGH_ANGLE_GRACE_S` after the rail exit (or the
   * start of a flight begun in the air), until apogee or the first deployment, rad. Only
   * instants where a 15° angle would give a normal force of at least
   * `HIGH_ANGLE_MIN_FORCE_SHARE` of the rocket's weight count: as the path turns over near
   * apogee the angle swings past 15° on an ordinary flight, with too little air to move it ([the envelope flags' decision
   * record][adr-179]). Taken at each step's start, middle and end, not searched between.
   * `None` when no instant counted, and in a summary written before this field was.
   *
   * [adr-179]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0179-the-envelope-flags.md
   *
   * Absent means `null`.
   */
  max_angle_of_attack_rad: Peak | null;
  /**
   * The largest airspeed at which a recovery device opened, m/s, with when and where: the
   * speed the opening load follows, as `q = ½ρv²`. When the stack comes apart with nothing
   * left to burn, the devices the part that keeps the nose opens in its own flight count too.
   * Over the ground the speed can be more or less by the wind's.
   */
  max_deployment_airspeed_m_s: Peak | null;
  /**
   * The largest specific force under the recovery devices, m/s²: the opening shock, the
   * opening load over the mass, `(drag + thrust)/m` (`Sample::specific_force_enu_m_s2`),
   * which follows the inflation model, kept apart from the boost's. Gravity is not in it: with
   * no motor burning, the mass times this is the opening force. Once a canopy reaches its
   * steady fall it reads about 1 g, so it is at least that unless the flight reaches the
   * ground first or comes apart at an ejection (`crate::Ejection`). When the stack comes
   * apart at a separation with nothing left to burn (`Termination::Separated`), the part
   * that keeps the nose, body 0, flies on as a point mass, and the drag of its own devices
   * over its mass counts too (`BodyStep::specific_force_enu_m_s2`), whether they open
   * before the split or after, until an ejection parts it. No other body's load counts:
   * never the part dropped aft at a separation, and no piece from an ejection of the stack
   * or of body 0 on, where body 0 is the ejection's lead piece (a nose cone pushed off is
   * the nose cone alone). Each of those has its own in
   * `Self::body_max_descent_acceleration_m_s2`.
   */
  max_descent_acceleration_m_s2: Peak | null;
  /** The largest dynamic pressure after liftoff ("max q"), Pa. */
  max_dynamic_pressure_pa: Peak | null;
  /**
   * The highest the center of mass reached from the first motor lit after the apogee to the
   * flight's end, m, found inside steps as a peak is
   * ([#1236](https://github.com/nrdptel/fusionspace-eridanus/issues/1236)). The apogee stays
   * the first peak, where recovery set for apogee fires; a second climb above it shows here.
   * A NaN height is kept, and then nothing replaces it. `None` when no motor lit after the
   * apogee, and in a summary written before this field was.
   *
   * Absent means `null`.
   */
  max_height_after_late_ignition_m: Peak | null;
  /** The largest Mach number after liftoff. */
  max_mach: Peak | null;
  /**
   * The largest static pitch-moment slope `C_mα` per radian
   * (`Margin::pitch_moment_slope_per_rad`, `C_mα = −(Σ C_Nα,i x_i − C_Nα x_cg) / d`) over the
   * same span while a motor burns, taken only at instants where the static margin is
   * undefined: above zero, the air turns the rocket away from its path, so it is unstable under
   * power although HPR Sim can give no margin (`EnvelopeFlag::UnstableWithoutMargin`). The
   * margin is undefined where the net normal-force slope is not positive, or is too small
   * against `Σ |C_Nα,i|` for the quotient to mean anything (`MARGIN_CONDITION_LIMIT`); the
   * moment slope stays finite there and still says which way the air turns the rocket.
   * Taken at the start, middle and end of each step where a motor burns, counted as for
   * `min_powered_static_margin_cal`, not searched
   * between. A NaN slope is kept, and then nothing replaces it. `None` when the margin is
   * defined at every such instant, no motor burns in the span, and in a summary written
   * before this field was.
   *
   * Absent means `null`.
   */
  max_powered_moment_slope_per_rad: Peak | null;
  /** The largest speed of the center of mass relative to the ground after liftoff, m/s. */
  max_speed_m_s: Peak | null;
  /**
   * The largest static pitch-moment slope `C_mα` per radian over the same span, taken only at
   * instants where the sustainer's static margin is undefined, as
   * `Self::max_powered_moment_slope_per_rad` is under power: above zero, the air turns the
   * sustainer away from its path although HPR Sim can give no margin
   * ([#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670)). A NaN slope is
   * kept, and then nothing replaces it. `None` when the margin is defined at every such
   * instant, no sustainer flies, and in a summary written before this field was.
   *
   * Absent means `null`.
   */
  max_sustainer_moment_slope_per_rad: Peak | null;
  /**
   * The smallest flight margin over the same span, calibers, found the same way. RocketPy's
   * `min_stability_margin` takes its least over the whole flight, so it can differ.
   */
  min_flight_margin_cal: LeastMargin | null;
  /**
   * The smallest flight margin over the same span while a motor burns, calibers, found and
   * counted as `min_powered_static_margin_cal` is.
   * Well past Mach 1 the center of pressure can sit forward of where the static margin has it
   * (from about Mach 1.8 on the guides' rocket). So a sustainer lit fast, its propellant still
   * aboard, can be unstable at its own speed while its static margin stays above zero. Below
   * zero it raises the same flag
   * (`EnvelopeFlag::UnstableUnderPower`). `None` as the static one is.
   *
   * Absent means `null`.
   */
  min_powered_flight_margin_cal: LeastMargin | null;
  /**
   * The smallest static margin over the same span while a motor burns, calibers, found the
   * same way: below zero, the rocket is unstable under power
   * (`EnvelopeFlag::UnstableUnderPower`; [#335][i335]). A step counts when the thrust at its
   * middle is positive. Every ignition, thrust-curve knot and burnout ends a step, so a motor's
   * thrust then holds through the step, and a step that ends at a burnout counts up to that
   * instant. A NaN margin at a step's start, middle or end while a motor burns is kept, and
   * then nothing replaces it, so it can't hide the flag; a NaN thrust counts as burning. `None`
   * when no motor burns in the span, the margin is nowhere defined while one does, and in a
   * summary written before this field was.
   *
   * [i335]: https://github.com/nrdptel/fusionspace-eridanus/issues/335
   *
   * Absent means `null`.
   */
  min_powered_static_margin_cal: LeastMargin | null;
  /**
   * The smallest static margin from the rail exit to apogee or the first deployment,
   * calibers, where it is defined, found inside steps as a peak is. After a powered separation
   * the sustainer's margins count its own diameter. On a rocket with one fin set behind another
   * it carries its low end (`LeastMargin::low_end`), as do the five least margins below.
   */
  min_static_margin_cal: LeastMargin | null;
  /**
   * The least flight margin over the same span, calibers: the sustainer's at the flight's own
   * Mach number, found and kept as
   * `Self::min_sustainer_static_margin_cal` is. Below zero, the sustainer is unstable at
   * that speed ([#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670)). `None` as
   * the static one is.
   *
   * Absent means `null`.
   */
  min_sustainer_flight_margin_cal: LeastMargin | null;
  /**
   * The least static margin from the first separation to apogee or the first deployment,
   * calibers: the sustainer's, on its own diameter, found inside steps as
   * `Self::min_static_margin_cal` is. Below zero, the sustainer is unstable after the split
   * ([#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670)). `None` when no
   * powered separation left a sustainer flying before apogee, the margin is nowhere defined
   * then, and in a summary written before this field was. A NaN among a step's start, middle
   * and end is kept, and then nothing replaces it.
   *
   * Absent means `null`.
   */
  min_sustainer_static_margin_cal: LeastMargin | null;
  /**
   * The stability on the pad, at the flight's first instant, with every motor loaded and none
   * yet burned: the margin a rule for the pad asks for. As the motors burn, the center of
   * mass moves forward on most rockets, so this margin is below the rail exit's
   * ([#1249](https://github.com/nrdptel/fusionspace-eridanus/issues/1249)). `None` for a
   * flight begun in the air (`Simulation::run_free`), and in a summary written before
   * this field was.
   *
   * Absent means `null`.
   */
  pad_stability: Stability | null;
  /** The speed as the last rail guide left the rail, m/s, with its time and height. */
  rail_exit_speed_m_s: Peak | null;
  /** The stability as the last rail guide left the rail. */
  rail_exit_stability: Stability | null;
  /** Why the flight ended. */
  termination: Termination;
  /**
   * The speed as the guide next ahead of the last one left the rail, m/s, with its time and
   * height: where the last guide holds the rocket alone and it is first free to turn
   * (`crate::Guides::tip_off_travel_m`). While the rocket still speeds up along the rail,
   * this is below `Self::rail_exit_speed_m_s`, and two competitions' minimums count it: IREC's
   * "effective" rail length ends at "the instant when only one rail button is connected to the
   * rail" (Design, Test, & Evaluation Guide 2026 v1.1, §5.3.2, p. 12), and EuRoC's departure is
   * generally as the last guide ahead of the center of gravity separates (System Requirements
   * Document v1.1, EuRoC-LV-RQT-1100, p. 62), the same instant with two guides. With three, two of them behind the center
   * of gravity, EuRoC's comes earlier, as the first leaves, and this speed reads high for it.
   *
   * Where that guide starts above a short rail's top, it is liftoff's, a few millimeters a
   * second: the center of mass slides forward in the rocket as propellant burns. It is `None`
   * with fewer than two guides at different stations, with tip-off turned off
   * (`Simulation::without_tip_off`), for a rocket that never reached that point, and in a
   * summary written before this field was.
   *
   * Absent means `null`.
   */
  tip_off_speed_m_s: Peak | null;
}

/** The format's name: a document holds only `hpr-design`. */
export type Format = "hpr-design";

/** How gravity is found along the flight. */
export type GravityInput = "ellipsoidal" | "vertical" | "vertical_taylor";

/**
 * When a motor lights, on the flight's clock: `t = 0` is launch, when the motors that light at
 * launch ignite. A delay is counted from its event (the decision record on staging,
 * [ADR-074][adr-074]).
 *
 * [adr-074]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-074-ignition-times-and-powered-staging-the-sustainer-flies-on-as-a-rigid-body-2026-09-25
 */
export type Ignition =
  /** At launch, `t = 0`. */
  | "launch"
  /** At a time after launch: an air start on a timer. */
  | {
    time: {
      /** The time after launch, s. */
      time_s: number;
    };
  }
  /**
   * A delay after another mount's motor burns out, at its thrust curve's last point: a sustainer
   * lit by the booster's burnout, or by its ejection charge. A charge's own delay runs from the
   * burn's end, a little earlier, so for one give
   * `hpr_motor::SolidMotor::charge_after_burnout_s` here.
   */
  | {
    burnout: {
      /** The delay after that burnout, s. */
      delay_s: number;
      /** The id of the mount whose motor's burnout lights this one. */
      mount: string;
    };
  }
  /**
   * A delay after the stage aft of this motor's stage separates from it (the flight gives the
   * separation). A motor whose stage is never freed never lights; one in the last stage, with
   * nothing aft of it to separate, is refused.
   */
  | {
    separation: {
      /** The delay after the separation, s. */
      delay_s: number;
    };
  }
  /**
   * Never: the motor stays loaded and gives no thrust all flight, as if every tube of its mount
   * were listed in `MountedMotor::failed_tubes`. A `.ork` design can set a motor so, or light
   * it at an event that never comes, and OpenRocket then flies it unlit.
   */
  | "never";

/**
 * When a motor ignites, as `<ignitionevent>` names it.
 *
 * OpenRocket's file-format page shows only `automatic`. The five values here are the ones
 * OpenRocket 24.12 writes, each measured by setting it and saving; the meanings are its own
 * labels, and for `automatic` its FAQ ("How do I create a staged rocket?"). Anything else is kept
 * as written.
 */
export type IgnitionEvent =
  /**
   * `automatic`, "Automatic (launch or ejection charge)": the lowest stage at launch, and each
   * stage above it at the ejection charge of the stage below.
   */
  | "automatic"
  /** `launch`: at launch. */
  | "launch"
  /** `ejectioncharge`: at the first ejection charge of the stage below. */
  | "ejection_charge"
  /** `burnout`: at the first burnout of the stage below. */
  | "burnout"
  /** `never`. */
  | "never"
  /** A value not listed here, kept as written. */
  | {
    other: string;
  };

/**
 * An inertia tensor about the center of mass in body axes, kg·m². The off-diagonal entries are
 * the tensor's, `I_xy = −∫ x y dm` (`crate::mass`); they default to zero.
 */
export interface InertiaOverride {
  /** `I_xx`, kg·m². */
  xx_kg_m2: number;
  /**
   * `I_xy`, kg·m².
   *
   * Absent means `0.0`.
   */
  xy_kg_m2?: number;
  /**
   * `I_xz`, kg·m².
   *
   * Absent means `0.0`.
   */
  xz_kg_m2?: number;
  /** `I_yy`, kg·m². */
  yy_kg_m2: number;
  /**
   * `I_yz`, kg·m².
   *
   * Absent means `0.0`.
   */
  yz_kg_m2?: number;
  /** `I_zz`, about the rocket's axis, kg·m². */
  zz_kg_m2: number;
}

/**
 * A tube inside the airframe: a coupler, a motor mount tube, an engine block or thrust ring. It
 * may sit off the axis, and it may be a cluster: several like tubes side by side, as in a
 * cluster's motor mount.
 *
 * **A cluster.** `Self::cluster_m` lists where each tube's axis sits, `[x, y]` in body axes
 * from the axis the radial offset and angle give. The tubes are the one tube written here,
 * repeated at each place: their mass is the sum of the copies, each with its own parallel-axis
 * term. What the tube holds (an engine block, a motor) is repeated in every tube in the same way
 * (`docs/physics/design.md`, the decision record on clusters, [ADR-075][adr-075]).
 *
 * [adr-075]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-075-a-cluster-is-one-tube-repeated-and-a-motor-in-it-one-motor-per-tube-2026-09-25
 */
export interface InnerTube {
  /**
   * Roll angle of that offset from `x_B` toward `y_B`, rad.
   *
   * Absent means `0.0`.
   */
  angle_rad?: number;
  /**
   * A cluster's tubes: each tube's axis, `[x, y]` in body axes, m, measured from the axis the
   * radial offset and angle give. Empty (the default) for one tube on that axis.
   */
  cluster_m?: number[][];
  /** Length, m. */
  length_m: number;
  /** Material (bulk). */
  material: Material;
  /** Outer radius, m. */
  outer_radius_m: number;
  /**
   * Distance of the tube's axis from the body axis, m.
   *
   * Absent means `0.0`.
   */
  radial_offset_m?: number;
  /** Wall thickness, m. */
  thickness_m: number;
}

/** An element kept whole, and where it was. */
export interface Kept {
  /** Its path in the document; see `element_at`. */
  at: string;
  /** The element, with everything inside it. */
  element: Element;
}

/** An attribute kept, and the element it was on. */
export interface KeptAttribute {
  /** The path of the element it was on; see `element_at`. */
  at: string;
  /** Its name. */
  name: string;
  /** Its value, as written. */
  value: string;
}

/**
 * Where something landed: the center of mass as it reached the launch site's ellipsoidal
 * height.
 *
 * **Under a canopy, which way these err.** A canopy flies one `C_D0` at every speed: the design's
 * own, or the middle of Knacke's range for its type (`crate::CanopyType::drag_coefficient`), at
 * neither end of it. By his curves against speed, a flat circular main on lines about as long as
 * the canopy is wide comes down 3.5% to 12% longer than that default gives, and drifts that much
 * farther. On lines 0.6 as long its landing energy reads 3.5% to 14% low. Each is the side that
 * flatters (`docs/physics/recovery.md`, "Which way one drag coefficient errs"; #741).
 */
export interface Landing {
  /**
   * Which separated body (`crate::BodyFlight::body`), or `None` for the flight itself: the
   * stack, or after a powered separation the sustainer.
   */
  body: number | null;
  /** Its downward speed then, m/s. */
  descent_rate_m_s: number;
  /** The horizontal distance from the launch site, m. */
  distance_m: number;
  /** East of the launch site in its local frame, m. */
  east_m: number;
  /** The speed of the center of mass at the ground hit, relative to the ground, m/s. */
  ground_hit_speed_m_s: number;
  /** Geodetic latitude, degrees north (WGS 84). */
  latitude_deg: number;
  /** Longitude, degrees east (WGS 84). */
  longitude_deg: number;
  /** North of the launch site, m. */
  north_m: number;
  /** When, s after launch. */
  time_s: number;
}

/**
 * A motor lit after the flight's apogee
 * ([#1236](https://github.com/nrdptel/fusionspace-eridanus/issues/1236)): by a sustainer's delay
 * that runs past it, an ignition time set after it, or a stage set to light late.
 */
export interface LateIgnition {
  /** How long after the apogee it lit, s. */
  after_apogee_s: number;
  /** Which motor, numbered as `EventKind::Ignition` numbers it. */
  motor: number;
  /** When it lit, s after launch. */
  time_s: number;
}

/**
 * The launch conditions a stored simulation was flown in. Each is `None` where the file does not
 * say.
 */
export interface LaunchConditions {
  /** `<atmosphere>`. */
  atmosphere?: Atmosphere | null;
  /** `<configid>`: the motor configuration flown. */
  configuration?: string | null;
  /** `<geodeticmethod>`: `flat`, `spherical` or `wgs84`. */
  geodetic_method?: string | null;
  /**
   * `<launchintowind>`: whether the rod is pointed into the wind, which OpenRocket then writes
   * as the rod's direction.
   */
  into_wind?: boolean | null;
  /** `<launchlatitude>`, degrees north. */
  latitude_deg?: number | null;
  /** `<launchaltitude>`: the launch site's height above sea level, m. */
  launch_altitude_m?: number | null;
  /** `<launchlongitude>`, degrees east. */
  longitude_deg?: number | null;
  /** `<maxtime>`, s. */
  max_time_s?: number | null;
  /** `<launchrodangle>`: the rod's tilt from vertical, rad (the file writes degrees). */
  rod_angle_rad?: number | null;
  /**
   * `<launchroddirection>`: the compass bearing the rod tilts toward, clockwise from north, rad
   * (the file writes degrees).
   */
  rod_direction_rad?: number | null;
  /** `<launchrodlength>`, m. */
  rod_length_m?: number | null;
  /** `<timestep>`, s. */
  time_step_s?: number | null;
  /**
   * `<winddirection>`, or the average wind's `<direction>`: the compass bearing the wind blows
   * from, rad (the file writes radians).
   */
  wind_from_rad?: number | null;
  /** `<wind model="multilevel">`'s levels, lowest first as written. */
  wind_levels: WindLevel[];
  /**
   * The multilevel wind's `altituderef`: whether its altitudes are above the ground (`agl`) or
   * the sea (`msl`).
   */
  wind_levels_above?: string | null;
  /**
   * `<windmodeltype>`: which wind the run flew, `Average` or the multilevel one. OpenRocket
   * writes both winds whichever it flew.
   */
  wind_model?: string | null;
  /** `<windaverage>`, or the average wind's `<speed>`: the mean wind speed, m/s. */
  wind_speed_m_s?: number | null;
  /**
   * `<windturbulence>`: the turbulence intensity, the standard deviation of the wind speed over
   * its mean.
   */
  wind_turbulence?: number | null;
}

/** A launch lug: a tube on the outside of the airframe, parallel to it. */
export interface LaunchLug {
  /**
   * Roll angle from `x_B` toward `y_B`, rad.
   *
   * Absent means `0.0`.
   */
  angle_rad?: number;
  /**
   * Number of lugs in a row, 1 to 64 (`MAX_INSTANCES`).
   *
   * Absent means `1`.
   */
  count?: number;
  /** Length, m. */
  length_m: number;
  /** Material (bulk). */
  material: Material;
  /** Outer radius, m. */
  outer_radius_m: number;
  /**
   * Axial distance between the forward ends of consecutive lugs, m.
   *
   * Absent means `0.0`.
   */
  spacing_m?: number;
  /** Wall thickness, m. */
  thickness_m: number;
}

/** The least of a margin's low end over part of a flight (`LeastMargin::low_end`). */
export interface LeastLowEnd {
  /** The center of mass's height above the launch site then, m. */
  height_above_ground_m: number;
  /** When it came, s after launch. */
  time_s: number;
  /**
   * The least low end, calibers; never above the least margin it stands beside. `None` when at
   * some instant no margin could be given at the low end (`LowEnd::margin_cal`): the first
   * such instant is then the one named.
   */
  value: number | null;
}

/**
 * The least of a margin over part of a flight, with where and when it came, and the least of its
 * low end beside it.
 */
export interface LeastMargin {
  /** The center of mass's height above the launch site then, m. */
  height_above_ground_m: number;
  /**
   * The least of the margin's low end (`Margin::low_end`) over the same span, found the same
   * way: read it first. Where no fin set flies behind another, as on a sustainer once its booster
   * has dropped, the margin is its own low end. `None` when none does anywhere in the span, and in
   * a summary written before this field was.
   *
   * Absent means `null`.
   */
  low_end: LeastLowEnd | null;
  /** When it came, s after launch. */
  time_s: number;
  /** The least margin, calibers, each fin set counted as if it flew alone. */
  value: number;
}

/** Why a configuration is not among the rocket's. */
export interface LeftOut {
  /** The same, in words, naming the motor. */
  message: string;
  /** The reason. */
  why: NotFlown;
}

/**
 * The low end of a margin: the same flow, with each fin set that flies behind another at a
 * low share of its own lift, set from two tunnel tests and theory (`hpr_aero::fins_in_line`), where that
 * lowers the margin.
 *
 * A set behind another flies in its downwash, so it lifts less than it does alone. The margin
 * itself counts it as if alone, and so reads high
 * ([#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730)). On every tandem model the
 * shares come from, the measured margin lies between the two. Those are few, so this is a low end
 * and not a bound.
 */
export interface LowEnd {
  /** The center of pressure then, m aft of the nose tip; `None` when the margin is. */
  cp_station_m: number | null;
  /**
   * The margin's low end, calibers, never above the margin. `None` where no margin can be given
   * with the rear sets' lift cut so, as `Margin::margin_cal` is.
   */
  margin_cal: number | null;
  /** The rocket's normal-force slope `C_Nα` with the rear sets' lift cut so, per radian. */
  normal_force_slope_per_rad: number;
  /**
   * The pitch-moment slope about the center of mass then, per radian
   * (`Margin::pitch_moment_slope_per_rad`). Negative restores.
   */
  pitch_moment_slope_per_rad: number;
  /**
   * The direction the air crosses the rocket, rad (`Margin::roll_rad`): for
   * `weakest_margin`, the low end's own weakest plane's.
   */
  roll_rad: number;
}

/** The stability margin of one flow. */
export interface Margin {
  /** The total angle of attack, rad. */
  angle_of_attack_rad: number;
  /** The center of pressure, m aft of the nose tip; `None` when the margin is. */
  cp_station_m: number | null;
  /**
   * The margin's low end, for a rocket with one fin set behind another: read it first, as the
   * margin below counts each set as if it flew alone and so reads high
   * ([#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730)). `None` for any other
   * rocket, with a normal-force table, and in a record written before this field was.
   *
   * Absent means `null`.
   */
  low_end: LowEnd | null;
  /** The Mach number. */
  mach: number;
  /**
   * The margin `(x_cp − x_cg) / d`, calibers: positive with the center of pressure aft of the
   * center of mass. `None` when the net slope is not positive or is below
   * `Σ |C_Nα,i| / MARGIN_CONDITION_LIMIT`, where the quotient would be noise.
   */
  margin_cal: number | null;
  /**
   * The rocket's normal-force slope `C_Nα` on the reference area, per radian (at an angle of
   * attack, the secant `C_N/α`, `hpr_aero::NormalForce::slope_per_rad`).
   */
  normal_force_slope_per_rad: number;
  /**
   * The pitch-moment slope about the center of mass on the reference area and diameter, per
   * radian: `C_mα = −(Σ C_Nα,i x_i − C_Nα x_cg) / d`, stations `x` aft of the nose tip, from
   * `hpr_aero::NormalForce::moment_slope_m`. Negative restores. It is finite when the margin
   * is not, and with a margin it is `−C_Nα · margin`.
   */
  pitch_moment_slope_per_rad: number;
  /**
   * The direction the air crosses the rocket, rad from `x_B` toward `y_B`
   * (`hpr_aero::Flow::roll_rad`): for `weakest_margin`, its weakest plane's.
   *
   * Absent means `0.0`.
   */
  roll_rad: number;
  /**
   * `Σ |C_Nα,i|` over the components, per radian: the scale against which the net slope is
   * judged (`MARGIN_CONDITION_LIMIT`). With a normal-force table it is the table's own slope's
   * magnitude.
   */
  slope_magnitude_sum_per_rad: number;
}

/** A mass of known value: an altimeter bay, ballast, a payload. */
export interface MassComponent {
  /** Mass, kg. */
  mass_kg: number;
  /** Its extent. */
  packing: Packing;
}

/** A mass on the motor axis, with its moments of inertia about its own center of mass. */
export interface MassElement {
  /** Moment of inertia about the motor axis, through the element's center of mass, kg·m². */
  axial_inertia_kg_m2: number;
  /** Center of mass along the motor axis, m from the nozzle exit toward the forward end. */
  cg_m: number;
  /** Mass, kg. */
  mass_kg: number;
  /** Moment of inertia about a transverse axis through the element's center of mass, kg·m². */
  transverse_inertia_kg_m2: number;
}

/** A named material. */
export interface Material {
  /** Density. */
  density: Density;
  /** Name, for display and for matching imported designs. */
  name: string;
}

/** A motor configuration: what the rocket declares, and every motor the mounts put in it. */
export interface MotorConfiguration {
  /** Whether `<rocket>` declares it; one only a mount names is read all the same. */
  declared: boolean;
  /** Whether the file marks it `default="true"`. */
  default: boolean;
  /** `configid`. */
  id: string;
  /**
   * The `<stage number>`s the configuration marks `active="false"`; `None` for one whose number
   * is missing or not a count, which is switched off all the same.
   */
  inactive_stages: Array<number | null>;
  /**
   * The powered separations it flies after `Self::staging`, in the order they fire, each
   * further forward: a three-stage rocket's middle stage dropping as its sustainer lights.
   * Empty for one with one separation or none.
   */
  later_stagings?: Staging[];
  /** Why it is not among the rocket's configurations, or `None` when it is. */
  left_out?: LeftOut | null;
  /** Its motors, in the order their mounts appear in the file. */
  motors: OrkMotor[];
  /** `<name>`, which may be empty. */
  name: string;
  /**
   * The separation it flies first, for one among the rocket's configurations that has one
   * (`staging`): powered, or with nothing ahead of it left to burn, its only one. The rocket's configuration does not carry it: give it to the flight
   * (`hpr::ork::separations` maps `Self::stagings` onto the flight's), with a recovery device
   * on each part.
   */
  staging?: Staging | null;
  /** Its motors in parts HPR Sim does not read. */
  unread: UnreadMotor[];
}

/** Makes a body tube or inner tube a motor mount. */
export interface MotorMount {
  /**
   * How far the motor's aft end sits aft of the mount's aft end, m (negative when recessed):
   * the end the motor's stated length is counted from. On a reloadable motor that is usually
   * the aft closure's face or the case's thrust flange, not the nozzle exit (issue #2045).
   *
   * Absent means `0.0`.
   */
  overhang_m?: number;
}

/** Every motor configuration a `.ork` design holds. */
export interface Motors {
  /** The configurations: those `<rocket>` declares in its order, then any only a mount names. */
  configurations: MotorConfiguration[];
}

/** A motor in a mount. */
export interface MountedMotor {
  /** The ejection delay chosen, if any. */
  delay?: Delay | null;
  /**
   * Designation, for display.
   *
   * Absent means `""`.
   */
  designation?: string;
  /** Case outer diameter, m. */
  diameter_m: number;
  /**
   * The tubes whose motor fails to light, by index into the mount's tubes (a cluster's in the
   * order of `InnerTube::cluster_m`, `0` for a single tube; a
   * cluster inside another cluster counts the outer copies first, each with all its tubes; a
   * mount in a pod counts the pods, in the order of `PodSet::pods`): a
   * motor out. Each is carried loaded and gives no thrust. An ignition on the mount's burnout
   * takes its first motor that lights, but a recovery device or separation triggered by one
   * motor's index waits on that motor alone: point it at a tube that lights, or it never fires.
   * Empty (the default) when every motor lights.
   */
  failed_tubes?: number[];
  /** When it lights. */
  ignition?: Ignition;
  /** Case length, m. */
  length_m: number;
  /** The motor. */
  motor: SolidMotor;
  /** The id of the mount component. */
  mount: string;
}

/** Why a motor has no thrust curve. */
export type NoCurve = "hybrid" | "no_designation" | "not_found" | "ambiguous" | "unusable";

/** A child of an `Element`: another element, or text. */
export type Node =
  /** A child element. */
  | {
    /** The attributes, in document order, as name and value. */
    attributes: Array<[string, string]>;
    /** The children, in document order. */
    children: Node[];
    kind: "element";
    /** The element's name, such as `nosecone`. */
    name: string;
  }
  /** Text. Character and entity references are already resolved. */
  | {
    kind: "text";
    /** The text as it stands. */
    text: string;
  };

/** A nose cone: a profile with its tip forward, and an optional shoulder aft of its base. */
export interface NoseCone {
  /** Base radius, m. */
  base_radius_m: number;
  /** Length from tip to base, m. */
  length_m: number;
  /** Material (bulk). */
  material: Material;
  /** Profile shape. */
  shape: NoseShape;
  /**
   * Optional shoulder.
   *
   * Absent means `null`.
   */
  shoulder?: Shoulder | null;
  /** Filled, or a wall of a thickness. */
  wall: Wall;
}

/** The shape of a nose cone, or of a transition's profile. */
export type NoseShape =
  /** A straight cone. */
  | {
    kind: "conical";
  }
  /** A circular-arc ogive whose arc radius is `radius_ratio` times the tangent-ogive radius. */
  | {
    kind: "ogive";
    /**
     * The arc radius over the tangent-ogive radius: 1 for a tangent ogive, above 1 for a
     * secant ogive, below 1 (down to `R/L`) for a bulged secant ogive.
     */
    radius_ratio: number;
  }
  /** Half an ellipse: a blunt, rounded tip. */
  | {
    kind: "elliptical";
  }
  /** `g = ξⁿ`: `n = 1` is a cone and `n = ½` a paraboloid. */
  | {
    /** The exponent `n`, in `[0.05, 1]` (`MIN_POWER_EXPONENT`). */
    exponent: number;
    kind: "power_series";
  }
  /** Parabolic series: `K′ = 0` is a cone and `K′ = 1` a full parabola, tangent at the base. */
  | {
    kind: "parabolic_series";
    /** The parameter `K′`, in `[0, 1]`. */
    parameter: number;
  }
  /** Haack series: `C = 0` is the von Kármán (LD-Haack) ogive and `C = 1/3` the LV-Haack. */
  | {
    kind: "haack";
    /** The parameter `C`, in `[0, 2/3]`. */
    parameter: number;
  };

/**
 * The reasons a configuration cannot be flown as written, in the order they are checked; each is
 * checked across every motor before the next, so the one given is the first on this list that
 * applies.
 */
export type NotFlown =
  /** A motor is in a part HPR Sim does not read, such as a pod. */
  | "unread_motor"
  /** It holds no motor. */
  | "no_motor"
  /** It marks a stage inactive, and HPR Sim flies every stage. */
  | "inactive_stage"
  /** A motor has no thrust curve. */
  | "no_curve"
  /** A motor has no case diameter or length. */
  | "no_size"
  /**
   * A motor lights when HPR Sim can't light it: at a word HPR Sim does not know, after a negative
   * delay, at the ejection charge of a motor below that states no delay, or at an event of a
   * stage below that holds no motor, or motors in more than one mount; or no motor of the
   * configuration lights at all (`staging`). A motor that never lights beside one that does is flown unlit.
   */
  | "ignition_not_flown"
  /**
   * The airframe or a motor mount was not read exactly as written: reading it raised a
   * warning. A part was left out (a pod set HPR Sim cannot lay out, a parallel stage, a part HPR Sim
   * could not give a shape), a value was dropped or simplified (a rail button's screw
   * head, a material that could not be read), or something was assumed (a shape HPR Sim does not know read
   * as a cone). Flying it would fly a
   * rocket the design may not be.
   */
  | "airframe_not_as_written"
  /**
   * Its stages come apart in a way HPR Sim doesn't fly: one with no motor ahead of it still burning
   * or yet to light when it fires, beside another; one with a motor behind it not yet spent;
   * one at or after apogee beside another; one that comes before the
   * separation behind it; one at launch, or at the ignition of a motor that never lights; a
   * negative delay; or an event HPR Sim has no trigger for (`staging`).
   */
  | "separation_not_flown"
  /**
   * A stored simulation of the design flies on whole-rocket aerodynamic tables in place of its
   * parts' aerodynamics, which HPR Sim doesn't fly (`super::aerodynamic_tables`). Checked
   * after the rest, for the whole design: it leaves out every configuration that would fly.
   */
  | "aerodynamic_tables";

/** A nozzle, for the ambient-pressure correction of thrust. */
export interface Nozzle {
  /** Exit radius, m. */
  exit_radius_m: number;
  /**
   * The ambient pressure the thrust curve was measured at, Pa: the static test site's. The
   * thrust is then corrected to the ambient pressure in flight.
   *
   * `None` flies the curve as it is at every ambient pressure, with no correction. That is
   * RocketPy's default (`Motor(reference_pressure=None)`, whose `pressure_thrust` is then zero,
   * `motor.py:1188-1189`), so a RocketPy input transcribed into HPR Sim says `None`.
   *
   * Which to give: motor files don't record where the curve was measured. For a motor tested
   * near sea level, `STANDARD_SEA_LEVEL_PRESSURE_PA` adds the thrust a higher site gains
   * (16 kPa × `A_e` at 1,400 m); `None` leaves it out. A design must say which: the field is
   * required, as `null` for `None`, so leaving it out is an error rather than a silent choice.
   * Motors read from `.eng` or `.rse` files, or from the catalog, carry no nozzle and so no
   * correction.
   */
  reference_pressure_pa: number | null;
  /** Throat radius, m, when known (informational: the thrust curve already carries its effect). */
  throat_radius_m?: number | null;
}

/**
 * The `x-openrocket` extension: the parts and sections of a `.ork` that HPR Sim does not read, each
 * kept whole where it was.
 */
export interface OpenRocketExtension {
  /**
   * The attributes HPR Sim does not read on an element it does read, such as a material's
   * `group`, and those whose value a reader dropped, such as a material's declared `type` where
   * the part needs another.
   *
   * Absent means `[]`.
   */
  attributes?: KeptAttribute[];
  /**
   * Each stage and part of the rocket that a kept part, tag or attribute lies on or in, by its
   * id, with the path it was read at, in file order: what an export finds each kept thing's
   * part by. Empty in a document written before it was kept, whose kept things go back by
   * their paths alone.
   */
  owners?: Owner[];
  /**
   * The parts HPR Sim does not read, in file order.
   *
   * Absent means `[]`.
   */
  parts?: Kept[];
  /**
   * The sections of the document HPR Sim does not read, in file order.
   *
   * Absent means `[]`.
   */
  sections?: Kept[];
  /**
   * The tags HPR Sim does not read in an element it does read (a part, a stage, the rocket, a
   * stored simulation, or a tag inside any of those that a reader asked for), such as a part's
   * `<appearance>`; and those a reader asked for and dropped or simplified, such as a ring's
   * `<instancecount>` past one, which the design does not hold.
   *
   * Absent means `[]`.
   */
  tags?: Kept[];
}

/** When a motor ignites: an event and a delay after it. */
export interface OrkIgnition {
  /** Seconds after the event, s. */
  delay_s: number;
  /** The event. */
  event: IgnitionEvent;
}

/**
 * A motor in a mount, in one configuration: what the `<motor>` element says, when it ignites in
 * that configuration, and the curve it flies on.
 */
export interface OrkMotor {
  /** The thrust curve. */
  curve: Curve;
  /**
   * `<delay>`: `none` is a plugged motor, with no ejection charge; a number is the seconds from
   * the end of the burn to the charge, and `0` fires it at burnout (OpenRocket's technical
   * documentation, pages 8 and 10).
   */
  delay?: Delay | null;
  /** `<designation>`, such as `H148R`. */
  designation: string;
  /** `<diameter>`: the case diameter, m. */
  diameter_m?: number | null;
  /** `<digest>`: OpenRocket's key for the thrust curve, which names an embedded curve. */
  digest?: string | null;
  /**
   * When it ignites in this configuration: the configuration's `<ignitionconfiguration>` where
   * the mount has one, the mount's own default where it does not.
   */
  ignition: OrkIgnition;
  /** `<type>` as written: `single`, `reload` or `hybrid`. */
  kind?: string | null;
  /** `<length>`: the case length, m. */
  length_m?: number | null;
  /** `<manufacturer>`. */
  manufacturer: string;
  /** The id of the mount component in the rocket. */
  mount: string;
  /**
   * `<nozzleexitdiameter>`, m, as written: the nozzle exit OpenRocket's development line lets a
   * design state (schema 1.11; `0` is none). Where it is more than zero, the curve's motor flies
   * with that nozzle (the [module](self)'s *The nozzle exit*).
   */
  nozzle_exit_diameter_m?: number | null;
  /** The index of the mount's stage in `Rocket::stages`. */
  stage: number;
}

/**
 * Values that replace the mass properties computed from geometry. Each applies in turn:
 *
 * 1. **Mass** `m′`: the body is rescaled, `I′ = I m′/m`, keeping its center and shape. A body with
 *    no mass becomes a point mass at its center, but for a packed part in a layout (a mass
 *    component, parachute, streamer or shock cord), which takes `m′` as a solid cylinder of its
 *    packing, as OpenRocket 24.12 does ([ADR-063][adr-063]).
 * 2. **Center of mass**: the center moves along the axis to `cg_aft_m` aft of the component's
 *    forward end (a stage's, for a stage), with or without its children, and off the axis to
 *    `cg_xy_m` when given (otherwise it keeps its offset); the tensor about the center is
 *    unchanged.
 * 3. **Inertia**: the tensor about the (new) center is replaced.
 *
 * [adr-063]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-063-packed-parts-read-and-weighed-as-openrocket-packs-them-2026-09-21
 */
export interface Overrides {
  /** Center of mass, m aft of the forward end of the component (or the stage). */
  cg_aft_m?: number | null;
  /**
   * Center of mass off the axis, `[x, y]` in body axes, m. For a part inside a cluster's tube or
   * a pod, it is measured in that one copy as written (a pod on the body's axis), and the copies
   * carry it to each place.
   */
  cg_xy_m?: number[] | null;
  /**
   * Inertia tensor about the center of mass. For a part inside a cluster's tube or a pod, it is
   * in that one copy's axes as written, and turns with each pod.
   */
  inertia?: InertiaOverride | null;
  /** Mass, kg. */
  mass_kg?: number | null;
}

/**
 * A stage or part of the rocket that something kept lies on or in: its id in the design, and
 * the path it was read at (`OpenRocketExtension::owners`).
 */
export interface Owner {
  /** The path it was read at; see `element_at`. Its last step names the tag it was read from. */
  at: string;
  /** The id of the stage or component, as the design holds it. */
  id: string;
}

/** Where and how compactly a mass or a recovery part is stowed: a solid cylinder. */
export interface Packing {
  /**
   * Roll angle of that offset from `x_B` toward `y_B`, rad.
   *
   * Absent means `0.0`.
   */
  angle_rad?: number;
  /** Length, m. */
  length_m: number;
  /**
   * Distance of its axis from the body axis, m.
   *
   * Absent means `0.0`.
   */
  radial_offset_m?: number;
  /** Radius, m. */
  radius_m: number;
}

/** A parachute, packed. */
export interface Parachute {
  /** Canopy fabric (surface). */
  canopy_material: Material;
  /** Nominal (flat) canopy diameter, m. */
  diameter_m: number;
  /** Number of shroud lines. */
  line_count: number;
  /** Length of each shroud line, m. */
  line_length_m: number;
  /** Shroud line (line). */
  line_material: Material;
  /** How it is packed. */
  packing: Packing;
}

/**
 * A parachute: a drag area, when it opens, and what cuts it away.
 *
 * Its size is `cd_s_m2` alone, or `diameter_m` with an optional `canopy` or `drag_coefficient`;
 * any other mix is refused.
 */
export interface ParachuteInput {
  /**
   * The kind of canopy, which gives the drag coefficient on the nominal diameter's circle.
   * With a diameter alone it is `flat_circular`.
   */
  canopy?: CanopyType | null;
  /** Its drag area, the drag coefficient times the area, m² (RocketPy's `cd_s`). */
  cd_s_m2?: number | null;
  /** Its nominal diameter, m. */
  diameter_m?: number | null;
  /** Its drag coefficient on the nominal diameter's circle, in place of the canopy kind's. */
  drag_coefficient?: number | null;
  /**
   * Seconds from the trigger until it opens. It opens fully at once.
   *
   * Absent means `0.0`.
   */
  lag_s?: number;
  /** Its name, for the report's warnings. */
  name: string;
  /**
   * The parachute whose opening cuts this one away, by its place in the list, from 0: a drogue
   * cut away when the main opens.
   */
  released_by?: number | null;
  /** When its charge fires. */
  trigger: TriggerInput;
}

/**
 * Where a parallel stage hangs: beside a body tube of an earlier axial stage, as a set of pods.
 *
 * A parallel stage, such as a pair of strap-on boosters, is laid out exactly as a pod set on that
 * tube would be (`PodSet`): its body components are each pod's stack, repeated `pods.count`
 * times around the axis, and they take their normal force and drag once per pod. What differs is
 * whose they are: the stage's parts, mass and motors are its own stage's, not the tube's, so a
 * separation after the stage it hangs on drops the pods while the airframe flies on. See the
 * design page's *Parallel stages* section (`docs/physics/design.md`) and the decision record on
 * parallel stages, [ADR-171][adr-171].
 *
 * [adr-171]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-171-a-parallel-stage-is-a-pod-set-that-separates-2026-10-05
 */
export interface ParallelStage {
  /** The id of the body tube it hangs on: a body component of an earlier stage on the axis. */
  on: string;
  /** How many pods, how far from the axis, and at what roll angle. */
  pods: PodSet;
  /**
   * Where along that tube the pods sit, as an attached part's position; measured from the
   * tube, never after a sibling (`Position::After` is refused).
   */
  position: Position;
}

/** A part in the tree. Serialized as an object with one key, the part's kind. */
export type Part =
  /** A nose cone (body component). */
  | {
    nose_cone: NoseCone;
  }
  /** A body tube (body component). */
  | {
    body_tube: BodyTube;
  }
  /** A transition (body component). */
  | {
    transition: Transition;
  }
  /** An inner tube (internal): a coupler, motor mount tube or engine block. */
  | {
    inner_tube: InnerTube;
  }
  /** A centering ring or bulkhead (internal). */
  | {
    centering_ring: CenteringRing;
  }
  /** A fin set (external, on a body tube). Its axial extent is the root chord. */
  | {
    fin_set: FinSet;
  }
  /** Tube fins (external, on a body tube). */
  | {
    tube_fin_set: TubeFinSet;
  }
  /** Launch lugs (external, on a body tube). The extent covers the whole row. */
  | {
    launch_lug: LaunchLug;
  }
  /** Rail buttons (external, on a body tube). The extent covers the whole row. */
  | {
    rail_button: RailButton;
  }
  /**
   * Pods (external, on a body tube). Its children are the pod's body components, which stack
   * along the pod's axis; its extent is theirs (`Component::length_m`).
   */
  | {
    pod_set: PodSet;
  }
  /** A mass component (internal). */
  | {
    mass_component: MassComponent;
  }
  /** A parachute (internal). */
  | {
    parachute: Parachute;
  }
  /** A streamer (internal). */
  | {
    streamer: Streamer;
  }
  /** A shock cord (internal). */
  | {
    shock_cord: ShockCord;
  };

/** A peak over the flight, with where and when it came. */
export interface Peak {
  /** The center of mass's height above the launch site then, m. */
  height_above_ground_m: number;
  /** When it came, s after launch. */
  time_s: number;
  /** The peak value, in the quantity's own unit. */
  value: number;
}

/**
 * Pods beside the airframe: side pods, or outboard motor pods. A pod set attaches to a body tube
 * like a fin set, and its children are the pod's own body components (nose cone, body tubes,
 * transitions), which stack aft from the pod set's position along the pod's axis instead of the
 * body's.
 *
 * **Copies.** The pod written in the tree is one pod on the body's axis, repeated `count` times
 * around it as a rotational pattern: pod `k` is that pod turned by `φ_k = angle + 2π k / count`
 * about the body's axis and moved to `r (cos φ_k, sin φ_k)` (`Self::pods`), in
 * [body axes](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/physics/frames.md). Everything
 * the pod holds (fins on its tubes, parts inside them, a motor in a mount) turns and moves with
 * it, so what points away from the airframe on one pod does on every pod. Each copy adds its own
 * parallel-axis term, `I_O = I_cg + m (|d|² E − d dᵀ)` with `d` the copy's center from the point
 * `O` (J. L. Meriam and L. G. Kraige, *Engineering Mechanics: Dynamics*, appendix B). The pod set
 * itself weighs nothing: its mass is its pods'. See the design page's *Pods* section
 * (`docs/physics/design.md`) and the decision record on pods, [ADR-089][adr-089].
 *
 * **A pod of no length.** A pod may be a single body tube of no length, which weighs nothing: what
 * hangs from it (fins, a launch lug) sits on a tube of that radius, most often none, so on the
 * pod's own axis, and is repeated around the body's as any pod is. OpenRocket draws winglets this
 * way, calling the tube a "phantom body". A pod set may also hold nothing at all, and then weighs
 * nothing.
 *
 * **Flown** since
 * [M1.13c1](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions-and-roadmap.md#m1-13c1):
 * each pod's parts take their own normal force and drag, once per pod
 * ([aerodynamics: Pods](https://hpr.fusionspace.co/physics/aero.html#pods)).
 *
 * [adr-089]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-089-a-pod-is-a-stack-of-body-components-repeated-around-the-axis-2026-09-27
 */
export interface PodSet {
  /**
   * Roll angle of the first pod from `x_B` toward `y_B`, rad.
   *
   * Absent means `0.0`.
   */
  angle_rad?: number;
  /** Number of pods, at least one, spaced evenly around the body's axis. */
  count: number;
  /** Distance of each pod's axis from the body's axis, m. */
  radial_offset_m: number;
}

/** Where an attached part sits along its parent. Offsets are positive aft. */
export type Position =
  /** The part's forward end is `aft_offset_m` aft of the parent's forward end. */
  | {
    /**
     * Offset, m.
     *
     * Absent means `0.0`.
     */
    aft_offset_m?: number;
    from: "top";
  }
  /** The part's middle is `aft_offset_m` aft of the parent's middle. */
  | {
    /**
     * Offset, m.
     *
     * Absent means `0.0`.
     */
    aft_offset_m?: number;
    from: "middle";
  }
  /** The part's aft end is `aft_offset_m` aft of the parent's aft end. */
  | {
    /**
     * Offset, m.
     *
     * Absent means `0.0`.
     */
    aft_offset_m?: number;
    from: "bottom";
  }
  /**
   * The part's forward end is `aft_offset_m` aft of the previous sibling's aft end, or of the
   * parent's forward end for the first child.
   */
  | {
    /**
     * Offset, m.
     *
     * Absent means `0.0`.
     */
    aft_offset_m?: number;
    from: "after";
  }
  /** The part's forward end is at station `station_m`, measured aft of the nose tip. */
  | {
    from: "absolute";
    /** Station, m. */
    station_m: number;
  };

/**
 * How the propellant is laid out and how its shape evolves. Serialized with a `model` tag
 * (`"column"`, `"grains"`).
 *
 * Not `Copy`, so that a later model can hold tabulated data.
 */
export type Propellant =
  /** A fixed-shape column: the default when only a motor's envelope is known. */
  | {
    /** Center of the column along the motor axis, m from the nozzle exit. */
    center_m: number;
    /** Inner (bore) radius, m; zero for a solid column. */
    inner_radius_m: number;
    /** Length, m. */
    length_m: number;
    /** Initial propellant mass, kg. */
    mass_kg: number;
    model: "column";
    /** Outer radius, m. */
    outer_radius_m: number;
  }
  /** BATES grains that regress on their bores and ends. */
  | {
    /** Center of the grain stack along the motor axis, m from the nozzle exit. */
    center_m: number;
    /** Number of grains `N`, at least 1. */
    count: number;
    /** Propellant density `ρ`, kg/m³. */
    density_kg_m3: number;
    /**
     * Whether the grain ends are inhibited, so only the bores burn (RocketPy's
     * `only_radial_burn`).
     */
    inhibited_ends: boolean;
    /** Initial grain height (length) `h₀`, m. */
    initial_height_m: number;
    /** Initial bore radius `r₀`, m, positive. */
    initial_inner_radius_m: number;
    model: "grains";
    /** Grain outer radius `R`, m. */
    outer_radius_m: number;
    /** Gap between adjacent grains `s`, m. */
    separation_m: number;
  };

/** Which program wrote a document, and from what. */
export interface Provenance {
  /**
   * The program's designation in the FusionSpace product system, such as
   * `FS-ACHERNAR · SW · TOOL 001` (`FS · SW · TOOL 005` in a document an earlier build wrote);
   * absent in a document written before the first release, 0.1.
   */
  designation?: string | null;
  /** The file the design was read from, if it was read from one. */
  source?: Source | null;
  /** The program, such as `FusionSpace HPR` (`hpr-sim` in a document an earlier build wrote). */
  tool: string;
  /** Its version. */
  tool_version: string;
}

/**
 * A rail button: a base disc on the airframe, a narrower waist, and a flange that rides in the
 * rail, stacked outward along a radial line, with the screw's dome head on top of the flange.
 */
export interface RailButton {
  /**
   * Roll angle from `x_B` toward `y_B`, rad.
   *
   * Absent means `0.0`.
   */
  angle_rad?: number;
  /** Height of the base, m. */
  base_height_m: number;
  /**
   * Number of buttons in a row, 1 to 64 (`MAX_INSTANCES`).
   *
   * Absent means `1`.
   */
  count?: number;
  /** Height of the flange, m. */
  flange_height_m: number;
  /** Total height above the airframe, m. */
  height_m: number;
  /** Diameter of the waist, m. */
  inner_diameter_m: number;
  /** Material (bulk). */
  material: Material;
  /** Diameter of the base and the flange, m. */
  outer_diameter_m: number;
  /**
   * Height of the screw's head above the flange, m: a dome, half an ellipsoid as wide as the
   * button, its mass in the button's (0 for none). It has no drag of its own, as OpenRocket
   * 24.12 gives it none ([ADR-168][adr-168]).
   *
   * [adr-168]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0168-pods-powered-flies.md
   *
   * Absent means `0.0`.
   */
  screw_height_m?: number;
  /**
   * Axial distance between the forward edges of consecutive buttons, m.
   *
   * Absent means `0.0`.
   */
  spacing_m?: number;
}

/** A launch rail, with no friction. */
export interface RailInput {
  /**
   * The direction it leans toward, degrees clockwise from true north.
   *
   * Absent means `0.0`.
   */
  heading_deg?: number;
  /**
   * Its angle above the horizon, degrees: 90 is vertical.
   *
   * Absent means `90.0`.
   */
  inclination_deg?: number;
  /** Its length, m, from the rocket's aft end at the start to the rail's top. */
  length_m: number;
  /**
   * Whether the rocket tips off the rail about its last guide once the guide ahead of it has
   * left. `false` frees it with no turn, as OpenRocket and RocketPy 1.13.0 do.
   *
   * Absent means `true`.
   */
  tip_off?: boolean;
}

/** How a flight is recorded. */
export interface RecordInput {
  /**
   * Seconds between rows, at least 0.001, with a row at every event besides. Left out, a row
   * at every step of the integrator.
   */
  interval_s?: number | null;
}

/** Every recovery setting in a `.ork` design. */
export interface Recovery {
  /** The parachutes and streamers read, in file order. */
  devices: RecoveryDevice[];
  /** Every stage that states when it separates, in file order. */
  separations: StageSeparation[];
  /** The parachutes and streamers in parts HPR Sim does not read. */
  unread: UnreadDevice[];
  /** The parallel stages that state a separation, in parts HPR Sim did not read. */
  unread_separations: UnreadDevice[];
}

/** A parachute's or streamer's recovery settings. */
export interface RecoveryDevice {
  /**
   * `<cd>`: a stated drag coefficient, or `auto` for OpenRocket's own (0.8 for a parachute,
   * from the strip's size for a streamer). `None` where the file says nothing.
   */
  cd?: Dimension | null;
  /**
   * When it deploys in each configuration that changes that, by `configid`, with anything the
   * configuration leaves out taken from `RecoveryDevice::deployment`.
   */
  configurations: { [key: string]: EventSetting_for_DeployEvent };
  /** When it deploys, as the device states it. */
  deployment: EventSetting_for_DeployEvent;
  /** The id of the device's component in the rocket. */
  id: string;
  /** Parachute or streamer. */
  kind: DeviceKind;
  /** The index of its stage in `Rocket::stages`. */
  stage: number;
}

/** How the reference diameter (for aerodynamic coefficients) is chosen. */
export type ReferenceDiameter =
  /**
   * The widest body component (nose cone, body tube or transition) in any stage. Internal
   * parts, shoulders, fins, tube fins, lugs and rail buttons don't count.
   */
  | {
    kind: "maximum";
  }
  /** The base of the first nose cone. */
  | {
    kind: "nose_base";
  }
  /** A given diameter. */
  | {
    /** Diameter, m. */
    diameter_m: number;
    kind: "custom";
  };

/** One event of a flight. */
export interface ReportEvent {
  /** The center of gravity's position east, north and up of the site, m. */
  cg_enu_m: number[];
  /** The center of gravity's velocity east, north and up, m/s. */
  cg_velocity_enu_m_s: number[];
  /** The center of gravity's height above the launch site, m. */
  height_above_ground_m: number;
  /**
   * The parachute it is about, by its place in the list, from 0, or the motor. Motors are
   * counted as they fly, each tube of a cluster one, as `summary.late_ignitions` counts them.
   */
  index: number | null;
  /**
   * What happened: `liftoff`, `rail_exit`, `burnout`, `apogee`, `trigger`, `deployment`,
   * `release`, `ignition`, `ground_hit` and others.
   */
  kind: string;
  /** When, s after launch. */
  time_s: number;
}

/** One reason a flight's figures deserve less trust. */
export interface ReportWarning {
  /** The number of the known issue on GitHub, for an `issue`. */
  issue?: number | null;
  /** Where it comes from. */
  kind: WarningKind;
  /** What it says, a sentence or more. */
  message: string;
  /** The ids of the design's parts it is about, where it is about some. */
  parts?: string[];
}

/**
 * A rocket design: its stages, how its reference diameter is chosen, and its motor
 * configurations.
 */
export interface Rocket {
  /**
   * Motor configurations.
   *
   * Absent means `[]`.
   */
  configurations?: Configuration[];
  /**
   * Name.
   *
   * Absent means `""`.
   */
  name?: string;
  /**
   * How the reference diameter is chosen.
   *
   * Absent means `{"kind":"maximum"}`.
   */
  reference_diameter?: ReferenceDiameter;
  /**
   * Stages from the nose aft. The first holds the nose cone. A parallel stage comes after the
   * stage it hangs on (`Stage::parallel`).
   */
  stages: Stage[];
}

/**
 * What separates a stage from the one above it, as `<separationevent>` names it. "This stage" is
 * the stage that carries the setting, the lower one, which drops away.
 */
export type SeparationEvent =
  /** `launch`: at launch, plus the delay. */
  | "launch"
  /** `ignition`: this stage's motor igniting. */
  | "ignition"
  /** `burnout`: this stage's motor burning out. */
  | "burnout"
  /** `ejection`: this stage's ejection charge. */
  | "ejection"
  /** `upperignition`: the motor of the stage above igniting. */
  | "upper_ignition"
  /** `altitudeascending`: a height on the way up. */
  | "altitude_ascending"
  /** `apogee`. */
  | "apogee"
  /** `altitudedescending`: a height on the way down. */
  | "altitude_descending"
  /** `never`. */
  | "never"
  /** A word not listed here, kept as written. */
  | {
    other: string;
  };

/** A shock cord, packed. */
export interface ShockCord {
  /** Length, m. */
  length_m: number;
  /** Material (line). */
  material: Material;
  /** How it is packed. */
  packing: Packing;
}

/** A cylindrical extension of a nose cone or transition that fits inside the adjoining tube. */
export interface Shoulder {
  /**
   * Whether a disc closes the shoulder's far end.
   *
   * Absent means `false`.
   */
  capped?: boolean;
  /** Length, m. */
  length_m: number;
  /** Outer radius, m. */
  outer_radius_m: number;
  /** Wall thickness, m. */
  thickness_m: number;
}

/** A launch site, in the 1976 US Standard Atmosphere. */
export interface SiteInput {
  /** Height above sea level, m. */
  elevation_m: number;
  /**
   * How gravity is found along the flight.
   *
   * Absent means `"ellipsoidal"`.
   */
  gravity?: GravityInput;
  /** Latitude, degrees, north positive. */
  latitude_deg: number;
  /** Longitude, degrees from -180 to 180, east positive, so negative in the Americas. */
  longitude_deg: number;
}

/**
 * A solid rocket motor.
 *
 * Nothing here can tell a hybrid's thrust curve from a solid's, so the checks are at the edges:
 * `crate::catalog::CatalogMotor::motor` refuses hybrids and the `.rse` reader warns about them
 * (`.eng` files don't say).
 */
export interface SolidMotor {
  curve: ThrustCurve;
  dry: MassElement;
  nozzle?: Nozzle | null;
  propellant: Propellant;
}

/**
 * The file a design was read from: its format and its SHA-256, which name it without its path,
 * and whether its rocket was read exactly as written.
 */
export interface Source {
  /**
   * Why the file's airframe or a motor mount was not read exactly as written, if it wasn't: a
   * part left out, a value dropped or simplified, or something assumed
   * (`hpr_io::ork::airframe_not_as_written`). No configuration of such a rocket flies, and
   * `hpr sim` flies no other motor in it. Absent when the rocket was read as written. A document
   * migrated from 0.1 that doesn't show which holds exactly `migrate::UNKNOWN`, a fixed text a
   * program can compare against.
   */
  airframe_not_as_written?: string | null;
  /** The file's format. */
  format: SourceFormat;
  /** The SHA-256 of the file's bytes, as 64 lowercase hexadecimal digits. */
  sha256: string;
}

/**
 * One of the source file's other files: its name, and its contents as text where they are UTF-8,
 * or else as base64 ([RFC 4648][rfc-4648], section 4).
 *
 * Beyond the schema, the reader holds a document's source files to four rules: base64 decodes; no
 * two share a name; each thrust curve a motor names as embedded is among them; and a name is not
 * empty, not `rocket.ork` (the design's own entry) and not a directory's, ending in `/` or `\`.
 *
 * [rfc-4648]: https://www.rfc-editor.org/rfc/rfc4648#section-4
 */
export interface SourceFile {
  /** Its contents. */
  content: Content;
  /** Its name in the source file, such as `thrustcurves/<digest>.rse`. */
  name: string;
}

/** The formats a design can be read from. */
export type SourceFormat = "ork" | "hpr_design";

/** The rocket's stability at one instant. */
export interface Stability {
  /** The center of mass, m aft of the nose tip. */
  cg_station_m: number;
  /** The dynamic pressure then, Pa: how hard the air presses on the margin's moment. */
  dynamic_pressure_pa: number;
  /**
   * The flight margin: the air along the axis at the flight's Mach number, with the center of
   * mass of this instant (RocketPy's `stability_margin`), in the rocket's weakest plane
   * (`weakest_margin`). The angle of attack is left out: near
   * apogee it swings toward 90° as the rocket slows and tips over, and a least margin that
   * followed it would land wherever large angles stopped being counted.
   */
  flight_margin: Margin;
  /** The center of mass's height above the launch site then, m. */
  height_above_ground_m: number;
  /**
   * The reference diameter `d` the margins are counted in, m (the sustainer's after a powered
   * separation).
   */
  reference_diameter_m: number;
  /**
   * The static margin: the air along the axis at `STATIC_MARGIN_MACH`, with the center of
   * mass of this instant (RocketPy's `static_margin`), in the rocket's weakest plane
   * (`weakest_margin`).
   */
  static_margin: Margin;
  /** When, s after launch. */
  time_s: number;
}

/**
 * A stage: body components stacked from its forward end aft, on the airframe's axis or, for a
 * parallel stage, along each of its pods.
 */
export interface Stage {
  /**
   * Mass the stage carries beyond what its parts weigh (`AddedMass`): a point mass, added to
   * the parts before `overrides` apply. A parallel stage's sits among its pods. A stage a
   * parallel stage hangs on can carry one at a station, unless that parallel stage is one pod
   * off the axis, and can't carry one with no station (`Rocket::layout`).
   */
  added_mass?: AddedMass | null;
  /** Body components (nose cones, body tubes, transitions), forward to aft. */
  components: Component[];
  /**
   * A drag coefficient stated for the stage (`DragOverride`): added to the rocket's drag, or,
   * covering its children, in place of everything in the stage.
   */
  drag_override?: DragOverride | null;
  /** Unique id. */
  id: string;
  /**
   * Name.
   *
   * Absent means `""`.
   */
  name?: string;
  /**
   * How `overrides` set the stage's inertia (`StageOverrideRule`): by rescaling and moving
   * the stage as one body, as `hpr-design` does by default, or with its parts left in place,
   * as OpenRocket 24.12 weighs a single stage.
   */
  override_rule?: StageOverrideRule;
  /**
   * Overrides for the whole stage without its motors, applied after every override inside it. A
   * center-of-mass override is measured aft of the stage's forward end.
   */
  overrides?: Overrides;
  /**
   * Where the stage hangs beside the airframe, for a parallel stage; `None` for a stage on the
   * axis, which stacks.
   */
  parallel?: ParallelStage | null;
}

/**
 * How a stage's `Overrides` set its inertia. Both rules give the stage the overrides' mass and
 * center; they differ in where the stage's parts are taken to be, and so in the inertia.
 *
 * With the parts' mass `m_p`, center `x_p` and inertia `I_p` about it, a mass override `m′` and
 * a center override `c`, an `AddedMass` at a station counted among the parts (one with no
 * station is too under `Rescaled`, and sits at `c` under `PartsInPlace`):
 *
 * | | Rescaled | Parts in place |
 * |---|---|---|
 * | mass override alone | `I_p m′/m_p` | `I_p` |
 * | center override alone | `I_p` | `I_p + m_p ((d·d) 1 − d dᵀ)`, `d = x_p − c` |
 * | both | `I_p m′/m_p` | `I_p + m_p ((d·d) 1 − d dᵀ)` |
 *
 * An inertia override replaces the tensor under either rule. The two agree on a stage with no
 * override and on an override that changes neither the mass nor the center.
 *
 * Neither rule is measured on a flying rocket: a stage's overrides say what it weighs and where
 * it balances, not where the mass the parts don't account for sits. `Rescaled` puts it where the
 * parts' mass is; `PartsInPlace` puts it at the stage's center and leaves each part where the
 * design puts it. The decision record that added the second rule weighs the two
 * ([ADR-340][adr-340]).
 *
 * [adr-340]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0340-a-stage-s-overrides-leave-its-parts-in-place-as-openrocket-weighs-them.md
 */
export type StageOverrideRule = "rescaled" | "parts_in_place";

/** A stage's separation settings. */
export interface StageSeparation {
  /**
   * When it separates in each configuration that changes that, by `configid`, with anything
   * the configuration leaves out taken from `StageSeparation::separation`.
   */
  configurations: { [key: string]: EventSetting_for_SeparationEvent };
  /** The stage's id in the rocket. */
  id: string;
  /** When it separates, as the stage states it. */
  separation: EventSetting_for_SeparationEvent;
  /** The stage's index in `Rocket::stages`. */
  stage: number;
}

/**
 * A separation a configuration flies: where the stack comes apart and when. It is powered when
 * the part ahead of it has a motor burning or still to light then (the flight's test,
 * `hpr_sim::Separation::powered_at`), and otherwise the configuration's only separation.
 */
export interface Staging {
  /** The last stage that stays with the nose; the stages after it drop away. */
  after_stage: number;
  /**
   * Whether it may drop motors of its own stage still burning, as OpenRocket's first burnout of
   * a stage drops the stage's other motors (the decision record on a stage's first burnout,
   * [ADR-172][adr-172]): only a split under power timed from the burnout of one of the stage's
   * mounts, with a motor lit in another, does. It says so even where they all burn out together
   * by their curves, as a Monte Carlo draw stretches each mount's burn time by its own factor.
   * The flight leaves the dropped thrust out of the dropped part's flight as a point.
   *
   * [adr-172]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0172-a-stage-s-first-burnout.md
   */
  drops_burning?: boolean;
  /** When that is, s after launch: known before the flight. */
  time_s: number;
  /** When. */
  trigger: StagingTrigger;
}

/**
 * When a separation fires, in the terms of HPR Sim's flight triggers
 * (`hpr_sim::recovery::Trigger`, which this crate does not depend on).
 */
export type StagingTrigger =
  /** At a time after launch, s. */
  | {
    time: {
      /** The time after launch, s. */
      time_s: number;
    };
  }
  /**
   * A delay after the burnout of the motor in a mount (the first tube's, for a cluster, whose
   * tubes light together).
   */
  | {
    burnout: {
      /** The delay after its burnout, s. */
      delay_s: number;
      /** The mount's component id. */
      mount: string;
    };
  };

/** One stage's stored time series. */
export interface StoredBranch {
  /** The `<event>`s, in file order. */
  events: StoredEvent[];
  /** `name`: the stage's name. */
  name: string;
  /**
   * The `<datapoint>` rows, each a value per column, as written: SI, angles in radians, latitude
   * and longitude in degrees. `None` where the file says `NaN`, a quantity OpenRocket did not
   * compute at that step.
   */
  rows: Array<Array<number | null>>;
  /** `types`: each column's name as OpenRocket shows it, such as `Time` or `Altitude`. */
  types: string[];
}

/** An event a stored simulation logged. */
export interface StoredEvent {
  /** `type`, such as `apogee` or `recoverydevicedeployment`. */
  kind: string;
  /** `source`: the id of the component it came from, if any. */
  source?: string | null;
  /** `time`, s. */
  time_s: number;
}

/** What a stored simulation gave: its summary and its time series. */
export interface StoredResults {
  /** The time series, one per stage, in file order. */
  branches: StoredBranch[];
  /** `deploymentvelocity`: the speed at the first deployment, m/s. */
  deployment_speed_m_s?: number | null;
  /** `flighttime`, s. */
  flight_time_s?: number | null;
  /** `groundhitvelocity`, m/s. */
  ground_hit_speed_m_s?: number | null;
  /** `maxacceleration`, m/s². */
  max_acceleration_m_s2?: number | null;
  /** `maxaltitude`, m. */
  max_altitude_m?: number | null;
  /** `maxmach`. */
  max_mach?: number | null;
  /** `maxvelocity`, m/s. */
  max_speed_m_s?: number | null;
  /** `optimumdelay`: the ejection delay that would have fired at apogee, s. */
  optimum_delay_s?: number | null;
  /** `launchrodvelocity`: the speed leaving the rod, m/s. */
  rod_exit_speed_m_s?: number | null;
  /** `timetoapogee`, s. */
  time_to_apogee_s?: number | null;
  /** The `<warning>`s OpenRocket stored with the results, each as its text. */
  warnings: string[];
}

/** A simulation stored in a `.ork`. */
export interface StoredSimulation {
  /**
   * The whole-rocket aerodynamic tables it flew on in place of the parts' aerodynamics, in file
   * order: `<draglookup>` and `<stabilitylookup>` in its `<conditions>` (the [module](self)'s
   * *Whole-rocket aerodynamic tables*).
   */
  aerodynamic_tables?: AerodynamicTable[];
  /** `<calculator>`, such as `BarrowmanCalculator`. */
  calculator?: string | null;
  /** `<conditions>`: what the run was flown in. */
  conditions?: LaunchConditions | null;
  /** `<name>`. */
  name: string;
  /**
   * Whether reading this simulation required dropping or reinterpreting stored data.
   *
   * Absent means `false`.
   */
  parser_warnings?: boolean;
  /** `<flightdata>`: what it gave, when OpenRocket saved it. */
  results?: StoredResults | null;
  /** `<simulator>`, such as `RK4Simulator`. */
  simulator?: string | null;
  /**
   * The `status` attribute as written: `uptodate`, `outdated`, `loaded`, `external`,
   * `notsimulated`, `cantrun` or `aborted` in the files OpenRocket 24.12 writes.
   */
  status?: string | null;
}

/** A streamer, packed. */
export interface Streamer {
  /** Length, m. */
  length_m: number;
  /** Material (surface). */
  material: Material;
  /** How it is packed. */
  packing: Packing;
  /** Width, m. */
  width_m: number;
}

/**
 * Why a flight ended ([Loft lesson L25][l25]: every way of stopping is named).
 *
 * [l25]: https://hpr.fusionspace.co/decisions-and-roadmap.html#l25
 */
export type Termination =
  /** The center of mass reached the ground. */
  | "ground_hit"
  /** Every motor burned out before the rocket lifted off. */
  | "no_liftoff"
  /** The rocket lifted off but stopped on the rail and every motor has burned out. */
  | "stalled_on_rail"
  /** The time cap was reached. */
  | "time_cap"
  /** The integrator's step limit was reached. */
  | "step_limit"
  /**
   * The stack separated, and each body flew on as its own descent
   * (`FlightResult::bodies`).
   */
  | "separated";

/**
 * A thrust curve: thrust in newtons against time in seconds from ignition, joined by straight
 * lines.
 *
 * Built through `ThrustCurve::new`, which checks the samples; it serializes as its samples and
 * re-checks them when deserialized.
 */
export interface ThrustCurve {
  thrusts_n: number[];
  times_s: number[];
}

/** A transition between two radii, with optional shoulders at either end. */
export interface Transition {
  /** Radius at the aft end, m. */
  aft_radius_m: number;
  /**
   * Optional shoulder aft of the aft end.
   *
   * Absent means `null`.
   */
  aft_shoulder?: Shoulder | null;
  /**
   * Whether the profile is clipped from a longer nose cone (`crate::shapes`).
   *
   * Absent means `false`.
   */
  clipped?: boolean;
  /** Radius at the forward end, m. */
  fore_radius_m: number;
  /**
   * Optional shoulder forward of the fore end.
   *
   * Absent means `null`.
   */
  fore_shoulder?: Shoulder | null;
  /** Length, m. */
  length_m: number;
  /** Material (bulk). */
  material: Material;
  /** Profile shape. */
  shape: NoseShape;
  /** Filled, or a wall of a thickness. */
  wall: Wall;
}

/** When a parachute's charge fires. */
export type TriggerInput =
  /** At apogee. */
  | {
    kind: "apogee";
  }
  /**
   * On the way down, at a height above the launch site. A rocket whose apogee is below it
   * opens at apogee, and the report warns.
   */
  | {
    /** The height above the launch site, m. */
    height_above_ground_m: number;
    kind: "altitude";
  }
  /** At a time after launch. */
  | {
    kind: "time";
    /** The time after launch, s. */
    time_s: number;
  }
  /**
   * At a motor's ejection delay after its burn ends, where its thrust last falls to 5% of its
   * peak, and no sooner than its burnout.
   */
  | {
    kind: "motor_delay";
    /**
     * The motor, by its place in the design's list of motors for the configuration, from 0. A
     * cluster is one entry of that list, and its first motor that lights fires the charge.
     *
     * Absent means `0`.
     */
    motor?: number;
  };

/** Tube fins: open tubes parallel to the body, touching it, spaced evenly around it. */
export interface TubeFinSet {
  /**
   * Roll angle of the first tube's axis from `x_B` toward `y_B`, rad.
   *
   * Absent means `0.0`.
   */
  base_angle_rad?: number;
  /** Number of tubes, 1 to 64 (`TubeFinSet::MAX_COUNT`). */
  count: number;
  /** Length, m. */
  length_m: number;
  /** Material (bulk). */
  material: Material;
  /** Outer radius, m. */
  outer_radius_m: number;
  /** Wall thickness, m. */
  thickness_m: number;
}

/** A parachute or streamer inside a part HPR Sim does not read, such as a pod. */
export interface UnreadDevice {
  /** Where it is in the file. */
  at: string;
  /**
   * The tag of the outermost part that was not read: a `podset` or `parallelstage`, or else
   * the device's own tag.
   */
  inside: string;
  /** `parachute` or `streamer`. */
  tag: string;
}

/** A `<motor>` inside a part HPR Sim does not read, such as a pod's mount. */
export interface UnreadMotor {
  /** Where its mount is in the file. */
  at: string;
  /** `<designation>`. */
  designation: string;
  /**
   * The tag of the part that was not read: the outermost `podset` or `parallelstage` around
   * the mount, or else the mount's own tag.
   */
  inside: string;
  /** Why its mount was not read, in words. */
  reason: string;
}

/** A version of the format, `major.minor`. */
export type Version = string;

/** Whether a solid of revolution is filled or a wall. */
export type Wall =
  /** Solid all the way to the axis. */
  | {
    kind: "filled";
  }
  /**
   * A wall of constant thickness measured normal to the outer surface. A thickness of zero is a
   * surface with no wall: the part keeps its shape and weighs nothing, which is what OpenRocket
   * makes of a part written with no wall ([ADR-061][adr-061]).
   *
   * [adr-061]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-061-what-a-ork-leaves-unsaid-read-as-openrocket-reads-it-overrides-measured-two-departures-kept-2026-09-21
   */
  | {
    kind: "shell";
    /** Wall thickness, m; zero or more. */
    thickness_m: number;
  };

/** Where a warning comes from. */
export type WarningKind = "envelope" | "issue" | "design" | "recovery" | "launch";

/** A wind, the same at every height. */
export interface WindInput {
  /** Where it blows from, degrees clockwise from true north: 270 is a west wind. */
  from_deg: number;
  /** Its speed, m/s. */
  speed_m_s: number;
}

/** One level of a multilevel wind. */
export interface WindLevel {
  /**
   * Its altitude, m, above the ground or the sea as `LaunchConditions::wind_levels_above`
   * says.
   */
  altitude_m?: number | null;
  /** The bearing it blows from, rad. */
  from_rad?: number | null;
  /** Its mean speed, m/s. */
  speed_m_s?: number | null;
  /** The standard deviation of its speed, m/s. */
  standard_deviation_m_s?: number | null;
}
