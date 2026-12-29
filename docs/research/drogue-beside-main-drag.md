# The drag a drogue adds when it flies with an open main

**In short: a dual-deploy drogue hangs several main widths below the main, and no test was found of a small canopy
there. The estimate here is that it adds about 80% of its own drag (50% to 90%). A typical design then lands about 1%
faster than the plain sum of its two canopies says (0.5% to 2.7%).** If the drogue adds nothing, the real landing is
√(1+r) times the simulated one, where r is the drogue's drag area over the main's: 2.5% faster at r = 0.05, 4.9% at 0.1
and 9.5% at 0.2. Tests of a small canopy close above a main, or in its mouth, come out near that, some worse. Every loss
is on the flattering side: no test found has a small canopy and a large one beating their sum.

**How far to trust it.** The speeds for a given loss are arithmetic. The close pairs are measured, on mains 10 to 80 ft
across. The 80% is an **inference** from a measured wake and 14 drogues seen in photos. No flight checks it.

It is for [M2.12][m2-12], which sets simulated descent rates against logs ([ADR-338][adr-338]), and for the [recovery
page][recovery]'s gap on canopies open together. [parachute-low-end-factor.md](parachute-low-end-factor.md) covers a
main's own drag and [broadside-body-drag.md](broadside-body-drag.md) the airframe's. Read 2026-12-16.

**Terms.** r is the drogue's drag area over the main's, each measured alone. The share s is what the drogue adds to the
pair, over its own drag area alone: pair = main × (1 + s·r). The plain sum is s = 1. At s = 0 the pair drags like the
main alone, and below zero it drags less than the main alone.

## 1. Where the drogue is under an open main

**It hangs below the main, upstream of it, not beside it or in its wake.** That holds for the usual rocket with two
parachute bays, drogue in the booster and main in the payload section [1, p. 2].

- **Photos.** Thirteen photos in the reports of seven student teams show 14 drogues under an open main [2 to 7]. All 14
  are below it, 4.0 to 9.5 main widths away (median 5.8). Eleven are clearly past the main's edge sideways, two barely;
  the median offset is 1.0 main width. Pixel reads, good to 15%. One rocket had a payload's canopy open too.
- **The exception** is a drogue that pulls the main out and stays tied to its top, in or near the main's wake (§2).
  Three student vehicles rigged that way were found.

| where the drogue is | published stand-in | share s |
|---|---|---|
| well below the main, the usual case | a body's wake meeting a larger canopy (§3) | about 0.8; 0.5 to 0.9 (inference) |
| in the main's mouth | a 5 ft canopy inside a 10 ft one (§3) | −0.5 (measured) |
| close above the main's top | one canopy trailing another (§2) | about 0; −0.7 to 0.4 (measured) |
| beside the main | clusters of equal canopies (§4) | about 0.7 to 1 (extrapolated) |

## 2. Close above the main: measured, and the small canopy adds about nothing

The US Air Force's recovery guide has the pairs, built for mid-air retrieval [8, Table 6.9, p. 282]. Drag areas are in
ft²; r and s are computed here. The names are canopy types; an annular one is a ring with a large open center.

| system | main alone | small one alone | r | pair | pair / main | s |
|---|---:|---:|---:|---:|---:|---:|
| 79.6 ft tri-conical + 18.75 ft ringslot | 5,385 | 124 | 0.023 | 5,385 | 1.00 | 0.0 |
| 42 ft annular + 23 ft ringsail | 1,315 | 291 | 0.221 | 1,420 | 1.08 | +0.36 |

- The first row's pair repeats the main's own figure, so its zero may be assumed. Two systems are left out: one's small
  canopy is an extension of the main, and one is cut off at the scan's edge.
- **Eleven more points** are in the guide's Fig. 6.46 (p. 281), read from the plot to ±0.01 in drag coefficient. At r
  from 0.05 to 0.22 the pair has 0.92 to 1.07 times the drag of the main alone. The plain sum would be 1.05 to 1.22.
- **Why:** the trailing canopy sits in slowed air and changes the flow round the main, which loses drag too [8, p. 282].
  Behind a canopy-like cup, the dynamic pressure on the wake's center line is 0.57 of the free stream's at 4 cup
  diameters, 0.76 at 6 and 0.85 at 10 [8, Fig. 6.45, read to ±0.03]. A drogue on a longer line can also wander out of
  the wake [8, p. 282], so its s can be higher.

## 3. Below the main: the drogue's wake costs the main

**In the main's mouth, the pair drags less than the main alone.** Sandia's tunnel gave 12.8 ft² for a 5 ft canopy, 58.0
for a 10 ft one and 52.0 for the first tethered inside the second [15, Table 1, p. 1]. So r is 0.22 and s is −0.47. Each
was run at a different speed. No test several widths below was found, so the rest is **inference**:

- **The drogue's own drag is nearly untouched.** The air slows only close to the main: by 1% to 3% at two main widths
  upstream, so the drogue loses 2% to 5% of its drag there, and less at the photos' distances.
- **What its wake can cost.** A parachute's drag falls with the dynamic pressure averaged over its mouth, as Sandia's
  tests of a ribbon parachute behind a body found [10, abstract]. The drogue's wake carries a loss of momentum equal to
  its drag. So, as a rule, a main that catches a share f of that wake loses C_Dp·f of the drogue's drag, and s = 1 −
  C_Dp·f. Here C_Dp is the main's drag coefficient on its inflated mouth, 1.4 to 2.1 from Knacke's Table 5-1 [9, p.
  5-3]. Toroidal hobby mains are about 2.2 ([hobby-parachute-cd.md](hobby-parachute-cd.md)).
- **How much it catches.** The share f comes from the wake's width, for a bell-shaped wake that carries the drogue's
  drag at the center-line pressures of Fig. 6.45. Its growth is close to the guide's measured width: matched to Fig.
  6.44 at 15 cup diameters back, it is 4.4 wide at 8, where the figure shows 4.0. It grows as distance^(1/3).

The table puts the drogue 5.8 main widths below, the photos' median. Each cell runs from C_Dp 2.1 to 1.4. Past 15° the
main catches almost none of the wake.

| angle between harness and airflow | s at r = 0.03 | r = 0.05 | r = 0.1 | r = 0.2 |
|---|---|---|---|---|
| 0°, dead center | −0.69 to −0.13 | −0.44 to 0.04 | −0.09 to 0.27 | 0.22 to 0.48 |
| 5° | 0.21 to 0.47 | 0.26 to 0.50 | 0.35 to 0.57 | 0.47 to 0.64 |
| 10° | 0.96 to 0.97 | 0.92 to 0.95 | 0.87 to 0.91 | 0.83 to 0.88 |

- **The central estimate.** With each photo's distance and sideways offset, the mean s over the 14 is 0.76 to 0.85 at
  every r from 0.03 to 0.2. The worst, −0.46, is a main that hadn't fully opened; without it the mean is 0.81 to 0.91.
- **The rule can read low.** The guide's Fig. 6.43 (p. 280) has cups 2 and 3 times as wide as the body ahead (r of 0.062
  and 0.027). At 10 body widths both lost 7% of their drag, where the rule gives 6.8% and 3.8%. Doubling the rule's
  losses makes the mean s 0.53 to 0.70. So 0.5 to 0.9 is the range used here.
- **Close in, it fails.** With a gap of one cup width those cups lost 12% and 18% (s of −1.0 and −5.5). Koenig's disk
  ahead of a flat-faced cylinder cut the pair's front drag to 0.32 to 0.73 of the cylinder's alone, at gaps of 1 to 2
  cylinder widths [11, Fig. 3a]. So a short harness, with the drogue just under the main's skirt, has no floor here.
- **The airflow's angle decides it.** Solid round canopies swing or glide by 10° or more, ring-shaped (toroidal) ones by
  under 6° ([hobby-canopy-glide-and-swing.md](hobby-canopy-glide-and-swing.md)). A photo doesn't show that angle.

## 4. Beside the main: clusters

Every cluster test found with a drag figure uses equal canopies. None has a small one beside a large one. Two equal
canopies keep 0.89 to 0.99 of their drag each [9, Fig. 5-110, p. 5-124, read to ±0.01], and 0.86 to 0.89 in a 54-knot
tunnel [12, Tables IV and V, pp. 36 to 37]. **Extrapolation:** if the small canopy took all of the pair's loss, s would
be 0.72 to 0.98. Nothing tests that.

## 5. How far it moves the rate under the main

The real rate over the simulated one is √((1+r)/(1+s·r)), where the simulation adds both drag areas.

| share s | stands for | r = 0.03 | 0.05 | 0.1 | 0.2 |
|---|---|---:|---:|---:|---:|
| 0.8 | the usual layout, central estimate | 1.003 | 1.005 | 1.009 | 1.017 |
| 0.5 | the usual layout, low end | 1.007 | 1.012 | 1.024 | 1.044 |
| 0 | the drogue adds nothing | 1.015 | 1.025 | 1.049 | 1.095 |
| −1.1 | the rule with all the wake caught | 1.032 | 1.054 | 1.112 | 1.240 |

**An example.** A rocket simulated at 6.0 m/s (19.7 ft/s) under both canopies has r = 0.1. It lands at 6.06 m/s at the
central estimate and 6.29 m/s (20.6 ft/s) if the drogue adds nothing. Its landing energy rises by 1.9% or 10%.

**Real designs.** Over 117 dual-deploy designs in the project's private collection, the median r is 0.117 and the middle
80% run from 0.028 to 0.298, with drag coefficients as entered. A drogue that adds nothing is worth 5.7% in landing
speed at the median (1.4% to 13.9%), and the central estimate 1.1% (0.5% to 2.7%). NASA Student Launch pairs, on makers'
ratings, run from 0.010 to 0.063 ([parachute-low-end-factor.md](parachute-low-end-factor.md)).

**Other errors are larger or run the other way.** Mains flew at 0.54 to 1.50 of their makers' drag areas on flights with
no fault, leaving out five above 1.5 that a record error may explain (the same note): 36% faster to 18% slower. The
airframe's own drag, which is also left out, slows the fall by 0.2% to 3% under a main
([broadside-body-drag.md](broadside-body-drag.md)).

## 6. What flights show

**The five public flights can't test it.** Their simulated rates hold no drogue drag under the main. Bella Lui and Lince
are flown with one canopy each, and the other three release the drogue as the main opens
(`xtask/src/flight_residuals.rs`). So a lost drogue explains no gap in [the residuals report][residuals].

| flight | r | logged, m/s (90% interval) | simulated, main alone | with the whole drogue added |
|---|---:|---|---:|---:|
| NDRT 2020 | 0.027 | 3.62 (3.08 to 4.14) | 4.69 | 4.63 |
| Prometheus | 0.081 | 6.50 (6.17 to 6.84) | 7.15 | 6.88 |
| Genesis | 0.259 | 11.53 (10.98 to 12.06) | 11.60 | 10.34 |

- **Genesis is the one flight with a large r, and it reads like s = 0.** Its log is within 1% of the main alone, and the
  plain sum falls below its interval. But it also fell 8% faster than simulated under the drogue alone. Correct the
  main's rate by that and s becomes 0.7. Whether the drogue stayed attached isn't stated. It is a lead, not a result.
- **ADR-338's 7.59 m/s gap is out of date.** It was Genesis's, and [ADR-366][adr-366] corrected the log's 19.18 m/s to
  11.53. `hpr` now withholds that rate, a mean, as its last 4.8 s fell at 13.9 m/s ([ADR-476][adr-476]). The five now run from 1.49 m/s slower than the log (Lince) to 1.07 m/s faster (NDRT).
- **No rocket was found flown with its drogue both kept and released,** or with two drogue sizes and a clean main each
  time, in 995 cached documents that mention a drogue, mostly team reports.
- **One flight had the drogue on the main's top** and gives rates: River City Rocketry's subscale of December 18, 2016
  [13, pp. 39 to 48]. The drogue flew about 3 main widths to the side. Counting its drag in full, the team still got a
  main drag coefficient of 1.48, above the expected 1.2 to 1.3: no sign of a loss, on one unstable, windy flight.
- **Fouling is a different problem.** Five reports have the drogue's cord collapsing the main, dragging it down or
  keeping it shut. That can cost most of a main, and nothing here bounds it.

**How many flights it would take.** Flights of one rocket scatter by 10.1% in rate under the main, once corrected for
mass and air density. (The 95% interval is 6.8% to 19.5%, from 14 flights of six rockets in
[parachute-low-end-factor.md](parachute-low-end-factor.md), record errors included.) A 90% chance of seeing a drogue
that adds nothing, at the two-sided 5% level, then takes about 363 pairs of flights at r = 0.05, 96 at 0.1 and 26 at
0.2. Releasing the drogue partway down one descent would test it better.

**What others assume.** No maker's document read gives a figure, and OpenRocket's documentation doesn't mention
interference [14, §4.2.5].

## What this suggests

1. **State the size on the recovery page.** It could say the drogue usually hangs below the main, that losing all its
   drag is worth √(1+r), and that the estimate is far less. It could warn of a harness that keeps the two close.
2. **Give the rate without the drogue too,** where both canopies are open: in `hpr sim`'s landing line, and as a column
   in M2.12. It moves the median design's by 5.7%. It can explain a simulated rate that reads slow, never a fast one.
3. **Don't model the share.** Its central size, about 1%, is far under the 10% scatter between flights of one rocket.

## Open questions

- The drag of a small canopy a few widths below a larger one, how much of its wake a swinging main catches, and unequal
  canopies side by side. Not reached: [8]'s sources for its pairs (its references 180, 183 and 184), [10]'s full text.

## Sources

Team reports and makers' documents state no license: cited only. [8], [9] and [12] are cleared for public release.

1. LOC Precision guide. <https://cdn.shopify.com/s/files/1/0568/7489/3503/files/1994_DD_Instructions-final.pdf>
2. NC State: FRRs of 2017 (p. 47), 2018 (PDF p. 97) and 2021 (PDF p. 102), 2019 PLAR (p. 9), 2025 CDR (PDF p. 42) and
   2026 PLAR (PDF p. 9). <https://ncsurocketry.org/report-archive/>
3. James Madison University, 2026 PLAR, PDF p. 6. <https://sites.google.com/view/jmu-rocketry/documents>
4. Cornell, 2015–16 CDR, p. 40, and Vanderbilt, 2015–16 FRR, p. 129, on the Internet Archive:
   `cornellrocketryteam.com/pdf/Cornell_Rocketry_Team_NASA_SL_CDR.pdf`, `www.vanderbilt.edu/USLI/2016/Reports/`
5. Penn State, 2019 FRR, PDF p. 62, and PLAR, PDF p. 10.
   <https://rocketlabs.psu.edu/files/2019/03/Penn-State-2019-FRR-Report-tl7iq6.pdf>
6. UAH, 2016–17 FRR, p. 43. <https://chargerrocketworks.files.wordpress.com/2018/03/sl_uah_2016-2017_frr.pdf>
7. University of Maryland, 2023 report, p. 36. <https://drum.lib.umd.edu/items/5555aa80-3f2d-480d-b7f9-b18af4293571>
8. Ewing, Bixby and Knacke, AFFDL-TR-78-151 (1978). <https://archive.org/details/DTIC_ADA070251>
9. Knacke, NWC TP 6575 (1991). <https://apps.dtic.mil/sti/pdfs/ADA247666.pdf>
10. Peterson and Johnson, Sandia, SAND-81-0510C, abstract only. <https://www.osti.gov/biblio/6242932>
11. Koenig, Caltech thesis (1978). <https://thesis.caltech.edu/4778/>
12. Heinrich and Noreen, AFFDL-TR-66-104 (1966). <https://archive.org/details/DTIC_AD0809541>
13. River City Rocketry, 2016–17 CDR. <https://www.rivercityrocketry.com/documents/2016-2017/reports/cdr.pdf>
14. OpenRocket technical documentation, version 13.05. <https://openrocket.sourceforge.net/techdoc.pdf>
15. Tadios, Sandia, SAND-90-2124C. <https://www.osti.gov/biblio/6254797>

[m2-12]: ../decisions-and-roadmap.md#m2-12
[adr-338]: ../decisions/0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md
[adr-476]: ../decisions/0476-safety-numbers-that-leaned-to-the-flattering-side-unsaid.md
[adr-366]: ../decisions/0366-the-mains-opening-at-the-likeliest-split.md
[recovery]: ../physics/recovery.md
[residuals]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md
