//! Warnings for known errors in HPR Sim's drag, each by its issue number: where a flight's speed and
//! its design's shape meet the condition under which a number is known to read wrong
//! ([ADR-163 §4][adr-163], [ADR-180][adr-180]).
//!
//! Drag that reads high makes three numbers flatter than they are: the apogee reads low against
//! a waiver's ceiling; the top speed reads low, so the flutter margin and the largest dynamic
//! pressure look better; the drift reads small. Each warning names them. Drag that reads low
//! flatters one number: the real rocket tops out sooner than the simulated one, so a charge on a
//! fixed delay that fires soon after apogee meets it falling faster than the printed deployment
//! speed ([M10.2b2's sort][sort] §2). Each of [the warnings ADR-422 added or extended][adr-422]
//! whose drag may read low names that too. Every flight still flies; a warning only says which numbers to trust less,
//! and which way they lean.
//! A flight flown on a drag of its own (a table or a model in place of HPR Sim's) meets none of
//! these.
//!
//! | issue | the error | the condition |
//! |---|---|---|
//! | [#67][i67] | the closed-form cone's pressure drag reads high, transonic; its warning also names [#1828][i1828], the same closed form on a tangent ogive, 0.006 where the handbook has 0 at Mach 0.7, about 9 times the handbook at 0.9, 3 times at 1 and twice at 1.1 | a nose or a shoulder of some length whose shape takes it ([`takes_cone_formula`]), past Mach 0.7 |
//! | [#68][i68] | base drag reads high from Mach 0.6 to 1.2, low from 1.5 and against one body by 1.28; its warning also names [#1812][i1812], measured bases with no sting 0.024 to 0.101 under the rule from Mach 0.6 to 0.9, and past Mach 0.8 [#635][i635], a measured rocket's whole drag, worked by hand from HPR Sim's formulas, 19% to 38% high from Mach 0.8 to 1.2, and [#709][i709], which would size what that does to the apogee | every rocket, past Mach 0.6 |
//! | [#70][i70] | a sharp fin section's drag reads high, supersonic; its warning also names [#1826][i1826], a beveled fin drawn square or rounded | a fin set of any section, past Mach 1 |
//! | [#72][i72] | a steep boattail's drag reads high, from its transonic rise; its warning also names [#1827][i1827], the rise from Mach 0.8 | a boattail steeper than 10°, past Mach 0.8 |
//! | [#222][i222] | supersonic pressure drag about twice OpenRocket 24.12's in all on the one flight compared; on a 3:1 tangent ogive most of the gap is HPR Sim's at Mach 1 and 1.1 and OpenRocket's confirmed defect from Mach 1.3, and HPR Sim reads high at Mach 1.5 | an `Ogive` nose or an `Airfoil` fin set, past Mach 1 |
//! | [#73][i73] | a boattail's drag by Niskanen's subsonic rule, up to +41.7% on a measured 16° one and 83% to 92% low on 10° ones | a boattail steeper than 9.46° ([`SUBSONIC_BOATTAIL_RULE_RAD`]), any flight |
//! | [#18][i18] | skin friction taken as fully turbulent reads high on a surface smooth enough for a laminar run; its warning also names [#585][i585], the finish drawn rougher than most hobby finishes, and [#782][i782], a bare print rougher than drawn | every flight ([`friction_issue_warnings`]) |
//! | [#858][i858] | a fin's edges by Niskanen's rules: square and round leading edges read high, a square trailing edge low; its warning names [#614][i614], which sizes them against real flights | a fin or tube fin set, any flight |
//! | [#1984][i1984] | the fin-body junction left out reads low on fins thicker than about 7% of their root chord, where Hoerner's term turns unfavorable | a fin set thicker than [`THICK_FIN_JUNCTION_RATIO`] of its root chord, any flight |
//! | [#69][i69] | the fin-body junction left out, and fin friction on the rocket's length, not the fin's chord ([#484][i484]): high below Mach 0.8, low near Mach 1 and above | a fin or tube fin set, any flight; the low side past Mach 0.8 ([`FIN_JUNCTION_HIGH_TOP_MACH`]) |
//! | [#1514][i1514] | a square trailing edge's base drag, `0.25/M`, reads low against two-dimensional bases; its warning names [#622][i622], which would size it on a whole rocket's drag | a square-edged fin set, past Mach 1 |
//! | [#870][i870] | a rail button's screw head has no drag, so the drag reads low | a rail button with a screw head above zero, any flight |
//! | [#864][i864] | a drawn step in radius takes a flat face's or a base's drag, far more than a step inside the boundary layer measures | a step up between body parts, or a step down shorter than the layer ([`boundary_layer_thickness_m`]), any flight ([`layout_issue_warnings`]) |
//! | [#1572][i1572] | below Mach 0.8 the base behind a boattail keeps `d_B/d₁` of a flat base's drag, set on one missile's flight and no hobby rocket's | a base the boattail rule relieves, on any vehicle the flight flies ([`boattail_base_issue_warnings`]) |
//! | [#706][i706] | an ogive's supersonic pressure drag is its equivalent cone's: high against measured tangent ogives to Mach 1.98, within its uncertainty past it on a 3:1 nose; its warning names [#616][i616], which would score it | an `Ogive` nose or a widening `Ogive` transition of some length, past Mach 1; the low side past [`OGIVE_WAVE_DRAG_LOW_MACH`] |
//! | [#913][i913] | below Mach 1 Fleeman's base rule reads low below Mach 0.5 and high past it against a full-scale flat base; its warning names [#633][i633] and [#667][i667], the motor case taken off the base while a motor burns, low against tests with a jet and high against two powered flights from Mach 0.8 to 1.8 | every flight ([`base_rule_issue_warnings`]); the high side past [`BASE_RULE_HIGH_MACH`] |
//! | [#1513][i1513] | the Basic Finner's zero-lift drag, its wedge fins' drag from published figures, reads 10.1% high at Mach 1.077 and 16.5% to 21.3% low from 1.832 to 3.147 against its free flights, cause not found; its warning names [#678][i678], HPR Sim under RASAero II's Calisto past Mach 1 | every rocket, past Mach 1; the low side past [`FINNED_DRAG_HIGH_TOP_MACH`], or #678's where it isn't |
//! | [#228][i228] | tube fins' drag: five flights without drag inserts of a near twin of OpenRocket's *Tube fin rocket* put its drag coefficient near 2.5 against HPR Sim's 1.65 on OpenRocket's, so it may read low; its warning names [#767][i767], each tube's flow taken as unchoked up to Mach 0.8 whatever its length | a tube fin set, any flight |
//!
//! Others warn where the margin reads high ([`stability_issue_warnings`],
//! [`layout_stability_issue_warnings`]):
//! a forward-swept fin past Mach 1 ([#64][i64]), fin sets sharing a station ([#325][i325]), any
//! two fin or tube fin sets on one body but fin sets side by side on one stage, as a two-stage
//! stack's fins one behind the other or two tube fin sets beside each other, at any speed
//! ([#730][i730]), a
//! freeform fin set at any speed ([#326][i326], [ADR-190][adr-190]), two of the
//! supersonic switches (#87, #121), #172 on every flight ([ADR-189][adr-189]), and the
//! center of pressure on every flight with a margin from Mach 0.6 ([#1290][i1290]) and past
//! Mach 0.8 ([#1198][i1198]). #1198's warning names three comparisons of the normal force
//! through Mach 1 not yet made in full ([#618][i618], [#619][i619], [#710][i710]) and a gap read
//! by eye ([#1346][i1346]). The third switch, #120, warns where the margin can read high or
//! low: high on the tests' rockets with fins a caliber in span, either way with smaller fins or
//! none. So does [#679][i679], on every tube fin set at any speed: no measurement of a tube fin's
//! normal force was found, and one weak one of its center of pressure. Its warning names [#228][i228]'s center of pressure,
//! [#234][i234], the body's interference left out, and [#767][i767].
//!
//! Three more warn where a part flies on its own after a separation, with only its devices' drag
//! ([`separated_part_issue_warnings`]): a booster ([#179][i179]), and a part that starts with
//! nothing open ([#354][i354]); and, with #179, that no log has checked a dropped part's flight
//! ([#666][i666]). One more warns where a charge pushes a piece off a body with no attitude of its
//! own, so the push's direction is assumed ([#673][i673], [`ejection_issue_warnings`]). They read
//! the flight's bodies, not its drag, so a flight on a drag of its own meets them too
//! ([ADR-432][adr-432] added #666 and #673).
//!
//! Six more bear on the descent and the motor, and a flight on a drag of its own meets them too
//! ([`recovery_issue_warnings`], [`fit_issue_warnings`], [`stand_pressure_issue_warnings`],
//! [ADR-431][adr-431], [ADR-432][adr-432]). The first five's signs depend on the case, so each
//! message gives both; #2073's is one way unless a stand sat in air denser than sea level's:
//!
//! | issue | the error | the condition |
//! |---|---|---|
//! | [#741][i741] | a parachute flies one drag coefficient at every speed; Knacke's curves put a small canopy's higher at a main's speeds, lower on short lines | a canopy, or a drag area given directly, opens |
//! | [#756][i756] | the airframe's own drag under an open device is left out, so the descent time and drift read short | any device but a tumble opens |
//! | [#1038][i1038] | the opening shock, at once or over a filling time, checked against no measured hobby opening: low on four of six public 500 Hz logs of mains, high on two load-cell flights | any device but a tumble opens |
//! | [#1165][i1165] | neither streamer correlation takes pleats, which slow a streamer's fall; a rolled one falls faster than the default predicts | a streamer opens |
//! | [#1264][i1264] | a streamer flown past the ranges its correlation was fitted over, or a motor's curve flown as measured at every air pressure | a streamer that opens past one of its correlation's ranges ([`StreamerPastFit`]), or a motor that burns with no nozzle, or no test-stand pressure, given ([`motor_curve_as_measured`]) |
//! | [#2073][i2073] | a motor's thrust corrected from a test stand taken to be at standard sea-level pressure, which no motor file records: a stand above sea level makes the thrust and the rail-exit speed read high | a motor that burns with a nozzle whose test-stand pressure is [`hpr_motor::motor::STANDARD_SEA_LEVEL_PRESSURE_PA`], as every `.ork` motor with a nozzle exit is ([`assumed_stand_pressure`]) |
//!
//! Six more have signs that depend on the case, flattering on some flights and not on others
//! ([ADR-188 §2][adr-188], [ADR-201][adr-201]), and warn whatever the rocket's drag. They bear on
//! the flight's path, the apogee and the drift, rather than on the drag or the margin
//! ([`IssueKind::Flight`]):
//!
//! | issue | the error | the condition |
//! |---|---|---|
//! | [#219][i219] | HPR Sim flies the moment the thrust makes about a center of gravity off the axis; OpenRocket doesn't, and no reference sizes it | the center of gravity more than [`OFF_AXIS_CG_LIMIT_M`] off the axis at launch, at a motor's ignition or burnout, at a separation, or fully burnt, on the stack or a sustainer ([`center_of_gravity_issue_warnings`]) |
//! | [#213][i213] | a single pod's drag and normal force act on the axis, so their trim and roll are left out | a pod set of one pod off the axis that holds a part ([`pod_issue_warnings`]) |
//! | [#106][i106] | a body part's pitch and yaw damping is sampled away from its own center of pressure | the shock-expansion join, past its start on the stack or on a sustainer, each by its own join and its own top speed ([`body_station_issue_warnings`]) |
//! | [#8][i8] | a near-calm wind level's direction still swings the interpolated direction | a tabulated level at or below [`NEAR_CALM_WIND_M_S`] turning against its neighbor, inside the flight's heights ([`wind_issue_warnings`]) |
//! | [#1424][i1424] | a stage weighed as one body at its stated center has an inertia across the axis that OpenRocket's sum of its parts doesn't give, and neither is measured | a stage on the axis whose override states its mass or its center and leaves its parts in place, with no inertia stated ([`stage_inertia_issue_warnings`]) |
//! | [#1432][i1432] | the same for a parallel stage, whose boosters OpenRocket counts twice under a mass that covers them | a parallel stage whose override states its mass or its center and leaves its parts in place, with no inertia stated ([`stage_inertia_issue_warnings`]) |
//!
//! One more, [#1019][i1019], bears on the top Mach number itself, which every Mach edge here and
//! the envelope's bands read: it read up to [`TOP_MACH_LOW_PERCENT`]% below RocketPy's on the
//! flights both fly on the same inputs, cause not found. It warns on every flight, whatever its
//! drag ([`top_mach_issue_warnings`]), so a flight just under an edge reads as maybe past it.
//!
//! One more bears on the rail-exit speed and reads it high, the side that flatters a minimum-speed
//! check. It warns at any speed, whatever the drag, on a flight that leaves the rail
//! ([`rail_issue_warnings`], [ADR-440][adr-440]):
//!
//! | issue | the error | the condition |
//! |---|---|---|
//! | [#1201][i1201] | with no guides the rail exit is taken where the aft end passes the rail's top, as from a tower, the longest travel the rail allows | a design with no rail button or launch lug |
//!
//! Three more bear on the flight's path at any speed, whatever the drag ([ADR-442][adr-442]):
//!
//! | issue | the error | the condition |
//! |---|---|---|
//! | [#1236][i1236] | the apogee is the first peak, so a climb after a late ignition isn't in it | a motor lit after the apogee ([`late_ignition_issue_warnings`]) |
//! | [#670][i670] | no logged flight checks an unstable sustainer, and HPR Sim's flights of one off a rod and off a rail differ, untraced | a static margin, or the margin at the flight's own Mach number, below zero after the first separation, or a pitch-moment slope above zero where it has no static one ([`sustainer_issue_warnings`]) |
//! | [#1538][i1538] | HPR Sim's normal force at a steep angle is 1.23 to 2.71 times RocketPy's, and nothing measured on a whole rocket says which is nearer | an angle of attack past [`OFF_RAIL_ANGLE_RAD`] in the tip-off or the first second off the rail ([`off_rail_issue_warnings`]) |
//!
//! Two more bear on the weather a flight is flown in, at any speed, whatever the drag
//! ([`weather_issue_warnings`], [ADR-443][adr-443]):
//!
//! | issue | the error | the condition |
//! |---|---|---|
//! | [#595][i595] | a profile with no humidity is flown dry, denser than a humid day's air, so the apogee reads low | air from a profile whose levels give no humidity ([`hpr_atmos::Atmosphere::table_without_humidity`]), as ERA5's do |
//! | [#890][i890] | a wind table holds its lowest level's wind below it and runs in straight lines between its levels, where the real wind near the ground curves; no power or log law joins it | a wind from a table ([`hpr_atmos::Wind::table_heights_msl_m`]) that isn't calm |
//!
//! Nine more came from the issues sorted after the flattering-side record. Each holds whatever
//! the drag but #2127, #2139 and #2140, which are HPR Sim's normal force's, and the message says
//! which way its number errs:
//!
//! | issue | the error | the condition |
//! |---|---|---|
//! | [#2137](https://github.com/nrdptel/fusionspace-eridanus/issues/2137) | the pitch damping reads low against finned test bodies; past Mach 1 its warning names [#2136](https://github.com/nrdptel/fusionspace-eridanus/issues/2136), where the measured sets disagree | past [`PITCH_DAMPING_LOW_MACH`] ([`pitch_damping_issue_warnings`]) |
//! | [#2134](https://github.com/nrdptel/fusionspace-eridanus/issues/2134) | a built rocket's center of gravity off its axis is left out, so the drift reads too near nominal | a flight that leaves the rail ([`launch_issue_warnings`]) |
//! | [#2135](https://github.com/nrdptel/fusionspace-eridanus/issues/2135) | guide play and launcher motion are left out, so a tilted rail's turn reads low | a flight that leaves a tilted rail ([`launch_issue_warnings`]) |
//! | [#2133](https://github.com/nrdptel/fusionspace-eridanus/issues/2133) | a drogue beside an open main adds its whole drag, so the descent rate reads low | a device still attached when a later one on its body opens ([`recovery_issue_warnings`]) |
//! | [#1813](https://github.com/nrdptel/fusionspace-eridanus/issues/1813) | a motor's delay is timed from its curve's last point, not NFPA 1125's 5%-of-peak burn end | a charge fired on a motor's delay ([`delay_clock_issue_warnings`]) |
//! | [#2124](https://github.com/nrdptel/fusionspace-eridanus/issues/2124) | a motor lit falling with no apogee before it isn't counted as late, and the starting height is in no top | a flight begun in the air on its way down ([`late_ignition_issue_warnings`]) |
//! | [#2127](https://github.com/nrdptel/fusionspace-eridanus/issues/2127) | a flare the method doesn't take, or takes and stops at with a part that lifts behind it, puts the whole body on slender-body theory, the margin high | that switch, past [`SUPERSONIC_SWITCH_MACH`] ([`stability_issue_warnings`]) |
//! | [#2139](https://github.com/nrdptel/fusionspace-eridanus/issues/2139) | the march's center of pressure reads aft on measured cone-cylinders, the margin high | a vehicle marched past its join and [`MARCHED_CP_MACH`] ([`supersonic_body_issue_warnings`]) |
//! | [#2140](https://github.com/nrdptel/fusionspace-eridanus/issues/2140) | the cone tables overstate a tip's normal-force slope near its sonic angle | a pointed tip within [`NEAR_SONIC_CONE_RAD`] of its sonic angle past its join ([`supersonic_body_issue_warnings`]) |
//!
//! One more was opened after that sort, and is HPR Sim's normal force's too:
//! [#2169](https://github.com/nrdptel/fusionspace-eridanus/issues/2169), a body shape the
//! supersonic method has no rule for, such as a widening transition leading the body, which puts
//! the whole body on slender-body theory, the margin high with fins; it warns on that switch past
//! [`SUPERSONIC_SWITCH_MACH`] ([`stability_issue_warnings`]).
//!
//! Three messages name another issue on their own's condition: #1033's
//! [#2138](https://github.com/nrdptel/fusionspace-eridanus/issues/2138), the roll model's spin
//! and damping against a lattice; #1348's
//! [#2080](https://github.com/nrdptel/fusionspace-eridanus/issues/2080), the tip-cone rule's
//! share of the damping's excess; and #1424's
//! [#2078](https://github.com/nrdptel/fusionspace-eridanus/issues/2078), a covering mass with a
//! motor aboard that no probe has measured.
//!
//! Each Mach edge is exclusive, as the envelope's are ([`crate::envelope`]): a flight whose top
//! Mach number is exactly at an edge raises nothing, and a NaN top Mach number raises every
//! warning whose shape the design has, so a broken number can't hide one.
//!
//! [adr-163]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0163-the-second-pass-products-and-priorities.md
//! [adr-180]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0180-the-drag-issue-warnings.md
//! [adr-442]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0442-m10-2b31-the-flights-path.md
//! [i670]: https://github.com/nrdptel/fusionspace-eridanus/issues/670
//! [i1236]: https://github.com/nrdptel/fusionspace-eridanus/issues/1236
//! [i1538]: https://github.com/nrdptel/fusionspace-eridanus/issues/1538
//! [i595]: https://github.com/nrdptel/fusionspace-eridanus/issues/595
//! [i890]: https://github.com/nrdptel/fusionspace-eridanus/issues/890
//! [adr-443]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0443-m10-2b32-the-weather.md
//! [sort]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/flattering-side-sort.md
//! [adr-422]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0422-m10-2b13-the-subsonic-drag-warnings.md
//! [i67]: https://github.com/nrdptel/fusionspace-eridanus/issues/67
//! [i68]: https://github.com/nrdptel/fusionspace-eridanus/issues/68
//! [i70]: https://github.com/nrdptel/fusionspace-eridanus/issues/70
//! [i72]: https://github.com/nrdptel/fusionspace-eridanus/issues/72
//! [i222]: https://github.com/nrdptel/fusionspace-eridanus/issues/222
//! [i64]: https://github.com/nrdptel/fusionspace-eridanus/issues/64
//! [i73]: https://github.com/nrdptel/fusionspace-eridanus/issues/73
//! [i325]: https://github.com/nrdptel/fusionspace-eridanus/issues/325
//! [i18]: https://github.com/nrdptel/fusionspace-eridanus/issues/18
//! [i585]: https://github.com/nrdptel/fusionspace-eridanus/issues/585
//! [i782]: https://github.com/nrdptel/fusionspace-eridanus/issues/782
//! [i858]: https://github.com/nrdptel/fusionspace-eridanus/issues/858
//! [i614]: https://github.com/nrdptel/fusionspace-eridanus/issues/614
//! [i69]: https://github.com/nrdptel/fusionspace-eridanus/issues/69
//! [i1812]: https://github.com/nrdptel/fusionspace-eridanus/issues/1812
//! [i1826]: https://github.com/nrdptel/fusionspace-eridanus/issues/1826
//! [i1827]: https://github.com/nrdptel/fusionspace-eridanus/issues/1827
//! [i1828]: https://github.com/nrdptel/fusionspace-eridanus/issues/1828
//! [i1984]: https://github.com/nrdptel/fusionspace-eridanus/issues/1984
//! [i484]: https://github.com/nrdptel/fusionspace-eridanus/issues/484
//! [i1514]: https://github.com/nrdptel/fusionspace-eridanus/issues/1514
//! [i870]: https://github.com/nrdptel/fusionspace-eridanus/issues/870
//! [i864]: https://github.com/nrdptel/fusionspace-eridanus/issues/864
//! [i1572]: https://github.com/nrdptel/fusionspace-eridanus/issues/1572
//! [i635]: https://github.com/nrdptel/fusionspace-eridanus/issues/635
//! [i709]: https://github.com/nrdptel/fusionspace-eridanus/issues/709
//! [i622]: https://github.com/nrdptel/fusionspace-eridanus/issues/622
//! [i706]: https://github.com/nrdptel/fusionspace-eridanus/issues/706
//! [i616]: https://github.com/nrdptel/fusionspace-eridanus/issues/616
//! [i913]: https://github.com/nrdptel/fusionspace-eridanus/issues/913
//! [i633]: https://github.com/nrdptel/fusionspace-eridanus/issues/633
//! [i667]: https://github.com/nrdptel/fusionspace-eridanus/issues/667
//! [i1513]: https://github.com/nrdptel/fusionspace-eridanus/issues/1513
//! [i678]: https://github.com/nrdptel/fusionspace-eridanus/issues/678
//! [i1019]: https://github.com/nrdptel/fusionspace-eridanus/issues/1019
//! [i1201]: https://github.com/nrdptel/fusionspace-eridanus/issues/1201
//! [adr-440]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0440-m10-2b18-in-six-and-the-rail-exit-warnings.md
//! [i326]: https://github.com/nrdptel/fusionspace-eridanus/issues/326
//! [i179]: https://github.com/nrdptel/fusionspace-eridanus/issues/179
//! [i354]: https://github.com/nrdptel/fusionspace-eridanus/issues/354
//! [i219]: https://github.com/nrdptel/fusionspace-eridanus/issues/219
//! [i213]: https://github.com/nrdptel/fusionspace-eridanus/issues/213
//! [i106]: https://github.com/nrdptel/fusionspace-eridanus/issues/106
//! [i8]: https://github.com/nrdptel/fusionspace-eridanus/issues/8
//! [i1424]: https://github.com/nrdptel/fusionspace-eridanus/issues/1424
//! [i1432]: https://github.com/nrdptel/fusionspace-eridanus/issues/1432
//! [i1198]: https://github.com/nrdptel/fusionspace-eridanus/issues/1198
//! [i730]: https://github.com/nrdptel/fusionspace-eridanus/issues/730
//! [i618]: https://github.com/nrdptel/fusionspace-eridanus/issues/618
//! [i619]: https://github.com/nrdptel/fusionspace-eridanus/issues/619
//! [i710]: https://github.com/nrdptel/fusionspace-eridanus/issues/710
//! [i1346]: https://github.com/nrdptel/fusionspace-eridanus/issues/1346
//! [i1290]: https://github.com/nrdptel/fusionspace-eridanus/issues/1290
//! [i228]: https://github.com/nrdptel/fusionspace-eridanus/issues/228
//! [i234]: https://github.com/nrdptel/fusionspace-eridanus/issues/234
//! [i679]: https://github.com/nrdptel/fusionspace-eridanus/issues/679
//! [i767]: https://github.com/nrdptel/fusionspace-eridanus/issues/767
//! [i741]: https://github.com/nrdptel/fusionspace-eridanus/issues/741
//! [i756]: https://github.com/nrdptel/fusionspace-eridanus/issues/756
//! [i1165]: https://github.com/nrdptel/fusionspace-eridanus/issues/1165
//! [i1264]: https://github.com/nrdptel/fusionspace-eridanus/issues/1264
//! [i2073]: https://github.com/nrdptel/fusionspace-eridanus/issues/2073
//! [adr-431]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0431-m10-2b24-the-descents-drag-warnings.md
//! [adr-432]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0432-m10-2b25-recovery-events.md
//! [i666]: https://github.com/nrdptel/fusionspace-eridanus/issues/666
//! [i673]: https://github.com/nrdptel/fusionspace-eridanus/issues/673
//! [i1038]: https://github.com/nrdptel/fusionspace-eridanus/issues/1038
//! [adr-188]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0188-release-notes-and-the-flattering-side-survey.md
//! [adr-201]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0201-the-unknown-signs.md
//! [adr-190]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0190-the-friction-and-freeform-fin-warnings.md
//! [adr-189]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0189-the-safety-and-shape-warnings.md

use hpr_aero::AeroModel;
use hpr_aero::nose_drag::takes_cone_formula;
use hpr_atmos::DirectionTurn;
use hpr_design::{
    FinCrossSection, FinPlanform, Layout, MassProperties, NoseShape, Part, PlacedComponent,
    StageOverrideRule,
};
use serde::{Deserialize, Serialize};

use crate::FlightResult;
use crate::envelope::HIGH_ANGLE_GRACE_S;
use crate::metrics::{FlightSummary, Peak};
use crate::rail::Guides;
use crate::recovery::{Device, DeviceDrag, StreamerModel, StreamerQuantity};

/// Where the closed-form nose's transonic pressure drag starts to read high: Mach 0.7
/// ([issue #67](https://github.com/nrdptel/fusionspace-eridanus/issues/67): +87% at Mach 0.8 and +105% at
/// 0.85 against Stoney's measured 3:1 cone, NASA TR R-100; on MIL-HDBK-762's 3:1 tangent ogive
/// 8.8 times the handbook at Mach 0.9, 3.2 at 1.0, 2.1 at 1.1 and 1.7 at 1.2; still +15% on the
/// cone at Mach 1.5). Niskanen's eq. 3.87 starts its
/// rise below Mach 0.8: on MIL-HDBK-762's 3:1 tangent ogive it gives 0.006 at Mach 0.7, where the
/// handbook's sample has 0, against 0.0003 at Mach 0.5 (`validation/fixtures/aero/drag-vs-mach.json`,
/// `calculations`; [issue #1828](https://github.com/nrdptel/fusionspace-eridanus/issues/1828)). The
/// edge is the first tabulated Mach number where it reads above the handbook by more than that.
/// `the_nose_warnings_figures_are_the_fixtures` holds the edge and the sizes to the fixture.
pub const TRANSONIC_NOSE_DRAG_MACH: f64 = 0.7;

/// Where base drag starts to read high: Mach 0.6 ([issue #68](https://github.com/nrdptel/fusionspace-eridanus/issues/68):
/// Fleeman's formula gives 0.225 at Mach 0.9 where MIL-HDBK-762's measured data give 0.156).
/// The bases measured with no support behind them that the warning quotes put the rule high from
/// Mach 0.6, their slowest point that does ([issue #1812](https://github.com/nrdptel/fusionspace-eridanus/issues/1812),
/// `docs/research/cylinder-base-drag.md` §2 and §5): on the base area, Cubbage's tunnel cylinder
/// held from upstream +0.050 to +0.084 from Mach 0.6 to 0.9, Hart's finless body in free flight
/// +0.028 at Mach 0.7 to +0.071 at 0.9, and the same body with fins +0.067 to +0.101, the most.
/// NASA TP-2638's strut-held base reads least, +0.024 at Mach 0.71 (#913). At Mach 0.5 the sets
/// part: it puts the rule 0.005 low, and Compton's strut-held flat base about 0.011 high (NASA
/// TN D-4821, −0.139 at Mach 0.3 to −0.144 at 0.8, `docs/research/boattail-base-relief-law.md`).
/// `the_base_drag_warnings_range_is_the_measured_bases` recomputes the range.
pub const BASE_DRAG_HIGH_MACH: f64 = 0.6;

/// Where [issue #635](https://github.com/nrdptel/fusionspace-eridanus/issues/635)'s measured
/// free flight starts: Mach 0.8, from where HPR Sim's formulas worked by hand read the whole
/// drag of Hart's fin-stabilized body 19% to 38% high, to Mach 1.2. The base-drag warning names
/// #635 and #709 past it.
pub const WHOLE_DRAG_HIGH_MACH: f64 = 0.8;

/// The last Mach number where base drag is measured to read high: 1.2 (0.208 against
/// MIL-HDBK-762's 0.194, [issue #68](https://github.com/nrdptel/fusionspace-eridanus/issues/68)). Past it a
/// flight's warning adds the low side ([`BASE_DRAG_LOW_MACH`]). Between the two the rule is level
/// with Cubbage's cylinder at Mach 1.25, and 0.022 low there and 11% low at Mach 1.28 against
/// Hart's finless body (`docs/research/cylinder-base-drag.md` §2 and §5).
pub const BASE_DRAG_HIGH_TOP_MACH: f64 = 1.2;

/// Where base drag is measured to read low: from Mach 1.5 (5% under Love's correlation, NACA
/// TN 3819, at Mach 1.5, 17% at 2.0, 14% at 3.0; [issue #68](https://github.com/nrdptel/fusionspace-eridanus/issues/68)).
/// There the apogee reads high.
pub const BASE_DRAG_LOW_MACH: f64 = 1.5;

/// Where the supersonic drag warnings start: Mach 1 (issues
/// [#70](https://github.com/nrdptel/fusionspace-eridanus/issues/70),
/// [#72](https://github.com/nrdptel/fusionspace-eridanus/issues/72),
/// [#222](https://github.com/nrdptel/fusionspace-eridanus/issues/222) and
/// [#1514](https://github.com/nrdptel/fusionspace-eridanus/issues/1514)). Their measured gaps start at Mach 1.0
/// to 1.5; the warning starts at the lowest. A square trailing edge takes the supersonic base
/// rule, `0.25/M`, from Mach 1 ([`hpr_aero::drag::base_drag_coefficient`]); its gap is measured
/// from Mach 1.293, and against two sources that disagree at Mach 1.077.
pub const SUPERSONIC_DRAG_MACH: f64 = 1.0;

/// Where the power-off base rule, `0.12 + 0.13 M²` below Mach 1
/// ([`hpr_aero::drag::base_drag_coefficient`]), stops reading low against a full-scale flat base
/// ([issue #913](https://github.com/nrdptel/fusionspace-eridanus/issues/913)): NASA TP-2638's
/// body, tabulated at Mach 0.30, 0.50, 0.71 and 0.82, measures 0.153, 0.158, 0.162 and 0.172,
/// where the rule gives 0.132, 0.153, 0.186 and 0.207. So it reads 0.021 low at Mach 0.30,
/// 0.005 low at 0.50, and 0.024 and 0.035 high at 0.71 and 0.82
/// (`docs/research/subsonic-base-drag-low-mach.md`); with three more tests below Mach 0.3, the
/// four holding the body without a rear sting (a rear sting lowers the base drag measured), the
/// rule reads 0.017 to 0.040 low from Mach 0.06 to 0.30. Every flight is below Mach 0.5 for a time,
/// so the low side warns on every one. Past Mach 0.5, the last point that doesn't read high, the
/// warning adds the high side. That body wasn't tabulated between Mach 0.5 and 0.71; Cubbage's
/// tunnel cylinder puts the rule 0.050 high at 0.6 ([`BASE_DRAG_HIGH_MACH`]).
pub const BASE_RULE_HIGH_MACH: f64 = 0.5;

/// The slowest Mach number at which a measured tangent ogive's supersonic pressure drag reads
/// above HPR Sim's ([issue #706](https://github.com/nrdptel/fusionspace-eridanus/issues/706),
/// [issue #616](https://github.com/nrdptel/fusionspace-eridanus/issues/616)): NACA TN 3716's
/// 3:1 nose at Mach 1.98 integrates to 0.107 to 0.108 ± 0.005 on the base area, where HPR Sim
/// gives 0.105, 2% to 3% under it, within its uncertainty (`docs/research/ogive-wave-drag.md` §3). Slower, every
/// measured nose reads high: +28% at Mach 1.44 on NACA Report 1386's 2.93:1 nose (§2), and +38%
/// at Mach 1.98 on NACA RM A53E01's 5.75:1 one (`docs/research/ogive-wave-drag-slender.md`).
/// Past it a flight's warning adds the low side: at Mach 3 a 3:1 nose reads 6% to 7% under two
/// theories that agree within 2%, second-order shock-expansion and DATCOM's chart
/// (`docs/research/ogive-drag-reference-spread.md`).
pub const OGIVE_WAVE_DRAG_LOW_MACH: f64 = 1.98;

/// The last Mach number at which HPR Sim's zero-lift drag of the Basic Finner, its wedge fins'
/// drag taken from published figures as HPR Sim can't draw them, reads above its measured drag
/// in DREV's free-flight range
/// ([issue #1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513)): +10.1% at Mach
/// 1.077, from −9.5% to +17.1% across its wedge fins' modeled band, against DREV-TM-9703 Table
/// IX (`validation/fixtures/aero/basic-finner-drag-damping.json`). It reads −3.5% at Mach 1.293
/// and 16.5% to 21.3% low from Mach 1.832 to 3.147. Past Mach 1.077 a flight's warning adds that
/// low side, as [`BASE_DRAG_HIGH_TOP_MACH`] does #68's. Up to it the warning takes its low side
/// from [issue #678](https://github.com/nrdptel/fusionspace-eridanus/issues/678) instead: on
/// RocketPy's Calisto on its 2018 fins, the one real RASAero II export of RocketPy's example
/// rockets, HPR Sim's drag reads 10.1% under RASAero II's at Mach 1.05 and 5.1% to 14.9% under
/// from Mach 1.2 to 2.0
/// (*Drag against RASAero II through Mach 2* in `docs/physics/aero.md`). RASAero II's curve is a
/// code's, and no measurement of the rocket checks it.
pub const FINNED_DRAG_HIGH_TOP_MACH: f64 = 1.077;

/// How far HPR Sim's top Mach number read below RocketPy's on the whole flights both fly on the
/// same inputs, percent ([issue #1019](https://github.com/nrdptel/fusionspace-eridanus/issues/1019)):
/// 0.235 on Prometheus 2022, the largest of the 8 of 9 that read low, where the top speeds agree
/// within 0.052%, rounded up (`validation/reports/latest.md`;
/// `the_top_mach_gap_is_the_reports_largest_and_the_speeds_agree_closer` recomputes both). The
/// cause is not found, so the figure bounds no other flight.
pub const TOP_MACH_LOW_PERCENT: f64 = 0.235;

/// The top of a fin set's subsonic junction evidence: Mach 0.8
/// ([issue #69](https://github.com/nrdptel/fusionspace-eridanus/issues/69)). Below it, Hoerner's
/// fin-body junction correlation (*Fluid-Dynamic Drag*, 1965, eq. 11, p. 8-10) extrapolates to
/// −0.5% to −5.7% of the drag on thin fins (thickness 1% to 4% of the chord), a favorable term
/// that NASA CR-3811's flat slab also measures small and negative, so leaving it out reads high
/// (`docs/research/junction-drag.md`). Near Mach 1 and above, NASA's Arcas Robin tunnel models'
/// measured fins-on increment, 0.27 to 0.36 at Mach 1.0, is about twice a thin fin's own wave drag
/// and friction, so there it reads low. Between Mach 0.8 and 1 the sign is unmeasured: a flight
/// past Mach 0.8 is warned of the low side too.
pub const FIN_JUNCTION_HIGH_TOP_MACH: f64 = 0.8;

/// The kinematic viscosity a step's boundary layer is taken in, m²/s, for
/// [issue #864](https://github.com/nrdptel/fusionspace-eridanus/issues/864): 1.5e-5, the
/// excrescence note's (`docs/research/excrescence-drag.md` §1), a little above standard sea-level
/// air's 1.46e-5, so the layer reads a little thicker and a step down warns a little sooner. The
/// thickness goes as `ν^(1/7)`, so the choice moves it by under 1%.
pub const STEP_LAYER_VISCOSITY_M2_S: f64 = 1.5e-5;

/// A boattail steeper than this, in radians, warns past [`STEEP_BOATTAIL_MACH`]: 10°, the
/// steepest that [issue #72](https://github.com/nrdptel/fusionspace-eridanus/issues/72) measured inside its
/// spread (−6.3% to +17.4% at 10° and below). It measured 15° at +13.5% to +50.8% and 16° at
/// +26.4% to +54.1%; between 10° and 15° is unmeasured, so the warning takes it in rather than
/// leave a high drag unwarned.
pub const STEEP_BOATTAIL_RAD: f64 = 10.0_f64.to_radians();

/// Where a steep boattail's drag starts to read high: Mach 0.8, where the boattail's pressure
/// drag starts its straight-line rise to the supersonic value #72 measures high
/// ([`hpr_aero::afterbody::TRANSONIC_ONSET_MACH`], which this edge is; [ADR-030][adr-030], the
/// boattail's wave drag), so much of that excess arrives below Mach 1
/// ([issue #1827](https://github.com/nrdptel/fusionspace-eridanus/issues/1827)): on Cubbage's 16°
/// boattails (NACA RM L57B21, `validation/fixtures/aero/drag-vs-mach.json`, `boattails`) HPR Sim
/// reads +38.2% and +60.4% at Mach 0.9. `the_boattail_warnings_ranges_are_the_fixtures` holds the
/// edge and both boattail warnings' ranges to that fixture.
///
/// [adr-030]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0030-the-afterbody-faster-than-sound-a-boattails-wave.md
pub const STEEP_BOATTAIL_MACH: f64 = hpr_aero::afterbody::TRANSONIC_ONSET_MACH;

/// A fin thicker than this share of its root chord takes a fin-body junction drag that Hoerner's
/// correlation makes unfavorable: 0.07, about 7%
/// ([issue #1984](https://github.com/nrdptel/fusionspace-eridanus/issues/1984), from #69's
/// Hoerner term, `docs/research/junction-drag.md`). Leaving the junction out then reads the drag
/// low, not high.
pub const THICK_FIN_JUNCTION_RATIO: f64 = 0.07;

/// Where the supersonic body switches start to matter: Mach 1.2, the earliest the
/// shock-expansion method joins slender-body theory ([`hpr_aero::SUPERSONIC_JOIN_START_MACH`]).
pub const SUPERSONIC_SWITCH_MACH: f64 = hpr_aero::SUPERSONIC_JOIN_START_MACH;

/// How far the static margin read high against OpenRocket 24.12, calibers: the largest gap on
/// the private designs, 0.1108 (four designs read 0.0350 to 0.1108 calibers more stable in HPR Sim,
/// none with a measured cause; *Accuracy of the margin* on
/// [the stability page](https://hpr.fusionspace.co/stability-for-certification.html#accuracy-of-the-margin),
/// [issue #172](https://github.com/nrdptel/fusionspace-eridanus/issues/172)).
pub const MARGIN_HIGH_BOUND_CAL: f64 = 0.1108;

/// Where the transonic center-of-pressure warning starts: Mach 0.8, where the fins' normal force
/// leaves Prandtl-Glauert for the straight-line join to linear theory
/// ([`hpr_aero::fins::TRANSONIC_START_MACH`];
/// [issue #1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198)).
pub const TRANSONIC_CP_MACH: f64 = hpr_aero::fins::TRANSONIC_START_MACH;

/// How far aft of the measured center of pressure HPR Sim's sat on NASA TN D-4013's two Arcas
/// Robin wind-tunnel models at Mach 0.9, calibers, rounded outward from 0.67936 (the long model)
/// and 1.34260 (the short), from `validation/fixtures/aero/normal-force-vs-mach.json`, whose
/// figures a test recomputes from the committed designs and the tunnel's points. Mach 0.9 is the
/// one speed on the join where both models read aft by more than the reading's uncertainty: at
/// Mach 0.8 the fins are still on Prandtl-Glauert, and the long model's +0.067 is inside its
/// ±0.071, though the short model's +0.912 there, against ±0.055, is already aft on
/// Prandtl-Glauert ([issue #1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290));
/// nearer Mach 1 the error turns both ways (the short model 0.41 calibers forward at Mach
/// 1.0; the long model's +2.36 there rests on a faired curve its plotted points contradict,
/// `docs/research/arcas-fin-share-cp-station.md`). These are errors in the flight margin, taken
/// at the flight's Mach number; the static margin, taken at Mach 0, is clear of the join.
pub const TRANSONIC_CP_AFT_CAL: (f64, f64) = (0.67, 1.35);

/// Where the subsonic center-of-pressure warning starts: Mach 0.6, NASA TN D-4013's slowest
/// tunnel point on the two Arcas Robin models, where the short model's center of pressure already
/// reads aft of the report's faired curve (its Fig. 11) by more than the reading's uncertainty.
/// That holds on the committed basis only: fitted on the tunnel's plotted points over the same
/// angles as HPR Sim, the Mach 0.6 miss is −0.03 calibers over −2° to 2° and −0.49 over −3° to 4°
/// (`docs/research/arcas-fin-share-cp-station.md` §4), so starting here is the cautious side. The
/// tunnel has no slower point, so where the error starts below Mach 0.6 is unmeasured; against
/// RASAero II, a code and no measurement, HPR Sim's center of pressure reads 0.16 calibers aft on
/// Calisto at Mach 0.5 ([issue #1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290)).
pub const SUBSONIC_CP_MACH: f64 = 0.6;

/// How far aft of the measured center of pressure HPR Sim's sat on NASA TN D-4013's short Arcas
/// Robin model below the transonic join, calibers: rounded outward from 0.11705 (Mach 0.6) and
/// 0.91170 (Mach 0.8), against the reading's ±0.0546, from
/// `validation/fixtures/aero/normal-force-vs-mach.json`, whose figures a test recomputes from the
/// committed designs and the tunnel's points. The fins are still on Prandtl-Glauert at both
/// speeds, so the join is not the cause. The long model reads the other way (0.360 calibers
/// forward at Mach 0.6, and +0.067 at 0.8, inside its ±0.071), so one measured model of two
/// supports the warning. Both figures are the committed basis, the report's faired curve against
/// HPR Sim fitted over −2° to 2°; fitted on the tunnel's points over the same angles, they are
/// −0.03 and +0.87 calibers over −2° to 2°, and −0.49 and +0.08 over −3° to 4°
/// (`docs/research/arcas-fin-share-cp-station.md` §4). The warning quotes the committed basis,
/// the largest, the side that doesn't flatter the margin, and gives the −3° to 4° fit's 0.08 beside
/// it.
pub const SUBSONIC_CP_AFT_CAL: (f64, f64) = (0.11, 0.92);

/// The most the short Arcas Robin model's center of pressure reads aft of the tunnel's at Mach
/// 0.6 and 0.8 when both are fitted on the tunnel's points over −3° to 4°, calibers: +0.08 at
/// Mach 0.8 (and −0.49, forward, at 0.6), from `docs/research/arcas-fin-share-cp-station.md` §4,
/// whose table gives two decimals, so the warning says "about".
/// The #1290 warning quotes it beside [`SUBSONIC_CP_AFT_CAL`], so a reader sees how far the
/// quoted miss rests on the narrow window.
pub const SUBSONIC_CP_WIDE_CAL: f64 = 0.08;

/// Where a forward-swept fin's warning starts: Mach 1 ([ADR-188][adr-188]). Its measured error is
/// a normal-force slope that rises by up to 7.7% past linear theory's start, Mach 1.2
/// ([`hpr_aero::fins::SUPERSONIC_START_MACH`]), peaking up to 0.37 past it
/// ([issue #64](https://github.com/nrdptel/fusionspace-eridanus/issues/64)); the warning starts at the lowest
/// supersonic Mach number, below that rise. The transonic join into linear theory starts at Mach
/// 0.8 ([`hpr_aero::fins::TRANSONIC_START_MACH`]); below Mach 1 the error isn't measured.
///
/// [adr-188]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0188-release-notes-and-the-flattering-side-survey.md
pub const FORWARD_SWEEP_MACH: f64 = 1.0;

/// The steepest boattail that Niskanen's subsonic rule gives no drag, rad: where its length
/// ratio `γ = l/(d₁ − d₂)` is 3, so `atan(1/6)`, 9.46° (Niskanen 2009 eq. 3.88,
/// [`hpr_aero::drag::boattail_factor`]). A steeper one takes a share of base drag below Mach 0.8,
/// which read from −30.2% to +41.7% on Cubbage's measured 16° boattails and high on the Arcas
/// Robin's 15° one ([issue #73](https://github.com/nrdptel/fusionspace-eridanus/issues/73)). On Compton's 10°
/// ones it read 83.5% to 91.5% low from Mach 0.3 to 0.8 (NASA TN D-6789,
/// `validation/fixtures/aero/drag-vs-mach.json`, `boattails`). The warning takes in every steeper one.
pub const SUBSONIC_BOATTAIL_RULE_RAD: f64 = 0.165_148_677_414_626_83;

/// The most fins that one station can hold before the fin–fin interference factor drops below
/// 1: four (Niskanen 2009 table 3.3, [`hpr_aero::fins::fin_count_factor`]). Fin sets at one station
/// with more than this between them are counted apart by HPR Sim and together by OpenRocket
/// ([issue #325](https://github.com/nrdptel/fusionspace-eridanus/issues/325)).
pub const FINS_WITHOUT_INTERFERENCE: u32 = 4;

/// How far two fin sets' roots may overlap along the axis and still count as touching end to end,
/// one behind the other ([issue #730](https://github.com/nrdptel/fusionspace-eridanus/issues/730)),
/// not side by side: 1 nm. Sets placed from different ends compute their stations by different
/// sums, so a touch can come out overlapping by a rounding error (about 1e-16 m at a station
/// near 1 m), seven orders of magnitude below this tolerance.
pub const FIN_SETS_TOUCH_M: f64 = 1e-9;

/// How much of the margin gap on OpenRocket's *Pods--airframes and winglets* example counting
/// fin sets apart explains, calibers: about 0.029 of 0.071 to 0.076
/// ([issue #325](https://github.com/nrdptel/fusionspace-eridanus/issues/325)).
pub const FIN_SETS_AT_ONE_STATION_CAL: f64 = 0.029;

/// How much of the friction a laminar run takes off on RocketPy's Calisto at Mach 0.3, where
/// HPR Sim takes it fully turbulent ([issue #18](https://github.com/nrdptel/fusionspace-eridanus/issues/18)):
/// Barrowman 1967's transitional term `1700/R` (eq. 4-6) at `R = 1.8e7`, against Niskanen 2009's
/// smooth turbulent coefficient `1/(1.50 ln R − 5.6)²` (eq. 3.78), in percent. Barrowman gives no
/// rule for when a surface is too rough to stay laminar, so every flight on HPR Sim's drag warns.
pub const LAMINAR_FRICTION_PERCENT: f64 = 3.6;

/// The share of the static margin, calibers, that a kinked freeform fin's center of pressure
/// takes on OpenRocket's *Pods--airframes and winglets* example, where HPR Sim's sits 1.6 mm aft of
/// OpenRocket 24.12's ([issue #326](https://github.com/nrdptel/fusionspace-eridanus/issues/326)). Unprobed on
/// other outlines, so every freeform fin set warns.
pub const FREEFORM_FIN_MARGIN_CAL: f64 = 0.047;

/// How far a fin set's root must run past the aft end of the body tube it sits on, m, to stand
/// past it ([#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020),
/// [`KnownIssue::FinBodyCarryover`]), and the slack in matching a part behind the tube to its end
/// and its width: a micrometer, coarser than the rounding of stations a few meters long, so a set
/// drawn flush with the end doesn't count.
pub const FINS_PAST_BODY_END_M: f64 = 1e-6;

/// How far behind a flat fin set's root leading edge the body's carryover can act, at the most
/// forward, as a fraction of the root chord: 0, the leading edge itself. NACA Report 1307's Chart
/// 16 (pp. 68-70, read by eye) puts it from 0 to about 0.5 of the root chord by planform and `βA`. A
/// straight fin with no taper (panels c, f and i) has 0.10 at `βA` 0.5 and falls to 0 at `βA` 0,
/// slender-body theory's value (p. 19; `docs/research/fin-body-interference.md` §4): a long strake
/// at any speed, or any such fin near Mach 1, where Chart 15 falls toward 0 from above it as well.
/// Where the rocket's center of pressure lies
/// aft of that point or of the set's own center of pressure, adding the carryover can move the
/// center of pressure forward ([#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020),
/// [`fin_carryover_issue_warnings`]).
pub const CARRYOVER_FORE_CHORD_FRACTION: f64 = 0.0;

/// The highest Mach number #1020 reads a vehicle's center of pressure at: the normal force's range
/// ends short of Mach 5 ([`hpr_aero::Flow`]).
const CARRYOVER_TOP_MACH: f64 = 4.95;

/// How far the center of gravity may sit from the rocket's axis, m, before it counts as off it
/// ([issue #219](https://github.com/nrdptel/fusionspace-eridanus/issues/219)): 1e-9 m. A symmetric design's
/// center of gravity sits about 1e-18 m off the axis, rounding in the sum of its parts' places;
/// the 54 mm test rocket's rail buttons put it about 5.8e-5 m off at launch
/// (`a_rail_button_puts_the_test_rocket_off_its_axis_and_none_leaves_it_on`). The limit lies
/// between, far from both.
pub const OFF_AXIS_CG_LIMIT_M: f64 = 1e-9;

/// The fastest wind, m/s, whose reported direction counts as near calm for
/// [issue #8](https://github.com/nrdptel/fusionspace-eridanus/issues/8): 1.5 m/s, the top of Beaufort force
/// 1, light air, 0.3 to 1.5 m/s (force 0, calm, is 0 to 0.2 m/s), in MeteoSwiss's *Table of
/// medium wind speeds according to Beaufort Wind Scale* (Federal Office of Meteorology and
/// Climatology, November 2023), 1 to 3 knots in the UK Met Office's *Beaufort wind force scale*.
/// Its land criterion, in the Hong Kong Observatory's *Beaufort Wind Scale – Land and Sea
/// Criteria*: "Direction of wind shown by smoke drift, but not by wind vanes." A vane reads no
/// direction in such a wind, so a level this slow has no direction worth interpolating.
pub const NEAR_CALM_WIND_M_S: f64 = 1.5;

/// The sentences #228's and #679's warnings close on, naming
/// [#767](https://github.com/nrdptel/fusionspace-eridanus/issues/767), which holds wherever either
/// does: each tube's flow is taken as unchoked up to the tube-fin model's limit
/// ([`hpr_aero::tube_fins::TUBE_FIN_MACH_LIMIT`]), whatever its length, and no source covers tube
/// fins near that speed. Angle of attack, the gaps between the tubes and the body and separation
/// at the lip may choke a tube sooner, by an amount no source bounds
/// (`docs/research/tube-fin-data.md` §5), so it holds at any speed. That note's friction-only
/// onsets are Mach numbers at a tube's inlet, which no source found relates to the flight's, so
/// the passage quotes none. `what` names the numbers that may then read either way.
fn tube_choke(what: &str) -> String {
    let limit = hpr_aero::tube_fins::TUBE_FIN_MACH_LIMIT;
    format!(
        "Each tube's flow is taken as unchoked up to Mach {limit}, whatever its length, and no \
         source covers tube fins near that speed. Angle of attack, the gaps between the tubes \
         and the body and separation at the lip may choke a tube sooner (#767). Where a tube \
         chokes, {what} may read either way"
    )
}

/// #1264's message for `detail`: each part the flight meets, the streamers' first
/// ([`IssueDetail::PastFits`]). The streamers' sign is `docs/research/large-streamer-descent.md`'s
/// (*What this suggests*); the motor's term is SP-8039's eq. 2 (`docs/physics/motor.md`, *Thrust
/// at altitude*).
fn past_fits_message(detail: Option<&IssueDetail>) -> String {
    let (streamers, motor) = match detail {
        Some(IssueDetail::PastFits {
            streamers,
            motor_curve_as_measured,
        }) => (streamers.as_slice(), *motor_curve_as_measured),
        _ => (&[][..], false),
    };
    let mut said = Vec::new();
    if let Some(first) = streamers.first() {
        let more = match streamers.len() - 1 {
            0 => String::new(),
            1 => " One more streamer is past its fit too.".to_owned(),
            n => format!(" {n} more streamers are past their fits too."),
        };
        said.push(format!(
            "{}{more} Past a fit nothing measured gives the sign, so the descent rate and drift \
             may read either way. Above 0.075 m², the default most likely shows a light \
             streamer falling too slowly, and appendix C too fast.",
            first.sentence()
        ));
    }
    if motor {
        said.push(
            "A motor's thrust is flown as its curve was measured, at every air pressure, since \
             no nozzle exit or no test-stand pressure is given, and motor files carry neither. \
             In thinner air than at its test stand a motor pushes harder, by the drop in pressure \
             times its exit area. From a site above that stand the apogee and top speed then read \
             low, the side that flatters a waiver. The flutter margin reads high. From below \
             it the rail-exit speed reads high, the side that flatters. The apogee and top speed \
             read high, the safe side for a waiver, if the motor burns out below the stand's \
             height, and either way if not."
                .to_owned(),
        );
    }
    let message = if said.is_empty() {
        "a streamer flew past its correlation's fit, or a motor its thrust curve as measured"
            .to_owned()
    } else {
        said.join(" ")
    };
    // One sentence or more, each ended; the warning's own ends without a stop, as the others do.
    let message = message.strip_suffix('.').unwrap_or(&message);
    let mut chars = message.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(chars).collect()
    })
}

/// The height of [`stand_pressure_message`]'s example test stand, m above sea level: the one
/// `docs/physics/motor.md` (*Thrust at altitude*) works through, 84.6 kPa in the 1976 standard
/// atmosphere.
const EXAMPLE_STAND_HEIGHT_M: f64 = 1_500.0;
/// Newtons in a pound-force, exactly (the international pound and standard gravity).
const POUND_FORCE_N: f64 = 4.448_221_615_260_5;
/// Pascals in a pound-force per square inch, to an `f64`'s precision.
const PSI_PA: f64 = 6_894.757_293_168_361;

/// #2073's message: the stand-in reference pressure, which way the numbers it moves lean, and,
/// with the widest nozzle exit ([`IssueDetail::StandPressure`]), the thrust a stand at
/// [`EXAMPLE_STAND_HEIGHT_M`] would have taken off. The term is SP-8039's eq. 2
/// (`docs/physics/motor.md`, *Thrust at altitude*): a curve measured at `p_stand` and flown from
/// `p_ref` carries `(p_ref − p_stand) A_e` too much thrust at every height, so a stand in thinner
/// air than the reference reads the thrust high, and only one in denser air low.
fn stand_pressure_message(detail: Option<&IssueDetail>) -> String {
    use hpr_atmos::Atmosphere;
    let reference_pa = hpr_motor::motor::STANDARD_SEA_LEVEL_PRESSURE_PA;
    let mut message = format!(
        "a motor's thrust is corrected for the air's pressure from the pressure at the test \
         stand where its curve was measured. No motor file records it, so it is taken to be \
         standard sea level's, {} kPa ({} psi), as HPR Sim and OpenRocket take a .ork's. A stand \
         in thinner air, higher up or on a low-pressure day, makes the thrust flown too high \
         through the whole burn, by the drop in pressure times the nozzle's exit area.",
        tenth(reference_pa / 1000.0),
        tenth(reference_pa / PSI_PA),
    );
    if let Some(IssueDetail::StandPressure { exit_area_m2 }) = detail {
        let stand_pa = hpr_atmos::Ussa76::standard()
            .air(EXAMPLE_STAND_HEIGHT_M)
            .map_or(f64::NAN, |sample| sample.air.pressure_pa);
        let drop_pa = reference_pa - stand_pa;
        let extra_n = drop_pa * exit_area_m2;
        // The height as written: the test `the_stand_pressure_warning_says_which_way_it_errs`
        // pins it to `EXAMPLE_STAND_HEIGHT_M`. The thrust is an error's size, so it rounds up.
        message.push_str(&format!(
            " A stand at 1,500 m (4,921 ft), {} kPa lower, makes that {} N ({} lbf) on the \
             widest nozzle exit here; a cluster's motors add theirs together.",
            tenth(drop_pa / 1000.0),
            two_figures_up(extra_n),
            two_figures_up(extra_n / POUND_FORCE_N),
        ));
    }
    message.push_str(
        " So the rail-exit speed reads high, the side that flatters. Where a fixed delay fires \
         soon after apogee, the deployment speed reads low, which flatters too. The apogee and \
         top speed read high, the safe side for a waiver and for flutter. Only a stand at a \
         higher pressure than standard sea level's makes each err the other way",
    );
    message
}

/// The angle of attack past which a flight's tip-off and first second off the rail warn of
/// [#1538](https://github.com/nrdptel/fusionspace-eridanus/issues/1538) ([`off_rail_issue_warnings`]):
/// 5°, the lowest angle of the lowest-speed public test found that gives a body alone's normal
/// force (Cranfield's, College of Aeronautics Note 29, Mach 0.12, 5° to 17°).
/// From there that body needs a quarter to a half of the body lift HPR Sim gives it
/// (`docs/research/body-lift-below-critical-crossflow.md`), so HPR Sim's normal force and its
/// center are in question; below it the body's lift falls off as the angle's square. Exclusive:
/// a NaN angle counts as past it.
pub const OFF_RAIL_ANGLE_RAD: f64 = 5.0_f64.to_radians();

/// The Mach number past which a vehicle the shock-expansion method flies past its join's start
/// meets #2139 ([`KnownIssue::MarchedCenterOfPressure`]): the lowest of the measured
/// cone-cylinders' Mach numbers, 1.4 to 2.2, against which re-implementations of the method's
/// march read the center of pressure aft (`docs/research/steep-tip-body-measured.md`). Exclusive,
/// as every Mach edge here.
pub const MARCHED_CP_MACH: f64 = 1.4;

/// How near its sonic angle a pointed tip's cone meets #2140 ([`KnownIssue::ConeTableNearSonic`]),
/// rad: 2.5°, the span short of the sonic angle the near-sonic note's ten rows hold. Measured
/// slopes read 0.74 to 0.92 of the cone tables' theory within 0.7° of it, and 0.81 to 1.09 from
/// there to 2.5° (`docs/research/steep-cone-near-sonic.md` §2).
pub const NEAR_SONIC_CONE_RAD: f64 = 2.5 * std::f64::consts::PI / 180.0;

/// The highest free-stream Mach number [`sonic_surface_mach`] looks to: past it a cone whose
/// surface flow is still subsonic counts as never turning sonic, as no flight in the envelope's
/// Mach 0 to 3.5 reaches it.
const SONIC_SEARCH_TOP_MACH: f64 = 10.0;

/// The free-stream Mach number from which a cone of half-angle `half_angle_rad` has supersonic
/// surface flow, its sonic angle: below it the shock detaches or the surface flow is subsonic
/// ([`hpr_aero::shock_expansion::cone_flow`], whose error counts as subsonic), found by bisection
/// to 1e-6 in Mach. Infinite where the surface flow is subsonic even at [`SONIC_SEARCH_TOP_MACH`];
/// NaN for a NaN angle.
fn sonic_surface_mach(half_angle_rad: f64) -> f64 {
    if half_angle_rad.is_nan() {
        return f64::NAN;
    }
    let supersonic = |mach: f64| {
        hpr_aero::shock_expansion::cone_flow(mach, half_angle_rad)
            .is_ok_and(|flow| flow.surface_mach >= 1.0)
    };
    if !supersonic(SONIC_SEARCH_TOP_MACH) {
        return f64::INFINITY;
    }
    let (mut below, mut above) = (1.0_f64, SONIC_SEARCH_TOP_MACH);
    while above - below > 1e-6 {
        let middle = 0.5 * (below + above);
        if supersonic(middle) {
            above = middle;
        } else {
            below = middle;
        }
    }
    above
}

/// The Mach number past which a flight with canted fins meets #1348
/// ([`KnownIssue::SupersonicRollDamping`]): the lowest of the Basic Finner's measured roll
/// damping that the roll fixture scores, NOL's Mach 1.53 tunnel points, rounded down to where
/// the roll row's band starts. Exclusive, as every Mach edge here.
pub const SUPERSONIC_ROLL_DAMPING_MACH: f64 = 1.5;

/// The Mach number past which a flight meets #2137 ([`KnownIssue::PitchDampingReadsLow`]): the
/// lowest of the wire and INCAS sets' 24 test cases, Mach 0.4 to 1.28, against which HPR Sim's
/// pitch damping reads low (`docs/research/finner-pitch-damping-subsonic.md`). Below it one
/// tunnel point on the Air Force Finner, at Mach 0.31, reads 38% low, and a flight that slow swings
/// little. Exclusive, as every Mach edge here.
pub const PITCH_DAMPING_LOW_MACH: f64 = 0.4;

/// The Mach number past which #2137's warning names #2136 too: Mach 1, below the Basic Finner's
/// Mach 1.077 row, where the measured sets disagree, and below the notch from Mach 1.06 to 1.12
/// where a model that tracks the statics reads 1.5 to 1.8 times DREV's damping
/// (`docs/research/finner-transonic-damping-notch.md`). Exclusive, as every Mach edge here.
pub const PITCH_DAMPING_NEAR_SONIC_MACH: f64 = 1.0;

/// Meters in a foot, exactly (the international foot): a warning's heights carry feet in
/// brackets after the meters, as the command line prints them (ADR-210).
const FOOT_M: f64 = 0.3048;
/// Meters in a statute mile, exactly (the international mile): a wind's speed carries miles per
/// hour in brackets.
const MILE_M: f64 = 1609.344;

/// `value` to a whole number, never `-0`.
fn whole(value: f64) -> String {
    unsigned_zero(format!("{value:.0}"))
}

/// `value`, positive, to two significant figures rounded up, so the size of an error never
/// reads smaller than it is, nor as zero: 1.99 is `2.0`, 0.448 is `0.45`, 0.0466 is `0.047`. Zero,
/// a negative and a value that isn't a number print as `{value}` does.
fn two_figures_up(value: f64) -> String {
    if !(value.is_finite() && value > 0.0) {
        return format!("{value}");
    }
    // The power of ten of the second figure. A float a hair over a whole count of it (as
    // 0.45 / 0.01) is that count, not the next.
    let exponent = value.log10().floor();
    // A whole power of ten, so the step is as exact as a float can hold it.
    let step = 10f64.powi(exponent as i32 - 1);
    let counted = (value / step * (1.0 - 1e-12)).ceil() * step;
    // Two figures, with a carry (9.95 to 10) keeping as many decimals as the value had.
    let decimals = (1.0 - exponent).max(0.0) as usize;
    format!("{counted:.decimals$}")
}

/// `value` to a tenth, never `-0.0`.
fn tenth(value: f64) -> String {
    unsigned_zero(format!("{value:.1}"))
}

/// `text` without its minus sign where every digit is zero: a negative that rounds to zero
/// prints unsigned.
fn unsigned_zero(text: String) -> String {
    match text.strip_prefix('-') {
        Some(digits) if digits.chars().all(|c| c == '0' || c == '.') => digits.to_owned(),
        _ => text,
    }
}

/// A known error in HPR Sim's drag, its stability margin or its flight's path that a flight can meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum KnownIssue {
    /// [#67](https://github.com/nrdptel/fusionspace-eridanus/issues/67): the closed-form cone's pressure
    /// drag, which cones, ogives and some power and parabolic series take, reads high from
    /// Mach 0.7 ([`TRANSONIC_NOSE_DRAG_MACH`]; #1828).
    TransonicNoseDrag,
    /// [#68](https://github.com/nrdptel/fusionspace-eridanus/issues/68): base drag reads high from Mach 0.6
    /// ([`BASE_DRAG_HIGH_MACH`]; #1812) to 1.2 and low from 1.5.
    BaseDrag,
    /// [#70](https://github.com/nrdptel/fusionspace-eridanus/issues/70): a sharp fin section's drag reads
    /// high faster than sound, and a beveled one's (#1826). HPR Sim has neither section, so the
    /// warning goes with every fin set past Mach 1, whatever section it is drawn with.
    SharpFinDrag,
    /// [#72](https://github.com/nrdptel/fusionspace-eridanus/issues/72): a steep boattail's drag reads high
    /// from Mach 0.8 ([`STEEP_BOATTAIL_MACH`]; #1827), where its transonic rise starts.
    SteepBoattailDrag,
    /// [#222](https://github.com/nrdptel/fusionspace-eridanus/issues/222): supersonic pressure
    /// drag about twice OpenRocket 24.12's in all on the one flight compared, from its ogive nose
    /// and airfoil fins. On a 3:1 tangent ogive at Mach 1.5 OpenRocket 24.12 gives 0.0007, its own
    /// defect (its issue #3391, which its developers confirmed), and HPR Sim 0.130, high against a
    /// tunnel test's 0.119 (AFATL-TR-77-8, itself biased high), characteristics theory's 0.112
    /// (`docs/research/ogive-wave-drag.md` §4 and §6), DATCOM's chart's 0.108 and second-order
    /// shock-expansion's 0.107 (`docs/research/ogive-drag-reference-spread.md` §1). By Mach 2 it
    /// is within 6% of NACA's two tests and both theories on that nose, high on a longer one
    /// ([#706](https://github.com/nrdptel/fusionspace-eridanus/issues/706)), and near Mach 3 it
    /// lies inside the references' spread. An airfoil fin takes a round edge's drag on its whole
    /// thickness, above what two-dimensional tests of a 9% thick airfoil section give a 3 mm fin on
    /// an 80 mm chord (`docs/research/fin-wave-drag.md` §4, that note's inference). A thick fin
    /// isn't sized, and no test of a whole fin settles it. So the message keeps its condition on
    /// the sign.
    SupersonicPressureDrag,
    /// [#87](https://github.com/nrdptel/fusionspace-eridanus/issues/87): a step in radius takes the whole
    /// body off the shock-expansion method faster than Mach 1.2.
    RadiusStepFallback,
    /// [#120](https://github.com/nrdptel/fusionspace-eridanus/issues/120): a lip longer than its boattail's
    /// drop in diameter does the same. Its center of pressure moves either way, so its margin
    /// can read high or low.
    LongLipFallback,
    /// [#121](https://github.com/nrdptel/fusionspace-eridanus/issues/121): a pointed tip steeper than the cone
    /// tables' 30° does the same.
    SteepTipFallback,
    /// [#2127](https://github.com/nrdptel/fusionspace-eridanus/issues/2127): a flare the
    /// shock-expansion method doesn't take ([`hpr_aero::SupersonicFallback::Flare`]: one not
    /// conical, behind a boattail, or ahead of another part that carries lift) takes the whole body
    /// off the method, so it keeps slender-body theory at every speed. Computed on the flared test
    /// rocket past its join, the center of pressure sits aft of the method's, so the margin reads
    /// high: at 4° by up to 0.91 calibers for a flare drawn a hair off a cone (`hpr_aero`'s
    /// `a_flare_not_quite_conical_loses_the_method_and_its_center_of_pressure_moves_aft`) and 1.20
    /// for a slight boattail or second flare behind a conical one
    /// (`a_flare_ahead_of_a_part_that_lifts_loses_the_method_and_is_named`), and there by 1.67 at
    /// 0°, where both of the simulator's margins are taken, with fins 0.4 calibers in span, and
    /// further with smaller ones. That sizes the switch against
    /// the method, not against a tunnel.
    FlareFallback,
    /// [#2169](https://github.com/nrdptel/fusionspace-eridanus/issues/2169): a body shape the
    /// shock-expansion method has no rule for ([`hpr_aero::SupersonicFallback::Other`], such as a
    /// widening transition leading the body) takes the whole body off the method too, as does the
    /// method failing on a body it took. Computed on a leading transition with fins, against a nose
    /// cone of its length and base, past the join from Mach 1.3 to 4, the center of pressure sits
    /// aft, by up to 0.78 calibers at 0°, where both of the simulator's margins are taken, with
    /// the largest fins tried, 1.11 calibers in span, at Mach 4. So the margin reads high. Without
    /// fins it moved forward, 1.59 calibers at Mach 3 and 0°
    /// (`hpr_aero`'s `a_shape_the_run_has_no_rule_for_moves_the_center_of_pressure_aft_with_fins`).
    /// That sizes the switch against the method, not against a tunnel.
    OtherShapeFallback,
    /// [#172](https://github.com/nrdptel/fusionspace-eridanus/issues/172): the static margin read up to
    /// 0.1108 calibers higher than OpenRocket's on four private designs, cause unknown.
    MarginReadsHigh,
    /// [#1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198): past Mach 0.8 the
    /// center of pressure sits aft of the measured, so the flight margin reads high; the static
    /// margin, taken at Mach 0, is clear of the join.
    TransonicCenterOfPressure,
    /// [#1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290): from Mach 0.6, on the
    /// fins' Prandtl-Glauert range below the join, the center of pressure sat aft of one measured
    /// model's, so the flight margin may read high there too.
    SubsonicCenterOfPressure,
    /// [#64](https://github.com/nrdptel/fusionspace-eridanus/issues/64): a fin whose leading edge sweeps
    /// forward takes a supersonic normal-force slope that rises past linear theory's start,
    /// moving the center of pressure aft.
    ForwardSweptFinSlope,
    /// [#73](https://github.com/nrdptel/fusionspace-eridanus/issues/73): below Mach 0.8, Niskanen's rule gives
    /// a boattail steeper than 9.46° a share of base drag that read up to +41.7% on a measured
    /// 16° one and 83.5% to 91.5% low on 10° ones ([`SUBSONIC_BOATTAIL_RULE_RAD`]).
    SubsonicBoattailDrag,
    /// [#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325): fin sets at one station are counted
    /// apart for fin–fin interference, where OpenRocket counts them together.
    FinSetsAtOneStation,
    /// [#18](https://github.com/nrdptel/fusionspace-eridanus/issues/18): skin friction is taken as fully
    /// turbulent, so on a surface smooth enough to keep its boundary layer laminar for a way it
    /// reads high.
    TurbulentFriction,
    /// [#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326): a kinked freeform fin's center of
    /// pressure sat 1.6 mm aft of OpenRocket's; other freeform outlines are unprobed.
    FreeformFinCenterOfPressure,
    /// [#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179): a booster dropped at a separation
    /// flies on as a point with only its devices' drag, tumbling side-on from the split where a
    /// real one first coasts nose-first on its airframe's drag.
    BoosterAirframeDrag,
    /// [#354](https://github.com/nrdptel/fusionspace-eridanus/issues/354): a separated part has no drag at all
    /// until its first device opens, where a real one has its airframe's.
    DragFreeSeparatedPart,
    /// [#219](https://github.com/nrdptel/fusionspace-eridanus/issues/219): a center of gravity off the axis
    /// (an off-axis lug, rail button, pod or mass) makes the thrust turn the rocket in HPR Sim's
    /// flight, and not in OpenRocket's; no reference sizes it.
    OffAxisCenterOfGravity,
    /// [#2134](https://github.com/nrdptel/fusionspace-eridanus/issues/2134): a built rocket's center
    /// of gravity off its axis, which no design file holds, is left out. A research note infers
    /// 0.5 mm to 0.75 mm for a typical build, 1.8 mm to 3.1 mm with every tolerance at its limit;
    /// no hobby offset is published. In boost it turns the path like a thrust offset, 2.0° to 4.4°
    /// per mm by burnout, so leaving it out reads the drift too near nominal, the side
    /// that flatters a range or safety area: by 14 m to 76 m for the typical build and 56 m to 262 m
    /// at the limit. The mean apogee reads 0.07% to 0.13% high, or 1.2% to 1.8% at the limit
    /// (`docs/research/lateral-cg-offset.md`). Every flight that leaves the rail meets it
    /// ([`launch_issue_warnings`]); [`Self::OffAxisCenterOfGravity`] is an offset the design draws.
    BuiltCenterOfGravityOffAxis,
    /// [#213](https://github.com/nrdptel/fusionspace-eridanus/issues/213): a single pod's drag and normal force
    /// act on the rocket's axis, so the trim and roll they make off it are left out.
    SinglePodMoment,
    /// [#106](https://github.com/nrdptel/fusionspace-eridanus/issues/106): inside the body's supersonic join a
    /// body part's pitch and yaw damping is sampled at a station away from its own center of
    /// pressure ([`hpr_aero::AeroModel::component_station_m`]).
    BodyDampingStation,
    /// [#8](https://github.com/nrdptel/fusionspace-eridanus/issues/8): a tabulated wind level near calm still
    /// swings the direction interpolated between it and its neighbor.
    NearCalmWindDirection,
    /// [#858](https://github.com/nrdptel/fusionspace-eridanus/issues/858): a fin's edges take
    /// Niskanen's rules (2009 eq. 3.89 to 3.94, [`hpr_aero::drag::fin_pressure_drag_coefficient`]),
    /// which two-dimensional tests put off both ways: a square leading edge's 0.85 `q_stag/q`
    /// against about 0.4 to 0.75, a round or airfoil one high near Mach 0.8 (eq. 3.89's 0.53
    /// against 0.18 to 0.38), and a square trailing edge's 0.132 to 0.203 against 0.30 to 0.35 at
    /// Mach 0.3 to 0.8. Its warning names
    /// [#614](https://github.com/nrdptel/fusionspace-eridanus/issues/614), which sizes them against
    /// the real flights, on the same condition.
    FinEdgeDrag,
    /// [#69](https://github.com/nrdptel/fusionspace-eridanus/issues/69): the fin-body junction's
    /// interference drag is left out ([`FIN_JUNCTION_HIGH_TOP_MACH`]). Its warning names
    /// [#484](https://github.com/nrdptel/fusionspace-eridanus/issues/484), on the same condition: a
    /// fin's skin friction is taken on the rocket's length, where its own chord gives 0.0045
    /// against 0.0028 on the Arcas Robin's short tunnel model.
    FinInterferenceDrag,
    /// [#1514](https://github.com/nrdptel/fusionspace-eridanus/issues/1514): faster than sound, a
    /// square fin's trailing edge takes a rocket base's `0.25/M`, which reads 21% to 61% below
    /// two-dimensional turbulent bases from Mach 3.147 to 1.293 (Hoerner 1965, NACA TN 3819, NACA
    /// Report 1109), and about 42% below the X-15's blunt fin at Mach 2.375 (NASA TN D-6348). At
    /// Mach 1.077, where the sources disagree (Love's estimates 0.43 to 0.49, Hoerner's curve 0.59
    /// to 0.72), it reads 46% to 68% below them.
    SquareTrailingEdgeDrag,
    /// [#870](https://github.com/nrdptel/fusionspace-eridanus/issues/870): a rail button's screw head
    /// has its mass and no drag. On a 1010-class button a pan head 2 to 2.5 mm proud would add 5%
    /// to 18% of the button's drag (`docs/research/excrescence-drag.md` §5).
    RailButtonScrewDrag,
    /// [#864](https://github.com/nrdptel/fusionspace-eridanus/issues/864): a step in radius between two
    /// body parts takes a flat face's drag stepping up (Niskanen 2009 eq. 3.86) and a base's
    /// stepping down (eq. 3.88 at no length), rules for steps far taller than the boundary layer.
    StepDrag,
    /// [#1572](https://github.com/nrdptel/fusionspace-eridanus/issues/1572): below Mach 0.8 the base
    /// behind a boattail keeps `d_B/d₁` of a flat base's drag
    /// ([`hpr_aero::afterbody::boattail_base_pressure_ratio`]), a rule held to one missile's
    /// measured free flight, the Hermes A-3A's. It reads high there and on NASA TN D-4821's six
    /// tunnel cones (`docs/research/boattail-base-relief-law.md` §2). No hobby rocket's base is
    /// measured, so the warning gives both sides.
    BoattailBaseDrag,
    /// [#706](https://github.com/nrdptel/fusionspace-eridanus/issues/706): an ogive's supersonic
    /// pressure drag is its equivalent cone's (Niskanen 2009 eq. B.8), which reads high against
    /// measured tangent ogives up to Mach 1.98 and low past it on a 3:1 nose
    /// ([`OGIVE_WAVE_DRAG_LOW_MACH`]). Its warning names
    /// [#616](https://github.com/nrdptel/fusionspace-eridanus/issues/616), which would score it
    /// against them, on the same condition.
    OgiveWaveDrag,
    /// [#913](https://github.com/nrdptel/fusionspace-eridanus/issues/913): below Mach 1 base drag
    /// takes Fleeman's rule, which reads low below Mach 0.5 and high past it against a full-scale
    /// flat base ([`BASE_RULE_HIGH_MACH`]). Its warning names
    /// [#633](https://github.com/nrdptel/fusionspace-eridanus/issues/633) and
    /// [#667](https://github.com/nrdptel/fusionspace-eridanus/issues/667), on the same base: while a
    /// motor burns its case's area comes off the base first, which tests with a jet put low and
    /// two powered flights high from Mach 0.8 to 1.8.
    BaseDragRule,
    /// [#1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513): faster than sound, the
    /// Basic Finner's zero-lift drag, its wedge fins' drag from published figures, read 10.1% high
    /// at Mach 1.077 and 16.5% to 21.3% low from Mach 1.832 to 3.147 against its measured free
    /// flights, cause not found ([`FINNED_DRAG_HIGH_TOP_MACH`]). Its warning names
    /// [#678](https://github.com/nrdptel/fusionspace-eridanus/issues/678), HPR Sim's drag under
    /// RASAero II's past Mach 1, which gives the low side up to Mach 1.077.
    SupersonicWholeDrag,
    /// [#1019](https://github.com/nrdptel/fusionspace-eridanus/issues/1019): the top Mach number
    /// read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to
    /// [`TOP_MACH_LOW_PERCENT`], while the top speeds agreed closer; the cause is not found.
    TopMachReadsLow,
    /// [#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730): a fin set behind
    /// another takes its normal force as if it flew alone, though it flies in the other's
    /// downwash, so the summed slope reads high and the center of pressure aft: the margin may
    /// read high.
    FinSetBehindAnother,
    /// [#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228): tube fins' drag. Five
    /// flights without drag inserts of a near twin of OpenRocket's *Tube fin rocket* (Staab,
    /// NARAM-54, 2012) put its drag coefficient near 2.5, against HPR Sim's 1.654 on OpenRocket's,
    /// so the drag may read low (`docs/research/tube-fin-nar-reports.md` §2). Its
    /// warning names [#767](https://github.com/nrdptel/fusionspace-eridanus/issues/767), on the
    /// same condition: a tube's flow may choke below the model's Mach limit.
    TubeFinDrag,
    /// [#679](https://github.com/nrdptel/fusionspace-eridanus/issues/679): no measurement of a tube
    /// fin's normal force was found, and one weak one of its center of pressure, so the margin may
    /// read high or low. Its warning names [#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228)
    /// for the center of pressure, [#234](https://github.com/nrdptel/fusionspace-eridanus/issues/234),
    /// the body's interference left out, and
    /// [#767](https://github.com/nrdptel/fusionspace-eridanus/issues/767), on the same condition.
    TubeFinNormalForce,
    /// [#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020): HPR Sim takes a fin
    /// set's lift with none carried over onto the body, which reads the margin low on 39 of the 42
    /// configurations of OpenRocket's examples the fin-body interference note checks, the safe
    /// side. Where the rocket's center of pressure lies aft of the point a fin set's carryover acts
    /// at ([`CARRYOVER_FORE_CHORD_FRACTION`], [`fin_carryover_issue_warnings`]), adding it moves
    /// the center of pressure forward instead: on OpenRocket's *Base drag hack* example, whose
    /// tail widens behind its fins, it moves the margin 0.015 calibers lower acting at the fins'
    /// center of pressure and 0.054 acting a quarter of the way back along their root chord, by
    /// the note's own arithmetic (`docs/research/fin-body-interference.md` §5).
    /// A fin set whose root runs past its body's end ([`FINS_PAST_BODY_END_M`]), as that
    /// example's do, warns too. So the margin may read high.
    FinBodyCarryover,
    /// [#680](https://github.com/nrdptel/fusionspace-eridanus/issues/680): faster than sound, a
    /// flare's normal force rests on one measured flared body, NASA TN D-4865's model 2 (an
    /// 18.5° flare), against which HPR Sim's normal-force slope reads 1.9% low to 51.5% high from
    /// Mach 1.9 to 4.63 and its center of pressure sits from 0.088 calibers forward of the
    /// measured one to 0.046 aft (`docs/physics/aero.md`, *What a marched flare is worth*). A
    /// flare steeper than its corner's limit flies a rule checked against nothing. The sign is
    /// not measured, so the margin may read high or low.
    SupersonicFlare,
    /// [#681](https://github.com/nrdptel/fusionspace-eridanus/issues/681): faster than sound, a
    /// boattail's share of the normal force is Washington and Pettis's measured increment on the
    /// shock-expansion method's cylinder, within about 15% for conical boattails of 4° to 9.5°
    /// and unchecked on a whole rocket; a blunt tip flies a Newtonian cap checked on one
    /// sphere-cone, where the body's normal force reads 1.2% low to 32.1% high, and extrapolated
    /// to the Arcas Robin's power-series nose, 37.2% high at Mach 1.5 (`docs/physics/aero.md`).
    /// The sign is not measured, so the margin may read high or low.
    SupersonicBoattailOrBluntTip,
    /// [#2139](https://github.com/nrdptel/fusionspace-eridanus/issues/2139): re-implementations of
    /// the march HPR Sim flies faster than sound (NACA TN 3527's) put the center of pressure 0.16
    /// to 0.56 calibers aft of measured on cones with cylinders 4 to 5.1 calibers long, from Mach 1.4
    /// to 2.2, and HPR Sim's own march isn't yet flown on those bodies
    /// (`docs/research/steep-tip-body-measured.md`). A center of pressure aft of the true one reads
    /// the margin high ([`supersonic_body_issue_warnings`], past [`MARCHED_CP_MACH`]).
    MarchedCenterOfPressure,
    /// [#2140](https://github.com/nrdptel/fusionspace-eridanus/issues/2140): faster than sound the
    /// method takes a pointed nose tip's normal force from its cone tables, which run right up to
    /// the sonic angle, where the cone's surface flow turns sonic. Measured cones within 0.7° of
    /// it read 0.74 to 0.92 of the theory, so the tables overstate the tip's normal-force slope by
    /// 9% to 35% there; from there to 2.5° they read 0.81 to 1.09, so the slope reads 8% low to
    /// 23% high (`docs/research/steep-cone-near-sonic.md` §2). That moves the nose's center of
    /// pressure, the tip's own unscored, so which way the margin errs isn't known
    /// ([`supersonic_body_issue_warnings`], [`NEAR_SONIC_CONE_RAD`]).
    ConeTableNearSonic,
    /// [#672](https://github.com/nrdptel/fusionspace-eridanus/issues/672): a normal-force table of
    /// the flight's own, as read from a RASAero II export. One real export has been flown, to
    /// Mach 0.75; past the table's last angle of attack, and at 0° faster than Mach 1.3, HPR Sim
    /// assumes its values (`docs/physics/aero.md`, *The normal force from RASAero II*). The sign
    /// is not measured, so the margin may read high or low.
    ImportedNormalForceTable,
    /// [#1777](https://github.com/nrdptel/fusionspace-eridanus/issues/1777): a shoulder that runs
    /// past the end of the body part it fits into, or through a rigid part inside it, can't be
    /// built as drawn, yet its mass and the other part's fly where they are drawn. So a center of
    /// gravity taken from the parts, and with it the margin, may read high or low.
    ShoulderOutOfPlace,
    /// [#741](https://github.com/nrdptel/fusionspace-eridanus/issues/741): a parachute flies one
    /// drag coefficient at every speed, where a real canopy's changes with its speed and its
    /// lines (Knacke's speed curves), so a main's descent time and drift, or its landing energy,
    /// can read low.
    CanopyDragAtSpeed,
    /// [#756](https://github.com/nrdptel/fusionspace-eridanus/issues/756): under an open device the
    /// descent leaves out the airframe's own drag, so the descent time and drift read short.
    AirframeDragUnderDevice,
    /// [#2133](https://github.com/nrdptel/fusionspace-eridanus/issues/2133): a device that opened
    /// earlier and stays attached when a later one on its body opens, as a drogue beside a main,
    /// adds its whole drag area to the pair. A research note estimates a drogue under an open main
    /// adds about 80% of its own drag (50% to 90%), so a typical design lands about 1% faster than
    /// flown (0.5% to 2.7%), and √(1+r) times faster if it adds nothing, 9.5% at a drag-area ratio
    /// r of 0.2 (`docs/research/drogue-beside-main-drag.md`). So the descent rate reads low, the
    /// side that flatters ([`recovery_issue_warnings`]).
    DrogueBesideMain,
    /// [#1811](https://github.com/nrdptel/fusionspace-eridanus/issues/1811): a canopy on Knacke's
    /// fill constant ([`crate::Inflation::FillConstant`]) fills over a time fixed from its
    /// airspeed at line stretch, not over his filling distance of n nominal diameters, so one
    /// deployed near rest falls almost drag-free for a long stretch: the descent's time and drift
    /// read short, the side that flatters ([`recovery_issue_warnings`]). `hpr sim` and an
    /// OpenRocket file's flight open at once, so only a library flight given the law meets it.
    FillTimeFromLineStretch,
    /// [#1165](https://github.com/nrdptel/fusionspace-eridanus/issues/1165): neither streamer
    /// correlation takes pleats, which slow a streamer's fall, and a rolled streamer falls faster
    /// than the default predicts.
    PleatedStreamer,
    /// [#1264](https://github.com/nrdptel/fusionspace-eridanus/issues/1264): a model flown outside
    /// its fit with no note: a streamer past the ranges its correlation was fitted over, or a
    /// motor that flies its thrust curve as measured at every air pressure
    /// ([`IssueDetail::PastFits`]).
    PastItsFit,
    /// [#666](https://github.com/nrdptel/fusionspace-eridanus/issues/666): a booster, middle or
    /// parallel stage dropped at a separation flies on as a point under its own devices' drag, a
    /// flight no log of a dropped part has checked (evidence row G13), so its peak, descent and
    /// landing may read high or low.
    DroppedPartUnchecked,
    /// [#673](https://github.com/nrdptel/fusionspace-eridanus/issues/673): a pushed piece left a
    /// body with no attitude of its own, so the push's direction was taken from the body's flight
    /// through the air, an assumption no logged deployment has checked (evidence row G20).
    PushDirectionAssumed,
    /// [#1813](https://github.com/nrdptel/fusionspace-eridanus/issues/1813): a motor's ejection
    /// delay is timed from its thrust curve's last point
    /// ([`hpr_motor::SolidMotor::burnout_time_s`]), where NFPA 1125 §7.8.4 and the certifiers
    /// start it as the thrust falls below 5% of peak ([`hpr_motor::ThrustCurve::burn_window_s`]):
    /// on the 924 catalog motors' default curves a median 0.067 s later, up to 3.65 s
    /// (`docs/research/delay-clock-start.md`). So a charge on the delay fires that much late, and
    /// the optimum delay reads that much short: the deployment speed reads low where the charge
    /// fires near or before apogee, the side that flatters, and high well after it
    /// ([`IssueDetail::DelayClock`], [`delay_clock_issue_warnings`]).
    DelayFromCurveEnd,
    /// [#1038](https://github.com/nrdptel/fusionspace-eridanus/issues/1038): the opening shock is
    /// flown on an inflation law no hobby opening has checked; logged section peaks put the
    /// default instant opening below the measured peak on some flights and above it on others.
    OpeningLoadUnmeasured,
    /// [#1424](https://github.com/nrdptel/fusionspace-eridanus/issues/1424): a stage on the axis
    /// whose overrides state its mass or its center of gravity and leave its parts in place
    /// ([`hpr_design::StageOverrideRule::PartsInPlace`]) is weighed as one body at its center.
    /// OpenRocket 24.12 sums its parts where the design puts them beside a point at that center,
    /// so with a motor aboard, beside an added mass and a center that covers the parts, HPR Sim's
    /// inertia across the axis is 1.6% under OpenRocket's at launch on its probe design. Neither is measured on a flying rocket.
    /// It names [#2078](https://github.com/nrdptel/fusionspace-eridanus/issues/2078) too: under a
    /// mass that covers the parts, with a motor aboard, no probe has measured OpenRocket's sum on
    /// a stage on the axis, which may exceed HPR Sim's inertia by `m (x − X)²`.
    StageCenterInertia,
    /// [#1432](https://github.com/nrdptel/fusionspace-eridanus/issues/1432): a parallel stage whose
    /// overrides state its mass or center of gravity and leave its parts in place is weighed as
    /// one body. OpenRocket 24.12 sums each booster where the design puts it beside a point at
    /// the stage's center, counting the boosters' mass twice under a mass that covers them. On
    /// its probes the override adds less to HPR Sim's inertia across the axis than to
    /// OpenRocket's, by 0.070% to 4.673% of OpenRocket's. Neither is measured on a flying rocket.
    ParallelStageInertia,
    /// [#2073](https://github.com/nrdptel/fusionspace-eridanus/issues/2073): a motor's thrust is
    /// corrected for the air's pressure from a test stand taken to be at standard sea-level
    /// pressure ([`hpr_motor::motor::STANDARD_SEA_LEVEL_PRESSURE_PA`]), the stand-in every `.ork`
    /// motor with a nozzle exit flies, as OpenRocket's own flights take it. No motor file records
    /// where its curve was measured: a stand above sea level measured it in thinner air, so the
    /// thrust, and with it the rail-exit speed, reads high ([`IssueDetail::StandPressure`]).
    AssumedStandPressure,
    /// [#1201](https://github.com/nrdptel/fusionspace-eridanus/issues/1201): a design with no rail
    /// button or launch lug leaves the rail when its aft end passes the top, as from a tower
    /// ([`crate::rail::Guides::exit_travel_m`]). On a rail or a rod its last guide, forward of
    /// the aft end, leaves first, so the rail-exit speed is an upper bound: it reads high. That
    /// holds while the rocket still speeds up on the rail; one whose thrust falls below its weight
    /// and friction before the top would leave slower on the longer travel, the safe side. The
    /// message names [#2114](https://github.com/nrdptel/fusionspace-eridanus/issues/2114), whose
    /// flattering part is a guideless design's printed speed.
    NoRailGuides,
    /// [#1236](https://github.com/nrdptel/fusionspace-eridanus/issues/1236): a motor lit after
    /// the flight's apogee. The apogee is its first peak, where recovery set for apogee fires;
    /// a second climb above it is in [`crate::FlightSummary::max_height_after_late_ignition_m`]
    /// and the flight's highest height ([`highest_height_m`]), not in the apogee, so the apogee
    /// reads low ([`IssueDetail::LateIgnitions`]).
    MotorLitAfterApogee,
    /// [#2124](https://github.com/nrdptel/fusionspace-eridanus/issues/2124): a motor lit on a
    /// flight begun in the air on its way down, with no apogee before it. With no apogee to count
    /// from it isn't listed as lit after the apogee, so [`Self::MotorLitAfterApogee`] doesn't
    /// fire, and the height the flight began from is in neither the apogee nor
    /// [`highest_height_m`]. Where the flight began higher than it climbs after the ignition,
    /// both read low, the side that flatters a ceiling ([`late_ignition_issue_warnings`]).
    LitWithoutApogee,
    /// [#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670): a sustainer whose static
    /// margin, or whose margin at the flight's own Mach number, falls below zero after the stages
    /// part, or whose pitching moment turns it away from its path where HPR Sim can give no static
    /// margin. No logged flight checks how HPR Sim flies an
    /// unstable sustainer, and its flights of one differ off a rod and off a rail, untraced
    /// ([`IssueDetail::SustainerMargin`]).
    UnstableSustainer,
    /// [#1538](https://github.com/nrdptel/fusionspace-eridanus/issues/1538): an angle of attack
    /// past [`OFF_RAIL_ANGLE_RAD`] in the tip-off or the first second off the rail, where a
    /// crosswind turns the rocket. HPR Sim's normal force there is 1.23 to 2.71 times RocketPy's, and nothing measured
    /// on a whole hobby rocket says which is nearer ([`IssueDetail::OffRailAngle`]).
    OffRailAngleOfAttack,
    /// [#2135](https://github.com/nrdptel/fusionspace-eridanus/issues/2135): the rail guides' play
    /// and the launcher's own motion are left out of how the rocket leaves the rail. In missile
    /// tests they set the turn off the rail, 0 to 3.5 times gravity's pivot alone; on rigid hobby
    /// clamps a sketch gives up to 0.4° and 1.0°/s more down range. So a tilted rail's turn reads
    /// low, and a landing area drawn from it too small, the side that flatters; a soft mount is
    /// unbounded (`docs/research/launcher-tip-off-measured.md`). A flight that leaves a tilted
    /// rail meets it ([`launch_issue_warnings`]).
    RailPlayLeftOut,
    /// [#595](https://github.com/nrdptel/fusionspace-eridanus/issues/595): air from a weather
    /// profile whose levels give no humidity, as an ERA5 profile's never do
    /// ([`hpr_atmos::Atmosphere::table_without_humidity`]), is flown dry. On a humid day dry air
    /// is denser than the real air, so the apogee reads low: 0.08% to 0.65% for three air states
    /// a research note works out (`docs/research/era5-surface-temperature.md` §4).
    DryProfileAir,
    /// [#890](https://github.com/nrdptel/fusionspace-eridanus/issues/890): a wind from a table,
    /// as a weather profile's is, holds its lowest level's wind below that level and runs in
    /// straight lines between levels. Near the ground the real wind curves, slowest at the
    /// ground, and no power or log law joins the table there, so the wind the rocket leaves the
    /// rail into is the table's. Which way that moves the drift and the apogee isn't measured.
    WindTableNearGround,
    /// [#1033](https://github.com/nrdptel/fusionspace-eridanus/issues/1033): the roll damping
    /// below Mach 1.5, which no committed comparison checks. On the Basic Finner, public tunnel
    /// sets put HPR Sim's 66% to 99% high at Mach 0.22, so the roll rate canted fins drive reads
    /// low ([`roll_issue_warnings`]). Every flight is subsonic for a time, so it holds at any
    /// speed. It names [#2138](https://github.com/nrdptel/fusionspace-eridanus/issues/2138) too:
    /// on median fin shapes at Mach 0.3, against a vortex lattice and measured spins, the roll
    /// model reads the spin about 22% low and the damping 78% high (90% at Mach 0.8), the same
    /// side (`docs/research/fin-cant-spin-and-damping-measured.md`).
    SubsonicRollDamping,
    /// [#1348](https://github.com/nrdptel/fusionspace-eridanus/issues/1348): the roll damping
    /// past Mach 1.5, 11.7% to 27.5% high against the Basic Finner's in NOL's wind tunnel, Mach
    /// 1.53 to 2.76, and scored on no range curve there but DREV's. Near Mach 1.5 the roll forcing
    /// reads high too, so which way the roll rate canted fins drive errs there isn't settled; from
    /// Mach 2.3 it reads low or about right ([`roll_issue_warnings`]). It names
    /// [#2080](https://github.com/nrdptel/fusionspace-eridanus/issues/2080) too: on the Basic
    /// Finner's rectangular fins, HPR Sim's rule halving the load inside each fin tip's Mach cone
    /// alone adds 16.9% to the damping at Mach 1.53, of the 27.5% excess, and 6.6% of 16.5% at
    /// 2.03, over NACA Report 925's linear theory for a rolling rectangle, so it is the larger
    /// part near Mach 1.5
    /// (`docs/research/fin-cant-spin-and-damping-measured.md` §4).
    SupersonicRollDamping,
    /// [#2137](https://github.com/nrdptel/fusionspace-eridanus/issues/2137): the pitch damping,
    /// which slows the rocket's swing about its path, reads low against finned test bodies: 4% to
    /// 30% below Mach 0.97 on the wire and INCAS sets, and 3% to 56% on the Air Force Finner, worst
    /// near Mach 1.05, but for DRDC's three points near Mach 0.7 to 0.8, which it puts down to
    /// possible fin damage: two are undamped, and HPR Sim reads above the third. DRDC's 2000 range fits
    /// of the Basic Finner go the other way: 40% and 46% above them near Mach 0.64 and 0.77
    /// (`docs/research/finner-pitch-damping-subsonic.md`). No committed comparison scores those
    /// sets yet. Past [`PITCH_DAMPING_NEAR_SONIC_MACH`] the warning names
    /// [#2136](https://github.com/nrdptel/fusionspace-eridanus/issues/2136) too: on the Basic
    /// Finner from Mach 1.06 to 1.14 HPR Sim's reads 14% to 44% above DREV's fits and up to 86%
    /// above BRL's 1955 rounds, the side that flatters (its round 59, whose magnet had lost its
    /// field by Report 934's Table II, is left out), and 22% to 41% below DRDC's 2000 fits, cause
    /// not found (`docs/research/basic-finner-damping-split-near-mach-1.md`)
    /// ([`pitch_damping_issue_warnings`]).
    PitchDampingReadsLow,
    /// [#1521](https://github.com/nrdptel/fusionspace-eridanus/issues/1521): the rotational
    /// equations take the launch frame as inertial, so the Earth's rate enters a flight only
    /// through the Coriolis force on its center of gravity ([ADR-011][adr-011]). The attitude
    /// relative to the ground may drift by about the Earth's rate, 0.0042°/s, where the air barely
    /// turns the rocket, and a tumbling body's rates by more: 3.9 times it in 30 s on NASA's
    /// check case 2 ([`earth_rate_issue_warnings`]).
    ///
    /// [adr-011]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0011-rigid-body-flight-equations-of-motion.md
    EarthRateLeftOut,
    /// [#1984](https://github.com/nrdptel/fusionspace-eridanus/issues/1984): the fin-body
    /// junction's drag, left out (#69), turns unfavorable in Hoerner's correlation on fins thicker
    /// than about 7% of their root chord ([`THICK_FIN_JUNCTION_RATIO`]), so there leaving it out
    /// reads the drag low, not high: the apogee and top speed high, and where a fixed delay fires
    /// soon after apogee the deployment speed low. No measurement sizes it on a hobby fin
    /// ([`issue_warnings`]).
    ThickFinJunctionDrag,
}

/// Which of a flight's numbers a known issue bears on.
///
/// Not `#[non_exhaustive]`, unlike [`KnownIssue`]: a caller that names each kind, as the command
/// line's output and the Python binding do through [`IssueKind::name`], must meet a new one when
/// it compiles, rather than print it as another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueKind {
    /// The drag: the apogee, the top speed, the drift, the flutter margin.
    Drag,
    /// The stability margin and the center of pressure.
    Stability,
    /// The flight's path, through something other than the drag or the margin, such as a
    /// moment, the damping or the wind: the apogee and the drift. It also covers the top Mach
    /// number (#1019) and the rail-exit speed (#1201, #2073). Some other warnings start
    /// or turn at a Mach number, and the envelope's bands end at one, so a flight whose top Mach
    /// number reads low may be past an edge it seems to fall short of.
    Flight,
}

impl IssueKind {
    /// Every kind, in the order declared.
    pub const ALL: [Self; 3] = [Self::Drag, Self::Stability, Self::Flight];

    /// The kind's name, as it serializes: `"drag"`, `"stability"` or `"flight"`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Drag => "drag",
            Self::Stability => "stability",
            Self::Flight => "flight",
        }
    }
}

impl KnownIssue {
    /// The issue's number on GitHub.
    #[must_use]
    pub fn number(self) -> u32 {
        match self {
            Self::TransonicNoseDrag => 67,
            Self::BaseDrag => 68,
            Self::SharpFinDrag => 70,
            Self::SteepBoattailDrag => 72,
            Self::SupersonicPressureDrag => 222,
            Self::RadiusStepFallback => 87,
            Self::LongLipFallback => 120,
            Self::FlareFallback => 2127,
            Self::OtherShapeFallback => 2169,
            Self::SteepTipFallback => 121,
            Self::MarginReadsHigh => 172,
            Self::TransonicCenterOfPressure => 1198,
            Self::SubsonicCenterOfPressure => 1290,
            Self::ForwardSweptFinSlope => 64,
            Self::SubsonicBoattailDrag => 73,
            Self::FinSetsAtOneStation => 325,
            Self::TurbulentFriction => 18,
            Self::FreeformFinCenterOfPressure => 326,
            Self::BoosterAirframeDrag => 179,
            Self::DragFreeSeparatedPart => 354,
            Self::BuiltCenterOfGravityOffAxis => 2134,
            Self::OffAxisCenterOfGravity => 219,
            Self::SinglePodMoment => 213,
            Self::BodyDampingStation => 106,
            Self::NearCalmWindDirection => 8,
            Self::FinEdgeDrag => 858,
            Self::FinInterferenceDrag => 69,
            Self::SquareTrailingEdgeDrag => 1514,
            Self::RailButtonScrewDrag => 870,
            Self::StepDrag => 864,
            Self::BoattailBaseDrag => 1572,
            Self::OgiveWaveDrag => 706,
            Self::BaseDragRule => 913,
            Self::SupersonicWholeDrag => 1513,
            Self::TopMachReadsLow => 1019,
            Self::FinSetBehindAnother => 730,
            Self::TubeFinDrag => 228,
            Self::TubeFinNormalForce => 679,
            Self::FinBodyCarryover => 1020,
            Self::SupersonicFlare => 680,
            Self::ConeTableNearSonic => 2140,
            Self::MarchedCenterOfPressure => 2139,
            Self::SupersonicBoattailOrBluntTip => 681,
            Self::ImportedNormalForceTable => 672,
            Self::ShoulderOutOfPlace => 1777,
            Self::CanopyDragAtSpeed => 741,
            Self::DrogueBesideMain => 2133,
            Self::FillTimeFromLineStretch => 1811,
            Self::AirframeDragUnderDevice => 756,
            Self::PleatedStreamer => 1165,
            Self::PastItsFit => 1264,
            Self::DroppedPartUnchecked => 666,
            Self::DelayFromCurveEnd => 1813,
            Self::PushDirectionAssumed => 673,
            Self::OpeningLoadUnmeasured => 1038,
            Self::StageCenterInertia => 1424,
            Self::ParallelStageInertia => 1432,
            Self::AssumedStandPressure => 2073,
            Self::NoRailGuides => 1201,
            Self::LitWithoutApogee => 2124,
            Self::MotorLitAfterApogee => 1236,
            Self::UnstableSustainer => 670,
            Self::RailPlayLeftOut => 2135,
            Self::OffRailAngleOfAttack => 1538,
            Self::DryProfileAir => 595,
            Self::WindTableNearGround => 890,
            Self::SubsonicRollDamping => 1033,
            Self::PitchDampingReadsLow => 2137,
            Self::SupersonicRollDamping => 1348,
            Self::EarthRateLeftOut => 1521,
            Self::ThickFinJunctionDrag => 1984,
        }
    }

    /// Which numbers the issue bears on: the margin and center of pressure for #64, #87, #120,
    /// #121, #172, #325, #326, #672, #679, #680, #681, #730, #1020, #1198, #1290, #2127, #2139,
    /// #2140 and #2169, and the margin
    /// by its center of gravity for #1777; the flight's path for #8, #106, #213, #219, #1424 and
    /// #1432, whose signs depend on the case ([ADR-201][adr-201]), for #1019, the top Mach number, and
    /// for #1264, whose models are a streamer's drag and a motor's thrust, for #2073, a motor's
    /// thrust, for #1201, the rail-exit speed, for #666 and #673, a dropped part's
    /// flight and a pushed piece's path, for #670, #1236, #1538 and #2124, the flight's path after a
    /// split, a late ignition and the rail, for #2134 and #2135, the launch's, for #2137, the pitch
    /// damping, and for #1813, a charge on a motor's delay; the drag
    /// for the rest, the descent's
    /// (#741, #756, #1165, #2133) and the opening shock's (#1038) among them.
    ///
    /// [adr-201]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0201-the-unknown-signs.md
    #[must_use]
    pub fn kind(self) -> IssueKind {
        match self {
            Self::RadiusStepFallback
            | Self::ConeTableNearSonic
            | Self::MarchedCenterOfPressure
            | Self::FlareFallback
            | Self::OtherShapeFallback
            | Self::LongLipFallback
            | Self::SteepTipFallback
            | Self::MarginReadsHigh
            | Self::TransonicCenterOfPressure
            | Self::SubsonicCenterOfPressure
            | Self::ForwardSweptFinSlope
            | Self::FinSetsAtOneStation
            | Self::FreeformFinCenterOfPressure
            | Self::FinSetBehindAnother
            | Self::TubeFinNormalForce
            | Self::FinBodyCarryover
            | Self::SupersonicFlare
            | Self::SupersonicBoattailOrBluntTip
            | Self::ImportedNormalForceTable
            | Self::ShoulderOutOfPlace => IssueKind::Stability,
            Self::OffAxisCenterOfGravity
            | Self::LitWithoutApogee
            | Self::DelayFromCurveEnd
            | Self::RailPlayLeftOut
            | Self::BuiltCenterOfGravityOffAxis
            | Self::PitchDampingReadsLow
            | Self::SinglePodMoment
            | Self::BodyDampingStation
            | Self::NearCalmWindDirection
            | Self::TopMachReadsLow
            | Self::PastItsFit
            | Self::DroppedPartUnchecked
            | Self::PushDirectionAssumed
            | Self::StageCenterInertia
            | Self::ParallelStageInertia
            | Self::AssumedStandPressure
            | Self::NoRailGuides
            | Self::MotorLitAfterApogee
            | Self::UnstableSustainer
            | Self::OffRailAngleOfAttack
            | Self::DryProfileAir
            | Self::WindTableNearGround
            | Self::SubsonicRollDamping
            | Self::SupersonicRollDamping
            | Self::EarthRateLeftOut => IssueKind::Flight,
            Self::TransonicNoseDrag
            | Self::DrogueBesideMain
            | Self::FillTimeFromLineStretch
            | Self::BaseDrag
            | Self::SharpFinDrag
            | Self::SteepBoattailDrag
            | Self::SupersonicPressureDrag
            | Self::SubsonicBoattailDrag
            | Self::TurbulentFriction
            | Self::BoosterAirframeDrag
            | Self::DragFreeSeparatedPart
            | Self::FinEdgeDrag
            | Self::FinInterferenceDrag
            | Self::ThickFinJunctionDrag
            | Self::SquareTrailingEdgeDrag
            | Self::RailButtonScrewDrag
            | Self::StepDrag
            | Self::BoattailBaseDrag
            | Self::OgiveWaveDrag
            | Self::BaseDragRule
            | Self::SupersonicWholeDrag
            | Self::TubeFinDrag
            | Self::CanopyDragAtSpeed
            | Self::AirframeDragUnderDevice
            | Self::PleatedStreamer
            | Self::OpeningLoadUnmeasured => IssueKind::Drag,
        }
    }

    /// Whether the issue is about the margin and center of pressure (#64, #87, #120, #121, #172,
    /// #325, #326, #672, #679, #680, #681, #730, #1020, #1198, #1290, #2127, #2139, #2140, #2169) or its
    /// center of gravity
    /// (#1777) rather than drag or the flight's path ([`Self::kind`]).
    #[must_use]
    pub fn is_stability(self) -> bool {
        self.kind() == IssueKind::Stability
    }

    /// Whether the issue has a Mach condition, so its message quotes the flight's top speed:
    /// every one but #73, #858, #864 and #1572 (any flight is subsonic for a time), #18, #172,
    /// #228, #325, #326, #679, #730, #870 and #1777, which hold at any speed, #179, #354, #666 and
    /// #673, which are a separated part's or a pushed piece's,
    /// #741, #756, #1038, #1165, #2133, #1811, #1264, #1813 and #2073, which are the descent's
    /// and the motor's, #1984, a fin's thickness, #1201, which is the rail's, #670,
    /// #1236, #1538 and #2124, which are the
    /// path's, #2134 and #2135, which are the launch's,
    /// #595 and #890, which are the weather's, #1033, the roll damping below Mach 1.5, which any
    /// flight is for a time, #1521, the Earth's rate,
    /// and #8, #213, #219, #1424 and #1432, which are the wind's and the rocket's at any speed.
    /// #69 and #913
    /// hold at any speed too, but their messages turn at [`FIN_JUNCTION_HIGH_TOP_MACH`] and
    /// [`BASE_RULE_HIGH_MACH`], so they quote it; so does #1019, whose subject is the top Mach
    /// number itself, and #672, whose message gives the Mach numbers its table's evidence ends at.
    #[must_use]
    pub fn has_mach_condition(self) -> bool {
        !matches!(
            self,
            Self::MarginReadsHigh
                | Self::LitWithoutApogee
                | Self::DelayFromCurveEnd
                | Self::DrogueBesideMain
                | Self::FillTimeFromLineStretch
                | Self::ThickFinJunctionDrag
                | Self::RailPlayLeftOut
                | Self::BuiltCenterOfGravityOffAxis
                | Self::SubsonicBoattailDrag
                | Self::FinSetsAtOneStation
                | Self::FinSetBehindAnother
                | Self::TubeFinDrag
                | Self::TubeFinNormalForce
                | Self::TurbulentFriction
                | Self::FreeformFinCenterOfPressure
                | Self::BoosterAirframeDrag
                | Self::DragFreeSeparatedPart
                | Self::OffAxisCenterOfGravity
                | Self::SinglePodMoment
                | Self::NearCalmWindDirection
                | Self::FinEdgeDrag
                | Self::RailButtonScrewDrag
                | Self::StepDrag
                | Self::BoattailBaseDrag
                | Self::ShoulderOutOfPlace
                | Self::CanopyDragAtSpeed
                | Self::AirframeDragUnderDevice
                | Self::PleatedStreamer
                | Self::PastItsFit
                | Self::DroppedPartUnchecked
                | Self::PushDirectionAssumed
                | Self::OpeningLoadUnmeasured
                | Self::StageCenterInertia
                | Self::ParallelStageInertia
                | Self::AssumedStandPressure
                | Self::NoRailGuides
                | Self::MotorLitAfterApogee
                | Self::UnstableSustainer
                | Self::OffRailAngleOfAttack
                | Self::DryProfileAir
                | Self::WindTableNearGround
                | Self::SubsonicRollDamping
                | Self::EarthRateLeftOut
        )
    }

    /// The issue's address.
    #[must_use]
    pub fn url(self) -> String {
        format!(
            "https://github.com/nrdptel/fusionspace-eridanus/issues/{}",
            self.number()
        )
    }
}

/// A known issue a flight meets, with the flight's top Mach number and the parts whose shape
/// meets its condition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IssueWarning {
    /// Which issue.
    pub issue: KnownIssue,
    /// The flight's top Mach number.
    pub max_mach: Peak,
    /// The ids of the parts whose shape meets the issue's condition, in the layout's order;
    /// empty for base drag ([`KnownIssue::BaseDrag`], [`KnownIssue::BaseDragRule`]), friction
    /// ([`KnownIssue::TurbulentFriction`]) and the whole drag faster than sound
    /// ([`KnownIssue::SupersonicWholeDrag`]), which every rocket has, for the issues that name no
    /// part (#121, #172, #179, #354, #666, #672, #673, #1019, #1198, #1290, #2169, the descent's
    /// #741, #756, #1038 and #1165, and the motor's #1264 and #2073),
    /// for the wind's (#8, [`KnownIssue::NearCalmWindDirection`]) and the center of gravity's (#219,
    /// [`KnownIssue::OffAxisCenterOfGravity`]), which are no part's, and for a design with no
    /// guides (#1201, [`KnownIssue::NoRailGuides`]), for an unstable sustainer (#670) and an
    /// angle off the rail (#1538), for the weather's (#595, #890), for the Earth's rate
    /// (#1521), the pitch damping (#2137), the launch's (#2134, #2135) and a drogue beside a main
    /// (#2133). For the roll damping (#1033, #1348) it holds the canted fin sets. For a late
    /// ignition (#1236, #2124) it holds the mounts of the motors lit late, and for a charge on a
    /// motor's delay (#1813) the mounts of the motors whose delay fired one. For a flare the method
    /// doesn't take (#2127) it holds the flare, and for the march's center of pressure and a tip
    /// near its sonic angle (#2139, #2140) the nose. For a stage's inertia (#1424, #1432) it
    /// holds the ids of the stages whose overrides meet the condition.
    pub parts: Vec<String>,
    /// The flight's own figures the message quotes, for the issues that have them (#8, #106, #219,
    /// #670, #1236, #1264, #1538, #1813, #2073), and whether a motor burned, for #913; `None` for the rest, and in a
    /// record saved before they were kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<IssueDetail>,
}

/// The flight's own figures an issue's message quotes, or a fact about the flight it turns on
/// ([`IssueWarning::detail`]).
///
/// The figures are plain numbers, as a [`Peak`]'s are: one that isn't a number (a NaN distance or
/// Mach number, which warns rather than hide a warning) serializes as `null`, as `serde_json`
/// writes any NaN, and a record holding one doesn't read back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum IssueDetail {
    /// #219: how far the center of gravity sits from the rocket's axis, m: the largest of its
    /// distances at the instants sampled on each vehicle the flight flew
    /// ([`center_of_gravity_issue_warnings`], [`crate::FlownVehicle::mass_samples`]).
    CenterOfGravityOffset {
        /// The distance, m.
        offset_m: f64,
    },
    /// #106: the supersonic join of each vehicle the flight flew that passed its join's start,
    /// in the flight's order ([`body_station_issue_warnings`]).
    SupersonicJoins {
        /// The joins, one per vehicle that meets the issue.
        joins: Vec<SupersonicJoin>,
    },
    /// #8: the spans of the wind's table that swing the direction inside the flight's heights,
    /// lowest first.
    DirectionTurns {
        /// The spans, each with its two levels.
        turns: Vec<DirectionTurn>,
    },
    /// #913: a motor burned in the flight, so its case came off the base, and the message names
    /// #633 and #667 ([`base_rule_issue_warnings`]). A flight with no motor burning has no detail.
    MotorBurned,
    /// #1264: what the flight flew past its fit ([`fit_issue_warnings`]).
    PastFits {
        /// Each streamer that opened past a range its correlation was fitted over, in the
        /// flight's devices' order.
        streamers: Vec<StreamerPastFit>,
        /// Whether a motor burned that flies its thrust curve as measured, at every air pressure:
        /// one with no nozzle, or no test-stand pressure, given
        /// ([`hpr_motor::Nozzle::reference_pressure_pa`]).
        motor_curve_as_measured: bool,
    },
    /// #2073: the widest nozzle exit among the motors, not set to fail, of a flight in which a
    /// motor burned, whose thrust is corrected from the stand-in sea-level test stand
    /// ([`assumed_stand_pressure`]).
    StandPressure {
        /// The exit's area, m².
        exit_area_m2: f64,
    },
    /// #1813: how long after the 5%-of-peak burn end the curve's last point comes, s, on the motor
    /// whose fired delay has the longest such tail ([`delay_clock_issue_warnings`]).
    DelayClock {
        /// The gap, s.
        gap_s: f64,
    },
    /// #1236: the motors lit after the apogee, in the order they lit, and the flight's heights
    /// ([`late_ignition_issue_warnings`]).
    LateIgnitions {
        /// Each motor lit after the apogee.
        motors: Vec<LateMotor>,
        /// The apogee's height above the launch site, m.
        apogee_m: f64,
        /// The highest the center of mass reached from the first of them on, m above the launch
        /// site ([`crate::FlightSummary::max_height_after_late_ignition_m`]), or any body that
        /// split from the flight after it, if higher.
        highest_m: f64,
    },
    /// #670: the sustainer's least margin after the split: its static one
    /// ([`crate::FlightSummary::min_sustainer_static_margin_cal`]) when that is below zero, else
    /// the one at the flight's own Mach number
    /// ([`crate::FlightSummary::min_sustainer_flight_margin_cal`], [`sustainer_issue_warnings`]).
    SustainerMargin {
        /// The margin, calibers.
        margin_cal: f64,
        /// When, s after launch.
        time_s: f64,
        /// Whether it is the margin at the flight's own Mach number. `false`, the static margin,
        /// in a warning written before this field was.
        #[serde(default)]
        at_flight_mach: bool,
    },
    /// #1538: the largest angle of attack in the tip-off and the first second off the rail
    /// ([`crate::FlightSummary::max_angle_of_attack_off_rail_rad`], [`off_rail_issue_warnings`]).
    OffRailAngle {
        /// The angle, rad.
        angle_rad: f64,
        /// When, s after launch.
        time_s: f64,
    },
}

/// A motor lit after the flight's apogee ([`IssueDetail::LateIgnitions`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LateMotor {
    /// The motor's designation, as its mount carries it ([`hpr_design::MountedMotor::designation`]).
    pub designation: String,
    /// When it lit, s after launch.
    pub ignition_s: f64,
    /// How long after the apogee it lit, s.
    pub after_apogee_s: f64,
}

/// A streamer that opened past a range its correlation was fitted over
/// ([`IssueDetail::PastFits`]): the range it is furthest past, as the ratio of its value to the
/// range's nearer end.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StreamerPastFit {
    /// The device's name.
    pub device: String,
    /// The correlation it flies.
    pub model: StreamerModel,
    /// The quantity it is furthest past.
    pub quantity: StreamerQuantity,
    /// Its value of that quantity, in the quantity's SI unit
    /// ([`StreamerQuantity::unit`]).
    pub value: f64,
    /// How many of the correlation's other ranges it is also past.
    pub others: usize,
}

impl StreamerPastFit {
    /// The streamer `device` past the ranges of `model`'s fit, or `None` where it is inside every
    /// one: its shape from `length_m`, `width_m` and `surface_density_kg_m2`, and
    /// `speeds_m_s`, the slowest and the fastest it was seen to fall at once open, the fastest
    /// checked against the top of the fit's speeds and the slowest against the bottom. With no
    /// speeds (`None`), only its shape is checked. A quantity that isn't a number is past its
    /// range, so a broken one can't hide the warning; among those past, the furthest by the ratio
    /// of its value to the nearer end, a NaN first.
    #[must_use]
    pub fn of(
        device: &str,
        model: StreamerModel,
        [length_m, width_m, surface_density_kg_m2]: [f64; 3],
        speeds_m_s: Option<(f64, f64)>,
    ) -> Option<Self> {
        // How far past `low..=high` a value is: its ratio to the nearer end, at least one past
        // the range; infinite for a value that isn't a number, and `None` inside the range, its
        // ends included.
        let beyond = |v: f64, low: f64, high: f64| {
            if v.is_nan() {
                Some((v, f64::INFINITY))
            } else if v > high {
                Some((v, v / high))
            } else if v < low {
                Some((v, low / v))
            } else {
                None
            }
        };
        let past = |&(quantity, low, high): &(StreamerQuantity, f64, f64)| {
            let shape = |v: f64| beyond(v, low, high);
            let found = match quantity {
                StreamerQuantity::PlanformArea => shape(length_m * width_m),
                StreamerQuantity::AspectRatio => shape(length_m / width_m),
                StreamerQuantity::Length => shape(length_m),
                StreamerQuantity::Width => shape(width_m),
                StreamerQuantity::SurfaceDensity => shape(surface_density_kg_m2),
                StreamerQuantity::Speed => {
                    let (slowest_m_s, fastest_m_s) = speeds_m_s?;
                    [shape(fastest_m_s), shape(slowest_m_s)]
                        .into_iter()
                        .flatten()
                        .max_by(|a, b| a.1.total_cmp(&b.1))
                }
            };
            found.map(|(v, how_far)| (quantity, v, how_far))
        };
        let all: Vec<(StreamerQuantity, f64, f64)> =
            model.fitted_ranges().iter().filter_map(past).collect();
        let &(quantity, value, _) = all.iter().max_by(|a, b| a.2.total_cmp(&b.2))?;
        Some(Self {
            device: device.to_owned(),
            model,
            quantity,
            value,
            others: all.len() - 1,
        })
    }

    /// The range of [`Self::quantity`] in [`Self::model`]'s fit.
    fn range(&self) -> Option<(f64, f64)> {
        self.model
            .fitted_ranges()
            .iter()
            .find(|(quantity, _, _)| *quantity == self.quantity)
            .map(|&(_, low, high)| (low, high))
    }

    /// The sentence a warning gives it: its value, with US units in brackets, and how far past
    /// its range that is.
    fn sentence(&self) -> String {
        let shown = |value: f64| quantity_value(self.quantity, value);
        let span = self.range().map_or_else(String::new, |(low, high)| {
            // Rounded outward, so a value just past an end never reads as on it.
            let how_far = if self.value.is_nan() {
                "against".to_owned()
            } else if self.value > high {
                format!(
                    "{:.2} times the top of",
                    (self.value / high * 100.0).ceil() / 100.0
                )
            } else {
                format!(
                    "{:.2} of the bottom of",
                    (self.value / low * 100.0).floor() / 100.0
                )
            };
            format!(
                ", {how_far} the {} it was fitted over",
                quantity_range(self.quantity, low, high)
            )
        });
        let more = match self.others {
            0 => String::new(),
            1 => " It is past one more of its ranges.".to_owned(),
            n => format!(" It is past {n} more of its ranges."),
        };
        format!(
            "The streamer `{}` flies {} correlation with its {} at {}{span}.{more}",
            self.device,
            self.model.name(),
            self.quantity.name(),
            shown(self.value),
        )
    }
}

/// Square meters in a square inch, exactly.
const SQUARE_INCH_M2: f64 = 0.0254 * 0.0254;
/// Kilograms per square meter in an ounce per square yard, exactly: the avoirdupois ounce over
/// the square of the international yard.
const OUNCE_PER_SQUARE_YARD_KG_M2: f64 = 0.028_349_523_125 / (0.9144 * 0.9144);

/// A range of `quantity` a correlation was fitted over, `low` to `high`, as a warning gives it:
/// in SI alone, so the sentence that holds it stays under 40 words.
fn quantity_range(quantity: StreamerQuantity, low: f64, high: f64) -> String {
    let (low, high, unit) = match quantity {
        StreamerQuantity::PlanformArea => (format!("{low:.3}"), format!("{high:.3}"), " m²"),
        StreamerQuantity::AspectRatio => (tenth(low), tenth(high), ""),
        StreamerQuantity::Length | StreamerQuantity::Width => {
            (format!("{low:.2}"), format!("{high:.2}"), " m")
        }
        StreamerQuantity::SurfaceDensity => (whole(low * 1000.0), whole(high * 1000.0), " g/m²"),
        StreamerQuantity::Speed => (tenth(low), tenth(high), " m/s"),
    };
    format!("{low} to {high}{unit}")
}

/// A streamer's `value` of `quantity` as a warning gives it, in SI with US units in brackets
/// (ADR-210): square inches, inches, ounces per square yard, feet per second.
fn quantity_value(quantity: StreamerQuantity, value: f64) -> String {
    if value.is_nan() {
        return "an unknown value".to_owned();
    }
    match quantity {
        StreamerQuantity::PlanformArea => {
            format!("{value:.3} m² ({} in²)", whole(value / SQUARE_INCH_M2))
        }
        StreamerQuantity::AspectRatio => tenth(value),
        StreamerQuantity::Length | StreamerQuantity::Width => {
            format!("{value:.3} m ({} in)", tenth(value / 0.0254))
        }
        StreamerQuantity::SurfaceDensity => format!(
            "{} g/m² ({:.2} oz/yd²)",
            whole(value * 1000.0),
            value / OUNCE_PER_SQUARE_YARD_KG_M2
        ),
        StreamerQuantity::Speed => {
            format!("{} m/s ({} ft/s)", tenth(value), whole(value / FOOT_M))
        }
    }
}

/// Where one vehicle's supersonic join starts, and where its stations rejoin their centers of
/// pressure ([`IssueDetail::SupersonicJoins`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SupersonicJoin {
    /// Which vehicle: 0 for the launch stack, `k` for the sustainer the `k`-th powered
    /// separation handed the flight to ([`crate::Simulation::flown_vehicles`]).
    pub vehicle: usize,
    /// The join's start, Mach ([`hpr_aero::SupersonicBody::join_start_mach`]).
    pub join_start_mach: f64,
    /// The join's end, [`hpr_aero::SUPERSONIC_JOIN_WIDTH_MACH`] past its start, where every
    /// station is its part's center of pressure again; `None` where some station never is, at
    /// any speed past the start.
    pub join_end_mach: Option<f64>,
}

impl SupersonicJoin {
    /// The join's span as a message quotes it: `from Mach 1.20 to 1.50`, or `at every speed past
    /// Mach 1.20` for a join that never ends.
    fn span(&self) -> String {
        match self.join_end_mach {
            Some(end) => format!("from Mach {:.2} to {end:.2}", self.join_start_mach),
            None => format!("at every speed past Mach {:.2}", self.join_start_mach),
        }
    }

    /// The vehicle as a message names it.
    fn vehicle_name(&self) -> String {
        match self.vehicle {
            0 => "the launch stack".to_owned(),
            1 => "the sustainer after the first separation".to_owned(),
            k => format!("the sustainer after separation {k}"),
        }
    }
}

/// A height above the launch site in whole meters with feet in brackets, or "an unknown height"
/// for one that isn't a number.
fn height_text(height_m: f64) -> String {
    if height_m.is_finite() {
        format!("{} m ({} ft)", whole(height_m), whole(height_m / FOOT_M))
    } else {
        "an unknown height".to_owned()
    }
}

/// #1236's message: each motor lit after the apogee, with when, and where the rocket went from
/// there ([`IssueDetail::LateIgnitions`]).
fn late_ignition_message(detail: Option<&IssueDetail>) -> String {
    let Some(IssueDetail::LateIgnitions {
        motors,
        apogee_m,
        highest_m,
    }) = detail
    else {
        return "a motor lights after the apogee. The apogee printed is the first peak, and \
                recovery set for apogee fires there. A climb after the ignition isn't in it"
            .to_owned();
    };
    let lit: Vec<String> = motors
        .iter()
        .map(|motor| {
            format!(
                "{} at {} s, {} s after it",
                motor.designation,
                tenth(motor.ignition_s),
                tenth(motor.after_apogee_s)
            )
        })
        .collect();
    let first = format!(
        "{} after the apogee at {}: {}. The apogee printed is that first peak, and recovery set \
         for apogee fires there",
        if motors.len() == 1 {
            "a motor lights"
        } else {
            "motors light"
        },
        height_text(*apogee_m),
        lit.join("; ")
    );
    // Written out so a NaN height takes the side that warns of a higher top.
    let then = if *highest_m <= *apogee_m {
        format!(
            "From the ignition the rocket rises no higher than {}, below the apogee",
            height_text(*highest_m)
        )
    } else {
        format!(
            "From the ignition the rocket climbs to {}, above the apogee, so the apogee reads \
             low, the side that flatters a waiver's ceiling. The flight's top is that second \
             peak",
            height_text(*highest_m)
        )
    };
    format!("{first}. {then}")
}

/// A distance in millimeters, to three decimals; a smaller one as under a thousandth of one, and
/// one that isn't a number as unknown.
fn millimeters(distance_m: f64) -> String {
    let mm = distance_m * 1000.0;
    if !mm.is_finite() {
        "an unknown distance".to_owned()
    } else if mm < 0.001 {
        "under 0.001 mm".to_owned()
    } else {
        format!("{mm:.3} mm")
    }
}

impl IssueWarning {
    /// The issue's number on GitHub.
    #[must_use]
    pub fn number(&self) -> u32 {
        self.issue.number()
    }

    /// What the issue means for this flight, in a sentence or two, with which way its numbers
    /// lean.
    #[must_use]
    pub fn message(&self) -> String {
        let mach = self.max_mach.value;
        // One sentence, so it stays under a note's condition ("If these fins are sharp, ...").
        let low = "the apogee, top speed and drift read low, and the flutter margin and largest \
                   dynamic pressure look better than they are";
        // Drag that reads low: the real rocket tops out sooner, so a charge fired soon after the
        // printed apogee meets it already falling (the sort's §2).
        let high = "the apogee and top speed read high, and where a fixed delay fires soon after \
                    apogee the deployment speed reads low";
        let what = match self.issue {
            KnownIssue::TransonicNoseDrag => format!(
                "a cone-like nose's or shoulder's pressure drag reads high from Mach \
                 {TRANSONIC_NOSE_DRAG_MACH} (about twice a measured cone's at Mach 0.85, still \
                 +15% at 1.5). On MIL-HDBK-762's 3:1 tangent ogive HPR Sim gives 0.006 at Mach 0.7, \
                 where the handbook has 0. HPR Sim's nose drag is about 9 times the handbook's \
                 0.007 at Mach 0.9, 3 times its value at Mach 1 and twice at 1.1 (#1828). So {low}"
            ),
            KnownIssue::BaseDrag => {
                let mut what = format!(
                    "base drag reads high from Mach {BASE_DRAG_HIGH_MACH} to \
                     {BASE_DRAG_HIGH_TOP_MACH} (0.225 against a measured 0.156 at Mach 0.9). \
                     Against bases measured near zero angle of attack with no support behind \
                     them, the rule reads 0.024 to 0.101 high on the \
                     base area from Mach 0.6 to 0.9 (#1812). So {low}"
                );
                // #635 and #709 hold on every rocket past Mach 0.8, and bear on the same
                // transonic drag: one checks it on a whole measured rocket, the other sizes what
                // it does to the real flights' apogees.
                if past(mach, WHOLE_DRAG_HIGH_MACH) {
                    what.push_str(
                        ". On Hart's measured free flight of a fin-stabilized body, HPR Sim's \
                         formulas worked by hand read the whole drag 19% to 38% high from Mach \
                         0.8 to 1.2. It peaks at Mach 1.08, not 1.04 to 1.05 (#635). What that \
                         does to a real flight's apogee is not yet sized (#709)",
                    );
                }
                if past(mach, BASE_DRAG_HIGH_TOP_MACH) {
                    what.push_str(&format!(
                        ". From Mach {BASE_DRAG_LOW_MACH} base drag reads low (17% at Mach 2). \
                         Against one measured body it is 11% low by Mach 1.28. So the apogee and \
                         the top speed there read high"
                    ));
                }
                what
            }
            KnownIssue::SharpFinDrag => format!(
                "HPR Sim has no sharp-edged (double-wedge) or beveled fin section. Drawn as an \
                 airfoil, square or rounded, such a fin's drag reads high faster than sound. A \
                 beveled edge's leading-edge drag is 0.37 to 0.50 of the square rule from Mach \
                 1.5 to 1.75 (#1826). If these fins are sharp or beveled, {low}"
            ),
            KnownIssue::SteepBoattailDrag => format!(
                "a boattail steeper than {:.0}° drags high from Mach {STEEP_BOATTAIL_MACH}, \
                 where its transonic rise starts: +38% to +60% at Mach 0.9 on 16° boattails \
                 (#1827). Faster than sound it is +26% to +54% at 16°. So {low}",
                STEEP_BOATTAIL_RAD.to_degrees()
            ),
            KnownIssue::SupersonicPressureDrag => format!(
                "HPR Sim's supersonic pressure drag was about twice OpenRocket 24.12's on the one \
                 flight the project compared, from its ogive nose and airfoil fins. On a 3:1 \
                 tangent ogive at Mach 1 and 1.1 most of the gap is HPR Sim's, which reads high there \
                 (#67). From Mach 1.3 most of it is OpenRocket's: its near-zero drag there is a \
                 defect its developers confirmed. HPR Sim still reads high at Mach 1.5: its 0.130 \
                 on that nose is 10% to 22% above a tunnel test and theory. A thin \
                 airfoil fin (3 mm on an 80 mm chord) probably reads high too, scaled from tests \
                 of one airfoil section. A thicker fin isn't sized. If HPR Sim's drag is high, {low}"
            ),
            KnownIssue::RadiusStepFallback | KnownIssue::SteepTipFallback => {
                let switch = if self.issue == KnownIssue::RadiusStepFallback {
                    "a step in radius"
                } else {
                    "a pointed tip steeper than the cone tables' 30°"
                };
                format!(
                    "{switch} takes the whole body off the shock-expansion method from Mach \
                     {SUPERSONIC_SWITCH_MACH}. With fins about a caliber in span, slender-body \
                     theory then puts the center of pressure aft, and the margin reads high. With \
                     much smaller fins or none the center of pressure can move forward"
                )
            }
            // The size: `hpr_aero`'s
            // `a_flare_ahead_of_a_part_that_lifts_loses_the_method_and_is_named` pins it.
            KnownIssue::FlareFallback => format!(
                "a flare the shock-expansion method doesn't take moves the whole body off the \
                 method from Mach {SUPERSONIC_SWITCH_MACH}. Such a flare is not conical, or sits \
                 behind a boattail or ahead of another part that lifts. One test rocket has a 2° \
                 flare and fins 0.4 calibers in span. At Mach 4, a slight boattail or second flare \
                 behind that flare put the center of pressure 1.67 calibers aft of the method's. \
                 Smaller fins moved it further. That is at zero angle of attack, where \
                 HPR Sim takes its margins, and sets one calculation against another, not a \
                 measurement. So the flight margin may read high, the side that flatters. A flare \
                 behind a boattail is not sized, and may read either way. The static margin, taken \
                 at Mach 0, does not change"
            ),
            // The size: `hpr_aero`'s
            // `a_shape_the_run_has_no_rule_for_moves_the_center_of_pressure_aft_with_fins` pins it.
            KnownIssue::OtherShapeFallback => format!(
                "a body shape the shock-expansion method has no rule for moves the whole body \
                 off the method past Mach {SUPERSONIC_SWITCH_MACH}. Such shapes include a \
                 widening transition leading the body; the same happens if the method fails on a \
                 body. On test rockets led by such a transition, run to Mach 4, the center of \
                 pressure sat aft of a nose cone's with fins, by up to 0.78 calibers, with the \
                 largest fins tried, 1.11 calibers in span. Without fins, on a pointed one, it sat \
                 forward at Mach 3. That is at \
                 zero angle of attack, where HPR Sim takes its margins, and sets one calculation \
                 against another, not a measurement. So with fins the flight margin may read high, \
                 the side that flatters. The static margin, taken at Mach 0, does not change"
            ),
            // Its own sentence (issue #1705), with no one-sided rule: it moves either way, as
            // `hpr_aero`'s `a_lost_methods_center_of_pressure_moves_by_the_fins_size` pins.
            KnownIssue::LongLipFallback => format!(
                "a lip longer than its boattail's drop in diameter takes the whole body off the \
                 shock-expansion method from Mach {SUPERSONIC_SWITCH_MACH}. Slender-body theory \
                 then moves the center of pressure either way, so the margin can read high or \
                 low. On test rockets it read high with fins a caliber in span, and either way \
                 with smaller fins or none"
            ),
            KnownIssue::MarginReadsHigh => format!(
                "the static margin read up to {MARGIN_HIGH_BOUND_CAL} calibers above OpenRocket's \
                 on four private designs, cause unknown; this flight's may read high by as much"
            ),
            // #618, #619, #710 and #1346 hold wherever #1198 does, a margin past Mach 0.8, and
            // bear on the same normal force through Mach 1: the first three are comparisons not
            // yet made in full (#619's is scored past Mach 1, on the safe side at Mach 1.08), and
            // #1346 is a gap read by eye.
            KnownIssue::TransonicCenterOfPressure => format!(
                "the center of pressure sat {} to {} calibers aft of a wind tunnel's on two \
                 models at Mach 0.9, so past Mach {TRANSONIC_CP_MACH} the flight margin may read \
                 high. Three comparisons that would size this are not yet made in full, and a \
                 fourth gap is read by eye only. NASA's \
                 four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel \
                 from Mach 0.6 past Mach 1. HPR Sim is not yet scored against either. The Basic \
                 Finner is not scored from Mach 0.78 to 1. At Mach 1.08, just past it, HPR Sim's \
                 center of pressure sits forward of the measured one, the safe side (#619). On \
                 one fin planform, read by eye, the fins' lift rises faster from Mach 0.8 to 1 \
                 than in NACA TN 3671 and DATCOM (#1346)",
                TRANSONIC_CP_AFT_CAL.0, TRANSONIC_CP_AFT_CAL.1
            ),
            KnownIssue::SubsonicCenterOfPressure => format!(
                "on one of two wind-tunnel models, the center of pressure sat {} to {} calibers \
                 aft of the tunnel's at Mach {SUBSONIC_CP_MACH} and {TRANSONIC_CP_MACH}, as the \
                 report's curve reads; fitted over −3° to 4°, about {SUBSONIC_CP_WIDE_CAL} at \
                 {TRANSONIC_CP_MACH}. \
                 So from Mach {SUBSONIC_CP_MACH} the flight margin may read high",
                SUBSONIC_CP_AFT_CAL.0, SUBSONIC_CP_AFT_CAL.1
            ),
            KnownIssue::ForwardSweptFinSlope => format!(
                "a fin whose leading edge sweeps forward takes a normal-force slope that rises by \
                 up to 7.7% past Mach {}, where it should fall. So faster than Mach \
                 {FORWARD_SWEEP_MACH}, the center of pressure may sit aft and the margin read high",
                hpr_aero::fins::SUPERSONIC_START_MACH
            ),
            KnownIssue::SubsonicBoattailDrag => format!(
                "below Mach {}, a boattail steeper than {:.1}° takes its share of base drag by a \
                 rule. On measured 16° boattails, that rule read from −30.2% to +41.7%, and on 10° \
                 ones 83% to 92% low. Where its drag reads high, {low}. Where it reads low, \
                 {high}. The base behind reads high (#1572)",
                hpr_aero::drag::SUBSONIC_MACH_LIMIT,
                SUBSONIC_BOATTAIL_RULE_RAD.to_degrees()
            ),
            KnownIssue::FinSetsAtOneStation => format!(
                "fin sets that share a station, more than {FINS_WITHOUT_INTERFERENCE} fins between \
                 them, are each counted alone for fin-fin interference. OpenRocket counts them \
                 together (about {FIN_SETS_AT_ONE_STATION_CAL} calibers of margin on its pods \
                 example), so the margin may read high"
            ),
            // #585 and #782 hold wherever #18 does, every flight on HPR Sim's drag, so its
            // warning names them rather than print three warnings on one condition.
            KnownIssue::TurbulentFriction => format!(
                "skin friction is taken as fully turbulent; on a smooth surface a laminar run near \
                 the nose lowers it, by {LAMINAR_FRICTION_PERCENT}% on RocketPy's Calisto at Mach \
                 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s \
                 on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to \
                 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to \
                 8% on six probes. If this surface is that smooth, {low}. A bare print's layer \
                 ridges can be rougher than its finish, so its friction reads low (#782): {high}"
            ),
            KnownIssue::FreeformFinCenterOfPressure => format!(
                "a kinked freeform fin's center of pressure sat 1.6 mm aft of OpenRocket's \
                 (about {FREEFORM_FIN_MARGIN_CAL} calibers of margin on its pods example). Other \
                 freeform outlines are unprobed, so the margin may read high"
            ),
            KnownIssue::BoosterAirframeDrag => "a booster dropped at a separation flies on as a \
                 point with only its devices' drag. A real one first coasts nose-first on its \
                 airframe's drag. As HPR Sim tumbles a design file's booster side-on from the \
                 split, its peak and drift likely read short. For a booster with nothing open at \
                 the split, see #354"
                .to_owned(),
            KnownIssue::DragFreeSeparatedPart => "a separated part flies on as a point with only \
                 its open devices' drag. Until its first device opens, it has no drag at all, \
                 where a real one has its airframe's. Falling, it likely lands early and the wind \
                 carries it less far than it would, so its drift likely reads short. Climbing, \
                 its peak reads high. Its speed when a device opens can read either way: high \
                 after a long fall, low for a light part split off climbing that opens near \
                 its drag-free top"
                .to_owned(),
            KnownIssue::OffAxisCenterOfGravity => {
                let offset = match &self.detail {
                    Some(IssueDetail::CenterOfGravityOffset { offset_m }) => millimeters(*offset_m),
                    _ => "a distance".to_owned(),
                };
                format!(
                    "the center of gravity sits {offset} off the rocket's axis, as an off-axis lug, \
                     rail button, pod or mass puts it. HPR Sim flies the moment the thrust makes \
                     about it, OpenRocket's flights don't, and no reference measures which is right: \
                     no logged calm, vertical flight of such a rocket was found (#668). \
                     The moment turns with the offset's side, so against a wind or a tilted rail the \
                     apogee and the drift may read low or high. Nothing measures by how much"
                )
            }
            KnownIssue::SinglePodMoment => {
                "a single pod off the axis has its drag and normal force applied on the rocket's \
                 axis. So the trim its drag makes and the roll its normal force makes are left \
                 out. Which way the flight moves depends on where the pod faces against the wind \
                 and the rail's tilt. The drift may read short and the apogee low, or the reverse, \
                 and nothing measures by how much"
                    .to_owned()
            }
            KnownIssue::BodyDampingStation => {
                let joins = match &self.detail {
                    Some(IssueDetail::SupersonicJoins { joins }) => joins.as_slice(),
                    _ => &[],
                };
                // The launch stack alone, as a single-stage flight's is, needs no name; any
                // sustainer's join is named with its vehicle, each vehicle's apart. Two are
                // named at most, and the rest counted, so the sentence stays under 40 words
                // however many stages a flight drops (#476).
                let span = match joins {
                    [] => "in this flight".to_owned(),
                    [join] if join.vehicle == 0 => join.span(),
                    _ => {
                        let named: Vec<String> = joins
                            .iter()
                            .take(2)
                            .map(|join| format!("{} on {}", join.span(), join.vehicle_name()))
                            .collect();
                        let more = match joins.len() {
                            0..=2 => String::new(),
                            3 => " (and one more vehicle)".to_owned(),
                            n => format!(" (and {} more vehicles)", n - 2),
                        };
                        let named = match named.split_last() {
                            Some((last, [])) => last.clone(),
                            Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
                            None => String::new(),
                        };
                        format!("{named}{more}")
                    }
                };
                format!(
                    "the shock-expansion method joins slender-body theory {span}. There, a body \
                     part's pitch and yaw damping is sampled at a station away from its own center \
                     of pressure. On a 54 mm test rocket, the two were 4.7 calibers apart at Mach \
                     1.3. The static and flight margins don't use the station, but the apogee and \
                     the drift may lean either way, and nothing bounds by how much"
                )
            }
            KnownIssue::NearCalmWindDirection => {
                let turns = match &self.detail {
                    Some(IssueDetail::DirectionTurns { turns }) => turns.as_slice(),
                    _ => &[],
                };
                // Where the span is, then how the wind moves across it: one sentence for both
                // would pass the 40 words a warning's sentence may hold (#476).
                let (span, across) = turns.first().map_or_else(
                    || ("in a span of the wind's table".to_owned(), String::new()),
                    |turn| {
                        let (lower, upper) = (turn.lower, turn.upper);
                        let first = if turns.len() > 1 { "the first" } else { "it" };
                        (
                            format!(
                                "between {} and {} m ({} and {} ft) above sea level",
                                whole(lower.height_msl_m),
                                whole(upper.height_msl_m),
                                whole(lower.height_msl_m / FOOT_M),
                                whole(upper.height_msl_m / FOOT_M),
                            ),
                            format!(
                                " Across {first}, the wind goes from {} m/s ({} mph) at {:.0}° to \
                                 {} m/s ({} mph) at {:.0}°.",
                                tenth(lower.speed_m_s),
                                whole(lower.speed_m_s * 3600.0 / MILE_M),
                                lower.direction_from_rad.to_degrees(),
                                tenth(upper.speed_m_s),
                                whole(upper.speed_m_s * 3600.0 / MILE_M),
                                upper.direction_from_rad.to_degrees()
                            ),
                        )
                    },
                );
                let more = match turns.len() {
                    0 | 1 => String::new(),
                    2 => " (and one more span)".to_owned(),
                    n => format!(" (and {} more spans)", n - 1),
                };
                let calm_mph = whole(NEAR_CALM_WIND_M_S * 3600.0 / MILE_M);
                format!(
                    "the wind's direction is interpolated across a span with a level near calm at \
                     one end, {span}{more}.{across} Near calm is at most {NEAR_CALM_WIND_M_S} m/s ({calm_mph} mph): \
                     light air, whose direction a vane doesn't show. That level's reported direction \
                     means little, yet it swings the wind across the path. Where the other levels \
                     share one direction, the swing turns part of the wind off it, so the drift \
                     likely reads short. Where they turn, it may read long. So the drift and the \
                     apogee may read short or long, and nothing measures by how much"
                )
            }
            KnownIssue::FinEdgeDrag => format!(
                "a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways \
                 (#614 sizes them against real flights). A square leading edge takes 0.85 of the \
                 stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil \
                 one reads high near Mach 0.8. Where the drag reads high, {low}. A square trailing \
                 edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement \
                 backs a rounded one's half of that. Where the drag reads low, {high}"
            ),
            KnownIssue::ThickFinJunctionDrag => format!(
                "on fins thicker than about {:.0}% of their root chord, Hoerner's fin-body junction \
                 term turns unfavorable. Leaving the junction out (#69) then reads the drag low \
                 there, by an amount no measurement sizes on a hobby fin (#1984). So {high}",
                THICK_FIN_JUNCTION_RATIO * 100.0
            ),
            KnownIssue::FinInterferenceDrag => {
                let mut what = format!(
                    "the fin-body junction's drag is left out. Below Mach \
                     {FIN_JUNCTION_HIGH_TOP_MACH} it is small and favorable on thin fins, up to \
                     5.7% of the drag. So leaving it out reads high: {low}. The fins' friction is \
                     taken on the rocket's length; on their own chord it would be higher, 0.0045 \
                     against 0.0028 on a tunnel model (#484). So their drag may read low: {high}"
                );
                if past(mach, FIN_JUNCTION_HIGH_TOP_MACH) {
                    what.push_str(
                        ". Near Mach 1 and above, the drag a tunnel model's fins added measured \
                         about twice what the fins alone give, so the drag there reads low too",
                    );
                }
                what
            }
            KnownIssue::SquareTrailingEdgeDrag => format!(
                "faster than sound, a square fin's trailing edge takes a rocket base's drag, \
                 0.25/M. That reads 21% to 61% below two-dimensional bases measured from about \
                 Mach 1.3 to 3.1, and about 42% below the X-15's blunt fin at Mach 2.4 (#622 \
                 will size what that does to a whole rocket's drag). Near Mach 1.1, where two \
                 sources disagree, it reads about 46% to 68% below them. So the drag reads low: \
                 {high}"
            ),
            KnownIssue::RailButtonScrewDrag => format!(
                "a rail button's screw head has its mass but no drag. A pan head 2 to 2.5 mm proud \
                 adds about 5% to 18% to a 1010-class button's drag: up to about 1.3% of the \
                 apogee on a 54 mm rocket, under 0.5% on a 98 mm one. So the drag reads low: \
                 {high}"
            ),
            KnownIssue::StepDrag => format!(
                "a step in radius between two body parts takes a flat face's drag stepping up and \
                 a base's stepping down, rules for steps far taller than the boundary layer. \
                 Flat-wall tunnel data put a 0.5 mm band at a quarter to a sixth of that, and a \
                 0.2 mm step up at a sixth to an eleventh. Below Mach 1 a taller step up measured \
                 about half a flat face. So the drag reads high: {low}"
            ),
            KnownIssue::BoattailBaseDrag => format!(
                "below Mach 0.8, the base behind a boattail keeps a share of a flat base's drag, \
                 its diameter over the boattail's fore diameter. The rule rests on one missile's \
                 measured flight, the Hermes A-3A's. There it read 0.025 to 0.035 high as a drag \
                 coefficient on the largest cross-section. On six cones in a tunnel (NASA TN \
                 D-4821) it read 0.010 to 0.040 high at Mach 0.3 to 0.4. At Mach 0.6 to 0.8 it \
                 read 0.024 to 0.065 high. No hobby rocket's measures it. If the base drag reads high, \
                 {low}. If it reads low, {high}"
            ),
            // #616 is to score the same nose drag against the same measured noses, on the same
            // condition, so this warning names it.
            KnownIssue::OgiveWaveDrag => {
                let mut what = format!(
                    "an ogive nose's or shoulder's supersonic pressure drag is taken as its \
                     equivalent cone's. Against measured tangent ogives it reads high: 28% at \
                     Mach 1.44 on a 2.93:1 nose, and 38% at Mach 1.98 on a 5.75:1 one (#616 \
                     will score it). So {low}"
                );
                if past(mach, OGIVE_WAVE_DRAG_LOW_MACH) {
                    what.push_str(&format!(
                        ". From Mach {OGIVE_WAVE_DRAG_LOW_MACH} a 3:1 nose reads 2% to 3% under a \
                         measured one, within its uncertainty, and 6% to 7% under theory at Mach \
                         3. There the drag may read low: {high}"
                    ));
                }
                what
            }
            // #633 and #667 bear on the same base on every flight that burns a motor, every
            // flight from the pad, so this warning names them where a motor burned.
            KnownIssue::BaseDragRule => {
                let mut what = format!(
                    "below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach \
                     0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases \
                     held without a rear sting (a rear sting lowers the base drag measured). So \
                     {high}"
                );
                if past(mach, BASE_RULE_HIGH_MACH) {
                    what.push_str(&format!(
                        ". Past Mach {BASE_RULE_HIGH_MACH} it reads high, by 0.024 at Mach 0.71 \
                         and 0.035 at 0.82 on a full-scale base, and by up to 0.101 on others up \
                         to Mach 0.9 (#68). So {low}"
                    ));
                }
                if self.detail == Some(IssueDetail::MotorBurned) {
                    what.push_str(&format!(
                        ". While a motor burns, its case's area comes off the base first. Tests \
                         with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 \
                         low on a minimum-diameter rocket (#633). So {high}. Two rockets flown \
                         with their motors burning measured a base thrust from Mach 0.8 to \
                         1.8 (#667). So while a motor burns it may read high: {low}"
                    ));
                }
                what
            }
            // #678 holds past Mach 1 on every rocket, this warning's own condition, and bears on
            // the same supersonic drag, so this warning names it. Its rows read HPR Sim's drag
            // low from Mach 1.05, and past Mach 1 by extension (Calisto's Mach 1.0 row reads 2.2%
            // high; none between it and 1.05), so up to the Basic Finner's low side it gives that
            // side.
            KnownIssue::SupersonicWholeDrag => {
                let mut what = format!(
                    "faster than sound, HPR Sim's zero-lift drag of the Basic Finner, a measured \
                     finned body, read 10.1% high at Mach 1.08 against its free flights. Its \
                     wedge fins, which HPR Sim can't draw, took published figures, whose spread \
                     puts that from 9.5% low to 17.1% high. The cause is not found. Where the \
                     drag reads high, {low}"
                );
                let low_side = past(mach, FINNED_DRAG_HIGH_TOP_MACH);
                if low_side {
                    what.push_str(&format!(
                        ". From Mach 1.83 to 3.15 it read 16.5% to 21.3% low, so there {high}"
                    ));
                }
                what.push_str(
                    ". On RocketPy's Calisto on its 2018 fins, HPR Sim's drag read 10.1% below \
                     RASAero II's at Mach 1.05 and 5.1% to 14.9% below from Mach 1.2 to 2, a \
                     code's curve that no measurement checks (#678)",
                );
                if !low_side {
                    what.push_str(&format!(". So it may read low: {high}"));
                }
                what
            }
            KnownIssue::TopMachReadsLow => format!(
                "the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the \
                 same inputs, by up to {TOP_MACH_LOW_PERCENT}%, while their top speeds agreed \
                 within 0.052%. The cause is not found, so this flight's may read low by as much \
                 or more. A flight just under a Mach number where a warning starts or turns, or \
                 where a validated band of speed ends, may be past it"
            ),
            KnownIssue::ShoulderOutOfPlace => "a shoulder runs past the end of the body part it \
                 fits into, or through a ring, bulkhead or tube inside it, so the rocket can't be \
                 built as drawn. Each part's mass still flies where it is drawn. Where the center \
                 of gravity comes from the parts, the margin may read high or low: high if that \
                 mass truly sits farther aft, as when a shoulder reaching forward is drawn too long"
                .to_owned(),
            // Knacke's figures as `docs/research/small-canopy-speed-cd.md` §1 and §6 and
            // `hobby-parachute-cd.md` §3 read them; both line cases are inferences there.
            KnownIssue::CanopyDragAtSpeed => "a parachute flies one drag coefficient at every \
                 speed, where a real canopy's changes with its speed and its lines. Against the \
                 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to \
                 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main \
                 then falls slower than flown, so its descent time and drift read short. On lines \
                 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. \
                 From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 \
                 to 0.90, so a drogue's figure may err either way"
                .to_owned(),
            KnownIssue::AirframeDragUnderDevice => "under an open device the descent leaves out \
                 the airframe's own drag. So the fall reads fast: the landing speed reads high, \
                 the safe side, and the descent time and a wind's drift read short, most under a \
                 small device such as a drogue. Logged descents have not yet sized it"
                .to_owned(),
            // The sizes: `docs/research/drogue-beside-main-drag.md`, its summary.
            KnownIssue::DrogueBesideMain => "a device stays attached when a later one on its \
                 body opens, as a drogue beside a main. HPR Sim adds their whole drag areas. A \
                 research note estimates a drogue under an open main adds about 80% of its own \
                 drag, 50% to 90%. It reads that from a measured wake and 14 drogues seen in \
                 photos. So a typical design lands about 1% faster than flown, 0.5% to 2.7%. If \
                 the drogue \
                 adds nothing, it is 9.5% faster at a drogue with a fifth of the main's drag area. \
                 The descent rate and landing speed read low, the side that flatters. A harness \
                 that keeps the two canopies close loses more. No flight checks it"
                .to_owned(),
            // The words: `crate::recovery::InflationIssue::FillTimeFromLineStretch`'s, which the
            // law's own `issues()` gives a caller without a flight.
            KnownIssue::FillTimeFromLineStretch => {
                crate::recovery::InflationIssue::FillTimeFromLineStretch
                    .message()
                    .trim_start_matches("issue #1811: ")
                    .trim_end_matches('.')
                    .to_owned()
            }
            // `docs/research/streamer-pleat-nar-reports.md`'s table of Stenberg's drops.
            KnownIssue::PleatedStreamer => "neither streamer correlation takes pleats. On \
                 Stenberg's drops the default one predicted pleated streamers 37% to 109% faster \
                 than they fell, so a pleated streamer's descent time and drift read short. It \
                 predicted his rolled streamer 9% slower than it fell, so a rolled one's descent \
                 rate and landing speed may read low"
                .to_owned(),
            KnownIssue::PastItsFit => past_fits_message(self.detail.as_ref()),
            KnownIssue::AssumedStandPressure => stand_pressure_message(self.detail.as_ref()),
            // The travel rule is `Guides::exit_travel_m`'s; `docs/physics/flight.md`, *Phases*.
            KnownIssue::NoRailGuides => "the design has no rail button or launch lug. So the \
                 rail exit is taken where its aft end passes the rail's top, as from a tower, the \
                 longest travel the rail allows. On a rail or a rod the rocket leaves when its \
                 last guide does, forward of its aft end. So, while it still speeds up on the \
                 rail, the rail-exit speed is an upper bound and reads high, the side that \
                 flatters (#2114). Add the guides to the design for the speed it leaves at"
                .to_owned(),
            KnownIssue::MotorLitAfterApogee => late_ignition_message(self.detail.as_ref()),
            KnownIssue::LitWithoutApogee => "a motor lit as the flight, begun in the air on its \
                 way down, fell, with no apogee before it. So it isn't listed as lit after the \
                 apogee, and #1236's warning doesn't fire. The height the flight began from is in \
                 neither the apogee nor the highest height. Where the flight began higher than it \
                 climbs after the ignition, both read low, the side that flatters a ceiling. \
                 Check the starting height against it"
                .to_owned(),
            KnownIssue::UnstableSustainer => {
                let falls = match &self.detail {
                    Some(IssueDetail::SustainerMargin {
                        margin_cal,
                        time_s,
                        at_flight_mach,
                    }) => {
                        let margin = if *at_flight_mach {
                            "the sustainer's margin at the flight's own Mach number"
                        } else {
                            "the sustainer's static margin"
                        };
                        if margin_cal.is_nan() {
                            format!("{margin} is not a number")
                        } else {
                            format!(
                                "{margin} falls to {:.2} calibers at {:.2} s",
                                crate::envelope::hundredths_down(*margin_cal),
                                time_s
                            )
                        }
                    }
                    _ => "the air turns the sustainer away from its path where HPR Sim can give \
                          no static margin"
                        .to_owned(),
                };
                // The rod and the rail: `docs/format/ork.md`, *Flights OpenRocket aborted*.
                format!(
                    "{falls}, after the stages part: it is unstable. HPR Sim flies it on, but no logged flight of an \
                     unstable sustainer checks how it turns. How it is launched matters too: one \
                     such sustainer turns over off a 0.15 m (0.49 ft) rod and not off a 1.5 m \
                     (4.9 ft) rail, both with no wind, and why is not traced. So its apogee and \
                     drift may read high or low"
                )
            }
            KnownIssue::OffRailAngleOfAttack => {
                let (angle, time) = match &self.detail {
                    Some(IssueDetail::OffRailAngle { angle_rad, time_s }) if !angle_rad.is_nan() => (
                        format!("{}°", tenth(angle_rad.to_degrees())),
                        format!(" at {:.2} s", time_s),
                    ),
                    Some(IssueDetail::OffRailAngle { time_s, .. }) => (
                        "an angle that is not a number".to_owned(),
                        format!(" at {:.2} s", time_s),
                    ),
                    _ => ("a steep angle".to_owned(), String::new()),
                };
                // The figures: `validation/reports/tip-off-model.md` and the research notes
                // `finned-normal-force-at-angle.md` and `body-lift-below-critical-crossflow.md`.
                format!(
                    "the rocket meets the air at {angle}{time}, within {HIGH_ANGLE_GRACE_S:.0} s \
                     of leaving the rail, as a crosswind turns it. HPR Sim's normal force at such \
                     angles is in question. On RocketPy's thirteen example designs, HPR Sim's is \
                     1.23 to 2.71 times RocketPy's at 9.7° to 25.6°. A body alone measured at Mach 0.12 \
                     needs a quarter to a half of HPR Sim's body lift from 5° to 17°. Nothing \
                     measured on a whole hobby rocket says which is nearer, so how fast it \
                     weathercocks, its path and its drift may read high or low"
                )
            }
            // The sizes: `docs/research/lateral-cg-offset.md`, its summary and its table of what
            // leaving the offset out does.
            KnownIssue::BuiltCenterOfGravityOffAxis => "a built rocket's center of gravity sits \
                 a little off its axis, which no design file holds, and HPR Sim flies it on the \
                 axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm \
                 to 3.1 mm with every tolerance at its limit. No hobby offset is published, so \
                 these are assumed figures. In boost the offset turns the path as a thrust offset \
                 does, 2.0° to 4.4° per mm by burnout. So the drift at apogee reads too near \
                 nominal: by 14 m to 76 m for a typical build and 56 m to 262 m at the limit, on \
                 two invented rockets off a vertical rail in calm air. That flatters a range or a \
                 safety area. The mean apogee reads 0.07% to 0.13% high for a typical build and \
                 1.2% to 1.8% at the limit, the safe side for a waiver"
                .to_owned(),
            // The sizes: `docs/research/launcher-tip-off-measured.md`, its summary.
            KnownIssue::RailPlayLeftOut => "the rocket leaves a tilted rail with no play in its \
                 guides and no motion of the launcher. In missile tests those set the turn off the \
                 rail, 0 to 3.5 times the turn from gravity's pivot alone. On rigid hobby clamps a \
                 sketch gives up to 0.4° and 1.0°/s more down range. So the turn off the rail \
                 reads low, and the landing point may lie farther from the pad than flown. A \
                 landing area drawn from it is too small, the side that flatters. A soft mount's \
                 share is unbounded"
                .to_owned(),
            // The sizes: `docs/research/era5-surface-temperature.md` §4's table.
            KnownIssue::DryProfileAir => "the weather profile's levels give no humidity, as an \
                 ERA5 profile's never do, so its air is flown dry. On a humid day dry air is \
                 denser than the real air. For three air states a research note works out, from \
                 a cold morning to a humid southern summer, it is 0.25% to 1.14% too dense, and \
                 the apogee 0.08% to 0.65% low by how the apogee moves with drag. No flight in \
                 humid air has checked it. Three states are no bound: a hotter, more humid day \
                 reads lower still, the side that flatters a ceiling"
                .to_owned(),
            KnownIssue::WindTableNearGround => "the wind is a table's, as a weather profile's \
                 is. Below its lowest level it holds that level's wind, and between levels it \
                 runs in straight lines. Near the ground the real wind curves, slowest at the \
                 ground, and no power or log law joins the table there. So the wind the rocket \
                 leaves the rail into, how far it weathercocks and its drift may read high or low"
                .to_owned(),
            // The sizes: `docs/research/basic-finner-roll-damping-below-mach-1-5.md` §3 and the
            // aero page's roll section; #2138's, issue #2138 from
            // `docs/research/fin-cant-spin-and-damping-measured.md`, which #2080's are from too
            // (its §4).
            KnownIssue::SubsonicRollDamping => "canted fins spin the rocket, against a roll \
                 damping no committed comparison checks below Mach 1.5. On the Basic Finner, two \
                 public tunnel reports put HPR Sim's 66% to 99% high at Mach 0.22. Damping that \
                 reads high makes the roll rate the fins drive read low, as far as their roll \
                 forcing is right. On median fin shapes at Mach 0.3, against a vortex lattice and \
                 measured spins, the roll model reads the spin about 22% low. It reads the damping \
                 78% high, 90% at Mach 0.8 (#2138). It shows in the body \
                 rates a flight exports, and in how the spin couples into the pitch and yaw. One \
                 body is a sample, not a bound"
                .to_owned(),
            KnownIssue::SupersonicRollDamping => format!(
                "past Mach {SUPERSONIC_ROLL_DAMPING_MACH} HPR Sim's roll damping reads 11.7% to \
                 27.5% high against the Basic Finner's in NOL's wind tunnel, Mach 1.53 to 2.76. \
                 No range curve but DREV's scores it there yet. Near Mach 1.5 the roll forcing \
                 reads high too, so which way the roll rate the canted fins drive errs there isn't \
                 settled. From Mach 2.3 it reads low or about right. On its rectangular fins, \
                 HPR Sim's rule halving the load inside each fin tip's Mach cone adds 16.9% at \
                 Mach 1.53, of the 27.5%. It adds 6.6% of 16.5% at 2.03, so it is the larger part \
                 near Mach 1.5 (#2080)"
            ),
            // The sizes: `docs/research/finner-pitch-damping-subsonic.md`'s summary, and #2136's
            // from `basic-finner-damping-split-near-mach-1.md`.
            KnownIssue::PitchDampingReadsLow => {
                let mut what = "HPR Sim's pitch damping slows the rocket's swing about its path. \
                     It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the \
                     wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst \
                     near Mach 1.05, but for three points near Mach 0.7 to 0.8, which DRDC puts \
                     down to possible fin damage. So a swing after a \
                     gust or the rail dies out slower than it would, the side that doesn't flatter \
                     its steadiness. DRDC's 2000 range fits of the Basic Finner go the other way: \
                     HPR Sim reads 40% and 46% above them near Mach 0.64 and 0.77. No committed \
                     comparison scores those sets yet, and how far the path and drift move isn't \
                     sized"
                    .to_owned();
                if past(mach, PITCH_DAMPING_NEAR_SONIC_MACH) {
                    what.push_str(
                        ". Near Mach 1 the sets disagree. On the Basic Finner from Mach 1.06 to \
                         1.14, HPR Sim's reads 14% to 44% above DREV's fits. It reads up to 86% \
                         above BRL's 1955 rounds, leaving out one \
                         whose magnet had lost its field. Those are the side that flatters. It \
                         reads 22% to 41% below DRDC's fits, cause not found (#2136)",
                    );
                }
                what
            }
            // The sizes: `validation/reports/check-cases.md`, NASA's case 2.
            KnownIssue::EarthRateLeftOut => "the rotational equations take the launch frame \
                 as inertial, so the Earth's rate turns the flight only through the Coriolis \
                 force on its center of gravity. Where the air barely turns the rocket, its \
                 attitude relative to the ground may drift by about the Earth's rate, \
                 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no \
                 air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or \
                 stability figure is known to move, and which way any would isn't known"
                .to_owned(),
            KnownIssue::DroppedPartUnchecked => "a booster, middle or parallel stage dropped at \
                 a separation flies on as a point, a mass under its own devices' drag alone. No log \
                 of a dropped part's flight has checked that flight. So its peak, its descent \
                 rate, and where and when it lands may each read high or low. #179 says which \
                 way its airframe's drag likely leans"
                .to_owned(),
            KnownIssue::PushDirectionAssumed => "a pushed piece left a body with no attitude of \
                 its own. HPR Sim took the push's direction from the body's flight through the \
                 air. A body under an open device is taken to point its forward end against that \
                 flight, up as it falls. That is as if the device left through that end. One with \
                 nothing open, or only tumbling, points along it. No logged deployment has checked \
                 which end a part leaves through. For a drogue between the booster and the \
                 avionics bay it is a guess. So each piece's velocity just after the push may be \
                 off by up to twice the push over its mass. Its peak, and where and when it lands, \
                 may read either way"
                .to_owned(),
            // The clause and the sizes: `docs/research/delay-clock-start.md` §1 to §3.
            KnownIssue::DelayFromCurveEnd => {
                let here = match &self.detail {
                    Some(IssueDetail::DelayClock { gap_s }) => format!(
                        " On this flight's motor that point comes {} s before the curve's last.",
                        two_figures_up(*gap_s)
                    ),
                    _ => String::new(),
                };
                format!(
                    "a motor's ejection delay is timed from its thrust curve's last point. NFPA \
                     1125 §7.8.4, and the certifiers with it, start it where the thrust falls \
                     below 5% of its peak.{here} On the 924 catalog motors' curves the last point \
                     comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires \
                     that much late, and the optimum delay reads that much short. Where the charge \
                     fires near or before apogee, the deployment speed reads low, the side that \
                     flatters; well after it, high"
                )
            }
            // `docs/research/hobby-deployment-fast-logs.md` §4 and `canopy-opening-loads.md` §4.
            KnownIssue::OpeningLoadUnmeasured => "the opening shock is flown with a device's \
                 whole drag area at once, the default, or growing over a filling time. No measured \
                 hobby opening checks either. Six public 500 Hz logs of hobby mains each give one \
                 airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 \
                 times the opening-at-once figure, above it on four. On those four the opening \
                 shock reads low, the side that flatters a harness and its hardware. Two \
                 load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times \
                 that figure, so there it reads high. Don't size recovery hardware from it"
                .to_owned(),
            // `docs/physics/design.md`, *Inertia beside a stage's override*, and the tests it
            // names in `hpr_validate::openrocket`.
            KnownIssue::StageCenterInertia => "a stage states its mass or center of gravity, \
                 which doesn't say how its mass is spread. HPR Sim weighs the stage as one body at \
                 its center, its parts' inertia taken about it. OpenRocket adds the parts at their \
                 own places, then a point mass at that center. Under a mass that covers the parts, \
                 OpenRocket counts their mass twice. No probe has measured that on a stage on the \
                 axis with a motor aboard (#2078). Once a motor or another stage moves the \
                 rocket's center off the stage's, the two inertias across the axis can differ. \
                 Neither is measured on a flying rocket. How far the rocket turns into a wind or off a tilted rail goes \
                 with that inertia. So the apogee and the drift may read low or high. Nothing \
                 measures by how much"
                .to_owned(),
            KnownIssue::ParallelStageInertia => "a parallel stage states its mass or center of \
                 gravity, which doesn't say how its mass is spread. HPR Sim weighs it as one body \
                 at its center. OpenRocket adds each booster at its own place, then a point mass at \
                 that center. Under a mass that covers the boosters, OpenRocket counts their mass \
                 twice. So the rocket's inertia across the axis differs from OpenRocket's. Neither \
                 is measured on a flying rocket. How far the rocket turns into a wind or off a \
                 tilted rail goes with that inertia. So the apogee and the drift may read low or high. Nothing measures by how much"
                .to_owned(),
            KnownIssue::FinSetBehindAnother => "a fin set behind another, as a booster's behind \
                 a sustainer's, takes its normal force as if alone, though it flies in the \
                 other's downwash. On a two-stage tunnel model at low speed, summing so gave the \
                 rocket a normal-force slope of 36.6 per radian against 14.8 to 19.2 measured. On \
                 the model's fin stations, that puts the center of pressure 1.0 to 2.0 calibers \
                 forward of the summed one. So the margin may read high by as \
                 much or more"
                .to_owned(),
            // #767 holds wherever a tube fin set flies, at any speed, and bears on the same drag.
            KnownIssue::TubeFinDrag => format!(
                "on a near twin of OpenRocket's Tube fin rocket, flown five times on C6-5 motors \
                 without drag inserts, blades set in some tubes to add drag (Staab, 2012), the \
                 apogees put the drag coefficient near 2.5. With the impulse one standard \
                 deviation off and the air's density and the rocket's mass at their range ends, \
                 it is 1.9 to 2.9. That range allows for an altimeter that assumed the standard \
                 atmosphere's temperature. Whether Staab's altimeter did was not checked. HPR Sim \
                 gives \
                 OpenRocket's rocket 1.65, and a simple flight model at that drag overshoots \
                 those apogees by 15% to 18%. That is one rocket on one motor, a sample and not \
                 a bound. So the drag may read low: {high}. Up to Mach 0.3, HPR Sim gives a tube \
                 wall's trailing edge a drag coefficient of 0.12 to 0.13. This project's \
                 arithmetic on Hoerner's formulas gives 0.07 to 0.12 for a wall 0.33 mm thick and \
                 76 mm long. So thin walls' edge drag may read high there. Near Mach 0.8 no \
                 source covers so thin an edge, and #858's warning gives a flat fin's square \
                 trailing edge as low. {}",
                tube_choke("the drag")
            ),
            // #228's center of pressure, #234 and #767 hold wherever a tube fin set flies, at any
            // speed, and bear on the same normal force and center of pressure.
            KnownIssue::TubeFinNormalForce => format!(
                "no measurement of a tube fin's normal force was found, and one weak one of its \
                 center of pressure. So HPR Sim's margin may read low or high. Check the design in \
                 OpenRocket too, and take the smaller of the two margins as the more cautious \
                 figure, not a bound. OpenRocket's tubes lift 1.26 to 1.86 times HPR Sim's. Up to Mach 0.5, \
                 OpenRocket puts their center a quarter of their length aft of the leading edge. \
                 On long tubes, HPR Sim puts it near the leading edge. On OpenRocket's Tube fin \
                 rocket the margin is 0.79 calibers in HPR Sim and 1.87 in OpenRocket, and the \
                 center of the longest ring measured, which sits ahead of its leading edge, \
                 would give 0.29. A 1997 blower-jet test of four small models measured where \
                 tube fins move the center of pressure, and both codes miss it by about as much \
                 (#228). Slender-body theory says the body raises the tubes' lift, which HPR Sim \
                 leaves out, but rings measured around a body lifted less than alone, and no \
                 measurement of tubes beside a body was found (#234). On the Tube fin rocket, \
                 HPR Sim's margin may read high by 0.50 calibers or more. {}",
                tube_choke("the margin")
            ),
            KnownIssue::FinBodyCarryover => "HPR Sim takes a fin set's lift with none \
                 carried over onto the body. On 39 of the 42 configurations of OpenRocket's \
                 examples checked, that reads the margin low, the safe side. Lift behind the \
                 fins, or fins large against the body, can put the rocket's center of pressure \
                 aft of where a fin set's carryover acts. Adding the carryover then moves it \
                 forward. OpenRocket's Base drag hack example has a tail that widens behind its \
                 fins. There, acting at the fins' center of pressure, it lowers the margin 0.015 \
                 calibers; acting a quarter of the way back along their root chord, 0.054. That \
                 is this project's own arithmetic on one example, a sample and not a bound. A fin \
                 set whose root runs past its body's end, as that example's do, warns too. So the \
                 margin may read high"
                .to_owned(),
            KnownIssue::SupersonicFlare => "faster than sound, a conical flare flies the \
                 shock-expansion method, checked against one measured flare: NASA TN D-4865's \
                 blunt cone with an 18.5° flare. There its normal-force slope reads 1.9% low at \
                 Mach 1.9 to 13.4% high at 2.96, and 51.5% and 50.4% high at 3.95 and 4.63. Its \
                 center of pressure is within 0.05 calibers through Mach 2.96. A flare steep \
                 enough that its corner's shock detaches, or one nearly flat, takes a rule \
                 nothing measures. So the margin may read high or low"
                .to_owned(),
            KnownIssue::SupersonicBoattailOrBluntTip => "faster than sound, a boattail takes \
                 Washington and Pettis's measured increment. It is within about 15% for conical \
                 boattails of 4° to 9.5°, unchecked on a whole rocket, and an extrapolation for \
                 any other. One steeper than 16° takes the 16° reading. On one finless test body's \
                 30° boattail, that holds the center of pressure 0.67 to 1.35 calibers forward of \
                 letting the increment fade. Those figures span Mach 1.5 to 4.63. A blunt or \
                 vertical nose tip takes a Newtonian cap checked on one sphere-cone only, where \
                 the body's normal force reads 1.2% low to 32.1% high. On the Arcas Robin's \
                 power-series nose the body reads 37.2% high at Mach 1.5 and within 5% past Mach \
                 3. So the margin may read high or low"
                .to_owned(),
            // The sizes: `docs/research/steep-cone-near-sonic.md`'s summary.
            KnownIssue::ConeTableNearSonic => "faster than sound, HPR Sim takes the pointed nose \
                 tip's normal force from its cone tables. They run right up to the sonic angle, \
                 where the cone's surface flow turns sonic. This flight passes Mach numbers where \
                 the tip is within 2.5° of it. Within 0.7° of it, measured cones read 0.74 to \
                 0.92 of the theory, so the tip's normal-force slope reads 9% to 35% high. From \
                 there to 2.5° they read 0.81 to 1.09, so it reads 8% low to 23% high. That moves the \
                 nose's center of pressure, and which way the margin errs isn't known"
                .to_owned(),
            // The sizes: the issue's, from `docs/research/steep-tip-body-measured.md`.
            KnownIssue::MarchedCenterOfPressure => "faster than sound, HPR Sim marches the body \
                 from its nose as NACA TN 3527 does. Re-implementations of that march put the \
                 center of pressure 0.16 to 0.56 calibers aft of measured, from Mach 1.4 to 2.2. \
                 The bodies were cones on cylinders 4 to 5.1 calibers long. HPR Sim's own march isn't yet flown on \
                 those bodies, and TN 3527 was tested from Mach 3 only. So the margin may read \
                 high, the side that flatters"
                .to_owned(),
            KnownIssue::ImportedNormalForceTable => "the normal force and its center come from the \
                 flight's own table, read from a RASAero II export, and the damping from HPR Sim. \
                 One real export has been flown, to Mach 0.75; faster, unit tests alone check the \
                 table. Past the export's last angle, and at 0° faster than Mach 1.3, HPR Sim \
                 assumes the values. On the one export tested, whose last angle is 4°, those past \
                 it probably give too much force at Mach 3 and above. So the margin may read high \
                 or low"
                .to_owned(),
        };
        // An issue with no Mach condition doesn't quote the flight's top speed.
        if !self.issue.has_mach_condition() {
            return format!("issue #{}: {what} ({})", self.number(), self.issue.url());
        }
        format!(
            "issue #{}: {what}. This flight reaches Mach {mach:.2} at {:.1} s ({})",
            self.number(),
            self.max_mach.time_s,
            self.issue.url()
        )
    }
}

/// Whether `value` is past `edge`, a NaN counting as past it.
fn past(value: f64, edge: f64) -> bool {
    value.is_nan() || value > edge
}

/// Whether a fin set is thicker than [`THICK_FIN_JUNCTION_RATIO`] of its root chord (#1984). A
/// NaN thickness or chord counts, as a NaN does everywhere here.
fn thick_fin_set(fins: &hpr_design::FinSet) -> bool {
    let ratio = fins.thickness_m / fins.planform.root_chord_m();
    ratio.is_nan() || ratio > THICK_FIN_JUNCTION_RATIO
}

/// The half-angle of a transition that narrows aft, rad: `atan((r_fore − r_aft)/l)`, its mean
/// angle (a conical boattail's own). `None` for one that doesn't narrow, and for one of no
/// length, which the drag buildup takes as a step, not a boattail.
fn boattail_angle_rad(fore_radius_m: f64, aft_radius_m: f64, length_m: f64) -> Option<f64> {
    let drop_m = fore_radius_m - aft_radius_m;
    // Written out so a NaN radius or length counts as narrowing: a broken number can't hide one.
    if drop_m <= 0.0 || length_m == 0.0 {
        return None;
    }
    Some(drop_m.atan2(length_m))
}

/// The issues a flight meets: one whose top Mach number is `max_mach`, of a rocket whose parts
/// are `parts`, each an id and its part, flown on HPR Sim's own drag. In [`KnownIssue`]'s order, each
/// listing the parts that meet its condition. A flight with no top Mach number meets none.
#[must_use]
pub fn issue_warnings<'a>(
    parts: impl IntoIterator<Item = (&'a str, &'a Part)>,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let mut cone_like = Vec::new();
    let mut ogive_or_airfoil = Vec::new();
    let mut edged = Vec::new();
    let mut thick = Vec::new();
    let mut steep = Vec::new();
    let mut ruled = Vec::new();
    let mut finned = Vec::new();
    let mut square = Vec::new();
    let mut screwed = Vec::new();
    let mut ogive = Vec::new();
    let mut tube_finned = Vec::new();
    for (id, part) in parts {
        // Every fin set's edges take Niskanen's rules, and its root a junction left out; a tube
        // fin set's walls are charged as square-edged fins (`hpr_aero::drag`).
        if matches!(part, Part::FinSet(_) | Part::TubeFinSet(_)) {
            finned.push(id.to_owned());
        }
        if matches!(part, Part::TubeFinSet(_)) {
            tube_finned.push(id.to_owned());
        }
        if let Part::FinSet(fins) = part
            && fins.cross_section == FinCrossSection::Square
        {
            square.push(id.to_owned());
        }
        // A NaN height counts as a head.
        if let Part::RailButton(button) = part
            && past(button.screw_height_m, 0.0)
        {
            screwed.push(id.to_owned());
        }
        match part {
            Part::NoseCone(cone) => {
                if takes_cone_formula(cone.shape) {
                    cone_like.push(id.to_owned());
                }
                if matches!(cone.shape, NoseShape::Ogive { .. }) {
                    ogive_or_airfoil.push(id.to_owned());
                    ogive.push(id.to_owned());
                }
            }
            Part::FinSet(fins) => {
                // Any section may be a sharp or beveled fin drawn another way (#1826).
                edged.push(id.to_owned());
                if fins.cross_section == FinCrossSection::Airfoil {
                    ogive_or_airfoil.push(id.to_owned());
                }
                if thick_fin_set(fins) {
                    thick.push(id.to_owned());
                }
            }
            Part::Transition(transition) => {
                let (fore, aft) = (transition.fore_radius_m, transition.aft_radius_m);
                // A shoulder (widening aft) drags as a nose does; a NaN radius counts. A layout
                // refuses a transition of no length; to a direct caller one is a step, whose
                // drag the drag model takes whatever its shape, so it meets neither. A NaN
                // length counts.
                let widening = aft.is_nan() || fore.is_nan() || aft > fore;
                let shoulder = widening && transition.length_m != 0.0;
                if shoulder && takes_cone_formula(transition.shape) {
                    cone_like.push(id.to_owned());
                }
                // An ogive shoulder takes its equivalent cone's wave drag, as an ogive nose does.
                if shoulder && matches!(transition.shape, NoseShape::Ogive { .. }) {
                    ogive.push(id.to_owned());
                }
                let angle = boattail_angle_rad(fore, aft, transition.length_m);
                if angle.is_some_and(|angle| past(angle, STEEP_BOATTAIL_RAD)) {
                    steep.push(id.to_owned());
                }
                if angle.is_some_and(|angle| past(angle, SUBSONIC_BOATTAIL_RULE_RAD)) {
                    ruled.push(id.to_owned());
                }
            }
            _ => {}
        }
    }
    let mach = max_mach.value;
    let supersonic = past(mach, SUPERSONIC_DRAG_MACH);
    let mut warnings = Vec::new();
    let mut warn = |issue, parts: Vec<String>| {
        warnings.push(IssueWarning {
            issue,
            max_mach,
            parts,
            detail: None,
        });
    };
    if past(mach, TRANSONIC_NOSE_DRAG_MACH) && !cone_like.is_empty() {
        warn(KnownIssue::TransonicNoseDrag, cone_like);
    }
    if past(mach, BASE_DRAG_HIGH_MACH) {
        warn(KnownIssue::BaseDrag, Vec::new());
    }
    if supersonic && !edged.is_empty() {
        warn(KnownIssue::SharpFinDrag, edged);
    }
    if past(mach, STEEP_BOATTAIL_MACH) && !steep.is_empty() {
        warn(KnownIssue::SteepBoattailDrag, steep);
    }
    if supersonic && !ogive_or_airfoil.is_empty() {
        warn(KnownIssue::SupersonicPressureDrag, ogive_or_airfoil);
    }
    // Every flight is subsonic for a time, so the rule's boattails warn at any speed.
    if !ruled.is_empty() {
        warn(KnownIssue::SubsonicBoattailDrag, ruled);
    }
    // So do a fin's edges and its junction, which lean either way at any speed.
    if !finned.is_empty() {
        warn(KnownIssue::FinEdgeDrag, finned.clone());
        warn(KnownIssue::FinInterferenceDrag, finned);
    }
    if !thick.is_empty() {
        warn(KnownIssue::ThickFinJunctionDrag, thick);
    }
    if supersonic && !square.is_empty() {
        warn(KnownIssue::SquareTrailingEdgeDrag, square);
    }
    if !screwed.is_empty() {
        warn(KnownIssue::RailButtonScrewDrag, screwed);
    }
    if supersonic && !ogive.is_empty() {
        warn(KnownIssue::OgiveWaveDrag, ogive);
    }
    // Its cause is not found, and two of its candidates, the base and the friction, are every
    // rocket's, so it warns on every rocket faster than sound.
    if supersonic {
        warn(KnownIssue::SupersonicWholeDrag, Vec::new());
    }
    // No tube fin rocket's drag is measured but by one rocket's flights and one tunnel test too
    // noisy to confirm or refute them, and a tube may choke at a speed no source bounds, so every
    // tube fin set warns at any speed.
    if !tube_finned.is_empty() {
        warn(KnownIssue::TubeFinDrag, tube_finned);
    }
    warnings
}

/// The friction issue a flight on HPR Sim's own drag meets: [#18][i18] whenever it has a top Mach
/// number, at any speed and on any finish, since Barrowman 1967 gives no rule for when a surface
/// is too rough to stay laminar ([`LAMINAR_FRICTION_PERCENT`]). Apart from [`issue_warnings`],
/// which reads the design's shape.
///
/// [i18]: https://github.com/nrdptel/fusionspace-eridanus/issues/18
#[must_use]
pub fn friction_issue_warnings(max_mach: Option<Peak>) -> Vec<IssueWarning> {
    max_mach
        .map(|max_mach| IssueWarning {
            issue: KnownIssue::TurbulentFriction,
            max_mach,
            parts: Vec::new(),
            detail: None,
        })
        .into_iter()
        .collect()
}

/// The power-off base rule's issue a flight on HPR Sim's own drag meets: [#913][i913] whenever
/// it has a top Mach number, since every flight is below Mach 0.5, where the rule reads low, for
/// a time ([`BASE_RULE_HIGH_MACH`]). Where `motor_burned`, its warning names [#633][i633] and
/// [#667][i667] too ([`IssueDetail::MotorBurned`]): while a motor burns, its case comes off the
/// base. Apart from [`issue_warnings`], which reads the design's shape; every rocket has a base.
///
/// [i913]: https://github.com/nrdptel/fusionspace-eridanus/issues/913
/// [i633]: https://github.com/nrdptel/fusionspace-eridanus/issues/633
/// [i667]: https://github.com/nrdptel/fusionspace-eridanus/issues/667
#[must_use]
pub fn base_rule_issue_warnings(max_mach: Option<Peak>, motor_burned: bool) -> Vec<IssueWarning> {
    max_mach
        .map(|max_mach| IssueWarning {
            issue: KnownIssue::BaseDragRule,
            max_mach,
            parts: Vec::new(),
            detail: motor_burned.then_some(IssueDetail::MotorBurned),
        })
        .into_iter()
        .collect()
}

/// The top Mach number's issue a flight meets: [#1019][i1019] whenever it has one, whatever its
/// drag, since the gap was measured on flights both codes fly on one declared drag
/// ([`TOP_MACH_LOW_PERCENT`]). Every warning with a Mach edge, and the envelope's bands, read the
/// top Mach number, so a flight just under an edge may be past it.
///
/// [i1019]: https://github.com/nrdptel/fusionspace-eridanus/issues/1019
#[must_use]
pub fn top_mach_issue_warnings(max_mach: Option<Peak>) -> Vec<IssueWarning> {
    max_mach
        .map(|max_mach| IssueWarning {
            issue: KnownIssue::TopMachReadsLow,
            max_mach,
            parts: Vec::new(),
            detail: None,
        })
        .into_iter()
        .collect()
}

/// The separated parts' issues a flight meets ([ADR-200][adr-200]), read from the bodies that
/// flew on their own ([`FlightResult::bodies`]), whatever the rocket's drag: each part's descent
/// is a point under its open devices ([`crate::recovery`]), never the rocket's drag.
///
/// - [#179][i179] when a body aft of a stage boundary flew on its own: a booster dropped at a
///   separation, or a parallel stage. Its first stage is past the nose's (stage 0), whatever
///   devices it carries; the error is unsized, so no speed at the split is excluded.
/// - [#666][i666] on the same condition: no log of a dropped part's flight has checked it.
/// - [#354][i354] when a body started its own flight with no drag area open (zero, or not a
///   number, so a broken one can't hide it), and no device opened at that same instant (an event
///   at its start time, as a device fired by the split with no lag is): it flies with no drag
///   until its first device opens. A canopy that fills from nothing (a fill time) opened on the
///   stack at the split also starts at zero, so it warns too: an over-warning, on the safe side.
///   The flight refuses such a part while it climbs through a fired device's lag, and refuses one
///   that lands with nothing open ([`crate::recovery`]), so what is left is mostly a part already
///   falling.
///
/// Each warns once, whatever the number of bodies that meet it, and only for a flight with a top
/// Mach number (`max_mach`), as the others.
///
/// [adr-200]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0200-the-separated-parts-warnings.md
/// [i179]: https://github.com/nrdptel/fusionspace-eridanus/issues/179
/// [i354]: https://github.com/nrdptel/fusionspace-eridanus/issues/354
/// [i666]: https://github.com/nrdptel/fusionspace-eridanus/issues/666
#[must_use]
pub fn separated_part_issue_warnings(
    result: &FlightResult,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let booster = result.bodies.iter().any(|body| body.stages.0 > 0);
    let drag_free = result.bodies.iter().any(|body| {
        // A device that opens at the start's own instant is an event at its time, after the
        // start sample. A NaN area or time is never open.
        let start = &body.start_sample;
        let open = |area_m2: f64| area_m2 > 0.0;
        !open(start.recovery_drag_area_m2)
            && !body
                .events
                .iter()
                .take_while(|event| event.sample.time_s <= start.time_s)
                .any(|event| open(event.sample.recovery_drag_area_m2))
    });
    [
        (booster, KnownIssue::BoosterAirframeDrag),
        (booster, KnownIssue::DroppedPartUnchecked),
        (drag_free, KnownIssue::DragFreeSeparatedPart),
    ]
    .into_iter()
    .filter(|(meets, _)| *meets)
    .map(|(_, issue)| IssueWarning {
        issue,
        max_mach,
        parts: Vec::new(),
        detail: None,
    })
    .collect()
}

/// The pushed partings' issue a flight meets ([#673][i673]), `ejections` being the flight's
/// ([`crate::Simulation::ejections`]): an ejection with a push ([`crate::Ejection::with_impulse`])
/// that fired where the body it parted had no attitude of its own, so the push's direction was
/// taken from that body's flight through the air ([ADR-086][adr-086]). That is the stack's first
/// parting once a device has deployed on it, at an earlier instant, and any parting of a body
/// flying on its own as a point, one at the instant it starts too. The stack flying whole with
/// nothing open, or only a device that opens at the parting's own instant, is pushed along its
/// axis, and meets none. A NaN deployment time counts as earlier, so a broken one can't hide it.
///
/// Warns once, whatever the number of partings that meet it, and only for a flight with a top
/// Mach number (`max_mach`), as the others. An ejection index past `ejections` is another
/// flight's, and meets none.
///
/// [adr-086]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-086-ejection-impulse-and-tumbling-pieces-2026-09-26
/// [i673]: https://github.com/nrdptel/fusionspace-eridanus/issues/673
#[must_use]
pub fn ejection_issue_warnings(
    ejections: &[crate::Ejection],
    result: &FlightResult,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    use crate::flight::EventKind;
    use core::cmp::Ordering::{Equal, Greater};
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let pushed = |kind: EventKind| match kind {
        EventKind::Ejection(index) => ejections
            .get(index)
            .is_some_and(|ejection| ejection.impulse_n_s != 0.0),
        _ => false,
    };
    // The stack's attitude freezes at its first deployment; one at the parting's own instant
    // isn't hung from yet. A NaN time counts as earlier, so a broken time warns.
    let on_the_stack = result.events.iter().any(|parting| {
        pushed(parting.kind)
            && result.events.iter().any(|event| {
                matches!(event.kind, EventKind::Deployment(_))
                    && !matches!(
                        event.sample.time_s.partial_cmp(&parting.sample.time_s),
                        Some(Greater | Equal)
                    )
            })
    });
    // A body's own events are its own flight's, as a point mass from its start, so each of its
    // partings, one at its start instant too, takes an assumed direction.
    let on_a_body = result
        .bodies
        .iter()
        .any(|body| body.events.iter().any(|parting| pushed(parting.kind)));
    if !(on_the_stack || on_a_body) {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::PushDirectionAssumed,
        max_mach,
        parts: Vec::new(),
        detail: None,
    }]
}

/// The delay's clock a flight meets ([#1813][i1813]): a charge fired on a motor's ejection delay
/// ([`crate::Trigger::MotorDelay`]), a device's in `devices` (its [`crate::EventKind::Trigger`]) or
/// an ejection's in `ejections` (its [`crate::EventKind::Ejection`]), on the flight or a separated
/// body. Such a charge fires the delay after the motor's curve ends, where NFPA 1125 times it from
/// the 5%-of-peak burn end. The warning lists the fired motors' mounts, each once in the
/// assembly's order, and keeps the longest gap between the two
/// ([`IssueDetail::DelayClock`]). A fired motor whose curve ends at its burn end exactly has no
/// gap; a flight whose every fired motor has none meets nothing. A NaN gap warns. At any speed,
/// whatever the drag; none for a flight with no top Mach number.
///
/// [i1813]: https://github.com/nrdptel/fusionspace-eridanus/issues/1813
#[must_use]
pub fn delay_clock_issue_warnings(
    assembly: &hpr_design::Assembly,
    devices: &[Device],
    ejections: &[crate::Ejection],
    result: &FlightResult,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    use crate::flight::EventKind;
    use crate::recovery::Trigger;
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let kinds = result.events.iter().map(|event| event.kind).chain(
        result
            .bodies
            .iter()
            .flat_map(|body| body.events.iter().map(|event| event.kind)),
    );
    let mut fired = vec![false; assembly.motors.len()];
    for kind in kinds {
        let trigger = match kind {
            EventKind::Trigger(index) => devices.get(index).map(|device| device.trigger),
            EventKind::Ejection(index) => ejections.get(index).map(|ejection| ejection.trigger),
            _ => None,
        };
        if let Some(Trigger::MotorDelay { motor }) = trigger
            && let Some(slot) = fired.get_mut(motor)
        {
            *slot = true;
        }
    }
    let mut parts: Vec<String> = Vec::new();
    let mut gap_s: Option<f64> = None;
    for (placed, _) in assembly
        .motors
        .iter()
        .zip(&fired)
        .filter(|(_, fired)| **fired)
    {
        let motor = &placed.mounted.motor;
        let gap = motor.burnout_time_s() - motor.curve().burn_window_s().1;
        if gap == 0.0 {
            continue;
        }
        if !parts.contains(&placed.mount) {
            parts.push(placed.mount.clone());
        }
        // A NaN gap is kept over any number, so a broken curve can't hide behind another.
        gap_s = Some(match gap_s {
            Some(longest) if !(gap.is_nan() || gap > longest) => longest,
            _ => gap,
        });
    }
    let Some(gap_s) = gap_s else {
        return Vec::new();
    };
    vec![IssueWarning {
        issue: KnownIssue::DelayFromCurveEnd,
        max_mach,
        parts,
        detail: Some(IssueDetail::DelayClock { gap_s }),
    }]
}

/// One flight's events as `(kind, time s, airspeed m/s)`, for [`opened_devices`]: the flight's
/// own (the stack's) or a separated body's, with its last sample's time and airspeed and, for a
/// body, its first's ([`crate::BodyFlight::start_sample`]) and the pieces it lands with.
struct Track {
    events: Vec<(crate::flight::EventKind, f64, f64)>,
    last: (f64, f64),
    start: Option<(f64, f64)>,
    body: usize,
    pieces: Vec<usize>,
}

/// Each device of the flight that opened in `result`, by its index in the flight's devices
/// (`devices`), with the slowest and the fastest airspeeds the flight's events saw it fall at once
/// open, m/s, or `None` where none came after its opening.
///
/// They are read at the samples later than its opening, up to its release: the events and the last
/// sample of each part that carried it. A device rides its piece ([`Device::body`]). The stack
/// carries every piece until it comes apart; past that, the separated body that lands with the
/// piece ([`crate::BodyFlight::pieces`]) does, from its first sample, which stands for the stack's
/// last. A body the piece rode between those two is read only there, where it handed the piece
/// on. The sample at the opening is left out: it is the rocket's speed before the device acts. A
/// NaN airspeed makes both NaN, so a broken one can't hide a warning.
pub(crate) fn opened_devices(
    devices: &[Device],
    result: &FlightResult,
) -> Vec<(usize, Option<(f64, f64)>)> {
    use crate::flight::EventKind;
    let own = Track {
        events: result
            .events
            .iter()
            .map(|event| (event.kind, event.sample.time_s, event.sample.airspeed_m_s))
            .collect(),
        last: (result.final_sample.time_s, result.final_sample.airspeed_m_s),
        start: None,
        body: usize::MAX,
        pieces: Vec::new(),
    };
    let tracks: Vec<Track> = std::iter::once(own)
        .chain(result.bodies.iter().map(|body| {
            Track {
                events: body
                    .events
                    .iter()
                    .map(|event| (event.kind, event.sample.time_s, event.sample.airspeed_m_s))
                    .collect(),
                last: (body.final_sample.time_s, body.final_sample.airspeed_m_s),
                start: Some((body.start_sample.time_s, body.start_sample.airspeed_m_s)),
                body: body.body,
                pieces: body.pieces.clone(),
            }
        }))
        .collect();
    // The tracks that carry `piece`, in order: the stack, then the body that lands with it.
    let carriers = |piece: usize| -> Vec<usize> {
        let lands = tracks.iter().skip(1).position(|track| {
            track.pieces.contains(&piece) || (track.pieces.is_empty() && track.body == piece)
        });
        lands.map_or_else(|| vec![0], |at| vec![0, at + 1])
    };
    let mut opened = Vec::new();
    for (k, track) in tracks.iter().enumerate() {
        for (at, &(kind, opened_s, _)) in track.events.iter().enumerate() {
            let EventKind::Deployment(index) = kind else {
                continue;
            };
            let chain = devices
                .get(index)
                .map_or_else(|| vec![k], |device| carriers(device.body));
            let path = chain
                .iter()
                .position(|&c| c == k)
                .map_or_else(|| vec![k], |from| chain[from..].to_vec());
            let mut speeds_m_s = Vec::new();
            let mut seen = |(time_s, speed_m_s): (f64, f64)| {
                if time_s > opened_s {
                    speeds_m_s.push(speed_m_s);
                }
            };
            'path: for (n, &c) in path.iter().enumerate() {
                let next = path.get(n + 1).and_then(|&next| tracks[next].start);
                let skip = if c == k { at + 1 } else { 0 };
                for &(kind, time_s, speed_m_s) in tracks[c].events.iter().skip(skip) {
                    if next.is_some_and(|(handed_s, _)| time_s > handed_s) {
                        break;
                    }
                    seen((time_s, speed_m_s));
                    if kind == EventKind::Release(index) {
                        break 'path;
                    }
                }
                seen(next.unwrap_or(tracks[c].last));
            }
            let span = speeds_m_s.iter().fold(None, |span, &v| match span {
                None => Some((v, v)),
                Some((slowest, fastest)) => Some((smallest(slowest, v), largest(fastest, v))),
            });
            opened.push((index, span));
        }
    }
    opened.sort_by_key(|&(index, _)| index);
    opened
}

/// The indices in `devices` of the devices that opened in `result`, the flight's or a separated
/// part's, before another on the same body ([`Device::body`]) opened, and were still attached
/// when it did: not released by it ([`Device::released_by`], which cuts a drogue away once the
/// main is fully open) nor released before it opened. Neither may be a tumble, whose drag is the
/// airframe's own. Two that open at the same instant descend as one set from the start, so
/// neither is the other's drogue. In `devices`' order, each once.
fn devices_beside_later_ones(devices: &[Device], result: &FlightResult) -> Vec<usize> {
    use crate::flight::EventKind;
    let events = result
        .events
        .iter()
        .map(|event| (event.kind, event.sample.time_s))
        .chain(result.bodies.iter().flat_map(|body| {
            body.events
                .iter()
                .map(|event| (event.kind, event.sample.time_s))
        }));
    // The first opening and the first release of each device, on whichever track it is.
    let mut opened_s: Vec<Option<f64>> = vec![None; devices.len()];
    let mut released_s: Vec<Option<f64>> = vec![None; devices.len()];
    for (kind, time_s) in events {
        let (slot, index) = match kind {
            EventKind::Deployment(index) => (&mut opened_s, index),
            EventKind::Release(index) => (&mut released_s, index),
            _ => continue,
        };
        if let Some(at) = slot.get_mut(index) {
            *at = Some(at.map_or(time_s, |earlier: f64| earlier.min(time_s)));
        }
    }
    let canopy = |index: usize| !matches!(devices[index].drag, DeviceDrag::Tumble { .. });
    (0..devices.len())
        .filter(|&first| {
            let Some(first_s) = opened_s[first].filter(|_| canopy(first)) else {
                return false;
            };
            (0..devices.len()).any(|later| {
                let Some(later_s) = opened_s[later].filter(|_| canopy(later)) else {
                    return false;
                };
                later != first
                    && devices[later].body == devices[first].body
                    && first_s < later_s
                    && devices[first].released_by != Some(later)
                    && released_s[first].is_none_or(|cut_s| cut_s > later_s)
            })
        })
        .collect()
}

/// The descent's known issues a flight meets, for the devices that opened in `result`, the
/// flight's or a separated part's, `devices` being the flight's devices
/// ([`crate::Simulation::recovery`]). They hold at any speed, whatever the rocket's drag:
///
/// - [#741][i741], where a parachute opens: a canopy ([`DeviceDrag::Canopy`]) or a drag area
///   given directly ([`DeviceDrag::DragArea`]), as an OpenRocket file's parachute is flown. A
///   drag area may be a streamer's with a drag coefficient stated, which then warns as a
///   parachute: an over-warning.
/// - [#756][i756], where any device but a tumble opens: a tumble's drag is the airframe's own.
/// - [#1165][i1165], where a streamer whose drag a correlation gives opens
///   ([`DeviceDrag::Streamer`]). Nothing says whether it is pleated, rolled or flat, so it warns
///   wherever one may be.
/// - [#1038][i1038], where any device but a tumble opens: its opening shock is flown on an
///   inflation law ([`crate::Inflation`]) that no measured hobby opening checks, whichever law.
///   A tumble has no inflation: its drag is the airframe's own from the instant it starts.
/// - [#2133][i2133], where a device but a tumble stays attached when a later one on its body, not
///   a tumble, opens: a drogue beside a main, whose drag areas the descent adds whole.
/// - [#1811](https://github.com/nrdptel/fusionspace-eridanus/issues/1811), where a device opened
///   on Knacke's fill constant: its filling time is fixed from its airspeed at line stretch, so
///   one deployed near rest falls almost drag-free for a long stretch.
///
/// Each warns once, whatever the number of devices that meet it, and only for a flight with a
/// top Mach number (`max_mach`), as the others. A device index past `devices` is another
/// flight's, and meets none.
///
/// [i741]: https://github.com/nrdptel/fusionspace-eridanus/issues/741
/// [i756]: https://github.com/nrdptel/fusionspace-eridanus/issues/756
/// [i1165]: https://github.com/nrdptel/fusionspace-eridanus/issues/1165
/// [i1038]: https://github.com/nrdptel/fusionspace-eridanus/issues/1038
/// [i2133]: https://github.com/nrdptel/fusionspace-eridanus/issues/2133
#[must_use]
pub fn recovery_issue_warnings(
    devices: &[Device],
    result: &FlightResult,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let opened_devices: Vec<&Device> = opened_devices(devices, result)
        .into_iter()
        .filter_map(|(index, _)| devices.get(index))
        .collect();
    let opened: Vec<&DeviceDrag> = opened_devices.iter().map(|device| &device.drag).collect();
    let any = |meets: fn(&DeviceDrag) -> bool| opened.iter().any(|drag| meets(drag));
    // A device opened on Knacke's fill constant (#1811), whatever its airspeed at line stretch.
    let fills_on_knackes_constant = opened_devices
        .iter()
        .any(|device| matches!(device.inflation, crate::Inflation::FillConstant { .. }));
    [
        (
            any(|drag| {
                matches!(
                    drag,
                    DeviceDrag::Canopy { .. } | DeviceDrag::DragArea { .. }
                )
            }),
            KnownIssue::CanopyDragAtSpeed,
        ),
        (
            any(|drag| !matches!(drag, DeviceDrag::Tumble { .. })),
            KnownIssue::AirframeDragUnderDevice,
        ),
        (
            any(|drag| matches!(drag, DeviceDrag::Streamer { .. })),
            KnownIssue::PleatedStreamer,
        ),
        (
            any(|drag| !matches!(drag, DeviceDrag::Tumble { .. })),
            KnownIssue::OpeningLoadUnmeasured,
        ),
        (
            !devices_beside_later_ones(devices, result).is_empty(),
            KnownIssue::DrogueBesideMain,
        ),
        (
            fills_on_knackes_constant,
            KnownIssue::FillTimeFromLineStretch,
        ),
    ]
    .into_iter()
    .filter(|(meets, _)| *meets)
    .map(|(_, issue)| IssueWarning {
        issue,
        max_mach,
        parts: Vec::new(),
        detail: None,
    })
    .collect()
}

/// The models a flight flies past their fit ([#1264][i1264]), as one warning whose detail says
/// which ([`IssueDetail::PastFits`]):
///
/// - each streamer that opened in `result` past a range its correlation was fitted over
///   ([`StreamerModel::fitted_ranges`]): its planform's, or the airspeeds the flight's events saw
///   it fall at once open, to its release or its landing, on the stack and on the part that lands
///   with it, the fastest against the top of the fit's speeds and the slowest against the bottom.
///   Those speeds are read at the events, not between them, so a streamer can pass its fit's
///   speeds unseen: high up, where the air is thinner, it falls faster than at the events below;
/// - `motor_curve_as_measured`, where a motor burned that flies its thrust curve as measured at
///   every air pressure. Nothing records the test stand's pressure, so the curve may be off at
///   any site, and this warns on every such flight.
///
/// `devices` are the flight's devices ([`crate::Simulation::recovery`]). Empty where neither
/// holds, and for a flight with no top Mach number (`max_mach`), as the others.
///
/// [i1264]: https://github.com/nrdptel/fusionspace-eridanus/issues/1264
#[must_use]
pub fn fit_issue_warnings(
    devices: &[Device],
    result: &FlightResult,
    motor_curve_as_measured: bool,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let streamers: Vec<StreamerPastFit> = opened_devices(devices, result)
        .into_iter()
        .filter_map(|(index, speeds_m_s)| {
            let device = devices.get(index)?;
            let DeviceDrag::Streamer {
                length_m,
                width_m,
                surface_density_kg_m2,
                model,
            } = device.drag
            else {
                return None;
            };
            StreamerPastFit::of(
                &device.name,
                model,
                [length_m, width_m, surface_density_kg_m2],
                speeds_m_s,
            )
        })
        .collect();
    if streamers.is_empty() && !motor_curve_as_measured {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::PastItsFit,
        max_mach,
        parts: Vec::new(),
        detail: Some(IssueDetail::PastFits {
            streamers,
            motor_curve_as_measured,
        }),
    }]
}

/// Whether a motor burned in `result` that flies its thrust curve as measured at every air
/// pressure, `assembly` being the flight's launch assembly ([`fit_issue_warnings`]): a motor not
/// set to fail ([`hpr_design::PlacedMotor::fails`]) with no nozzle, or a nozzle with no test-stand
/// pressure ([`hpr_motor::Nozzle::reference_pressure_pa`]), and a motor burned: the rocket left the
/// pad, or a motor lit in the air or burned out. Motors read from `.eng` and `.rse` files or the
/// catalog carry no nozzle. A flight whose only such motor never lit, while another burned, still
/// meets it: an over-warning.
#[must_use]
pub fn motor_curve_as_measured(assembly: &hpr_design::Assembly, result: &FlightResult) -> bool {
    use crate::flight::EventKind;
    let burned = result.events.iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Liftoff | EventKind::Ignition(_) | EventKind::Burnout
        )
    });
    burned
        && assembly.motors.iter().any(|placed| {
            !placed.fails
                && placed
                    .mounted
                    .motor
                    .nozzle()
                    .and_then(|nozzle| nozzle.reference_pressure_pa)
                    .is_none()
        })
}

/// The widest nozzle exit, m², whose thrust is corrected from a test stand taken to be at
/// standard sea-level pressure ([#2073][i2073], [`stand_pressure_issue_warnings`]), among the
/// motors of `assembly`, the flight's launch assembly, where a motor burned in `result`: a motor
/// not set to fail whose nozzle's test-stand pressure
/// ([`hpr_motor::Nozzle::reference_pressure_pa`]) is exactly
/// [`hpr_motor::motor::STANDARD_SEA_LEVEL_PRESSURE_PA`], the stand-in for a stand no file records.
/// Every `.ork` motor that states a nozzle exit flies it, as does a design file that gives that
/// pressure; one that gives another, its own stand's, doesn't meet it. A motor burned as
/// [`motor_curve_as_measured`] takes it: the rocket left the pad, or a motor lit in the air or
/// burned out. `None` where none meets it.
///
/// Three over-warnings, each toward trusting the numbers less: as #1264's, a flight whose only
/// such motor never lit, while another burned, still meets it; one whose only such motor lights
/// in the air is told its rail-exit speed reads high, though only the later flight does; and a
/// design file whose stand really was at standard sea-level pressure meets it too.
///
/// [i2073]: https://github.com/nrdptel/fusionspace-eridanus/issues/2073
#[must_use]
pub fn assumed_stand_pressure(
    assembly: &hpr_design::Assembly,
    result: &FlightResult,
) -> Option<f64> {
    use crate::flight::EventKind;
    let burned = result.events.iter().any(|event| {
        matches!(
            event.kind,
            EventKind::Liftoff | EventKind::Ignition(_) | EventKind::Burnout
        )
    });
    if !burned {
        return None;
    }
    assembly
        .motors
        .iter()
        .filter(|placed| !placed.fails)
        .filter_map(|placed| placed.mounted.motor.nozzle())
        .filter(|nozzle| {
            nozzle.reference_pressure_pa == Some(hpr_motor::motor::STANDARD_SEA_LEVEL_PRESSURE_PA)
        })
        .map(|nozzle| nozzle.exit_area_m2())
        .reduce(largest)
}

/// [#2073][i2073]'s warning where a motor burned with its thrust corrected from the stand-in
/// sea-level test stand ([`assumed_stand_pressure`]), `widest_exit_area_m2` the widest such
/// nozzle exit, m², which the message sizes the error on. Empty where none did, and for a flight
/// with no top Mach number (`max_mach`), as the others.
///
/// [i2073]: https://github.com/nrdptel/fusionspace-eridanus/issues/2073
#[must_use]
pub fn stand_pressure_issue_warnings(
    widest_exit_area_m2: Option<f64>,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let (Some(exit_area_m2), Some(max_mach)) = (widest_exit_area_m2, max_mach) else {
        return Vec::new();
    };
    vec![IssueWarning {
        issue: KnownIssue::AssumedStandPressure,
        max_mach,
        parts: Vec::new(),
        detail: Some(IssueDetail::StandPressure { exit_area_m2 }),
    }]
}

/// The larger of two numbers, NaN if either is, so a broken one can't hide a warning.
fn largest(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// The smaller of `a` and `b`, NaN if either is: [`largest`]'s other end.
fn smallest(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// The nose cones and transitions of `layout` whose shoulder is out of place
/// ([#1777](https://github.com/nrdptel/fusionspace-eridanus/issues/1777)), in the layout's order.
/// A shoulder fits into the body part next to it on the same airframe or pod set, the one behind
/// for an aft shoulder and the one ahead for a fore shoulder, as the design checks find it. It is
/// out of place where it runs past that part's far end by more than
/// [`LENGTH_TOLERANCE_M`](hpr_design::tree::LENGTH_TOLERANCE_M), as the check
/// `shoulder_past_tube_end` finds; or where it overlaps, along the axis by more than that, a rigid
/// part directly inside that body part (an inner tube, ring, bulkhead or coupler: not a packed
/// part, which can squeeze) that reaches past the shoulder's bore by more than a fit's tolerance
/// ([`fit_tolerance_m`](hpr_design::checks::fit_tolerance_m), as the checks allow an internal
/// part), or that its cap crosses. A shoulder with no body part next to it is left out, as the
/// checks leave it.
///
/// Either part may be the one drawn wrong, so which way the center of gravity moves is not known:
/// mass drawn ahead of where it truly sits reads the margin high. A NaN station or radius counts,
/// so a broken one can't hide the warning.
fn shoulders_out_of_place(layout: &Layout) -> Vec<String> {
    let tolerance = hpr_design::tree::LENGTH_TOLERANCE_M;
    // Unordered, as with a NaN, counts as past.
    let past = |a: f64, b: f64| {
        a.partial_cmp(&(b + tolerance))
            .is_none_or(core::cmp::Ordering::is_gt)
    };
    let mut out = Vec::new();
    for (index, component) in layout.components.iter().enumerate() {
        let (fore_shoulder, aft_shoulder) = match &component.part {
            Part::NoseCone(nose) => (None, nose.shoulder),
            Part::Transition(transition) => (transition.fore_shoulder, transition.aft_shoulder),
            _ => continue,
        };
        // The body parts on this airframe or pod set, forward to aft, as the checks line them.
        let mut line: Vec<(usize, &PlacedComponent)> = layout
            .components
            .iter()
            .enumerate()
            .filter(|(_, c)| c.part.is_body() && c.parent == component.parent)
            .collect();
        line.sort_by(|a, b| a.1.fore_station_m.total_cmp(&b.1.fore_station_m));
        let Some(at) = line.iter().position(|&(i, _)| i == index) else {
            continue;
        };
        let shoulders = [
            (
                false,
                fore_shoulder,
                at.checked_sub(1).and_then(|k| line.get(k)),
            ),
            (true, aft_shoulder, line.get(at + 1)),
        ];
        let out_of_place = shoulders.into_iter().any(|(aft, shoulder, tube)| {
            let (Some(shoulder), Some(&(tube_index, tube))) = (shoulder, tube) else {
                return false;
            };
            let tube_aft_m = tube.fore_station_m + tube.length_m;
            // Its span along the axis, and its far end, where a cap closes it.
            let (fore_m, aft_m, far_m) = if aft {
                let end = component.fore_station_m + component.length_m;
                (end, end + shoulder.length_m, end + shoulder.length_m)
            } else {
                let end = component.fore_station_m;
                (end - shoulder.length_m, end, end - shoulder.length_m)
            };
            let past_end = if aft {
                past(aft_m, tube_aft_m)
            } else {
                past(tube.fore_station_m, fore_m)
            };
            let bore_m = shoulder.outer_radius_m - shoulder.thickness_m;
            let axis = tube.part.axis_offset_m();
            let crosses = layout.components.iter().any(|inside| {
                if inside.parent != Some(tube_index)
                    || inside.part.is_external()
                    || inside.part.packing().is_some()
                {
                    return false;
                }
                let Some(reach_m) = inside.part.reach_from_m(axis) else {
                    return false;
                };
                let (inside_fore_m, inside_aft_m) = (
                    inside.fore_station_m,
                    inside.fore_station_m + inside.length_m,
                );
                let overlaps = past(inside_aft_m.min(aft_m) - inside_fore_m.max(fore_m), 0.0);
                // A part drawn wider than the bore by no more than a fit's tolerance can be made
                // to fit, as the design checks judge an internal part's.
                let through_wall = past(
                    reach_m,
                    bore_m + hpr_design::checks::fit_tolerance_m(bore_m),
                );
                let through_cap =
                    shoulder.capped && past(far_m, inside_fore_m) && past(inside_aft_m, far_m);
                overlaps && (through_wall || through_cap)
            });
            past_end || crosses
        });
        if out_of_place {
            out.push(component.id.clone());
        }
    }
    out
}

/// The out-of-place shoulders' issue a flight meets
/// ([#1777](https://github.com/nrdptel/fusionspace-eridanus/issues/1777)): where any nose cone or
/// transition of `layout` has a shoulder past the end of the body part it fits into, or through a
/// rigid part inside it by more than the design checks' fit tolerance, at any speed and whatever
/// the drag or normal force, as it is the rocket's mass. The layout is the launch stack's, which
/// holds every shoulder. Empty for a flight with no top Mach number.
#[must_use]
pub fn shoulder_issue_warnings(layout: &Layout, max_mach: Option<Peak>) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let parts = shoulders_out_of_place(layout);
    if parts.is_empty() {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::ShoulderOutOfPlace,
        max_mach,
        parts,
        detail: None,
    }]
}

/// The rail's issue a flight meets, which bears on its rail-exit speed and reads it high, the side
/// that flatters a minimum-speed check ([ADR-440][adr-440]): [#1201][i1201] where `guides` has
/// none, no rail button or launch lug, so the rail exit is taken where the aft end passes the
/// rail's top ([`Guides::exit_travel_m`]).
///
/// It holds at any speed and whatever the drag, as the rail is no part of it. The guides are the
/// launch stack's, which stands on the rail. `left_rail` is whether the flight left it, so has a
/// rail-exit speed to print; a flight that didn't, or one with no top Mach number, doesn't meet it.
///
/// [adr-440]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0440-m10-2b18-in-six-and-the-rail-exit-warnings.md
/// [i1201]: https://github.com/nrdptel/fusionspace-eridanus/issues/1201
#[must_use]
pub fn rail_issue_warnings(
    guides: &Guides,
    left_rail: bool,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach.filter(|_| left_rail) else {
        return Vec::new();
    };
    if guides.last_guide_station_m.is_some() {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::NoRailGuides,
        max_mach,
        parts: Vec::new(),
        detail: None,
    }]
}

/// The late ignition's issue a flight meets ([#1236][i1236], [ADR-442][adr-442]): every motor
/// lit after the apogee ([`FlightSummary::late_ignitions`]), named by its designation, its mount
/// listed in the warning's parts, with the apogee's height from `result` and the highest the
/// rocket reached from the first of them on
/// ([`FlightSummary::max_height_after_late_ignition_m`], or a body of `result`'s split from the
/// flight after it, if higher). At any speed, whatever the drag; none for a flight with
/// no top Mach number or no motor lit after its apogee.
///
/// It warns of [#2124][i2124] too, for every motor lit while the flight falls (its
/// [`crate::EventKind::Ignition`]'s vertical speed below zero, or NaN) with no apogee event at or
/// before it: a flight begun in the air on its way down, which has no apogee to count from. Its
/// parts are those motors' mounts. A motor lit on the way up, before the apogee, meets neither.
///
/// [i1236]: https://github.com/nrdptel/fusionspace-eridanus/issues/1236
/// [i2124]: https://github.com/nrdptel/fusionspace-eridanus/issues/2124
/// [adr-442]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0442-m10-2b31-the-flights-path.md
#[must_use]
pub fn late_ignition_issue_warnings(
    assembly: &hpr_design::Assembly,
    result: &FlightResult,
    summary: &FlightSummary,
) -> Vec<IssueWarning> {
    let Some(max_mach) = summary.max_mach else {
        return Vec::new();
    };
    let placed = |index: usize| assembly.motors.get(index);
    let mut warnings = Vec::new();
    // Lit while falling with no apogee yet (#2124): `FlightMetrics` lists no late ignition then.
    let apogee_s = result
        .event(crate::flight::EventKind::Apogee)
        .map(|event| event.sample.time_s);
    let mut unseen: Vec<String> = Vec::new();
    for event in &result.events {
        let crate::flight::EventKind::Ignition(index) = event.kind else {
            continue;
        };
        let speed = event.sample.vertical_speed_m_s;
        let falling = speed.is_nan() || speed < 0.0;
        let no_apogee_yet = apogee_s.is_none_or(|apogee_s| apogee_s > event.sample.time_s);
        if falling
            && no_apogee_yet
            && let Some(motor) = placed(index)
            && !unseen.contains(&motor.mount)
        {
            unseen.push(motor.mount.clone());
        }
    }
    if !unseen.is_empty() {
        warnings.push(IssueWarning {
            issue: KnownIssue::LitWithoutApogee,
            max_mach,
            parts: unseen,
            detail: None,
        });
    }
    if summary.late_ignitions.is_empty() {
        return warnings;
    }
    let mut parts: Vec<String> = Vec::new();
    for late in &summary.late_ignitions {
        if let Some(motor) = placed(late.motor)
            && !parts.contains(&motor.mount)
        {
            parts.push(motor.mount.clone());
        }
    }
    let motors = summary
        .late_ignitions
        .iter()
        .map(|late| LateMotor {
            designation: placed(late.motor).map_or_else(
                || format!("motor {}", late.motor),
                |motor| motor.mounted.designation.clone(),
            ),
            ignition_s: late.time_s,
            after_apogee_s: late.after_apogee_s,
        })
        .collect();
    // Every late ignition is counted from the apogee event, so the flight has one.
    let apogee_m = result
        .event(crate::flight::EventKind::Apogee)
        .map_or(f64::NAN, |event| event.sample.height_above_ground_m);
    // The flight's own climb from the first late ignition on, then any body that split from it
    // after: a climb that coasts on in separated bodies tops out there.
    let first_s = summary
        .late_ignitions
        .iter()
        .map(|late| late.time_s)
        .fold(f64::INFINITY, f64::min);
    let split_after =
        |start: &crate::recovery::BodySample| start.time_s.is_nan() || start.time_s >= first_s;
    let bodies = result
        .bodies
        .iter()
        .filter(|body| split_after(&body.start_sample))
        .flat_map(|body| {
            std::iter::once(&body.start_sample)
                .chain(body.events.iter().map(|event| &event.sample))
                .chain(std::iter::once(&body.final_sample))
        });
    let highest_m = bodies.map(|sample| sample.height_above_ground_m).fold(
        summary
            .max_height_after_late_ignition_m
            .map_or(f64::NAN, |peak| peak.value),
        largest,
    );
    warnings.insert(
        0,
        IssueWarning {
            issue: KnownIssue::MotorLitAfterApogee,
            max_mach,
            parts,
            detail: Some(IssueDetail::LateIgnitions {
                motors,
                apogee_m,
                highest_m,
            }),
        },
    );
    warnings
}

/// The unstable sustainer's issue a flight meets ([#670][i670], [ADR-442][adr-442]): the least
/// static margin after the first separation
/// ([`FlightSummary::min_sustainer_static_margin_cal`]) below zero, a NaN counting as below; or,
/// where that margin is undefined, a static pitch-moment slope above zero
/// ([`FlightSummary::max_sustainer_moment_slope_per_rad`]), a NaN counting as above; or, where
/// neither holds, the margin at the flight's own Mach number
/// ([`FlightSummary::min_sustainer_flight_margin_cal`]) below zero, a NaN counting as below
/// ([ADR-477][adr-477]). The detail gives the margin that is below zero, and is `None` for the
/// slope alone. At any speed, whatever the drag; none for a flight with no top Mach number or no
/// sustainer flown before apogee.
///
/// [i670]: https://github.com/nrdptel/fusionspace-eridanus/issues/670
/// [adr-442]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0442-m10-2b31-the-flights-path.md
/// [adr-477]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0477-a-rocket-is-judged-at-its-own-speed-too.md
#[must_use]
pub fn sustainer_issue_warnings(summary: &FlightSummary) -> Vec<IssueWarning> {
    let Some(max_mach) = summary.max_mach else {
        return Vec::new();
    };
    // Written out so a NaN warns.
    let below_zero = |least: &Peak| least.value.is_nan() || least.value < 0.0;
    let at_rest = summary.min_sustainer_static_margin_cal.filter(below_zero);
    let turned_away = summary
        .max_sustainer_moment_slope_per_rad
        .is_some_and(|peak| peak.value.is_nan() || peak.value > 0.0);
    // Its own speed only where nothing at Mach 0 warns, as the flag under power takes them.
    let at_speed = summary
        .min_sustainer_flight_margin_cal
        .filter(|least| at_rest.is_none() && !turned_away && below_zero(least));
    let least = at_rest.or(at_speed);
    if least.is_none() && !turned_away {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::UnstableSustainer,
        max_mach,
        parts: Vec::new(),
        detail: least.map(|least| IssueDetail::SustainerMargin {
            margin_cal: least.value,
            time_s: least.time_s,
            at_flight_mach: at_speed.is_some(),
        }),
    }]
}

/// The off-the-rail angle's issue a flight meets ([#1538][i1538], [ADR-442][adr-442]): an angle
/// of attack past [`OFF_RAIL_ANGLE_RAD`] from the start of tip-off, or the rail exit without one,
/// to [`HIGH_ANGLE_GRACE_S`] after the rail exit
/// ([`FlightSummary::max_angle_of_attack_off_rail_rad`]), a NaN counting as past. That is the
/// window the high angle of attack's flag ([`crate::EnvelopeFlag::HighAngleOfAttack`]) leaves
/// out, and where a crosswind turns a rocket just off the rail. At any speed, whatever the drag (a
/// drag of the flight's own leaves HPR Sim's normal force in place); a flight on a normal-force
/// table of its own doesn't meet it, as it meets none of the stability issues, and its caller
/// leaves it out. None for a flight with no top Mach number or one that never left a rail.
///
/// [i1538]: https://github.com/nrdptel/fusionspace-eridanus/issues/1538
/// [adr-442]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0442-m10-2b31-the-flights-path.md
#[must_use]
pub fn off_rail_issue_warnings(summary: &FlightSummary) -> Vec<IssueWarning> {
    let Some(max_mach) = summary.max_mach else {
        return Vec::new();
    };
    let Some(angle) = summary
        .max_angle_of_attack_off_rail_rad
        .filter(|peak| past(peak.value, OFF_RAIL_ANGLE_RAD))
    else {
        return Vec::new();
    };
    vec![IssueWarning {
        issue: KnownIssue::OffRailAngleOfAttack,
        max_mach,
        parts: Vec::new(),
        detail: Some(IssueDetail::OffRailAngle {
            angle_rad: angle.value,
            time_s: angle.time_s,
        }),
    }]
}

/// The off-axis center of gravity's issue a flight meets ([#219][i219], [ADR-201][adr-201]):
/// when the center of gravity sits more than [`OFF_AXIS_CG_LIMIT_M`] from the rocket's axis in
/// any of `masses`, a NaN distance counting as more. A flight passes each vehicle it flew's
/// samples ([`crate::FlownVehicle::mass_samples`]): the stack at launch, at each motor's ignition
/// and burnout and fully burnt, and each sustainer from its separation to its end. Its distance is
/// `√(x² + y²)` of [`MassProperties::cg_m`], the largest over them. HPR Sim's equations of motion are
/// written about the nose tip with the center of gravity where it is, so the thrust along the
/// axis turns the rocket about an offset one; no reference sizes how much that does, so the
/// warning holds whatever the drag and at any speed. None for a flight with no top Mach number.
///
/// [i219]: https://github.com/nrdptel/fusionspace-eridanus/issues/219
/// [adr-201]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0201-the-unknown-signs.md
#[must_use]
pub fn center_of_gravity_issue_warnings(
    masses: &[MassProperties],
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let offset_m = masses
        .iter()
        .map(|mass| mass.cg_m.x.hypot(mass.cg_m.y))
        .fold(f64::NEG_INFINITY, largest);
    // Written out so a NaN distance warns; no samples at all is none off the axis.
    if offset_m <= OFF_AXIS_CG_LIMIT_M {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::OffAxisCenterOfGravity,
        max_mach,
        parts: Vec::new(),
        detail: Some(IssueDetail::CenterOfGravityOffset { offset_m }),
    }]
}

/// The single pod's issue a flight meets ([#213][i213], [ADR-201][adr-201]): a pod set of one
/// pod ([`hpr_design::PodSet::count`]) off the rocket's axis (a radial offset not 0, a NaN one
/// counting as off) that holds at least one part, listing those pod sets' ids in the layout's
/// order. A pod set holding nothing adds no force ([`hpr_aero::AeroModel::new`]); two pods or more
/// stand evenly round the axis, so their offsets add to zero and so do the moments HPR Sim leaves out
/// ([`hpr_aero::PodSetAero`]). A parallel stage is laid out as a pod set
/// ([`hpr_design::ParallelStage`]), so a single strap-on booster counts. A single pod inside a
/// set of several counts too, though the copies' moments may cancel: an over-warning, on the safe
/// side. At any speed and whatever the drag; none for a flight with no top Mach number.
///
/// [i213]: https://github.com/nrdptel/fusionspace-eridanus/issues/213
/// [adr-201]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0201-the-unknown-signs.md
#[must_use]
pub fn pod_issue_warnings(layout: &Layout, max_mach: Option<Peak>) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let parts: Vec<String> = layout
        .components
        .iter()
        .enumerate()
        .filter(|(index, component)| {
            matches!(&component.part, Part::PodSet(set)
                if set.count == 1 && !(set.radial_offset_m == 0.0))
                && layout
                    .components
                    .iter()
                    .any(|child| child.parent == Some(*index))
        })
        .map(|(_, component)| component.id.clone())
        .collect();
    if parts.is_empty() {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::SinglePodMoment,
        max_mach,
        parts,
        detail: None,
    }]
}

/// The inertia issues of a stage's overrides a flight meets ([#1424][i1424], [#1432][i1432]),
/// each listing the stages that meet it, in the layout's order. Both hold for a stage whose
/// overrides leave its parts in place ([`StageOverrideRule::PartsInPlace`], the rule the `.ork`
/// reader gives a stage whose override covers its parts) and state no inertia of their own:
///
/// - **#1424**, a stage on the axis whose overrides state its mass or its center of gravity
///   ([`hpr_design::Overrides::mass_kg`], [`hpr_design::Overrides::cg_aft_m`]). HPR Sim weighs
///   it as one body at the stage's center `c`, the stated one or else its parts'. OpenRocket
///   24.12 sums, about the rocket's center `X`, its parts where the design puts them and a point
///   at `c`: what the overrides add, or the whole stated mass under a mass that covers the parts.
///   With the parts' mass `m` and their center `x`, the two differ by `2 m (x − c)(c − X)` beside
///   an added mass, and by `m (c − X)²` more under a covering mass, which counts the parts twice.
///   Both are zero until a motor or another stage moves `X` off `c`. The sum is pinned to 1e-12
///   on the lower of two stages and, beside an added mass, with a motor aboard; a covering mass
///   alone with a motor aboard has no probe yet
///   ([#2078](https://github.com/nrdptel/fusionspace-eridanus/issues/2078)).
/// - **#1432**, a parallel stage ([`hpr_design::PlacedStage::hung_on`]) whose overrides state its
///   mass or its center. OpenRocket sums each booster where the design puts it beside a point at
///   the stage's center, the whole stated mass under a mass that covers them.
///
/// Neither tool's figure is measured on a flying rocket: a stage's overrides say what it weighs
/// and where it balances, not how its mass is spread. Under the default rule
/// ([`StageOverrideRule::Rescaled`]), a design's unless it says otherwise and never a `.ork`
/// override's, the stage moves and rescales as one body, and none warns. At any speed; none for a
/// flight with no top Mach number.
///
/// [i1424]: https://github.com/nrdptel/fusionspace-eridanus/issues/1424
/// [i1432]: https://github.com/nrdptel/fusionspace-eridanus/issues/1432
#[must_use]
pub fn stage_inertia_issue_warnings(layout: &Layout, max_mach: Option<Peak>) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let mut axial = Vec::new();
    let mut parallel = Vec::new();
    for stage in &layout.stages {
        let overrides = &stage.overrides;
        if stage.override_rule != StageOverrideRule::PartsInPlace || overrides.inertia.is_some() {
            continue;
        }
        if overrides.mass_kg.is_none() && overrides.cg_aft_m.is_none() {
            continue;
        }
        match stage.hung_on {
            None => axial.push(stage.id.clone()),
            Some(_) => parallel.push(stage.id.clone()),
        }
    }
    [
        (KnownIssue::StageCenterInertia, axial),
        (KnownIssue::ParallelStageInertia, parallel),
    ]
    .into_iter()
    .filter(|(_, parts)| !parts.is_empty())
    .map(|(issue, parts)| IssueWarning {
        issue,
        max_mach,
        parts,
        detail: None,
    })
    .collect()
}

/// The body's damping-station issue a flight meets ([#106][i106], [ADR-201][adr-201]): when the
/// shock-expansion method flies a vehicle's body ([`AeroModel::supersonic_body`]) and that
/// vehicle's own top Mach number is past its join's start (exclusive; NaN counts as past). Each of
/// `vehicles` is a vehicle the flight flew as a rigid body, in order, with its aerodynamics and its
/// top Mach number while it was the one flying: the launch stack first, then each sustainer a
/// powered separation handed the flight to ([`crate::Simulation::flown_vehicles`],
/// [`crate::FlightMetrics::max_mach_by_vehicle`]). A sustainer is a shorter body than the stack,
/// so its join can start lower, and a stack the method doesn't fly can leave a sustainer it does.
/// The warning lists the body parts the method covers on any vehicle that meets it, each once, in
/// the layout's order, and keeps each such vehicle's join ([`IssueDetail::SupersonicJoins`]).
/// Inside the join a nose's or cylinder's station is joined linearly between the two models'
/// while its force blends their slopes and moments, so the two agree only at the join's ends
/// ([`AeroModel::component_station_m`]); the station is only where the flight samples the part's
/// local flow for pitch and yaw damping, and the margins never read it.
///
/// The stations rejoin their centers of pressure at the join's end,
/// [`hpr_aero::SUPERSONIC_JOIN_WIDTH_MACH`] past its start, unless the body's shape takes less
/// than all of the method ([`hpr_aero::SupersonicBody::shape_weight`] below 1, or NaN), so the
/// join never ends, or a covered part keeps slender-body theory's station while its force takes
/// the method's (a boattail, a cylinder behind it: [`hpr_aero::SupersonicBody::has_station`]):
/// then the gap holds at every speed past the start, and the message says so.
///
/// A vehicle no faster than [`SUPERSONIC_SWITCH_MACH`], the earliest the join can start, meets
/// none without building the method's table; nor does one with no top Mach number (it took no
/// step), nor a flight with none (`max_mach`, the flight's, which the warning quotes). A NaN top
/// Mach number for the flight counts as past every vehicle's join. The stations are HPR Sim's even
/// under a normal-force table of the flight's own, which keeps HPR Sim's damping, so the warning
/// holds whatever the drag and the normal force.
///
/// [i106]: https://github.com/nrdptel/fusionspace-eridanus/issues/106
/// [adr-201]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0201-the-unknown-signs.md
#[must_use]
pub fn body_station_issue_warnings(
    vehicles: &[(&AeroModel, Option<Peak>)],
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let mut parts: Vec<String> = Vec::new();
    let mut joins: Vec<SupersonicJoin> = Vec::new();
    for (vehicle, &(aero, top)) in vehicles.iter().enumerate() {
        let Some(top) = top else {
            continue;
        };
        // A NaN top for the flight counts as past every vehicle's join, so a broken number in
        // one vehicle's steps can't hide another's warning.
        let top_mach = if max_mach.value.is_nan() {
            f64::NAN
        } else {
            top.value
        };
        if !past(top_mach, SUPERSONIC_SWITCH_MACH) {
            continue;
        }
        let Some(body) = aero.supersonic_body() else {
            continue;
        };
        if !past(top_mach, body.join_start_mach) {
            continue;
        }
        let covered = body.covered.min(aero.bodies().len());
        // A NaN shape weight counts as less than all of the method, so the join never ends.
        let endless = body.shape_weight.is_nan()
            || body.shape_weight < 1.0
            || (0..covered).any(|index| !body.has_station(index));
        joins.push(SupersonicJoin {
            vehicle,
            join_start_mach: body.join_start_mach,
            join_end_mach: (!endless)
                .then_some(body.join_start_mach + hpr_aero::SUPERSONIC_JOIN_WIDTH_MACH),
        });
        // Every vehicle's body runs aft from the one nose, so its parts are the stack's first
        // ones: a part not yet listed comes after those that are.
        for part in &aero.bodies()[..covered] {
            if !parts.contains(&part.id) {
                parts.push(part.id.clone());
            }
        }
    }
    if joins.is_empty() {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::BodyDampingStation,
        max_mach,
        parts,
        detail: Some(IssueDetail::SupersonicJoins { joins }),
    }]
}

/// The issues a flight's body meets faster than sound where the shock-expansion method flies it
/// ([`hpr_aero::AeroModel::supersonic_body`]): [#680][i680] for a conical flare the method marches
/// ([`hpr_aero::AeroModel::supersonic_marched`]), naming it, and [#681][i681] for a boattail it
/// marches or a blunt or vertical nose tip ([`hpr_aero::AeroModel::has_blunt_tip`]), naming the
/// nose and then each boattail. Neither has a measured sign ([ADR-201][adr-201]): each message says
/// the margin may read high or low, with the comparisons that back the part.
///
/// `vehicles` are the flight's, each with its own top Mach number, as
/// [`body_station_issue_warnings`] takes them. A vehicle meets them once its top is past its join's
/// start (exclusive; a NaN for it or for the flight counts as past), so one no faster than
/// [`SUPERSONIC_SWITCH_MACH`] never builds the method's table. A vehicle on a normal-force table of
/// the flight's own meets neither: the table takes the method's place, and [#672][i672] is its
/// issue ([`normal_force_table_issue_warnings`]). A lip in a boattail's wake, which carries nothing
/// faster than sound, meets neither, nor does a flight with no top Mach number.
///
/// A vehicle also past [`MARCHED_CP_MACH`] meets [#2139][i2139], naming its nose: re-implementations
/// of the march put measured cone-cylinders' center of pressure aft, so the margin may read high.
///
/// A vehicle with a pointed tip ([`hpr_aero::AeroModel::pointed_tip_half_angle_rad`]) meets
/// [#2140][i2140], naming its nose, where its speeds past its join's start reach the Mach numbers
/// at which the tip's half-angle lies within [`NEAR_SONIC_CONE_RAD`] short of its sonic angle:
/// past the Mach number at which the tip's surface flow turns sonic, or the join's start if
/// later, and that edge below the one at which a cone [`NEAR_SONIC_CONE_RAD`] steeper turns sonic.
/// A NaN half-angle meets it.
///
/// Two flares meet neither #680 nor #681 though slender-body theory flies them past Mach 1.2. One
/// the method doesn't march (not conical, or followed by a part that carries lift) takes the whole
/// body off the method; losing it reads the margin high on the flared test rocket, and
/// [#2127][i2127] warns of it ([`stability_issue_warnings`]). A conical flare the method marches
/// flies slender-body theory until the vehicle passes its join's start, as every body does there.
///
/// [i2127]: https://github.com/nrdptel/fusionspace-eridanus/issues/2127
/// [i2139]: https://github.com/nrdptel/fusionspace-eridanus/issues/2139
/// [i2140]: https://github.com/nrdptel/fusionspace-eridanus/issues/2140
/// [i680]: https://github.com/nrdptel/fusionspace-eridanus/issues/680
/// [i681]: https://github.com/nrdptel/fusionspace-eridanus/issues/681
/// [i672]: https://github.com/nrdptel/fusionspace-eridanus/issues/672
/// [adr-201]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0201-the-unknown-signs.md
#[must_use]
pub fn supersonic_body_issue_warnings(
    vehicles: &[(&AeroModel, Option<Peak>)],
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let mut flares: Vec<String> = Vec::new();
    let mut tails: Vec<String> = Vec::new();
    let mut noses: Vec<String> = Vec::new();
    let mut near_sonic: Vec<String> = Vec::new();
    let name = |parts: &mut Vec<String>, id: &str| {
        if !parts.iter().any(|part| part == id) {
            parts.push(id.to_owned());
        }
    };
    for &(aero, top) in vehicles {
        let Some(top) = top else {
            continue;
        };
        if aero.normal_force_table().is_some() {
            continue;
        }
        // As for #106: a NaN top for the flight counts as past every vehicle's join.
        let top_mach = if max_mach.value.is_nan() {
            f64::NAN
        } else {
            top.value
        };
        if !past(top_mach, SUPERSONIC_SWITCH_MACH) {
            continue;
        }
        let Some(body) = aero.supersonic_body() else {
            continue;
        };
        if !past(top_mach, body.join_start_mach) {
            continue;
        }
        let marched = aero.supersonic_marched();
        if past(top_mach, MARCHED_CP_MACH)
            && let Some(nose) = marched.first()
        {
            name(&mut noses, &nose.id);
        }
        if let Some(tip_rad) = aero.pointed_tip_half_angle_rad()
            && let Some(nose) = marched.first()
        {
            let from = largest(sonic_surface_mach(tip_rad), body.join_start_mach);
            let until = sonic_surface_mach(tip_rad + NEAR_SONIC_CONE_RAD);
            if tip_rad.is_nan() || (past(top_mach, from) && from < until) {
                name(&mut near_sonic, &nose.id);
            }
        }
        if aero.has_blunt_tip()
            && let Some(nose) = marched.first()
        {
            name(&mut tails, &nose.id);
        }
        // The nose widens from its tip, so only a part behind it can be a flare. The method
        // marches only a part whose radii it can compare, so no area here is NaN.
        for part in marched.iter().skip(1) {
            let geometry = &part.geometry;
            if geometry.aft_area_m2 > geometry.fore_area_m2 {
                name(&mut flares, &part.id);
            } else if geometry.aft_area_m2 < geometry.fore_area_m2 {
                name(&mut tails, &part.id);
            }
        }
    }
    [
        (KnownIssue::SupersonicFlare, flares),
        (KnownIssue::SupersonicBoattailOrBluntTip, tails),
        (KnownIssue::MarchedCenterOfPressure, noses),
        (KnownIssue::ConeTableNearSonic, near_sonic),
    ]
    .into_iter()
    .filter(|(_, parts)| !parts.is_empty())
    .map(|(issue, parts)| IssueWarning {
        issue,
        max_mach,
        parts,
        detail: None,
    })
    .collect()
}

/// The normal-force table's issue a flight meets: [#672][i672] whenever `aero`, the stack's, flies
/// a normal-force table of the flight's own ([`hpr_aero::AeroModel::normal_force_table`]) and the
/// flight has a top Mach number, at any speed. The flight doesn't keep whether it passed the
/// table's last angle of attack, so the warning holds on every such flight, the cautious side; its
/// sign is not measured ([ADR-201][adr-201]). The table takes the place of HPR Sim's normal force,
/// so such a flight meets none of HPR Sim's own normal-force issues.
///
/// [i672]: https://github.com/nrdptel/fusionspace-eridanus/issues/672
/// [adr-201]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0201-the-unknown-signs.md
#[must_use]
pub fn normal_force_table_issue_warnings(
    aero: &AeroModel,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    match max_mach {
        Some(max_mach) if aero.normal_force_table().is_some() => vec![IssueWarning {
            issue: KnownIssue::ImportedNormalForceTable,
            max_mach,
            parts: Vec::new(),
            detail: None,
        }],
        _ => Vec::new(),
    }
}

/// The top of a flight known only by its summary, m above the launch site: its apogee, or the
/// highest it reached after a motor lit past that apogee
/// ([`FlightSummary::max_height_after_late_ignition_m`], [#1236][i1236]) if higher, a NaN in
/// either giving a NaN. `None` for a flight with no apogee. A summary keeps no body or part that
/// split from the flight, so where the full flight is at hand [`highest_height_m`] is the one.
///
/// [i1236]: https://github.com/nrdptel/fusionspace-eridanus/issues/1236
#[must_use]
pub fn summary_top_m(summary: &FlightSummary) -> Option<f64> {
    let apogee_m = summary.apogee?.height_above_ground_m;
    Some(
        summary
            .max_height_after_late_ignition_m
            .map_or(apogee_m, |late| largest(apogee_m, late.value)),
    )
}

/// The highest a flight reached, m above the launch site: the largest height of its events, its
/// final sample, and each separated body's and released part's start, events and final sample
/// ([`crate::BodyFlight`], [`crate::ReleasedFlight`]). An apogee is an event, so it is among them.
/// So is the highest after a motor lit past the apogee, from `summary`
/// ([`FlightSummary::max_height_after_late_ignition_m`], [#1236][i1236]): a second climb above
/// the apogee is no event. NaN if any of those is, so a broken height can't hide a warning.
///
/// [i1236]: https://github.com/nrdptel/fusionspace-eridanus/issues/1236
#[must_use]
pub fn highest_height_m(result: &FlightResult, summary: &FlightSummary) -> f64 {
    let flight = result
        .events
        .iter()
        .map(|event| event.sample.height_above_ground_m)
        .chain(std::iter::once(result.final_sample.height_above_ground_m));
    let bodies = result.bodies.iter().flat_map(|body| {
        std::iter::once(&body.start_sample)
            .chain(body.events.iter().map(|event| &event.sample))
            .chain(std::iter::once(&body.final_sample))
            .map(|sample| sample.height_above_ground_m)
    });
    let released = result.released.iter().flat_map(|part| {
        std::iter::once(&part.start_sample)
            .chain(part.events.iter().map(|event| &event.sample))
            .chain(std::iter::once(&part.final_sample))
            .map(|sample| sample.height_above_ground_m)
    });
    let late = summary
        .max_height_after_late_ignition_m
        .map(|peak| peak.value);
    flight
        .chain(bodies)
        .chain(released)
        .chain(late)
        .fold(f64::NEG_INFINITY, largest)
}

/// The wind's issue a flight meets ([#8][i8], [ADR-201][adr-201]): the spans of a tabulated wind
/// over which its direction is interpolated between two levels ([`hpr_atmos::Wind::direction_turns`])
/// where the direction still swings although a level is near calm, inside the flight's heights.
/// A span counts when neither level's speed is exactly 0 (a calm level takes its neighbor's
/// direction, so nothing turns), at least one is at or below [`NEAR_CALM_WIND_M_S`], their
/// directions differ, and the span reaches inside `heights_msl_m`, the flight's lowest and highest
/// heights above mean sea level, as a wind is read: the ground and the highest point any body
/// reached ([`highest_height_m`]). A span that only touches either end doesn't count: the wind
/// there is the end level's own. Any NaN counts the way that warns. The spans that count are kept
/// in the warning, lowest first.
///
/// The swing's sign depends on the levels and on which way the flight drifts through them: it
/// turns a wind of the same speed, so where the other levels share one direction it can only
/// shorten the drift's sum, and where they turn it can lengthen it. A wind of the flight's own that turns with no table reports no spans, so it meets
/// none; so does a flight with no top Mach number.
///
/// [i8]: https://github.com/nrdptel/fusionspace-eridanus/issues/8
/// [adr-201]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0201-the-unknown-signs.md
#[must_use]
pub fn wind_issue_warnings(
    turns: &[DirectionTurn],
    heights_msl_m: [f64; 2],
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let [ground_msl_m, top_msl_m] = heights_msl_m;
    let calm = |speed_m_s: f64| speed_m_s.is_nan() || speed_m_s <= NEAR_CALM_WIND_M_S;
    let turns: Vec<DirectionTurn> = turns
        .iter()
        .filter(|turn| {
            let (lower, upper) = (turn.lower, turn.upper);
            !(lower.speed_m_s == 0.0)
                && !(upper.speed_m_s == 0.0)
                && (calm(lower.speed_m_s) || calm(upper.speed_m_s))
                && !(lower.direction_from_rad == upper.direction_from_rad)
                && !(lower.height_msl_m >= top_msl_m || upper.height_msl_m <= ground_msl_m)
        })
        .copied()
        .collect();
    if turns.is_empty() {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::NearCalmWindDirection,
        max_mach,
        parts: Vec::new(),
        detail: Some(IssueDetail::DirectionTurns { turns }),
    }]
}

/// The roll damping's issues a flight of `layout` meets ([ADR-446][adr-446]), each naming the fin
/// sets with a cant, the one aerodynamic roll forcing here, in the layout's order:
///
/// - [#1033][i1033] at any speed: every flight is subsonic for a time, and below Mach 1.5 no
///   committed comparison checks the damping.
/// - [#1348][i1348] past [`SUPERSONIC_ROLL_DAMPING_MACH`], where the damping reads high against
///   NOL's tunnel points.
///
/// A design with no canted fin set meets neither: no aerodynamic forcing drives its roll, so its
/// roll rate stays near zero whatever the damping. A cant that isn't a number counts as one. A flight with
/// no top Mach number meets none, as every warning here.
///
/// [i1033]: https://github.com/nrdptel/fusionspace-eridanus/issues/1033
/// [i1348]: https://github.com/nrdptel/fusionspace-eridanus/issues/1348
/// [adr-446]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0446-m10-2b34-roll-damping-and-the-earths-rate.md
#[must_use]
pub fn roll_issue_warnings(layout: &Layout, max_mach: Option<Peak>) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let parts: Vec<String> = layout
        .components
        .iter()
        .filter(|component| matches!(&component.part, Part::FinSet(set) if set.cant_rad != 0.0))
        .map(|component| component.id.clone())
        .collect();
    if parts.is_empty() {
        return Vec::new();
    }
    let mut warnings = vec![IssueWarning {
        issue: KnownIssue::SubsonicRollDamping,
        max_mach,
        parts: parts.clone(),
        detail: None,
    }];
    if past(max_mach.value, SUPERSONIC_ROLL_DAMPING_MACH) {
        warnings.push(IssueWarning {
            issue: KnownIssue::SupersonicRollDamping,
            max_mach,
            parts,
            detail: None,
        });
    }
    warnings
}

/// The launch's issues a flight meets, at any speed and whatever the drag, on a flight that leaves
/// the rail (`left_rail`; one begun in the air meets neither):
///
/// - [#2134][i2134], every such flight: a built rocket's center of gravity off its axis, which no
///   design file holds, turns its path in boost, and HPR Sim leaves it out.
/// - [#2135][i2135], where `rail` is tilted, its elevation below vertical (a NaN elevation counts):
///   the guides' play and the launcher's motion are left out, so the turn off the rail reads low.
///   On a vertical rail gravity gives the pivot no side to turn to, and the issue sizes only a
///   tilted rail's turn.
///
/// Each is the flight's whole: it names no part and quotes no figure of the flight's. A flight
/// with no top Mach number meets none, as every warning here.
///
/// [i2134]: https://github.com/nrdptel/fusionspace-eridanus/issues/2134
/// [i2135]: https://github.com/nrdptel/fusionspace-eridanus/issues/2135
#[must_use]
pub fn launch_issue_warnings(
    rail: &crate::Rail,
    left_rail: bool,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    if !left_rail {
        return Vec::new();
    }
    let tilted = rail.elevation_rad.is_nan() || rail.elevation_rad < std::f64::consts::FRAC_PI_2;
    [
        (true, KnownIssue::BuiltCenterOfGravityOffAxis),
        (tilted, KnownIssue::RailPlayLeftOut),
    ]
    .into_iter()
    .filter(|(meets, _)| *meets)
    .map(|(_, issue)| IssueWarning {
        issue,
        max_mach,
        parts: Vec::new(),
        detail: None,
    })
    .collect()
}

/// The pitch damping's issue a flight meets ([#2137][i2137]): every flight past
/// [`PITCH_DAMPING_LOW_MACH`], whatever its drag or its normal force, since HPR Sim's damping is
/// flown under a table of the flight's own too. Past [`PITCH_DAMPING_NEAR_SONIC_MACH`] its message
/// names [#2136][i2136] as well. The warning is the flight's whole: it names no part. A flight with
/// no top Mach number meets none, as every warning here; a NaN one counts as past the edge.
///
/// [i2137]: https://github.com/nrdptel/fusionspace-eridanus/issues/2137
/// [i2136]: https://github.com/nrdptel/fusionspace-eridanus/issues/2136
#[must_use]
pub fn pitch_damping_issue_warnings(max_mach: Option<Peak>) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    if !past(max_mach.value, PITCH_DAMPING_LOW_MACH) {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::PitchDampingReadsLow,
        max_mach,
        parts: Vec::new(),
        detail: None,
    }]
}

/// The Earth's rate left out of the rotational equations ([#1521][i1521], [ADR-446][adr-446]),
/// on a flight in `environment` at any speed, whatever the drag, where the Earth turns
/// ([`hpr_core::earth::EarthRotation::Coriolis`], the default). With
/// [`hpr_core::earth::EarthRotation::Ignore`] the launch frame is taken as inertial throughout,
/// the translation as much as the rotation, so the rotational equations leave nothing out that
/// the rest keeps. The warning is the flight's whole: it names no part and quotes no figure. A
/// flight with no top Mach number meets none, as every warning here.
///
/// [i1521]: https://github.com/nrdptel/fusionspace-eridanus/issues/1521
/// [adr-446]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0446-m10-2b34-roll-damping-and-the-earths-rate.md
#[must_use]
pub fn earth_rate_issue_warnings(
    environment: &crate::Environment,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    if environment.earth.rotation() == hpr_core::earth::EarthRotation::Ignore {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::EarthRateLeftOut,
        max_mach,
        parts: Vec::new(),
        detail: None,
    }]
}

/// The weather's issues a flight in `environment` meets ([ADR-443][adr-443]), at any speed and
/// whatever the drag:
///
/// - [#595][i595] where the air is a profile whose levels give no humidity
///   ([`hpr_atmos::Atmosphere::table_without_humidity`]), so it is flown dry and the apogee reads
///   low on a humid day. A profile that gives humidity, even 0, is flown as given, and the
///   standard atmosphere is dry by definition, so neither meets it.
/// - [#890][i890] where the wind is a table ([`hpr_atmos::Wind::table_heights_msl_m`]) that isn't
///   calm: no law of the boundary layer joins it near the ground. A wind given at every height (a
///   constant wind, a power or a log law) meets none, and neither does a calm table, whose wind
///   near the ground is calm too.
///
/// Each is the flight's whole: it names no part and quotes no figure. A flight with no top Mach
/// number meets none, as every warning here.
///
/// [i595]: https://github.com/nrdptel/fusionspace-eridanus/issues/595
/// [i890]: https://github.com/nrdptel/fusionspace-eridanus/issues/890
/// [adr-443]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0443-m10-2b32-the-weather.md
#[must_use]
pub fn weather_issue_warnings(
    environment: &crate::Environment,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let dry = environment.atmosphere.table_without_humidity();
    let table_wind =
        environment.wind.table_heights_msl_m().is_some() && !environment.wind.is_calm();
    [
        (dry, KnownIssue::DryProfileAir),
        (table_wind, KnownIssue::WindTableNearGround),
    ]
    .into_iter()
    .filter(|(meets, _)| *meets)
    .map(|(_, issue)| IssueWarning {
        issue,
        max_mach,
        parts: Vec::new(),
        detail: None,
    })
    .collect()
}

/// Whether a fin's leading edge sweeps forward anywhere: a trapezoid's tip ahead of its root's
/// leading edge; a freeform outline with a point ahead of it (the root's leading edge is the
/// outline's origin), or with an edge that runs outward and forward, as a kinked leading edge
/// does past its kink. An ellipse's edge never does. A NaN sweep or point counts, so a broken
/// number can't hide one.
fn sweeps_forward(planform: &FinPlanform) -> bool {
    match planform {
        FinPlanform::Trapezoidal { sweep_m, .. } => sweep_m.is_nan() || *sweep_m < 0.0,
        FinPlanform::Elliptical { .. } => false,
        FinPlanform::Freeform { points_m, .. } => {
            points_m.iter().any(|[x, _]| x.is_nan() || *x < 0.0)
                || points_m.windows(2).any(|pair| {
                    let ([x0, h0], [x1, h1]) = (pair[0], pair[1]);
                    h1 > h0 && x1 < x0
                })
        }
        // A planform added later warns until it is read: the cautious side.
        _ => true,
    }
}

/// The fin sets of `layout` that share a station with others, more than
/// [`FINS_WITHOUT_INTERFERENCE`] fins between them, in the layout's order
/// ([issue #325](https://github.com/nrdptel/fusionspace-eridanus/issues/325)). Two sets share a station when
/// their roots overlap or touch along the axis on the same stage and the same airframe or pod
/// set. OpenRocket's rule is unsized between overlapping roots and a common aft station; the
/// overlap is the wider of the two, so it can't miss a case the other would warn.
fn fin_sets_at_one_station(layout: &Layout) -> Vec<String> {
    let fin_sets: Vec<(usize, &PlacedComponent, u32)> = layout
        .components
        .iter()
        .enumerate()
        .filter_map(|(index, component)| match &component.part {
            Part::FinSet(fins) => Some((index, component, fins.count)),
            _ => None,
        })
        .collect();
    let shares = |(i, a, _): &(usize, &PlacedComponent, u32),
                  (j, b, _): &(usize, &PlacedComponent, u32)| {
        let (a_fore, a_aft) = (a.fore_station_m, a.fore_station_m + a.length_m);
        let (b_fore, b_aft) = (b.fore_station_m, b.fore_station_m + b.length_m);
        a.stage == b.stage
            && layout.pod_set_of(*i) == layout.pod_set_of(*j)
            // Written out so a NaN station counts as shared.
            && !(a_aft < b_fore || b_aft < a_fore)
    };
    fin_sets
        .iter()
        .filter(|set| {
            let mut sharing = false;
            // Summed wide, so a layout built by hand with huge counts can't overflow.
            let fins: u64 = fin_sets
                .iter()
                .filter(|other| shares(set, other))
                .map(|other| {
                    sharing |= other.0 != set.0;
                    u64::from(other.2)
                })
                .sum();
            sharing && fins > u64::from(FINS_WITHOUT_INTERFERENCE)
        })
        .map(|(_, component, _)| component.id.clone())
        .collect()
}

/// The fin and tube fin sets of `layout` that fly one behind another on the same airframe or pod
/// set, in the layout's order ([issue #730](https://github.com/nrdptel/fusionspace-eridanus/issues/730)).
/// One rule: every pair of sets on one airframe or pod set counts, except two fin sets on one stage
/// whose roots overlap along the axis by more than a touch ([`FIN_SETS_TOUCH_M`]). Those sit side
/// by side, at one station, where [`fin_sets_at_one_station`] warns past four fins. So sets
/// touching end to end count, as do a booster's fins beside or behind a sustainer's and a tube fin
/// set beside any other, which #325 doesn't count. On one body, only fin sets side by side on one
/// stage with four fins or fewer between them meet neither, where #325 finds no interference to
/// miss. Each set of such a pair is listed: the one behind loses lift in the other's downwash, and
/// the one in front sheds it. A NaN station counts, the cautious side. Sets on different pod sets,
/// or a pod's beside the airframe's, are not counted: the measurement is of sets in line on one
/// body.
fn fin_sets_one_behind_another(layout: &Layout) -> Vec<String> {
    let fin_sets: Vec<(usize, &PlacedComponent)> = layout
        .components
        .iter()
        .enumerate()
        .filter(|(_, component)| matches!(component.part, Part::FinSet(_) | Part::TubeFinSet(_)))
        .collect();
    let in_line = |(i, a): &(usize, &PlacedComponent), (j, b): &(usize, &PlacedComponent)| {
        let (a_fore, a_aft) = (a.fore_station_m, a.fore_station_m + a.length_m);
        let (b_fore, b_aft) = (b.fore_station_m, b.fore_station_m + b.length_m);
        // Two fin sets on one stage whose roots overlap by more than a touch, FIN_SETS_TOUCH_M,
        // so a touch that rounds to a sliver of overlap still counts; a NaN station makes this
        // false, so the pair counts.
        let side_by_side = a.stage == b.stage
            && matches!(a.part, Part::FinSet(_))
            && matches!(b.part, Part::FinSet(_))
            && a_aft - b_fore > FIN_SETS_TOUCH_M
            && b_aft - a_fore > FIN_SETS_TOUCH_M;
        i != j && layout.pod_set_of(*i) == layout.pod_set_of(*j) && !side_by_side
    };
    fin_sets
        .iter()
        .filter(|set| fin_sets.iter().any(|other| in_line(set, other)))
        .map(|(_, component)| component.id.clone())
        .collect()
}

/// The fin sets whose root runs past the end of the body they sit on
/// ([#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020)), in the layout's order:
/// past the aft end of their body tube, their parent, by more than [`FINS_PAST_BODY_END_M`],
/// where no body part at least as wide carries on flush behind the tube as far as the root runs.
/// A tube of the same width behind it backs the root; OpenRocket's *Base drag hack* example's
/// transition, which starts behind its fins' tube at almost no radius, doesn't. Body parts on any
/// stage of `layout` count, in the tube's own airframe or pod set: the layout is one vehicle's.
///
/// A set with no parent or a NaN station counts, and a NaN radius behind the tube backs nothing,
/// so a broken one can't hide the warning. Tube fins don't count: the carryover is a flat fin's,
/// and #679 warns of their normal force.
fn fin_sets_past_the_body_end(layout: &Layout) -> Vec<String> {
    layout
        .components
        .iter()
        .filter(|fins| matches!(fins.part, Part::FinSet(_)))
        .filter(|fins| {
            let Some((tube_index, tube)) = fins
                .parent
                .and_then(|parent| Some((parent, layout.components.get(parent)?)))
            else {
                return true;
            };
            let width_m = match &tube.part {
                Part::BodyTube(body) => body.outer_radius_m,
                Part::Transition(transition) => transition.aft_radius_m,
                _ => f64::NAN,
            };
            let pod_set = layout.pod_set_of(tube_index);
            let root_end_m = fins.fore_station_m + fins.length_m;
            let mut reached_m = tube.fore_station_m + tube.length_m;
            // Each step backs the root further aft or stops, so the walk ends within one step a
            // body part: bounded all the same, so a length too small to move a station can't
            // hold it.
            for _ in 0..=layout.components.len() {
                if !past(root_end_m - reached_m, FINS_PAST_BODY_END_M) {
                    return false;
                }
                let behind = layout.components.iter().enumerate().find(|(index, body)| {
                    body.part.is_body()
                        && layout.pod_set_of(*index) == pod_set
                        && (body.fore_station_m - reached_m).abs() <= FINS_PAST_BODY_END_M
                        && body.fore_station_m + body.length_m > reached_m
                        // Written so a NaN radius backs nothing.
                        && narrowest_radius_m(&body.part) >= width_m - FINS_PAST_BODY_END_M
                });
                let Some((_, body)) = behind else {
                    return true;
                };
                reached_m = body.fore_station_m + body.length_m;
            }
            true
        })
        .map(|fins| fins.id.clone())
        .collect()
}

/// A body part's narrowest outer radius, m: a tube's, a transition's smaller end (NaN if either
/// is), and none for a nose, whose tip has no radius.
fn narrowest_radius_m(part: &Part) -> f64 {
    match part {
        Part::BodyTube(tube) => tube.outer_radius_m,
        Part::Transition(transition) => {
            if transition.fore_radius_m.is_nan() || transition.aft_radius_m.is_nan() {
                f64::NAN
            } else {
                transition.fore_radius_m.min(transition.aft_radius_m)
            }
        }
        _ => 0.0,
    }
}

/// The thickness of a turbulent flat plate's boundary layer, m, `x_m` from its leading edge at
/// `speed_m_s`: `δ = 0.154 x Re_x^(−1/7)`, `Re_x = V x/ν` (Hoerner, *Fluid-Dynamic Drag*, 1965,
/// p. 2-3 eq. 9; `docs/research/excrescence-drag.md` §1), with `ν` [`STEP_LAYER_VISCOSITY_M2_S`].
/// About 14 mm a meter aft of the nose at 300 m/s. Written `0.154 x^(6/7) (V/ν)^(−1/7)`, it is 0
/// at the leading edge and infinite at no speed, where nothing has thinned the layer; NaN at
/// both at once, for a negative distance or speed and for a NaN input.
#[must_use]
pub fn boundary_layer_thickness_m(x_m: f64, speed_m_s: f64) -> f64 {
    0.154 * x_m.powf(6.0 / 7.0) * (speed_m_s / STEP_LAYER_VISCOSITY_M2_S).powf(-1.0 / 7.0)
}

/// The speed of sound in standard sea-level air, m/s: `√(γ R T₀)`, 340.29 (U.S. Standard
/// Atmosphere 1976). A step's layer is taken at the flight's top Mach number times this: the
/// fastest that Mach number can be in standard air, so the thinnest layer (`stepped_parts`).
fn sea_level_sound_speed_m_s() -> f64 {
    use hpr_atmos::ussa76::{
        DRY_AIR_GAS_CONSTANT_J_PER_KG_K, RATIO_OF_SPECIFIC_HEATS, SEA_LEVEL_TEMPERATURE_K,
    };
    (RATIO_OF_SPECIFIC_HEATS * DRY_AIR_GAS_CONSTANT_J_PER_KG_K * SEA_LEVEL_TEMPERATURE_K).sqrt()
}

/// The parts of `layout` that a drawn step in radius at their fore end puts under
/// [issue #864](https://github.com/nrdptel/fusionspace-eridanus/issues/864), in the layout's order,
/// on a flight whose top Mach number is `mach`.
///
/// A step is where a body part's fore radius differs from the aft radius of the body part ahead
/// of it, on the airframe or in one pod set, as the drag buildup reads them: it charges a step up
/// a flat face's drag and a step down a base's. A step up warns at any height: below Mach 1 a
/// forward step taller than the boundary layer still measured about half a flat face (NASA TR
/// R-100, p. 11, Fig. 4). A step down warns when it is shorter than the layer at its station,
/// [`boundary_layer_thickness_m`] from the front of its airframe or pod, at the flight's top
/// speed in standard sea-level air. That is the thinnest the layer gets, so a step down under it
/// is inside the layer the whole flight; a taller one is inside it only while the rocket is slower
/// and its drag smaller, and at the layer's height the issue's step law meets the base rule.
/// A NaN radius, station or speed counts as a step that warns, so a broken number can't hide one.
fn stepped_parts(layout: &Layout, mach: f64) -> Vec<String> {
    let speed_m_s = mach * sea_level_sound_speed_m_s();
    // Each chain's front station and its last body part's aft radius: the airframe's (`None`)
    // and each pod set's, by the pod set's index.
    let mut chains: Vec<(Option<usize>, f64, f64)> = Vec::new();
    let mut stepped = Vec::new();
    for (index, component) in layout.components.iter().enumerate() {
        let part = &component.part;
        let (Some(fore_m), Some(aft_m)) = (part.fore_radius_m(), part.aft_radius_m()) else {
            continue;
        };
        let chain = layout.pod_set_of(index);
        let station_m = component.fore_station_m;
        match chains.iter_mut().find(|(key, _, _)| *key == chain) {
            None => chains.push((chain, station_m, aft_m)),
            Some((_, front_m, previous_aft_m)) => {
                let rise_m = fore_m - *previous_aft_m;
                let warns = if rise_m > 0.0 {
                    true
                } else if rise_m < 0.0 {
                    let layer_m = boundary_layer_thickness_m(station_m - *front_m, speed_m_s);
                    // A NaN layer counts as thicker than the step.
                    past(layer_m, -rise_m)
                } else {
                    // Level, or a NaN radius: a NaN counts.
                    rise_m.is_nan()
                };
                if warns {
                    stepped.push(component.id.clone());
                }
                *previous_aft_m = aft_m;
            }
        }
    }
    stepped
}

/// [`issue_warnings`] over every part of `layout`, pods' included, then
/// [issue #864](https://github.com/nrdptel/fusionspace-eridanus/issues/864) for its drawn steps
/// in radius, at any speed: the parts listed are those aft of each step. A step up warns at any
/// height; a step down shorter than the boundary layer at its station, at the flight's top speed
/// ([`boundary_layer_thickness_m`]).
#[must_use]
pub fn layout_issue_warnings(layout: &Layout, max_mach: Option<Peak>) -> Vec<IssueWarning> {
    let mut warnings = issue_warnings(
        layout
            .components
            .iter()
            .map(|component| (component.id.as_str(), &component.part)),
        max_mach,
    );
    if let Some(max_mach) = max_mach {
        let stepped = stepped_parts(layout, max_mach.value);
        if !stepped.is_empty() {
            warnings.push(IssueWarning {
                issue: KnownIssue::StepDrag,
                max_mach,
                parts: stepped,
                detail: None,
            });
        }
    }
    warnings
}

/// [Issue #1572](https://github.com/nrdptel/fusionspace-eridanus/issues/1572) on a flight whose
/// vehicles fly on `aeros`: the stack's aerodynamics, then each sustainer's
/// ([`crate::Simulation::flown_vehicles`]), each read on its own, since a sustainer's tail is no
/// base on the stack. A vehicle meets it when its drag buildup gives a base relief below Mach 0.8
/// from a boattail ahead of it ([`hpr_aero::BaseBehindBoattail`]): a source whose base pressure
/// ratio at Mach 0 is under 1. Every source the buildup keeps holds a share of the flow, as it
/// drops a boattail whose hold has faded to nothing. A step down's corner, a boattail of no
/// length, gives none. The parts listed are the bases', each once, in the order met; a ratio the
/// rule can't give, or a NaN one, counts, so a broken number can't hide one. One warning at
/// most, at any speed, and none for a flight with no top Mach number.
#[must_use]
pub fn boattail_base_issue_warnings(
    aeros: &[&AeroModel],
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let mut parts: Vec<String> = Vec::new();
    for aero in aeros {
        for terms in aero.drag_terms() {
            let relieved = terms
                .base_behind
                .iter()
                .flat_map(|b| &b.sources)
                .any(|source| {
                    // A ratio the rule can't give, or a NaN one, counts as relief.
                    source
                        .boattail
                        .base_pressure_ratio(0.0, source.area_ratio)
                        .map_or(true, |ratio| ratio.is_nan() || ratio < 1.0)
                });
            if relieved && !parts.contains(&terms.id) {
                parts.push(terms.id.clone());
            }
        }
    }
    if parts.is_empty() {
        return Vec::new();
    }
    vec![IssueWarning {
        issue: KnownIssue::BoattailBaseDrag,
        max_mach,
        parts,
        detail: None,
    }]
}

/// The stability issues a design's shape meets, on a flight whose top Mach number is
/// `max_mach` ([ADR-189][adr-189]): [#64](https://github.com/nrdptel/fusionspace-eridanus/issues/64) for its
/// forward-swept fin sets past [`FORWARD_SWEEP_MACH`], then
/// [#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325) for its fin sets that share a station,
/// then [#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730) for its fin sets one behind
/// another, then [#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326) for its freeform fin sets at any
/// speed ([`FREEFORM_FIN_MARGIN_CAL`]), then
/// [#679](https://github.com/nrdptel/fusionspace-eridanus/issues/679) for its tube fin sets at any
/// speed ([#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020), the fins'
/// carryover, is each vehicle's: [`fin_carryover_issue_warnings`]). They are errors in HPR Sim's
/// normal force, not its drag, so
/// a flight on a drag of its own meets them and one on a normal-force table of its own doesn't,
/// as with [`stability_issue_warnings`]. A flight with no top Mach number meets none.
///
/// [adr-189]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0189-the-safety-and-shape-warnings.md
#[must_use]
pub fn layout_stability_issue_warnings(
    layout: &Layout,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let mut warnings = Vec::new();
    let forward_swept: Vec<String> = layout
        .components
        .iter()
        .filter(|component| {
            matches!(&component.part, Part::FinSet(fins) if sweeps_forward(&fins.planform))
        })
        .map(|component| component.id.clone())
        .collect();
    if past(max_mach.value, FORWARD_SWEEP_MACH) && !forward_swept.is_empty() {
        warnings.push(IssueWarning {
            issue: KnownIssue::ForwardSweptFinSlope,
            max_mach,
            parts: forward_swept,
            detail: None,
        });
    }
    let parts = fin_sets_at_one_station(layout);
    if !parts.is_empty() {
        warnings.push(IssueWarning {
            issue: KnownIssue::FinSetsAtOneStation,
            max_mach,
            parts,
            detail: None,
        });
    }
    let parts = fin_sets_one_behind_another(layout);
    if !parts.is_empty() {
        warnings.push(IssueWarning {
            issue: KnownIssue::FinSetBehindAnother,
            max_mach,
            parts,
            detail: None,
        });
    }
    let freeform: Vec<String> = layout
        .components
        .iter()
        .filter(|component| {
            matches!(&component.part, Part::FinSet(fins)
                if matches!(fins.planform, FinPlanform::Freeform { .. }))
        })
        .map(|component| component.id.clone())
        .collect();
    if !freeform.is_empty() {
        warnings.push(IssueWarning {
            issue: KnownIssue::FreeformFinCenterOfPressure,
            max_mach,
            parts: freeform,
            detail: None,
        });
    }
    // No measurement of a tube fin's normal force was found, and one weak one of its center of
    // pressure; the warning holds at any speed.
    let tube_finned: Vec<String> = layout
        .components
        .iter()
        .filter(|component| matches!(component.part, Part::TubeFinSet(_)))
        .map(|component| component.id.clone())
        .collect();
    if !tube_finned.is_empty() {
        warnings.push(IssueWarning {
            issue: KnownIssue::TubeFinNormalForce,
            max_mach,
            parts: tube_finned,
            detail: None,
        });
    }
    warnings
}

/// The flat fin sets ahead of a vehicle's center of pressure
/// ([#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020)), in the order each is
/// first found, from Mach 0 up: at some Mach number from 0 to `top_mach`, every 0.05 and `top_mach` itself, the
/// vehicle's center of pressure lies aft of the most forward point the set's carryover can act at,
/// its own center of pressure or [`CARRYOVER_FORE_CHORD_FRACTION`] of its root chord behind its
/// root leading edge, whichever is further forward. Lift added ahead of the center of pressure
/// moves it forward, so leaving that carryover out reads the margin high. A NaN `top_mach` reads
/// every Mach number to [`CARRYOVER_TOP_MACH`]; a NaN station, a center of pressure the model
/// can't give or a root chord `layout` doesn't hold counts, so a broken one can't hide the
/// warning. So with tube fins and a NaN `top_mach`, the steps pass the tube fins' Mach limit, the
/// normal force errs there, and every flat fin set warns: the cautious side. Tube fins aren't flat
/// fins: #679 warns of their normal force.
///
/// What it can miss, and where it over-warns: it reads the center of pressure at 0° alone, so a
/// shift the angle of attack brings is not read, and a window narrower than a step of 0.05 in Mach
/// could fall between two steps. Its point, the root's leading edge, is the forward end of Report
/// 1307's range, reached at `βA` 0 by a fin with no taper or an unswept leading edge, and the rule
/// keeps it for every fin at every speed, though most carryovers act further back; there it can warn of a set whose
/// carryover would move the center of pressure aft.
fn fin_sets_ahead_of_the_cp(layout: &Layout, aero: &AeroModel, top_mach: f64) -> Vec<String> {
    let top_mach = if top_mach.is_nan() {
        CARRYOVER_TOP_MACH
    } else {
        top_mach.clamp(0.0, CARRYOVER_TOP_MACH)
    };
    let root_chord_m = |id: &str| {
        layout
            .components
            .iter()
            .find(|component| component.id == id && matches!(component.part, Part::FinSet(_)))
            .map_or(f64::NAN, |component| component.length_m)
    };
    let mut ahead: Vec<String> = Vec::new();
    // At most 100 steps of 0.05 to Mach 4.95, then the top itself.
    let steps = (0..=100_u32)
        .map(|step| f64::from(step) * 0.05)
        .take_while(|mach| *mach <= top_mach)
        .chain(std::iter::once(top_mach));
    for mach in steps {
        let cp_m = aero
            .normal_force(&hpr_aero::Flow::new(mach, 0.0, 0.0))
            .ok()
            .and_then(|normal| normal.cp_station_m)
            .unwrap_or(f64::NAN);
        for fins in aero.fin_sets() {
            let lever_m =
                fins.fore_station_m + CARRYOVER_FORE_CHORD_FRACTION * root_chord_m(&fins.id);
            let own_m = fins.cp_station_m(mach).unwrap_or(f64::NAN);
            // Written out so a NaN on either side counts: `f64::min` would drop it.
            let point_m = if lever_m.is_nan() || own_m.is_nan() {
                f64::NAN
            } else {
                lever_m.min(own_m)
            };
            if past(cp_m - point_m, 0.0) && !ahead.contains(&fins.id) {
                ahead.push(fins.id.clone());
            }
        }
    }
    ahead
}

/// The fin sets' carryover issue a flight meets, [#1020][i1020]. It names each part once, in the
/// first vehicle's layout order (the stack's, which holds every vehicle's parts). A flat fin set
/// meets it ahead of the center of pressure of a vehicle it flies on, at a speed that vehicle
/// reaches ([`CARRYOVER_FORE_CHORD_FRACTION`]), and wherever its root runs past the end of the
/// body of one ([`FINS_PAST_BODY_END_M`]), as on OpenRocket's *Base drag hack* example. `vehicles`
/// are the vehicles the flight flew as rigid bodies, the stack's and then each sustainer's as it
/// flies on ([`crate::FlownVehicle`]), each with its own top Mach number: a sustainer's fins over the
/// booster's front stand past its end only once the booster drops, and a booster's fins behind
/// the sustainer's put the stack's center of pressure aft of the sustainer's. A vehicle with no
/// top Mach number is read at Mach 0 alone. An error in HPR Sim's normal force, so a flight on a
/// drag of its own meets it and one on a normal-force table of its own doesn't, as with
/// [`layout_stability_issue_warnings`]. A flight with no top Mach number meets none.
///
/// It is a test per fin set of whether that set's carryover could move the center of pressure
/// forward, taking the forward end of where the carryover may act; it doesn't sum the sets', which
/// takes a carryover HPR Sim doesn't model. So a stack whose sustainer's fins sit ahead of its
/// center of pressure warns, though its booster's carryover, acting aft of that center, may
/// outweigh theirs and move it aft: the warning then over-warns, the cautious side.
///
/// [i1020]: https://github.com/nrdptel/fusionspace-eridanus/issues/1020
#[must_use]
pub fn fin_carryover_issue_warnings(
    vehicles: &[(&Layout, &AeroModel, Option<Peak>)],
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let mut parts: Vec<String> = Vec::new();
    for (layout, aero, top) in vehicles {
        let top_mach = top.map_or(0.0, |peak| peak.value);
        for id in fin_sets_ahead_of_the_cp(layout, aero, top_mach)
            .into_iter()
            .chain(fin_sets_past_the_body_end(layout))
        {
            if !parts.contains(&id) {
                parts.push(id);
            }
        }
    }
    if parts.is_empty() {
        return Vec::new();
    }
    if let Some((stack, _, _)) = vehicles.first() {
        // A stable sort: an id the stack doesn't hold keeps its place after the rest.
        parts.sort_by_key(|id| {
            stack
                .components
                .iter()
                .position(|component| &component.id == id)
                .unwrap_or(usize::MAX)
        });
    }
    vec![IssueWarning {
        issue: KnownIssue::FinBodyCarryover,
        max_mach,
        parts,
        detail: None,
    }]
}

/// The stability issues a flight meets ([ADR-181][adr-181]): one whose top Mach number is
/// `max_mach`, whose aerodynamics stopped the supersonic body run for `fallback`
/// ([`hpr_aero::AeroModel::supersonic_fallback`]), and whose smallest static margin is
/// `min_static_margin`. Issues #87, #120, #121, #2127 and #2169 (any other rule) when their switch
/// stopped the run and the flight is past [`SUPERSONIC_SWITCH_MACH`], naming the component (the
/// flare, for #2127; none for #121 and #2169); #172 whenever the flight has a
/// smallest static margin, #1290 when it also reaches [`SUBSONIC_CP_MACH`], and #1198 when it
/// passes [`TRANSONIC_CP_MACH`]. A flight with no top Mach number meets none.
///
/// [adr-181]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0181-the-stability-issue-warnings.md
#[must_use]
pub fn stability_issue_warnings(
    fallback: Option<&hpr_aero::SupersonicFallback>,
    min_static_margin: Option<Peak>,
    max_mach: Option<Peak>,
) -> Vec<IssueWarning> {
    use hpr_aero::SupersonicFallback as Fallback;
    let Some(max_mach) = max_mach else {
        return Vec::new();
    };
    let mut warnings = Vec::new();
    if past(max_mach.value, SUPERSONIC_SWITCH_MACH) {
        let switch = match fallback {
            Some(Fallback::RadiusStep { component }) => {
                Some((KnownIssue::RadiusStepFallback, vec![component.clone()]))
            }
            Some(Fallback::LongLip { component }) => {
                Some((KnownIssue::LongLipFallback, vec![component.clone()]))
            }
            Some(Fallback::SteepTip) => Some((KnownIssue::SteepTipFallback, Vec::new())),
            Some(Fallback::Flare { component }) => {
                Some((KnownIssue::FlareFallback, vec![component.clone()]))
            }
            Some(Fallback::Other) => Some((KnownIssue::OtherShapeFallback, Vec::new())),
            _ => None,
        };
        if let Some((issue, parts)) = switch {
            warnings.push(IssueWarning {
                issue,
                max_mach,
                parts,
                detail: None,
            });
        }
    }
    if min_static_margin.is_some() {
        warnings.push(IssueWarning {
            issue: KnownIssue::MarginReadsHigh,
            max_mach,
            parts: Vec::new(),
            detail: None,
        });
        // From the tunnel's own Mach 0.6 point, not past it: that row already reads aft on the
        // committed basis (`SUBSONIC_CP_MACH`).
        if max_mach.value.is_nan() || max_mach.value >= SUBSONIC_CP_MACH {
            warnings.push(IssueWarning {
                issue: KnownIssue::SubsonicCenterOfPressure,
                max_mach,
                parts: Vec::new(),
                detail: None,
            });
        }
        if past(max_mach.value, TRANSONIC_CP_MACH) {
            warnings.push(IssueWarning {
                issue: KnownIssue::TransonicCenterOfPressure,
                max_mach,
                parts: Vec::new(),
                detail: None,
            });
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use hpr_design::{FinPlanform, FinSet, Material, NoseCone, Transition, Wall};

    use super::*;

    fn wood() -> Material {
        Material::bulk("wood", 600.0)
    }

    fn nose(shape: NoseShape) -> Part {
        Part::NoseCone(NoseCone {
            shape,
            length_m: 0.3,
            base_radius_m: 0.05,
            wall: Wall::Filled {},
            shoulder: None,
            material: wood(),
        })
    }

    fn fins(cross_section: FinCrossSection) -> Part {
        Part::FinSet(FinSet {
            count: 3,
            planform: FinPlanform::Trapezoidal {
                root_chord_m: 0.2,
                tip_chord_m: 0.1,
                span_m: 0.1,
                sweep_m: 0.05,
            },
            thickness_m: 0.004,
            cross_section,
            tab: None,
            fillet: None,
            cant_rad: 0.0,
            base_angle_rad: 0.0,
            material: wood(),
        })
    }

    /// A conical transition from radius 0.05 m narrowing at `angle_rad` over 0.1 m.
    fn boattail(angle_rad: f64) -> Part {
        let length_m = 0.1;
        Part::Transition(Transition {
            shape: NoseShape::Conical {},
            clipped: false,
            length_m,
            fore_radius_m: 0.05,
            aft_radius_m: 0.05 - length_m * angle_rad.tan(),
            wall: Wall::Filled {},
            fore_shoulder: None,
            aft_shoulder: None,
            material: wood(),
        })
    }

    fn at(mach: f64) -> Option<Peak> {
        Some(Peak {
            value: mach,
            time_s: 2.5,
            height_above_ground_m: 300.0,
        })
    }

    fn numbers(parts: &[Part], mach: f64) -> Vec<u32> {
        let ids = ["a", "b", "c", "d", "e"];
        issue_warnings(ids.into_iter().zip(parts), at(mach))
            .iter()
            .map(IssueWarning::number)
            .collect()
    }

    /// The next `f64` above `x`.
    fn above(x: f64) -> f64 {
        f64::from_bits(x.to_bits() + 1)
    }

    #[test]
    fn a_cone_or_an_ogive_nose_warns_just_past_mach_0_7() {
        for shape in [
            NoseShape::Conical {},
            NoseShape::TANGENT_OGIVE,
            NoseShape::Ogive { radius_ratio: 2.0 },
        ] {
            let parts = [nose(shape)];
            // Past base drag's edge already (#1812), not yet the nose's (#1828).
            assert_eq!(numbers(&parts, TRANSONIC_NOSE_DRAG_MACH), [68]);
            assert_eq!(numbers(&parts, above(TRANSONIC_NOSE_DRAG_MACH)), [67, 68]);
            let message = issue_warnings(
                ["nose"].into_iter().zip(parts.iter()),
                at(above(TRANSONIC_NOSE_DRAG_MACH)),
            )[0]
            .message();
            assert!(
                message.contains("about 9 times the handbook's 0.007 at Mach 0.9")
                    && message.contains("(#1828)")
            );
        }
    }

    #[test]
    fn other_noses_never_meet_67() {
        for shape in [
            NoseShape::VON_KARMAN,
            NoseShape::Haack {
                parameter: 1.0 / 3.0,
            },
            NoseShape::Elliptical {},
            NoseShape::PowerSeries { exponent: 0.5 },
            NoseShape::ParabolicSeries { parameter: 1.0 },
        ] {
            assert_eq!(numbers(&[nose(shape)], 0.95), [68], "{shape:?}");
        }
    }

    #[test]
    fn base_drag_warns_past_mach_0_6_and_adds_its_low_side_only_past_1_2() {
        assert_eq!(numbers(&[], BASE_DRAG_HIGH_MACH), Vec::<u32>::new());
        assert_eq!(numbers(&[], above(BASE_DRAG_HIGH_MACH)), [68]);
        let message = |mach: f64| issue_warnings(std::iter::empty(), at(mach))[0].message();
        // #1812 from the first edge; #635 and #709 only past Mach 0.8, where #635's flight starts.
        let first = message(above(BASE_DRAG_HIGH_MACH));
        assert!(first.contains("from Mach 0.6 to 0.9 (#1812)"), "{first}");
        assert!(!message(WHOLE_DRAG_HIGH_MACH).contains("(#635)"));
        assert!(message(above(WHOLE_DRAG_HIGH_MACH)).contains("(#635)"));
        let low_side = "From Mach 1.5 base drag reads low";
        assert!(message(BASE_DRAG_HIGH_TOP_MACH).contains("read low"));
        assert!(!message(BASE_DRAG_HIGH_TOP_MACH).contains(low_side));
        let past_top = message(above(BASE_DRAG_HIGH_TOP_MACH));
        assert!(past_top.contains(low_side), "{past_top}");
        assert!(past_top.contains("there read high"), "{past_top}");
    }

    /// The edges are the issues' numbers: a test against each literal, so moving a constant
    /// fails here as well as in the comparisons above.
    #[test]
    fn the_edges_are_the_issues_numbers() {
        assert_eq!(TRANSONIC_NOSE_DRAG_MACH, 0.7);
        assert_eq!(BASE_DRAG_HIGH_MACH, 0.6);
        assert_eq!(WHOLE_DRAG_HIGH_MACH, 0.8);
        assert_eq!(STEEP_BOATTAIL_MACH, 0.8);
        assert_eq!(THICK_FIN_JUNCTION_RATIO, 0.07);
        assert_eq!(BASE_DRAG_HIGH_TOP_MACH, 1.2);
        assert_eq!(BASE_DRAG_LOW_MACH, 1.5);
        assert_eq!(SUPERSONIC_DRAG_MACH, 1.0);
        assert_eq!(STEEP_BOATTAIL_RAD, 10f64.to_radians());
        // And the messages quote them.
        let message = |issue: KnownIssue| {
            IssueWarning {
                issue,
                max_mach: at(2.0).unwrap(),
                parts: Vec::new(),
                detail: None,
            }
            .message()
        };
        assert!(message(KnownIssue::TransonicNoseDrag).contains("from Mach 0.7 "));
        assert!(message(KnownIssue::BaseDrag).contains("from Mach 0.6 to 1.2 "));
        assert!(message(KnownIssue::SteepBoattailDrag).contains("from Mach 0.8, "));
        assert!(message(KnownIssue::BaseDrag).contains("From Mach 1.5 base drag reads low"));
        assert!(message(KnownIssue::SteepBoattailDrag).contains("steeper than 10°"));
    }

    /// The message of `issue` on a flight that tops out at Mach 2.
    fn message_past(issue: KnownIssue) -> String {
        IssueWarning {
            issue,
            max_mach: at(2.0).unwrap(),
            parts: Vec::new(),
            detail: None,
        }
        .message()
    }

    /// The figure right after `before`, itself after `test`, in the source of one of `hpr_aero`'s
    /// tests: the value that test pins, so a message's figure can't stay behind when it moves.
    fn pinned(source: &str, test: &str, before: &str) -> f64 {
        let rest = source.split_once(test).unwrap().1;
        let rest = rest.split_once(before).unwrap().1;
        let end = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap();
        rest[..end].parse().unwrap()
    }

    /// The committed drag comparison, whose every figure `hpr_aero`'s tests recompute.
    fn drag_fixture() -> serde_json::Value {
        serde_json::from_str(include_str!(
            "../../../validation/fixtures/aero/drag-vs-mach.json"
        ))
        .unwrap()
    }

    /// The least and the most of `errors`.
    fn ends(errors: &[f64]) -> (f64, f64) {
        assert!(!errors.is_empty());
        (
            errors.iter().copied().fold(f64::INFINITY, f64::min),
            errors.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        )
    }

    /// Issues #1827, #72 and #73: the ranges both boattail warnings quote are the drag fixture's
    /// for its steep attached boattails, the *steep* groups of `hpr_aero`'s
    /// `boattails_against_measurements`, split here where the drag's rise starts and ends. #73's
    /// is the rule's own, up to the rise's start; #72's are the rise's at Mach 0.9 and the
    /// supersonic value's from Mach 1. And #72's edge is where the drag leaves the rule: the
    /// rule, smooth in Mach, meets the steep rise there. So moving the rise's start, or a row of
    /// the fixture, fails here.
    #[test]
    fn the_boattail_warnings_ranges_are_the_fixtures() {
        use hpr_aero::Boattail;
        use hpr_aero::afterbody::{SUPERSONIC_MACH, TRANSONIC_ONSET_MACH};
        let fixture = drag_fixture();
        let (mut rule, mut rise, mut supersonic) = (Vec::new(), Vec::new(), Vec::new());
        let mut degrees = Vec::new();
        for row in fixture["boattails"]["rows"].as_array().unwrap() {
            let f = |key: &str| row[key].as_f64().unwrap();
            let angle_deg = f("half_angle_deg");
            // To a whole degree: one nominal 10° model's radii work out at 10.004°.
            if row["flow"] != "attached" || angle_deg.round() <= STEEP_BOATTAIL_RAD.to_degrees() {
                continue;
            }
            assert_eq!(row["questionable"], false, "Mach {}", row["mach"]);
            degrees.push(angle_deg);
            let boattail = Boattail::new(f("length_ratio"), 1.0, f("diameter_ratio")).unwrap();
            let mach = f("mach");
            let hpr = boattail.pressure_drag_coefficient(mach).unwrap();
            assert!(
                (hpr - f("hpr")).abs() < 1e-12,
                "stale fixture at Mach {mach}"
            );
            let error = hpr / f("cd") - 1.0;
            if mach <= TRANSONIC_ONSET_MACH {
                rule.push(error);
            } else if mach < SUPERSONIC_MACH {
                assert_eq!(
                    mach, 0.9,
                    "the message says the rise is measured at Mach 0.9"
                );
                rise.push(error);
            } else {
                supersonic.push(error);
            }
        }
        assert_eq!((rule.len(), rise.len(), supersonic.len()), (4, 2, 9));
        let (least_deg, most_deg) = ends(&degrees);
        assert_eq!((least_deg.round(), most_deg.round()), (16.0, 16.0));
        // As the messages print them: the sign, and one decimal or none.
        let steep = message_past(KnownIssue::SteepBoattailDrag);
        let (low, high) = ends(&rise);
        let quoted = format!(
            "{:+.0}% to {:+.0}% at Mach 0.9 on 16°",
            low * 100.0,
            high * 100.0
        );
        assert!(steep.contains(&quoted), "{quoted:?} not in {steep}");
        let (low, high) = ends(&supersonic);
        let quoted = format!("it is {:+.0}% to {:+.0}% at 16°", low * 100.0, high * 100.0);
        assert!(steep.contains(&quoted), "{quoted:?} not in {steep}");
        let subsonic = message_past(KnownIssue::SubsonicBoattailDrag);
        let (low, high) = ends(&rule);
        let quoted = format!("from {:+.1}% to {:+.1}%", low * 100.0, high * 100.0);
        assert!(
            subsonic.contains(&quoted.replace('-', "\u{2212}")),
            "{quoted:?} not in {subsonic}"
        );
        // Every attached steep row past the edge reads high, the side the warning names.
        assert!(rise.iter().chain(&supersonic).all(|error| *error > 0.0));
        // The edge is where the drag leaves the subsonic rule: at it the rule's own value, and
        // a hair past it well above.
        let cubbage = Boattail::new(0.78, 1.0, 0.55).unwrap();
        let drag = |mach: f64| cubbage.pressure_drag_coefficient(mach).unwrap();
        let slope = |from: f64, to: f64| (drag(to) - drag(from)) / (to - from);
        let (below, above) = (
            slope(STEEP_BOATTAIL_MACH - 1e-3, STEEP_BOATTAIL_MACH),
            slope(STEEP_BOATTAIL_MACH, STEEP_BOATTAIL_MACH + 1e-3),
        );
        assert!(
            above > 10.0 * below,
            "the slope is {below} below, {above} above"
        );
        assert_eq!(STEEP_BOATTAIL_MACH, TRANSONIC_ONSET_MACH);
    }

    /// Issues #1812 and #68: the base-drag warning's range is the shared rule less the sets of
    /// bases that the two base-drag notes trace to a report, measured near zero angle of attack
    /// with no support behind them, from Mach 0.6 to 0.9; and its edge the slowest point where one
    /// of them puts the rule high. The measured values are on the
    /// base area, from the tables of `docs/research/cylinder-base-drag.md` §2 (Hart, NACA RM
    /// L52E06, Fig. 8, his finless and finned bodies in free flight; Peck's finned flights, their
    /// edge orifice; Cubbage, NACA RM L56C21, Fig. 11(a), a cylinder held from upstream) and
    /// `docs/research/subsonic-base-drag-low-mach.md` §1 and §2 (Lee and Summers, held from the
    /// side; Powers, Huffman and Fox, NASA TP-2638, tabulated, held on a strut ahead of the base).
    /// MIL-HDBK-762's Fig. 5-140 points, whose holding is unstated, are left out. So are two levels
    /// on Hoerner's compiled chart with their bodies unstated: a Johns Hopkins finned flight's, about 0.056 at Mach 0.5 to 0.6, would put the rule
    /// 0.111 high at Mach 0.6, and a smooth projectile's, about 0.23, would put it 0.063 low. The
    /// handbook's figure is the drag fixture's.
    #[test]
    fn the_base_drag_warnings_range_is_the_measured_bases() {
        const MEASURED: [(&str, &[(f64, f64)]); 6] = [
            ("Hart, finless", &[(0.7, 0.156), (0.8, 0.155), (0.9, 0.154)]),
            ("Hart, finned", &[(0.7, 0.117), (0.8, 0.117), (0.9, 0.124)]),
            (
                "Cubbage",
                &[(0.6, 0.117), (0.7, 0.120), (0.8, 0.127), (0.9, 0.141)],
            ),
            ("Peck", &[(0.7, 0.12), (0.8, 0.12), (0.9, 0.125)]),
            ("Lee and Summers", &[(0.6, 0.117), (0.8, 0.129)]),
            (
                "NASA TP-2638",
                &[(0.3, 0.1531), (0.5, 0.1576), (0.71, 0.1615), (0.82, 0.172)],
            ),
        ];
        let rule = |mach: f64| hpr_aero::drag::base_drag_coefficient(mach).unwrap();
        let mut inside = Vec::new();
        let mut first_high = f64::INFINITY;
        for (set, points) in MEASURED {
            for &(mach, measured) in points {
                let error = rule(mach) - measured;
                if error > 0.0 {
                    first_high = first_high.min(mach);
                }
                if mach >= BASE_DRAG_HIGH_MACH {
                    assert!(error > 0.0, "{set} at Mach {mach}: {error:+.3}");
                    inside.push(error);
                }
            }
        }
        assert_eq!(first_high, BASE_DRAG_HIGH_MACH);
        let (low, high) = ends(&inside);
        let message = message_past(KnownIssue::BaseDrag);
        let quoted = format!("{low:.3} to {high:.3} high on the base area from Mach 0.6 to 0.9");
        assert!(message.contains(&quoted), "{quoted:?} not in {message}");
        // #913's warning quotes TP-2638's base, the full-scale one, and the most of the others.
        let base_rule = message_past(KnownIssue::BaseDragRule);
        let (_, strut_held) = MEASURED[5];
        let on_it: Vec<String> = strut_held
            .iter()
            .filter(|(mach, _)| *mach > 0.6)
            .map(|&(mach, measured)| format!("{:.3} at {mach}", rule(mach) - measured))
            .collect();
        assert_eq!(on_it, ["0.024 at 0.71", "0.035 at 0.82"]);
        for quoted in [
            "by 0.024 at Mach 0.71 and 0.035 at 0.82 on a full-scale base".to_owned(),
            format!("and by up to {high:.3} on others up to Mach 0.9 (#68)"),
        ] {
            assert!(base_rule.contains(&quoted), "{quoted:?} not in {base_rule}");
        }
        // The low side's: Hart's finless body at Mach 1.28, the note's §5.
        let quoted = format!(
            "it is {:.0}% low by Mach 1.28",
            (1.0 - rule(1.28) / 0.219) * 100.0
        );
        assert!(message.contains(&quoted), "{quoted:?} not in {message}");
        // The handbook's row the message leads with.
        let fixture = drag_fixture();
        let row = fixture["calculations"][0]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["mach"].as_f64() == Some(0.9))
            .unwrap();
        let base = |side: &str| row[side]["base"].as_f64().unwrap();
        let quoted = format!(
            "({:.3} against a measured {:.3} at Mach 0.9)",
            base("hpr"),
            base("reference")
        );
        assert!(message.contains(&quoted), "{quoted:?} not in {message}");
    }

    /// Issues #1828, #67 and #222: the nose warnings' figures are their sources'. The ogive's
    /// sizes and #67's edge are the drag fixture's, against MIL-HDBK-762's 3:1 tangent ogive; the
    /// cone's are the closed form against Stoney's 3:1 cone (NASA TR R-100, Fig. 12(a), the
    /// readings `hpr_aero`'s `niskanens_cone_against_stoneys_measured_cone` pins); OpenRocket
    /// 24.12's near-zero ogive is the committed probe's; and #222's excess is over the four values
    /// for a 3:1 tangent ogive at Mach 1.5 in `docs/research/ogive-wave-drag.md` §4 and §6 and
    /// `docs/research/ogive-drag-reference-spread.md` §1.
    #[test]
    fn the_nose_warnings_figures_are_the_fixtures() {
        let nose = message_past(KnownIssue::TransonicNoseDrag);
        let has = |message: &str, words: &str| {
            assert!(message.contains(words), "{words:?} not in {message}");
        };
        let fixture = drag_fixture();
        let rows: Vec<(f64, f64, f64)> = fixture["calculations"][0]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                let nose = |side: &str| row[side]["nose"].as_f64().unwrap();
                (
                    row["mach"].as_f64().unwrap(),
                    nose("hpr"),
                    nose("reference"),
                )
            })
            .collect();
        let at_mach = |mach: f64| *rows.iter().find(|row| row.0 == mach).unwrap();
        // The edge: the first row where the closed form is above the handbook at the handbook's
        // own three decimals.
        let edge = rows
            .iter()
            .find(|(_, hpr, handbook)| hpr - handbook >= 0.001)
            .unwrap();
        assert_eq!(edge.0, TRANSONIC_NOSE_DRAG_MACH);
        assert_eq!(edge.2, 0.0);
        has(
            &nose,
            &format!(
                "HPR Sim gives {:.3} at Mach 0.7, where the handbook has 0.",
                edge.1
            ),
        );
        let times = |mach: f64| {
            let (_, hpr, handbook) = at_mach(mach);
            hpr / handbook
        };
        has(
            &nose,
            &format!(
                "about {:.0} times the handbook's {:.3} at Mach 0.9, {:.0} times its value at \
                 Mach 1 and twice at 1.1",
                times(0.9),
                at_mach(0.9).2,
                times(1.0)
            ),
        );
        assert_eq!(times(1.1).round(), 2.0);
        // The cone's.
        let cone =
            |mach: f64| hpr_aero::nose_drag::cone_pressure_drag_coefficient(3.0, mach).unwrap();
        let stoney = |mach: &str| {
            pinned(
                include_str!("../../hpr-aero/src/nose_drag.rs"),
                "fn niskanens_cone_against_stoneys_measured_cone()",
                &format!("({mach}, "),
            )
        };
        assert_eq!((stoney("0.85"), stoney("1.5")), (0.0228, 0.1136));
        assert_eq!((cone(0.85) / stoney("0.85")).round(), 2.0);
        has(&nose, "about twice a measured cone's at Mach 0.85");
        has(
            &nose,
            &format!(
                "still {:+.0}% at 1.5",
                (cone(1.5) / stoney("1.5") - 1.0) * 100.0
            ),
        );

        let supersonic = message_past(KnownIssue::SupersonicPressureDrag);
        let probe: serde_json::Value = serde_json::from_str(include_str!(
            "../../../validation/fixtures/ork/openrocket-nose-pressure-drag.json"
        ))
        .unwrap();
        assert_eq!(probe["openrocket"], "24.12");
        let nose_id = probe["nose_id"].as_str().unwrap();
        let openrocket = probe["designs"]["tangent ogive"]["machs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["mach"].as_f64() == Some(1.5))
            .and_then(|row| row["components"][nose_id]["pressure"].as_f64())
            .unwrap();
        let hpr = hpr_aero::PressureDragCurve::new(NoseShape::TANGENT_OGIVE, 3.0, 0.0)
            .unwrap()
            .coefficient(1.5)
            .unwrap();
        // Near zero: under 1% of HPR Sim's, and of every reference's.
        assert!(openrocket < 0.01 * hpr, "{openrocket}");
        // The mean of AFATL-TR-77-8's four tunnel cases, 0.119 to three places; characteristics by
        // the similarity rule (NACA TN 2250); DATCOM's chart; second-order shock-expansion.
        let tunnel = (0.123 + 0.136 + 0.103 + 0.113) / 4.0;
        let excess: Vec<f64> = [tunnel, 0.112, 0.108, 0.107]
            .iter()
            .map(|reference| hpr / reference - 1.0)
            .collect();
        let (low, high) = ends(&excess);
        has(
            &supersonic,
            &format!(
                "high at Mach 1.5: its {hpr:.3} on that nose is {:.0}% to {:.0}% above \
                 a tunnel test and theory",
                low * 100.0,
                high * 100.0
            ),
        );
        // By Mach 2 it is close on such a nose, which `docs/VALIDATION.md` and the aero page say
        // and the message doesn't, as a longer nose still reads high there (#706). On the pressure
        // alone: NACA TN 3716's integrated pressures (Mach 1.98, two readings) and Report 1386's
        // fineness-2.93 ogive less its friction (Mach 1.99), then second-order shock-expansion and
        // DATCOM's chart at the same places.
        let near_two = [
            (3.0, 1.98, 0.107),
            (3.0, 1.98, 0.108),
            (2.93, 1.99, 0.1026),
            (3.0, 1.98, 0.100),
            (3.0, 1.98, 0.101),
            (2.93, 1.99, 0.104),
            (2.93, 1.99, 0.105),
            (3.0, 2.0, 0.100),
            (3.0, 2.0, 0.101),
        ]
        .map(|(fineness, mach, reference): (f64, f64, f64)| {
            let hpr = hpr_aero::PressureDragCurve::new(NoseShape::TANGENT_OGIVE, fineness, 0.0)
                .unwrap()
                .coefficient(mach)
                .unwrap();
            hpr / reference - 1.0
        });
        let (low, high) = ends(&near_two);
        let most = low.abs().max(high.abs());
        assert!(most > 0.05 && most < 0.06, "{low} to {high}");
        // Whose the gap between the codes is, as HPR Sim's share of it: its excess over the
        // reference. At Mach 1 and 1.1, against the handbook, most is HPR Sim's; from Mach 1.3 most
        // is OpenRocket's. At Mach 1.3 the reference is 0.105 on a nose of fineness 2.93 (Report
        // 1386, linear between Mach 1.24 and 1.44, the ogive note's §7), and at 1.5 the least of
        // the four.
        let transonic: serde_json::Value = serde_json::from_str(include_str!(
            "../../../validation/fixtures/ork/openrocket-nose-pressure-drag-transonic.json"
        ))
        .unwrap();
        assert_eq!(transonic["openrocket"], "24.12");
        let nose_id = transonic["nose_id"].as_str().unwrap();
        let openrocket_near = |mach: f64| {
            transonic["designs"]["tangent ogive"]["machs"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| (row["mach"].as_f64().unwrap() - mach).abs() < 1e-9)
                .and_then(|row| row["components"][nose_id]["pressure"].as_f64())
                .unwrap()
        };
        let ours = |mach: f64, hpr: f64, reference: f64, openrocket: f64| {
            let share = (hpr - reference) / (hpr - openrocket);
            assert!((0.0..1.0).contains(&share), "Mach {mach}: {share}");
            share
        };
        for mach in [1.0, 1.1] {
            let (_, hpr, handbook) = at_mach(mach);
            assert!(ours(mach, hpr, handbook, openrocket_near(mach)) > 0.6);
        }
        let at_1_3 = hpr_aero::PressureDragCurve::new(NoseShape::TANGENT_OGIVE, 2.93, 0.0)
            .unwrap()
            .coefficient(1.3)
            .unwrap();
        assert!(ours(1.3, at_1_3, 0.105, openrocket_near(1.3)) < 0.4);
        assert!(ours(1.5, hpr, 0.107, openrocket) < 0.2);
        has(
            &supersonic,
            "at Mach 1 and 1.1 most of the gap is HPR Sim's, which reads high there (#67). From \
             Mach 1.3 most of it is OpenRocket's",
        );
        has(&supersonic, "OpenRocket 24.12's");
        has(&supersonic, "a defect its developers confirmed");
        assert!(!supersonic.contains("unresolved"), "{supersonic}");
    }

    /// Issues #1826 and #70: a beveled edge's share of the square rule, from the note the warning
    /// rests on (`docs/research/beveled-fin-detached-shock.md` §1, §2 and §6). Bryson's wedges
    /// (NACA TN 2560, Fig. 13) give a reduced drag `C̃`, taken at the Mach number and the slope
    /// normal to a 38.66° edge; on the frontal area that is `C̃ τ^⅔ / (γ + 1)^⅓ cos² Λ`, for a 3
    /// mm fin beveled over 12.7 mm. HPR Sim's square leading edge is its own.
    #[test]
    fn a_beveled_edges_share_of_the_square_rule_is_the_notes() {
        let sweep = 38.66_f64.to_radians();
        let slope_normal = (1.5 / 12.7) / sweep.cos();
        let bevel = |reduced: f64| {
            reduced * slope_normal.powf(2.0 / 3.0) / 2.4_f64.cbrt() * sweep.cos().powi(2)
        };
        let square = |mach: f64| {
            hpr_aero::drag::fin_pressure_drag_coefficient(FinCrossSection::Square, sweep, mach)
                .unwrap()
                - hpr_aero::drag::base_drag_coefficient(mach).unwrap()
        };
        // (Mach, the band of `C̃` the note takes there)
        let shares: Vec<f64> = [(1.5, [2.6, 3.0]), (1.6, [2.65, 3.15]), (1.75, [2.4, 2.55])]
            .into_iter()
            .flat_map(|(mach, band)| band.map(|reduced| bevel(reduced) / square(mach)))
            .collect();
        let (low, high) = ends(&shares);
        let message = message_past(KnownIssue::SharpFinDrag);
        let quoted = format!("is {low:.2} to {high:.2} of the square rule from Mach 1.5 to 1.75");
        assert!(message.contains(&quoted), "{quoted:?} not in {message}");
        // Drawn rounded or as an airfoil, the leading edge takes more than the bevel too.
        for section in [FinCrossSection::Rounded, FinCrossSection::Airfoil] {
            for mach in [1.5, 1.6, 1.75] {
                let drawn =
                    hpr_aero::drag::fin_pressure_drag_coefficient(section, sweep, mach).unwrap();
                assert!(drawn > bevel(3.15), "{section:?} at Mach {mach}: {drawn}");
            }
        }
    }

    #[test]
    fn a_cone_like_shoulder_meets_67_a_von_karman_one_or_a_boattail_doesnt() {
        let transition = |shape: NoseShape, fore_radius_m: f64, aft_radius_m: f64| {
            Part::Transition(Transition {
                shape,
                clipped: false,
                length_m: 0.2,
                fore_radius_m,
                aft_radius_m,
                wall: Wall::Filled {},
                fore_shoulder: None,
                aft_shoulder: None,
                material: wood(),
            })
        };
        let von_karman = nose(NoseShape::VON_KARMAN);
        for shape in [NoseShape::Conical {}, NoseShape::TANGENT_OGIVE] {
            let shoulder = transition(shape, 0.027, 0.049);
            assert_eq!(numbers(&[von_karman.clone(), shoulder], 0.95), [67, 68]);
            // Narrowing at 6°, the same shape is a gentle boattail: neither #67 nor #72.
            let boattail = transition(shape, 0.049, 0.028);
            assert_eq!(numbers(&[von_karman.clone(), boattail], 0.95), [68]);
        }
        let shoulder = transition(NoseShape::VON_KARMAN, 0.027, 0.049);
        assert_eq!(numbers(&[von_karman, shoulder], 0.95), [68]);
    }

    #[test]
    fn a_shoulder_of_no_length_takes_the_steps_drag_and_meets_neither_67_nor_706() {
        let transition = |shape: NoseShape, length_m: f64| {
            Part::Transition(Transition {
                shape,
                clipped: false,
                length_m,
                fore_radius_m: 0.027,
                aft_radius_m: 0.049,
                wall: Wall::Filled {},
                fore_shoulder: None,
                aft_shoulder: None,
                material: wood(),
            })
        };
        let von_karman = nose(NoseShape::VON_KARMAN);
        let meets = |shape: NoseShape, length_m: f64| {
            let found = numbers(&[von_karman.clone(), transition(shape, length_m)], 2.0);
            (found.contains(&67), found.contains(&706))
        };
        // Past Mach 1.2, where #706 warns too.
        assert_eq!(meets(NoseShape::TANGENT_OGIVE, 0.2), (true, true));
        assert_eq!(meets(NoseShape::Conical {}, 0.2), (true, false));
        for shape in [NoseShape::TANGENT_OGIVE, NoseShape::Conical {}] {
            assert_eq!(meets(shape, 0.0), (false, false), "{shape:?}");
            assert_eq!(meets(shape, -0.0), (false, false), "{shape:?}");
        }
        // A broken length can't hide the warnings.
        assert_eq!(meets(NoseShape::TANGENT_OGIVE, f64::NAN), (true, true));
        // A layout refuses a transition of no length, so no flight meets one; to a direct caller
        // it is a step, as the drag model takes a fineness of 0.
        let step = hpr_aero::nose_drag::PressureDragCurve::new(NoseShape::TANGENT_OGIVE, 0.0, 0.0)
            .expect("a fineness of 0 is a step");
        assert_eq!(step, hpr_aero::nose_drag::PressureDragCurve::step());
    }

    #[test]
    fn a_series_nose_that_blends_in_the_cone_meets_67() {
        let below = |x: f64| f64::from_bits(x.to_bits() - 1);
        for (shape, meets) in [
            (NoseShape::PowerSeries { exponent: 1.0 }, true),
            (
                NoseShape::PowerSeries {
                    exponent: above(0.75),
                },
                true,
            ),
            (NoseShape::PowerSeries { exponent: 0.75 }, false),
            (NoseShape::ParabolicSeries { parameter: 0.0 }, true),
            (
                NoseShape::ParabolicSeries {
                    parameter: below(0.5),
                },
                true,
            ),
            (NoseShape::ParabolicSeries { parameter: 0.5 }, false),
        ] {
            let want: &[u32] = if meets { &[67, 68] } else { &[68] };
            assert_eq!(numbers(&[nose(shape)], 0.95), want, "{shape:?}");
        }
    }

    #[test]
    fn fins_of_every_section_warn_of_70_just_past_mach_1() {
        // A sharp or beveled fin may be drawn as any section (#1826).
        let parts = [fins(FinCrossSection::Airfoil)];
        assert_eq!(numbers(&parts, SUPERSONIC_DRAG_MACH), [68, 858, 69]);
        assert_eq!(
            numbers(&parts, above(SUPERSONIC_DRAG_MACH)),
            [68, 70, 222, 858, 69, 1513]
        );
        for section in [FinCrossSection::Square, FinCrossSection::Rounded] {
            let parts = [fins(section)];
            assert_eq!(numbers(&parts, SUPERSONIC_DRAG_MACH), [68, 858, 69]);
            assert!(numbers(&parts, above(SUPERSONIC_DRAG_MACH)).contains(&70));
        }
        // A square section meets #1514 there too, a rounded one not.
        assert_eq!(
            numbers(&[fins(FinCrossSection::Square)], 3.0),
            [68, 70, 858, 69, 1514, 1513]
        );
        assert_eq!(
            numbers(&[fins(FinCrossSection::Rounded)], 3.0),
            [68, 70, 858, 69, 1513]
        );
        let message = issue_warnings(
            ["fins"].into_iter().zip(&[fins(FinCrossSection::Square)]),
            at(2.0),
        )
        .into_iter()
        .find(|w| w.issue == KnownIssue::SharpFinDrag)
        .map(|w| w.message())
        .unwrap_or_default();
        assert!(message.contains("0.37 to 0.50 of the square rule from Mach 1.5 to 1.75 (#1826)"));
    }

    #[test]
    fn a_fin_set_thicker_than_7_percent_of_its_root_chord_warns_of_1984_at_any_speed() {
        let with_thickness = |thickness_m: f64| {
            let Part::FinSet(mut set) = fins(FinCrossSection::Square) else {
                unreachable!("fins() builds a fin set");
            };
            set.thickness_m = thickness_m;
            Part::FinSet(set)
        };
        // The helper's root chord is 0.2 m: 7% of it is 14 mm, probed a hair either side.
        let edge_m = THICK_FIN_JUNCTION_RATIO * 0.2;
        for mach in [0.3, 2.0] {
            let thin = numbers(&[with_thickness(edge_m * (1.0 - 1e-9))], mach);
            let thick = numbers(&[with_thickness(edge_m * (1.0 + 1e-9))], mach);
            assert!(!thin.contains(&1984), "{mach}: {thin:?}");
            assert!(thick.contains(&1984), "{mach}: {thick:?}");
        }
        assert!(
            numbers(&[fins(FinCrossSection::Square)], 0.3)
                .iter()
                .all(|n| *n != 1984)
        );
        let message = issue_warnings(["fins"].into_iter().zip(&[with_thickness(0.02)]), at(0.3))
            .into_iter()
            .find(|w| w.issue == KnownIssue::ThickFinJunctionDrag)
            .map(|w| w.message())
            .unwrap_or_default();
        assert!(
            message.contains("thicker than about 7% of their root chord"),
            "{message}"
        );
        assert!(
            message.contains("the apogee and top speed read high"),
            "{message}"
        );
        assert!(message.contains("issue #1984"), "{message}");
        // At any speed, so the message takes no Mach clause.
        assert!(!KnownIssue::ThickFinJunctionDrag.has_mach_condition());
        assert!(!message.contains("This flight reaches"), "{message}");
    }

    #[test]
    fn a_boattail_warns_just_steeper_than_10_degrees_past_mach_0_8() {
        // The angle's round trip through tan and atan2 lands within a few ulps of where it
        // started, so the edge is probed a hair either side.
        let edge = STEEP_BOATTAIL_RAD;
        // Steeper than 9.46°, each also meets #73 (below).
        assert_eq!(
            numbers(&[boattail(edge * (1.0 - 1e-12))], 2.0),
            [68, 73, 1513]
        );
        assert_eq!(
            numbers(&[boattail(edge * (1.0 + 1e-12))], 2.0),
            [68, 72, 73, 1513]
        );
        // From where its transonic rise starts (#1827), not only faster than sound.
        assert_eq!(STEEP_BOATTAIL_MACH, 0.8);
        assert_eq!(numbers(&[boattail(0.5)], STEEP_BOATTAIL_MACH), [68, 73]);
        assert_eq!(
            numbers(&[boattail(0.5)], above(STEEP_BOATTAIL_MACH)),
            [68, 72, 73]
        );
        assert_eq!(
            numbers(&[boattail(0.5)], above(SUPERSONIC_DRAG_MACH)),
            [68, 72, 73, 1513]
        );
    }

    #[test]
    fn a_boattails_angle_is_its_mean_and_a_flare_or_a_level_transition_is_none() {
        assert_eq!(
            boattail_angle_rad(0.5, 0.25, 0.25),
            Some(45f64.to_radians())
        );
        assert_eq!(boattail_angle_rad(0.04, 0.05, 0.01), None);
        assert_eq!(boattail_angle_rad(0.05, 0.05, 0.01), None);
        // A narrowing of no length is a step, which the drag buildup doesn't take as a boattail.
        assert_eq!(boattail_angle_rad(0.05, 0.04, 0.0), None);
    }

    #[test]
    fn an_ogive_nose_meets_222_supersonic_a_cone_doesnt() {
        assert_eq!(
            numbers(
                &[nose(NoseShape::TANGENT_OGIVE)],
                above(SUPERSONIC_DRAG_MACH)
            ),
            [67, 68, 222, 706, 1513]
        );
        assert_eq!(numbers(&[nose(NoseShape::Conical {})], 2.0), [67, 68, 1513]);
    }

    #[test]
    fn each_warning_lists_its_parts_by_id() {
        let parts = [
            nose(NoseShape::TANGENT_OGIVE),
            boattail(0.4),
            fins(FinCrossSection::Airfoil),
            fins(FinCrossSection::Square),
        ];
        let ids = ["nose", "tail", "fins", "square"];
        let warnings = issue_warnings(ids.into_iter().zip(&parts), at(1.5));
        let listed: Vec<(u32, Vec<&str>)> = warnings
            .iter()
            .map(|warning| {
                let parts = warning.parts.iter().map(String::as_str).collect();
                (warning.number(), parts)
            })
            .collect();
        assert_eq!(
            listed,
            [
                (67, vec!["nose"]),
                (68, vec![]),
                (70, vec!["fins", "square"]),
                (72, vec!["tail"]),
                (222, vec!["nose", "fins"]),
                (73, vec!["tail"]),
                (858, vec!["fins", "square"]),
                (69, vec!["fins", "square"]),
                (1514, vec!["square"]),
                (706, vec!["nose"]),
                (1513, vec![]),
            ]
        );
        for warning in &warnings {
            let message = warning.message();
            assert!(
                message.contains(&format!("issue #{}", warning.number())),
                "{message}"
            );
            assert!(message.contains(&warning.issue.url()), "{message}");
        }
    }

    #[test]
    fn a_nan_top_mach_raises_every_warning_its_shape_allows_and_none_raises_none() {
        let parts = [nose(NoseShape::TANGENT_OGIVE), boattail(0.4)];
        assert_eq!(numbers(&parts, f64::NAN), [67, 68, 72, 222, 73, 706, 1513]);
        let ids = ["a", "b"];
        assert!(issue_warnings(ids.into_iter().zip(&parts), None).is_empty());
    }

    #[test]
    fn a_nan_radius_counts_as_a_steep_boattail() {
        let angle = boattail_angle_rad(f64::NAN, 0.04, 0.1);
        assert!(angle.is_some_and(|angle| past(angle, STEEP_BOATTAIL_RAD)));
    }

    #[test]
    fn each_switch_warns_just_past_mach_1_2_naming_its_part() {
        use hpr_aero::SupersonicFallback as Fallback;
        let step = Fallback::RadiusStep {
            component: "tube".to_owned(),
        };
        let lip = Fallback::LongLip {
            component: "lip".to_owned(),
        };
        let flare = Fallback::Flare {
            component: "flare".to_owned(),
        };
        let numbers = |fallback: &Fallback, mach: f64| -> Vec<(u32, Vec<String>)> {
            stability_issue_warnings(Some(fallback), None, at(mach))
                .into_iter()
                .map(|w| (w.number(), w.parts))
                .collect()
        };
        for (fallback, number, parts) in [
            (&step, 87, vec!["tube".to_owned()]),
            (&lip, 120, vec!["lip".to_owned()]),
            (&Fallback::SteepTip, 121, Vec::new()),
            (&flare, 2127, vec!["flare".to_owned()]),
            (&Fallback::Other, 2169, Vec::new()),
        ] {
            assert!(numbers(fallback, SUPERSONIC_SWITCH_MACH).is_empty());
            assert_eq!(
                numbers(fallback, above(SUPERSONIC_SWITCH_MACH)),
                vec![(number, parts.clone())]
            );
            assert_eq!(numbers(fallback, f64::NAN), vec![(number, parts)]);
        }
        assert!(stability_issue_warnings(None, None, at(3.0)).is_empty());
        // Each size is the most its test in `hpr_aero` pins at zero angle of attack.
        let most = |test: &str| {
            let source = include_str!("../../hpr-aero/src/model.rs");
            format!(
                "{:.2} calibers",
                pinned(source, &format!("fn {test}()"), "(most_0 - ")
            )
        };
        // #2127's message: the switch, its size and the side.
        let message = stability_issue_warnings(Some(&flare), None, at(3.0))[0].message();
        for words in [
            "issue #2127: a flare the shock-expansion method doesn't take",
            "moves the whole body off the method from Mach 1.2",
            "One test rocket has a 2° flare and fins 0.4 calibers in span. At Mach 4, a slight boattail \
             or second flare behind that flare put the center of pressure 1.67 calibers aft of the \
             method's. Smaller fins moved it further. That is at zero angle of attack, \
             where HPR Sim takes its margins, and sets one calculation against another, not a \
             measurement",
            "So the flight margin may read high, the side that flatters. A flare behind a boattail \
             is not sized, and may read either way. The static margin, taken at Mach 0, does not \
             change",
            &most("a_flare_ahead_of_a_part_that_lifts_loses_the_method_and_is_named"),
        ] {
            assert!(message.contains(words), "{words:?} not in {message}");
        }
        assert!(stability_issue_warnings(Some(&step), None, None).is_empty());
        // #2169's message: the switch, its shapes, its size and the side.
        let message = stability_issue_warnings(Some(&Fallback::Other), None, at(3.0))[0].message();
        for words in [
            "issue #2169: a body shape the shock-expansion method has no rule for",
            "off the method past Mach 1.2",
            "Such shapes include a widening transition leading the body",
            "the same happens if the method fails on a body",
            "On test rockets led by such a transition, run to Mach 4, the center of pressure sat \
             aft of a nose cone's with fins, by up to 0.78 calibers, with the largest fins tried, \
             1.11 calibers in span. Without fins, on a pointed one, it sat forward at Mach 3. That is at zero angle of attack, where \
             HPR Sim takes its margins, and sets one calculation against another, not a measurement",
            "So with fins the flight margin may read high, the side that flatters. The static \
             margin, taken at Mach 0, does not change",
            &most("a_shape_the_run_has_no_rule_for_moves_the_center_of_pressure_aft_with_fins"),
        ] {
            assert!(message.contains(words), "{words:?} not in {message}");
        }
        // A part behind a flare is #2127's.
        assert!(!message.contains("flare"), "{message}");
    }

    /// Issue #1705: the long lip's warning states no one-sided direction. Its center of
    /// pressure moves aft with full-size fins and either way with smaller ones or none
    /// (`hpr_aero`'s `a_lost_methods_center_of_pressure_moves_by_the_fins_size`). So the message
    /// says the margin can read high or low, names the high side's condition, and never says
    /// that small fins read low. The step's and the steep tip's, which stay aft down to fins of
    /// half the size, keep theirs.
    #[test]
    fn the_long_lips_warning_says_its_margin_reads_either_way() {
        use hpr_aero::SupersonicFallback as Fallback;
        let message = |fallback: &Fallback| {
            let warnings = stability_issue_warnings(Some(fallback), None, at(3.0));
            assert_eq!(warnings.len(), 1);
            warnings[0].message()
        };
        let lip = message(&Fallback::LongLip {
            component: "lip".to_owned(),
        });
        assert!(
            lip.contains(
                "moves the center of pressure either way, so the margin can read high or low"
            ),
            "{lip}"
        );
        assert!(
            lip.contains("it read high with fins a caliber in span"),
            "{lip}"
        );
        assert!(
            lip.contains("either way with smaller fins or none"),
            "{lip}"
        );
        // No rule that a rocket reads low: the meter-long lip reads high with small fins too.
        assert!(!lip.contains("reads low"), "{lip}");
        for fallback in [
            Fallback::RadiusStep {
                component: "tube".to_owned(),
            },
            Fallback::SteepTip,
        ] {
            let message = message(&fallback);
            // Both directions, as the lip's: `hpr_aero`'s sweep of the fins' size
            // (`a_lost_methods_center_of_pressure_moves_by_the_fins_size`) finds each.
            for words in [
                "With fins about a caliber in span, slender-body theory then puts the center of \
                 pressure aft, and the margin reads high",
                "With much smaller fins or none the center of pressure can move forward",
            ] {
                assert!(message.contains(words), "{words:?} not in {message}");
            }
            assert!(!message.contains("reads low"), "{message}");
        }
    }

    #[test]
    fn a_margin_meets_172_on_any_flight_that_has_one() {
        let margin = at(1.5);
        let numbers: Vec<u32> = stability_issue_warnings(None, margin, at(0.3))
            .iter()
            .map(IssueWarning::number)
            .collect();
        assert_eq!(numbers, vec![172]);
        assert!(stability_issue_warnings(None, None, at(0.3)).is_empty());
        let message = stability_issue_warnings(None, margin, at(0.3))[0].message();
        assert!(message.contains("0.1108 calibers"), "{message}");
        assert!(message.contains("four private designs"), "{message}");
    }

    /// Issue #1198: a flight with a margin past Mach 0.8 meets the transonic warning after #172
    /// and #1290; one at Mach 0.8 or slower, or with no margin, doesn't, and a NaN top speed does.
    /// Its message quotes the measured range and says the flight margin may read high.
    #[test]
    fn a_margin_past_mach_0_8_meets_1198() {
        let margin = at(1.5);
        let numbers = |mach: f64| -> Vec<u32> {
            stability_issue_warnings(None, margin, at(mach))
                .iter()
                .map(IssueWarning::number)
                .collect()
        };
        assert_eq!(TRANSONIC_CP_MACH, 0.8);
        assert_eq!(numbers(TRANSONIC_CP_MACH), [172, 1290]);
        assert_eq!(numbers(above(TRANSONIC_CP_MACH)), [172, 1290, 1198]);
        assert_eq!(numbers(3.0), [172, 1290, 1198]);
        assert_eq!(numbers(f64::NAN), [172, 1290, 1198]);
        assert!(stability_issue_warnings(None, None, at(3.0)).is_empty());
        assert!(KnownIssue::TransonicCenterOfPressure.is_stability());
        assert!(KnownIssue::TransonicCenterOfPressure.has_mach_condition());
        let warning = stability_issue_warnings(None, margin, at(0.95)).remove(2);
        let message = warning.message();
        assert!(
            message.starts_with(
                "issue #1198: the center of pressure sat 0.67 to 1.35 calibers aft of a wind \
                 tunnel's on two models at Mach 0.9, so past Mach 0.8 the flight margin may \
                 read high. Three comparisons that would size this are not yet made in full, \
                 and a fourth gap is read by eye only. NASA's \
                 four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel \
                 from Mach 0.6 past Mach 1. HPR Sim is not yet scored against either. \
                 The Basic Finner is not scored from Mach 0.78 to 1. At Mach 1.08, just past it, \
                 HPR Sim's center of pressure sits forward of the measured one, the safe side \
                 (#619). On one fin planform, read by eye, the fins' lift rises faster from Mach \
                 0.8 to 1 than in NACA TN 3671 and DATCOM (#1346). This flight reaches Mach 0.95"
            ),
            "{message}"
        );
        assert!(message.ends_with("issues/1198)"), "{message}");
        // A record names it so.
        assert_eq!(
            serde_json::to_string(&KnownIssue::TransonicCenterOfPressure).unwrap(),
            "\"transonic_center_of_pressure\""
        );
    }

    /// Issue #1290: a flight with a margin that reaches Mach 0.6, the tunnel's own slowest point,
    /// meets the subsonic warning after #172, at that point and not only past it; one slower, or
    /// with no margin, doesn't, and a NaN top speed does. Its message quotes the measured range,
    /// says one model of two, and says the flight margin may read high.
    #[test]
    fn a_margin_from_mach_0_6_meets_1290() {
        let margin = at(1.5);
        let numbers = |mach: f64| -> Vec<u32> {
            stability_issue_warnings(None, margin, at(mach))
                .iter()
                .map(IssueWarning::number)
                .collect()
        };
        assert_eq!(SUBSONIC_CP_MACH, 0.6);
        assert_eq!(numbers(0.599_999), [172]);
        assert_eq!(numbers(SUBSONIC_CP_MACH), [172, 1290]);
        assert_eq!(numbers(0.7), [172, 1290]);
        assert_eq!(numbers(f64::NAN), [172, 1290, 1198]);
        assert!(stability_issue_warnings(None, None, at(0.7)).is_empty());
        assert!(KnownIssue::SubsonicCenterOfPressure.is_stability());
        assert!(KnownIssue::SubsonicCenterOfPressure.has_mach_condition());
        let warning = stability_issue_warnings(None, margin, at(0.75)).remove(1);
        let message = warning.message();
        assert!(
            message.starts_with(
                "issue #1290: on one of two wind-tunnel models, the center of pressure sat 0.11 \
                 to 0.92 calibers aft of the tunnel's at Mach 0.6 and 0.8, as the report's curve \
                 reads; fitted over −3° to 4°, about 0.08 at 0.8. So from Mach 0.6 the flight \
                 margin may read high. This flight reaches Mach 0.75"
            ),
            "{message}"
        );
        assert!(message.ends_with("issues/1290)"), "{message}");
        assert_eq!(
            serde_json::to_string(&KnownIssue::SubsonicCenterOfPressure).unwrap(),
            "\"subsonic_center_of_pressure\""
        );
    }

    /// Issue #1290's direction and quoted range, from the committed fixture whose every figure
    /// `hpr_aero`'s `normal_force_against_mach` recomputes: on the short Arcas Robin model, at
    /// each tunnel speed from [`SUBSONIC_CP_MACH`] up to [`TRANSONIC_CP_MACH`], HPR Sim's center of
    /// pressure sits aft of the measured by more than the reading's uncertainty, and the errors
    /// fall inside [`SUBSONIC_CP_AFT_CAL`], whose ends are each within 0.01 caliber of the least
    /// and the most. The long model at those speeds reads forward or inside its uncertainty, which
    /// is why the warning says one model of two; a long-model row that turned aft would fail here
    /// and call for the message's words to change. No Arcas Robin row is slower than
    /// [`SUBSONIC_CP_MACH`] today; one that read aft beyond its uncertainty, on either model,
    /// would fail here, since the warning would then start too late.
    #[test]
    fn the_subsonic_center_of_pressure_sits_aft_of_the_short_tunnel_model() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../validation/fixtures/aero/normal-force-vs-mach.json"
        ))
        .unwrap();
        let rows = |id: &str| -> Vec<(f64, f64, f64)> {
            let reference = fixture["references"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["id"] == id)
                .unwrap();
            let diameter_m = reference["reference_diameter_m"].as_f64().unwrap();
            reference["rows"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|row| {
                    let mach = row["mach"].as_f64().unwrap();
                    (mach <= TRANSONIC_CP_MACH).then(|| {
                        let hpr_m = row["hpr_cp_m"].as_f64().unwrap();
                        let measured_m = row["reference_cp_m"].as_f64().unwrap();
                        // Positive aft: HPR Sim's station, from the nose tip, less the tunnel's.
                        let error = (hpr_m - measured_m) / diameter_m;
                        assert!((error - row["cp_error_calibers"].as_f64().unwrap()).abs() < 1e-12);
                        let uncertainty = row["cp_uncertainty_calibers"].as_f64().unwrap();
                        (mach, error, uncertainty)
                    })
                })
                .collect()
        };
        // Every row at or below the join that reads aft beyond its uncertainty, on either model,
        // sits at or above the warning's start: a slower one would need the warning to start lower.
        for id in ["arcas-robin-short", "arcas-robin-long"] {
            for (mach, error, uncertainty) in rows(id) {
                assert!(
                    error <= uncertainty || mach >= SUBSONIC_CP_MACH,
                    "{id} at Mach {mach}: {error} calibers, before the warning starts"
                );
            }
        }
        let short: Vec<(f64, f64, f64)> = rows("arcas-robin-short")
            .into_iter()
            .filter(|&(mach, _, _)| mach >= SUBSONIC_CP_MACH)
            .collect();
        let machs: Vec<f64> = short.iter().map(|&(mach, _, _)| mach).collect();
        assert_eq!(machs, [0.6, 0.8]);
        for &(mach, error, uncertainty) in &short {
            assert!(
                error > uncertainty,
                "short model at Mach {mach}: {error} calibers"
            );
        }
        let least = short.iter().map(|r| r.1).fold(f64::INFINITY, f64::min);
        let most = short.iter().map(|r| r.1).fold(f64::NEG_INFINITY, f64::max);
        let (low, high) = SUBSONIC_CP_AFT_CAL;
        assert!(low <= least && least - low < 0.01, "{least}");
        assert!(high >= most && high - most < 0.01, "{most}");
        let long: Vec<(f64, f64, f64)> = rows("arcas-robin-long")
            .into_iter()
            .filter(|&(mach, _, _)| mach >= SUBSONIC_CP_MACH)
            .collect();
        assert_eq!(long.len(), 2);
        for &(mach, error, uncertainty) in &long {
            assert!(
                error <= uncertainty,
                "long model at Mach {mach}: {error} calibers"
            );
        }
    }

    /// Issue #1198's direction and quoted range, from the committed fixture whose every figure
    /// `hpr_aero`'s `normal_force_against_mach` recomputes from the committed designs and the
    /// tunnel's points: at Mach 0.9 HPR Sim's center of pressure sits aft of the measured on both
    /// Arcas Robin models, by more than the reading's own uncertainty, and the two errors fall
    /// inside [`TRANSONIC_CP_AFT_CAL`], whose ends are each within 0.01 caliber of the least and
    /// the most.
    #[test]
    fn the_transonic_center_of_pressure_sits_aft_of_the_tunnel() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../validation/fixtures/aero/normal-force-vs-mach.json"
        ))
        .unwrap();
        let mut errors = Vec::new();
        for id in ["arcas-robin-short", "arcas-robin-long"] {
            let reference = fixture["references"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["id"] == id)
                .unwrap();
            let diameter_m = reference["reference_diameter_m"].as_f64().unwrap();
            let row = reference["rows"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["mach"].as_f64() == Some(0.9))
                .unwrap();
            let hpr_m = row["hpr_cp_m"].as_f64().unwrap();
            let measured_m = row["reference_cp_m"].as_f64().unwrap();
            // Positive aft: HPR Sim's station, from the nose tip, less the tunnel's.
            let error = (hpr_m - measured_m) / diameter_m;
            assert!(
                (error - row["cp_error_calibers"].as_f64().unwrap()).abs() < 1e-12,
                "{id}"
            );
            let uncertainty = row["cp_uncertainty_calibers"].as_f64().unwrap();
            assert!(
                hpr_m > measured_m && error > uncertainty,
                "{id} at Mach 0.9: {error} calibers"
            );
            errors.push(error);
        }
        let least = errors.iter().copied().fold(f64::INFINITY, f64::min);
        let most = errors.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let (low, high) = TRANSONIC_CP_AFT_CAL;
        assert!(low <= least && least - low < 0.01, "{least}");
        assert!(high >= most && high - most < 0.01, "{most}");
    }

    fn trapezoid(sweep_m: f64) -> FinPlanform {
        FinPlanform::Trapezoidal {
            root_chord_m: 0.2,
            tip_chord_m: 0.1,
            span_m: 0.1,
            sweep_m,
        }
    }

    /// The 54 mm test design with its fin set's outline `planform`.
    fn swept(planform: FinPlanform) -> Layout {
        let mut rocket = crate::testing::design("synthetic-54mm-three-fin");
        for child in &mut rocket.stages[0].components[1].children {
            if let Part::FinSet(fins) = &mut child.part {
                fins.planform = planform.clone();
            }
        }
        rocket.layout().unwrap_or_else(|error| panic!("{error}"))
    }

    fn stability_numbers(layout: &Layout, mach: f64) -> Vec<u32> {
        layout_stability_issue_warnings(layout, at(mach))
            .iter()
            .map(IssueWarning::number)
            .collect()
    }

    #[test]
    fn a_forward_swept_fin_meets_64_just_past_mach_1() {
        // The tip's leading edge a hair ahead of the root's: swept forward.
        let forward = swept(trapezoid(-1e-9));
        assert_eq!(stability_numbers(&forward, above(FORWARD_SWEEP_MACH)), [64]);
        assert!(stability_numbers(&forward, FORWARD_SWEEP_MACH).is_empty());
        // It is a margin error, not a drag one: the drag warnings never list it.
        assert!(
            !layout_issue_warnings(&forward, at(3.0))
                .iter()
                .any(|warning| warning.number() == 64)
        );
        // A straight leading edge, or one swept aft, never.
        for sweep_m in [0.0, 0.05] {
            assert!(stability_numbers(&swept(trapezoid(sweep_m)), 3.0).is_empty());
        }
        let ellipse = FinPlanform::Elliptical {
            root_chord_m: 0.2,
            span_m: 0.1,
        };
        assert!(stability_numbers(&swept(ellipse), 3.0).is_empty());
        // A freeform outline with a point ahead of the root's leading edge, and one without.
        let freeform = |tip_x_m: f64| FinPlanform::Freeform {
            points_m: vec![[0.0, 0.0], [tip_x_m, 0.1], [0.15, 0.1], [0.2, 0.0]],
            root_m: Vec::new(),
        };
        // Every freeform set also meets #326.
        assert_eq!(stability_numbers(&swept(freeform(-1e-9)), 1.5), [64, 326]);
        assert_eq!(stability_numbers(&swept(freeform(0.0)), 1.5), [326]);
        // A kinked leading edge that turns forward past its kink, its tip still aft of the root's
        // leading edge; and the same kink turning straight out.
        let kinked = |tip_x_m: f64| FinPlanform::Freeform {
            points_m: vec![
                [0.0, 0.0],
                [0.1, 0.05],
                [tip_x_m, 0.1],
                [0.15, 0.1],
                [0.2, 0.0],
            ],
            root_m: Vec::new(),
        };
        assert_eq!(
            stability_numbers(&swept(kinked(0.1 - 1e-9)), 1.5),
            [64, 326]
        );
        assert_eq!(stability_numbers(&swept(kinked(0.1)), 1.5), [326]);
        // A NaN sweep or point counts (a layout refuses one, so the rule is asked directly).
        assert!(sweeps_forward(&trapezoid(f64::NAN)));
        assert!(sweeps_forward(&freeform(f64::NAN)));
        assert!(KnownIssue::ForwardSweptFinSlope.is_stability());
        assert_eq!(FORWARD_SWEEP_MACH, 1.0);
        assert_eq!(hpr_aero::fins::SUPERSONIC_START_MACH, 1.2);
    }

    #[test]
    fn a_boattail_meets_73_steeper_than_where_the_rule_gives_drag_at_any_speed() {
        // The edge is where Niskanen's rule starts to give a boattail drag: γ = 3.
        assert!((SUBSONIC_BOATTAIL_RULE_RAD - (1.0_f64 / 6.0).atan()).abs() < 1e-16);
        let gamma = |angle_rad: f64| 1.0 / (2.0 * angle_rad.tan());
        let factor = |angle_rad: f64| {
            hpr_aero::drag::boattail_factor(gamma(angle_rad), 1.0, 0.0).unwrap_or(f64::NAN)
        };
        let edge = SUBSONIC_BOATTAIL_RULE_RAD;
        assert!(factor(edge * (1.0 + 1e-9)) > 0.0);
        assert_eq!(factor(edge * (1.0 - 1e-9)), 0.0);
        // A hair either side of it, at a walking pace and past Mach 1.
        assert_eq!(
            numbers(&[boattail(edge * (1.0 - 1e-12))], 0.3),
            Vec::<u32>::new()
        );
        assert_eq!(numbers(&[boattail(edge * (1.0 + 1e-12))], 0.3), [73]);
        assert_eq!(numbers(&[boattail(edge * (1.0 - 1e-12))], 0.9), [68]);
        assert_eq!(numbers(&[boattail(edge * (1.0 + 1e-12))], 0.9), [68, 73]);
        // A level transition or a flare never.
        assert_eq!(numbers(&[boattail(0.0)], 0.3), Vec::<u32>::new());
        assert_eq!(numbers(&[boattail(-0.3)], 0.3), Vec::<u32>::new());
        assert!(!KnownIssue::SubsonicBoattailDrag.is_stability());
        let warning = &issue_warnings([("tail", &boattail(0.3))], at(0.3))[0];
        let message = warning.message();
        assert!(message.contains("steeper than 9.5°"), "{message}");
        assert!(message.contains("below Mach 0.8, "), "{message}");
        assert!(!message.contains("This flight reaches"), "{message}");
        // Both sides: the rule reads high on some measured 16° boattails and low on 10° ones, whose
        // rows in the committed fixture (Compton, NASA TN D-6789) hold the message's range.
        assert!(message.contains(&format!("Where its drag reads high, {LOW}")));
        assert!(message.contains(&format!("Where it reads low, {HIGH}")));
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../validation/fixtures/aero/drag-vs-mach.json"
        ))
        .unwrap();
        let errors: Vec<f64> = fixture["boattails"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| {
                let number = |key: &str| row[key].as_f64().unwrap();
                (9.9..10.1).contains(&number("half_angle_deg")) && number("mach") <= 0.8
            })
            .map(|row| 100.0 * row["error"].as_f64().unwrap())
            .collect();
        let (lowest, highest) = errors
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), error| {
                (low.min(*error), high.max(*error))
            });
        assert!(errors.len() > 5, "{errors:?}");
        assert_eq!((lowest.floor(), highest.ceil()), (-92.0, -83.0));
        assert!(message.contains("on 10° ones 83% to 92% low"), "{message}");
    }

    /// #1572's message quotes how far the base behind a boattail reads high on NASA TN D-4821's
    /// six cones, held here to the pressures read off its Fig. 15 (printed pp. 38-39;
    /// `docs/research/boattail-base-relief-law.md` §2): base drag on the largest cross-section, HPR
    /// Sim's less the measured. Every one reads high.
    #[test]
    fn the_boattail_base_warning_holds_tn_d_4821s_cones() {
        // Base over fore diameter, and the base pressure coefficient at each Mach number.
        const MACH: [f64; 4] = [0.3, 0.4, 0.6, 0.8];
        let cones = [
            (0.895, [-0.102, -0.103, -0.105, -0.102]),
            (0.837, [-0.095, -0.098, -0.102, -0.099]),
            (0.825, [-0.081, -0.081, -0.081, -0.079]),
            (0.739, [-0.066, -0.065, -0.063, -0.061]),
            (0.652, [-0.006, 0.001, 0.012, 0.020]),
            (0.479, [0.022, 0.022, 0.026, 0.042]),
        ];
        let span = |columns: std::ops::Range<usize>| {
            let mut span = (f64::INFINITY, f64::NEG_INFINITY);
            for (ratio, pressures) in cones {
                let area: f64 = ratio * ratio;
                for column in columns.clone() {
                    let mach = MACH[column];
                    let base = hpr_aero::drag::base_drag_coefficient(mach).unwrap()
                        * hpr_aero::afterbody::boattail_base_pressure_ratio(mach, area).unwrap();
                    let high = area * (base + pressures[column]);
                    span = (span.0.min(high), span.1.max(high));
                }
            }
            // Outward, to a thousandth.
            ((span.0 * 1e3).floor() / 1e3, (span.1 * 1e3).ceil() / 1e3)
        };
        assert_eq!(span(0..2), (0.010, 0.040));
        assert_eq!(span(2..4), (0.024, 0.065));
        let message = message_at(KnownIssue::BoattailBaseDrag, 0.3);
        assert!(
            message.contains(
                "it read 0.010 to 0.040 high at Mach 0.3 to 0.4. At Mach 0.6 to 0.8 it read \
                 0.024 to 0.065 high."
            ),
            "{message}"
        );
    }

    /// The 54 mm test design with its fin set replaced by `sets`, each a count of fins and how
    /// far its root's trailing edge sits forward of the airframe's aft end, m. Root chords are
    /// 0.15 m.
    fn finned(sets: &[(u32, f64)]) -> Layout {
        use hpr_design::Position;
        let mut rocket = crate::testing::design("synthetic-54mm-three-fin");
        let airframe = &mut rocket.stages[0].components[1];
        let index = airframe
            .children
            .iter()
            .position(|child| child.id == "sustainer-fins")
            .unwrap_or_else(|| panic!("the test design has a fin set"));
        let original = airframe.children.remove(index);
        for (number, &(count, from_aft_m)) in sets.iter().enumerate() {
            let mut set = original.clone();
            set.id = format!("fins{number}");
            set.position = Some(Position::Bottom {
                aft_offset_m: -from_aft_m,
            });
            if let Part::FinSet(fins) = &mut set.part {
                fins.count = count;
            }
            airframe.children.push(set);
        }
        rocket.layout().unwrap_or_else(|error| panic!("{error}"))
    }

    fn station_numbers(layout: &Layout) -> Vec<(u32, Vec<String>)> {
        layout_stability_issue_warnings(layout, at(0.3))
            .into_iter()
            .map(|warning| (warning.number(), warning.parts))
            .collect()
    }

    /// [`station_numbers`]' warnings of issue `number` alone.
    fn numbered(layout: &Layout, number: u32) -> Vec<(u32, Vec<String>)> {
        station_numbers(layout)
            .into_iter()
            .filter(|(issue, _)| *issue == number)
            .collect()
    }

    #[test]
    fn fin_sets_sharing_a_station_meet_325_past_four_fins() {
        let both = vec![(325, vec!["fins0".to_owned(), "fins1".to_owned()])];
        // Three and three at one station, overlapping, and touching end to end.
        assert_eq!(station_numbers(&finned(&[(3, 0.0), (3, 0.0)])), both);
        assert_eq!(station_numbers(&finned(&[(3, 0.0), (3, 0.1)])), both);
        // Touching end to end, one is also behind the other: #730's as well.
        assert_eq!(
            station_numbers(&finned(&[(3, 0.0), (3, 0.15)])),
            [both[0].clone(), (730, both[0].1.clone())]
        );
        // A millimeter apart, never (one is then behind the other: #730's).
        assert!(numbered(&finned(&[(3, 0.0), (3, 0.151)]), 325).is_empty());
        // Four fins between them have no interference to miss: two and two, three and one.
        assert!(station_numbers(&finned(&[(2, 0.0), (2, 0.0)])).is_empty());
        assert!(station_numbers(&finned(&[(3, 0.0), (1, 0.0)])).is_empty());
        // Five fins, three and two: both listed.
        assert_eq!(station_numbers(&finned(&[(3, 0.0), (2, 0.0)])), both);
        // One set of six alone is counted as six already.
        assert!(station_numbers(&finned(&[(6, 0.0)])).is_empty());
        // A third set apart is not listed.
        assert_eq!(
            numbered(&finned(&[(3, 0.0), (3, 0.0), (3, 0.5)]), 325),
            both
        );
        assert!(KnownIssue::FinSetsAtOneStation.is_stability());
        let warning = &layout_stability_issue_warnings(&finned(&[(3, 0.0), (3, 0.0)]), at(0.3))[0];
        let message = warning.message();
        assert!(message.contains("issue #325"), "{message}");
        assert!(message.contains("more than 4 fins"), "{message}");
        assert!(!message.contains("This flight reaches"), "{message}");
        // No top Mach number, no flight: nothing.
        assert!(layout_stability_issue_warnings(&finned(&[(3, 0.0), (3, 0.0)]), None).is_empty());
        // Nor among the drag warnings.
        assert!(
            !layout_issue_warnings(&finned(&[(3, 0.0), (3, 0.0)]), at(0.3))
                .iter()
                .any(|warning| warning.number() == 325)
        );
    }

    /// The 54 mm test design with its nose's shoulder `length_m` long, capped or not, laid out.
    /// The body tube behind it is 0.9 m long; its forward centering ring's fore face sits 0.61365
    /// m into it, and its motor mount, 20 mm in radius, inside the shoulder's 25.5 mm bore, from
    /// 0.6 m to its end. The rest inside it is packed.
    fn nose_shouldered(length_m: f64, capped: bool) -> Layout {
        nose_shouldered_in(length_m, capped, false)
    }

    /// As [`nose_shouldered`], with `bare` taking out every part inside the 0.9 m tube.
    fn nose_shouldered_in(length_m: f64, capped: bool, bare: bool) -> Layout {
        let mut rocket = crate::testing::design("synthetic-54mm-three-fin");
        if bare {
            rocket.stages[0].components[1]
                .children
                .retain(|child| child.part.is_external());
        }
        let Part::NoseCone(nose) = &mut rocket.stages[0].components[0].part else {
            panic!("the test design starts with a nose cone");
        };
        let shoulder = nose
            .shoulder
            .as_mut()
            .unwrap_or_else(|| panic!("the test design's nose has a shoulder"));
        shoulder.length_m = length_m;
        shoulder.capped = capped;
        rocket.layout().unwrap_or_else(|error| panic!("{error}"))
    }

    /// The two-stage test design with its interstage's fore shoulder, which reaches forward into
    /// the 0.8 m sustainer tube, `length_m` long. Its aft centering ring spans 0.78865 to 0.795 m
    /// into the tube; with `bare`, every part inside the tube is taken out.
    fn interstage_shouldered(length_m: f64, bare: bool) -> Layout {
        let mut rocket = crate::testing::design("synthetic-two-stage-75mm-54mm");
        if bare {
            rocket.stages[0].components[1]
                .children
                .retain(|child| child.part.is_external());
        }
        let Part::Transition(interstage) = &mut rocket.stages[1].components[0].part else {
            panic!("the booster starts with a transition");
        };
        let shoulder = interstage
            .fore_shoulder
            .as_mut()
            .unwrap_or_else(|| panic!("the interstage has a fore shoulder"));
        shoulder.length_m = length_m;
        rocket.layout().unwrap_or_else(|error| panic!("{error}"))
    }

    fn shoulder_numbers(layout: &Layout) -> Vec<(u32, Vec<String>)> {
        shoulder_issue_warnings(layout, at(0.3))
            .into_iter()
            .map(|warning| (warning.number(), warning.parts))
            .collect()
    }

    /// Issue #1777: a shoulder that runs past the end of the body part it fits into, through the
    /// wall of a rigid part inside it, or across one with its cap meets it, at any speed; one a
    /// millimeter short of each doesn't. A packed part, or a tube inside its bore, doesn't count.
    /// Both an aft shoulder (a nose's) and a fore one (an interstage's) are checked, and a NaN
    /// length counts. Its message says which way the margin can lean and gives no top speed.
    #[test]
    fn a_shoulder_out_of_place_meets_1777() {
        let nose = vec![(1777, vec!["nose".to_owned()])];
        // As drawn, the 60 mm capped shoulder overlaps only the packed altimeter.
        assert!(shoulder_numbers(&nose_shouldered(0.06, true)).is_empty());
        // Open, it passes the motor mount, inside its bore, and stops short of the ring.
        assert!(shoulder_numbers(&nose_shouldered(0.613, false)).is_empty());
        assert_eq!(shoulder_numbers(&nose_shouldered(0.614, false)), nose);
        // With a 0.4 mm wall its bore is 26.6 mm, and the 27 mm ring is within the 0.8 mm a fit
        // allows at that size, so it fits.
        let mut thin = nose_shouldered(0.614, false);
        if let Part::NoseCone(cone) = &mut thin.components[0].part
            && let Some(shoulder) = &mut cone.shoulder
        {
            shoulder.thickness_m = 0.0004;
        }
        assert!(shoulder_numbers(&thin).is_empty());
        // Capped, its cap meets the motor mount's fore end, then crosses it.
        assert!(shoulder_numbers(&nose_shouldered(0.6, true)).is_empty());
        assert_eq!(shoulder_numbers(&nose_shouldered(0.601, true)), nose);
        // Past the tube's aft end, whatever is inside: with nothing inside, only there.
        assert_eq!(shoulder_numbers(&nose_shouldered(0.901, false)), nose);
        assert!(shoulder_numbers(&nose_shouldered_in(0.9, false, true)).is_empty());
        assert_eq!(
            shoulder_numbers(&nose_shouldered_in(0.901, false, true)),
            nose
        );
        // With the motor mount cut to 5 mm, 0.6 to 0.605 m into the tube, a cap inside its span
        // crosses it, and one past its aft end clears it, short of the ring at 0.61365 m.
        let short_mount = |length_m: f64| {
            let mut layout = nose_shouldered(length_m, true);
            for part in &mut layout.components {
                if part.id == "sustainer-motor-mount" {
                    part.length_m = 0.005;
                }
            }
            layout
        };
        assert_eq!(shoulder_numbers(&short_mount(0.604)), nose);
        assert!(shoulder_numbers(&short_mount(0.61)).is_empty());
        // A NaN length, which no design lays out, set on the laid-out part.
        let mut broken = nose_shouldered(0.06, true);
        if let Part::NoseCone(nose) = &mut broken.components[0].part
            && let Some(shoulder) = &mut nose.shoulder
        {
            shoulder.length_m = f64::NAN;
        }
        assert_eq!(shoulder_numbers(&broken), nose);

        // A fore shoulder: the interstage's, into the sustainer's aft end, short of its aft ring
        // and through it, as the test design draws it, 50 mm long.
        let interstage = vec![(1777, vec!["interstage".to_owned()])];
        assert!(shoulder_numbers(&interstage_shouldered(0.005, false)).is_empty());
        assert_eq!(
            shoulder_numbers(&interstage_shouldered(0.006, false)),
            interstage
        );
        assert_eq!(
            shoulder_numbers(&interstage_shouldered(0.05, false)),
            interstage
        );
        // With nothing inside, only past the tube's fore end.
        assert!(shoulder_numbers(&interstage_shouldered(0.8, true)).is_empty());
        assert_eq!(
            shoulder_numbers(&interstage_shouldered(0.801, true)),
            interstage
        );

        assert!(KnownIssue::ShoulderOutOfPlace.is_stability());
        assert!(!KnownIssue::ShoulderOutOfPlace.has_mach_condition());
        let warning = &shoulder_issue_warnings(&nose_shouldered(0.901, false), at(0.3))[0];
        let message = warning.message();
        assert!(
            message.starts_with("issue #1777: a shoulder runs past"),
            "{message}"
        );
        assert!(message.contains("may read high or low"), "{message}");
        assert!(!message.contains("This flight reaches"), "{message}");
        // No top Mach number, no flight: nothing.
        assert!(shoulder_issue_warnings(&nose_shouldered(0.901, false), None).is_empty());
    }

    /// Issue #1201: a design with no rail button or launch lug meets it, naming no part; the same
    /// design with its buttons doesn't. A flight that never leaves the rail, or has no top Mach
    /// number, meets it nowhere. Its message says the exit is taken at the aft end, so the speed is
    /// an upper bound that reads high, at any speed.
    #[test]
    fn a_design_with_no_guides_meets_1201() {
        let guides = |rocket: &hpr_design::Rocket| {
            let assembly = rocket
                .assemble("i175")
                .unwrap_or_else(|error| panic!("{error}"));
            Guides::of(&assembly)
        };
        let mut rocket = crate::testing::design("synthetic-54mm-three-fin");
        assert!(rail_issue_warnings(&guides(&rocket), true, at(0.3)).is_empty());
        rocket.stages[0].components[1]
            .children
            .retain(|child| !matches!(child.part, Part::RailButton(_)));
        let bare = guides(&rocket);
        assert_eq!(bare.last_guide_station_m, None);
        let warnings = rail_issue_warnings(&bare, true, at(0.3));
        let [warning] = &warnings[..] else {
            panic!("{warnings:?}");
        };
        assert_eq!((warning.number(), warning.parts.len()), (1201, 0));
        assert!(rail_issue_warnings(&bare, false, at(0.3)).is_empty());
        assert!(rail_issue_warnings(&bare, true, None).is_empty());

        assert_eq!(KnownIssue::NoRailGuides.kind(), IssueKind::Flight);
        assert!(!KnownIssue::NoRailGuides.has_mach_condition());
        let message = rail_issue_warnings(&bare, true, at(2.5))[0].message();
        assert!(
            message.starts_with("issue #1201: the design has no rail button or launch lug"),
            "{message}"
        );
        assert!(
            message.contains("aft end passes the rail's top"),
            "{message}"
        );
        assert!(message.contains("upper bound and reads high"), "{message}");
        assert!(
            message.contains("while it still speeds up on the rail")
                && message.contains("flatters (#2114)"),
            "{message}"
        );
        assert!(!message.contains("This flight reaches"), "{message}");
    }

    /// Issue #730: every pair of fin or tube fin sets on one body meets it, each listed, at any
    /// speed and whatever their fin counts, but two fin sets on one stage whose roots overlap by
    /// more than a touch (side by side, #325's). So touching sets, sets on two stages and a tube fin
    /// set beside another meet it, which "one behind another" alone would not say. A two-stage
    /// stack's booster fins behind its sustainer's meet it. Two and two fin sets side by side on
    /// one stage meet neither #730 nor #325.
    /// Its message gives the measured slopes and the center of pressure's move, and no top speed.
    #[test]
    fn a_fin_set_behind_another_meets_730_a_hair_apart() {
        let both = vec![(730, vec!["fins0".to_owned(), "fins1".to_owned()])];
        // Overlapping by more than a touch, on one stage: side by side, never, at any count.
        assert!(station_numbers(&finned(&[(2, 0.0), (2, 0.149)])).is_empty());
        assert!(numbered(&finned(&[(3, 0.0), (3, 0.1)]), 730).is_empty());
        assert!(numbered(&finned(&[(3, 0.0), (3, 0.0)]), 730).is_empty());
        // Touching end to end: both, with two and two fins (too few for #325) and with one fin.
        assert_eq!(station_numbers(&finned(&[(2, 0.0), (2, 0.15)])), both);
        assert_eq!(station_numbers(&finned(&[(1, 0.0), (1, 0.15)])), both);
        // A touch that computes as overlapping by a rounding error, as sets placed from different
        // ends can, is still a touch: both. Past FIN_SETS_TOUCH_M they sit side by side: neither.
        let nudged = |overlap_m: f64| {
            let mut layout = finned(&[(2, 0.0), (2, 0.15)]);
            let fins = |layout: &Layout, id: &str| {
                (layout.components.iter())
                    .position(|component| component.id == id)
                    .unwrap_or_else(|| panic!("no {id}"))
            };
            let (aft, fore) = (fins(&layout, "fins0"), fins(&layout, "fins1"));
            let fore_aft_m = layout.components[aft].fore_station_m;
            let length_m = layout.components[fore].length_m;
            layout.components[fore].fore_station_m = fore_aft_m - length_m + overlap_m;
            layout
        };
        assert_eq!(station_numbers(&nudged(1e-12)), both);
        assert_eq!(station_numbers(&nudged(0.5 * FIN_SETS_TOUCH_M)), both);
        assert!(station_numbers(&nudged(2.0 * FIN_SETS_TOUCH_M)).is_empty());
        // A millimeter apart and more: both, with three and three, the whole list.
        assert_eq!(station_numbers(&finned(&[(2, 0.0), (2, 0.151)])), both);
        assert_eq!(station_numbers(&finned(&[(3, 0.0), (3, 0.151)])), both);
        assert_eq!(station_numbers(&finned(&[(3, 0.0), (3, 0.5)])), both);
        // One set alone, never.
        assert!(station_numbers(&finned(&[(3, 0.0)])).is_empty());
        // A set on a pod set, behind or beside the airframe's, never: the measurement is of sets
        // in line on one body. Both sets on that one pod set are in line again.
        let mut podded = finned(&[(3, 0.0), (3, 0.5)]);
        let mut pod_set = podded.components[0].clone();
        pod_set.id = "pods".to_owned();
        pod_set.parent = None;
        pod_set.part = Part::PodSet(hpr_design::PodSet {
            count: 2,
            radial_offset_m: 0.05,
            angle_rad: 0.3,
        });
        podded.components.push(pod_set);
        let pods = podded.components.len() - 1;
        let at_id = |layout: &Layout, id: &str| {
            layout
                .components
                .iter()
                .position(|component| component.id == id)
                .unwrap_or_else(|| panic!("no {id}"))
        };
        let fins1 = at_id(&podded, "fins1");
        podded.components[fins1].parent = Some(pods);
        assert!(numbered(&podded, 730).is_empty());
        let fins0 = at_id(&podded, "fins0");
        podded.components[fins0].parent = Some(pods);
        assert_eq!(numbered(&podded, 730), both);
        // Each on a pod set of its own, never: two pod sets are two bodies.
        let mut other_pods = podded.components[pods].clone();
        other_pods.id = "other-pods".to_owned();
        podded.components.push(other_pods);
        let other = podded.components.len() - 1;
        podded.components[fins0].parent = Some(other);
        assert!(numbered(&podded, 730).is_empty());
        // A NaN station counts, the cautious side.
        let mut broken = finned(&[(3, 0.0), (3, 0.0)]);
        let fins0 = at_id(&broken, "fins0");
        broken.components[fins0].fore_station_m = f64::NAN;
        assert_eq!(numbered(&broken, 730), both);
        // Side by side but on two stages, as a sustainer's fins hanging past its aft end beside
        // the booster's: both, though #325 counts one stage only.
        let mut staged = finned(&[(3, 0.0), (3, 0.0)]);
        let fins1 = at_id(&staged, "fins1");
        staged.components[fins1].stage = 1;
        assert_eq!(station_numbers(&staged), both);
        // A tube fin set beside a fin set, or a millimeter behind it: both, though #325 counts
        // fin sets only.
        for from_aft_m in [0.0, 0.151] {
            let mut tubed = finned(&[(2, 0.0), (2, from_aft_m)]);
            let fins1 = at_id(&tubed, "fins1");
            tubed.components[fins1].part = Part::TubeFinSet(hpr_design::TubeFinSet {
                count: 6,
                length_m: 0.15,
                outer_radius_m: 0.01,
                thickness_m: 0.001,
                base_angle_rad: 0.0,
                material: wood(),
            });
            assert_eq!(numbered(&tubed, 730), both, "{from_aft_m}");
        }
        // Two sets at one station and a third behind them: all three are in line with another.
        assert_eq!(
            numbered(&finned(&[(3, 0.0), (3, 0.0), (3, 0.5)]), 730),
            [(
                730,
                vec!["fins0".to_owned(), "fins1".to_owned(), "fins2".to_owned()]
            )]
        );
        // A two-stage stack: the booster's fins behind the sustainer's.
        let stack = crate::testing::design("synthetic-two-stage-75mm-54mm")
            .layout()
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            numbered(&stack, 730),
            [(
                730,
                vec!["sustainer-fins".to_owned(), "booster-fins".to_owned()]
            )]
        );
        // The sustainer alone has one fin set.
        let mut sustainer = crate::testing::design("synthetic-two-stage-75mm-54mm");
        sustainer.stages.truncate(1);
        let alone = sustainer.layout().unwrap_or_else(|error| panic!("{error}"));
        assert!(numbered(&alone, 730).is_empty());
        // At any speed; no top Mach number, no flight: nothing.
        for mach in [0.05, 3.0, f64::NAN] {
            assert!(
                layout_stability_issue_warnings(&finned(&[(3, 0.0), (3, 0.5)]), at(mach))
                    .iter()
                    .any(|warning| warning.number() == 730)
            );
        }
        assert!(layout_stability_issue_warnings(&finned(&[(3, 0.0), (3, 0.5)]), None).is_empty());
        // Nor among the drag warnings.
        assert!(
            !layout_issue_warnings(&finned(&[(3, 0.0), (3, 0.5)]), at(0.3))
                .iter()
                .any(|warning| warning.number() == 730)
        );
        assert!(KnownIssue::FinSetBehindAnother.is_stability());
        assert!(!KnownIssue::FinSetBehindAnother.has_mach_condition());
        let warning = &layout_stability_issue_warnings(&finned(&[(3, 0.0), (3, 0.5)]), at(0.3))[0];
        let message = warning.message();
        assert_eq!(
            message,
            "issue #730: a fin set behind another, as a booster's behind a sustainer's, takes its \
             normal force as if alone, though it flies in the other's downwash. On a two-stage \
             tunnel model at low speed, summing so gave the rocket a normal-force slope of 36.6 \
             per radian against 14.8 to 19.2 measured. On the model's fin \
             stations, that puts the center of pressure 1.0 to 2.0 calibers forward of the \
             summed one. So the margin may read high by as much or more \
             (https://github.com/nrdptel/fusionspace-eridanus/issues/730)"
        );
        // A record names it so.
        assert_eq!(
            serde_json::to_string(&KnownIssue::FinSetBehindAnother).unwrap(),
            "\"fin_set_behind_another\""
        );
    }

    /// The fin sets past their body's end on one vehicle's layout, as #1020's number and parts.
    fn past_end(layout: &Layout) -> Vec<(u32, Vec<String>)> {
        let ids = fin_sets_past_the_body_end(layout);
        if ids.is_empty() {
            Vec::new()
        } else {
            vec![(1020, ids)]
        }
    }

    /// The layout's model.
    fn aero_of(layout: &Layout) -> AeroModel {
        AeroModel::new(layout).unwrap_or_else(|error| panic!("{error}"))
    }

    /// #1020's warning on vehicles flying to `top` each, the flight to `flight`.
    fn carryover(
        layouts: &[&Layout],
        top: Option<Peak>,
        flight: Option<Peak>,
    ) -> Vec<(u32, Vec<String>)> {
        let models: Vec<AeroModel> = layouts.iter().map(|layout| aero_of(layout)).collect();
        let vehicles: Vec<_> = layouts
            .iter()
            .zip(&models)
            .map(|(layout, aero)| (*layout, aero, top))
            .collect();
        numbers_and_parts(&fin_carryover_issue_warnings(&vehicles, flight))
    }

    /// Issue #1020: a fin set whose root runs past the aft end of the body tube it sits on, by
    /// more than a micrometer, at any speed, even with a part behind the tube; one flush with the
    /// end or forward of it never, nor a tube fin set past it.
    #[test]
    fn a_fin_set_past_the_body_end_meets_1020_at_any_speed() {
        let first = vec![(1020, vec!["fins0".to_owned()])];
        // A millimeter past the airframe's aft end, and just past the micrometer.
        assert_eq!(past_end(&finned(&[(3, -0.001)])), first);
        assert_eq!(
            past_end(&finned(&[(3, -2.0 * FINS_PAST_BODY_END_M)])),
            first
        );
        // Flush with the end, inside the micrometer, and forward of the end: none.
        for from_aft_m in [0.0, -0.5 * FINS_PAST_BODY_END_M, 0.005, 0.5] {
            assert!(
                past_end(&finned(&[(3, from_aft_m)])).is_empty(),
                "{from_aft_m}"
            );
        }
        // Of two sets, the one past the end alone.
        assert_eq!(
            past_end(&finned(&[(3, 0.3), (3, -0.01)])),
            [(1020, vec!["fins1".to_owned()])]
        );
        // A NaN station counts, the fins' or the body's.
        let mut broken = finned(&[(3, 0.005)]);
        let index = component_index(&broken, "fins0");
        broken.components[index].fore_station_m = f64::NAN;
        assert_eq!(past_end(&broken), first);
        let mut broken = finned(&[(3, 0.005)]);
        let index = component_index(&broken, "sustainer-airframe");
        broken.components[index].length_m = f64::NAN;
        assert_eq!(past_end(&broken), first);
        // Past its own tube with a transition behind it that starts at almost no radius, as
        // OpenRocket's Base drag hack example's fins stand: it counts, though the stage's body
        // runs on aft of the fins.
        let mut hack = crate::testing::design("synthetic-54mm-three-fin");
        for child in &mut hack.stages[0].components[1].children {
            if matches!(child.part, Part::FinSet(_)) {
                child.position = Some(hpr_design::Position::Bottom { aft_offset_m: 0.02 });
            }
        }
        let mut tail = hack.stages[0].components[1].clone();
        tail.id = "hack".to_owned();
        tail.children = Vec::new();
        tail.auto = Vec::new();
        tail.part = Part::Transition(Transition {
            shape: NoseShape::Conical {},
            clipped: false,
            length_m: 0.25,
            fore_radius_m: 1.5e-5,
            aft_radius_m: 0.02815,
            wall: Wall::Filled {},
            fore_shoulder: None,
            aft_shoulder: None,
            material: wood(),
        });
        hack.stages[0].components.push(tail);
        let hack = hack.layout().unwrap_or_else(|error| panic!("{error}"));
        let tube = &hack.components[component_index(&hack, "sustainer-airframe")];
        let tail = &hack.components[component_index(&hack, "hack")];
        assert!(tail.fore_station_m + tail.length_m > tube.fore_station_m + tube.length_m + 0.2);
        assert_eq!(past_end(&hack), [(1020, vec!["sustainer-fins".to_owned()])]);
        // A tube as wide behind the fins' tube backs the root as far as it runs, as on
        // OpenRocket's Pods--powered example, whose strakes run a quarter millimeter onto the
        // next tube: none. One too short, narrower, a boattail, one a millimeter aft of the end
        // or one of NaN radius doesn't back it.
        let behind = |overhang_m: f64, parts: Vec<Part>, edit: &dyn Fn(&mut Layout)| {
            let mut rocket = crate::testing::design("synthetic-54mm-three-fin");
            for child in &mut rocket.stages[0].components[1].children {
                if matches!(child.part, Part::FinSet(_)) {
                    child.position = Some(hpr_design::Position::Bottom {
                        aft_offset_m: overhang_m,
                    });
                }
            }
            for (k, part) in parts.into_iter().enumerate() {
                let mut next = rocket.stages[0].components[1].clone();
                next.id = format!("behind{k}");
                next.children = Vec::new();
                next.auto = Vec::new();
                next.part = part;
                rocket.stages[0].components.push(next);
            }
            let mut layout = rocket.layout().unwrap_or_else(|error| panic!("{error}"));
            edit(&mut layout);
            past_end(&layout)
        };
        let tube = |length_m: f64, radius_m: f64| {
            let Part::BodyTube(mut body) = buttonless().stages[0].components[1].part.clone() else {
                unreachable!("the synthetic design's airframe is a tube")
            };
            body.length_m = length_m;
            body.outer_radius_m = radius_m;
            Part::BodyTube(body)
        };
        let sustainer = || vec![(1020, vec!["sustainer-fins".to_owned()])];
        let none = |layout: &mut Layout| {
            let _ = layout;
        };
        assert!(behind(0.000_254, vec![tube(0.1, 0.02815)], &none).is_empty());
        assert!(behind(0.02, vec![tube(0.01, 0.02815), tube(0.1, 0.03)], &none).is_empty());
        assert_eq!(behind(0.02, vec![tube(0.01, 0.02815)], &none), sustainer());
        assert_eq!(behind(0.02, vec![tube(0.1, 0.02)], &none), sustainer());
        assert_eq!(behind(0.02, vec![transition_at(-10.0)], &none), sustainer());
        let gap = |layout: &mut Layout| {
            let index = component_index(layout, "behind0");
            layout.components[index].fore_station_m += 0.001;
        };
        assert_eq!(behind(0.0005, vec![tube(0.1, 0.02815)], &gap), sustainer());
        let unknown = |layout: &mut Layout| {
            let index = component_index(layout, "behind0");
            if let Part::BodyTube(body) = &mut layout.components[index].part {
                body.outer_radius_m = f64::NAN;
            }
        };
        assert_eq!(
            behind(0.02, vec![tube(0.1, 0.02815)], &unknown),
            sustainer()
        );
        // A set with no parent counts, as a broken station does.
        let mut orphan = finned(&[(3, 0.005)]);
        let index = component_index(&orphan, "fins0");
        orphan.components[index].parent = None;
        assert_eq!(past_end(&orphan), first);
        // A tube fin set past the end isn't counted: #679 warns of it.
        let mut tubed = finned(&[(3, -0.01)]);
        let index = component_index(&tubed, "fins0");
        tubed.components[index].part = tubes();
        assert!(past_end(&tubed).is_empty());
        // At any speed, the vehicle's or the flight's, its center of pressure well ahead; no top
        // Mach number for the flight: nothing.
        let past = finned(&[(3, -0.001)]);
        let flush = finned(&[(3, 0.0)]);
        for mach in [0.05, 3.0, f64::NAN] {
            assert_eq!(carryover(&[&past], at(mach), at(mach)), first, "{mach}");
            assert_eq!(carryover(&[&past], None, at(mach)), first, "{mach}");
            assert!(
                carryover(&[&flush], at(mach), at(mach)).is_empty(),
                "{mach}"
            );
        }
        assert!(carryover(&[&past], at(0.3), None).is_empty());
        // Each vehicle's own: the stack's layout alone holds no other warning of it, nor do the
        // drag warnings.
        assert!(numbered(&past, 1020).is_empty());
        assert!(
            !layout_issue_warnings(&past, at(0.3))
                .iter()
                .any(|warning| warning.number() == 1020)
        );
    }

    /// #1020 is each vehicle's: a sustainer's fins hanging a quarter millimeter past its end onto
    /// the booster's tube, as OpenRocket's Pods--powered example's strakes do, rest on body while
    /// the stack flies, and stand past it once the booster drops.
    #[test]
    fn a_sustainers_fins_past_its_end_meet_1020_once_it_flies_alone() {
        let mut sustainer = crate::testing::design("synthetic-54mm-three-fin");
        for child in &mut sustainer.stages[0].components[1].children {
            if matches!(child.part, Part::FinSet(_)) {
                child.position = Some(hpr_design::Position::Bottom {
                    aft_offset_m: 0.000_254,
                });
            }
        }
        let mut stacked = sustainer.clone();
        let mut tube = stacked.stages[0].components[1].clone();
        tube.id = "booster-tube".to_owned();
        tube.children = Vec::new();
        tube.auto = Vec::new();
        let mut stage = stacked.stages[0].clone();
        stage.id = "booster".to_owned();
        stage.components = vec![tube];
        stacked.stages.push(stage);
        let stack = stacked.layout().unwrap_or_else(|error| panic!("{error}"));
        let alone = sustainer.layout().unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(stack.stages.len(), 2);
        let warned = |layouts: &[&Layout]| carryover(layouts, at(0.3), at(0.3));
        let fins = vec![(1020, vec!["sustainer-fins".to_owned()])];
        assert!(warned(&[&stack]).is_empty());
        assert_eq!(warned(&[&stack, &alone]), fins);
        assert_eq!(warned(&[&alone, &alone]), fins);
        assert!(warned(&[]).is_empty());
    }

    /// Issue #1020 by the center of pressure: a fin set ahead of it, the forward of two sets on
    /// one body or the fins ahead of a widening tail, meets it at any speed the vehicle reaches;
    /// one set at the end of a plain body, its center of pressure well ahead, never.
    #[test]
    fn a_fin_set_ahead_of_the_center_of_pressure_meets_1020() {
        let one = finned(&[(3, 0.005)]);
        let two = finned(&[(3, 0.3), (3, 0.005)]);
        for mach in [0.0, 0.3, 1.1, 2.5, f64::NAN] {
            assert!(carryover(&[&one], at(mach), at(mach)).is_empty(), "{mach}");
            assert_eq!(
                carryover(&[&two], at(mach), at(mach)),
                [(1020, vec!["fins0".to_owned()])],
                "{mach}"
            );
        }
        // Read where the rule reads it: the forward set's own center of pressure lies ahead of
        // the rocket's, the aft set's leading edge behind it.
        let aero = aero_of(&two);
        let cp_m = aero
            .normal_force(&hpr_aero::Flow::new(0.3, 0.0, 0.0))
            .unwrap()
            .cp_station_m
            .unwrap();
        let [fore, aft] = aero.fin_sets() else {
            panic!("two fin sets")
        };
        assert!(fore.cp_station_m(0.3).unwrap() < cp_m, "{cp_m}");
        assert!(aft.fore_station_m > cp_m, "{cp_m}");
        // A tail that widens behind the fins, as the Base drag hack's, carries lift aft of them.
        let mut tailed = crate::testing::design("synthetic-54mm-three-fin");
        let mut tail = tailed.stages[0].components[1].clone();
        tail.id = "tail".to_owned();
        tail.children = Vec::new();
        tail.auto = Vec::new();
        tail.part = Part::Transition(Transition {
            shape: NoseShape::Conical {},
            clipped: false,
            length_m: 0.25,
            fore_radius_m: 1.5e-5,
            aft_radius_m: 0.07,
            wall: Wall::Filled {},
            fore_shoulder: None,
            aft_shoulder: None,
            material: wood(),
        });
        tailed.stages[0].components.push(tail);
        let tailed = tailed.layout().unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            carryover(&[&tailed], at(0.3), at(0.3)),
            [(1020, vec!["sustainer-fins".to_owned()])]
        );
        // Named once over the vehicles that meet it.
        assert_eq!(
            carryover(&[&two, &one, &two], at(0.3), at(0.3)),
            [(1020, vec!["fins0".to_owned()])]
        );
        // In the layout's order, whichever rule finds a set first: the aft set past the body's
        // end, the fore set ahead of the center of pressure.
        let both = finned(&[(3, -0.01), (3, 0.3)]);
        assert_eq!(
            fin_sets_ahead_of_the_cp(&both, &aero_of(&both), 0.3),
            ["fins1".to_owned()]
        );
        assert_eq!(past_end(&both), [(1020, vec!["fins0".to_owned()])]);
        assert_eq!(
            carryover(&[&both], at(0.3), at(0.3)),
            [(1020, vec!["fins0".to_owned(), "fins1".to_owned()])]
        );
        // A root chord the layout doesn't hold counts: the plain set, read on a layout whose
        // part of that id is no flat fin set, is named.
        let mut lost = one.clone();
        let index = component_index(&lost, "fins0");
        lost.components[index].part = tubes();
        assert_eq!(
            fin_sets_ahead_of_the_cp(&lost, &aero_of(&one), 0.3),
            ["fins0".to_owned()]
        );
        assert!(fin_sets_ahead_of_the_cp(&one, &aero_of(&one), 0.3).is_empty());
    }

    /// A long, low strake whose root's leading edge sits just ahead of the center of pressure
    /// meets #1020. NACA Report 1307's Chart 16(c) (p. 68) puts the carryover of an untapered,
    /// unswept fin of aspect ratio 0.13 about 0.03 of its chord behind the leading edge, so with
    /// the center of pressure 0.05 of the chord behind it the carryover acts ahead of it and moves
    /// it forward. Taken a tenth of a chord back, it read as behind.
    #[test]
    fn a_strake_just_ahead_of_the_center_of_pressure_meets_1020() {
        const CHORD_M: f64 = 0.3;
        let straked = |from_aft_m: f64| {
            let mut layout_of = finned(&[(4, from_aft_m), (3, 0.005)]);
            let index = component_index(&layout_of, "fins0");
            // The rule reads the root chord as the component's length.
            layout_of.components[index].length_m = CHORD_M;
            let Part::FinSet(set) = &mut layout_of.components[index].part else {
                panic!("a flat fin set")
            };
            set.planform = FinPlanform::Trapezoidal {
                root_chord_m: CHORD_M,
                tip_chord_m: CHORD_M,
                span_m: 0.02,
                sweep_m: 0.0,
            };
            layout_of
        };
        // The set's own lift moves the center of pressure, so its place is found by bisection.
        let behind_chords = |from_aft_m: f64| {
            let aero = aero_of(&straked(from_aft_m));
            let cp_m = aero
                .normal_force(&hpr_aero::Flow::new(0.3, 0.0, 0.0))
                .unwrap()
                .cp_station_m
                .unwrap();
            let set = aero
                .fin_sets()
                .iter()
                .find(|set| set.id == "fins0")
                .unwrap();
            (cp_m - set.fore_station_m) / CHORD_M
        };
        let (mut near, mut far) = (0.0, 0.6);
        assert!(behind_chords(near) < 0.05 && behind_chords(far) > 0.05);
        for _ in 0..40 {
            let middle = 0.5 * (near + far);
            if behind_chords(middle) < 0.05 {
                near = middle;
            } else {
                far = middle;
            }
        }
        assert!((behind_chords(far) - 0.05).abs() < 1e-6);
        let strake = straked(far);
        assert_eq!(
            fin_sets_ahead_of_the_cp(&strake, &aero_of(&strake), 0.3),
            ["fins0".to_owned()]
        );
        // Its leading edge behind the center of pressure, all its lift acts aft of it.
        let behind = straked(far - 0.1 * CHORD_M);
        assert!(behind_chords(far - 0.1 * CHORD_M) < 0.0);
        assert!(fin_sets_ahead_of_the_cp(&behind, &aero_of(&behind), 0.3).is_empty());
    }

    /// #1020's message gives the side the margin errs on where the center of pressure lies aft
    /// of the carryover, the note's figures as a sample, and the flight's top speed.
    #[test]
    fn a_fin_set_ahead_of_the_center_of_pressure_reads_the_margin_high() {
        assert!(KnownIssue::FinBodyCarryover.is_stability());
        assert!(KnownIssue::FinBodyCarryover.has_mach_condition());
        let past = finned(&[(3, -0.001)]);
        let aero = aero_of(&past);
        let [warning] = &fin_carryover_issue_warnings(&[(&past, &aero, at(1.4))], at(1.4))[..]
        else {
            panic!("fins past the end meet #1020")
        };
        assert_eq!(
            warning.message(),
            "issue #1020: HPR Sim takes a fin set's lift with none carried over onto the body. On \
             39 of the 42 configurations of OpenRocket's examples checked, that reads the margin \
             low, the safe side. Lift behind the fins, or fins large against the body, can put the \
             rocket's center of pressure aft of where a fin set's carryover acts. Adding the \
             carryover then moves it forward. OpenRocket's Base drag hack example has a tail that \
             widens behind its fins. There, acting at the fins' center of pressure, it lowers the \
             margin 0.015 calibers; acting a quarter of the way back along their root chord, \
             0.054. That is this project's own arithmetic on one example, a sample and not a \
             bound. A fin set whose root runs past its body's end, as that example's do, warns \
             too. So the margin may read high. This flight reaches Mach 1.40 at 2.5 s \
             (https://github.com/nrdptel/fusionspace-eridanus/issues/1020)"
        );
        assert_eq!(
            serde_json::to_string(&KnownIssue::FinBodyCarryover).unwrap(),
            "\"fin_body_carryover\""
        );
    }

    /// A set of six tubes the size of OpenRocket's *Tube fin rocket*'s.
    fn tubes() -> Part {
        Part::TubeFinSet(hpr_design::TubeFinSet {
            count: 6,
            length_m: 0.0762,
            outer_radius_m: 0.012_395,
            thickness_m: 0.000_33,
            base_angle_rad: 0.0,
            material: wood(),
        })
    }

    /// The index of component `id` in `layout`.
    fn component_index(layout: &Layout, id: &str) -> usize {
        layout
            .components
            .iter()
            .position(|component| component.id == id)
            .unwrap_or_else(|| panic!("no {id}"))
    }

    /// Issues #228 (drag) and #679 (normal force and center of pressure): every tube fin set, at
    /// any speed, listed by id; a flat fin set never meets either, and a flight with no top Mach
    /// number meets neither.
    #[test]
    fn a_tube_fin_set_meets_228_and_679_at_any_speed_a_fin_set_never() {
        let tubes = tubes();
        let flat = fins(FinCrossSection::Square);
        for mach in [0.05, 0.79, 3.0, f64::NAN] {
            let drag: Vec<(u32, Vec<String>)> = issue_warnings(
                [("nose", &nose(NoseShape::Conical {})), ("tubes", &tubes)],
                at(mach),
            )
            .into_iter()
            .filter(|warning| warning.number() == 228)
            .map(|warning| (warning.number(), warning.parts))
            .collect();
            assert_eq!(drag, [(228, vec!["tubes".to_owned()])], "{mach}");
            assert!(
                !numbers(std::slice::from_ref(&flat), mach).contains(&228),
                "{mach}"
            );
        }
        assert!(issue_warnings([("tubes", &tubes)], None).is_empty());
        // Every tube fin set is listed, and a flat set beside them isn't.
        let mut layout = finned(&[(3, 0.0), (3, 0.3), (4, 0.6)]);
        for id in ["fins0", "fins2"] {
            let index = component_index(&layout, id);
            layout.components[index].part = tubes.clone();
        }
        assert_eq!(
            numbered(&layout, 679),
            [(679, vec!["fins0".to_owned(), "fins2".to_owned()])]
        );
        assert!(numbered(&finned(&[(3, 0.0)]), 679).is_empty());
        for mach in [0.05, 0.79, 3.0, f64::NAN] {
            assert!(
                layout_stability_issue_warnings(&layout, at(mach))
                    .iter()
                    .any(|warning| warning.number() == 679),
                "{mach}"
            );
        }
        assert!(layout_stability_issue_warnings(&layout, None).is_empty());
        // Neither among the other's warnings: the layout's drag warnings hold #228 alone.
        assert!(
            !layout_stability_issue_warnings(&layout, at(0.3))
                .iter()
                .any(|warning| warning.number() == 228)
        );
        let drag: Vec<(u32, Vec<String>)> = layout_issue_warnings(&layout, at(0.3))
            .into_iter()
            .filter(|warning| matches!(warning.number(), 228 | 679))
            .map(|warning| (warning.number(), warning.parts))
            .collect();
        assert_eq!(drag, [(228, vec!["fins0".to_owned(), "fins2".to_owned()])]);
        assert_eq!(KnownIssue::TubeFinDrag.kind(), IssueKind::Drag);
        assert!(KnownIssue::TubeFinNormalForce.is_stability());
        for issue in [KnownIssue::TubeFinDrag, KnownIssue::TubeFinNormalForce] {
            assert!(!issue.has_mach_condition(), "{issue:?}");
        }
        assert_eq!(
            serde_json::to_string(&KnownIssue::TubeFinDrag).unwrap(),
            "\"tube_fin_drag\""
        );
        assert_eq!(
            serde_json::to_string(&KnownIssue::TubeFinNormalForce).unwrap(),
            "\"tube_fin_normal_force\""
        );
    }

    /// #228's warning gives the drag's low side, and its walls' edges' high side at low speed, and
    /// names #767; #679's gives the margin's two sides and names #228, #234 and #767. Neither
    /// quotes the top speed, as both hold at any.
    #[test]
    fn the_tube_fin_warnings_name_228_234_and_767() {
        let choke = |what: &str| {
            format!(
                "Each tube's flow is taken as unchoked up to Mach 0.8, whatever its length, and \
                 no source covers tube fins near that speed. Angle of attack, the gaps between \
                 the tubes and the body and separation at the lip may choke a tube sooner \
                 (#767). Where a tube chokes, {what} may read either way"
            )
        };
        let tubes = tubes();
        let drag = issue_warnings([("tubes", &tubes)], at(0.5))
            .into_iter()
            .find(|warning| warning.number() == 228)
            .unwrap_or_else(|| panic!("a tube fin set meets #228"));
        assert_eq!(
            drag.message(),
            format!(
                "issue #228: on a near twin of OpenRocket's Tube fin rocket, flown five times on \
                 C6-5 motors without drag inserts, blades set in some tubes to add drag (Staab, \
                 2012), the apogees put the drag coefficient near 2.5. With the impulse one \
                 standard deviation off and the air's density and the rocket's mass at their \
                 range ends, it is 1.9 to 2.9. That range allows for an altimeter that assumed \
                 the standard atmosphere's temperature. Whether Staab's altimeter did was not \
                 checked. HPR Sim gives OpenRocket's rocket 1.65, and a simple flight model at that drag \
                 overshoots those apogees by 15% to 18%. That is one rocket on one motor, a \
                 sample and not a bound. So the drag may read low: the apogee and top speed read \
                 high, and where a fixed delay fires soon after apogee the deployment speed reads \
                 low. Up to Mach 0.3, HPR Sim gives a tube wall's trailing edge a drag \
                 coefficient of 0.12 to 0.13. This project's arithmetic on Hoerner's formulas \
                 gives 0.07 to 0.12 for a wall 0.33 mm thick and 76 mm long. So thin walls' edge \
                 drag may read high there. Near Mach 0.8 no source covers so thin an edge, and \
                 #858's warning gives a flat fin's square trailing edge as low. {} \
                 (https://github.com/nrdptel/fusionspace-eridanus/issues/228)",
                choke("the drag")
            )
        );
        let mut layout = finned(&[(3, 0.0)]);
        let index = component_index(&layout, "fins0");
        layout.components[index].part = tubes;
        let lift = layout_stability_issue_warnings(&layout, at(0.5))
            .into_iter()
            .find(|warning| warning.number() == 679)
            .unwrap_or_else(|| panic!("a tube fin set meets #679"));
        assert_eq!(
            lift.message(),
            format!(
                "issue #679: no measurement of a tube fin's normal force was found, and one weak \
                 one of its center of pressure. So HPR Sim's margin may read low or high. Check the \
                 design in OpenRocket too, and take the smaller of the two margins as the more \
                 cautious figure, not a bound. OpenRocket's tubes lift 1.26 to 1.86 times HPR Sim's. Up to \
                 Mach 0.5, OpenRocket puts their center a quarter of their length aft of the \
                 leading edge. On long tubes, HPR Sim puts it near the leading edge. On \
                 OpenRocket's Tube fin rocket the margin is 0.79 calibers in HPR Sim and 1.87 in \
                 OpenRocket, and the center of the longest ring measured, which sits ahead of its \
                 leading edge, would give 0.29. A 1997 blower-jet test of four small models \
                 measured where tube fins move the center of pressure, and both codes miss it by \
                 about as much (#228). Slender-body theory says the body raises the tubes' lift, \
                 which HPR Sim leaves out, but rings measured around a body lifted less than \
                 alone, and no measurement of tubes beside a body was found (#234). On the Tube \
                 fin rocket, HPR Sim's margin may read high by 0.50 calibers or more. {} \
                 (https://github.com/nrdptel/fusionspace-eridanus/issues/679)",
                choke("the margin")
            )
        );
        // The model's limit is the one the sentence quotes.
        assert_eq!(hpr_aero::tube_fins::TUBE_FIN_MACH_LIMIT, 0.8);
    }

    #[test]
    fn every_flight_on_hprs_drag_meets_18_and_none_without_a_top_mach() {
        // At any speed, and apart from the shape's warnings.
        for mach in [0.05, 0.3, 3.0] {
            let warnings = friction_issue_warnings(at(mach));
            let numbers: Vec<u32> = warnings.iter().map(IssueWarning::number).collect();
            assert_eq!(numbers, [18]);
            assert!(!self::numbers(&[nose(NoseShape::VON_KARMAN)], mach).contains(&18));
        }
        assert!(friction_issue_warnings(None).is_empty());
        assert!(!KnownIssue::TurbulentFriction.is_stability());
        let warning = &friction_issue_warnings(at(0.3))[0];
        let message = warning.message();
        assert!(message.contains("issue #18"), "{message}");
        assert!(
            message.contains("by 3.6% on RocketPy's Calisto"),
            "{message}"
        );
        assert!(
            message.contains("the apogee, top speed and drift read low"),
            "{message}"
        );
        assert!(!message.contains("This flight reaches"), "{message}");
        assert!(warning.parts.is_empty());
    }

    /// Where a drag note's error is conditional, both of its consequences stay under the
    /// condition: the second sentence says "then", and none says the margin looks better outright.
    #[test]
    fn a_conditional_drag_note_keeps_its_condition_on_both_consequences() {
        for (issue, condition) in [
            (
                KnownIssue::TurbulentFriction,
                "If this surface is that smooth, the apogee",
            ),
            (
                KnownIssue::SharpFinDrag,
                "If these fins are sharp or beveled, the apogee",
            ),
            (
                KnownIssue::SupersonicPressureDrag,
                "If HPR Sim's drag is high, the apogee",
            ),
            (
                KnownIssue::SubsonicBoattailDrag,
                "Where its drag reads high, the apogee",
            ),
        ] {
            let message = IssueWarning {
                issue,
                max_mach: at(0.3).unwrap(),
                parts: Vec::new(),
                detail: None,
            }
            .message();
            assert!(
                message.contains(&format!(
                    "{condition}, top speed and drift read low, and the flutter margin and \
                     largest dynamic pressure look better than they are"
                )),
                "{message}"
            );
        }
    }

    #[test]
    fn the_laminar_share_is_barrowmans_term_over_niskanens_turbulent_friction() {
        let reynolds: f64 = 1.8e7;
        let turbulent = 1.0 / (1.50 * reynolds.ln() - 5.6).powi(2);
        let percent = 100.0 * (1700.0 / reynolds) / turbulent;
        assert!(
            (percent - LAMINAR_FRICTION_PERCENT).abs() < 0.05,
            "{percent}"
        );
    }

    #[test]
    fn a_freeform_fin_set_meets_326_at_any_speed_a_trapezoid_or_an_ellipse_never() {
        let outline = FinPlanform::Freeform {
            points_m: vec![[0.0, 0.0], [0.05, 0.05], [0.1, 0.1], [0.2, 0.0]],
            root_m: Vec::new(),
        };
        let freeform = swept(outline);
        for mach in [0.05, 0.3, 3.0] {
            assert!(stability_numbers(&freeform, mach).contains(&326), "{mach}");
        }
        let warning = layout_stability_issue_warnings(&freeform, at(0.3))
            .into_iter()
            .find(|warning| warning.number() == 326)
            .unwrap_or_else(|| panic!("no #326"));
        assert_eq!(warning.parts.len(), 1);
        let message = warning.message();
        assert!(message.contains("issue #326"), "{message}");
        assert!(message.contains("0.047 calibers"), "{message}");
        assert!(!message.contains("This flight reaches"), "{message}");
        assert!(KnownIssue::FreeformFinCenterOfPressure.is_stability());
        // The same design's trapezoid and an ellipse never.
        assert!(!stability_numbers(&swept(trapezoid(0.05)), 3.0).contains(&326));
        let ellipse = FinPlanform::Elliptical {
            root_chord_m: 0.2,
            span_m: 0.1,
        };
        assert!(!stability_numbers(&swept(ellipse), 3.0).contains(&326));
        // Not among the drag warnings, and no top Mach number, no flight: nothing.
        assert!(
            !layout_issue_warnings(&freeform, at(0.3))
                .iter()
                .any(|warning| warning.number() == 326)
        );
        assert!(layout_stability_issue_warnings(&freeform, None).is_empty());
    }

    /// The synthetic 54 mm design with its rail buttons, the only part off its axis, taken out.
    fn buttonless() -> hpr_design::Rocket {
        let mut rocket = crate::testing::design("synthetic-54mm-three-fin");
        let airframe = &mut rocket.stages[0].components[1];
        let before = airframe.children.len();
        airframe
            .children
            .retain(|child| !matches!(child.part, Part::RailButton(_)));
        assert_eq!(
            airframe.children.len(),
            before - 1,
            "the design has one button row"
        );
        rocket
    }

    /// The center of gravity's distance from the axis, m, at launch and at burnout.
    fn lateral_offsets_m(rocket: &hpr_design::Rocket) -> [f64; 2] {
        let assembly = rocket
            .assemble(&rocket.configurations[0].id)
            .unwrap_or_else(|error| panic!("{error}"));
        [
            assembly.mass_properties(0.0),
            assembly.dry_mass_properties(),
        ]
        .map(|mass| mass.cg_m.x.hypot(mass.cg_m.y))
    }

    fn off_axis(offset_m: [f64; 2]) -> Vec<IssueWarning> {
        let mass = |x: f64| MassProperties {
            mass_kg: 1.0,
            cg_m: hpr_core::DVec3::new(x, 0.0, -0.5),
            inertia_kg_m2: hpr_core::DMat3::IDENTITY,
        };
        center_of_gravity_issue_warnings(&[mass(offset_m[0]), mass(offset_m[1])], at(0.5))
    }

    #[test]
    fn a_center_of_gravity_off_the_axis_meets_219_past_its_limit() {
        // M10.1d6 (ADR-201): at the limit nothing; the next float above, at launch or at
        // burnout, warns; a NaN distance warns; no top Mach number, nothing.
        assert!(off_axis([OFF_AXIS_CG_LIMIT_M, 0.0]).is_empty());
        assert!(off_axis([-OFF_AXIS_CG_LIMIT_M, OFF_AXIS_CG_LIMIT_M]).is_empty());
        let edge = above(OFF_AXIS_CG_LIMIT_M);
        for offsets in [
            [edge, 0.0],
            [0.0, edge],
            [-edge, 0.0],
            [f64::NAN, 0.0],
            [0.0, f64::NAN],
        ] {
            let warnings = off_axis(offsets);
            assert_eq!(
                warnings
                    .iter()
                    .map(IssueWarning::number)
                    .collect::<Vec<_>>(),
                [219],
                "{offsets:?}"
            );
            assert!(warnings[0].parts.is_empty());
        }
        let mass = MassProperties {
            mass_kg: 1.0,
            cg_m: hpr_core::DVec3::new(0.0, 2.0 * OFF_AXIS_CG_LIMIT_M, 0.0),
            inertia_kg_m2: hpr_core::DMat3::IDENTITY,
        };
        assert!(center_of_gravity_issue_warnings(&[mass, mass], None).is_empty());
        assert_eq!(
            center_of_gravity_issue_warnings(&[mass, mass], at(0.5)).len(),
            1
        );
        // No samples at all is nothing off the axis; the largest of many is the one quoted.
        assert!(center_of_gravity_issue_warnings(&[], at(0.5)).is_empty());
        let shifted = |x: f64| MassProperties {
            cg_m: hpr_core::DVec3::new(x, 0.0, -0.5),
            ..mass
        };
        let [warning] = &center_of_gravity_issue_warnings(
            &[shifted(0.0), shifted(3e-4), shifted(-1e-4)],
            at(0.5),
        )[..] else {
            panic!("one warning")
        };
        assert_eq!(
            warning.detail,
            Some(IssueDetail::CenterOfGravityOffset { offset_m: 3e-4 })
        );
        // The message quotes the larger distance in millimeters, and which way it leans.
        let [warning] = &off_axis([2.5e-4, 7.5e-5])[..] else {
            panic!("one warning")
        };
        let message = warning.message();
        assert!(
            message.starts_with("issue #219: the center of gravity sits 0.250 mm off"),
            "{message}"
        );
        assert!(
            message.contains("no reference measures which is right"),
            "{message}"
        );
        assert!(
            message.contains("the apogee and the drift may read low or high"),
            "{message}"
        );
        assert!(!message.contains("Mach"), "{message}");
        assert!(
            off_axis([f64::NAN, 0.0])[0]
                .message()
                .contains("an unknown distance")
        );
        assert!(
            off_axis([edge, 0.0])[0]
                .message()
                .contains("under 0.001 mm")
        );
        assert_eq!(OFF_AXIS_CG_LIMIT_M, 1e-9);
    }

    #[test]
    fn a_rail_button_puts_the_test_rocket_off_its_axis_and_none_leaves_it_on() {
        // The synthetic design's button row at 60° puts its center of gravity 5.75e-5 m off the
        // axis at launch and 7.88e-5 m at burnout, above the limit by far; without the buttons it
        // sits on the axis to rounding, far below it.
        let rocket = crate::testing::design("synthetic-54mm-three-fin");
        let [launch, burnout] = lateral_offsets_m(&rocket);
        assert!((launch / 5.75e-5 - 1.0).abs() < 0.01, "{launch:e}");
        assert!((burnout / 7.88e-5 - 1.0).abs() < 0.01, "{burnout:e}");
        let symmetric = buttonless();
        for offset_m in lateral_offsets_m(&symmetric) {
            assert!(offset_m < 1e-15, "{offset_m:e}");
        }
        let warnings = |rocket: &hpr_design::Rocket| {
            let assembly = rocket.assemble(&rocket.configurations[0].id).unwrap();
            center_of_gravity_issue_warnings(
                &[
                    assembly.mass_properties(0.0),
                    assembly.dry_mass_properties(),
                ],
                at(0.5),
            )
        };
        let [warning] = &warnings(&rocket)[..] else {
            panic!("one warning")
        };
        assert_eq!(
            warning.detail,
            Some(IssueDetail::CenterOfGravityOffset { offset_m: burnout })
        );
        assert!(
            warning
                .message()
                .contains(&format!("sits {:.3} mm off", burnout * 1000.0)),
            "{}",
            warning.message()
        );
        assert!(warnings(&symmetric).is_empty());
    }

    /// The synthetic design with a pod set of `count` pods `offset_m` from the axis on its
    /// airframe, each a tube 0.2 m long and 10 mm in radius, or holding nothing when `empty`.
    fn podded(count: u32, offset_m: f64, empty: bool) -> Layout {
        let mut rocket = buttonless();
        let airframe = &mut rocket.stages[0].components[1];
        let mut pods = airframe.children[0].clone();
        pods.id = "pods".to_owned();
        pods.part = Part::PodSet(hpr_design::PodSet {
            count,
            radial_offset_m: offset_m,
            angle_rad: 0.3,
        });
        pods.position = Some(hpr_design::Position::Top { aft_offset_m: 0.1 });
        pods.motor_mount = None;
        pods.children = Vec::new();
        if !empty {
            let mut tube = airframe.clone();
            tube.id = "pod-tube".to_owned();
            tube.children = Vec::new();
            tube.part = Part::BodyTube(hpr_design::BodyTube {
                length_m: 0.2,
                outer_radius_m: 0.01,
                thickness_m: 0.001,
                material: wood(),
            });
            pods.children.push(tube);
        }
        airframe.children.push(pods);
        rocket.layout().unwrap_or_else(|error| panic!("{error}"))
    }

    fn pod_numbers(layout: &Layout) -> Vec<(u32, Vec<String>)> {
        pod_issue_warnings(layout, at(0.5))
            .into_iter()
            .map(|warning| (warning.number(), warning.parts))
            .collect()
    }

    #[test]
    fn a_single_pod_off_the_axis_meets_213_and_evenly_spaced_pods_dont() {
        // M10.1d6 (ADR-201): one pod off the axis that holds a part warns, naming its set, at any
        // offset above zero; two or three pods, one on the axis, or one holding nothing don't.
        let named = vec![(213, vec!["pods".to_owned()])];
        assert_eq!(pod_numbers(&podded(1, 0.04, false)), named);
        assert_eq!(pod_numbers(&podded(1, f64::MIN_POSITIVE, false)), named);
        for count in [2, 3] {
            assert!(
                pod_numbers(&podded(count, 0.04, false)).is_empty(),
                "{count}"
            );
        }
        assert!(pod_numbers(&podded(1, 0.0, false)).is_empty());
        assert!(pod_numbers(&podded(1, 0.04, true)).is_empty());
        assert!(pod_issue_warnings(&podded(1, 0.04, false), None).is_empty());
        // The symmetric rocket has no pods at all.
        let bare = buttonless().layout().unwrap();
        assert!(pod_numbers(&bare).is_empty());
        // A NaN offset counts as off the axis; a layout can't hold one, so set it by hand.
        let mut broken = podded(1, 0.04, false);
        for component in &mut broken.components {
            if let Part::PodSet(set) = &mut component.part {
                set.radial_offset_m = f64::NAN;
            }
        }
        assert_eq!(pod_numbers(&broken), named);
        // A single strap-on booster, a parallel stage of one pod, counts as one pod.
        let mut boosted = buttonless();
        let mut tube = boosted.stages[0].components[1].clone();
        tube.id = "booster-tube".to_owned();
        tube.children = Vec::new();
        tube.part = Part::BodyTube(hpr_design::BodyTube {
            length_m: 0.3,
            outer_radius_m: 0.012,
            thickness_m: 0.001,
            material: wood(),
        });
        let mut stage = boosted.stages[0].clone();
        stage.id = "booster".to_owned();
        stage.components = vec![tube];
        stage.parallel = Some(hpr_design::ParallelStage {
            on: "sustainer-airframe".to_owned(),
            position: hpr_design::Position::Top { aft_offset_m: 0.4 },
            pods: hpr_design::PodSet {
                count: 1,
                radial_offset_m: 0.045,
                angle_rad: 0.0,
            },
        });
        boosted.stages.push(stage);
        let layout = boosted.layout().unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(pod_numbers(&layout), [(213, vec!["booster".to_owned()])]);
        // The message says which way the flight may move.
        let [warning] = &pod_issue_warnings(&podded(1, 0.04, false), at(0.5))[..] else {
            panic!("one warning")
        };
        let message = warning.message();
        assert!(
            message.starts_with("issue #213: a single pod off the axis"),
            "{message}"
        );
        assert!(
            message.contains("The drift may read short and the apogee low, or the reverse"),
            "{message}"
        );
        assert!(
            message.contains("nothing measures by how much"),
            "{message}"
        );
    }

    /// The synthetic design with a parallel stage of `pods` boosters hung on its airframe, each a
    /// tube 0.3 m long and 12 mm in radius, 45 mm off the axis: `booster`, its last stage.
    fn boosted(pods: u32) -> hpr_design::Rocket {
        let mut boosted = buttonless();
        let mut tube = boosted.stages[0].components[1].clone();
        tube.id = "booster-tube".to_owned();
        tube.children = Vec::new();
        tube.part = Part::BodyTube(hpr_design::BodyTube {
            length_m: 0.3,
            outer_radius_m: 0.012,
            thickness_m: 0.001,
            material: wood(),
        });
        let mut stage = boosted.stages[0].clone();
        stage.id = "booster".to_owned();
        stage.components = vec![tube];
        stage.parallel = Some(hpr_design::ParallelStage {
            on: "sustainer-airframe".to_owned(),
            position: hpr_design::Position::Top { aft_offset_m: 0.4 },
            pods: hpr_design::PodSet {
                count: pods,
                radial_offset_m: 0.045,
                angle_rad: 0.0,
            },
        });
        boosted.stages.push(stage);
        boosted
    }

    /// The inertia issues `rocket`'s layout meets, each with the stages it names.
    fn inertia_numbers(rocket: &hpr_design::Rocket) -> Vec<(u32, Vec<String>)> {
        let layout = rocket.layout().unwrap_or_else(|error| panic!("{error}"));
        stage_inertia_issue_warnings(&layout, at(0.5))
            .into_iter()
            .map(|warning| (warning.number(), warning.parts))
            .collect()
    }

    #[test]
    fn a_stage_override_left_with_its_parts_in_place_meets_1424_or_1432() {
        // M10.2b27: a stage whose overrides state its mass or its center and leave its parts in
        // place meets #1424 on the axis, #1432 hung beside it. Under the default rule, with a
        // stated inertia, or with no such override, neither.
        use hpr_design::{InertiaOverride, Overrides, StageOverrideRule};
        let in_place = StageOverrideRule::PartsInPlace;
        let center = Overrides {
            cg_aft_m: Some(0.5),
            ..Overrides::default()
        };
        let mass = Overrides {
            mass_kg: Some(1.5),
            ..Overrides::default()
        };
        let stated = |overrides: Overrides| Overrides {
            inertia: Some(InertiaOverride::axisymmetric(0.001, 0.05)),
            ..overrides
        };
        let sustainer = |overrides: Overrides, rule: StageOverrideRule| {
            let mut rocket = buttonless();
            rocket.stages[0].overrides = overrides;
            rocket.stages[0].override_rule = rule;
            inertia_numbers(&rocket)
        };
        let named = |number: u32, stage: &str| vec![(number, vec![stage.to_owned()])];
        assert_eq!(sustainer(center, in_place), named(1424, "sustainer"));
        let both = Overrides {
            mass_kg: Some(1.5),
            ..center
        };
        assert_eq!(sustainer(both, in_place), named(1424, "sustainer"));
        assert!(sustainer(center, StageOverrideRule::Rescaled).is_empty());
        assert!(sustainer(both, StageOverrideRule::Rescaled).is_empty());
        // A mass alone that covers the parts: OpenRocket's sum holds the parts and the whole
        // stated mass, so the two differ once the motor moves the rocket's center.
        assert_eq!(sustainer(mass, in_place), named(1424, "sustainer"));
        assert!(sustainer(mass, StageOverrideRule::Rescaled).is_empty());
        assert!(sustainer(stated(center), in_place).is_empty());
        assert!(sustainer(Overrides::default(), in_place).is_empty());
        // An added mass at a station moves the center without stating one: one body either way.
        let mut added = buttonless();
        added.stages[0].override_rule = in_place;
        added.stages[0].added_mass = Some(hpr_design::AddedMass {
            mass_kg: 0.5,
            cg_aft_m: Some(0.3),
        });
        assert!(inertia_numbers(&added).is_empty());
        // No top Mach number, no warning.
        let mut rocket = buttonless();
        rocket.stages[0].overrides = center;
        rocket.stages[0].override_rule = in_place;
        let layout = rocket.layout().unwrap();
        assert!(stage_inertia_issue_warnings(&layout, None).is_empty());
        // The lower of two stages on the axis meets it too: the upper stage moves the rocket's
        // center off the lower one's.
        let lower = |overrides: Overrides, rule: StageOverrideRule| {
            let mut stacked = buttonless();
            let mut tube = stacked.stages[0].components[1].clone();
            tube.id = "lower-tube".to_owned();
            tube.children = Vec::new();
            tube.auto = Vec::new();
            let mut stage = stacked.stages[0].clone();
            stage.id = "lower".to_owned();
            stage.components = vec![tube];
            stage.overrides = overrides;
            stage.override_rule = rule;
            stacked.stages.push(stage);
            inertia_numbers(&stacked)
        };
        assert_eq!(lower(center, in_place), named(1424, "lower"));
        assert_eq!(lower(mass, in_place), named(1424, "lower"));
        assert!(lower(both, StageOverrideRule::Rescaled).is_empty());
        assert!(lower(stated(both), in_place).is_empty());

        let booster = |overrides: Overrides, rule: StageOverrideRule, pods: u32| {
            let mut rocket = boosted(pods);
            let stage = rocket.stages.last_mut().unwrap();
            stage.overrides = overrides;
            stage.override_rule = rule;
            inertia_numbers(&rocket)
        };
        for pods in [1, 3] {
            assert_eq!(
                booster(mass, in_place, pods),
                named(1432, "booster"),
                "{pods}"
            );
            assert_eq!(
                booster(center, in_place, pods),
                named(1432, "booster"),
                "{pods}"
            );
            assert_eq!(
                booster(both, in_place, pods),
                named(1432, "booster"),
                "{pods}"
            );
            assert!(booster(mass, StageOverrideRule::Rescaled, pods).is_empty());
            assert!(booster(center, StageOverrideRule::Rescaled, pods).is_empty());
            assert!(booster(stated(both), in_place, pods).is_empty());
            assert!(booster(Overrides::default(), in_place, pods).is_empty());
        }
        // Each is the flight's path's, at any speed, and says it may read either way. (A stage a
        // parallel stage hangs on can't carry an override of its own, so the two never meet on
        // one pair of stages.)
        let mut booster = boosted(3);
        let stage = booster.stages.last_mut().unwrap();
        stage.overrides = both;
        stage.override_rule = in_place;
        let warnings: Vec<IssueWarning> = [rocket.layout().unwrap(), booster.layout().unwrap()]
            .iter()
            .flat_map(|layout| stage_inertia_issue_warnings(layout, at(0.5)))
            .collect();
        assert_eq!(warnings.len(), 2);
        for (warning, opening) in warnings.iter().zip([
            "issue #1424: a stage states its mass or center of gravity",
            "issue #1432: a parallel stage states its mass or center of gravity",
        ]) {
            assert_eq!(warning.issue.kind(), IssueKind::Flight);
            assert!(!warning.issue.has_mach_condition());
            let message = warning.message();
            assert!(message.starts_with(opening), "{message}");
            assert!(
                message.contains("So the apogee and the drift may read low or high"),
                "{message}"
            );
            assert!(
                message.contains("Nothing measures by how much"),
                "{message}"
            );
        }
        assert!(warnings[1].message().contains("counts their mass twice"));
        // #2078 rides on #1424's condition, which since ADR-436 holds a covering mass alone on a
        // stage on the axis (the `mass` cases above), and on no parallel stage's.
        assert!(
            warnings[0].message().contains(
                "No probe has measured that on a stage on the axis with a motor aboard (#2078)."
            ),
            "{}",
            warnings[0].message()
        );
        assert!(!warnings[1].message().contains("#2078"));
    }

    /// The synthetic design's aerodynamics, with `extra` appended to its airframe's stack.
    fn synthetic_aero(extra: Option<Part>) -> AeroModel {
        aero_with(extra.into_iter().collect())
    }

    /// The synthetic airframe with `parts` added aft in turn: `tail`, then `tail-1`, `tail-2`.
    fn aero_with(parts: Vec<Part>) -> AeroModel {
        let mut rocket = buttonless();
        for (k, part) in parts.into_iter().enumerate() {
            let mut tail = rocket.stages[0].components[1].clone();
            tail.id = if k == 0 {
                "tail".to_owned()
            } else {
                format!("tail-{k}")
            };
            tail.children = Vec::new();
            tail.auto = Vec::new();
            tail.part = part;
            rocket.stages[0].components.push(tail);
        }
        AeroModel::new(&rocket.layout().unwrap_or_else(|error| panic!("{error}")))
            .unwrap_or_else(|error| panic!("{error}"))
    }

    fn station_warnings(aero: &AeroModel, mach: f64) -> Vec<IssueWarning> {
        body_station_issue_warnings(&[(aero, at(mach))], at(mach))
    }

    /// One join, the stack's.
    fn stack_join(join_start_mach: f64, join_end_mach: Option<f64>) -> Option<IssueDetail> {
        Some(IssueDetail::SupersonicJoins {
            joins: vec![SupersonicJoin {
                vehicle: 0,
                join_start_mach,
                join_end_mach,
            }],
        })
    }

    #[test]
    fn a_body_station_meets_106_just_past_the_joins_start() {
        // M10.1d6 (ADR-201): the synthetic design's body takes the shock-expansion method from
        // Mach 1.2, its nose's and airframe's stations joined over 0.3 in Mach.
        let aero = synthetic_aero(None);
        let body = aero.supersonic_body().unwrap();
        let start = body.join_start_mach;
        assert_eq!(start, SUPERSONIC_SWITCH_MACH);
        assert!(station_warnings(&aero, start).is_empty());
        assert!(station_warnings(&aero, 0.9).is_empty());
        assert!(body_station_issue_warnings(&[(&aero, at(2.0))], None).is_empty());
        assert!(body_station_issue_warnings(&[(&aero, None)], at(2.0)).is_empty());
        assert!(body_station_issue_warnings(&[], at(2.0)).is_empty());
        for mach in [above(start), 2.3, f64::NAN] {
            let [warning] = &station_warnings(&aero, mach)[..] else {
                panic!("one warning at Mach {mach}")
            };
            assert_eq!(warning.number(), 106);
            assert_eq!(warning.parts, ["nose", "sustainer-airframe"]);
            assert_eq!(
                warning.detail,
                stack_join(start, Some(start + hpr_aero::SUPERSONIC_JOIN_WIDTH_MACH))
            );
            let message = warning.message();
            assert!(message.contains("from Mach 1.20 to 1.50"), "{message}");
            assert!(message.contains("nothing bounds by how much"), "{message}");
            assert!(message.contains("This flight reaches Mach"), "{message}");
        }
        // The premise, as the message quotes it: inside the join the airframe's station sits
        // calibers from its own small-angle center of pressure (4.71 at Mach 1.3); at the join's end the two
        // agree again.
        let index = aero
            .bodies()
            .iter()
            .position(|part| part.id == "sustainer-airframe")
            .unwrap();
        // The small-angle center of pressure, at an angle small enough that body lift's share,
        // which grows with the angle, is lost in rounding.
        let gap_cal = |mach: f64| {
            let station = aero.component_station_m(index, mach).unwrap();
            let force = aero
                .component_normal_force(index, &hpr_aero::Flow::new(mach, 1e-10, 0.0))
                .unwrap();
            let cp = force.moment_slope_m / force.slope_per_rad;
            (station - cp).abs() / aero.reference_diameter_m()
        };
        let inside = gap_cal(1.3);
        assert!((inside - 4.71).abs() < 0.005, "{inside}");
        let end = gap_cal(start + hpr_aero::SUPERSONIC_JOIN_WIDTH_MACH + 0.01);
        assert!(end < 1e-6, "{end}");
    }

    #[test]
    fn each_vehicle_meets_106_by_its_own_join_and_its_own_top_speed() {
        // M10.1d6 (ADR-201): a two-stage stack's body is longer than its sustainer's, so its
        // join starts later; each vehicle is judged on its own join and the speed it reached
        // while it flew, and the warning keeps each one's join, naming the vehicles.
        let two_stage = crate::testing::design("synthetic-two-stage-75mm-54mm");
        let stack = AeroModel::new(&two_stage.layout().unwrap()).unwrap();
        let stack_start = stack.supersonic_body().unwrap().join_start_mach;
        assert!(stack_start > 1.35, "{stack_start}");
        let sustainer = synthetic_aero(None);
        let sustainer_start = sustainer.supersonic_body().unwrap().join_start_mach;
        assert_eq!(sustainer_start, SUPERSONIC_SWITCH_MACH);
        let width = hpr_aero::SUPERSONIC_JOIN_WIDTH_MACH;
        let join = |vehicle, start: f64| SupersonicJoin {
            vehicle,
            join_start_mach: start,
            join_end_mach: Some(start + width),
        };
        let warn = |stack_top: f64, sustainer_top: f64, flight_top: f64| {
            body_station_issue_warnings(
                &[(&stack, at(stack_top)), (&sustainer, at(sustainer_top))],
                at(flight_top),
            )
        };
        let joins_of = |warnings: &[IssueWarning]| match warnings {
            [warning] => match &warning.detail {
                Some(IssueDetail::SupersonicJoins { joins }) => joins.clone(),
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        };
        // The sustainer alone past its own join, the stack below its: the sustainer's join, by
        // name, and its parts.
        let alone = warn(1.33, 1.33, 1.33);
        assert_eq!(joins_of(&alone), [join(1, sustainer_start)]);
        assert_eq!(alone[0].parts, ["nose", "sustainer-airframe"]);
        let message = alone[0].message();
        assert!(
            message.contains(
                " from Mach 1.20 to 1.50 on the sustainer after the first separation. There, a body"
            ),
            "{message}"
        );
        // The stack alone: its own join, unnamed, as a single stage's.
        let stacked = warn(1.5, 1.1, 1.5);
        assert_eq!(joins_of(&stacked), [join(0, stack_start)]);
        let message = stacked[0].message();
        assert!(
            message.contains(&format!(
                " from Mach {stack_start:.2} to {:.2}. There, a body",
                stack_start + width
            )),
            "{message}"
        );
        // Both: each join, each named, and the parts of both, each once.
        let both = warn(1.5, 1.6, 1.6);
        assert_eq!(
            joins_of(&both),
            [join(0, stack_start), join(1, sustainer_start)]
        );
        assert_eq!(both[0].parts[..2], ["nose", "sustainer-airframe"]);
        let mut unique = both[0].parts.clone();
        unique.dedup();
        assert_eq!(unique, both[0].parts);
        let message = both[0].message();
        assert!(
            message.contains(&format!(
                "from Mach {stack_start:.2} to {:.2} on the launch stack and from Mach 1.20 to \
                 1.50 on the sustainer after the first separation",
                stack_start + width
            )),
            "{message}"
        );
        // Neither past its own join, though the flight's top is past the sustainer's: none.
        assert!(warn(1.3, 1.1, 1.3).is_empty());
        // At each join's start exactly, none; a NaN top for the flight warns of both.
        assert!(warn(stack_start, sustainer_start, stack_start).is_empty());
        assert_eq!(joins_of(&warn(0.5, 0.5, f64::NAN)).len(), 2);
        // A vehicle that took no step meets none.
        assert!(
            body_station_issue_warnings(&[(&stack, at(1.0)), (&sustainer, None)], at(1.0))
                .is_empty()
        );
        // A later sustainer is named by its separation.
        let third = IssueWarning {
            issue: KnownIssue::BodyDampingStation,
            max_mach: at(1.6).unwrap(),
            parts: Vec::new(),
            detail: Some(IssueDetail::SupersonicJoins {
                joins: vec![join(2, 1.25)],
            }),
        };
        assert!(
            third
                .message()
                .contains("from Mach 1.25 to 1.55 on the sustainer after separation 2. There,"),
            "{}",
            third.message()
        );
    }

    #[test]
    fn an_issue_kinds_name_is_its_serialized_form() {
        // Every kind has its place in the list: a new one fails to compile here until it has.
        let place = |kind: IssueKind| match kind {
            IssueKind::Drag => 0,
            IssueKind::Stability => 1,
            IssueKind::Flight => 2,
        };
        for (index, kind) in IssueKind::ALL.into_iter().enumerate() {
            assert_eq!(place(kind), index);
            assert_eq!(
                serde_json::to_value(kind).unwrap(),
                serde_json::Value::from(kind.name())
            );
        }
        assert_eq!(
            IssueKind::ALL.map(IssueKind::name),
            ["drag", "stability", "flight"]
        );
    }

    /// A conical transition behind the synthetic airframe, `degrees` from the axis: a flare for a
    /// positive angle, a boattail for a negative one.
    fn transition_at(degrees: f64) -> Part {
        let (radius_m, length_m) = (0.02815, 0.06);
        Part::Transition(Transition {
            shape: NoseShape::Conical {},
            clipped: false,
            length_m,
            fore_radius_m: radius_m,
            aft_radius_m: radius_m + length_m * degrees.to_radians().tan(),
            wall: Wall::Filled {},
            fore_shoulder: None,
            aft_shoulder: None,
            material: wood(),
        })
    }

    /// The synthetic airframe with its nose drawn as `shape`, and `extra` behind it.
    fn nosed_aero(shape: NoseShape, extra: Option<Part>) -> AeroModel {
        let mut rocket = buttonless();
        let Part::NoseCone(cone) = &mut rocket.stages[0].components[0].part else {
            unreachable!("the synthetic design starts with its nose")
        };
        cone.shape = shape;
        if let Some(part) = extra {
            let mut tail = rocket.stages[0].components[1].clone();
            tail.id = "tail".to_owned();
            tail.children = Vec::new();
            tail.auto = Vec::new();
            tail.part = part;
            rocket.stages[0].components.push(tail);
        }
        AeroModel::new(&rocket.layout().unwrap_or_else(|error| panic!("{error}")))
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// Each warning's number and parts, in order.
    fn numbers_and_parts(warnings: &[IssueWarning]) -> Vec<(u32, Vec<String>)> {
        warnings
            .iter()
            .map(|warning| (warning.number(), warning.parts.clone()))
            .collect()
    }

    /// The flare's and the boattail's or blunt tip's warnings among `warnings` (#680, #681), each
    /// with its parts: #2139, which every vehicle the method marches past Mach 1.4 meets, and
    /// #2140, a pointed tip near its sonic angle, have their own tests
    /// (`the_march_warns_of_2139_past_mach_1_4_naming_the_nose`,
    /// `a_tip_near_its_sonic_angle_warns_of_2140`).
    fn body_numbers(warnings: &[IssueWarning]) -> Vec<(u32, Vec<String>)> {
        numbers_and_parts(warnings)
            .into_iter()
            .filter(|(number, _)| !matches!(number, 2139 | 2140))
            .collect()
    }

    fn body_warnings(aero: &AeroModel, mach: f64) -> Vec<(u32, Vec<String>)> {
        body_numbers(&supersonic_body_issue_warnings(
            &[(aero, at(mach))],
            at(mach),
        ))
    }

    #[test]
    fn a_tip_near_its_sonic_angle_warns_of_2140() {
        // The sonic angle as the near-sonic note gives it: a 30° cone turns sonic at Mach 1.67 and
        // a 32° one by Mach 1.76 (`docs/research/steep-cone-near-sonic.md` §5).
        let thirty = sonic_surface_mach(30.0_f64.to_radians());
        assert!((1.64..1.70).contains(&thirty), "{thirty}");
        let thirty_two = sonic_surface_mach(32.0_f64.to_radians());
        assert!((1.72..1.79).contains(&thirty_two), "{thirty_two}");
        assert!(sonic_surface_mach(f64::NAN).is_nan());
        assert_eq!(sonic_surface_mach(80.0_f64.to_radians()), f64::INFINITY);
        // #2140 on both sides: a conical nose of 25° meets it past the Mach number its tip turns
        // sonic at, when that is below the one a 27.5° cone does, and the join started; a slender
        // 7° cone, whose window lies below every join's start, never does; nor does a blunt tip.
        let conical = |half_angle_deg: f64| {
            let mut rocket = buttonless();
            let Part::BodyTube(tube) = &rocket.stages[0].components[1].part else {
                unreachable!("the synthetic design's second part is its airframe")
            };
            let radius_m = tube.outer_radius_m;
            let Part::NoseCone(cone) = &mut rocket.stages[0].components[0].part else {
                unreachable!("the synthetic design starts with its nose")
            };
            cone.shape = NoseShape::Conical {};
            cone.base_radius_m = radius_m;
            cone.length_m = radius_m / half_angle_deg.to_radians().tan();
            AeroModel::new(&rocket.layout().unwrap_or_else(|error| panic!("{error}")))
                .unwrap_or_else(|error| panic!("{error}"))
        };
        let near = |aero: &AeroModel, mach: f64| -> Vec<Vec<String>> {
            supersonic_body_issue_warnings(&[(aero, at(mach))], at(mach))
                .into_iter()
                .filter(|warning| warning.issue == KnownIssue::ConeTableNearSonic)
                .map(|warning| warning.parts)
                .collect()
        };
        let steep = conical(25.0);
        let tip = steep.pointed_tip_half_angle_rad().unwrap();
        assert!(
            (tip.to_degrees() - 25.0).abs() < 1e-6,
            "{}",
            tip.to_degrees()
        );
        let start = steep.supersonic_body().unwrap().join_start_mach;
        let from = largest(sonic_surface_mach(tip), start);
        let until = sonic_surface_mach(tip + NEAR_SONIC_CONE_RAD);
        assert!(from < until, "{from} {until}");
        assert!(near(&steep, from).is_empty());
        let nose = vec![vec!["nose".to_owned()]];
        for mach in [above(from), until, 3.0, f64::NAN] {
            assert_eq!(near(&steep, mach), nose, "{mach}");
        }
        let slender = conical(7.0);
        let start = slender.supersonic_body().unwrap().join_start_mach;
        assert!(
            sonic_surface_mach(7.0_f64.to_radians() + NEAR_SONIC_CONE_RAD) <= start,
            "{start}"
        );
        for mach in [1.5, 2.5, 3.5] {
            assert!(near(&slender, mach).is_empty(), "{mach}");
        }
        let blunt = nosed_aero(NoseShape::Elliptical {}, None);
        assert_eq!(blunt.pointed_tip_half_angle_rad(), None);
        assert!(near(&blunt, 3.0).is_empty());
        let [warning] = &supersonic_body_issue_warnings(&[(&steep, at(3.0))], at(3.0))
            .into_iter()
            .filter(|warning| warning.issue == KnownIssue::ConeTableNearSonic)
            .collect::<Vec<_>>()[..]
        else {
            panic!("one warning");
        };
        assert_eq!(warning.issue.kind(), IssueKind::Stability);
        let message = warning.message();
        for words in [
            "issue #2140: faster than sound, HPR Sim takes the pointed nose tip's normal force",
            "within 2.5° of it",
            "Within 0.7° of it, measured cones read 0.74 to 0.92 of the theory",
            "reads 9% to 35% high",
            "From there to 2.5° they read 0.81 to 1.09, so it reads 8% low to 23% high",
            "which way the margin errs isn't known",
        ] {
            assert!(message.contains(words), "{words:?} not in {message}");
        }
    }

    #[test]
    fn the_march_warns_of_2139_past_mach_1_4_naming_the_nose() {
        // #2139 on both sides: a vehicle the method marches meets it past its join's start and
        // past Mach 1.4, naming its nose, and not at or below either; one the method doesn't fly
        // (on a table of the flight's own, or marching nothing) never does.
        let marched = |aero: &AeroModel, mach: f64| -> Vec<Vec<String>> {
            supersonic_body_issue_warnings(&[(aero, at(mach))], at(mach))
                .into_iter()
                .filter(|warning| warning.issue == KnownIssue::MarchedCenterOfPressure)
                .map(|warning| warning.parts)
                .collect()
        };
        let nose = vec![vec!["nose".to_owned()]];
        for shape in [
            NoseShape::Conical {},
            NoseShape::Ogive { radius_ratio: 1.0 },
        ] {
            let aero = nosed_aero(shape, None);
            let start = aero.supersonic_body().unwrap().join_start_mach;
            let edge = largest(start, MARCHED_CP_MACH);
            assert!(marched(&aero, edge).is_empty(), "{shape:?}");
            assert!(marched(&aero, 1.0).is_empty(), "{shape:?}");
            for mach in [above(edge), 2.0, 4.0, f64::NAN] {
                assert_eq!(marched(&aero, mach), nose, "{shape:?} at {mach}");
            }
            let tabled = aero
                .clone()
                .with_normal_force_table(invented_table())
                .unwrap();
            assert!(marched(&tabled, 2.0).is_empty());
        }
        // Past its join, below Mach 1.4: a join that starts below 1.4 leaves the gap between.
        let aero = nosed_aero(NoseShape::Conical {}, None);
        let start = aero.supersonic_body().unwrap().join_start_mach;
        if start < MARCHED_CP_MACH {
            assert!(marched(&aero, MARCHED_CP_MACH).is_empty());
        }
        let [warning] = &supersonic_body_issue_warnings(&[(&aero, at(2.0))], at(2.0))[..] else {
            panic!("one warning");
        };
        assert_eq!(warning.issue.kind(), IssueKind::Stability);
        assert!(warning.issue.has_mach_condition());
        let message = warning.message();
        for words in [
            "issue #2139: faster than sound, HPR Sim marches the body from its nose",
            "0.16 to 0.56 calibers aft of measured, from Mach 1.4 to 2.2.",
            "So the margin may read high, the side that flatters.",
        ] {
            assert!(message.contains(words), "{words:?} not in {message}");
        }
    }

    /// A small RASAero II export with invented numbers: 9 per radian, the center of pressure
    /// 15 inches from the nose tip.
    fn invented_table() -> hpr_aero::NormalForceTable {
        hpr_aero::NormalForceTable::from_rasaero_csv(
            "Mach,Alpha,CN,CN Potential,CP\n\
             0,0,0,0,15\n\
             1,0,0,0,15\n\
             0,2,0.314159,0.314159,15\n\
             1,2,0.314159,0.314159,15\n",
        )
        .unwrap_or_else(|error| panic!("{error}"))
    }

    #[test]
    fn a_marched_flare_meets_680_and_a_boattail_681_just_past_the_join() {
        // M10.2b22: the method marches a conical flare flush with the airframe, ending its run
        // there, and a conical boattail; each meets its issue once the vehicle is past its join's
        // start, naming the part, and neither at or below it.
        let tail = || vec!["tail".to_owned()];
        let width = hpr_aero::SUPERSONIC_JOIN_WIDTH_MACH;
        for (degrees, number) in [(10.0, 680), (-10.0, 681)] {
            let aero = synthetic_aero(Some(transition_at(degrees)));
            let ids: Vec<&str> = aero
                .supersonic_marched()
                .iter()
                .map(|part| part.id.as_str())
                .collect();
            assert_eq!(ids, ["nose", "sustainer-airframe", "tail"], "{degrees}°");
            let start = aero.supersonic_body().unwrap().join_start_mach;
            for mach in [0.9, SUPERSONIC_SWITCH_MACH, start] {
                assert!(
                    body_warnings(&aero, mach).is_empty(),
                    "{degrees}° at {mach}"
                );
            }
            for mach in [above(start), start + width, 4.0, f64::NAN] {
                assert_eq!(
                    body_warnings(&aero, mach),
                    [(number, tail())],
                    "{degrees}° at {mach}"
                );
            }
            // A NaN top for the flight counts as past the vehicle's join, as for #106.
            assert_eq!(
                body_numbers(&supersonic_body_issue_warnings(
                    &[(&aero, at(1.0))],
                    at(f64::NAN)
                )),
                [(number, tail())]
            );
            // Judged on the vehicle's own top speed, not the flight's.
            assert!(supersonic_body_issue_warnings(&[(&aero, at(1.0))], at(4.0)).is_empty());
            // No top Mach number for the vehicle or the flight: none.
            assert!(supersonic_body_issue_warnings(&[(&aero, None)], at(2.0)).is_empty());
            assert!(supersonic_body_issue_warnings(&[(&aero, at(2.0))], None).is_empty());
            // Two vehicles with the same parts name them once.
            assert_eq!(
                body_numbers(&supersonic_body_issue_warnings(
                    &[(&aero, at(2.0)), (&aero, at(2.0))],
                    at(2.0)
                )),
                [(number, tail())]
            );
            // On a normal-force table of the flight's own the method flies nothing: #672 instead.
            let tabled = aero
                .clone()
                .with_normal_force_table(invented_table())
                .unwrap();
            assert!(body_warnings(&tabled, 2.0).is_empty());
        }
        // A pointed nose on a plain airframe meets neither, and neither does a flare slender-body
        // theory flies: the method marches nothing then.
        assert!(body_warnings(&synthetic_aero(None), 2.0).is_empty());
        let mut rocket = buttonless();
        let mut flare = rocket.stages[0].components[1].clone();
        flare.id = "tail".to_owned();
        flare.children = Vec::new();
        flare.auto = Vec::new();
        flare.part = transition_at(10.0);
        rocket.stages[0].components.push(flare);
        let slender = AeroModel::with_body_model(
            &rocket.layout().unwrap(),
            hpr_aero::BodyModel::CURRENT
                .with_supersonic_flare(hpr_aero::SupersonicFlare::SlenderBody),
        )
        .unwrap();
        assert!(slender.supersonic_marched().is_empty());
        assert!(body_warnings(&slender, 2.0).is_empty());
    }

    #[test]
    fn a_blunt_tip_meets_681_with_its_nose_named_first() {
        // M10.2b22: a power-series nose with an exponent below 1, a Haack series and an elliptical
        // nose leave their tip at 90°, which the method flies behind a Newtonian cap; a cone and an
        // ogive don't. Each vehicle is judged past its own join, as for #106.
        let blunt = [
            NoseShape::PowerSeries { exponent: 0.5 },
            NoseShape::Haack { parameter: 0.0 },
            NoseShape::Elliptical {},
        ];
        for shape in blunt {
            let aero = nosed_aero(shape, None);
            assert!(aero.has_blunt_tip(), "{shape:?}");
            let start = aero.supersonic_body().unwrap().join_start_mach;
            assert!(body_warnings(&aero, start).is_empty(), "{shape:?}");
            assert_eq!(
                body_warnings(&aero, above(start)),
                [(681, vec!["nose".to_owned()])],
                "{shape:?}"
            );
            let tailed = nosed_aero(shape, Some(transition_at(-10.0)));
            assert_eq!(
                body_warnings(&tailed, 3.0),
                [(681, vec!["nose".to_owned(), "tail".to_owned()])],
                "{shape:?}"
            );
        }
        for shape in [
            NoseShape::Conical {},
            NoseShape::Ogive { radius_ratio: 1.0 },
        ] {
            let aero = nosed_aero(shape, None);
            assert!(!aero.has_blunt_tip(), "{shape:?}");
            let start = aero.supersonic_body().unwrap().join_start_mach;
            for mach in [above(start), 2.0, 3.0, 4.0, 4.95, f64::NAN] {
                assert!(body_warnings(&aero, mach).is_empty(), "{shape:?} at {mach}");
            }
        }
        // A flare and a blunt tip meet both, in the issues' order.
        let both = nosed_aero(NoseShape::Elliptical {}, Some(transition_at(10.0)));
        assert_eq!(
            body_warnings(&both, 3.0),
            [
                (680, vec!["tail".to_owned()]),
                (681, vec!["nose".to_owned()])
            ]
        );
    }

    #[test]
    fn a_flight_on_its_own_normal_force_table_meets_672_at_any_speed() {
        // M10.2b22: whatever its speed, a flight on a table of its own meets #672, and one on HPR
        // Sim's own normal force doesn't.
        let own = synthetic_aero(None);
        let tabled = own
            .clone()
            .with_normal_force_table(invented_table())
            .unwrap();
        for mach in [0.1, 0.75, above(0.75), 1.3, 3.0, f64::NAN] {
            assert_eq!(
                numbers_and_parts(&normal_force_table_issue_warnings(&tabled, at(mach))),
                [(672, Vec::new())],
                "Mach {mach}"
            );
            assert!(normal_force_table_issue_warnings(&own, at(mach)).is_empty());
        }
        assert!(normal_force_table_issue_warnings(&tabled, None).is_empty());
    }

    #[test]
    fn the_supersonic_body_and_table_warnings_give_no_sign() {
        // M10.2b22 (ADR-201): none of the three has a measured sign, so each message says the
        // margin may read either way and quotes the flight's top speed, with the committed
        // comparisons behind it.
        let message = |issue| {
            IssueWarning {
                issue,
                max_mach: at(2.5).unwrap(),
                parts: Vec::new(),
                detail: None,
            }
            .message()
        };
        for (issue, quoted) in [
            (
                KnownIssue::SupersonicFlare,
                "1.9% low at Mach 1.9 to 13.4% high at 2.96",
            ),
            (
                KnownIssue::SupersonicBoattailOrBluntTip,
                "37.2% high at Mach 1.5",
            ),
            (KnownIssue::ImportedNormalForceTable, "to Mach 0.75"),
        ] {
            let text = message(issue);
            assert!(text.contains(quoted), "{text}");
            assert!(
                text.contains("So the margin may read high or low. This flight reaches Mach 2.50"),
                "{text}"
            );
            assert!(
                issue.is_stability() && issue.has_mach_condition(),
                "{issue:?}"
            );
        }
        assert_eq!(
            serde_json::to_value(KnownIssue::SupersonicBoattailOrBluntTip).unwrap(),
            "supersonic_boattail_or_blunt_tip"
        );
        // The whole of #681's and #672's texts, pinned, so a change to either is a change here.
        // The 16° clause sizes one finless test body's boattail, and 4° is the one export's last
        // angle, not a general limit.
        assert_eq!(
            message(KnownIssue::SupersonicBoattailOrBluntTip),
            "issue #681: faster than sound, a boattail takes Washington and Pettis's measured \
             increment. It is within about 15% for conical boattails of 4° to 9.5°, unchecked on a \
             whole rocket, and an extrapolation for any other. One steeper than 16° takes the 16° \
             reading. On one finless test body's 30° boattail, that holds the center of pressure \
             0.67 to 1.35 calibers forward of letting the increment fade. Those figures span Mach \
             1.5 to 4.63. A blunt or vertical nose tip takes a Newtonian cap checked on one \
             sphere-cone only, where the body's normal force reads 1.2% low to 32.1% high. On the \
             Arcas Robin's power-series nose the body reads 37.2% high at Mach 1.5 and within 5% \
             past Mach 3. So the margin may read high or low. This flight reaches Mach 2.50 at 2.5 \
             s (https://github.com/nrdptel/fusionspace-eridanus/issues/681)"
        );
        assert_eq!(
            message(KnownIssue::ImportedNormalForceTable),
            "issue #672: the normal force and its center come from the flight's own table, read \
             from a RASAero II export, and the damping from HPR Sim. One real export has been \
             flown, to Mach 0.75; faster, unit tests alone check the table. Past the export's last \
             angle, and at 0° faster than Mach 1.3, HPR Sim assumes the values. On the one export \
             tested, whose last angle is 4°, those past it probably give too much force at Mach 3 \
             and above. So the margin may read high or low. This flight reaches Mach 2.50 at 2.5 s \
             (https://github.com/nrdptel/fusionspace-eridanus/issues/672)"
        );
    }

    #[test]
    fn a_boattail_keeps_106_at_every_speed_and_a_step_in_radius_meets_none() {
        // A conical boattail behind the airframe keeps slender-body theory's station while its
        // force takes the method's, so its gap holds past the join's end: the message says every
        // speed past the start.
        let boattail = Part::Transition(Transition {
            shape: NoseShape::Conical {},
            clipped: false,
            length_m: 0.06,
            fore_radius_m: 0.02815,
            aft_radius_m: 0.022,
            wall: Wall::Filled {},
            fore_shoulder: None,
            aft_shoulder: None,
            material: wood(),
        });
        let aero = synthetic_aero(Some(boattail));
        let body = aero.supersonic_body().unwrap();
        assert!(!body.has_station(2) && body.has_station(0));
        let [warning] = &station_warnings(&aero, 2.0)[..] else {
            panic!("one warning")
        };
        assert_eq!(warning.parts, ["nose", "sustainer-airframe", "tail"]);
        let message = warning.message();
        assert!(
            message.contains(&format!(
                "at every speed past Mach {:.2}",
                body.join_start_mach
            )),
            "{message}"
        );
        // A step down in radius takes the body off the method: no table, so no station issue.
        let step = Part::BodyTube(hpr_design::BodyTube {
            length_m: 0.1,
            outer_radius_m: 0.02,
            thickness_m: 0.001,
            material: wood(),
        });
        let stepped = synthetic_aero(Some(step));
        assert!(stepped.supersonic_body().is_none());
        assert!(station_warnings(&stepped, 2.0).is_empty());
        // Both forms of the message, as a record would hold them.
        let quoted = |join_end_mach| {
            IssueWarning {
                issue: KnownIssue::BodyDampingStation,
                max_mach: at(1.6).unwrap(),
                parts: Vec::new(),
                detail: stack_join(1.25, join_end_mach),
            }
            .message()
        };
        assert!(quoted(Some(1.55)).contains(" from Mach 1.25 to 1.55. There, a body part's pitch"));
        assert!(
            quoted(None).contains(" at every speed past Mach 1.25. There, a body part's pitch")
        );
        assert!(quoted(None).contains("the apogee and the drift may lean either way"));
    }

    fn turn(lower: (f64, f64, f64), upper: (f64, f64, f64)) -> DirectionTurn {
        let level = |(height_msl_m, speed_m_s, direction_from_rad)| hpr_atmos::WindLevel {
            height_msl_m,
            speed_m_s,
            direction_from_rad,
        };
        DirectionTurn {
            lower: level(lower),
            upper: level(upper),
        }
    }

    /// The flight's heights in the wind tests: a site 1,400 m above sea level, a top 1,140 m
    /// above it.
    const HEIGHTS_MSL_M: [f64; 2] = [1400.0, 2540.0];

    fn wind_numbers(turns: &[DirectionTurn]) -> Vec<u32> {
        wind_issue_warnings(turns, HEIGHTS_MSL_M, at(0.5))
            .iter()
            .map(IssueWarning::number)
            .collect()
    }

    #[test]
    fn a_near_calm_level_that_turns_inside_the_flight_meets_8() {
        // M10.1d6 (ADR-201): the issue's case, 0.1 m/s from the north under 10 m/s from the
        // west, inside the flight.
        let west = 1.5 * std::f64::consts::PI;
        let calm_over = |speed: f64| turn((1500.0, speed, 0.0), (1800.0, 10.0, west));
        assert_eq!(wind_numbers(&[calm_over(0.1)]), [8]);
        // The calm limit: at it warns, the next float above doesn't; exactly calm doesn't (the
        // table takes the other's direction); the smallest speed above calm does; NaN does.
        assert_eq!(wind_numbers(&[calm_over(NEAR_CALM_WIND_M_S)]), [8]);
        assert!(wind_numbers(&[calm_over(above(NEAR_CALM_WIND_M_S))]).is_empty());
        assert!(wind_numbers(&[calm_over(0.0)]).is_empty());
        assert_eq!(wind_numbers(&[calm_over(f64::from_bits(1))]), [8]);
        assert_eq!(wind_numbers(&[calm_over(f64::MIN_POSITIVE)]), [8]);
        assert_eq!(wind_numbers(&[calm_over(f64::NAN)]), [8]);
        // Either level may be the calm one; a calm upper level with a zero lower doesn't.
        assert_eq!(
            wind_numbers(&[turn((1500.0, 10.0, west), (1800.0, 0.4, 0.0))]),
            [8]
        );
        assert!(wind_numbers(&[turn((1500.0, 0.0, west), (1800.0, 0.4, 0.0))]).is_empty());
        // Equal directions don't turn; directions 1e-12 rad apart do.
        assert!(wind_numbers(&[turn((1500.0, 0.1, west), (1800.0, 10.0, west))]).is_empty());
        assert_eq!(
            wind_numbers(&[turn((1500.0, 0.1, 1e-12), (1800.0, 10.0, 0.0))]),
            [8]
        );
        // A span just above the top or just below the ground doesn't; one that reaches a float
        // inside either does.
        let [ground, top] = HEIGHTS_MSL_M;
        let span = |lower: f64, upper: f64| turn((lower, 0.1, 0.0), (upper, 10.0, west));
        assert!(wind_numbers(&[span(top, 3000.0)]).is_empty());
        assert!(wind_numbers(&[span(above(top), 3000.0)]).is_empty());
        assert_eq!(wind_numbers(&[span(top.next_down(), 3000.0)]), [8]);
        assert!(wind_numbers(&[span(0.0, ground)]).is_empty());
        assert_eq!(wind_numbers(&[span(0.0, above(ground))]), [8]);
        assert_eq!(wind_numbers(&[span(0.0, 5000.0)]), [8]);
        assert_eq!(
            wind_issue_warnings(&[span(top, 3000.0)], [ground, f64::NAN], at(0.5)).len(),
            1
        );
        assert!(wind_issue_warnings(&[calm_over(0.1)], HEIGHTS_MSL_M, None).is_empty());
        // The warning keeps only the spans that count, lowest first, and quotes the first.
        let spans = [span(top, 3000.0), calm_over(0.1), calm_over(0.3)];
        let [warning] = &wind_issue_warnings(&spans, HEIGHTS_MSL_M, at(0.5))[..] else {
            panic!("one warning")
        };
        assert_eq!(
            warning.detail,
            Some(IssueDetail::DirectionTurns {
                turns: vec![spans[1], spans[2]]
            })
        );
        let message = warning.message();
        assert!(
            message.starts_with(
                "issue #8: the wind's direction is interpolated across a span with a level near \
                 calm at one end, between 1500 and 1800 m (4921 and 5906 ft) above sea level (and \
                 one more span). Across the first, the wind goes from 0.1 m/s (0 mph) at 0° to 10.0 m/s (22 mph) \
                 at 270°. Near calm is at most 1.5 m/s (3 mph): light air,"
            ),
            "{message}"
        );
        assert!(
            message.contains("the drift and the apogee may read short or long"),
            "{message}"
        );
        assert!(!message.contains("Mach"), "{message}");
    }

    #[test]
    fn a_tables_turns_reach_the_warning_through_its_wrapper() {
        use hpr_atmos::{LayeredWind, Wind, WindInterpolation, WindLevel, WindModel};
        let levels = vec![
            WindLevel {
                height_msl_m: 1500.0,
                speed_m_s: 0.1,
                direction_from_rad: 0.0,
            },
            WindLevel {
                height_msl_m: 1800.0,
                speed_m_s: 10.0,
                direction_from_rad: 1.5 * std::f64::consts::PI,
            },
        ];
        let polar = LayeredWind::new(levels.clone(), WindInterpolation::SpeedDirection).unwrap();
        let wrapped = WindModel::Layered(polar.clone());
        assert_eq!(wind_numbers(&polar.direction_turns()), [8]);
        assert_eq!(wind_numbers(&wrapped.direction_turns()), [8]);
        // Interpolating the components turns no direction, so never warns.
        let components =
            WindModel::Layered(LayeredWind::new(levels, WindInterpolation::Components).unwrap());
        assert!(wind_numbers(&components.direction_turns()).is_empty());
        let constant = hpr_atmos::ConstantWind::new(0.1, 1.0).unwrap();
        assert!(wind_numbers(&constant.direction_turns()).is_empty());
    }

    #[test]
    fn the_unknown_signs_bear_on_the_flights_path_by_their_names() {
        // M10.1d6 (ADR-201): each of the four is of kind flight, by its number and its name in a
        // record; only #106, which starts at the join, quotes the top speed.
        for (issue, number, name, mach) in [
            (
                KnownIssue::OffAxisCenterOfGravity,
                219,
                "\"off_axis_center_of_gravity\"",
                false,
            ),
            (
                KnownIssue::SinglePodMoment,
                213,
                "\"single_pod_moment\"",
                false,
            ),
            (
                KnownIssue::BodyDampingStation,
                106,
                "\"body_damping_station\"",
                true,
            ),
            (
                KnownIssue::NearCalmWindDirection,
                8,
                "\"near_calm_wind_direction\"",
                false,
            ),
            (
                KnownIssue::TopMachReadsLow,
                1019,
                "\"top_mach_reads_low\"",
                true,
            ),
        ] {
            assert_eq!(issue.number(), number);
            assert_eq!(issue.kind(), IssueKind::Flight);
            assert!(!issue.is_stability());
            assert_eq!(issue.has_mach_condition(), mach, "{number}");
            assert_eq!(serde_json::to_string(&issue).unwrap(), name);
        }
        assert_eq!(KnownIssue::BaseDrag.kind(), IssueKind::Drag);
        // A saved record reads the fast drag warnings back by these names.
        for (issue, name) in [
            (KnownIssue::OgiveWaveDrag, "\"ogive_wave_drag\""),
            (KnownIssue::BaseDragRule, "\"base_drag_rule\""),
            (KnownIssue::SupersonicWholeDrag, "\"supersonic_whole_drag\""),
        ] {
            assert_eq!(issue.kind(), IssueKind::Drag);
            assert!(issue.has_mach_condition());
            assert_eq!(serde_json::to_string(&issue).unwrap(), name);
        }
        assert_eq!(KnownIssue::MarginReadsHigh.kind(), IssueKind::Stability);
        assert_eq!(
            serde_json::to_string(&IssueKind::Flight).unwrap(),
            "\"flight\""
        );
        // A warning keeps its figures through a record, and one saved before them reads back
        // with none.
        let warning = off_axis([2.5e-4, 0.0]).remove(0);
        let json = serde_json::to_string(&warning).unwrap();
        assert!(json.contains("\"detail\""), "{json}");
        assert_eq!(
            serde_json::from_str::<IssueWarning>(&json).unwrap(),
            warning
        );
        let mut old = warning.clone();
        old.detail = None;
        let old_json = serde_json::to_string(&old).unwrap();
        assert!(!old_json.contains("detail"), "{old_json}");
        assert_eq!(
            serde_json::from_str::<IssueWarning>(&old_json).unwrap(),
            old
        );
        assert_eq!(NEAR_CALM_WIND_M_S, 1.5);
    }

    /// A warning's US units are the exact definitions, whole feet and miles per hour, and never
    /// print `-0`.
    #[test]
    fn a_warnings_us_units_are_exact() {
        assert_eq!(whole(304.8 / FOOT_M), "1000");
        assert_eq!(whole(1609.344 / 3600.0 * 3600.0 / MILE_M), "1");
        assert_eq!(whole(-0.4), "0");
        assert_eq!(whole(-0.6), "-1");
        assert_eq!(tenth(-0.04), "0.0");
        assert_eq!(tenth(-0.06), "-0.1");
    }

    fn rail_button(screw_height_m: f64) -> Part {
        Part::RailButton(hpr_design::RailButton {
            outer_diameter_m: 0.0097,
            inner_diameter_m: 0.006,
            height_m: 0.008,
            base_height_m: 0.002,
            flange_height_m: 0.002,
            screw_height_m,
            angle_rad: 0.0,
            count: 2,
            spacing_m: 0.3,
            material: wood(),
        })
    }

    #[test]
    fn every_fin_set_warns_of_its_edges_and_its_junction_at_any_speed() {
        for section in [
            FinCrossSection::Square,
            FinCrossSection::Rounded,
            FinCrossSection::Airfoil,
        ] {
            for mach in [0.0, 0.3, 0.9] {
                // Past Mach 0.8 base drag (#68) joins them.
                let want: &[u32] = if mach > 0.8 {
                    &[68, 858, 69]
                } else {
                    &[858, 69]
                };
                let found = numbers(&[fins(section)], mach);
                assert_eq!(found, want, "{section:?} at Mach {mach}");
            }
        }
        // A body with no fins meets neither.
        assert!(numbers(&[nose(NoseShape::Conical {})], 0.3).is_empty());
        // A tube fin set's walls are charged as square-edged fins; its drag is #228's too.
        let tubes = Part::TubeFinSet(hpr_design::TubeFinSet {
            count: 6,
            length_m: 0.1,
            outer_radius_m: 0.01,
            thickness_m: 0.001,
            base_angle_rad: 0.0,
            material: wood(),
        });
        assert_eq!(numbers(&[tubes], 0.3), [858, 69, 228]);
        // Each lists its fin sets by id.
        let parts = [
            fins(FinCrossSection::Square),
            nose(NoseShape::Conical {}),
            fins(FinCrossSection::Rounded),
        ];
        let ids = ["fins-a", "nose", "fins-b"];
        for warning in issue_warnings(ids.into_iter().zip(&parts), at(0.3)) {
            assert_eq!(warning.parts, ["fins-a", "fins-b"], "{:?}", warning.issue);
        }
    }

    #[test]
    fn the_junction_warning_adds_its_low_side_just_past_mach_0_8() {
        let message = |mach: f64| {
            IssueWarning {
                issue: KnownIssue::FinInterferenceDrag,
                max_mach: at(mach).unwrap_or_else(|| unreachable!()),
                parts: vec!["fins".to_owned()],
                detail: None,
            }
            .message()
        };
        let low_side = "Near Mach 1 and above";
        assert!(!message(FIN_JUNCTION_HIGH_TOP_MACH).contains(low_side));
        assert!(message(above(FIN_JUNCTION_HIGH_TOP_MACH)).contains(low_side));
        assert!(message(f64::NAN).contains(low_side));
        // Both leanings below it, and #484 by number.
        let below = message(0.3);
        for needle in [
            "So leaving it out reads high: the apogee, top speed and drift read low",
            "(#484). So their drag may read low: the apogee and top speed read high",
            "This flight reaches Mach 0.30",
        ] {
            assert!(below.contains(needle), "{needle:?}: {below}");
        }
    }

    #[test]
    fn a_square_trailing_edge_warns_just_past_mach_1() {
        let square = [fins(FinCrossSection::Square)];
        assert_eq!(numbers(&square, SUPERSONIC_DRAG_MACH), [68, 858, 69]);
        assert_eq!(
            numbers(&square, above(SUPERSONIC_DRAG_MACH)),
            [68, 70, 858, 69, 1514, 1513]
        );
        assert_eq!(numbers(&square, f64::NAN), [68, 70, 858, 69, 1514, 1513]);
        // A rounded trailing edge takes half the square's base drag, which #858's warning says
        // no measurement backs; an airfoil's takes none.
        for section in [FinCrossSection::Rounded, FinCrossSection::Airfoil] {
            assert!(
                !numbers(&[fins(section)], 3.0).contains(&1514),
                "{section:?}"
            );
        }
    }

    #[test]
    fn a_rail_buttons_screw_head_above_zero_warns_at_any_speed() {
        assert!(numbers(&[rail_button(0.0)], 0.3).is_empty());
        for height_m in [1e-12, 0.002, f64::NAN] {
            assert_eq!(numbers(&[rail_button(height_m)], 0.3), [870], "{height_m}");
            assert_eq!(numbers(&[rail_button(height_m)], 0.0), [870], "{height_m}");
        }
        let parts = [rail_button(0.0), rail_button(0.002)];
        let ids = ["flush", "proud"];
        let warnings = issue_warnings(ids.into_iter().zip(&parts), at(0.3));
        assert_eq!(warnings[0].parts, ["proud"]);
    }

    /// Hoerner's flat-plate layer, at three of the excrescence note's points (§1's table, which
    /// prints a tenth of a millimeter): 15.40 mm 1 m from the nose at 150 m/s (the table's 15.4),
    /// 13.95 mm at 300 m/s (its 14.0), and 4.54 mm at 0.27 m and 300 m/s (its 4.5).
    #[test]
    fn the_layer_is_hoerners_flat_plate_law_at_the_notes_points() {
        for (x_m, speed_m_s, mm) in [
            (1.0, 150.0, 15.40),
            (1.0, 300.0, 13.95),
            (0.27, 300.0, 4.54),
        ] {
            let found = boundary_layer_thickness_m(x_m, speed_m_s) * 1000.0;
            assert!(
                (found - mm).abs() < 0.005,
                "{x_m} m at {speed_m_s} m/s: {found} mm"
            );
        }
        assert_eq!(boundary_layer_thickness_m(1.0, 0.0), f64::INFINITY);
        assert_eq!(boundary_layer_thickness_m(0.0, 100.0), 0.0);
        assert!(boundary_layer_thickness_m(f64::NAN, 100.0).is_nan());
        assert!(boundary_layer_thickness_m(-1.0, 100.0).is_nan());
        assert!((sea_level_sound_speed_m_s() - 340.294).abs() < 1e-3);
    }

    /// The synthetic design with a tube of `radius_m` appended aft of its airframe, and the
    /// tube's station.
    fn tailed(radius_m: f64) -> (Layout, f64) {
        let mut rocket = buttonless();
        let mut tail = rocket.stages[0].components[1].clone();
        tail.id = "tail".to_owned();
        tail.children = Vec::new();
        tail.auto = Vec::new();
        tail.part = Part::BodyTube(hpr_design::BodyTube {
            length_m: 0.1,
            outer_radius_m: radius_m,
            thickness_m: 0.001,
            material: wood(),
        });
        rocket.stages[0].components.push(tail);
        let layout = rocket.layout().unwrap_or_else(|error| panic!("{error}"));
        let station_m = layout
            .components
            .iter()
            .find(|component| component.id == "tail")
            .map_or(f64::NAN, |component| component.fore_station_m);
        (layout, station_m)
    }

    fn step_parts(layout: &Layout, mach: f64) -> Option<Vec<String>> {
        layout_issue_warnings(layout, at(mach))
            .into_iter()
            .find(|warning| warning.issue == KnownIssue::StepDrag)
            .map(|warning| warning.parts)
    }

    #[test]
    fn a_step_up_warns_at_any_height_and_a_level_joint_never() {
        let airframe_m = 0.02815;
        let (level, _) = tailed(airframe_m);
        assert_eq!(step_parts(&level, 0.3), None);
        assert_eq!(step_parts(&level, f64::NAN), None);
        for rise_m in [1e-9, 0.0005, 0.02] {
            let (up, _) = tailed(airframe_m + rise_m);
            assert_eq!(
                step_parts(&up, 0.3),
                Some(vec!["tail".to_owned()]),
                "{rise_m}"
            );
            assert_eq!(
                step_parts(&up, 2.0),
                Some(vec!["tail".to_owned()]),
                "{rise_m}"
            );
        }
        // No top Mach number, no warning.
        let (up, _) = tailed(airframe_m + 0.001);
        assert!(
            !layout_issue_warnings(&up, None)
                .iter()
                .any(|warning| warning.issue == KnownIssue::StepDrag)
        );
    }

    #[test]
    fn a_step_down_warns_only_inside_the_layer_at_the_top_speed() {
        let airframe_m = 0.02815;
        let (_, station_m) = tailed(airframe_m);
        for mach in [0.3, 0.9] {
            let layer_m = boundary_layer_thickness_m(station_m, mach * sea_level_sound_speed_m_s());
            assert!(layer_m > 0.005 && layer_m < airframe_m, "{layer_m}");
            let (inside, _) = tailed(airframe_m - layer_m * (1.0 - 1e-6));
            assert_eq!(
                step_parts(&inside, mach),
                Some(vec!["tail".to_owned()]),
                "{mach}"
            );
            let (outside, _) = tailed(airframe_m - layer_m * (1.0 + 1e-6));
            assert_eq!(step_parts(&outside, mach), None, "{mach}");
            // A faster flight's layer is thinner, so the step just inside it at this speed is
            // outside it at twice the speed.
            assert_eq!(step_parts(&inside, 2.0 * mach), None, "{mach}");
        }
        // A 0.5 mm step down is inside the layer at any speed the envelope holds; a broken speed
        // warns of a step down of any height.
        let (band, _) = tailed(airframe_m - 0.0005);
        assert_eq!(step_parts(&band, 3.5), Some(vec!["tail".to_owned()]));
        let (deep, _) = tailed(0.005);
        assert_eq!(step_parts(&deep, 0.9), None);
        assert_eq!(step_parts(&deep, f64::NAN), Some(vec!["tail".to_owned()]));
    }

    /// The synthetic design with two pods, each holding body tubes 0.2 m long of `radii_m` in
    /// turn (`pod-tube`, then `pod-tube-1`), and the station of the pod's front.
    fn pod_with_tubes(radii_m: &[f64]) -> (Layout, f64) {
        let mut rocket = buttonless();
        let airframe = &mut rocket.stages[0].components[1];
        let mut pods = airframe.children[0].clone();
        pods.id = "pods".to_owned();
        pods.part = Part::PodSet(hpr_design::PodSet {
            count: 2,
            radial_offset_m: 0.05,
            angle_rad: 0.3,
        });
        pods.position = Some(hpr_design::Position::Top { aft_offset_m: 0.1 });
        pods.motor_mount = None;
        pods.children = Vec::new();
        for (k, &outer_radius_m) in radii_m.iter().enumerate() {
            let mut tube = airframe.clone();
            tube.id = if k == 0 {
                "pod-tube".to_owned()
            } else {
                format!("pod-tube-{k}")
            };
            tube.children = Vec::new();
            tube.part = Part::BodyTube(hpr_design::BodyTube {
                length_m: 0.2,
                outer_radius_m,
                thickness_m: 0.001,
                material: wood(),
            });
            pods.children.push(tube);
        }
        airframe.children.push(pods);
        let layout = rocket.layout().unwrap_or_else(|error| panic!("{error}"));
        let front_m = layout
            .components
            .iter()
            .find(|component| component.id == "pod-tube")
            .map_or(f64::NAN, |component| component.fore_station_m);
        (layout, front_m)
    }

    #[test]
    fn a_pod_steps_from_its_own_parts_and_takes_its_layer_from_its_own_front() {
        // A pod's tube a hair under the airframe's radius: behind the airframe it would be a
        // step down well inside the layer.
        let (near, _) = pod_with_tubes(&[0.028]);
        assert_eq!(step_parts(&near, 0.3), None);
        // A step down between the pod's tubes half again the layer 0.2 m from the pod's front is
        // outside it, though inside the thicker layer that far from the nose's tip; one half the
        // layer is inside it.
        let mach = 0.3;
        let speed_m_s = mach * sea_level_sound_speed_m_s();
        let own_m = boundary_layer_thickness_m(0.2, speed_m_s);
        let (_, front_m) = pod_with_tubes(&[0.01, 0.01]);
        let from_tip_m = boundary_layer_thickness_m(front_m + 0.2, speed_m_s);
        assert!(from_tip_m > 1.5 * own_m, "{from_tip_m} {own_m}");
        let (outside, _) = pod_with_tubes(&[0.01, 0.01 - 1.5 * own_m]);
        assert_eq!(step_parts(&outside, mach), None);
        let (inside, _) = pod_with_tubes(&[0.01, 0.01 - 0.5 * own_m]);
        assert_eq!(
            step_parts(&inside, mach),
            Some(vec!["pod-tube-1".to_owned()])
        );
    }

    #[test]
    fn a_pods_first_body_part_is_no_step() {
        // The pod's tube starts its own chain: its front is no step from the airframe.
        let layout = podded(2, 0.05, false);
        assert_eq!(step_parts(&layout, 0.3), None);
        // Nor is the nose's tip, the airframe's front.
        let plain = buttonless()
            .layout()
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(step_parts(&plain, 0.3), None);
    }

    fn base_numbers(extra: Option<Part>) -> Vec<(u32, Vec<String>)> {
        let aero = synthetic_aero(extra);
        boattail_base_issue_warnings(&[&aero], at(0.3))
            .into_iter()
            .map(|warning| (warning.number(), warning.parts))
            .collect()
    }

    /// A conical transition from the synthetic airframe's radius down to `aft_radius_m` over
    /// `length_m`.
    fn tail_cone(length_m: f64, aft_radius_m: f64) -> Part {
        Part::Transition(Transition {
            shape: NoseShape::Conical {},
            clipped: false,
            length_m,
            fore_radius_m: 0.02815,
            aft_radius_m,
            wall: Wall::Filled {},
            fore_shoulder: None,
            aft_shoulder: None,
            material: wood(),
        })
    }

    #[test]
    fn a_base_the_boattail_rule_relieves_warns_and_a_plain_one_never() {
        assert_eq!(base_numbers(None), []);
        // A 7° boattail to a base three quarters its width: the rule relieves the base.
        assert_eq!(
            base_numbers(Some(tail_cone(0.06, 0.021))),
            [(1572, vec!["tail".to_owned()])]
        );
        // A step down is a boattail of no length, fully separated: no relief.
        let step_down = Part::BodyTube(hpr_design::BodyTube {
            length_m: 0.1,
            outer_radius_m: 0.02,
            thickness_m: 0.001,
            material: wood(),
        });
        assert_eq!(base_numbers(Some(step_down)), []);
        // A boattail to a point leaves no base.
        assert_eq!(base_numbers(Some(tail_cone(0.1, 0.0))), []);
        // A tube behind the boattail fades its hold on the flow over the boattail's fall in
        // diameter, 14.3 mm here: a shorter tube keeps part of the relief, a longer one none.
        let behind = |length_m: f64, outer_radius_m: f64| {
            let tube = Part::BodyTube(hpr_design::BodyTube {
                length_m,
                outer_radius_m,
                thickness_m: 0.001,
                material: wood(),
            });
            let aero = aero_with(vec![tail_cone(0.06, 0.021), tube]);
            boattail_base_issue_warnings(&[&aero], at(0.3))
                .into_iter()
                .map(|warning| warning.parts)
                .collect::<Vec<_>>()
        };
        assert_eq!(behind(0.005, 0.021), [["tail-1"]]);
        assert!(behind(0.05, 0.021).is_empty());
        // A step down behind it, 22 mm in diameter, fades the boattail's hold as well, and its
        // corner, a fully separated boattail of no length, leaves the base a ratio of exactly 1.
        assert!(behind(0.005, 0.01).is_empty());
        // Two vehicles with the same base warn once; none without a top Mach number.
        let aero = synthetic_aero(Some(tail_cone(0.06, 0.021)));
        let twice = boattail_base_issue_warnings(&[&aero, &aero], at(0.3));
        assert_eq!(twice.len(), 1);
        assert_eq!(twice[0].parts, ["tail"]);
        assert!(boattail_base_issue_warnings(&[&aero], None).is_empty());
        // A sustainer's own boattailed base warns behind a stack whose base has none.
        let stack = synthetic_aero(None);
        let flown = boattail_base_issue_warnings(&[&stack, &aero], at(0.3));
        assert_eq!(flown.len(), 1);
        assert_eq!(flown[0].parts, ["tail"]);
    }

    #[test]
    fn the_friction_warning_names_the_finish_issues() {
        let message = friction_issue_warnings(at(0.3))[0].message();
        for needle in [
            "on a 1 m rocket (#585).",
            "so its friction reads low (#782): the apogee and top speed read high",
            "If this surface is that smooth, the apogee, top speed and drift read low",
        ] {
            assert!(message.contains(needle), "{needle:?}: {message}");
        }
    }

    #[test]
    fn the_edge_warning_names_614_and_each_side() {
        let message = IssueWarning {
            issue: KnownIssue::FinEdgeDrag,
            max_mach: at(0.3).unwrap_or_else(|| unreachable!()),
            parts: vec!["fins".to_owned()],
            detail: None,
        }
        .message();
        for needle in [
            "(#614 sizes them against real flights)",
            "Where the drag reads high, the apogee, top speed and drift read low",
            "Where the drag reads low, the apogee and top speed read high",
        ] {
            assert!(message.contains(needle), "{needle:?}: {message}");
        }
        // It holds at any speed, so it doesn't quote the flight's.
        assert!(!message.contains("This flight reaches"), "{message}");
    }

    #[test]
    fn each_drag_message_says_which_numbers_lean_and_m10_2b13s_say_both_sides() {
        let low = "the apogee, top speed and drift read low, and the flutter margin and largest \
                   dynamic pressure look better than they are";
        let high = "the apogee and top speed read high, and where a fixed delay fires soon after \
                    apogee the deployment speed reads low";
        let message = |issue: KnownIssue| {
            IssueWarning {
                issue,
                max_mach: at(1.6).unwrap_or_else(|| unreachable!()),
                parts: vec!["part".to_owned()],
                detail: None,
            }
            .message()
        };
        // Drag that reads high on its own, then drag that may read low beside it or alone.
        assert!(message(KnownIssue::StepDrag).contains(low));
        for issue in [
            KnownIssue::FinEdgeDrag,
            KnownIssue::FinInterferenceDrag,
            KnownIssue::BoattailBaseDrag,
        ] {
            let text = message(issue);
            assert!(
                text.contains(low) && text.contains(high),
                "{issue:?}: {text}"
            );
        }
        for issue in [
            KnownIssue::SquareTrailingEdgeDrag,
            KnownIssue::RailButtonScrewDrag,
        ] {
            assert!(message(issue).contains(high), "{issue:?}");
        }
        // #1514 quotes its measurements as how far the rule reads below them.
        let square = message(KnownIssue::SquareTrailingEdgeDrag);
        assert!(
            square.contains("That reads 21% to 61% below two-dimensional bases")
                && square.contains("about 42% below the X-15's blunt fin"),
            "{square}"
        );
        // Mach 1.077: 0.25/M against Hoerner's 0.59 to 0.72 and Love's estimates, 0.43 to 0.49.
        let below = |measured: f64| 100.0 * (1.0 - 0.25 / 1.077 / measured);
        assert_eq!((below(0.43).floor(), below(0.72).ceil()), (46.0, 68.0));
        assert!(
            square.contains("Near Mach 1.1, where two sources disagree, it reads about 46% to 68%"),
            "{square}"
        );
    }

    const LOW: &str = "the apogee, top speed and drift read low, and the flutter margin and \
                       largest dynamic pressure look better than they are";
    const HIGH: &str = "the apogee and top speed read high, and where a fixed delay fires soon \
                        after apogee the deployment speed reads low";

    /// The message of `issue`'s warning on a flight whose top Mach number is `mach`.
    fn message_at(issue: KnownIssue, mach: f64) -> String {
        IssueWarning {
            issue,
            max_mach: at(mach).unwrap_or_else(|| unreachable!()),
            parts: Vec::new(),
            detail: None,
        }
        .message()
    }

    #[test]
    fn the_fast_drag_edges_are_the_issues_numbers() {
        assert_eq!(BASE_RULE_HIGH_MACH, 0.5);
        assert_eq!(OGIVE_WAVE_DRAG_LOW_MACH, 1.98);
        assert_eq!(FINNED_DRAG_HIGH_TOP_MACH, 1.077);
        assert_eq!(TOP_MACH_LOW_PERCENT, 0.235);
    }

    #[test]
    fn an_ogive_nose_or_shoulder_meets_706_just_past_mach_1() {
        let shoulder = |shape: NoseShape, fore_radius_m: f64, aft_radius_m: f64| {
            Part::Transition(Transition {
                shape,
                clipped: false,
                length_m: 0.2,
                fore_radius_m,
                aft_radius_m,
                wall: Wall::Filled {},
                fore_shoulder: None,
                aft_shoulder: None,
                material: wood(),
            })
        };
        let ogives = [
            nose(NoseShape::TANGENT_OGIVE),
            nose(NoseShape::Ogive { radius_ratio: 2.0 }),
            shoulder(NoseShape::TANGENT_OGIVE, 0.03, 0.05),
        ];
        for part in &ogives {
            let parts = std::slice::from_ref(part);
            assert!(!numbers(parts, SUPERSONIC_DRAG_MACH).contains(&706));
            assert!(numbers(parts, above(SUPERSONIC_DRAG_MACH)).contains(&706));
            assert!(numbers(parts, f64::NAN).contains(&706));
        }
        // Other noses, and an ogive transition that narrows (a boattail), never meet it.
        for part in [
            nose(NoseShape::Conical {}),
            nose(NoseShape::VON_KARMAN),
            shoulder(NoseShape::TANGENT_OGIVE, 0.05, 0.03),
            shoulder(NoseShape::Conical {}, 0.03, 0.05),
        ] {
            assert!(!numbers(&[part], 3.0).contains(&706));
        }
        // Each ogive is listed by id.
        let warnings = issue_warnings(["n", "s"].into_iter().zip(&ogives[1..]), at(2.0));
        let ogive = warnings
            .iter()
            .find(|warning| warning.issue == KnownIssue::OgiveWaveDrag)
            .unwrap_or_else(|| unreachable!());
        assert_eq!(ogive.parts, ["n", "s"]);
    }

    #[test]
    fn the_ogive_warning_names_616_and_adds_its_low_side_just_past_mach_1_98() {
        let high_side = "28% at Mach 1.44 on a 2.93:1 nose, and 38% at Mach 1.98 on a 5.75:1 \
                         one (#616 will score it). So ";
        let low_side = "From Mach 1.98 a 3:1 nose reads 2% to 3% under a measured one, within its \
                        uncertainty, and 6% to 7% under theory at Mach 3. There the drag may read \
                        low: ";
        let at_edge = message_at(KnownIssue::OgiveWaveDrag, OGIVE_WAVE_DRAG_LOW_MACH);
        assert!(at_edge.contains(&format!("{high_side}{LOW}")), "{at_edge}");
        assert!(!at_edge.contains(low_side), "{at_edge}");
        assert!(!at_edge.contains(HIGH), "{at_edge}");
        for mach in [above(OGIVE_WAVE_DRAG_LOW_MACH), f64::NAN] {
            let past = message_at(KnownIssue::OgiveWaveDrag, mach);
            assert!(past.contains(&format!("{high_side}{LOW}")), "{past}");
            assert!(past.contains(&format!("{low_side}{HIGH}")), "{past}");
        }
    }

    #[test]
    fn every_flight_on_hprs_drag_meets_913_and_none_without_a_top_mach() {
        for motor_burned in [true, false] {
            let warnings = base_rule_issue_warnings(at(0.1), motor_burned);
            let numbers: Vec<u32> = warnings.iter().map(IssueWarning::number).collect();
            assert_eq!(numbers, [913]);
            assert!(warnings[0].parts.is_empty());
            assert_eq!(
                warnings[0].detail == Some(IssueDetail::MotorBurned),
                motor_burned
            );
            assert!(base_rule_issue_warnings(None, motor_burned).is_empty());
        }
    }

    #[test]
    fn the_base_rule_warning_adds_its_high_side_just_past_mach_0_5_and_names_633_and_667() {
        let low_side = "it reads 0.017 to 0.040 low against four tests of flat bases held without a \
                        rear sting (a rear sting lowers the base drag measured). So ";
        let high_side = "Past Mach 0.5 it reads high, by 0.024 at Mach 0.71 and 0.035 at 0.82 on a \
                         full-scale base, and by up to 0.101 on others up to Mach 0.9 (#68). So ";
        let powered = [
            format!(
                "put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So \
                 {HIGH}."
            ),
            format!(
                "measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it \
                 may read high: {LOW}"
            ),
        ];
        let message = |mach: f64, motor_burned: bool| {
            base_rule_issue_warnings(at(mach), motor_burned)[0].message()
        };
        for motor_burned in [true, false] {
            let at_edge = message(BASE_RULE_HIGH_MACH, motor_burned);
            assert!(at_edge.contains(&format!("{low_side}{HIGH}")), "{at_edge}");
            assert!(!at_edge.contains(high_side), "{at_edge}");
            for mach in [above(BASE_RULE_HIGH_MACH), f64::NAN] {
                let past = message(mach, motor_burned);
                assert!(past.contains(&format!("{low_side}{HIGH}")), "{past}");
                assert!(past.contains(&format!("{high_side}{LOW}")), "{past}");
            }
            // #633 and #667 only where a motor burned.
            for mach in [0.3, 0.9] {
                let text = message(mach, motor_burned);
                for needle in &powered {
                    assert_eq!(
                        text.contains(needle.as_str()),
                        motor_burned,
                        "{needle}: {text}"
                    );
                }
                assert_eq!(text.contains("#633"), motor_burned, "{text}");
                assert_eq!(text.contains("#667"), motor_burned, "{text}");
            }
            // Its message turns at a Mach number, so it quotes the flight's.
            assert!(
                at_edge.contains("This flight reaches Mach 0.50"),
                "{at_edge}"
            );
        }
    }

    #[test]
    fn every_rocket_past_mach_1_meets_1513_and_none_at_mach_1() {
        assert!(!numbers(&[], SUPERSONIC_DRAG_MACH).contains(&1513));
        assert_eq!(numbers(&[], above(SUPERSONIC_DRAG_MACH)), [68, 1513]);
        assert_eq!(numbers(&[], f64::NAN), [68, 1513]);
    }

    #[test]
    fn the_whole_drag_warning_takes_its_low_side_from_678_to_mach_1_077_and_the_finner_past_it() {
        let high_side = "read 10.1% high at Mach 1.08 against its free flights. Its wedge fins, \
                         which HPR Sim can't draw, took published figures, whose spread puts that \
                         from 9.5% low to 17.1% high. The cause is not found. Where the drag \
                         reads high, ";
        let low_side = "From Mach 1.83 to 3.15 it read 16.5% to 21.3% low, so there ";
        let rasaero = "On RocketPy's Calisto on its 2018 fins, HPR Sim's drag read 10.1% below \
                       RASAero II's at Mach 1.05 and 5.1% to 14.9% below from Mach 1.2 to 2, a \
                       code's curve that no measurement checks (#678)";
        let message = |mach: f64| message_at(KnownIssue::SupersonicWholeDrag, mach);
        // Just past Mach 1 and at the Basic Finner's edge, #678 gives the low side.
        for mach in [above(SUPERSONIC_DRAG_MACH), FINNED_DRAG_HIGH_TOP_MACH] {
            let text = message(mach);
            assert!(text.contains(&format!("{high_side}{LOW}")), "{text}");
            assert!(!text.contains(low_side), "{text}");
            assert!(
                text.contains(&format!("{rasaero}. So it may read low: {HIGH}")),
                "{text}"
            );
        }
        // Past it the Basic Finner's own low side does, and #678 is named without a second one.
        for mach in [above(FINNED_DRAG_HIGH_TOP_MACH), f64::NAN] {
            let past = message(mach);
            assert!(past.contains(&format!("{high_side}{LOW}")), "{past}");
            assert!(past.contains(&format!("{low_side}{HIGH}")), "{past}");
            assert!(past.contains(rasaero), "{past}");
            assert_eq!(past.matches(HIGH).count(), 1, "{past}");
        }
    }

    #[test]
    fn the_transonic_base_warning_names_635_and_709() {
        let message = message_at(KnownIssue::BaseDrag, 0.9);
        for needle in [
            "HPR Sim's formulas worked by hand read the whole drag 19% to 38% high from Mach 0.8 \
             to 1.2. It peaks at Mach 1.08, not 1.04 to 1.05 (#635).",
            "What that does to a real flight's apogee is not yet sized (#709).",
            "So the apogee, top speed and drift read low",
        ] {
            assert!(message.contains(needle), "{needle:?}: {message}");
        }
    }

    #[test]
    fn the_square_trailing_edge_warning_names_622() {
        let message = message_at(KnownIssue::SquareTrailingEdgeDrag, 2.0);
        assert!(
            message.contains(
                "(#622 will size what that does to a whole rocket's drag). Near Mach 1.1, where \
                 two sources disagree, it reads about 46% to 68% below them. So the drag reads \
                 low: "
            ),
            "{message}"
        );
    }

    #[test]
    fn every_flight_meets_1019_whatever_its_speed_and_none_without_a_top_mach() {
        for mach in [0.05, 0.5, 3.0, f64::NAN] {
            let warnings = top_mach_issue_warnings(at(mach));
            assert_eq!(warnings.len(), 1);
            assert_eq!(warnings[0].number(), 1019);
            assert!(warnings[0].parts.is_empty());
            assert_eq!(warnings[0].issue.kind(), IssueKind::Flight);
        }
        assert!(top_mach_issue_warnings(None).is_empty());
        let message = top_mach_issue_warnings(at(0.79))[0].message();
        for needle in [
            "read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to \
             0.235%, while their top speeds agreed within 0.052%.",
            "may read low by as much or more.",
            "This flight reaches Mach 0.79",
        ] {
            assert!(message.contains(needle), "{needle:?}: {message}");
        }
    }

    /// The figures #1019's warning quotes are the committed report's: the largest gap among its
    /// whole flights' top Mach numbers, how many read low, and how close their top speeds agree.
    #[test]
    fn the_top_mach_gap_is_the_reports_largest_and_the_speeds_agree_closer() {
        let report = include_str!("../../../validation/reports/latest.md");
        // A row: `| flight-<case> | <metric> | hpr | reference | <error>% | ...`. The error is
        // taken from the two values, not the printed percent, so each figure rounds outward.
        let errors = |metric: &str| -> Vec<f64> {
            report
                .lines()
                .filter_map(|line| {
                    let cells: Vec<&str> = line.split('|').map(str::trim).collect();
                    let ours = cells.get(1)?.starts_with("flight-") && cells.get(2)? == &metric;
                    let value = |at: usize| cells.get(at)?.parse::<f64>().ok();
                    ours.then(|| Some((value(3)? / value(4)? - 1.0) * 100.0))?
                })
                .collect()
        };
        let mach = errors("max_mach");
        assert_eq!(mach.len(), 9, "{mach:?}");
        assert_eq!(mach.iter().filter(|e| **e < 0.0).count(), 8, "{mach:?}");
        let lowest = mach.iter().copied().fold(f64::INFINITY, f64::min);
        // Away from zero, to the message's three decimals.
        let lowest = (lowest * 1000.0).floor() / 1000.0;
        assert_eq!(lowest, -TOP_MACH_LOW_PERCENT, "{mach:?}");
        let speed = errors("max_speed_m_s");
        assert_eq!(speed.len(), 9, "{speed:?}");
        let widest = speed.iter().map(|e| e.abs()).fold(0.0, f64::max);
        let widest = (widest * 1000.0).ceil() / 1000.0;
        assert_eq!(widest, 0.052, "{speed:?}");
        assert!(
            message_at(KnownIssue::TopMachReadsLow, 1.0).contains(&format!(
                "by up to {TOP_MACH_LOW_PERCENT}%, while their top speeds agreed within {widest}%"
            ))
        );
    }

    #[test]
    fn a_streamer_past_its_fit_names_the_range_it_is_furthest_past() {
        // #1264 (ADR-431): each range is inclusive at both ends; past one or more, the furthest
        // by its ratio to the nearer end is named, and the rest counted. A NaN is past.
        use StreamerModel::{Filippone, OpenRocket};
        let of = |model, shape: [f64; 3], speed_m_s: f64| {
            StreamerPastFit::of("Drogue", model, shape, Some((speed_m_s, speed_m_s)))
        };
        let inside = [0.5, 0.1, 0.04];
        assert_eq!(of(Filippone, inside, 10.0), None);
        assert_eq!(of(Filippone, inside, 18.9), None);
        assert_eq!(of(Filippone, inside, 6.0), None);
        let just = of(Filippone, inside, 18.9 + 1e-9).unwrap();
        assert_eq!((just.quantity, just.others), (StreamerQuantity::Speed, 0));
        // How far is rounded outward: just past the top never reads as on it.
        assert!(
            just.sentence().contains(", 1.01 times the top of"),
            "{}",
            just.sentence()
        );
        assert!(of(Filippone, inside, 6.0 - 1e-9).is_some());
        // The fastest speed is checked against the top and the slowest against the bottom, the
        // speed counted once, by the end it is furthest past.
        let between = |slowest_m_s: f64, fastest_m_s: f64| {
            StreamerPastFit::of(
                "Drogue",
                Filippone,
                inside,
                Some((slowest_m_s, fastest_m_s)),
            )
        };
        assert_eq!(between(6.0, 18.9), None);
        let slowest = between(3.0, 10.0).unwrap();
        assert_eq!(
            (slowest.quantity, slowest.value),
            (StreamerQuantity::Speed, 3.0)
        );
        let fastest = between(10.0, 25.0).unwrap();
        assert_eq!(fastest.value, 25.0);
        let both = between(3.0, 25.0).unwrap();
        assert_eq!((both.value, both.others), (3.0, 0));
        // With no speed seen, only the shape is checked.
        assert_eq!(StreamerPastFit::of("Drogue", Filippone, inside, None), None);
        // The large-streamer note's 6 × 72 in streamer at 26.9 m/s: past the areas by 3.72 times
        // and the speeds by 1.42, so the area is named and the speed counted.
        let six_by_72 = [72.0 * 0.0254, 6.0 * 0.0254, 0.0398];
        let large = of(Filippone, six_by_72, 26.9).unwrap();
        assert_eq!(large.quantity, StreamerQuantity::PlanformArea);
        assert_eq!(large.others, 1);
        assert_eq!(
            large.sentence(),
            "The streamer `Drogue` flies Carruthers and Filippone's correlation with its planform \
             area at 0.279 m² (432 in²), 3.72 times the top of the 0.025 to 0.075 m² it was fitted \
             over. It is past one more of its ranges."
        );
        // On appendix C the same streamer at 51.5 m/s is past the width, length and speed, the
        // speed furthest.
        let appendix = of(OpenRocket, six_by_72, 51.5).unwrap();
        assert_eq!(
            (appendix.quantity, appendix.others),
            (StreamerQuantity::Speed, 2)
        );
        // Under the bottom: 3 m/s is half of 6.
        let slow = of(Filippone, inside, 3.0).unwrap();
        assert_eq!(
            slow.sentence(),
            "The streamer `Drogue` flies Carruthers and Filippone's correlation with its speed at \
             3.0 m/s (10 ft/s), 0.50 of the bottom of the 6.0 to 18.9 m/s it was fitted over."
        );
        let broken = of(Filippone, six_by_72, f64::NAN).unwrap();
        assert_eq!(
            (broken.quantity, broken.others),
            (StreamerQuantity::Speed, 1)
        );
        assert!(
            broken
                .sentence()
                .contains("with its speed at an unknown value, against the 6.0 to 18.9 m/s it"),
            "{}",
            broken.sentence()
        );
        // A fabric past appendix C's 80 g/m² is in its own unit, with ounces per square yard.
        let heavy = of(OpenRocket, [0.5, 0.05, 0.1], 10.0).unwrap();
        assert!(
            heavy
                .sentence()
                .contains("surface density at 100 g/m² (2.95 oz/yd²), 1.25 times"),
            "{}",
            heavy.sentence()
        );
    }

    #[test]
    fn the_past_fits_warning_gives_each_part_the_flight_meets() {
        let warning = |streamers: Vec<StreamerPastFit>, motor_curve_as_measured: bool| {
            past_fits_message(Some(&IssueDetail::PastFits {
                streamers,
                motor_curve_as_measured,
            }))
        };
        let streamer = StreamerPastFit::of(
            "Drogue",
            StreamerModel::Filippone,
            [0.5, 0.1, 0.04],
            Some((30.0, 30.0)),
        )
        .unwrap();
        let only = warning(vec![streamer.clone()], false);
        assert!(only.starts_with("the streamer `Drogue` flies"), "{only}");
        assert!(only.contains("may read either way"), "{only}");
        assert!(!only.contains("motor") && !only.ends_with('.'), "{only}");
        let motor = warning(Vec::new(), true);
        assert!(motor.starts_with("a motor's thrust is flown as its curve was measured"));
        assert!(
            motor.ends_with("burns out below the stand's height, and either way if not"),
            "{motor}"
        );
        assert!(
            motor.contains(
                "the apogee and top speed then read low, the side that flatters a waiver. The \
                 flutter margin reads high"
            ),
            "{motor}"
        );
        assert!(motor.contains(
            "From below it the rail-exit speed reads high, the side that flatters. The apogee and \
             top speed read high, the safe side for a waiver, if the motor burns out below"
        ));
        let both = warning(vec![streamer.clone(), streamer.clone()], true);
        assert!(
            both.contains(" One more streamer is past its fit too. "),
            "{both}"
        );
        assert!(
            both.contains("appendix C too fast. A motor's thrust is flown"),
            "{both}"
        );
        let three = warning(vec![streamer.clone(), streamer.clone(), streamer], false);
        assert!(
            three.contains(" 2 more streamers are past their fits too. "),
            "{three}"
        );
        assert!(past_fits_message(None).starts_with("a streamer flew past"));
    }

    /// Every known issue, each once, in the order declared. A new issue makes [`listed_at`] fail to
    /// compile until it is placed there; it must be listed here too, at that place, or the warning
    /// test never builds it.
    const EVERY_ISSUE: [KnownIssue; 71] = [
        KnownIssue::TransonicNoseDrag,
        KnownIssue::BaseDrag,
        KnownIssue::SharpFinDrag,
        KnownIssue::SteepBoattailDrag,
        KnownIssue::SupersonicPressureDrag,
        KnownIssue::RadiusStepFallback,
        KnownIssue::LongLipFallback,
        KnownIssue::SteepTipFallback,
        KnownIssue::MarginReadsHigh,
        KnownIssue::TransonicCenterOfPressure,
        KnownIssue::SubsonicCenterOfPressure,
        KnownIssue::ForwardSweptFinSlope,
        KnownIssue::SubsonicBoattailDrag,
        KnownIssue::FinSetsAtOneStation,
        KnownIssue::TurbulentFriction,
        KnownIssue::FreeformFinCenterOfPressure,
        KnownIssue::BoosterAirframeDrag,
        KnownIssue::DragFreeSeparatedPart,
        KnownIssue::OffAxisCenterOfGravity,
        KnownIssue::SinglePodMoment,
        KnownIssue::BodyDampingStation,
        KnownIssue::NearCalmWindDirection,
        KnownIssue::FinEdgeDrag,
        KnownIssue::FinInterferenceDrag,
        KnownIssue::SquareTrailingEdgeDrag,
        KnownIssue::RailButtonScrewDrag,
        KnownIssue::StepDrag,
        KnownIssue::BoattailBaseDrag,
        KnownIssue::OgiveWaveDrag,
        KnownIssue::BaseDragRule,
        KnownIssue::SupersonicWholeDrag,
        KnownIssue::TopMachReadsLow,
        KnownIssue::FinSetBehindAnother,
        KnownIssue::TubeFinDrag,
        KnownIssue::TubeFinNormalForce,
        KnownIssue::FinBodyCarryover,
        KnownIssue::SupersonicFlare,
        KnownIssue::SupersonicBoattailOrBluntTip,
        KnownIssue::ImportedNormalForceTable,
        KnownIssue::ShoulderOutOfPlace,
        KnownIssue::CanopyDragAtSpeed,
        KnownIssue::AirframeDragUnderDevice,
        KnownIssue::PleatedStreamer,
        KnownIssue::PastItsFit,
        KnownIssue::DroppedPartUnchecked,
        KnownIssue::PushDirectionAssumed,
        KnownIssue::OpeningLoadUnmeasured,
        KnownIssue::StageCenterInertia,
        KnownIssue::ParallelStageInertia,
        KnownIssue::AssumedStandPressure,
        KnownIssue::NoRailGuides,
        KnownIssue::MotorLitAfterApogee,
        KnownIssue::UnstableSustainer,
        KnownIssue::OffRailAngleOfAttack,
        KnownIssue::DryProfileAir,
        KnownIssue::WindTableNearGround,
        KnownIssue::SubsonicRollDamping,
        KnownIssue::SupersonicRollDamping,
        KnownIssue::EarthRateLeftOut,
        KnownIssue::ThickFinJunctionDrag,
        KnownIssue::PitchDampingReadsLow,
        KnownIssue::BuiltCenterOfGravityOffAxis,
        KnownIssue::RailPlayLeftOut,
        KnownIssue::DrogueBesideMain,
        KnownIssue::DelayFromCurveEnd,
        KnownIssue::LitWithoutApogee,
        KnownIssue::FlareFallback,
        KnownIssue::MarchedCenterOfPressure,
        KnownIssue::ConeTableNearSonic,
        KnownIssue::FillTimeFromLineStretch,
        KnownIssue::OtherShapeFallback,
    ];

    /// Where `issue` sits in [`EVERY_ISSUE`]: a match with no catch-all, so a new issue must be
    /// placed.
    fn listed_at(issue: KnownIssue) -> usize {
        match issue {
            KnownIssue::TransonicNoseDrag => 0,
            KnownIssue::BaseDrag => 1,
            KnownIssue::SharpFinDrag => 2,
            KnownIssue::SteepBoattailDrag => 3,
            KnownIssue::SupersonicPressureDrag => 4,
            KnownIssue::RadiusStepFallback => 5,
            KnownIssue::LongLipFallback => 6,
            KnownIssue::SteepTipFallback => 7,
            KnownIssue::MarginReadsHigh => 8,
            KnownIssue::TransonicCenterOfPressure => 9,
            KnownIssue::SubsonicCenterOfPressure => 10,
            KnownIssue::ForwardSweptFinSlope => 11,
            KnownIssue::SubsonicBoattailDrag => 12,
            KnownIssue::FinSetsAtOneStation => 13,
            KnownIssue::TurbulentFriction => 14,
            KnownIssue::FreeformFinCenterOfPressure => 15,
            KnownIssue::BoosterAirframeDrag => 16,
            KnownIssue::DragFreeSeparatedPart => 17,
            KnownIssue::OffAxisCenterOfGravity => 18,
            KnownIssue::SinglePodMoment => 19,
            KnownIssue::BodyDampingStation => 20,
            KnownIssue::NearCalmWindDirection => 21,
            KnownIssue::FinEdgeDrag => 22,
            KnownIssue::FinInterferenceDrag => 23,
            KnownIssue::SquareTrailingEdgeDrag => 24,
            KnownIssue::RailButtonScrewDrag => 25,
            KnownIssue::StepDrag => 26,
            KnownIssue::BoattailBaseDrag => 27,
            KnownIssue::OgiveWaveDrag => 28,
            KnownIssue::BaseDragRule => 29,
            KnownIssue::SupersonicWholeDrag => 30,
            KnownIssue::TopMachReadsLow => 31,
            KnownIssue::FinSetBehindAnother => 32,
            KnownIssue::TubeFinDrag => 33,
            KnownIssue::TubeFinNormalForce => 34,
            KnownIssue::FinBodyCarryover => 35,
            KnownIssue::SupersonicFlare => 36,
            KnownIssue::SupersonicBoattailOrBluntTip => 37,
            KnownIssue::ImportedNormalForceTable => 38,
            KnownIssue::ShoulderOutOfPlace => 39,
            KnownIssue::CanopyDragAtSpeed => 40,
            KnownIssue::AirframeDragUnderDevice => 41,
            KnownIssue::PleatedStreamer => 42,
            KnownIssue::PastItsFit => 43,
            KnownIssue::DroppedPartUnchecked => 44,
            KnownIssue::PushDirectionAssumed => 45,
            KnownIssue::OpeningLoadUnmeasured => 46,
            KnownIssue::StageCenterInertia => 47,
            KnownIssue::ParallelStageInertia => 48,
            KnownIssue::AssumedStandPressure => 49,
            KnownIssue::NoRailGuides => 50,
            KnownIssue::MotorLitAfterApogee => 51,
            KnownIssue::UnstableSustainer => 52,
            KnownIssue::OffRailAngleOfAttack => 53,
            KnownIssue::DryProfileAir => 54,
            KnownIssue::WindTableNearGround => 55,
            KnownIssue::SubsonicRollDamping => 56,
            KnownIssue::SupersonicRollDamping => 57,
            KnownIssue::EarthRateLeftOut => 58,
            KnownIssue::ThickFinJunctionDrag => 59,
            KnownIssue::PitchDampingReadsLow => 60,
            KnownIssue::BuiltCenterOfGravityOffAxis => 61,
            KnownIssue::RailPlayLeftOut => 62,
            KnownIssue::DrogueBesideMain => 63,
            KnownIssue::DelayFromCurveEnd => 64,
            KnownIssue::LitWithoutApogee => 65,
            KnownIssue::FlareFallback => 66,
            KnownIssue::MarchedCenterOfPressure => 67,
            KnownIssue::ConeTableNearSonic => 68,
            KnownIssue::FillTimeFromLineStretch => 69,
            KnownIssue::OtherShapeFallback => 70,
        }
    }

    /// A summary of Valetudo's first second, calm, from a 5 m rail: a flight with a top Mach
    /// number, no separation and no late ignition, whose fields a test then sets.
    fn short_summary() -> FlightSummary {
        use crate::testing::{design, site};
        let sim = crate::Simulation::new(
            &design("rocketpy-valetudo"),
            "example",
            crate::Environment::standard(site()).unwrap(),
            crate::Rail::vertical(5.0),
            crate::FlightSettings {
                max_time_s: 1.0,
                ..crate::FlightSettings::default()
            },
        )
        .unwrap();
        let mut metrics = crate::metrics::FlightMetrics::new();
        let result = sim.run(&mut metrics).unwrap();
        metrics.summary(&result, sim.environment()).unwrap()
    }

    fn peak(value: f64) -> Option<Peak> {
        Some(Peak {
            value,
            time_s: 1.25,
            height_above_ground_m: 10.0,
        })
    }

    #[test]
    fn an_unstable_sustainer_warns_below_zero() {
        // #670, on each side of zero: a margin just below warns, zero doesn't, a NaN warns; no
        // sustainer, or no top Mach number, none.
        let mut summary = short_summary();
        assert!(summary.min_sustainer_static_margin_cal.is_none());
        assert!(sustainer_issue_warnings(&summary).is_empty());
        for (margin, warns) in [(-0.001, true), (0.0, false), (0.5, false), (f64::NAN, true)] {
            summary.min_sustainer_static_margin_cal = peak(margin);
            let warned = sustainer_issue_warnings(&summary);
            assert_eq!(warned.len(), usize::from(warns), "{margin}");
        }
        summary.min_sustainer_static_margin_cal = peak(-0.256);
        let warned = sustainer_issue_warnings(&summary);
        assert_eq!(warned[0].issue.kind(), IssueKind::Flight);
        assert!(!warned[0].issue.has_mach_condition());
        let message = warned[0].message();
        // The margin rounds down, the side that warns more.
        for needle in [
            "issue #670: the sustainer's static margin falls to -0.26 calibers at 1.25 s",
            "0.15 m (0.49 ft) rod and not off a 1.5 m (4.9 ft) rail",
        ] {
            assert!(message.contains(needle), "{needle:?} not in {message}");
        }
        // A NaN margin says so, rather than printing one.
        summary.min_sustainer_static_margin_cal = peak(f64::NAN);
        let message = sustainer_issue_warnings(&summary)[0].message();
        assert!(
            message.contains("issue #670: the sustainer's static margin is not a number, after"),
            "{message}"
        );
        // Where no margin can be given, a moment slope just above zero warns, with no margin in
        // the message; zero or below doesn't; a NaN does.
        summary.min_sustainer_static_margin_cal = None;
        for (slope, warns) in [(1e-9, true), (0.0, false), (-1.0, false), (f64::NAN, true)] {
            summary.max_sustainer_moment_slope_per_rad = peak(slope);
            let warned = sustainer_issue_warnings(&summary);
            assert_eq!(warned.len(), usize::from(warns), "{slope}");
        }
        summary.max_sustainer_moment_slope_per_rad = peak(0.3);
        let warned = sustainer_issue_warnings(&summary);
        assert_eq!(warned[0].detail, None);
        let message = warned[0].message();
        assert!(
            message.contains(
                "issue #670: the air turns the sustainer away from its path where HPR Sim can \
                 give no static margin, after the stages part: it is unstable"
            ),
            "{message}"
        );
        // The margin at the flight's own Mach number warns by itself, on each side of zero, and
        // leaves the words above to a sustainer unstable at Mach 0. Before, a sustainer stable at
        // Mach 0 and unstable at its own speed didn't meet this issue.
        summary.min_sustainer_flight_margin_cal = peak(-1.105);
        assert_eq!(sustainer_issue_warnings(&summary), warned);
        summary.max_sustainer_moment_slope_per_rad = None;
        for (margin, warns) in [(-0.001, true), (0.0, false), (0.5, false), (f64::NAN, true)] {
            summary.min_sustainer_static_margin_cal = peak(0.21);
            summary.min_sustainer_flight_margin_cal = peak(margin);
            let warned = sustainer_issue_warnings(&summary);
            assert_eq!(warned.len(), usize::from(warns), "{margin}");
        }
        summary.min_sustainer_flight_margin_cal = peak(-1.105);
        let message = sustainer_issue_warnings(&summary)[0].message();
        assert!(
            message.contains(
                "issue #670: the sustainer's margin at the flight's own Mach number falls to \
                 -1.11 calibers at 1.25 s, after the stages part: it is unstable"
            ),
            "{message}"
        );
        summary.min_sustainer_static_margin_cal = peak(-0.256);
        let message = sustainer_issue_warnings(&summary)[0].message();
        assert!(
            message.contains("the sustainer's static margin falls to -0.26 calibers"),
            "{message}"
        );
        summary.max_mach = None;
        assert!(sustainer_issue_warnings(&summary).is_empty());
    }

    #[test]
    fn an_angle_past_five_degrees_off_the_rail_warns() {
        // #1538, on each side of 5°: exactly 5° doesn't warn, just past it does, a NaN does; a
        // flight that never left a rail, or with no top Mach number, none.
        let mut summary = short_summary();
        let calm = summary.max_angle_of_attack_off_rail_rad.unwrap();
        assert!(calm.value < 0.1f64.to_radians(), "{calm:?}");
        assert!(off_rail_issue_warnings(&summary).is_empty());
        for (angle, warns) in [
            (OFF_RAIL_ANGLE_RAD, false),
            (OFF_RAIL_ANGLE_RAD * (1.0 + 1e-12), true),
            (f64::NAN, true),
        ] {
            summary.max_angle_of_attack_off_rail_rad = peak(angle);
            assert_eq!(off_rail_issue_warnings(&summary).len(), usize::from(warns));
        }
        summary.max_angle_of_attack_off_rail_rad = peak(17.26f64.to_radians());
        let warned = off_rail_issue_warnings(&summary);
        assert_eq!(warned[0].issue.kind(), IssueKind::Flight);
        let message = warned[0].message();
        for needle in [
            "issue #1538: the rocket meets the air at 17.3° at 1.25 s, within 1 s of leaving",
            "On RocketPy's thirteen example designs, HPR Sim's is 1.23 to 2.71 times \
             RocketPy's at 9.7°",
        ] {
            assert!(message.contains(needle), "{needle:?} not in {message}");
        }
        // A NaN angle says so, rather than printing one.
        summary.max_angle_of_attack_off_rail_rad = peak(f64::NAN);
        let message = off_rail_issue_warnings(&summary)[0].message();
        assert!(
            message.contains("meets the air at an angle that is not a number at 1.25 s"),
            "{message}"
        );
        summary.max_angle_of_attack_off_rail_rad = None;
        assert!(off_rail_issue_warnings(&summary).is_empty());
        summary.max_angle_of_attack_off_rail_rad = peak(0.5);
        summary.max_mach = None;
        assert!(off_rail_issue_warnings(&summary).is_empty());
    }

    #[test]
    fn a_late_ignitions_message_turns_on_the_second_peak() {
        // #1236: a climb above the apogee says the apogee reads low; one that stays below says
        // so; a NaN top takes the first.
        let warning = |highest_m: f64| IssueWarning {
            issue: KnownIssue::MotorLitAfterApogee,
            max_mach: at(0.5).unwrap(),
            parts: vec!["sustainer-motor-mount".to_owned()],
            detail: Some(IssueDetail::LateIgnitions {
                motors: vec![LateMotor {
                    designation: "I175".to_owned(),
                    ignition_s: 14.04,
                    after_apogee_s: 2.0,
                }],
                apogee_m: 2_134.0,
                highest_m,
            }),
        };
        let above = warning(4_400.0).message();
        assert!(
            above.starts_with(
                "issue #1236: a motor lights after the apogee at 2134 m (7001 ft): I175 at 14.0 \
                 s, 2.0 s after it. The apogee printed is that first peak"
            ),
            "{above}"
        );
        assert!(
            above
                .contains("climbs to 4400 m (14436 ft), above the apogee, so the apogee reads low")
        );
        let below = warning(2_000.0).message();
        assert!(below.contains("rises no higher than 2000 m (6562 ft), below the apogee"));
        assert!(!below.contains("reads low"));
        assert!(
            warning(f64::NAN)
                .message()
                .contains("climbs to an unknown height")
        );
    }

    #[test]
    fn a_summarys_top_takes_the_second_climb() {
        // #1236: a scattered flight's top is its apogee, or the climb after a late ignition if
        // higher; a NaN in either gives a NaN; no apogee, none.
        let mut summary = short_summary();
        let apogee_m = 500.0;
        summary.apogee = Some(crate::metrics::Apogee {
            time_s: 12.0,
            height_above_ground_m: apogee_m,
            gain_m: None,
        });
        assert_eq!(summary_top_m(&summary), Some(apogee_m));
        summary.max_height_after_late_ignition_m = peak(apogee_m + 10.0);
        assert_eq!(summary_top_m(&summary), Some(apogee_m + 10.0));
        summary.max_height_after_late_ignition_m = peak(apogee_m - 10.0);
        assert_eq!(summary_top_m(&summary), Some(apogee_m));
        summary.max_height_after_late_ignition_m = peak(f64::NAN);
        assert!(summary_top_m(&summary).unwrap().is_nan());
        summary.apogee = None;
        assert_eq!(summary_top_m(&summary), None);
    }

    #[test]
    fn the_roll_dampings_warnings_hold_on_canted_fins() {
        // #1033 and #1348, each on both sides: fins with no cant meet neither, whatever the speed;
        // a canted set meets #1033 at any speed and #1348 only past Mach 1.5, the edge exclusive;
        // a cant that isn't a number counts; no top Mach number, none.
        let canted = |cant_rad: f64| {
            let mut layout = buttonless()
                .layout()
                .unwrap_or_else(|error| panic!("{error}"));
            for component in &mut layout.components {
                if let Part::FinSet(set) = &mut component.part {
                    set.cant_rad = cant_rad;
                }
            }
            layout
        };
        let issues = |layout: &Layout, mach: f64| -> Vec<(u32, Vec<String>)> {
            roll_issue_warnings(layout, at(mach))
                .iter()
                .map(|warning| (warning.number(), warning.parts.clone()))
                .collect()
        };
        let fins: Vec<String> = canted(0.0)
            .components
            .iter()
            .filter(|component| matches!(component.part, Part::FinSet(_)))
            .map(|component| component.id.clone())
            .collect();
        assert!(!fins.is_empty());
        for mach in [0.3, 1.5, 2.5] {
            assert!(issues(&canted(0.0), mach).is_empty(), "{mach}");
        }
        let cant = 1.0_f64.to_radians();
        assert_eq!(issues(&canted(cant), 0.3), [(1033, fins.clone())]);
        assert_eq!(issues(&canted(-cant), 0.3), [(1033, fins.clone())]);
        assert_eq!(
            issues(&canted(cant), SUPERSONIC_ROLL_DAMPING_MACH),
            [(1033, fins.clone())]
        );
        assert_eq!(
            issues(&canted(cant), 1.6),
            [(1033, fins.clone()), (1348, fins.clone())]
        );
        assert_eq!(issues(&canted(f64::NAN), 0.3), [(1033, fins.clone())]);
        assert!(roll_issue_warnings(&canted(cant), None).is_empty());
        for warning in roll_issue_warnings(&canted(cant), at(1.6)) {
            assert_eq!(warning.issue.kind(), IssueKind::Flight);
            assert_eq!(
                warning.issue.has_mach_condition(),
                warning.issue == KnownIssue::SupersonicRollDamping
            );
            let message = warning.message();
            assert!(message.contains("roll rate the"), "{message}");
            // The side: below Mach 1.5 the damping high, so the spin the fins drive reads low;
            // near Mach 1.5 the forcing reads high too, so the spin's side isn't settled there.
            if warning.issue == KnownIssue::SupersonicRollDamping {
                assert!(message.contains("errs there isn't settled"), "{message}");
                assert!(message.contains("low or about right"), "{message}");
            } else {
                assert!(message.contains("read low"), "{message}");
            }
        }
        let subsonic = IssueWarning {
            issue: KnownIssue::SubsonicRollDamping,
            max_mach: at(0.3).unwrap(),
            parts: fins.clone(),
            detail: None,
        }
        .message();
        assert!(
            subsonic.contains("66% to 99% high at Mach 0.22"),
            "{subsonic}"
        );
        // #2138 rides on #1033's condition, every canted set at any speed, on the same side.
        assert!(
            subsonic.contains(
                "spin about 22% low. It reads the damping 78% high, 90% at Mach 0.8 (#2138)"
            ),
            "{subsonic}"
        );
        let supersonic = IssueWarning {
            issue: KnownIssue::SupersonicRollDamping,
            max_mach: at(1.6).unwrap(),
            parts: fins,
            detail: None,
        }
        .message();
        assert!(supersonic.contains("11.7% to 27.5% high"), "{supersonic}");
        // #2080 rides on #1348's condition, canted fins past Mach 1.5, and nowhere else.
        assert!(
            supersonic
                .contains("adds 16.9% at Mach 1.53, of the 27.5%. It adds 6.6% of 16.5% at 2.03"),
            "{supersonic}"
        );
        assert!(supersonic.contains("(#2080)"), "{supersonic}");
        assert!(!subsonic.contains("#2080"), "{subsonic}");
        assert!(!supersonic.contains("#2138"), "{supersonic}");
    }

    #[test]
    fn the_launchs_warnings_hold_off_the_rail_and_off_a_tilted_one() {
        // #2134 on both sides: a flight that leaves the rail meets it, one that doesn't (begun in
        // the air) doesn't. #2135 on both sides: a tilted rail meets it, a vertical one doesn't; a
        // NaN elevation counts as tilted. No top Mach number, none.
        let rail = |elevation_deg: f64| crate::Rail {
            elevation_rad: elevation_deg.to_radians(),
            ..crate::Rail::vertical(3.0)
        };
        let numbers = |rail: &crate::Rail, left: bool, max_mach| -> Vec<u32> {
            launch_issue_warnings(rail, left, max_mach)
                .iter()
                .map(IssueWarning::number)
                .collect()
        };
        let vertical = crate::Rail::vertical(3.0);
        assert_eq!(numbers(&vertical, true, at(0.3)), [2134]);
        assert_eq!(numbers(&rail(85.0), true, at(0.3)), [2134, 2135]);
        assert_eq!(numbers(&rail(89.99), true, at(2.5)), [2134, 2135]);
        let mut broken = vertical;
        broken.elevation_rad = f64::NAN;
        assert_eq!(numbers(&broken, true, at(0.3)), [2134, 2135]);
        assert_eq!(numbers(&rail(85.0), false, at(0.3)), Vec::<u32>::new());
        assert_eq!(numbers(&vertical, false, at(0.3)), Vec::<u32>::new());
        assert_eq!(numbers(&rail(85.0), true, None), Vec::<u32>::new());
        let warnings = launch_issue_warnings(&rail(85.0), true, at(0.3));
        for warning in &warnings {
            assert_eq!(warning.issue.kind(), IssueKind::Flight);
            assert!(!warning.issue.has_mach_condition());
            assert!(warning.parts.is_empty() && warning.detail.is_none());
        }
        let offset = warnings[0].message();
        for words in [
            "issue #2134: a built rocket's center of gravity sits a little off its axis",
            "0.5 mm to 0.75 mm for a typical build",
            "2.0° to 4.4° per mm by burnout",
            "the drift at apogee reads too near nominal: by 14 m to 76 m for a typical build and \
             56 m to 262 m at the limit",
            "That flatters a range or a safety area",
            "0.07% to 0.13% high for a typical build and 1.2% to 1.8% at the limit",
        ] {
            assert!(offset.contains(words), "{words:?} not in {offset}");
        }
        let play = warnings[1].message();
        for words in [
            "issue #2135: the rocket leaves a tilted rail with no play in its guides",
            "0 to 3.5 times the turn from gravity's pivot alone",
            "up to 0.4° and 1.0°/s more down range",
            "the turn off the rail reads low",
            "too small, the side that flatters",
        ] {
            assert!(play.contains(words), "{words:?} not in {play}");
        }
    }

    #[test]
    fn the_pitch_damping_warns_past_mach_0_4_and_names_2136_past_mach_1() {
        // #2137 on both sides of Mach 0.4, the edge exclusive; #2136 named on both sides of
        // Mach 1; a NaN top counts as past both; no top Mach number, none.
        let message = |mach: f64| -> Option<String> {
            let warnings = pitch_damping_issue_warnings(at(mach));
            assert!(warnings.len() <= 1);
            warnings.first().map(|warning| {
                assert_eq!(warning.number(), 2137);
                assert_eq!(warning.issue.kind(), IssueKind::Flight);
                assert!(warning.issue.has_mach_condition());
                assert!(warning.parts.is_empty() && warning.detail.is_none());
                warning.message()
            })
        };
        assert_eq!(message(0.3), None);
        assert_eq!(message(PITCH_DAMPING_LOW_MACH), None);
        assert!(pitch_damping_issue_warnings(None).is_empty());
        for mach in [0.41, 0.9, PITCH_DAMPING_NEAR_SONIC_MACH] {
            let said = message(mach).unwrap_or_else(|| panic!("{mach}"));
            assert!(
                said.starts_with("issue #2137: HPR Sim's pitch damping"),
                "{said}"
            );
            assert!(said.contains("4% to 30% below Mach 0.97"), "{said}");
            assert!(
                said.contains("On the Air Force Finner it reads 3% to 56% low"),
                "{said}"
            );
            assert!(
                said.contains("the side that doesn't flatter its steadiness"),
                "{said}"
            );
            assert!(
                said.contains("40% and 46% above them near Mach 0.64 and 0.77"),
                "{said}"
            );
            assert!(!said.contains("#2136"), "{said}");
        }
        for mach in [1.01, 2.5, f64::NAN] {
            let said = message(mach).unwrap_or_else(|| panic!("{mach}"));
            assert!(
                said.contains("14% to 44% above DREV's fits")
                    && said.contains("up to 86% above BRL's"),
                "{said}"
            );
            assert!(said.contains("Those are the side that flatters"), "{said}");
            assert!(said.contains("22% to 41% below DRDC's fits"), "{said}");
            assert!(said.contains("cause not found (#2136)."), "{said}");
        }
    }

    #[test]
    fn the_earths_rate_warns_where_the_earth_turns() {
        // #1521 on both sides: the Earth turning (the default) meets it, at any speed; a launch
        // frame taken as inertial throughout doesn't; no top Mach number, none.
        let air = crate::testing::UniformAir::sea_level();
        let still = crate::testing::analytic_environment(air, 9.81);
        let turning = crate::testing::rotating_analytic_environment(air, 9.81);
        let numbers = |environment: &crate::Environment, max_mach| -> Vec<u32> {
            earth_rate_issue_warnings(environment, max_mach)
                .iter()
                .map(IssueWarning::number)
                .collect()
        };
        for mach in [0.3, 1.6, 3.2] {
            assert_eq!(numbers(&turning, at(mach)), [1521], "{mach}");
            assert_eq!(numbers(&still, at(mach)), Vec::<u32>::new(), "{mach}");
        }
        let standard = crate::Environment::standard(crate::testing::site()).unwrap();
        assert_eq!(numbers(&standard, at(0.3)), [1521]);
        assert_eq!(numbers(&turning, None), Vec::<u32>::new());
        let [warning] = &earth_rate_issue_warnings(&turning, at(0.3))[..] else {
            panic!("one warning");
        };
        assert_eq!(warning.issue.kind(), IssueKind::Flight);
        assert!(!warning.issue.has_mach_condition());
        assert!(warning.parts.is_empty() && warning.detail.is_none());
        let message = warning.message();
        for words in ["0.0042°/s", "0.016°/s in 30 s", "isn't known"] {
            assert!(message.contains(words), "{message}");
        }
    }

    #[test]
    fn the_weathers_warnings_hold_on_a_dry_profile_and_a_wind_table() {
        // #595 and #890, each on both sides: the standard atmosphere and a constant wind meet
        // neither; a dry profile meets #595 and, through its winds, #890; the same profile with
        // humidity, even 0, meets #890 alone; a calm table meets nothing of #890's; no top Mach
        // number, none.
        use hpr_atmos::{SoundingLevel, SoundingProfile, WindInterpolation};
        let site = crate::testing::site();
        let standard = crate::Environment::standard(site).unwrap();
        let column = |humidity: Option<f64>, speed_m_s: f64| {
            let level =
                |height_msl_m: f64, temperature_k: f64, pressure_pa: Option<f64>| SoundingLevel {
                    height_msl_m,
                    temperature_k,
                    pressure_pa,
                    relative_humidity: humidity,
                    wind_speed_m_s: Some(speed_m_s),
                    wind_direction_from_rad: Some(1.0),
                };
            SoundingProfile::new(
                vec![
                    level(site.height_m - 50.0, 300.0, Some(86_000.0)),
                    level(site.height_m + 3_000.0, 280.0, None),
                ],
                site.latitude_rad,
                WindInterpolation::SpeedDirection,
            )
            .unwrap()
        };
        let flown = |profile: SoundingProfile| {
            let mut environment = crate::Environment::standard(site).unwrap();
            environment.wind = std::sync::Arc::new(profile.wind().unwrap().clone());
            environment.atmosphere = std::sync::Arc::new(profile);
            environment
        };
        let issues = |environment: &crate::Environment, max_mach| -> Vec<u32> {
            weather_issue_warnings(environment, max_mach)
                .iter()
                .map(IssueWarning::number)
                .collect()
        };
        let top = peak(0.4);
        assert_eq!(issues(&standard, top), Vec::<u32>::new());
        let windy = standard
            .clone()
            .with_wind(hpr_atmos::ConstantWind::new(5.0, 1.0).unwrap());
        assert_eq!(issues(&windy, top), Vec::<u32>::new());
        assert_eq!(issues(&flown(column(None, 5.0)), top), [595, 890]);
        assert_eq!(issues(&flown(column(Some(0.6), 5.0)), top), [890]);
        assert_eq!(issues(&flown(column(Some(0.0), 5.0)), top), [890]);
        assert_eq!(issues(&flown(column(None, 0.0)), top), [595]);
        assert_eq!(
            issues(&flown(column(Some(0.6), 0.0)), top),
            Vec::<u32>::new()
        );
        assert_eq!(issues(&flown(column(None, 5.0)), None), Vec::<u32>::new());
        for warning in weather_issue_warnings(&flown(column(None, 5.0)), top) {
            assert_eq!(warning.issue.kind(), IssueKind::Flight);
            assert!(!warning.issue.has_mach_condition());
            assert!(warning.parts.is_empty() && warning.detail.is_none());
        }
        let dry = KnownIssue::DryProfileAir;
        let message = IssueWarning {
            issue: dry,
            max_mach: top.unwrap(),
            parts: Vec::new(),
            detail: None,
        }
        .message();
        // The sizes are the research note's table's, and the side is the low apogee's.
        for words in [
            "0.25% to 1.14% too dense",
            "0.08% to 0.65% low",
            "flatters a ceiling",
        ] {
            assert!(message.contains(words), "{message}");
        }
    }

    #[test]
    fn the_off_axis_warning_names_its_missing_flight() {
        // #668: the evidence #219's sign waits on, named where #219 warns.
        let warning = off_axis([0.01, 0.0]);
        assert!(
            warning[0]
                .message()
                .contains("no logged calm, vertical flight of such a rocket was found (#668)")
        );
    }

    #[test]
    fn sentences_split_at_a_stop_and_a_space() {
        use crate::testing::{long_sentences, sentences};
        assert_eq!(
            sentences("issue #67: drag reads high from Mach 0.8. So the apogee reads low (#8)"),
            [
                "issue #67: drag reads high from Mach 0.8.",
                "So the apogee reads low (#8)"
            ]
        );
        assert_eq!(long_sentences(&"word ".repeat(40)), []);
        assert_eq!(long_sentences(&"word ".repeat(41)).len(), 1);
        assert_eq!(long_sentences(&"word ".repeat(41))[0].0, 41);
    }

    /// The issue's warning built at its longest: a flight past every Mach condition, and the
    /// detail that makes its message longest (an offset of six figures, four supersonic joins
    /// that never end on four sustainers, whose names are longer than the launch stack's, four
    /// spans of near-calm wind).
    fn longest_warning(issue: KnownIssue) -> IssueWarning {
        let level = |height_msl_m: f64, speed_m_s: f64, degrees: f64| hpr_atmos::WindLevel {
            height_msl_m,
            speed_m_s,
            direction_from_rad: degrees.to_radians(),
        };
        let detail = match issue {
            KnownIssue::OffAxisCenterOfGravity => Some(IssueDetail::CenterOfGravityOffset {
                offset_m: 0.123_456,
            }),
            KnownIssue::BodyDampingStation => Some(IssueDetail::SupersonicJoins {
                joins: (1..=4)
                    .map(|vehicle| SupersonicJoin {
                        vehicle: vehicle + 10 * usize::from(vehicle > 1),
                        join_start_mach: 1.234 + 0.1 * vehicle as f64,
                        join_end_mach: None,
                    })
                    .collect(),
            }),
            KnownIssue::BaseDragRule => Some(IssueDetail::MotorBurned),
            // Three streamers, the first past its fit's low end (the longer of the two ways
            // to say how far), with every other range past too, and a motor.
            KnownIssue::PastItsFit => Some(IssueDetail::PastFits {
                streamers: (0..3)
                    .map(|k| StreamerPastFit {
                        device: format!("Drogue streamer {k}"),
                        model: StreamerModel::OpenRocket,
                        quantity: StreamerQuantity::SurfaceDensity,
                        value: 0.001_234,
                        others: 3,
                    })
                    .collect(),
                motor_curve_as_measured: true,
            }),
            // A nozzle exit wide enough for its thrust to take four figures.
            KnownIssue::AssumedStandPressure => Some(IssueDetail::StandPressure {
                exit_area_m2: 0.123_456,
            }),
            // A curve's tail of six figures.
            KnownIssue::DelayFromCurveEnd => Some(IssueDetail::DelayClock { gap_s: 3.654_321 }),
            // Three motors with long designations lit long after the apogee, below it.
            KnownIssue::MotorLitAfterApogee => Some(IssueDetail::LateIgnitions {
                motors: (0..3)
                    .map(|k| LateMotor {
                        designation: format!("AeroTech M1234WS-{k}"),
                        ignition_s: 123.456 + f64::from(k),
                        after_apogee_s: 98.765 + f64::from(k),
                    })
                    .collect(),
                apogee_m: 12_345.6,
                highest_m: 23_456.7,
            }),
            KnownIssue::UnstableSustainer => Some(IssueDetail::SustainerMargin {
                margin_cal: -12.345,
                time_s: 123.456,
                at_flight_mach: true,
            }),
            KnownIssue::OffRailAngleOfAttack => Some(IssueDetail::OffRailAngle {
                angle_rad: 1.234,
                time_s: 123.456,
            }),
            KnownIssue::NearCalmWindDirection => Some(IssueDetail::DirectionTurns {
                turns: (0..4)
                    .map(|k| DirectionTurn {
                        lower: level(10_000.0 + 1_000.0 * f64::from(k), 0.25, 123.0),
                        upper: level(10_500.0 + 1_000.0 * f64::from(k), 12.25, 321.0),
                    })
                    .collect(),
            }),
            _ => None,
        };
        IssueWarning {
            issue,
            max_mach: Peak {
                value: 3.456,
                time_s: 12.345,
                height_above_ground_m: 1_234.5,
            },
            parts: vec!["nose".to_owned()],
            detail,
        }
    }

    #[test]
    fn an_errors_size_rounds_up_to_two_figures() {
        // #2073's thrust: never smaller than it is, never zero.
        for (value, written) in [
            (1.992_5, "2.0"),
            (0.448, "0.45"),
            (0.45, "0.45"),
            (2.0, "2.0"),
            (0.046_6, "0.047"),
            (12.01, "13"),
            (9.95, "10.0"),
            (2_069.8, "2100"),
            (1.0, "1.0"),
            (1_000.0, "1000"),
            (0.001, "0.0010"),
            (99.5, "100"),
        ] {
            assert_eq!(two_figures_up(value), written, "{value}");
        }
        assert_eq!(two_figures_up(0.0), "0");
        assert_eq!(two_figures_up(f64::NAN), "NaN");
    }

    #[test]
    fn the_stand_pressure_warning_says_which_way_it_errs() {
        // #2073: a motor whose thrust is corrected from the stand-in sea-level test stand says
        // so, sizes the error on its widest exit for a stand at 1,500 m, and names the rail-exit
        // speed as reading high, the flattering side. The height the message writes is the
        // constant's.
        assert_eq!(whole(EXAMPLE_STAND_HEIGHT_M), "1500");
        assert_eq!(whole(EXAMPLE_STAND_HEIGHT_M / FOOT_M), "4921");
        let peak = Peak {
            value: 0.5,
            time_s: 3.0,
            height_above_ground_m: 100.0,
        };
        assert_eq!(stand_pressure_issue_warnings(None, Some(peak)), []);
        assert_eq!(stand_pressure_issue_warnings(Some(1e-4), None), []);
        // A 12.3 mm (0.48 in) exit, ADR-435's edge probe's: 16.8 kPa × 1.188 cm² is 2.0 N.
        let area_m2 = std::f64::consts::PI * 0.006_15 * 0.006_15;
        let warnings = stand_pressure_issue_warnings(Some(area_m2), Some(peak));
        assert_eq!(warnings.len(), 1);
        let warning = &warnings[0];
        assert_eq!(warning.number(), 2073);
        assert_eq!(warning.issue.kind(), IssueKind::Flight);
        assert_eq!(
            warning.detail,
            Some(IssueDetail::StandPressure {
                exit_area_m2: area_m2
            })
        );
        let message = warning.message();
        for said in [
            "issue #2073: a motor's thrust is corrected for the air's pressure from the pressure \
             at the test stand where its curve was measured.",
            "it is taken to be standard sea level's, 101.3 kPa (14.7 psi)",
            "A stand in thinner air, higher up or on a low-pressure day, makes the thrust flown \
             too high",
            "A stand at 1,500 m (4,921 ft), 16.8 kPa lower, makes that 2.0 N (0.45 lbf) on the \
             widest nozzle exit here; a cluster's motors add theirs together.",
            "So the rail-exit speed reads high, the side that flatters.",
            "the deployment speed reads low, which flatters too.",
            "The apogee and top speed read high, the safe side for a waiver and for flutter.",
            "(https://github.com/nrdptel/fusionspace-eridanus/issues/2073)",
        ] {
            assert!(message.contains(said), "{said:?} not in {message}");
        }
        // No Mach condition: it holds at any speed.
        assert!(!message.contains("This flight reaches Mach"), "{message}");
        // A 4 mm exit's error, 0.21 N, still reads as one: two figures, rounded up.
        let small =
            stand_pressure_issue_warnings(Some(std::f64::consts::PI * 0.002 * 0.002), Some(peak));
        let message = small[0].message();
        assert!(
            message.contains("makes that 0.22 N (0.048 lbf)"),
            "{message}"
        );
        // With no exit to size it on, the direction is still said.
        let mut bare = warning.clone();
        bare.detail = None;
        let message = bare.message();
        assert!(!message.contains("A stand at"), "{message}");
        assert!(
            message.contains("So the rail-exit speed reads high, the side that flatters."),
            "{message}"
        );
    }

    #[test]
    fn every_issue_warning_keeps_its_sentences_to_40_words() {
        // `writing.md`'s *Voice* (#476): a warning's sentences stay short however long the
        // flight's own figures make them.
        use crate::testing::long_sentences;
        for (at, issue) in EVERY_ISSUE.into_iter().enumerate() {
            assert_eq!(listed_at(issue), at, "{issue:?}");
            let message = longest_warning(issue).message();
            assert_eq!(long_sentences(&message), [], "{issue:?}: {message}");
        }
        // An offset that isn't a number is written in words, longer than any figure.
        let mut unknown = longest_warning(KnownIssue::OffAxisCenterOfGravity);
        unknown.detail = Some(IssueDetail::CenterOfGravityOffset { offset_m: f64::NAN });
        let message = unknown.message();
        assert_eq!(long_sentences(&message), [], "{message}");
        // The longest details reach the message: the counted vehicles and spans, and the
        // offset.
        let damping = longest_warning(KnownIssue::BodyDampingStation).message();
        assert!(
            damping.contains(
                "joins slender-body theory at every speed past Mach 1.33 on the sustainer after \
                 the first separation and at every speed past Mach 1.43 on the sustainer after \
                 separation 12 (and 2 more vehicles). There,"
            ),
            "{damping}"
        );
        // Three joins: two named, in the flight's order, and one counted.
        let mut three = longest_warning(KnownIssue::BodyDampingStation);
        if let Some(IssueDetail::SupersonicJoins { joins }) = &mut three.detail {
            joins.truncate(3);
        }
        let message = three.message();
        assert!(
            message.contains("separation 12 (and one more vehicle). There,"),
            "{message}"
        );
        let wind = longest_warning(KnownIssue::NearCalmWindDirection).message();
        assert!(
            wind.contains("(and 3 more spans). Across the first,"),
            "{wind}"
        );
        let offset = longest_warning(KnownIssue::OffAxisCenterOfGravity).message();
        assert!(offset.contains("123.456 mm"), "{offset}");
    }

    /// Issue #1201 again, on a design of two stages: with no guide on either, it leaves the rail as
    /// a single-stage design without them does, and its speed reads high all the same.
    #[test]
    fn a_staged_design_with_no_guides_meets_1201() {
        fn strip(components: &mut Vec<hpr_design::Component>) -> usize {
            let drawn = components.len();
            components.retain(|c| !matches!(c.part, Part::RailButton(_) | Part::LaunchLug(_)));
            let inside: usize = components.iter_mut().map(|c| strip(&mut c.children)).sum();
            drawn - components.len() + inside
        }
        let mut rocket = crate::testing::design("synthetic-two-stage-75mm-54mm");
        let railed = |rocket: &hpr_design::Rocket| {
            let assembly = rocket.assemble("j760-i175").unwrap();
            assert_eq!(assembly.layout.stages.len(), 2);
            Guides::of(&assembly)
        };
        let drawn = railed(&rocket);
        assert!(drawn.last_guide_station_m.is_some());
        assert!(rail_issue_warnings(&drawn, true, at(0.3)).is_empty());
        let guides: usize = rocket
            .stages
            .iter_mut()
            .map(|stage| strip(&mut stage.components))
            .sum();
        assert!(guides > 0);
        let warnings = rail_issue_warnings(&railed(&rocket), true, at(0.3));
        let [warning] = &warnings[..] else {
            panic!("{warnings:?}");
        };
        assert_eq!((warning.number(), warning.parts.len()), (1201, 0));
    }
}
