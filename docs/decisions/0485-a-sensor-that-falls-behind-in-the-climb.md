# ADR-485: A sensor that falls behind in the climb is told by how it comes into its top (2026-12-26)

- **Status:** accepted; changes decision 5 of [ADR-478][adr-478]; withholds apogees that were given; loosens no tolerance and edits no reference
- **Summary:** A barometer that stuck for about a second in the climb, then caught up slowly, read the apogee low, past its bound, with nothing said. A stay that short can't be told from a coast near its top. How the track comes into its top can: straight, and with a corner. A coast does neither. A track that does both now has its apogee withheld, unless it was plainly coasting just before.

[adr-461]: 0461-a-stopped-sensor-and-a-slowing-log.md
[adr-478]: 0478-each-descent-rate-counts-for-its-time.md
[rule]: ../physics/log-readings.md#a-sensor-that-catches-up
[limits]: ../physics/log-readings.md#a-slow-catch-up

**Context.** A barometer that sticks in the climb still has to catch up when it lets go. If it meets the rocket on its way down, the track's
top is that meeting, and the apogee reads low: the flattering side for a waiver. ADR-478 asks how the track climbs after a stay it has told.
That left two ways through. A stay of up to about a second is too short to be told, and then nothing asked. And a steady catch-up at up to about
20 m/s (66 ft/s) could pass for a coast at 20 samples a second or more, and a faster one in a slower log. An invented 769 m (2,523 ft) flight, stuck at 600 m (1,969 ft) for 1 s, read
695 m (2,280 ft), within 54 m (177 ft).

**Decision.**

1. **Every climb is asked whether it comes into its top straight and turns a corner there** ([the rule][rule]). Gravity bends a coast by at least
   $g T^2/8$ over its last $T$, and turns it by $g t^2$, and a little more with drag, in the $t$ either side of its top. A sensor that catches up at a steady speed does
   neither. Where both marks show, the apogee is withheld as `track_gap`, with the top speed and the landing.
2. **After a stay that is told, both marks count it as lasting to the top,** as ADR-478's question does. The stay's own bound speaks for the apogee only where the track coasted into it.
   After an earlier stay the track was only catching up, which bounds nothing. Nor does an earlier stay bound what a later one hides. So the marks then withhold the apogee as they do on their own.
3. **ADR-478's question takes the exact law for the most drag** in place of 0.6 of the time over the last second. Each asks how far a coast can have
   climbed in a time. The law holds for any time, so the question no longer stops at one second.
4. **A log slower than 10 samples a second is asked for its corner in the heights as logged.** Its running median takes three samples, and that cuts a corner off.
5. **A track that coasted into that stretch keeps its apogee.** An ejection charge at a coast's top can lift the track by 5 to 15 m (16 to 49 ft) for a
   moment, which makes both marks. A rocket that slowed by 0.5 to 2.5 g over the two seconds before was coasting. A sensor that catches up doesn't slow.
   One that stopped for a moment in those seconds seems to, but climbs faster again after it, so in a log with two samples a second or more a track that does isn't taken for a coast.
   Three real flights showed this, and a set of invented ones was added for it.
6. **A log that ends on the climb isn't asked.** Its apogee is a floor: the rocket went at least that high, whatever its sensor did before.
7. **A sensor stopped through the top until less than 2 s before the main opens tells no drogue.** What fell so fast in between may be a disturbance's end. Both
   canopies' rates are then withheld. A test of a disturbed top showed it once this work met the stops of [ADR-461][adr-461].

**What it gives.** On 21,693 invented flights the sensor stuck for 0.4 to 12 s in the climb, then caught up at a steady 10 to 100 m/s (33 to 328 ft/s). The apogees that read low past their
bound went from 2,283 to 134. Of 13,927 sound flights 1 lost its apogee. None of 9,990 with a second motor did, nor any of 6,951 whose canopy opened in the climb. Of 10,472 with a charge near the
top, 10 did, and of 7,086 from a logger that writes each height several times, 5. The seeds, sizes and shares allowed were written down before each set ran. The rules were settled on other flights, and these counts are from the code as merged.

Of the 1,029 sample files that can be read, 2 lose their apogee, and one of them most of its other readings too. One of the two then falls faster than gravity allows. No truth stands beside these logs,
so whether the other was sound isn't known.

**What it leaves out.** Of the 134, 102 were logged once a second, and 25 two to 2.5 times a second: a few samples can't show a bend or a corner. In the other seven the sensor stuck within 0.7 s of
liftoff. A sensor that catches up ever more slowly bends its track as a coast does: of 7,237, 379 still read low, where 431 did. One that sticks twice or more can read low too. The marks also withhold apogees that
were within their bounds: 3,569 of 8,750 on those flights, as the track alone can't say how far a meeting is from the top. [The page][limits] gives the rest.

**Alternatives considered.**

- **The straight climb alone.** A weak second motor that burns almost to the top makes a sound climb straight. It withheld 154 of 5,000 sound apogees on
  flights with a second motor.
- **The corner alone.** A canopy that opens in the climb turns the rocket as sharply. It withheld 1,265 of 3,416 of those.
- **The corner in the median's heights at every rate.** It let more low apogees through, most in slow logs, where three samples cut the corner off.
- **No question of a coast before.** More sound flights with a charge near the top then lose their apogee.
- **Telling the short stay itself.** A coast spends as long within a step and the noise of its top.
- **Giving the apogee as a floor.** The rocket did go that high. But the readings after it, and the smoothed track, would start from a top that isn't one.
