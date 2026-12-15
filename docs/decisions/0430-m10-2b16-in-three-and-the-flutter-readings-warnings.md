# ADR-430: M10.2b16 in three, and the flutter readings' warnings (2026-12-15)

- **Status:** accepted; splits [M10.2b16][m10-2b16] ([ADR-414][adr-414] decision 1) into M10.2b16, M10.2b24 and M10.2b25, each with its own *done when*; meets M10.2b16; changes no sort, tolerance, reference or flutter model
- **Summary:** ADR-414 gave M10.2b16 fourteen recovery and flutter issues. They print in three places that share no code: the fin flutter readings, the descent under the recovery devices, and the recovery events with the parts that drop away. So M10.2b16 is cut in three by those places, and the first, flutter, is met here. A flutter reading now gives its known issues: #675 on every reading, and #1769 where the figure 3 reading passes a fin that flies faster than its flutter speed, which only happens past Mach 2. The flutter page closes #1150, #1155, #1255 and #1769.

[m10-2b16]: ../decisions-and-roadmap.md#m10-2b16
[adr-078]: 0078-fin-flutter-by-naca-tn-4197-the-lower-reading.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-425]: 0425-m10-2b15-in-four-and-the-transonic-margin-and-fins-in-line.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[page]: ../physics/flutter.md

**Context.** [ADR-414][adr-414] gives M10.2b16 fourteen issues on recovery and flutter. Each needs
one of [ADR-412][adr-412]'s three outcomes: a warning naming it wherever HPR Sim prints the number
it bears on, a merged fix meeting the issue's own *done when*, or a cited source showing its sign
safe. A survey on December 15, 2026 read where each one's number prints:

- **Flutter** (5): #675 (no hobby fin's measured flutter), #1150 (coupled and wash-in laminates),
  #1155 (a glued root), #1255 (the taper factor near a rectangle, and wood grain at an angle) and
  #1769 (the figure 3 reading above Mach 2). The flutter readings print through the library,
  `hpr_sim::flutter`, its `fin_flutter` example and the guide *When fins flutter*, whose report
  `cargo xtask guides` writes from the library. Neither `hpr sim` nor Python computes them.
  Four of the five ask for the [flutter page][page]'s text. Drafts of #1150's and #1155's had
  waited on the search index's room.
- **The descent's drag** (5): a canopy's default drag coefficient (#741), a tumbling tube's length
  (#755), the airframe's drag under a drogue (#756), pleated streamers (#1165), and large streamers
  and a catalog motor at altitude (#1264). Each bears on the vertical descent and the drift that
  `hpr sim` and `hpr mc` print.
- **Recovery events and the parts that drop away** (4): a dropped booster's descent (#666), which
  end a pushed part leaves through (#673), the opening load (#1038), and a motor charge no device
  listens to, with the main's trigger height (#1274). Each bears on an event, an opening's load or
  a separated part.

M10.2b15's seventeen issues took four increments ([ADR-425][adr-425]). These fourteen print in three
places that share no code, and two of the descent's ask for a new check of a streamer's or a
motor's range.

**Decision.**

1. **Three increments.** Each *done when* is [ADR-414][adr-414] decision 1's rule over its own
   issues, and each fails on the tree as it stood on December 15, 2026: no issue below was warned
   of by name ([the record][record] marks each `warned = false`).

   - **M10.2b16, flutter:** #675, #1150, #1155, #1255, #1769.
   - **M10.2b24, the descent's drag:** #741, #755, #756, #1165, #1264.
   - **M10.2b25, recovery events and the parts that drop away:** #666, #673, #1038, #1274.

   They keep ADR-414's order, recovery before the design files: M10.2b24 and M10.2b25 come after
   M10.2b16 and before M10.2b17. M10.2b18 still holds M10.2b3's own *done when*, whole.

2. **A flutter reading gives its known issues.** `FlutterPanel::issues` takes the shear modulus,
   the pressure the figure 3 reading is taken at and, if there is one, the flight's summary, and
   returns the `FlutterIssue`s those readings meet, by one rule, `FlutterIssue::met`. The
   `fin_flutter` example prints each after its table, with the materials it holds for and its
   address, and the flutter page quotes it. The guide's report lists each flight's issues by that
   rule, and the guide names them.

   - **#675 warns on every reading.** Nothing in a fin set says whether it is a laminate, built
     up or glued on, so the condition can't be shown, and it warns wherever it may hold, as
     ADR-414 decision 3 rules for a log. It names the kinds that fluttered below eq. 18's speed in
     tests, and gives no figure that can go stale.
   - **#1769 warns where the figure 3 ratio is below the band while `V_f/V` is below 1.** At max q
     the two are tied by `D/G_E = 1/(M · V_f/V)²`, so that can only happen above Mach 2. Taken at
     the launch site's pressure, the ratio is at least the one at max q, so the condition then
     means past Mach 2 at max q.

3. **#1769's sign is stated as not established, and the warning stands for it.** The issue's
   *done when* asks which way the reading errs above Mach 2; the answer given is "not
   established", with each side sourced. Martin (NACA TN
   4197, pp. 4–5) expects a wing flutter-free around Mach 1 to stay so at higher Mach numbers, the
   safe side. But he shows it on wings of full-span aspect ratio 7, "for the higher aspect ratios",
   and says other aspect ratios and sweeps may have another critical Mach range. His unfailed wings
   flew to at least Mach 1.3, how far past it he doesn't say. Aerodynamic heating, left out, lowers
   a fin's true flutter speed, the flattering side. So the page and `FlutterMargin::speed_ratio`
   give both sides with their sources. HPR Sim reports both readings as they are, and adds the
   warning, so the pass never stands alone. The test `a_fin_past_its_flutter_speed_below_the_band_warns`
   pins a fin at Mach 2.5 with `V_f/V` 0.88, below the band at 0.207, that warns, and one at 1.02
   and one in the band at 0.78 that don't, with cases just either side of both edges. Mutation
   probes that drop the warning or move either edge fail it. That
   meets #1769's own *done when*, and the pull request closes it.

4. **#1150, #1155 and #1255 close on the page's text.** Their *done when*s are the page's and
   evidence row G22's words, and the drafts in their comments were checked against the sources.
   Two figures were worked again here. Martin's taper factor, `(λ + 1)/2`, against eqs. 8 and 14's
   `1/(f₁² f₂²)`: from `λ` = 0.870 it is the smaller, and `V_f` reads up to 1.04% high at 0.943.
   `taper_factor_against_the_frequency_factors` pins it. Wood grain at an angle, read as a free
   strip from the Wood Handbook's Tables 5-1 and 5-2: `V_f` 1.47 to 1.59 times high for balsa at
   30° to 45° off the span or the chord, 1.17 to 1.34 for birch, Sitka spruce and basswood. The
   [guide][page] and *When fins flutter* now count three readings that can go the other way.

**Alternatives considered.**

- **M10.2b16 whole in one increment.** Rejected: its three places share no code, and two of the
  descent's issues ask for a new check.
- **A flutter output in `hpr sim`, so the warnings print there.** Rejected here: it would be a new
  user-facing surface, past this increment's scope, and the guardrails hold those to three at once.
  The warnings print wherever HPR Sim prints a flutter reading today.
- **A warning per fin material**, such as #1150 on carbon fiber. Rejected: a material's name
  doesn't say its layup, and the page's text meets the issue's own *done when*.
- **A mounting factor in the flutter speed** (#1155). Rejected: no measurement sizes a glued root
  against a clamp, and a softer root spring's measured onsets run from below 0.42 to 0.65 of a
  stiffer spring's, with a sign that turns past coincidence.
- **#1769 left open, its warning alone.** Rejected: every part of its *done when* is met, and the
  warning still names it for a reader who meets the case.

**Consequences.** The roadmap names M10.2b16, M10.2b24 and M10.2b25 under M10.2b3 and points here
for each *done when*; M10.2b16's line is archived with this record. [The record][record] marks
#675 warned, and lists #1150, #1155, #1255 and #1769 as closed by a fix; [its note][note]'s counts
follow. `FlutterIssue` is a new public type, `#[non_exhaustive]`, so a later warning adds a variant
without a breaking change. The [ADR-078][adr-078] flutter model is unchanged.
