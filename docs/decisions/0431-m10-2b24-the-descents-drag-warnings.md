# ADR-431: M10.2b24, the descent's drag warnings (2026-12-15)

- **Status:** accepted; meets [M10.2b24][m10-2b24] ([ADR-430][adr-430] decision 1); changes no recovery or motor model, sort, tolerance or reference
- **Summary:** The five issues of the descent's drag each get one of [ADR-412][adr-412]'s outcomes. Four are warned of by name wherever HPR Sim prints a flight that meets them: a parachute's one drag coefficient at every speed (#741), the airframe's drag left out under a device (#756), a streamer's pleats (#1165), and a streamer past its correlation's fit or a motor's curve flown as measured at every air pressure (#1264). The fifth, #755, closes on the recovery page's text, which its *done when* asks for.

[m10-2b24]: ../decisions-and-roadmap.md#m10-2b24
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-430]: 0430-m10-2b16-in-three-and-the-flutter-readings-warnings.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[page]: ../physics/recovery.md

**Context.** [ADR-430][adr-430] gave M10.2b24 five issues: #741, #755, #756, #1165 and #1264. Each
bears on the descent rate, the descent time and the drift that `hpr sim`, `hpr compare`, `hpr fit`
and Python's flights print, and #1264 on the apogee too. Each needs one of [ADR-412][adr-412]'s three
outcomes by [ADR-414][adr-414] decision 1's rule: a warning naming it on a flight that meets its
condition, a merged fix meeting its own *done when*, or a cited source showing its sign safe. On
December 15, 2026 none was warned of by name ([the record][record] marked each `warned = false`).

**Decision.**

1. **Four warnings, in `hpr_sim::issues`.** Each holds at any speed, and a flight on a drag of its
   own meets it too, as the separated parts' do: the devices and the motor's thrust are no part of
   the drag's buildup. Each message gives both signs.

   - **#741, `CanopyDragAtSpeed`,** where a canopy, or a drag area given directly, opens. A `.ork`
     file's parachute flies as a drag area, so it warns. The message gives Knacke's 45 in flat
     circular canopies at 0.83 to 0.97 at a main's 15 to 22 ft/s against the table's 0.75 to
     0.80, which way each line length leans, and 0.75 to 0.90 from 30 ft/s, where a drogue falls.
   - **#756, `AirframeDragUnderDevice`,** where any device but a tumble opens. A tumble's drag is
     the airframe's own. The landing line's note (#1252) still sizes it where little is open.
   - **#1165, `PleatedStreamer`,** where a streamer whose drag a correlation gives opens. Nothing
     in a design says whether a streamer is pleated, so it warns wherever one may be, as
     [ADR-414][adr-414] decision 3 rules for a condition a log can't show.
   - **#1264, `PastItsFit`,** with a detail naming what it meets. A streamer warns where it opens
     past any range of its correlation's fit (`StreamerModel::fitted_ranges`), naming the range it
     is furthest past and how far, and counting the rest. Its speeds are those the flight's events
     see it fall at once open, to its release or its landing, on the stack and on the part that
     lands with it: the fastest against the top of the fit's speeds, the slowest against the
     bottom. A motor warns where it
     burns with no nozzle, or no test-stand pressure, given (`motor_curve_as_measured`). No motor
     file records where its curve was measured, so this warns on every such flight.

2. **One variant for #1264.** The record's check takes each issue number once, and #1264 is one
   issue: its two models print in one warning, the streamers' sentence first.

3. **#755 closes on the page.** Its *done when* is the recovery page's text. [The page][page] now
   gives the tumble fit's length range, 2.3 to 2.8 diameters (OpenRocket's Table 3.3), beside its
   size and speed, and the length effect from NASA TN D-540's Fig. 5 (printed p. 13). Tumbling, a
   finless tube 10 to 20 diameters long falls 7 to 12% slower than predicted; flat, 17 to 22%.
   The drag-crisis paragraph places Valetudo's 36.4 m/s at a Reynolds number of about 200,000, the
   start of TR R-474's Fig. 2 fall, and gives both signs there. The summary names length beside
   speed.

**Alternatives considered.**

- **Close #741 on the page and a direction test.** Rejected here: its line-length cases are
  inferences in the research note, and a warning meets ADR-414's rule on every flight it bears on.
- **Close #756 with the collection's measurement.** Rejected here: it needs a new script over the
  private flights' drogue phases; the warning meets the rule meanwhile, and the issue stays open.
- **Close #1264 whole.** Rejected here: its third item, `hpr mc` counting each warning over its
  runs, needs the warnings gathered per run inside `hpr-analysis`, past this increment. `hpr mc`
  prints the nominal flight's, and the issue stays open for the rest.
- **A motor warning only from a high site.** Rejected: the test stand's height is unknown, so no
  site is safely low, and a curve measured high flies a low site's apogee high instead.
- **Read a streamer's speed between events.** Rejected: the flight keeps no trajectory unless
  recorded. The page says a speed can pass the fit between events unseen.

**Consequences.** [The record][record] marks #741, #756, #1165 and #1264 warned and lists #755 as
closed by a fix; [its note][note]'s counts follow. `KnownIssue` gains four variants and
`IssueDetail` one, both `#[non_exhaustive]`; `StreamerQuantity`, `StreamerPastFit`,
`recovery_issue_warnings`, `fit_issue_warnings` and `motor_curve_as_measured` are new public items.
Nearly every `.ork` flight now prints #1264's motor warning, and every flight with a parachute #741
and #756. The guides' outputs follow. No model changes.
