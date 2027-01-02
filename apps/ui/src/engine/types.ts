// Written by `npm run types` from the Rust types in `apps/engine`: change those, then run it again.

/** The apogee of the flight's center of mass. */
export type Apogee = {
  /** The rise of the center of mass from where it stood at launch, m: the height above the site less `FlightSummary::launch_height_m`, as OpenRocket's altitude counts. `None` for a flight started in the air (`Simulation::run_free`). */
  gain_m: number | null;
  /** The center of mass's ellipsoidal height above the launch site, m. */
  height_above_ground_m: number;
  /** When, s after launch. */
  time_s: number;
};

/** One range of the apogee over the scattered flights, with the count of logged flights such a range held. */
export type ApogeeRange = {
  /** The high edge, m above the site. */
  high_m: number;
  /** The least share of the scattered flights inside: 0.5 or 0.9. The share of real flights is `logs_held` of `logs`. */
  level: number;
  /** The logged flights the count is over. */
  logs: number;
  /** Of `logs` logged flights, how many had their logged apogee inside such a range. */
  logs_held: number;
  /** The low edge, m above the site. */
  low_m: number;
};

/** The apogee's ranges, or why there are none. */
export type ApogeeRanges = {
  /** The known issues the ranges and the counts beside them meet; none where no range is given. */
  issues: RangeCaution[];
  /** The median apogee of the flights a range can rank, m above the site. */
  median_m: number | null;
  /** Of those, the stable ones with a motor lit after the apogee, which is then the first peak. */
  motor_lit_after_apogee: number;
  /** Why neither range is given, where neither is. */
  not_given: string | null;
  /** The 50% range, then the 90% range, or neither. */
  ranges: ApogeeRange[];
  /** The scattered flights flown or tried. */
  runs: number;
  /** Of those, the ones that reached an apogee unstable under power, which is no prediction. */
  unstable: number;
  /** Of those, the ones that failed or reached no apogee. */
  without_apogee: number;
};

/** A peak over one separated body's own flight, with where and when it came. */
export type BodyPeak = {
  /** Which body, numbered as `crate::BodyFlight::body` is: 0 keeps the nose. */
  body: number;
  /** That body's height above the launch site then, m. */
  height_above_ground_m: number;
  /** When it came, s after launch. */
  time_s: number;
  /** The peak value, in the quantity's own unit. */
  value: number;
};

/** A diameter the margins are counted in that isn't the widest body's, which is the one a caliber means in the published stability rules (`docs/stability-for-certification.md`). */
export type Caliber = {
  /** The diameter, m. */
  diameter_m: number;
  /** Whether it is the first nose cone's base. If not, the file gives the diameter itself. */
  nose_base: boolean;
  /** The widest body part's, m. */
  widest_body_diameter_m: number;
};

/** One motor configuration to choose. */
export type Choice = {
  /** Its id in the file. */
  id: string;
  /** Its name, or its motors where the file gives it none: `H170M-10`. */
  label: string;
  /** Why it doesn't fly here, where it doesn't. */
  refused: string | null;
};

/** A design in one of its motor configurations, ready to draw. */
export type Drawing = {
  /** From the nose tip to the airframe's aft end, m. */
  length_m: number;
  /** The mass ready to fly, with its motors, kg. `None` where no motor is in it, so that a mass without them is never read as one with. */
  liftoff_mass_kg: number | null;
  /** Its parts in the tree's order, each followed by those on or in it. */
  parts: DrawnPart[];
  /** The diameter its stability margins are counted in, m. */
  reference_diameter_m: number;
};

/** One part, or one motor in its mount. */
export type DrawnPart = {
  /** How deep it sits in the tree: 0 for a stage. */
  depth: number;
  /** Its numbers, at most eight, the ones a flyer looks for first. */
  facts: Fact[];
  /** Its forward end's station, m. */
  fore_station_m: number;
  /** Its id in the design. A motor's is its mount's with `/motor` after it. */
  id: string;
  /** Whether it is inside the airframe, where a drawing shows it dashed. */
  inside: boolean;
  /** What it is: `nose_cone`, `body_tube`, `fin_set`, `motor` and the rest, or `stage`. */
  kind: string;
  /** Its length along the axis, m. */
  length_m: number;
  /** Its name, or what it is where it has none. */
  name: string;
  /** Where its copies sit. */
  places: Place[];
  /** What to draw, once at each of `places`. */
  shape: Shape;
};

/** One number or word about a part, in SI units, for the interface to convert and round. */
export type Fact = {
  /** What it is, as a flyer says it: `Length`, `Outside diameter`. */
  label: string;
  /** Its value. */
  value: Quantity;
};

/** A design file's format. */
export type FileFormat = "ork" | "hpr" | "hprz";

/** Something the reader left out or found unusual. */
export type FileNote = {
  /** Where in the file. */
  at: string;
  /** Whether anything was lost. */
  kind: NoteKind;
  /** What was read, and how. */
  message: string;
};

/** A set of flat fins, spaced evenly around a body. */
export type FinDrawing = {
  /** Each fin's angle around the body, rad. */
  angles_rad: number[];
  /** Their turn about the span, rad: positive cant. */
  cant_rad: number;
  /** One fin's outline as `[station, distance from the body's axis]`, from the root's leading edge around to its trailing edge, m. It closes along the root. */
  outline_m: ([number, number])[];
  /** Where that turn's axis stands, the middle of the root chord, as a station, m. */
  root_middle_m: number;
  /** Their thickness, m. */
  thickness_m: number;
};

/** What a flight did, and where its figures deserve less trust. Heights are the center of gravity's, above the launch site: the rocket stands on the rail at the start, so the first height isn't zero. Speeds are relative to the ground. */
export type FlightReport = {
  /** The motor configuration flown, by its id. */
  configuration: string;
  /** What happened, in order. */
  events: ReportEvent[];
  /** The recording, each column's values by its name, where the request asked for one and the report is the whole answer. A flight kept in memory gives its columns itself instead. */
  recording?: Record<string, number[]> | null;
  /** Every metric of the flight. */
  summary: FlightSummary;
  /** How far to trust the figures, in words to show beside them. */
  trust: string;
  /** The version of FusionSpace HPR that flew it. */
  version: string;
  /** Where the figures deserve less trust, in words, one for each reason. Show them with the figures. */
  warnings: ReportWarning[];
};

/** The metrics of one flight. Every field that may not have happened is an `Option`. */
export type FlightSummary = {
  /** The apogee of the center of mass. A stack that comes apart at a separation before its apogee (`Termination::Separated`) has the apogee of the part that keeps the nose, body 0, when that part reaches it whole. There is none when an ejection (`crate::Ejection`) parts the stack before its apogee, or parts body 0 after the split and before body 0's apogee: from the charge on, body 0 is only what the charge leaves at the nose (the piece ahead of the parted joint, often the nose cone alone, or the airframe without a payload it let out), and its apogee is not the rocket's. An ejection at an apogee or after it keeps that apogee. */
  apogee: Apogee | null;
  /** Where each separated body landed, in body order; a body that didn't land is left out. */
  body_landings: Landing[];
  /** Each separated body's own opening shock, m/s², in body order: the largest specific force under that body's own devices over its whole flight as a point mass. That is the drag of its open devices over its mass, `½ ρ v² (C_D S) / m` (`ρ` the air's density, `v` the body's airspeed, `C_D S` its open devices' drag area, `m` its mass; `BodyStep::specific_force_enu_m_s2`), found inside its steps as the flight's is. The mass is the body's at that instant. A body that lets a piece go at an ejection keeps its number (`crate::BodyFlight::body`), so its figure is the largest from before the piece left or after, each over the mass it then had. Body 0's can therefore be larger than the flight's (`Self::max_descent_acceleration_m_s2`), which stops counting body 0 at such an ejection. A tumble (`crate::DeviceDrag::tumbling_stages`) is a device like any other. A part that tumbles from a fast split has the tumble's drag there, which can be above its canopy's opening later; that drag is far outside the tumble's fit, so it is no bound either way. A canopy that opens after such a tumble likely reads low: the tumble slows the part more than a real booster slows (`docs/physics/recovery.md`). A body that never had a device of its own open has no entry, and what a body's devices did while it was still part of the stack is the flight's, not here. Empty when nothing came apart, and in a summary written before this field was. */
  body_max_descent_acceleration_m_s2: BodyPeak[];
  /** Where the flight itself landed: the stack, or after a powered separation the sustainer. */
  landing: Landing | null;
  /** The motors lit after the flight's apogee, in the order they lit ([#1236](https://github.com/nrdptel/fusionspace-eridanus/issues/1236)). Empty when none did, and in a summary written before this field was. */
  late_ignitions: LateIgnition[];
  /** The center of mass's height above the launch site as the rocket stood at launch, m. `None` for a flight started in the air (`Simulation::run_free`). */
  launch_height_m: number | null;
  /** The largest acceleration of the nose tip (the body origin) relative to the launch frame from liftoff until a recovery device opens, m/s²: the boost and the coast, from the equations of motion. */
  max_acceleration_m_s2: Peak | null;
  /** The largest angle of attack from the instant the rocket is first free to turn to `HIGH_ANGLE_GRACE_S` after the rail exit, before apogee, rad. That instant is the start of tip-off (`Phase::TipOff`), or the rail exit with no tip-off, or where the rocket starts from rest on its last guide, as any wind meets it at 90° there. It is the window `Self::max_angle_of_attack_rad` leaves out, where a crosswind turns a rocket just off the rail ([#1538](https://github.com/nrdptel/fusionspace-eridanus/issues/1538)). Every instant counts, whatever the normal force. Taken at each step's start, middle and end, not searched between. A NaN angle is kept, and then nothing replaces it. `None` for a flight that never left a rail (one begun in the air), and in a summary written before this field was. */
  max_angle_of_attack_off_rail_rad: Peak | null;
  /** The largest angle of attack more than `HIGH_ANGLE_GRACE_S` after the rail exit (or the start of a flight begun in the air), until apogee or the first deployment, rad. Only instants where a 15° angle would give a normal force of at least `HIGH_ANGLE_MIN_FORCE_SHARE` of the rocket's weight count: as the path turns over near apogee the angle swings past 15° on an ordinary flight, with too little air to move it ([the envelope flags' decision record][adr-179]). Taken at each step's start, middle and end, not searched between. `None` when no instant counted, and in a summary written before this field was. [adr-179]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0179-the-envelope-flags.md */
  max_angle_of_attack_rad: Peak | null;
  /** The largest airspeed at which a recovery device opened, m/s, with when and where: the speed the opening load follows, as `q = ½ρv²`. When the stack comes apart with nothing left to burn, the devices the part that keeps the nose opens in its own flight count too. Over the ground the speed can be more or less by the wind's. */
  max_deployment_airspeed_m_s: Peak | null;
  /** The largest specific force under the recovery devices, m/s²: the opening shock, the opening load over the mass, `(drag + thrust)/m` (`Sample::specific_force_enu_m_s2`), which follows the inflation model, kept apart from the boost's. Gravity is not in it: with no motor burning, the mass times this is the opening force. Once a canopy reaches its steady fall it reads about 1 g, so it is at least that unless the flight reaches the ground first or comes apart at an ejection (`crate::Ejection`). When the stack comes apart at a separation with nothing left to burn (`Termination::Separated`), the part that keeps the nose, body 0, flies on as a point mass, and the drag of its own devices over its mass counts too (`BodyStep::specific_force_enu_m_s2`), whether they open before the split or after, until an ejection parts it. No other body's load counts: never the part dropped aft at a separation, and no piece from an ejection of the stack or of body 0 on, where body 0 is the ejection's lead piece (a nose cone pushed off is the nose cone alone). Each of those has its own in `Self::body_max_descent_acceleration_m_s2`. */
  max_descent_acceleration_m_s2: Peak | null;
  /** The largest dynamic pressure after liftoff ("max q"), Pa. */
  max_dynamic_pressure_pa: Peak | null;
  /** The highest the center of mass reached from the first motor lit after the apogee to the flight's end, m, found inside steps as a peak is ([#1236](https://github.com/nrdptel/fusionspace-eridanus/issues/1236)). The apogee stays the first peak, where recovery set for apogee fires; a second climb above it shows here. A NaN height is kept, and then nothing replaces it. `None` when no motor lit after the apogee, and in a summary written before this field was. */
  max_height_after_late_ignition_m: Peak | null;
  /** The largest Mach number after liftoff. */
  max_mach: Peak | null;
  /** The largest static pitch-moment slope `C_mα` per radian (`Margin::pitch_moment_slope_per_rad`, `C_mα = −(Σ C_Nα,i x_i − C_Nα x_cg) / d`) over the same span while a motor burns, taken only at instants where the static margin is undefined: above zero, the air turns the rocket away from its path, so it is unstable under power although HPR Sim can give no margin (`EnvelopeFlag::UnstableWithoutMargin`). The margin is undefined where the net normal-force slope is not positive, or is too small against `Σ |C_Nα,i|` for the quotient to mean anything (`MARGIN_CONDITION_LIMIT`); the moment slope stays finite there and still says which way the air turns the rocket. Taken at the start, middle and end of each step where a motor burns, counted as for `min_powered_static_margin_cal`, not searched between. A NaN slope is kept, and then nothing replaces it. `None` when the margin is defined at every such instant, no motor burns in the span, and in a summary written before this field was. */
  max_powered_moment_slope_per_rad: Peak | null;
  /** The largest speed of the center of mass relative to the ground after liftoff, m/s. */
  max_speed_m_s: Peak | null;
  /** The largest static pitch-moment slope `C_mα` per radian over the same span, taken only at instants where the sustainer's static margin is undefined, as `Self::max_powered_moment_slope_per_rad` is under power: above zero, the air turns the sustainer away from its path although HPR Sim can give no margin ([#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670)). A NaN slope is kept, and then nothing replaces it. `None` when the margin is defined at every such instant, no sustainer flies, and in a summary written before this field was. */
  max_sustainer_moment_slope_per_rad: Peak | null;
  /** The smallest flight margin over the same span, calibers, found the same way. RocketPy's `min_stability_margin` takes its least over the whole flight, so it can differ. */
  min_flight_margin_cal: LeastMargin | null;
  /** The smallest flight margin over the same span while a motor burns, calibers, found and counted as `min_powered_static_margin_cal` is. Well past Mach 1 the center of pressure can sit forward of where the static margin has it (from about Mach 1.8 on the guides' rocket). So a sustainer lit fast, its propellant still aboard, can be unstable at its own speed while its static margin stays above zero. Below zero it raises the same flag (`EnvelopeFlag::UnstableUnderPower`). `None` as the static one is. */
  min_powered_flight_margin_cal: LeastMargin | null;
  /** The smallest static margin over the same span while a motor burns, calibers, found the same way: below zero, the rocket is unstable under power (`EnvelopeFlag::UnstableUnderPower`; [#335][i335]). A step counts when the thrust at its middle is positive. Every ignition, thrust-curve knot and burnout ends a step, so a motor's thrust then holds through the step, and a step that ends at a burnout counts up to that instant. A NaN margin at a step's start, middle or end while a motor burns is kept, and then nothing replaces it, so it can't hide the flag; a NaN thrust counts as burning. `None` when no motor burns in the span, the margin is nowhere defined while one does, and in a summary written before this field was. [i335]: https://github.com/nrdptel/fusionspace-eridanus/issues/335 */
  min_powered_static_margin_cal: LeastMargin | null;
  /** The smallest static margin from the rail exit to apogee or the first deployment, calibers, where it is defined, found inside steps as a peak is. After a powered separation the sustainer's margins count its own diameter. On a rocket with one fin set behind another it carries its low end (`LeastMargin::low_end`), as do the five least margins below. */
  min_static_margin_cal: LeastMargin | null;
  /** The least flight margin over the same span, calibers: the sustainer's at the flight's own Mach number, found and kept as `Self::min_sustainer_static_margin_cal` is. Below zero, the sustainer is unstable at that speed ([#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670)). `None` as the static one is. */
  min_sustainer_flight_margin_cal: LeastMargin | null;
  /** The least static margin from the first separation to apogee or the first deployment, calibers: the sustainer's, on its own diameter, found inside steps as `Self::min_static_margin_cal` is. Below zero, the sustainer is unstable after the split ([#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670)). `None` when no powered separation left a sustainer flying before apogee, the margin is nowhere defined then, and in a summary written before this field was. A NaN among a step's start, middle and end is kept, and then nothing replaces it. */
  min_sustainer_static_margin_cal: LeastMargin | null;
  /** The stability on the pad, at the flight's first instant, with every motor loaded and none yet burned: the margin a rule for the pad asks for. As the motors burn, the center of mass moves forward on most rockets, so this margin is below the rail exit's ([#1249](https://github.com/nrdptel/fusionspace-eridanus/issues/1249)). `None` for a flight begun in the air (`Simulation::run_free`), and in a summary written before this field was. */
  pad_stability: Stability | null;
  /** The speed as the last rail guide left the rail, m/s, with its time and height. */
  rail_exit_speed_m_s: Peak | null;
  /** The stability as the last rail guide left the rail. */
  rail_exit_stability: Stability | null;
  /** Why the flight ended. */
  termination: Termination;
  /** The speed as the guide next ahead of the last one left the rail, m/s, with its time and height: where the last guide holds the rocket alone and it is first free to turn (`crate::Guides::tip_off_travel_m`). While the rocket still speeds up along the rail, this is below `Self::rail_exit_speed_m_s`, and two competitions' minimums count it: IREC's "effective" rail length ends at "the instant when only one rail button is connected to the rail" (Design, Test, & Evaluation Guide 2026 v1.1, §5.3.2, p. 12), and EuRoC's departure is generally as the last guide ahead of the center of gravity separates (System Requirements Document v1.1, EuRoC-LV-RQT-1100, p. 62), the same instant with two guides. With three, two of them behind the center of gravity, EuRoC's comes earlier, as the first leaves, and this speed reads high for it. Where that guide starts above a short rail's top, it is liftoff's, a few millimeters a second: the center of mass slides forward in the rocket as propellant burns. It is `None` with fewer than two guides at different stations, with tip-off turned off (`Simulation::without_tip_off`), for a rocket that never reached that point, and in a summary written before this field was. */
  tip_off_speed_m_s: Peak | null;
};

/** A flown flight, as the app shows it. */
export type Flown = {
  /** What a caliber of the margins is, where it isn't the widest body's diameter. The app shows it beside the margin: a smaller one reads every margin larger. */
  caliber: Caliber | null;
  /** Where it started from. */
  launch: Launch;
  /** Why the margins on the pad, off the rail and in flight may read high, a reason each, from the report's own low ends and cautions. The app shows them beside the margins, for the same reason. */
  margin_reads_high: string[];
  /** Why the apogee gets no ranges, where it gets none. */
  no_ranges: string | null;
  /** What the file's own simulations start from instead, where that differs. The app gives it above the figures it changes. */
  own_launch: OwnLaunch | null;
  /** Whether the apogee is a prediction at all. It isn't for a rocket unstable under power, and then the app shows no number in its place. */
  predicts: boolean;
  /** Why the speed off the rail is at most what the report gives, where the engine takes the rocket to leave the rail later than it does. The app shows it beside the speed: a number that errs on the side that flatters never stands without its limit. */
  rail_speed_at_most: string | null;
  /** Why the ranges may be too narrow for a rocket of several stages, or with motors in several mounts, as `hpr sim` says beside them (`hpr::ranges::drawn_apart`). */
  ranges_apart: string | null;
  /** What it did, and where its figures deserve less trust. */
  report: FlightReport;
  /** Whether the top speed came in a fall from apogee with nothing open yet, where the flight is no prediction. The app says so beside it, as `hpr sim` does. */
  top_speed_in_fall: boolean;
};

/** Where something landed: the center of mass as it reached the launch site's ellipsoidal height. **Under a canopy, which way these err.** A canopy flies one `C_D0` at every speed: the design's own, or the middle of Knacke's range for its type (`crate::CanopyType::drag_coefficient`), at neither end of it. By his curves against speed, a flat circular main on lines about as long as the canopy is wide comes down 3.5% to 12% longer than that default gives, and drifts that much farther. On lines 0.6 as long its landing energy reads 3.5% to 14% low. Each is the side that flatters (`docs/physics/recovery.md`, "Which way one drag coefficient errs"; #741). */
export type Landing = {
  /** Which separated body (`crate::BodyFlight::body`), or `None` for the flight itself: the stack, or after a powered separation the sustainer. */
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
};

/** A motor lit after the flight's apogee ([#1236](https://github.com/nrdptel/fusionspace-eridanus/issues/1236)): by a sustainer's delay that runs past it, an ignition time set after it, or a stage set to light late. */
export type LateIgnition = {
  /** How long after the apogee it lit, s. */
  after_apogee_s: number;
  /** Which motor, numbered as `EventKind::Ignition` numbers it. */
  motor: number;
  /** When it lit, s after launch. */
  time_s: number;
};

/** Where a flight starts from. Left alone it is `hpr sim`'s own launch, so the app and the command line give one answer for one file. */
export type Launch = {
  /** The site's height above sea level, m. */
  elevation_m: number;
  /** Where the rail leans, degrees clockwise from true north. */
  heading_deg: number;
  /** The rail's angle above the horizon, degrees. */
  inclination_deg: number;
  /** The site's latitude, degrees north. */
  latitude_deg: number;
  /** The site's longitude, degrees east. */
  longitude_deg: number;
  /** The rail's length, m. */
  rail_length_m: number;
  /** Where the wind blows from, degrees clockwise from true north. */
  wind_from_deg: number;
  /** The wind's speed, m/s, the same at every height. */
  wind_speed_m_s: number;
};

/** The least of a margin's low end over part of a flight (`LeastMargin::low_end`). */
export type LeastLowEnd = {
  /** The center of mass's height above the launch site then, m. */
  height_above_ground_m: number;
  /** When it came, s after launch. */
  time_s: number;
  /** The least low end, calibers; never above the least margin it stands beside. `None` when at some instant no margin could be given at the low end (`LowEnd::margin_cal`): the first such instant is then the one named. */
  value: number | null;
};

/** The least of a margin over part of a flight, with where and when it came, and the least of its low end beside it. */
export type LeastMargin = {
  /** The center of mass's height above the launch site then, m. */
  height_above_ground_m: number;
  /** The least of the margin's low end (`Margin::low_end`) over the same span, found the same way: read it first. Where no fin set flies behind another, as on a sustainer once its booster has dropped, the margin is its own low end. `None` when none does anywhere in the span, and in a summary written before this field was. */
  low_end: LeastLowEnd | null;
  /** When it came, s after launch. */
  time_s: number;
  /** The least margin, calibers, each fin set counted as if it flew alone. */
  value: number;
};

/** The low end of a margin: the same flow, with each fin set that flies behind another at a low share of its own lift, set from two tunnel tests and theory (`hpr_aero::fins_in_line`), where that lowers the margin. A set behind another flies in its downwash, so it lifts less than it does alone. The margin itself counts it as if alone, and so reads high ([#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730)). On every tandem model the shares come from, the measured margin lies between the two. Those are few, so this is a low end and not a bound. */
export type LowEnd = {
  /** The center of pressure then, m aft of the nose tip; `None` when the margin is. */
  cp_station_m: number | null;
  /** The margin's low end, calibers, never above the margin. `None` where no margin can be given with the rear sets' lift cut so, as `Margin::margin_cal` is. */
  margin_cal: number | null;
  /** The rocket's normal-force slope `C_Nα` with the rear sets' lift cut so, per radian. */
  normal_force_slope_per_rad: number;
  /** The pitch-moment slope about the center of mass then, per radian (`Margin::pitch_moment_slope_per_rad`). Negative restores. */
  pitch_moment_slope_per_rad: number;
  /** The direction the air crosses the rocket, rad (`Margin::roll_rad`): for `weakest_margin`, the low end's own weakest plane's. */
  roll_rad: number;
};

/** The stability margin of one flow. */
export type Margin = {
  /** The total angle of attack, rad. */
  angle_of_attack_rad: number;
  /** The center of pressure, m aft of the nose tip; `None` when the margin is. */
  cp_station_m: number | null;
  /** The margin's low end, for a rocket with one fin set behind another: read it first, as the margin below counts each set as if it flew alone and so reads high ([#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730)). `None` for any other rocket, with a normal-force table, and in a record written before this field was. */
  low_end: LowEnd | null;
  /** The Mach number. */
  mach: number;
  /** The margin `(x_cp − x_cg) / d`, calibers: positive with the center of pressure aft of the center of mass. `None` when the net slope is not positive or is below `Σ |C_Nα,i| / MARGIN_CONDITION_LIMIT`, where the quotient would be noise. */
  margin_cal: number | null;
  /** The rocket's normal-force slope `C_Nα` on the reference area, per radian (at an angle of attack, the secant `C_N/α`, `hpr_aero::NormalForce::slope_per_rad`). */
  normal_force_slope_per_rad: number;
  /** The pitch-moment slope about the center of mass on the reference area and diameter, per radian: `C_mα = −(Σ C_Nα,i x_i − C_Nα x_cg) / d`, stations `x` aft of the nose tip, from `hpr_aero::NormalForce::moment_slope_m`. Negative restores. It is finite when the margin is not, and with a margin it is `−C_Nα · margin`. */
  pitch_moment_slope_per_rad: number;
  /** The direction the air crosses the rocket, rad from `x_B` toward `y_B` (`hpr_aero::Flow::roll_rad`): for `weakest_margin`, its weakest plane's. */
  roll_rad: number;
  /** `Σ |C_Nα,i|` over the components, per radian: the scale against which the net slope is judged (`MARGIN_CONDITION_LIMIT`). With a normal-force table it is the table's own slope's magnitude. */
  slope_magnitude_sum_per_rad: number;
};

/** How much a `FileNote` matters. */
export type NoteKind = "skipped" | "dropped" | "unusual";

/** What the app shows of a file as soon as it is read, before anything flies. */
export type Opened = {
  /** Its motor configurations, in the file's order. */
  choices: Choice[];
  /** The file's name, without its folder. */
  file_name: string;
  /** The configuration to show first, by its id: the file's own choice, else the first that flies, else the first. `None` for a design with no motor. */
  first: string | null;
  /** The format it was read as. */
  format: FileFormat;
  /** The design's own name, or the file's where it has none. */
  name: string;
  /** What the reader left out or found unusual, in the file's order. */
  notes: FileNote[];
};

/** What the file's own simulations set and this flight doesn't fly. The app flies its own launch, and a shorter rail, a lean, a higher site or a wind each change what it shows: so it names them. Each list holds every value the file stores, in its order, and is empty where all of them are this flight's. They are compared as finely as `hpr sim` prints them. Which way a rod leans or a wind blows isn't here: this flight's rail stands upright in calm air until the flight screen. */
export type OwnLaunch = {
  /** Its sites' heights above sea level, m. */
  elevation_m: number[];
  /** How far its rods lean from upright, degrees. */
  rod_lean_deg: number[];
  /** Its rods' lengths, m. */
  rod_length_m: number[];
  /** Its winds, m/s: the strongest, for one given height by height. */
  wind_speed_m_s: number[];
};

/** A peak over the flight, with where and when it came. */
export type Peak = {
  /** The center of mass's height above the launch site then, m. */
  height_above_ground_m: number;
  /** When it came, s after launch. */
  time_s: number;
  /** The peak value, in the quantity's own unit. */
  value: number;
};

/** Where one copy of a part sits. */
export type Place = {
  /** How far aft of the first of a row it sits, m: 0 for anything but a row of lugs or buttons. */
  aft_m: number;
  /** How far its axis is from the rocket's, `[x, y]`, m. */
  offset_m: [number, number];
  /** How far it is turned, rad. */
  roll_rad: number;
};

/** A round post standing straight out from a body. */
export type Post = {
  /** Its angle around the body, rad. */
  angle_rad: number;
  /** Its diameter, m. */
  diameter_m: number;
  /** From the body's axis to its foot, m. */
  foot_m: number;
  /** From its foot to its top, m. */
  height_m: number;
  /** Its middle's station, m. */
  station_m: number;
};

/** Why something couldn't be done, in the three parts every message of the app has: what happened, why, and what to do about it. */
export type Problem = {
  /** What to do about it. */
  fix: string;
  /** What happened, naming the file or the thing as the user knows it. */
  what: string;
  /** Why, in the engine's words. */
  why: string;
};

/** A fact's value and what it measures. */
export type Quantity = {
  is: "length";
  value: number;
} | {
  is: "mass";
  value: number;
} | {
  is: "angle";
  value: number;
} | {
  is: "density";
  value: number;
} | {
  is: "areal_density";
  value: number;
} | {
  is: "line_density";
  value: number;
} | {
  is: "count";
  value: number;
} | {
  is: "text";
  value: string;
};

/** A known issue the ranges meet, in words to show beside them. */
export type RangeCaution = {
  /** The issue's number on GitHub. */
  issue: number;
  /** What it means for the ranges, starting `issue #<number>: `. */
  message: string;
};

/** One event of a flight. */
export type ReportEvent = {
  /** The center of gravity's position east, north and up of the site, m. */
  cg_enu_m: [number, number, number];
  /** The center of gravity's velocity east, north and up, m/s. */
  cg_velocity_enu_m_s: [number, number, number];
  /** The center of gravity's height above the launch site, m. */
  height_above_ground_m: number;
  /** The parachute it is about, by its place in the list, from 0, or the motor. Motors are counted as they fly, each tube of a cluster one, as `summary.late_ignitions` counts them. */
  index: number | null;
  /** What happened: `liftoff`, `rail_exit`, `burnout`, `apogee`, `trigger`, `deployment`, `release`, `ignition`, `ground_hit` and others. */
  kind: string;
  /** When, s after launch. */
  time_s: number;
};

/** One reason a flight's figures deserve less trust. */
export type ReportWarning = {
  /** The number of the known issue on GitHub, for an `issue`. */
  issue?: number | null;
  /** Where it comes from. */
  kind: WarningKind;
  /** What it says, a sentence or more. */
  message: string;
  /** The ids of the design's parts it is about, where it is about some. */
  parts?: string[];
};

/** What to draw for a part. */
export type Shape = {
  is: "nothing";
} | Turned & {
  is: "turned";
} | FinDrawing & {
  is: "fins";
} | Post & {
  is: "post";
};

/** The rocket's stability at one instant. */
export type Stability = {
  /** The center of mass, m aft of the nose tip. */
  cg_station_m: number;
  /** The dynamic pressure then, Pa: how hard the air presses on the margin's moment. */
  dynamic_pressure_pa: number;
  /** The flight margin: the air along the axis at the flight's Mach number, with the center of mass of this instant (RocketPy's `stability_margin`), in the rocket's weakest plane (`weakest_margin`). The angle of attack is left out: near apogee it swings toward 90° as the rocket slows and tips over, and a least margin that followed it would land wherever large angles stopped being counted. */
  flight_margin: Margin;
  /** The center of mass's height above the launch site then, m. */
  height_above_ground_m: number;
  /** The reference diameter `d` the margins are counted in, m (the sustainer's after a powered separation). */
  reference_diameter_m: number;
  /** The static margin: the air along the axis at `STATIC_MARGIN_MACH`, with the center of mass of this instant (RocketPy's `static_margin`), in the rocket's weakest plane (`weakest_margin`). */
  static_margin: Margin;
  /** When, s after launch. */
  time_s: number;
};

/** Why a flight ended ([Loft lesson L25][l25]: every way of stopping is named). [l25]: https://hpr.fusionspace.co/decisions-and-roadmap.html#l25 */
export type Termination = "ground_hit" | "no_liftoff" | "stalled_on_rail" | "time_cap" | "step_limit" | "separated";

/** A body turned about its own axis: a nose cone, a tube, a ring, a packed parachute, a motor. */
export type Turned = {
  /** Its outline as `[station, radius]`, fore to aft, m. */
  profile_m: ([number, number])[];
};

/** Where a warning comes from. */
export type WarningKind = "envelope" | "issue" | "design" | "recovery" | "launch";
