# ADR-477: A rocket is judged at its own speed too, not only at Mach 0 (2026-12-22)

- **Status:** accepted; extends the `unstable_under_power` flag of [ADR-189][adr-189] and the sustainer's #670 warning; changes neither for a flight that raised one already
- **Summary:** `hpr sim` judged a rocket's stability under power by its margin at Mach 0. Past about Mach 1.8 the center of pressure moves forward of where it is at Mach 0, so a sustainer lit fast could turn end over end with 0.21 calibers printed and nothing said of its stability. The margin at the flight's own Mach number, below zero while a motor burns, now raises the same flag, and is printed wherever it is the lower one.

[adr-189]: 0189-the-safety-and-shape-warnings.md
[metrics]: ../physics/metrics.md#unstable-at-its-own-speed
[speed]: ../stability-in-flight.md#speed-moves-it
[aero]: ../physics/aero.md#normal-force-through-mach-1

**Context.** Each flight keeps two least margins: the static margin, taken at Mach 0, and the flight
margin, at the flight's own Mach number. `hpr sim` printed only the first, and the flag
`unstable_under_power` read only the first. On most flights that is the cautious choice, as the
center of pressure moves aft through Mach 1. Faster, it comes forward again. On the guides' rocket
it is 0.39 calibers ahead of its Mach 0 place at Mach 2, and 1.22 at Mach 2.5
([by Mach number][speed]). A single-stage rocket gets there with its motor nearly empty and its
center of mass well forward. A sustainer lit at speed gets there nearly full.

On an invented two-stage rocket, 66 mm (2.6 in) across, with 70 mm (2.8 in) fins and a sustainer lit
at 603 m/s (1,977 ft/s):

| | Before | Now |
|---|---|---|
| static margin, least in flight | 0.21 calibers | 0.21 calibers |
| flight margin, least in flight | in the JSON only | −1.12 calibers at 2.44 s, Mach 2.57 |
| angle of attack | 180° at 2.48 s, the motor burning until 3.25 s | the same |
| flag | none for stability | `unstable_under_power` |
| apogee | 1,095.6 m (3,595 ft) | the same, "not a prediction: unstable under power" |

With 84 mm (3.3 in) fins the static margin's least was 1.04 calibers, and the rocket still turned
over.

**Decision.**

1. **The flight margin raises `unstable_under_power` too.** It is asked over the same steps as the
   static margin, by the same edges: from the rail exit to apogee or the first deployment, where a
   motor burns through the step. Below zero raises it, zero doesn't, and a margin that isn't a
   number does.
2. **It is asked last.** The static margin comes first, then the pitching moment where there is no
   static margin, then the flight margin. So a flight that raised a stability flag before raises the
   same one with the same numbers, and a flight still raises one of them at most. The flag says
   which margin it read (`at_flight_mach`), and its number is now `margin_cal`, which reads the old
   name too.
3. **There is no least time below zero.** The flag starts at the first instant. Three reasons:
   - The static margin's flag has had none since ADR-189.
   - How long the margin stays below zero doesn't mark off the rockets that turn over. Take the same
     body on weaker motors, its burn ending at 4.71 s. With 68 mm (2.68 in) fins the margin is below
     zero for the last 0.91 s of the burn, by up to 0.19 calibers, and the rocket turns over. With
     69 mm (2.72 in) it is below for 0.73 s, by up to 0.11 calibers. That one flies straight off a
     vertical rail, and turns over in 10 of the 159 launches we tried. With 70 mm (2.76 in) it is
     below for 0.47 s, by up to 0.04 calibers, and flies straight in all 159.
   - The model's center of pressure is less sure than that. From Mach 1.5 to 3 it sat 0.53 calibers
     forward to 0.25 aft of a wind tunnel's ([Aerodynamics][aero]).

   The 159 launches lean the rail from 90° to 75°, in winds of 0 to 15 m/s (0 to 34 mph) from ahead,
   behind and the side. The 10 lean 75° to 80° into a wind of 8 m/s (18 mph) or more.
4. **The #670 warning on a sustainer follows the same order,** and keeps its own window, which takes
   in the coast.
5. **`hpr sim` prints a `flight margin` line, and `hpr mc` a column, only where that margin prints
   lower than the static one,** or where there is no static one. Other flights print as they did.
   The JSON always has both.

**How often it could be false.** The model's center of pressure is known to be off from Mach 0.6 to
1.2 (#1290, #1198). Against a wind tunnel's two models it sits up to 2.37 calibers too far aft, which
can hide an unstable rocket. On one of the two it sits 0.41 calibers too far forward at Mach 1, and
on the other up to 0.53 from Mach 1.8, which can raise a false flag. So we counted the flags on the
public and invented designs. We flew every configuration we could, and most of the designs again on
the strongest catalog motors that fit them, in calm air. Of 702 runs, 63 never left the rail and 10
repeat another. That leaves 629 flights of 53 designs: 169 passed Mach 0.8, and 43 passed Mach 1.8.

| Of 629 flights | Flights |
|---|--:|
| the new rule raises a stability flag where none was | 0 |
| a stability flag was already raised, and stays | 4 |
| the new line prints, the margin above zero | 15 |

Of the 15, 12 passed Mach 2, and the other 3 are a short, wide rocket at Mach 0.87 to 0.91 whose two
margins differ by 0.007 calibers. On the 126 flights whose top speed was from Mach 0.8 to 1.8, the
flight margin's least was 0.93 calibers. So the error near Mach 1 wouldn't raise a flag on them.

The fastest of the 629 whose stages part reaches Mach 0.69: we have no public design of a fast staged
rocket. For those we have only the invented rocket above. We flew it off a vertical rail in calm air
with fins of 64 to 85 mm (2.5 to 3.3 in), 1 mm (0.04 in) apart, on two pairs of motors: 44 builds. The
new rule flags 24 that had no flag for stability, and 22 of them turn over. The other two are the 69
and 70 mm builds of point 3. The first turns over in other launches. The second, 0.04 calibers below
zero, is the one false flag we know of.

**Rejected.**

- **A least time below zero, or a sum of how hard the air pushes over that time.** Either would need
  a threshold. On the rocket above, a least time that passes the build that always flew and flags the
  one that sometimes turned over lies between 0.47 and 0.73 s. Those builds are 1 mm of fin apart, and
  another rocket would need another time.
- **A flag of its own.** A script that stops on `unstable_under_power` would miss the flights this is
  about.
- **A warning by Mach number alone.** Of the 43 flights past Mach 1.8, 42 are stable throughout. A
  warning they all raise would be skipped.
- **Printing the flight margin in place of the static one,** or asking it first. The static margin is
  what a safety officer, OpenRocket and RocketPy give, and flights that print well today would
  change.

**Consequences.** `hpr sim`, `hpr mc`, their JSON, the Python package, the Rust library and the report a flight
request gives in C or JavaScript gain the two
least margins at the flight's own Mach number. In Rust, the flag's `static_margin_cal` is now
`margin_cal`. A rocket unstable at speed by a little can still pass without a flag, as the
model's center of pressure can be too far aft: from Mach 0.6 to 1.2, by up to 2.37 calibers, and from
Mach 1.4 to 2.2, by 0.16 to 0.56 on the bodies the march was checked on (#2139). Where the flight
margin can't be given at speed though the static one can, nothing is raised: the pitching moment is
still read at Mach 0. `hpr compare` and `hpr fit` printed no stability flag at all, so an apogee from an
unstable flight had none beside it. Each now warns when its flight raises either flag, as `hpr sim` does. The other
envelope flags are still left out of both
([#1800](https://github.com/nrdptel/fusionspace-eridanus/issues/1800)).
