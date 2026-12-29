# ADR-476: Safety numbers that leaned to the flattering side with nothing said (2026-12-23)

- **Status:** accepted; takes a design's rail buttons and launch lugs one kind at a time, and adds words, notes and fields; loosens no tolerance and edits no reference
- **Summary:** A check of every number a flyer might hold to a safety limit found numbers that could read better than the truth with nothing beside them. ADR-461 settles two of them, a sensor that stops and a log that slows. This record settles those a simulation gives. Each now says which way it leans, or is given where it was missing. Others are read from a flight log, and are left.

[flight]: ../physics/flight.md#phases
[descent]: ../physics/recovery.md#from-an-openrocket-file
[wood]: ../physics/flutter.md#shear-moduli
[flutter]: ../when-fins-flutter.md
[pick]: ../pick-a-motor.md
[metrics]: ../physics/metrics.md
[adr-430]: 0430-m10-2b16-in-three-and-the-flutter-readings-warnings.md
[adr-453]: 0453-the-speed-with-one-rail-guide-left.md
[adr-461]: 0461-a-stopped-sensor-and-a-slowing-log.md

**Context.** *Flattering* means a number that looks safer than the truth: a speed off the rail or a
margin too high, a landing speed, an opening speed, a drift or a load too low. A simulation can't be
right to the last figure, so each such number should say which way it leans. Each output was read
against its tests, its warnings and its pages, and flown on public and invented designs and logs.
[ADR-461][adr-461] records two of the finds, both of an apogee read far too low from a log: a sensor that stops, and
a log that slows before its top.

**Decision.**

1. **A design with rail buttons and launch lugs flies on one kind.** The file doesn't say which.
   Taken as one row, a lug between two buttons kept the rocket guided after it had lost the forward
   button: 15.4 m/s (50 ft/s) for 12.5 m/s (41 ft/s) on one design. Each instant is now the earlier
   of the two kinds' ([the phases][flight]). Of 248 design files read for this, none has both.
2. **The delay line's band gives the airspeed at each end.** It gave the vertical speed alone, and
   [Pick a motor][pick] said to hold it against a parachute's rating.
3. **A stage left on past apogee is named beside the landing.** `hpr sim` flies such a design as one
   stack. Its descent rate then lies between its parts' own, so where each has a parachute one lands
   faster than the speed printed and another can drift farther ([why][descent]). The landing lines, a
   note and the JSON say so.
4. **`hpr sim`, `mc`, `compare` and `fit` say the fins aren't checked for flutter,** where their
   warnings say which way a flutter margin leans. [ADR-430][adr-430] turned down printing one from `hpr sim`. That stands: this is a
   note, with a link to [the guide][flutter].
5. **The built-in wood and plywood moduli are called averages,** which their sources call them, with
   the handbook's spread and what it does to a flutter speed ([shear moduli][wood]).
6. **`hpr mc --export` and Python's Monte Carlo give the speed with one guide left.**
   [ADR-453][adr-453] left the column out. It is `tip_off_speed_m_s`, as `hpr sim --json` has it.
7. **`hpr mc` marks its 95/95 bounds and its landing ellipses where any flight is unstable under
   power.** `hpr sim` marks such an apogee as not a prediction and gives no ranges for it. `hpr mc`
   warned that the rocket was unstable, and above the warning gave the height that at least 95% of
   flights stay below, the figure for a waiver's ceiling. The landing distance's bound and the
   ellipses are also marked where a flight had no recovery device open within 1 s of its apogee, the
   rule `hpr sim` marks a landing by. A rocket that falls on its airframe lands near the pad, so a
   field sized by it is too small for the same rocket under its parachute.
8. **`hpr mc` bounds a stability margin's low side.** Its spreads had a 95/95 bound on the high side
   only, which is the safe one for a margin. The line under the margins' table and `lower_95_95` in
   the JSON and Python give the low one, the same rule from the other end.
9. **The angle of attack off the rail is kept from tip-off,** where the rocket is first free to turn and
   is slowest. It was kept from the rail exit, after the rocket had turned: 28.9° for 35.5° on one
   flight in a 20 mph (8.9 m/s) crosswind ([the figure][metrics]).
10. **A dropped part's device line gives the airspeed its parachute opened at,** as the JSON does. The
    summary's opening speed is the part's that keeps the nose, and read as the whole flight's. So did
    `hpr mc`'s opening columns: a line under them now says a dropped part's openings are left out.
11. **In a flight's flags, a Mach number it reached rounds up, and the one it was compared up to rounds
    down.** Mach 2.5004 printed as 2.50 beside a band that ends at 2.5. A known issue's own line still
    gives the flight's top speed to the nearest hundredth.
12. **Python's `Flight.notes` says when a rocket fell with no parachute open,** by `hpr sim`'s own rule
    and words. Its landing speed and place are not a prediction, and Python gave them bare.

**Rejected.**

- **Refusing a design with both kinds of guide.** Many flyers glue on both and use the one the pad has.
- **Flying the parts of a stage that separates after apogee.** The reader and the flight would both
  have to change. It is its own piece of work, and the words are needed until then.

**Consequences.** On a design with one kind of guide no simulated figure moves but the angle of attack kept off the rail.
A top Mach number now prints rounded up. The JSON gains `lower_95_95`, `shortest_airspeed_m_s`, `longest_airspeed_m_s`, `separations_left_out`, `opened_airspeed_m_s` and `landing.unbraked`.
The table `hpr mc --export` writes gains a column, so a script that counts columns by place has to
move.
