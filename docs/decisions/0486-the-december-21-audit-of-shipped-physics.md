# ADR-486: The December 21 audit of shipped physics, and the fixes it brought (2026-12-21)

- **Status:** accepted; changes one rule of the boost cut, which `RMC` positions count as fixes and two printed roundings; adds warnings and rows; amends [ADR-427][adr-427] and [ADR-434][adr-434]; changes no drag, stability or recovery model, tolerance or reference
- **Summary:** Every change to shipped physics from December 9 to 21, 2026 was checked against its source again. Each finding this change mends was read twice. It found no wrong equation or constant in the flight simulator. Two of its larger finds flattered with no warning, and each has its own record: the rail exit speed with one guide left (ADR-453), and `hpr compare` on a log that slows after apogee (ADR-458). This one mends the rest: warnings' sizes and sides, a row for every warning, two motor checks, two roundings, one rule of the boost cut and one log reading

[adr-453]: 0453-the-speed-with-one-rail-guide-left.md
[adr-458]: 0458-the-simulated-flight-is-read-at-the-climbs-rate.md
[adr-476]: 0476-safety-numbers-that-leaned-to-the-flattering-side-unsaid.md
[adr-427]: 0427-m10-2b22-past-the-base-faster-than-sound-and-imported-tables.md
[adr-434]: 0434-m10-2b17-in-three-and-the-motors-a-file-names.md
[adr-433]: 0433-the-boost-cut-moves-a-low-run-on-the-pad-back-to-it.md
[adr-451]: 0451-m10-2b8-the-checklist.md
[validation]: ../VALIDATION.md
[recovery]: ../physics/recovery.md
[monte-carlo]: ../monte-carlo.md
[i1828]: https://github.com/nrdptel/fusionspace-eridanus/issues/1828
[i2041]: https://github.com/nrdptel/fusionspace-eridanus/issues/2041
[i2068]: https://github.com/nrdptel/fusionspace-eridanus/issues/2068

**Context.** The last such audit covered the changes merged up to December 9, 2026. Release 0.2.0's
warnings, its log readings, its Monte Carlo figures and the motor checks were merged after it. This
one checked each equation and constant in them against its cited source. Where the source itself wasn't
at hand, it used this repository's note or fixture of it. It read each sentence a flight can print
against the note it quotes. Three of its finds were mended before this change:

- two competitions count a slower speed off the rail than the one `hpr sim` printed ([ADR-453][adr-453]);
- `hpr compare` read the simulated climb at the descent's rate on a log that slows after apogee
  ([ADR-458][adr-458]);
- `hpr mc` gave a margin's 5% row with no lower bound beside it ([ADR-476][adr-476]).

**Decision.**

1. **A run of low readings is held to the level the line stands at.** The boost cut raises a run
   that falls 10 m below the pad ([ADR-433][adr-433]). After a step down on the pad that stays, a
   later run is now measured from the new level, as a run inside the step's own. The outer run is
   kept, since the reading that ends them may come back to either pad. Before, only the first pad
   was held, and a run after such a step was left in place.

2. **An ellipse speaks only of the flights that land.** Where some of a run's flights never landed,
   the note under the landing ellipses now says so, at any count.

3. **Rounded to the cautious side.** `hpr mc` rounds the opening shock and the opening airspeed up,
   as `hpr sim` does the airspeed ([#2041][i2041]). A log's own top speed keeps its rounding down
   ([ADR-451][adr-451]); its page now says which side that is.

4. **A motor record with no loaded mass, and a digest that names another curve.** ADR-434's
   amendment gives the first. For the second, `hpr convert` warns when a design's motor was changed
   and its curve's digest or nozzle was not, as a program that finds curves by digest would fly the
   old one. It can't tell where thrust points were edited in place, or where no table lists the
   digest. An override flag kept from a `.ork` gives way when an edit contradicts it.

5. **A dead-reckoned position isn't a fix.** An `RMC` sentence with status `A` and mode `E` is held
   out of the track, as one with status `V` is, and so is mode `N`, no fix. A receiver writes `E`
   when it has lost the satellites and estimates its position (u-blox 8 / M8 *Receiver Description*, UBX-13003221 R28, §31.1.6).

6. **Every warning has a row on a page that sizes it.** Nine issues release 0.2.0 warns of weren't
   on [Validation][validation] or [Recovery][recovery], where a reader looks a warning up, and a
   tenth had only a link in another's row. Each now has a row, and a test asks it of every
   `KnownIssue`, two named exceptions in prose. #1020's warning now starts at the fin root's leading
   edge, so more flights meet it ([ADR-427][adr-427]'s amendment).

7. **Pages that said less than was known.** The flutter warning (#675) and guide say where the fin's
   temperatures hold, and that one wing fluttered though it passed both readings; the guide adds that leaving sweep out
   can flatter.
   The Python page gives two notes only the command line prints. The trust guide's sentence on the
   note's lowest flight is mended, and the known-air correction names its right equation.

**Rejected.**

- **Mending the readings beside a run of blank heights here.** Where a sensor drops out while the log's
  clock runs on, several bounds are too narrow. That is older than the audited changes, and wider
  than one rule: it has its own issue.
- **Changing the fin friction or the transonic drag warnings here.** [#1828][i1828] and its
  neighbors have their own work.

**Consequences.** No simulated number moves. Each report over logged flights was flown or read again and
reproduces; those over invented flights and the fit's intervals were checked on their slices.
`openrocket-flights` names #1020 on one more of its flights.
In the sample logs' report nine NMEA logs have a new digest, which covers the reader's notes too, and
the note on held positions has new words. The light burnout mass's warning still names only the
margin and the coast, not the descent rate it also lowers ([#2068][i2068]).
