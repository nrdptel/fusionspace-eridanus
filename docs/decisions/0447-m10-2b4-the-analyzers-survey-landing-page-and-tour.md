# ADR-447: M10.2b4: the analyzer's survey, landing page and tour (2026-12-19)

- **Status:** accepted; meets [M10.2b4][m10-2b4] ([ADR-412][adr-412] decision 1); adds no model and changes no tolerance, reference or scoreboard number; decision 3's tour, which only linked a fit from Python, is amended by [ADR-448][adr-448], whose tour runs the fit
- **Summary:** The analyzer gets the simulator's kind of guide. A survey note sets it beside the tools fliers read logs with, each tool's claims re-read on the survey's day. A landing page says what the analyzer is and how far to trust it, and a tour reads the guide rocket's invented log and ends on a public flight. A rule picks that flight: among the logs that reach the landing, the median apogee miss. No measured trace is drawn, since `THIRD-PARTY-NOTICES.md` has no license entry that lets one be drawn from the teams' logs.

[m10-2b4]: ../decisions-and-roadmap.md#m10-2b4
[adr-196]: 0196-the-2026-10-07-product-guides.md
[adr-209]: 0209-the-2026-10-08-best-on-the-market-measured.md
[adr-247]: 0247-the-simulators-guide-in-four-increments.md
[adr-282]: 0282-the-project-tests-each-ui-milestone-itself.md
[adr-337]: 0337-the-macie-xl-predictions-each-flight-s-stored-simulation-flown-as-saved.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-448]: 0448-m10-2b5-python-in-the-analyzers-tour-and-its-comparison.md
[survey]: ../research/analyzer-survey.md
[tools]: ../research/log-analyzer-tools.md
[landing]: ../the-analyzer.md
[tour]: ../analyzer-tour.md
[residuals]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md

**Context.** [ADR-412][adr-412] gave M10.2b4 the analyzer's survey ([ADR-209][adr-209] §11), its
landing page and its tour, in the form of the simulator's guide ([ADR-247][adr-247]), the tour
ending on a public flight ([ADR-196][adr-196] §1). What was there on December 19, 2026:

- **The tools' research:** [a note][tools] and its table read 22 tools' own documents, re-checked
  on December 11. It leaves the axes the analyzer should win on, and where it won't yet, to this
  survey. Both files are at the research notes' 200-line limit.
- **The task pages:** reading a log, a logger of your own, comparing a flight and fitting one. No
  page says what the analyzer is as a whole, and the site's *Product guides* part holds the
  simulator's guide alone.
- **The public flights:** [the residuals report][residuals] reads 7 public teams' logs as the
  analyzer reads any log, and sets each against HPR Sim's flight of the team's design in its
  day's reanalyzed weather. No whole public flight log is committed. RocketPy publishes the
  teams' logs with their permission recorded in its notebooks, and `THIRD-PARTY-NOTICES.md` has
  no entry that lets a trace be drawn from them, so only numbers derived from them are published.

**Decision.**

1. **The survey is a note of its own,** [the analyzer's survey][survey], built on the tools' note
   and table. Each statement about another tool is re-read against that tool's documents on the
   survey's day, or keeps its older date and says so. Its axes are where the analyzer aims to win,
   each tied to a committed report. "Better" stays off the site until M10.2b5's measured
   comparison ([ADR-209][adr-209] §2).
2. **The guide is two pages under *Product guides*:** [the landing page][landing] and
   [the tour][tour], in the simulator's form. Each opens with how far to trust it, and a test
   reads each number in their text from a committed report.
3. **The tour reads the guide rocket's invented log,** the one the comparing page uses, since no
   public log is committed whole. `hpr analyze` is drawn as a terminal figure from the page's own
   run, with balloons, and `hpr compare` is a regenerated text block. `hpr fit` is linked, not
   run: its last digits differ by platform, so a figure of it couldn't be held exactly.
4. **The tour ends on a public flight by a rule:** among the report's flights whose log reaches
   the landing, and whose apogee both the log and the simulation read, the one whose apogee miss,
   without its sign, is the median (the lower of the two middle ones of an even count). The rule picks Genesis today. Its
   numbers stand beside the spread over every flight in the report, the one whose apogee the
   analyzer withholds named with its reason.
5. **No measured trace is drawn.** The pages quote numbers derived from the logs, and both carry
   the Copernicus credit, since the simulated flights fly in ERA5 weather.
6. **A docs review reads both pages cold** ([ADR-282][adr-282] §3), and the pull request records it.

**Alternatives considered.**

- **Commit one public log whole, so the tour runs on a real file.** Rejected: of the public logs,
  Macie XL's repository licenses its files, but [ADR-337][adr-337] decided no file of it is
  committed. Its misses are also the collection's largest.
- **Pick the median over every flight.** Rejected: that picks Cavour today, whose log ends before
  the landing, and the simulator's tour already ends on it.
- **Draw `hpr compare` as a second figure.** Rejected for now: one figure keeps the tour short, and
  the comparison's text block is regenerated and checked just the same.

**Consequences.** The site's *Product guides* part holds both guides, and the start page links
the analyzer's. A rerun of the residuals report that moves the median moves the tour to the new
flight. M10.2b5 adds Python to the tour and the *Compared with* section.
