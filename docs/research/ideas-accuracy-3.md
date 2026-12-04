# Ideas: accuracy against real flights, a third part

Part of the [ideas backlog](ideas.md); it carries on [the first accuracy note](ideas-accuracy.md)
and [its continuation](ideas-accuracy-2.md), which have no room for another review's section. Ideas whose measure is one
of the [scoreboard][score]'s rows against logged flights. Each has its tier, its user, its
workflow, the row it moves and a *done when*.

## From the 2026-12-01 planning review ([ADR-398][adr-398])

- PROMOTED ([M2.19][m2-19]): the pitch wavelength against the gyro logs, held in [flight data](ideas-flight-data.md)
  since 2026-10-03. User: a flyer who reads a stability margin, and may see two tools about a caliber apart on one
  design once OpenRocket's 26.11 is released. Workflow: the distance a rocket flies in one swing of its pitch
  oscillation is read from a log's rate gyro and barometer in the coast; each program's own is sealed, then set against it. Moves:
  new rows `accuracy.pitch-wavelength` and `bias.pitch-wavelength`. *Done when:* M2.19's.
- SOON: your own flight's swing against your design. User: a flyer with a gyro logger who wants to know whether the
  built rocket is as stable as its design file says, before a bigger motor. Workflow: `hpr analyze`, given the log and
  the design, prints the measured pitch wavelength with its interval beside the design's, and the range of margin, in
  calibers at the file's inertia, that would close the gap. It gives no verdict and names the inertia as the other
  cause. Moves: `features.count`, resting on `accuracy.pitch-wavelength`. *Done when:* [M2.19][m2-19]'s errors are published; the printed interval passes M2.19's
  coverage line on a synthetic set of its own; a test pins that the margin range it prints errs toward the less stable
  side, with a mutation probe; and its page gives the measured error and how many flights it rests on.
- SOON: each public flight's inputs, read again from its source. User: a reader rerunning a public flight's
  comparison. Workflow: every input a public flight's fixture holds (masses, the motor, the rail, the site, a drag
  input where one is given) is set beside the page, table or file it came from, and each difference is listed and
  corrected. Another simulator's audit of its own check cases found a drag curve taken on the wrong reference area,
  21% low, and a body length entered wrong ([its release notes][prfl-351]). Moves: `accuracy.public`, 8.83% over 12
  flights, and `bias.public`, −4.61% (read 2026-12-01). *Done when:* each field of each public flight's fixture names
  its source's page, table or file; the report lists each field that differed and by how much; the change's decision
  record states the expected move in `accuracy.public` before the flights are flown again; and the scoreboard's cells
  are the corrected flights'.
- SOON: two loggers on one flight. User: a reader asking how much of a 12.10% mean error (`accuracy.collection`, read
  2026-12-01) could be the altimeters' own. Workflow: on each flight with two devices that each give an apogee, the
  fixture report gives how far they disagree. By the collection's catalog, 41 of its 72 flights that it doesn't
  exclude have a peak altitude from two or more log files that aren't copies of one another; how many are two devices
  is the rule's to count. Moves: a figure beside `accuracy.collection` and `accuracy.public`, the loggers' own median
  disagreement, which a mean error can't be read below. *Done when:* the rule for two independent devices is merged
  before any difference is computed; the report gives the count of such flights and the median and largest
  disagreement in percent of the apogee, by pair of kinds (two barometers, a barometer and a satellite receiver), as
  aggregates; and [the accuracy page](../accuracy.md) states it beside the mean errors.

[score]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[adr-398]: ../decisions/0398-the-2026-12-01-review-the-pitch-wavelength-held-to-the-gyro-logs-predictions-first.md
[m2-19]: ../decisions-and-roadmap.md#m2-19
[prfl-351]: https://github.com/dustintlee-blahblah/PocketRocketFlightLab/releases/tag/v1.0-build351
