# ADR-432: M10.2b25, recovery events and the parts that drop away (2026-12-15)

- **Status:** accepted; meets [M10.2b25][m10-2b25] ([ADR-430][adr-430] decision 1); changes no recovery, staging or ejection model, sort, tolerance or reference
- **Summary:** The four issues of the recovery events and the parts that drop away each get one of [ADR-412][adr-412]'s outcomes. Three are warned of by name wherever HPR Sim prints a flight that meets them: a dropped part's flight no log has checked (#666), a push whose direction is assumed (#673), and an opening shock no measured hobby opening checks (#1038). #1274 is fixed: `hpr sim` and `hpr mc` note a motor's ejection charge that nothing fires with, the note on a device set above apogee checks each part's own top, and the recovery page gives the main's true height against a barometric altimeter's, and Altus Metrum's rule above apogee.

[m10-2b25]: ../decisions-and-roadmap.md#m10-2b25
[adr-086]: 0086-ejection-impulse-and-tumbling-pieces.md
[adr-153]: 0153-a-orks-recovery-flown-as-openrocket-flies-it.md
[adr-200]: 0200-the-separated-parts-warnings.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-430]: 0430-m10-2b16-in-three-and-the-flutter-readings-warnings.md
[adr-431]: 0431-m10-2b24-the-descents-drag-warnings.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[page]: ../physics/recovery.md
[deploy]: ../research/altimeter-deploy-logic.md
[fast]: ../research/hobby-deployment-fast-logs.md
[loads]: ../research/canopy-opening-loads.md

**Context.** [ADR-430][adr-430] gave M10.2b25 four issues: #666, #673, #1038 and #1274. Each bears
on a number `hpr sim`, `hpr compare`, `hpr fit` or Python's flights print: a dropped part's peak,
descent and landing, a pushed piece's path, the opening shock, and when a charge parts the rocket.
Each needs one of [ADR-412][adr-412]'s three outcomes by [ADR-414][adr-414] decision 1's rule: a
warning naming it on a flight that meets its condition, a merged fix meeting its own *done when*,
or a cited source showing its sign safe. On December 15, 2026 none was warned of by name ([the
record][record] marked each `warned = false`).

**Decision.**

1. **Three warnings, in `hpr_sim::issues`.** Each reads the flight's events and bodies, not its
   drag, so a flight on a drag of its own meets it too. None has a speed edge, and each message
   gives both signs.

   - **#666, `DroppedPartUnchecked`,** a flight line, wherever #179 warns: a booster or a parallel
     stage flies on its own ([ADR-200][adr-200]). The point-mass flight of a dropped part is
     checked by no log, so its peak, descent rate and landing may each read high or low. The
     message points to #179 for the airframe's drag.
   - **#673, `PushDirectionAssumed`,** a flight line, from a new `ejection_issue_warnings`. It
     warns where a push other than zero parts a body with no attitude of its own
     ([ADR-086][adr-086]): the stack after a device opened on it, strictly before the parting, or a
     part flying on its own, at any instant of its own flight, its start too. A device opening at the parting's own instant leaves the push
     on the airframe's axis, so it doesn't warn. The message bounds the error at twice the push
     over the piece's mass. Ejections fly only through the library, so `hpr::Flight` gathers it and
     the `ejected_pieces` example prints it.
   - **#1038, `OpeningLoadUnmeasured`,** a drag line, from `recovery_issue_warnings`, where any
     device but a tumble opens. The message gives both measured sides: on six public 500 Hz logs
     of hobby mains one airframe section's 50 ms peak ran 0.49 to 2.65 times the `Instant` figure,
     above it on four ([the note][fast]); two load-cell flights of one 72 in main measured 0.43 and
     0.29 times it ([its parent][loads]). It names the flattering side, a harness's load read low, and says not
     to size recovery hardware from it.

2. **#1274 fixed, by its own *done when*.**

   - **The motor charge no device listens to.** `hpr sim` and `hpr mc`'s nominal flight note each
     lit motor, not failing, whose design sets a delay in seconds, where nothing fires with its
     charge. A charge is heard where a device, a split or another motor's ignition, set to a charge
     or a burnout of a motor of its stage, fires at the charge's own instant: a `.ork` file's
     `ejection` device, an `ejectioncharge` split or ignition with no delay of its own, or a
     cluster's motors of one delay. One set later, as a `burnout` split whose delay is longer than
     the charge's, leaves the charge unheard: it comes first, and on the climb it parts the rocket
     first.
   - The note names the motor, the delay and the time the charge fires. It gives how far before or
     after apogee, and, before apogee, that it can part the rocket while it climbs; in a stage
     already dropped, it gives the stage's separation instead. The flight still leaves the charge
     out: a `.ork` file's charge fires only for a device set to it ([ADR-153][adr-153]).
   - **A device set above the apogee.** The note checks a device on a part flying on its own
     against that part's own highest point: its apogee event's height, or the split's height where
     it only falls.
   - **The main's height.** [The page][page] says the trigger reads the center of mass's true
     height, while an altimeter reads pressure height above the pad by the standard atmosphere
     ([the makers' manuals][deploy]). From a sea-level pad a 150 m setting fires at 139.6 m true
     height on a day 20 K colder than the standard and 160.4 m on one 20 K warmer, by the
     hypsometric equation.
   - **A main set above the apogee.** The page cites RocketPy's numeric trigger for opening it at
     apogee and quotes Altus Metrum's manual (v1.9.22.2, p. 39): the main fires 2 s after the
     apogee charge. The Chute Release lets go at once; the other makers' manuals don't say. Against
     Altus Metrum the flight's main opens with up to 19.6 m/s less falling speed. Near a vertical
     apogee its opening shock reads low; at one with much sideways airspeed, which an open drogue
     slows over those 2 s, it may read high. The note quotes both makers' rules.

**Alternatives considered.**

- **Fly the unheard charge.** Rejected here: what a charge with nothing set to it parts, if
  anything, the design doesn't say. The issue's *done when* asks for a note; flying it would change
  every such flight's events.
- **Read the main's height as a barometer would under `--weather`.** The issue allows it instead of
  the page. Rejected here: it changes the trigger's model, and the page's figures meet the *done
  when* without a model change.
- **Close #1038 by its own *done when*.** Rejected here: it needs a `refs/` check that reproduces
  the six flights' factors from the cached logs and prints each inflation law's peak ratio on each,
  past this increment. The warning meets ADR-414's rule meanwhile, and the issue stays open.
- **Close #666 or #673.** Rejected: each needs a logged flight of a dropped part, or of a deployment
  with its parting ends known, and none usable is public. Both stay open as evidence rows G13 and
  G20.
- **Note the unheard charge in Python's flights too.** Not done here: Python's flights carry no
  notes of `hpr sim`'s kind. The issue names `hpr sim`'s note.

**Consequences.** [The record][record] marks #666, #673 and #1038 warned and lists #1274 as closed
by a fix; [its note][note]'s counts follow. `KnownIssue` gains three variants, and
`ejection_issue_warnings` is a new public function. Every flight where a parachute or streamer
opens now prints #1038, as [ADR-431][adr-431]'s #756 does; every dropped booster prints #666 beside
#179. `hpr sim` and `hpr mc` now note a lit motor's charge that nothing fires with. The guides' and pages'
outputs follow. No model changes.
