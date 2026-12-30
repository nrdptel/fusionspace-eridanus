# ADR-480: A simulated flight is one more track in a ghost file, marked in every format (2026-12-23)

- **Status:** accepted; carries out [#1091][i1091], left out by [ADR-313][adr-313]
- **Summary:** `hpr analyze --ghost FILE --design ROCKET` lays a design's simulated flight beside the logs, on their clock, from their pad, with the way the rocket points. JSON, CZML and glTF each mark it as simulated. The clocks are lined up at the liftoff one reader finds on both. Where a log has no liftoff or no position the file is still written, and says what was assumed. Python's `FlightLog.ghost` gives the same.

[i1091]: https://github.com/nrdptel/fusionspace-eridanus/issues/1091
[i1085]: https://github.com/nrdptel/fusionspace-eridanus/issues/1085
[adr-313]: 0313-ghost-files.md
[adr-046]: 0046-debrief-folded-in-and-flight-log-analysis-that.md
[page]: ../format/ghost-files.md#a-simulated-flight-beside-the-log
[frames]: ../physics/frames.md
[report]: ../../validation/reports/ghost-files.md#with-a-simulated-flight-beside-the-log
[g44]: ../evidence.md#g44

**Context.** A ghost file holds a flight's logs as paths in a frame at the pad, for a viewer to replay
([ADR-313][adr-313]). It was named for the simulated flight that would fly beside the real one, and held none. The
app's replay needs it. A path on a screen looks the same whether it was measured or modeled, so a
simulated one has to say what it is, in the file itself.

**Decision.**

1. **One track type, marked.** A track's `simulated` is `null` for a log's. For a simulated flight's it
   holds what flew, in what air and off what rail, which log it was lined up with, how, and a
   sentence for each thing assumed. Its name ends in `(simulated)`. Both drawings dash its line, in the color the
   design system keeps for a prediction, and say in words that it is a simulation. The new fields only add,
   so the file's version stays 1, and a file written before them still reads.
2. **The simulator stays out of the log reader.** `hpr-flightdata` can't depend on `hpr-sim`
   ([ADR-046][adr-046]), so it holds the type and the writers, and `hpr-forensics` makes the track.
3. **The clock is lined up at liftoff, by the reader the comparison uses.** The simulated flight is
   written out as a log without noise and read by the same reader, so a delay in the reader falls on both
   sides. The file states how far apart the clocks can be: the sum of the two liftoffs' bounds. The
   clock isn't fitted to the climb. A fit would hide the very error in the thrust or the drag that
   a person lays the two side by side to see.
4. **A log with no liftoff still gives a file, on a stated assumption and with no bound.** The two climbs
   are put together at the log's first height over 30 m (98 ft) above the pad, one it measured, as for a logger
   that woke late. 30 m is a judgment: clear of a receiver's scatter, and passed within a second or two of
   liftoff. The pad is where the log's height stood still before the climb. Taking its first rows for the pad
   put a receiver that wandered while it settled minutes off. A receiver that drops out in the boost
   stands still in flight too, so of several such places the one whose climb takes nearest the simulated
   one's time to the top is taken, and it must come within a third. That picks a place and
   fits no time. A log that fails this has the flight launch at its first moment.
5. **The height is read as the log's sensor reads it.** Beside a barometer's height it is a
   barometer's reading in the air the flight flew in; beside a receiver's it is the height climbed.
   Setting a height climbed beside a barometer's would show a warm day's error as the rocket's. A height
   whose sensor nothing checks, a plain altitude column or one a person mapped, is taken as a
   barometer's, and the file says so. On a warm day the track's top is then under the apogee `hpr sim` gives, which the page says.
6. **East and north are the ground under the rocket,** laid out as a fix is. The simulator's own
   east and north are on the flat plane at the pad.
7. **With no position in any log, the pad is the simulated flight's launch site,** as `"from":
   "launch_site"`, if one was given. The file says that nothing measured says where the rocket went.
   The other way round, a flight given no site launches from the pad's place. Its height is the one a
   person gives, by `--elevation` or `--pad`, or else sea level, as in `hpr sim` and `hpr compare`. From a
   high field its apogee then reads low. The file says so, and doesn't take sea level for the pad's height,
   which stays the logs' or unknown: drawn at sea level, the pad would lie far under a high field. A note offers a
   receiver's first height to type in, where one was read before any liftoff.
8. **The attitude is the simulator's, and stops at the first canopy.** It is a unit quaternion from the
   rocket's axes to east, north and up, its scalar first ([the frames][frames]). HPR Sim keeps the
   attitude frozen under a canopy or in a tumble and models no hang, so the file holds `null` there. The
   drawings hold the last one, and say so.
9. **A rocket unstable under power is refused.** Its path is no prediction, and a path on a screen
   would be read as one. A flight outside the conditions the models hold in is written, and the file says
   so in `cautions`. The known issues are printed beside the file, as `hpr sim` prints them.
10. **The launch's options are `hpr sim`'s own,** under `--design`, so a launch reads the same in each
    command. `--temperature` and `--pressure` serve the log's readings and the simulated flight alike: it
    was one day. `--stages` can't go with `--design`, as each stage's logger would need its own part's flight.

**Rejected.**

- **A file of its own for the simulated flight.** Two files would each choose their own zero and pad, and
  nothing would hold them together.
- **Marking it by name or color alone.** A program reads neither, and a viewer can change both.
- **Refusing a log with no liftoff.** A GPS tracker's log never has one, and it holds the path a person
  most wants to see beside the simulation.
- **Lining up by the best fit of the climb** (decision 3).
- **Launching from a height the log gives.** Three forms of a rule for a tracker standing still, and one that
  took heights only before a liftoff that is read, each took a height hundreds of meters up for the pad's
  on some invented log. Examples are a slow sink before a rise, and a logger that restarted in the climb and
  set its zero there. The air was then too thin and the apogee too high, with nothing said. A barometer's
  height above sea level also moves with the weather, by up to a few hundred meters. Sea level is a stated
  default that a person can correct.
- **`hpr sim --ghost LOG`.** Reading a log takes its own options (mappings, sheets, recordings), and
  `hpr analyze` has them.

**Consequences.** On four invented flights and on one written as a file, the simulated track matches the
log made from the same flight within the noise that log was given, once the 0.05 s or less between the clocks is taken out ([how it's checked][page]).
CesiumJS, glTF-Validator, glTF-Transform and Ajv read two such files back in CI, and find each marked and turned as
the JSON says. The same readers read back seven real logs, each with its simulated flight. They are the seven
public flights compared with their logs first ([the report][report]). The other public flights'
predictions are published before anyone sets one beside its log. Those seven show that a file holds what was laid out.
They don't show that the clocks and the pad are right on a real log, since nothing apart from the log says when the
rocket lifted off or from where ([evidence row G44][g44]). Python gains `FlightLog.ghost` for one log; several
logs in one file are left to [#1085][i1085]. Drawing the invented files in CesiumJS and three.js showed glTF's
markers near black and every track's color too pale there: they had no `metallicFactor`, which then is a
metal's, and colors not in linear light. It also showed that Cesium had no place for a track at the moment
the CZML opens on, a millisecond or two before its first, so a paused viewer couldn't fly to it. All three
are fixed, for a log's track too. No flyer has used one yet.
