# ADR-458: The simulated flight is sampled as often as the log's climb, and the liftoff warning weighs two parts (2026-12-23)

- **Status:** accepted; amends [ADR-314][adr-314], decision 1, and [ADR-415][adr-415], decision 6
- **Summary:** `hpr compare` read the simulated flight at the log's median interval between samples. A logger that slows after apogee can write most of its samples there, so the simulated climb was read too coarsely, its liftoff came up to one coarse step early, and the liftoff warning stayed silent. The simulated flight is now read at the log's median interval from liftoff to apogee, and the warning compares the pad's part and the samples' spacing apart ([#2187](https://github.com/nrdptel/fusionspace-eridanus/issues/2187))

[adr-314]: 0314-m7-3-in-five-residuals-first.md
[adr-415]: 0415-m10-2b10-the-smoother-s-the-fit-s-and-the-comparison-s-warnings.md
[adr-457]: 0457-a-gap-in-a-flight-log-goes-in-the-bound.md
[i2187]: https://github.com/nrdptel/fusionspace-eridanus/issues/2187
[guide]: ../comparing-a-flight.md#how-the-two-are-made-comparable

**Context.** A comparison lines the two flights up by their liftoffs, each read by one reader. The
simulated flight is written as a noise-free log for it. [The issue][i2187] gives an invented log whose
simulation flies high. Its logger takes 20 samples a second to apogee and 2 a second after. The
simulated climb was read at 2 a second, and its mean height residual over the climb printed as −28.9 m (−95 ft). At 20 a
second throughout, the same flight printed −38.1 m (−125 ft). So a simulation that flies high looked
closer to the log than it is. The coarse step also widened the simulation's own liftoff bound past the
log's, which silenced the warning.

**Decision.**

1. **The simulated flight is read at the log's median interval from liftoff to apogee.** Where the log's
   apogee is withheld, its highest sample ends the climb. Only rows that hold a height count. Where
   the climb holds no interval, the whole track's median serves, as before.
2. **The liftoff warning compares two parts of the bound, and prints when either is the log's.**
   - The pad's part is what is left of the bound once the samples' spacing is taken out. The log's
     may pass the simulation's by 2 ms, the shortest interval the reader takes. What the bound adds for a
     gap near liftoff ([ADR-457][adr-457]) stays in this part, so such a log warns.
   - The spacing is the time from liftoff to the next row that holds a height. The log's may be two
     and a half times the simulation's. One lost sample makes it twice, and doesn't warn.
3. **The warning names both sides.** Pad noise or steps can read the log's clock late, which hides part
   of an over-prediction. A gap can read it early, which hides part of an under-prediction.

**Rejected.**

- **Resampling the simulation at the log's own times.** The simulated flight would take on the log's gaps,
  and its readings would be withheld or widened with them.
- **One bound against the other, at the new rate.** One lost sample beside liftoff doubles an interval the
  bound holds twice, so it would warn of a liftoff read well.

**Consequences.** [The guide][guide] says how the simulated flight is sampled and when the warning prints.
The committed residual reports were generated again. Of the public flights, NDRT 2020's simulated top
speed moved from 180.06 to 180.24 m/s (590.8 to 591.3 ft/s), and no height residual moved by a millimeter. The other
printed changes are in the last digit.

**Left.** Where most of the climb's own samples come at a slow rate, the median is that rate. The simulated
liftoff can then come up to one slow step early, as before, and no warning names that cause.
[The guide][guide] says so.
