# How much heavier finished high-power rockets fly than their design files

Re-checked 2026-12-09: 46 claims corrected.

**In short: a median +6.8% of dry mass, from −20% to +40%, and a weighed mass doesn't remove the high bias.** This
note collects 23 pairs of one rocket's design-file mass and its as-built mass: 16 from NASA Student Launch reports (the
Critical Design Review (CDR) estimate against the Flight Readiness Review (FRR) as-built mass) and 7 from builders'
reviews, forum threads and a Spaceport America Cup report; a weighing is stated for 14. The median growth is +6.8%, the
interquartile range (IQR) −0.8% to +13.2% and the spread (IQR ÷ 1.349) 10.4%. Without six pairs whose design changed
between the reports, the 17 give +7.1% and 8.9%; with one value a team, the 12 give +6.9% and 7.6%. Before the re-check
the note gave +7.4% and 10.75% over 24 pairs, the figures the project draws. Through [apogee-bias](apogee-bias.md)'s
elasticities (−0.32% to −0.90% of apogee per 1% of dry mass), the median makes a simulation built from the file read
2.2% to 6.1% high: 27% to 77% of the private collection's +8.0% mean bias over 60 flights
([accuracy](../accuracy.md#real-flights-of-the-private-collection), read 2026-12-09), if its files carry no weighed
override, which nobody has counted. Five of six Student Launch simulations on the weighed mass still read 3.6% to 18.4%
high, so mass is one cause of several. How sure: high on each pair's numbers; medium on like-for-like, as many have a
second reading; low on the median as a population figure: one team supplies 9 of the 16 and forum pairs pick themselves.

## How the pairs were read

- **File mass:** the CDR report's stated estimate (OpenRocket, RockSim or CAD sums of parts), or the poster's file mass.
  **As-built mass:** the FRR's stated as-built or measured mass, or the poster's scale reading.
- Both sides are reduced to the rocket with no motor and no ballast; growth is as-built ÷ file − 1. A loaded motor is
  the team's figure (each report's own where the two differ by over 0.1 lb, as for NC State 2023 and 2024), otherwise
  ThrustCurve's total mass [S12]. Student Launch teams add ballast on purpose to hit their target apogee, capped at 10%
  of the unballasted pad weight [S11]: a deliberate change, not growth.
- A pair is like-for-like only if no report states a change of airframe material, a nose cone reused from another
  rocket, a main parachute of another size, a cut subsystem or a length change of over 2 in. Smaller stated changes (fin
  size, a drogue, a shock cord, batteries, sensors) pass. Three such pairs were set apart from the start; the re-check
  found six more, kept in the table and marked †, as the first reading counted them. Eleven more team-seasons were
  dropped: totals that disagree or only repeat the CDR's (4), no total on a common basis (3), dead links or no FRR
  posted (4). Five more teams' sites, and Purdue's for 2024–2026, gave no pairs.
- Quartiles are inclusive (Python `statistics.quantiles`). Page numbers are PDF page indices, not printed numbers.

## 1. Student Launch: CDR estimate against FRR as-built (16 pairs)

| team, season | CDR file | FRR as-built | growth | airframe | source, pages |
|---|---|---|---|---|---|
| NC State 2015 | 18.0 lb loaded | 19.9 lb, unpainted | +13.0% | Blue Tube | [S1] CDR p. 6, 19; FRR p. 8 |
| NC State 2016 † | 29.3 lb loaded | 33.7 lb loaded | +20.8% | fiberglass | [S1] CDR p. 10; FRR p. 9, 12, 31 |
| NC State 2017 † | 49.6 lb loaded | 52.6 lb loaded | +7.7% | fiberglass | [S1] CDR p. 12; FRR p. 12–14 |
| NC State 2020 | 43.5 lb with motor | 47.5 lb liftoff | +11.3% | fiberglass | [S1] CDR p. 11; FRR flysheet |
| NC State 2022 | 37.41 lb, 3 ballast | 45.48 lb, 0.7 ballast | +39.6% | fiberglass | [S1] CDR 30–31; FRR 16, 48, 49 |
| NC State 2023 | 40.71 lb, 0.75 ballast | 42.5 lb, 3.7 ballast | +2.8% | fiberglass | [S1] CDR 12, 31, 32; FRR 14, 18 |
| NC State 2024 † | 37.89 lb dry | 51.61 lb, 2.58 ballast | +6.2% | fiberglass | [S1] CDR 12; FRR 11, 28, 33, 34 |
| NC State 2025 | 30.41 lb dry | 30.8 lb dry | +1.3% | fiberglass | [S1] CDR p. 17; FRR p. 18 |
| NC State 2026 † | 31.15 lb dry | 30.75 lb dry | −1.3% | fiberglass | [S1] CDR p. 12; FRR p. 12–13 |
| Georgia Tech 2018 | 37.38 lb liftoff | 39.734 lb with motor | +8.2% | fiberglass | [S2] CDR sheet; FRR p. 9 |
| Purdue 2020 | 53.4 lb liftoff | 38.0 lb weighed | −20.2% | fiberglass | [S3] CDR p. 16; FRR p. 35–36 |
| Notre Dame 2021 | 771.2 oz with motor | 793.7 oz, 36.7 ballast | −2.3% | Kevlar, glass | [S4] CDR p. 13; FRR p. 11 |
| Notre Dame 2022 | 805.1 oz with motor | 823.0 oz, 36.4 ballast | −2.9% | carbon | [S4] CDR p. 26; FRR p. 26 |
| Toledo 2024 | 17.92 lb dry | 20.48 lb dry | +14.3% | cardboard | [S5] CDR p. 10; FRR p. 13 |
| Toledo 2025 † | 666.25 oz dry | 664.34 oz dry | −0.3% | fiberglass | [S5] CDR p. 13; FRR p. 13–15 |
| Toledo 2026 † | 35.16 lb dry | 32.6 lb dry | −7.3% | fiberglass | [S5] CDR p. 13; FRR p. 13–14, 47 |

The masses shown are the reports' own totals, before the reduction. **† breaks the rule.** Toledo 2026's FRR drops the
air brakes; its own designed 40.4 lb against a measured 40.9 lb is +1.2% wet, +1.6% with the 8.3 lb motor off both.
Three changed the main parachute's size: Toledo 2025 (192 to 144 in), NC State 2016 (5 to 7 ft) and NC State 2026 (120
to 96 in). NC State 2017 grew 3 in. in construction and NC State 2024 2.43 in., each mostly a nose cone longer than its
file's. **Corrected in the re-check.** NC State 2024's as-built total holds 2.58 lb of ballast, 1.92 lb of it in the fin
system's line (3.68 lb without, FRR p. 28); taking off only 0.66 lb had given +11.3%. NC State 2023 had read −3.4%,
with ThrustCurve's 3.96 lb case off each report's dry mass, but its CDR total books "Motor Casing, Propellant" at 10 lb
and its FRR flysheet 8.0 lb. Georgia Tech 2015 (+10.2%) is set aside: its FRR flysheet's 16.9 lb is the CDR's 16.88 lb
to one decimal, a total that holds a 605 g margin: the pair was the margin, not a weighing. **Other readings.** NC State
2016's FRR flysheet says 32.1 lb (+13.2%); NC State 2020's text says "nearly 3 pounds" (+8.5%); Purdue compares 48 with
55 lb (−15.6%), its weighed rocket unpainted. With those three and NC State 2023 at −3.4% the median is +3.8%. A
weighing is stated for 7 of the 16 as-built masses; 8 more are itemized tables; NC State 2023 gives only a total.

**Summary:** median **+4.5%**, IQR −1.5% to +11.7%, range −20.2% to +39.6%, mean +5.7%; 10 heavier, 6 lighter.
Without the six †: 10 pairs, median +5.5%, IQR −1.4% to +12.6%, mean +6.5%; 7 heavier, 3 lighter. The three pairs
set aside from the start (NC State 2021 +10.4%, 4 in. longer; Notre Dame 2023 −3.2%, a lighter nose from an earlier
year; Notre Dame 2018 −8.5%, carbon replaced by phenolic) bring n = 19 to a median of +2.8%. **One team weighs
heavily.** NC State is 9 of the 16. The teams' medians are +7.7% (NC State), +8.2% (Georgia Tech, one pair), −0.3%
(Toledo), −2.6% (Notre Dame) and −20.2% (Purdue, one pair); their median is −0.3%, or +8.2% without the †, which
leaves Toledo its 2024 pair. Seasons 2015–2020 grew a median +9.7% (n = 6), seasons 2021–2026 +0.5% (n = 10).

## 2. Builders' files against the scale (7 pairs)

| rocket (source) | file | scale | growth | airframe | file built from |
|---|---|---|---|---|---|
| Madcow DX3 [S6] | RockSim about 17 oz | 18.2 oz | +7.1% | cardboard | unstated |
| Apogee Saturn 1B [S7] | maker's RockSim 13 oz | 17.1 oz | +20.7% | cardboard, formed wraps | the kit's file |
| LOC Minnie-Magg [S8] post 6–8 | LOC's RockSim 68.1 oz | 76.1 oz | +1.5% | kit's cardboard | the kit's file |
| AGM-88 kit [S9] post 1 | OpenRocket 9.6 oz | 13.4 oz | +39.6% | kit's cardboard | unstated |
| scratch low-power [S10] post 1 | RockSim 4.26 oz | 4.55 oz | +6.8% | unstated | weighed parts |
| Estes ESAM [S14] post 1 | OpenRocket about 3 oz | 3.4 oz | +13.3% | kit's cardboard | unstated |
| 2018 IREC hybrid [S15] p. 21 | OpenRocket 176 lb | 173 lb | −2.3% | carbon | weighed parts |

Three airframes are the kits' as sold; their posts don't say. Two rows take off nose weight added beyond the plan: 40 g
of clay on the Saturn 1B, over the plan's 20 g, and about 7 oz on the Minnie-Magg (raw +11.7%; a Kevlar shock cord also
replaced the kit's, post 4). Three rows are approximate: the DX3's file is about 17 oz (+4.0% to +10.3% at 17.5 or 16.5
oz), the ESAM's about 3 oz (+9.7% to +17.2% at 3.1 or 2.9 oz; its scale mass has no parachute), and the hybrid's masses
read as loaded beside its report's 178 lb liftoff weight (p. 37), so the 48 lb of propellant listed there comes off both
(−1.7% as printed). A Quest Starhawk [S13] post 15 is set aside: whether its 40 g file held the motor isn't stated
(+13.9% of dry mass if so, −38.5% if not). **Summary:** median +7.1%, IQR +4.1% to +17.0%, range −2.3% to +39.6%;
the five files from catalog or unstated parts ran a median +13.3%, the two from weighed parts −2.3% and +6.8%. Five of
the seven are cardboard rockets under 3 kg, and three of the four forum threads opened on a mismatch. **A kit maker's
printed weight is not a file:** it may be padded ([S16] post 5), bare parts or a shipping weight ([S27] post 5).

**Pooled, by reading.** All 23: median +6.8%, IQR −0.8% to +13.2%, IQR ÷ 1.349 = 10.4%; 16 heavier, 7 lighter.
Without the six †: 17 pairs, +7.1%, +1.3% to +13.3%, 8.9%. One value a team (five team medians, seven builders): 12
values, +6.9%, −0.8% to +9.5%, 7.6% (without the †: +7.6%, +0.5% to +13.6%, 9.7%). The 54 ways of taking one pair a
team give medians of +4.1% to +7.6% and spreads of 7.6% to 13.1%. With section 1's four other readings the 23 give
+6.8%, −1.8% to +13.1% and 11.0%. **Before the re-check** the 24 pairs gave +7.4%, −1.4% to +13.1% and 10.7% (10.75%
from the rounded quartiles, the figure in use). Four pairs moved: the median fell 0.6 points, the spread 0.4.

## 3. Where the growth comes from, with sign

- **Heavier (sim high).** About 145 g of adhesive, mostly fin fillets, on a mid-power kit: 14.4% of its parts mass [S17]
  post 1. Hardware a file leaves out: eye bolts, U-bolts, quick links, t-nuts, GPS (Georgia Tech 2018 [S2] FRR p. 8, 10,
  43; Toledo 2024 [S5] FRR p. 30–31). A material density below the product's: RockSim's G12 fiberglass in NC State
  2022 [S1] FRR p. 47. Paint: 18.4 g, 32% of an unpainted low-power rocket [S18].
- **Lighter (sim low).** Parts lighter than their online listing (Notre Dame 2021 [S4] FRR p. 10), payloads lighter than
  budgeted (NC State 2023, Purdue 2020), and catalog defaults that run heavy: one RockSim paper-tube default is about
  three times the vendor's weight for the same tube [S19] post 4. **Inference:** catalog masses set the scatter's width,
  either sign; glue, paint and hardware set its offset, always heavier.

**A first-principles bound for paint.** A gloss spray paint's data sheet gives 25–50 µm of dry film a coat and no
density [S20] p. 2. **Inference:** at an assumed 1.2–1.5 g/cm³, four coats weigh 120–300 g/m². On a 102 mm × 1.5
m cardboard rocket of 2.5 kg (0.68 m², body 0.48 m² plus assumed fins) that's +3.3% to +8.2% of dry mass; on a 98 mm
× 2.0 m fiberglass rocket of 6 kg (0.84 m², body 0.62 m²), +1.7% to +4.2%: paint's share falls with size. Epoxy has
no such bound: six concave 6 mm fillets, both sides of three 25 cm roots, weigh about 13 g (density 1.11 [S21] p. 1),
0.2% of 6 kg; a builder measured 0.3 oz a fillet pair on a 6 in root [S26] post 18 (**Inference:** a 1.1 cm radius).

## 4. A weighed mass doesn't close the gap

| flight | simulation with the as-built mass | flown | sim error | source |
|---|---|---|---|---|
| NC State 2020 | 3,775 ft, RockSim, mass and CG overridden | 3,187 ft | +18.4% | [S1] FRR p. 37, 84 |
| NC State 2021 | 3,431 ft, weights overridden | 2,995 ft | +14.6% | [S1] FRR p. 100, 104–105 |
| NC State 2022 | 3,676 ft, weights from the test flight | 3,294 ft | +11.6% | [S1] FRR p. 47, 83 |
| NC State 2024 re-flight | 3,950 ft, 52.5 lb, drag cut 15% | 3,812 ft | +3.6% | [S1] addendum p. 6, 12 |
| Georgia Tech 2018 | 5,060 ft, actual masses | 4,734 ft | +6.9% | [S2] FRR p. 84 |
| NC State 2018 | file 44.5 lb against a 44.3 lb scale | 4.4% above sim | −4.2% | [S1] FRR p. 94 |

Five of six read high, by 3.6% to 18.4% (6.9% up without the 2024 run, whose drag was fitted to an earlier flight of the
same rocket); two reports blame an unpainted or rough finish [S1] 2020 FRR p. 87, 2021 FRR p. 104. The six are not every
such flight: Toledo 2026, simulated at its measured 40.9 lb with a hand-set drag coefficient of 0.80, flew 5,327 ft
against 4,078 ft, 23.4% low [S5] FRR p. 47, 99, 105–106. In [apogee-bias](apogee-bias.md) §2, Niskanen's small
rocket, every part weighed, still ran 16% and 7% high on two motors; his hybrid, its mass set from the scale, ran 16%
low; his thesis prints no computed mass beside a measured one [S22] printed pp. 83–87.

## 5. What the tools and the rules say

- OpenRocket's wiki and user guide tell users to match the simulated mass to the finished rocket, glue, paint and decals
  included, with a stage-level override, and give no number [S23], [S24].
- No Student Launch handbook read (2020, 2022, 2024, 2026) sets a numeric growth margin. They ask for a "mass statement
  and mass margin" at CDR; of the four, only 2026's requires FRR simulations of the as-built vehicle [S11].
- Teams set their own: Notre Dame follows the aerospace mass-growth-allowance standard, AIAA S-120A, at 1.97% (2022)
  [S4] CDR 2022 p. 26, about 2.6% from its 2023 table (p. 29–30); Toledo 7.14% (2024 FRR p. 31); Georgia Tech 10%
  (2015 CDR p. 35) and 30% (2017 CDR p. 7). A 2018 Spaceport America Cup team required at least 10% [S25] p. 3.

## What this suggests

1. **Split by them, 2026-12-14** ([report](../../validation/reports/fixture-flights.md#the-bias-by-the-designs-mass-override)): +12.50% on the 34 flights with a
   whole-rocket override, +2.15% on the 26 without, not 2.2–6.1 points higher; but no file says it was weighed, and 23 are two sources'.
2. **Re-derive the as-built mass term from the re-checked pairs.** The Monte Carlo default's 10.75% and the accuracy
   page's 7.4% come from the first reading; the 23 give 10.4% and +6.8%, the readings above 7.6% to 11.0%.
3. **The "weighed against estimated mass" idea** ([ideas](ideas-design-and-physics.md)) gains a number to print: a built
   rocket runs a median 6.8% above an un-weighed file, one in four by more than 13%.
4. **Teams' FRRs and addenda are an oracle source,** pairing a weighed mass with a flown apogee (section 4):
   [sl-weighed-mass-flights](sl-weighed-mass-flights.md) §3 has since listed 14 such flights.

## Open questions

- **How many of the collection's overrides were weighed?** 34 of the 60 flights override the whole rocket; no file says.
- **Whether the † pairs belong.** **Inference:** a nose cone built longer than its file is as-built growth; a
  parachute swap or a cut subsystem is a design change. Both counts are given.
- **Growth in hobby high-power files.** [hpr-flyer-mass-growth](hpr-flyer-mass-growth.md) has since added 12 single
  flyers' fiberglass rockets (median +7.6%). Heavy builds get threads, so forum medians likely overstate growth.
- **Elasticity.** The −0.32% to −0.90% comes from two other rockets; these rockets' own were not measured.
- **Dropped in the re-check:** the spread of 17 kit weights about their printed figures; 11 sat on unlisted pages.

## Sources (read 2026-10-16, re-read 2026-12-09)

Team reports and data sheets carry no license: cited, cached under `refs/` only; all else is cited only. NASA's
handbooks are US government works. [S4] timed out on 2026-12-09: October's copies were re-read.

- **S1** NC State Rocketry report archive, 2015–2026, addenda included. <https://ncsurocketry.org/report-archive/>
- **S2** Georgia Tech Team ARES, 2015, 2017 (CDR) and 2018. <http://usli.gatech.edu/documentation>
- **S3** Purdue SEDS, 2020, in `cdr/` and `frr/` under `https://purdueseds.space/wp-content/uploads/psp-sl/casper/`.
- **S4** Notre Dame Rocketry Team, 2018–2023 reports. <https://seniordesign.ee.nd.edu/>
- **S5** Toledo Rocketry, 2024–2026. <https://www.utrocketry.club/projects/nasa-usli-2024> (also `-2025`, `-2026`)
- **S6** Caplinger, Madcow DX3 review. <https://www.rocketreviews.com/madcow-rocketry-dx3-by-mike-caplinger.html>
- **S7** Stevens. <https://www.rocketreviews.com/apogee-components-saturn-1b-170th--by-chan-stevens.html>
- Rocketry Forum, `https://www.rocketryforum.com/threads/<id>/`: **S8** 172197; **S9** 35852; **S14** 172760; **S16**
  179180; **S17** 10816; **S26** 188221; **S27** 6108. At `/posts/<id>/`: **S10** 1926764; **S13** 66407.
- **S11** NASA Student Launch handbooks, 2020, 2022, 2024 (p. 14) and 2026 (p. 16, 31, 33).
  <https://www.nasa.gov/wp-content/uploads/2025/08/g-677852-2026-sli-handbook-508-aug-7-optimized.pdf>
- **S12** ThrustCurve motor search API. <https://www.thrustcurve.org/api/v1/search.json>
- **S15**, **S25** 2018 Spaceport America Cup reports, UW SARP and Stanford SSI: `09_project_report.pdf`,
  `111_projectreport.pdf` under `https://www.soundingrocket.org/uploads/9/0/6/4/9064598/`
- **S18** The Rocket N00b, 2016-11-06. <http://rocketn00b.blogspot.com/2016/11/the-weight-of-paint.html>
- **S19** <https://www.oldrocketforum.com/archive/index.php/t-1027.html>
- **S20** Rust-Oleum 2X data sheet, 111020. <https://www.rustoleum.com/-/media/387FD0183D54415A93C7E98516156EC5.ashx>
- **S21** West System 105/205 data sheet, rev. 2.
  <https://eu.westsystem.com/app/uploads/2023/07/WEST-SYSTEM-105-Epoxy-Resin-with-205-Fast-Hardener-Rev-2.pdf>
- **S22** Niskanen, OpenRocket MSc thesis, 2009. <https://openrocket.sourceforge.net/thesis.pdf>
- **S23** OpenRocket wiki, Overrides and Surface Finish. <http://wiki.openrocket.info/Overrides_and_Surface_Finish>
- **S24** <https://openrocket.readthedocs.io/en/latest/user_guide/overrides_and_surface_finish.html>
