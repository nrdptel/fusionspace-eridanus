# ADR-471: The open benchmark: one number a flight, one rule (2026-12-27)

- **Status:** accepted; ships [ADR-209][adr-209] §9 (the open benchmark, M2.6); fills the scoreboard's two OpenRocket cells that waited for it; takes its interval from [ADR-279][adr-279] §2; leaves RocketPy's score to M2.9
- **Summary:** Twelve public real flights are now published as cases any rocket simulator can be scored on, each with its design, motor, launch, weather, log and every file's license. A simulator answers with one true height a flight, and the scorer, not the simulator, turns it into the altimeter's reading in the case's own air. HPR Sim's apogees miss the logs by 8.8% on average and OpenRocket 24.12's by 9.3%, a gap 12 flights are too few to settle. One rule in HPR Sim's drag, which measurements don't support, gives it all of that lead.

[adr-082]: 0082-real-flights-read-from-refs-compared-over-the.md
[adr-209]: 0209-the-2026-10-08-best-on-the-market-measured.md
[adr-279]: 0279-the-2026-10-17-review-fin-flutter-held-to-measurement.md
[adr-348]: 0348-m7-5b-the-correction-fails-on-the-public-flights.md
[flight-fit]: ../physics/flight-fit.md#apogee-from-the-boost
[issue-633]: https://github.com/nrdptel/fusionspace-eridanus/issues/633
[issue-676]: https://github.com/nrdptel/fusionspace-eridanus/issues/676
[page]: ../benchmark.md
[report]: ../../validation/reports/benchmark.md

**Context.** The project says how far its apogees miss real flights, and says it aims never to be
worse than the best rival. Nobody outside could check either on equal terms. Ten of HPR Sim's 12
public flights were flown from designs in its own JSON. The private collection's flights compare two simulators, but its license lets only
totals out.

**Decisions.**

1. **The cases are the 12 flights the real-flights report compares,** all of them. Choosing among
   them after seeing HPR Sim's errors would have let the choice flatter it.
2. **One number a flight: the greatest true height of the center of mass above its start.** Every
   simulator has it. A second number, such as the top speed, would need its own rule for reading
   the logs.
3. **The scorer converts, never the simulator.** It reads the pressure of the case's own air at the
   height, as the standard atmosphere's altitude, less the pad's. The reading for one height differs
   from the height by as much as 8.0% on these days, so a converted number from each simulator's
   own air would score its atmosphere twice.
4. **Every case is answered,** with a height or a reason it wasn't flown. Scores are ordered by
   flights flown first, so one that flew fewer can't pass one that flew more.
5. **A file says which logs it used.** The logged apogees are public and nothing can prove a file
   didn't use them. So the field is required, and the report prints it. **HPR Sim's names all 12.**
   These logs decided something. A 0.94 scale
   on every motor's impulse, fitted to other flights, was turned down because it made these worse
   ([ADR-348][adr-348]). With it HPR Sim would miss by 11.9% today, behind OpenRocket
   ([how it was fitted and judged][flight-fit]). It was also developed with these flights in view,
   so none is held out ([issue #676][issue-676]).
6. **HPR Sim's file is written from the real-flights report,** so a flight's height isn't worked
   out twice ([ADR-082][adr-082] says how each was compared). Its errors, scored again from the
   committed weather tables, match that report's within 0.005 of a point.
7. **OpenRocket is flown from the same `.ork` files, by a committed script,** on its own drag. Its
   settings are its defaults on the WGS 84 ellipsoid, or for Macie XL its file's own. It has no
   measured column of air, so it flies the standard atmosphere set to the pad's temperature and
   pressure, with the case's wind every 50 m (164 ft). Its rockets must weigh within 0.1% of the
   case's and balance within 2 mm (0.08 in), or the file is refused. So is one flown before a
   design, motor, launch or table of air changed.
8. **The interval on a difference draws whole rockets.** Two of the flights are one rocket's.
9. **HPR Sim's rule for the base under power is sized beside the scores.** While a motor burns, HPR
   Sim takes the motor case's area off its base drag. The measurements don't support that
   ([issue #633][issue-633]), and OpenRocket keeps the whole base. The rule raises HPR Sim's
   apogees, and most of them are too low here. So HPR Sim flies the 12 again with the whole base
   kept, and the page and the report give that score too. It isn't an entry: HPR Sim ships the rule,
   so the rule is what's scored. It's fixed under its own issue, not here.
10. **What isn't this project's to copy is linked.** RocketPy's thrust files name no license, and the
   permissions for the logs are given to RocketPy. Each is a link at a pinned commit with its
   SHA-256. So the `.ork` files made here hold no motor. The weather is CC BY 4.0 and is copied, as
   tables.

**What it found.** HPR Sim's mean absolute error is 8.83% and OpenRocket 24.12's 9.26%, on all 12
flights ([the report][report]). With their signs, −4.61% and −6.02%. HPR Sim is closer on 7 flights
and OpenRocket on 5. The 95% interval on the difference, HPR Sim's less OpenRocket's, runs from
−1.56 to +0.60 points, so these flights don't settle which is closer. HPR Sim is within 5% on 3
flights and OpenRocket on 4.

**All of HPR Sim's lead is its rule for the base under power.** With the whole base kept, its mean
absolute error is 9.25% and its mean error −6.06%. The gap to OpenRocket's falls from 0.43 points to
less than 0.01. HPR Sim is then closer on 4 flights and OpenRocket on 8.

**A mistake caught before this shipped.** The first `.ork` files lost the mirror finish that Juno
III and Cavour have in HPR Sim's designs, as the writer had no word for it. OpenRocket would have
flown them in regular paint, with more drag. A review found it by flying both ways, so its size is
known: OpenRocket's mean absolute error was 9.94% with the finish lost and 9.26% with it kept. No
committed report holds the first. To see it again, change `mirror` to `normal` in copies of the two
files, five places in Juno III's and four in Cavour's. Give the script's inputs the changed files'
SHA-256, fly them, and score the result with `--score`. The mistake flattered HPR Sim. The files now
say `mirror`, and a test compares every part's finish. Because of that review, OpenRocket's errors
had been seen before its settings were final. The finish is the only thing changed since, and it
follows the design.

**Rejected.**

- **Letting each simulator report the altimeter's reading.** Fewer steps, but see decision 3.
- **Scoring against the log as a true height.** Every one of these altimeters is barometric, or
  is taken as one. The report gives that score in a column of its own.
- **A `.ork` with the thrust curve inside.** It would copy files that carry no license.
- **Adding the private collection as a hidden half.** Its license allows totals only, and a
  score nobody can reproduce isn't an open benchmark.
- **A server that scores uploads.** It needs hosting and an account, for a command that runs offline.

**Consequences.** `cargo xtask benchmark` writes the scores, and a test fails when they are stale.
`--score <file>` scores anyone's file. `--cases` makes the cases again from the fetched sources. A
change to what a case is flown or scored by raises the cases' version, and OpenRocket then has to
fly them again. When a change to HPR Sim moves the real-flights report, `cargo xtask benchmark` runs
after it.
