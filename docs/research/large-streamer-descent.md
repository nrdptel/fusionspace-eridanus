# Large streamers: how fast they fall past the fits HPR Sim flies

HPR Sim flies a streamer larger than 0.075 m² on Carruthers and Filippone's largest curve, held at that area (the
default, [ADR-013](../decisions/0013-streamer-and-tumble-drag.md)), and a `.ork` streamer with an automatic drag
coefficient on OpenRocket's appendix C, eq. C.6 ([recovery](../physics/recovery.md#streamers-larger-than-the-fits)).
Issue #1264 asks which way and how far those miss. This note gathers what measures a large streamer (flight logs,
drop, tunnel and tow tests, makers' tables, the paper's own data), building on [streamer and tumble
drag](streamer-and-tumble-drag.md) and [the NAR streamer reports](streamer-pleat-nar-reports.md). C_D is on the
one-side planform `S = w·l`, AR is `l/w`, and **Inference** marks this note's own arithmetic.

**In short: nothing measures a streamer between 0.161 and 7 m², so #1264's sign is still unmeasured where it asks.
But for a light 6 × 72 in streamer every estimate except one puts the fall faster than the held curve does, so its
error most likely flatters (reads too gentle), by up to about 40% in speed.**

- **The band is empty.** Of more than 600 public team reports and flight folders searched, only RIT's give a
  streamer drogue's size, a mass and a logged rate, for a 7 m² streamer. No drop, tunnel or tow test found measures a
  strip of AR 8 or more above 0.161 m²; the one maker's table found rates streamers of 3.9 m² and up.
- **For a 6 × 72 in streamer on 1.5 kg at sea level** (0.279 m², AR 12) the estimates run from 24.7 to 44.6 m/s;
  the held curve's 26.9 m/s is between 9% fast and 40% slow. Appendix C at 39.8 g/m² reads 51.5 m/s, past all of
  them. #1264's 28.4, 35.2 and 54.3 m/s are the same three readings in air of about 1.10 kg/m³.
- **C_D does not keep falling as S^−0.326.** In the paper's own data the fall is a length trend, present at equal
  Reynolds number, that levels off toward a floor. On RIT's OMEN (7.0 to 8.5 m², AR 132 to 160, 36 m/s) the
  extrapolated trend carries 4 to 5 times too little drag; the held curve is −6% to +16% off in speed.
- **Nearest reading:** on the band's two flat drops (0.103 and 0.161 m²) the held curve and the trend tie, within
  25% in C_D, and appendix C is 3 to 4 times low. At OMEN's size the held curve is nearest, appendix C close if fed
  the weighed fabric. The maker's ratings imply 2 to 9 times OMEN's drag.

Confidence: high on what each source states, medium on the sign, low on the size, which rests on carrying tunnel
data past 18.9 m/s and 1.5 m of length, or slow drops to drogue speeds. It moves #1264's warning (M10.2b16,
[ADR-414][adr-414]) and M2.12's streamer-drogue rows ([ADR-338][adr-338]).

## 1. The one large streamer on a public log: RIT's OMEN (2024)

- **Streamer.** Student-made ripstop nylon with Kevlar, 110 ft (33.5 m) long, 8.25 in wide ([2] p. 26) or 10 in
  ([3] p. 229): 7.0 to 8.5 m², AR 132 to 160, no pleats mentioned. Lengthened to 160 ft for 2025 it weighed
  1,340 g ([3] Table 34, p. 85): 127 to 131 g/m² of planform, all of the weighed item counted (**Inference**).
- **Rate.** The secondary RRC3's 20 Hz log [1] has the drogue at 29.25 s, the main at 125.15 s. Over 45 to 120 s a
  line fit gives 35.9 m/s (117.7 ft/s) at a mean 690.8 mbar; the team read 115 ft/s ([3] p. 230). In 15 s windows
  the drag area holds at 0.27 to 0.28 m² from 45 to 105 s (16.1 kg, ISA): a terminal fall (**Inference**).
- **Mass.** Liftoff 25.04 kg by design ([2] p. 22) less 4,452 g of propellant ([2] p. 55) and the payload that left
  at apogee ([2] p. 57): 16.1 to 16.6 kg (**Inference**; no as-flown mass is stated).
- **Drag** (45 to 105 s, ISA to 20 K warmer, both masses and widths; **Inference**): system C_D 0.032 to 0.044. An
  airframe hanging end-on adds about a tenth (three 6.2 in sections at an assumed C_D of 0.5), more if it swung
  broadside. The streamer alone carries 0.029 to 0.040.

| reading at OMEN | C_D | predicted against logged speed |
|---|--:|--:|
| held curve (the 0.075 m² curve at AR 132 to 160, as HPR Sim flies it) | 0.033 to 0.036 | −6% to +16% |
| the paper's trend, held × (S/0.075)^−0.326 | 0.0075 to 0.0078 | 2.0 to 2.4 times fast |
| appendix C at the weighed 129 g/m²; at 39.8 g/m² | 0.051; 0.022 | −7% to −21%; +22% to +43% |
| RIT's design value, from a maker's rating (section 2) | 0.15 | −46% to −54% |

Predicted is HPR Sim's way, streamer only, against the logged system. **What it cost:** RIT designed for 64 ft/s on
that 0.15 ([2] p. 26), logged 115 ft/s and put the streamer's C_D near 0.05 afterward. The fast drogue left the
main too little time to open, and OMEN landed at 65 ft/s with damage ([3] p. 230): #1264's flattering side, flown.
**OTIS (2025)** flew it at 160 ft (10.2 to 10.5 m²) with a pilot chute of unstated size ([3] p. 40); its log [1]
gives 32.2 m/s, a system C_D of 0.044 to 0.053 with the pilot chute in: a bound only (**Inference**).

## 2. The one maker's table: Rocketman's Extreme Streamers (2022)

RIT took its 0.15 from Rocketman's streamer page ([3] ref. 19). Its 2022 copy [13] rates 10 in wide, 1.1 oz ripstop
streamers 50 to 250 ft long (3.9 to 19.4 m²) by area alone: 0.207 lb per square foot as a main at 25 ft/s, 0.621
as a drogue at 75 ft/s. At sea level that is C_D 0.28 and 0.093 at every length (**Inference**); one C_D would
need 9 times the load at 3 times the speed, not 3. The page doesn't say how the ratings were found. The drogue
rating is 2.1 to 2.9 times OMEN's logged system C_D, though OMEN's streamer is about twice as heavy per area
(Rocketman's 100 ft weighs about 60 g/m² with its hardware) and should drag more, not less. The held curve reads
0.038 at the 100 ft size. The page's 6 in streamers, 15 to 60 ft, carry only an airframe size.

## 3. The two drops in the band

The project's notes hold the only flat streamers measured in the band, free drops of AR 10 strips under a small
weight at one end (each reading's C_D against the drop's):

| drop | S, m² | fabric | speed | C_D | held | trend | C.6 |
|---|--:|---|--:|--:|--:|--:|--:|
| Kidwell NARAM-43 [4] | 0.103 | crêpe paper 32 g/m² | 2.8 m/s | 0.155 | 0.130 (−16%) | 0.117 (−25%) | 0.037 |
| Stenberg NARAM-52, rolled [5] | 0.161 | Fibafilm ~42 g/m² | 5.2 m/s | 0.108 | 0.130 (+20%) | 0.101 (−6%) | 0.039 |

Both carry 1.1 to 1.4 times the drag of the paper's cotton law at their size, and 1.6 to 2.0 times its polyester
law with the width factor (section 4). But they ran slow: m″g/q, fabric weight over dynamic pressure, is 0.025 to
0.062 in the drops, under 0.008 at the tunnel's 18.9 m/s and under 0.001 at 30 m/s, and a free luff adds 5% to 34%
at 6.6 m/s but −6% to +8% at 18.9 m/s ([6] Figs. 11, 12). The extra drag may fade at drogue speeds (**Inference**).

## 4. What the paper's own data say about size

C_D read from the plotted markers of Carruthers and Filippone's Figures 2 to 4 and 9 to 12 [6], which reproduce the
printed fits within about 0.003 (**Inference** throughout):

- **Not a Reynolds-number effect.** At AR 10 and an equal Re of about 6 × 10⁵, the 0.025 m² streamer at 18.15 m/s
  reads 0.179 and the 0.075 m² one at 10.17 m/s reads 0.127: S^−0.31, nearly the whole trend.
- **A length trend.** At an equal length of 0.866 m (AR 30 at 0.025 m², AR 10 at 0.075 m²) the printed fits give
  0.110 and 0.130: three times the area at the same length *raises* C_D 18%. The nine cotton streamers fit
  C_D = 0.165 l^−0.833 w^0.164 (l, w in m; rms 2.4%): at fixed AR, S^−0.335 AR^−0.498, near the paper's fits.
- **It levels off.** Each fabric's 5 cm wide series (l 0.5 to 1.5 m) fits C_D = a/l + b within 1.5%: cotton
  (177 g/m²) a = 0.079 m, b = 0.019; polyester (64 g/m²) a = 0.059 m, b = 0.011. So drag area is a·w + b·S: a drag
  per unit width, as a flapping-flag model has ([12] pp. 20–21), plus 1.1 to 1.4 (polyester) or 1.9 to 2.3 (cotton)
  times turbulent skin friction on both faces. Eq. C.6 [7] has this form: C_D·S = 0.034 (ρ_m + 25)/105 (l + 1 m) w.
- **Fabric and speed.** At the top speed polyester reads 0.71 to 0.73 times cotton; from 6.6 to 18.9 m/s C_D falls
  7% to 18% at most sizes. The "drag crisis" is a step on the AR 3.3 flag; no AR 10+ strip shows one to Re 1.9 × 10⁶.
- **Carried to OMEN** (33.5 m), the power law gives 0.007, but cotton's a/l + b with the cotton width factor
  (w/0.05)^0.164 gives 0.027 to 0.028, 0.67 to 0.98 of OMEN's streamer-only C_D. A floor explains most of it.

## 5. Flags: large and measured, but no help with the sign

- **Fairthorne's tunnel flags** (1931, via Hoerner's Fig. 46 [8]; 1.22 m hoist, 24.4 m/s): at 78 g/m² C_D *rises*
  with length, 0.036 to 0.185 from a quarter of the hoist to four times it. On a square flag 4 times the fabric
  weight gives about 7 times the C_D (0.03 to 0.22), against 2.8 times in appendix C's fabric factor.
- **Towed nylon flags** [9] of 3.7 to 56 m² (AR about 1.5, 27 to 49 m/s, 1984): the load fit W = 0.0730 V² √A (SI;
  height and gust factors 1) is C_D = 0.119/√S at 1.225 kg/m³, 0.062 to 0.016 (**Inference**): drag grows with size.
- **Eurocode's free-flag rule** [10] reads 3.5 to 5 times under both drops (**Inference**).

## 6. The 6 × 72 in streamer: every reading and estimate

On 1.5 kg at sea level (ISA, 1.225 kg/m³); w 0.152 m, l 1.829 m, S 0.279 m², AR 12. All **Inference**.

| reading or estimate | C_D | m/s | held against it |
|---|--:|--:|--:|
| Kidwell's drop, carried by AR^−0.494 only | 0.142 | 24.7 | +9% |
| **held curve (HPR Sim's default)** | 0.119 | 26.9 | 0% |
| Kidwell's drop, carried by AR^−0.494 and S^−0.326 | 0.102 | 29.0 | −7% |
| Stenberg's rolled drop, by AR^−0.494 only | 0.099 | 29.6 | −9% |
| Stenberg's rolled drop, by AR^−0.494 and S^−0.326 | 0.083 | 32.3 | −17% |
| the paper's trend (a reading) | 0.077 | 33.4 | −19% |
| the paper's cotton law, 0.165 l^−0.833 w^0.164 | 0.073 | 34.3 | −21% |
| polyester a/l + b, with the cotton width factor | 0.052 | 40.7 | −34% |
| polyester a/l + b as tested, 5 cm wide | 0.043 | 44.6 | −40% |
| appendix C at 39.8 g/m² (a reading; 0.030 at 35 g/m², 0.048 at 71) | 0.032 | 51.5 | −48% |

The slow end carries drops made at 3 to 5 m/s up to 30 m/s with no speed correction, where section 3's free-luff and
fabric-weight effects should fade. The fast end carries clamped strips from 1.5 m and 18.9 m/s, past which the
paper's C_D was still falling with speed. Neither is measured; the held curve sits at the slow end either way.

**The airframe pulls the other way:** HPR Sim leaves it out under a deployed device, and OMEN's end-on airframe was
a tenth of its drag. A builder's 3 lb section and 4 lb finned one, each under a 70 in and a 40 in streamer, fell 92 and
55 ft/s [11], 3.7 times apart in drag area (**Inference**). A too-gentle reading understates the drogue's speed at
main deployment and landing, the worst class of error, and overstates drift; appendix C errs the other way.

## What this suggests

- **#1264's warning** (M10.2b16) can state its sign: on the default model a streamer above 0.075 m² most likely
  falls faster than shown, by up to about 40% for light fabric, with nothing measured from 0.161 to 7 m². On
  appendix C a light-fabric streamer most likely falls slower than shown, so its drift reads short.
- **M2.12's drogue rows:** OMEN (MIT-licensed [1]; OTIS as a bound) could join the public rows, marked not predicted
  first. In the private collection, unopened here (predictions-first, [ADR-338][adr-338]; a held-out half,
  [ADR-332][adr-332]), a light streamer drogue above 0.075 m² should read too gentle unless the airframe offsets it.
- **A model to consider** (an idea): drag area a·w + b·S by fabric class, from the paper's 5 cm series; appendix C's
  form, the paper's trend, within a third of OMEN on cotton values. It needs a test at 15 to 50 m/s first.
- **A measurement that would settle the band:** a flat 6 × 72 in nylon streamer at a known mass, towed at 20 to
  35 m/s on a load cell or dropped from high enough to reach terminal speed. The recovery page's "Streamers larger
  than the fits" could show Stenberg's rolled drop, OMEN and the maker's ratings beside Kidwell's.

## Open questions

- **Logged descents in the band.** Six Rocketry Forum threads refuse plain fetches (HTTP 403, also via the Wayback
  Machine): ids 167944, 91533, 47427, 159022, 134452 and 13882 under rocketryforum.com/threads/. A browser could
  read them; one's search text mentions a 5 in × 6 ft Mylar streamer (0.23 m²) on rockets near 14 lb.
- RIT's two L1 test flights with 40 ft × 8.5 in streamers "agreed well" with OpenRocket ([3] p. 88), no numbers
  printed; at 2.6 m², AR 56, the held curve and appendix C on the weighed fabric agree anyway (0.054 to 0.055).
  Also open: OMEN's as-flown mass, width and air temperature; and OTIS's pilot chute.
- **Speed, fabric, twirl.** No streamer's drag is measured above 18.9 m/s (if C_D keeps falling with speed, the
  held curve flatters more, by an unbounded amount); none on ripstop or Mylar of 35 to 70 g/m²; and none for a
  rocket twirling under its streamer (appendix C's "labile" regime).
- **Not reached:** Fairthorne's report (HTTP 502), the flagpole makers' 1984 report, Auman's ribbon papers (AIAA
  2001-2011, 2005-1618), Virot, Amandolese and Hémon (2013), and seven other makers' streamer pages. Apogee's Peak
  of Flight 244 gives no measured C_D and says to drop-test [14].

## Sources (all read 2026-12-10; cite only unless marked)

1. RIT Launch Initiative, flight-data (MIT: may be cached and quoted), commit ffa9f44,
   `2024/OMEN/OMEN_RRC3_Secondary_SN2.csv`, `2025/OTIS/`. https://github.com/RIT-Launch-Initiative/flight-data
2. RIT Team 76, "The OMEN Sounding Rocket", 2024 Spaceport America Cup technical report, pp. 22, 26, 55 (Table 34),
   57 (Table 38). From https://www.soundingrocket.org/2024-sa-cup.html
3. RIT Team 144, "OTIS Sounding Rocket", 2025 IREC technical report, pp. 40, 85, 88, 229, 230 and ref. 19.
   https://drive.google.com/file/d/1DUdnIm7qJKqIQReoHlTyHGtajVqRMU5W/view, via esrarocket.org/past-irec-events
4. C. Kidwell, "Streamer Duration Optimization", NAR R&D, NARAM-43 (2001), as read in the streamer drag note.
5. A. Stenberg, "Updated Streamer Testing Using High Altitude Drop Method", NARAM-52, Test 1, as read in the NAR note.
6. A. C. Carruthers and A. Filippone, "Aerodynamic Drag of Streamers and Flags", *J. Aircraft* 42(4), 2005,
   976–982, https://doi.org/10.2514/1.9754; author post-print (Table 1, Figs. 2–4 and 9–12),
   https://pure.manchester.ac.uk/ws/files/29884977/POST-PEER-REVIEW-NON-PUBLISHERS.PDF
7. OpenRocket Technical Documentation v13.05 (CC BY-SA), appendix C, pp. 113–117; §3.5, pp. 53–55.
   https://openrocket.sourceforge.net/techdoc.pdf
8. S. F. Hoerner, *Fluid-Dynamic Drag* (1965), p. 3-25, Fig. 46, after R. A. Fairthorne, ARC R&M 1345 (1931).
9. NAAMM, ANSI/NAAMM FP 1001-07, *Guide Specifications for Design of Metal Flagpoles* (2007), p. 3; §4.1, Eq. 4M
   and its note, p. 9. https://acmelingo.net/wp-content/uploads/2021/01/FP1001-07.pdf
10. EN 1991-1-4:2005, Eurocode 1, Part 1-4, Table 7.15, p. 79, via
    https://web.archive.org/web/20130813053456/https://law.resource.org/pub/eur/ibr/en.1991.1.4.2005.pdf
11. jmomenee, "High Power Rocket Launch with Drogue Streamers/ Camcorders", RocketReviews, 2013-01-20, Wayback copy
    20130720153334 of http://www.rocketreviews.com/high-power-rocket-launch-with-drogue-streamers-camcorders.html
12. G. Raynaud and K. Mulleners, "On the wake and flapping dynamics of different aspect ratio flags",
    arXiv:2602.06237 (2026; CC BY 4.0: may be cached with credit). https://arxiv.org/abs/2602.06237
13. Rocketman, "Streamers" (with the Extreme Streamer ratings), Wayback copy 20220521192740 of
    https://the-rocketman.com/streamers/
14. Apogee Components, *Peak of Flight* 244 (2009), pp. 2–9.
    https://www.apogeerockets.com/education/downloads/Newsletter244.pdf
15. Searched, no usable streamer: Spaceport America Cup reports (2018, 32; 2024 to 2026, 412), 132 Student Launch
    reports, AerospaceNU's 44 launch folders, RocketPy's 8 flight notebooks, `validation/reports/flight-residuals.md`.

[adr-338]: ../decisions/0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md
[adr-332]: ../decisions/0332-m2-7-in-two-the-halves-and-the-fits-guard-then-predictions-first.md
[adr-414]: ../decisions/0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
