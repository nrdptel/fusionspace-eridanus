# ADR-408: Design checks hold an unknown nozzle to its axis, and a mis-drawn example to its errors (2026-12-06)

- **Status:** accepted; adds to the design checks ([ADR-155][adr-155]); changes the result [M4.5](../decisions-and-roadmap.md#m4-5) recorded for OpenRocket's examples
- **Summary:** With no nozzle stated, which is every catalog, `.eng` and `.rse` motor, the exhaust check errs only where a body part leaves no opening at the motor's axis, and warns where the opening is narrower than the case. Exits are published for some makers but not all, so no bound below a motor's unknown exit is safe to refuse on. A shoulder wider than its tube's bore past the fit tolerance is an error, as it is for any rigid internal part in a plain bore. That makes OpenRocket's *Deployable payload* example, whose shoulder is 1 mm (0.039 in) too wide in radius, fly only with `--accept-design-errors`. So 49 of OpenRocket's 56 example configurations fly as saved, not M4.5's 54.

[adr-155]: 0155-design-checks-that-match-reality.md

**Context.** [Issue #1273](https://github.com/nrdptel/fusionspace-eridanus/issues/1273) asked for
four checks: a roughness past Barrowman's table or past a share of the rocket's length, a body part
aft of the nozzle that closes below the motor's exit radius, shoulders against their tubes, and
parts that weigh nothing. Two of its answers need a decision.

**The exit radius is unknown for most motors.** Motors read from `.eng` or `.rse` files, or from the
catalog, carry no nozzle (`hpr_motor::Nozzle`'s documentation says so; RASP `.eng` files have no
field for it). Only a motor written with its nozzle, in a design's JSON, states an exit radius.
AeroTech publishes its reloads' exits, but Cesaroni publishes none and nobody publishes a
measurement ([the nozzle-exit note](../research/nozzle-exits.md)). So no bound below every
catalog motor's exit is on file, and a check that erred on an opening under a guessed one could
refuse a buildable rocket. So with no nozzle stated:

- a body part that leaves no opening at the motor's axis is an error (`exhaust_blocked`): whatever
  the exit radius, it is more than none;
- one narrower than the case warns (`exhaust_may_be_blocked`): the exhaust may be blocked, and the
  case can't be loaded from aft;
- an internal part reaching inside the case's radius aft of the nozzle warns (`exhaust_through_part`).

With a nozzle stated, any opening narrower than its exit radius, from the motor's axis, is an error.
This meets the issue's "closes below the motor's exit radius is an error" wherever the exit radius
is known. Where it is not, the gap is a tail that narrows inside the case but stays open. It warns,
and stays open in [issue #1777](https://github.com/nrdptel/fusionspace-eridanus/issues/1777)
until a sourced lower bound on COTS nozzle exits exists.

**A mis-drawn example.** A shoulder wider than its tube's bore past the fit tolerance
(`fit_tolerance_m`) is an error, as any rigid internal part in a plain bore is. In a narrowing
nose cone or transition a shoulder is held to the narrowest room along it, which is stricter than
an internal part there, which only warns when wedged: a shoulder must slide in whole. Issue #1777
asks whether the two should agree. OpenRocket 24.12's *Deployable
payload* example draws its nose cone's shoulder at an 11.5 mm (0.45 in) radius into a tube whose bore is
10.5 mm (0.41 in) in radius. The tolerance there is 0.5 mm (0.020 in), so the shoulder can't go in as drawn
(`validation/reports/openrocket-flights.md`, its accepted-error table). M4.5's done-when was that
every in-scope OpenRocket example flies as saved, and its result was 54 of 56. With this check it is
49 of 56 as saved and 5 more with `--accept-design-errors`
(`validation/reports/ork-cli-flights.md`). The other way out, a warning for this shoulder alone,
would hold a shoulder in a plain bore to less than any other rigid part there, to pass one file
that is drawn wrong. The comparison with OpenRocket still flies all five, and no flight number moved.

**Consequences.** `hpr sim` flies 116 of the survey's 170 configurations as saved, against 136, and
45 more with the flag, against 25. All 20 that moved are refused for a shoulder wider than its
tube. The pages that quote these counts, and those that showed *Deployable payload* flying as saved,
say so. M4.5's archived result is left as it was recorded.
