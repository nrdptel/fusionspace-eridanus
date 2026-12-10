# How mean wind grows with height over an open launch field by day

**In short: by day over open grass, the mean wind at 300–1,500 m is about 1.3 times an airport's 10 m wind and 1.5–1.8
times a handheld 2 m reading, and by afternoon it stops growing near 300 m.** So a 2 m reading flown at every height
puts a 1–3.3 km flight's landing 35–41% short of where the measured median profile puts it, about half short at 9–10 h
or under weak mixing; a 10 m report puts it about a quarter short. On NREL's NWTC M2 tower (21,555 daytime ten-minute
blocks, April–September 2022–2024) the 2 m wind is 0.84 of the 10 m wind (10th–90th percentile 0.71–0.95), and the
power-law exponent from 10 to 80 m is 0.09 (0.02–0.15), above 0.2 in 3% of daytime blocks against 40% at night. In
17,829 late-afternoon soundings at 12 Western and Plains sites the 300–1,500 m wind is 1.30–1.35 times the 10 m wind,
and at NWS sites it holds within about 5% of its mean from 0.2 to 0.8 of the mixed layer's depth; at midday at Lamont,
Oklahoma, it is 1.24 at 300 m and 1.41 at 1,500 m. A canopy's drift is 1.28–1.31 times (0.85–1.92) what the 10 m wind
flown at every height gives; the climb changes little (the apogee moves 6% less to 25% more upwind and drops 0.1–1.7%).
**How far to trust it:** the medians are firm, but one day's ratio spreads widely (0.87–1.99 at 300 m), so on 3–9% of
days a 2 m reading overstates the drift; the 2 m step rests on one tower, smoother than theory (0.84 against 0.72–0.81
at 0.03 m roughness); the soundings don't split clear from overcast days. It sizes #1251's one-height warning and gives
the [wind page](../physics/wind.md) a measured exponent for mean winds, where it now cites peak-wind tables.

Builds on [wind-from-descent](wind-from-descent.md) and [era5-wind-direction-us](era5-wind-direction-us.md) without
repeating them. Ratios are U(z)/U(10), the mean wind z above the ground over the 10 m wind; α is ln(U₂/U₁)/ln(z₂/z₁).

## 1. From 2 m to 10 m: what a ground reading measures

- **Theory** (**Inference**, computed here): Monin–Obukhov similarity, with the Dyer–Hicks gradient function and
  Paulson's integral as Holtslag gives them [3, eqs. 4a, 7, 8a, pp. 100–101], puts U(2)/U(10) at 0.72 in neutral air
  over 0.03 m roughness (WMO's class for open grass [5, annex]), 0.77 at an Obukhov length of −30 m and 0.81 at −5 m.
  Heating from below raises the ratio; rougher ground lowers it: at −30 m it is 0.81 over 0.01 m and 0.75 over 0.05 m.
- **Measured** at NWTC M2 [1, 2], cup anemometers at 2, 5, 10, 20, 50 and 80 m, 1,855 m above sea level at the foot of
  Colorado's Front Range: U(2)/U(10) is 0.84 by day (0.71–0.95) and 0.83–0.85 at every hour from 9 to 17 h. By Pasquill
  class (A–C at 11–15 h) it is 0.90 in A, 0.86 in B, 0.84 in C, 0.82 in D and 0.81 under overcast.
- That step is smoother than any one roughness fits: near neutral it implies 0.001–0.002 m, while the tower logger's
  roughness length in near-neutral minutes (10 m wind 6 m/s or more) has a median of 0.014 m. Sparse grass, fetch, or
  cups overspeeding in the stronger turbulence at 2 m [5, §5.4] could do it; none is bounded. For an ordinary grass
  field the theory's 0.72–0.81 is the better guide (**Inference**).
- **What a handheld reading is.** WMO's standard wind is a 10-minute mean at 10 m over open, level ground, and it calls
  a 1-minute mean a long gust [5, §5.1.1, §5.9.2]. US airports (ASOS) report a 2-minute mean from a sensor at 33 or
  27 ft, and a gust as the highest 5-second mean [6, pp. 14, 16]. At the tower one 1-minute mean at 2 m is 0.82 of the
  10-minute mean at 10 m (0.53–1.14), and one 1-minute peak at 2 m is 1.12 (0.77–1.57) [2]. A single reading pins the
  10 m mean only to about −35% to +40%, a spread as large as the whole profile's effect (**Inference**).

## 2. From 10 m to 100 m: the exponent by hour and stability

At NWTC M2 by local daylight hour [2] (ten-minute blocks with the 10 m wind at 2 m/s or more):

| Hour (MDT) | Blocks | U(80)/U(10) | α from 10 to 80 m, median (10th–90th) | Share above 0.2 |
|---|---|---|---|---|
| 9 h | 2,118 | 1.18 | 0.08 (0.00–0.15) | 3% |
| 11 h | 2,689 | 1.19 | 0.08 (0.02–0.14) | 1% |
| 13 h | 2,872 | 1.20 | 0.09 (0.02–0.15) | 2% |
| 16 h | 2,772 | 1.25 | 0.11 (0.04–0.18) | 7% |
| 9–17 h | 21,555 | 1.21 | 0.09 (0.02–0.15) | 3% |
| Night, 0–4 h MST | 8,446 | 1.44 | 0.18 (−0.04–0.31) | 40% |

- By class the daytime median is 0.08 in A and B, 0.09 in C and 0.12 in D; under overcast 0.11 (0.03–0.20), and at 8 m/s
  or more 0.12 (0.09–0.16). Growth slows above 50 m: U(50)/U(10) is 1.18 and U(80)/U(10) 1.21.
- **The US EPA's rural exponents** for classes A–F are 0.07, 0.07, 0.10, 0.15, 0.35 and 0.55 for flat terrain up to
  about 200 m [4, Table 6-2, pp. 6-8, 6-9; 12]; the tower's are within 0.01 of them for A–C and 0.03 below for D.
  Neither says how the row was derived; Irwin (1979) is cited for the dependence on stability. Thirteen central-Plains
  tall towers show about 0.1 or less by day and 0.25–0.4 at night, over layers of 40–113 m, with no spread given [7, pp.
  1, 8].
- **Which class at which hour.** EPA's key sets the class from the sun and the 10 m wind: at 3–5 m/s, strong, moderate
  and slight sun give B, B–C and C, and overcast is D at any wind [4, Table 6-3]. At the tower 11–13 h falls in B for
  42–49% of blocks and C for 27–31%; 16 h in C for 49% and D for 42% [2]. Clear sky at 11–13 h with 4–6 m/s at 10 m
  gives α 0.08 (0.03–0.14) and U(2)/U(10) 0.82. The tower's radiometers were not cleaned regularly before June 2024 [1],
  so its classes may lean toward D (**Inference**; not bounded).
- **Cabauw** (the Netherlands' 213 m mast, rougher at an effective 0.05–0.35 m): similarity profiles hold to 200 m when
  very unstable, and estimates from 10 m data err by 1.1 m/s RMS up to 80 m. One Pasquill class, D, covers three clearly
  different profiles there, so z/L, not a class, is the better measure [3, pp. 97, 103, 113].

## 3. Above 100 m: where the wind stops growing

The project read IGRA 2.2 soundings [11] at 12 NWS sites (Plains: Dodge City, Midland, Amarillo, North Platte, Denver;
desert Southwest: Tucson, Santa Teresa, Albuquerque, Las Vegas; Great Basin: Reno, Salt Lake City, Elko), released about
23 UTC (16–18 h local) April–October 2015–2025, and at ARM's Lamont, Oklahoma site, 2005–2025. The denominator is the
station's 10 m wind, read within 10 minutes of release (its display gives a 2-minute mean) and entered to the knot [9,
App. E §8.2, App. L §2–3]. IGRA holds significant levels only (interpolation between them erred by a median 0.23 m/s
when tested), so the 100–200 m cells lean on the 10 m reading; Lamont's rest on 111–135 soundings. Kept: 10 m wind of
3 m/s or more. Median, and 10th–90th percentile at 300 m and 1,000 m; Lamont's times are local daylight time:

| Row: time, place (median mixed-layer top; soundings) | 100 m | 300 m | 500 m | 1,000 m | 1,500 m |
|---|---|---|---|---|---|
| A. 9:30, Lamont (450 m; 80) | none | 1.44 (1.01–2.45) | 1.78 | 1.84 (0.89–3.13) | 1.44 |
| B. 12:30, Lamont (1,058 m; 2,636) | 1.09 | 1.24 (0.87–1.81) | 1.26 | 1.38 (0.79–2.31) | 1.41 |
| C. 16–18 h, the 12 sites (2,291 m; 17,829) | 1.22 | 1.35 (0.87–1.99) | 1.34 | 1.30 (0.68–2.10) | 1.30 |
| D. 18:30, Lamont (998 m; 2,695) | 1.20 | 1.46 (1.05–2.27) | 1.48 | 1.46 (0.86–2.53) | 1.44 |
| E. C with 8 m/s or more at 10 m (2,062 m; 2,646) | 1.21 | 1.34 (1.02–1.71) | 1.32 | 1.27 (0.71–1.78) | 1.21 |
| F. B with a mixed layer under 600 m (426 m; 369) | none | 1.41 (0.95–2.21) | 1.64 | 1.68 (0.73–3.06) | 1.65 |
| Dawn, 6:30, Lamont (33 m; 1,707) | 1.75 | 2.89 | 3.02 | 2.67 | 2.31 |

- **Where it stops.** In row C the ratio climbs to 300 m and is level or slightly lower above. Scaled by the mixed
  layer's top zi (a parcel test, +0.5 K), speed in 19,792 late-afternoon soundings at all 15 NWS sites (Midwest
  included) is within ±5% of its 0.3–0.7 zi mean from 0.2 to 0.8 zi, 0.94 of it at 0.1 zi and 1.15 at zi. At Lamont at
  midday it keeps growing slowly: 0.96 of the mean at 0.3 zi, 1.07 at 0.8 zi. A power law fitted to 300 m (α ≈ 0.09) and
  carried on overstates row C's 1,000 m wind by about 15% (**Inference**).
- **How deep the mixed layer is.** Late-afternoon monthly medians: desert Southwest 3.1–3.7 km (May–August), Great Basin
  2.2–3.6 km (April–August), Plains 1.6–1.8 km, Midwest 1.0–1.3 km (April–August); at Lamont 0.4–0.5 km at 9:30
  (May–July) and 1.0–1.2 km at 12:30. So at 10 h a 300 m level sits in a shallow mixed layer and 1,000 m above it; by
  13 h both are inside on most Plains and Western days (**Inference**). Seidel et al. find the same pattern from
  soundings, and warn that heights below 1 km can be over 50% uncertain [8, pp. 1, 8–9].
- **Morning.** A low-level jet shows in 47% of Lamont's warm-season soundings, its nose at a median 430 m and strongest
  at 2 h CST. In the mean jet-day profile about 12 m/s still blows at 300–600 m at 8 h CST, and the profile is level by
  11 h [10, pp. 1363–1368, Table 1, Fig. 6, read by eye]. 61 of row A's 80 soundings come from May 2011 and May–July
  2019, likely field campaigns (**Inference**).
- **Evening.** Against 2–4 h before sunset, the mixed-layer wind over the 10 m wind is 4–5% higher 1–2 h before sunset
  and 10–16% higher in the last hour (Lamont, Plains, Midwest), mostly as the 10 m wind slows (**Inference**).
- **Turning.** From 10 m to mid-layer the wind veers (turns clockwise) a median 8–9° at Lamont (10th–90th −18° to +35°),
  1° on the Plains and 6° in the Midwest; at the Western valley sites it scatters by ±60° (**Inference**: terrain).

## 4. What a 2 m reading does to a flight

**Descent over the soundings** (**Inference**, computed here). A canopy drifts with the air, so its drift is the
integral of U(z)/w(z) over the fall, w the descent rate scaled with air density; over a constant wind V's drift it is
the fall's time-weighted mean of U(z)/V. Every §3 sounding with levels at 80, 300, 500, 1,000 and 1,500 m was used,
bridged linearly, with U(5)/U(10) = 0.93 and U(2)/U(10) = 0.84 (the tower) or 0.77 (theory at −30 m). A dual deploy from
1,600 m (drogue 16 m/s to 150 m, main 5.3 m/s at sea level) and a single deploy from 1,000 m (7.0 m/s) agree within
0.03; the dual deploy's:

| Row | Soundings | Drift over a 10 m reading's | Over a 2 m reading's | 2 m reading's drift short by |
|---|---|---|---|---|
| A. 9:30 | 34 | 1.60 (0.93–2.04) | 1.91–2.08 | 48–52% |
| B. 12:30 | 2,103 | 1.31 (0.89–1.92) | 1.56–1.70 | 36–41% (5–60%) |
| C. 16–18 h | 9,753 | 1.28 (0.85–1.87) | 1.53–1.67 | 35–40% (1–59%) |
| D. 18:30 | 1,775 | 1.35 (0.94–1.94) | 1.61–1.75 | 38–43% (10–60%) |
| E. Windy | 1,490 | 1.26 (0.88–1.66) | 1.51–1.64 | 34–39% (5–54%) |
| F. Weak mixing | 107 | 1.52 (1.03–2.41) | 1.81–1.98 | 45–49% (18–68%) |

Each pair is U(2)/U(10) = 0.84 then 0.77; spreads are 10th–90th percentiles. A 2 m reading overstates the drift on 3–9%
of the daytime soundings. Row C keeps 9,753 of 17,829 soundings; a looser level rule keeps 13,269, same medians.

**The flight in HPR Sim.** The public demo designs [13] flew in the median profiles (2–80 m from the tower's class-B
midday, 10 h, 16 h and overcast rows; 200–1,500 m from rows B, C, A and F; 100 m between) and in the 2 m and 10 m winds
at every height, 4 m/s at 2 m from the west: the single-deploy demo on an H128W to about 1,000 m, the dual-deploy demo
on an I435T to about 1,600 m and on a K550W to about 3,300 m (the 1,500 m ratio held above), each past its design check
(its motor is drawn wider than its mount). At 8 m/s each share moves by 3 points at most; the descent alone gives
1.46–1.58 times the 2 m reading's drift (rows B, C).

- **The landing,** from a 2 m reading, is 35–41% short in rows B and C and 48–55% short in A and F; from a 10 m reading,
  24–31% and 37–43%. That is the flattering side: the rocket seems to land nearer the pad than it will.
- **The climb.** The rocket weathercocks into the wind, so in the 2 m wind its apogee is 80–100 m upwind at 1–1.6 km and
  199 m at 3.3 km; the profiles move it 6% less to 25% more upwind. The apogee drops 0.1–0.5% at 4 m/s and 0.5–1.7% at
  8 m/s, so for a waiver the 2 m reading errs on the safe side.
- **Against the power laws.** The wind page's example, the 1/7 law from 10 m carried to apogee, lands 1.40–1.65 times as
  far as rows B and C; held above 150 m it lands 1.17–1.26 times as far. #1251's hand model, under the 1/7 law, had a
  10 m reading land 30–42% short; the measured daytime profiles give 24–31%.

## What this suggests

1. **#1251's warning can carry a measured size:** by day a wind read at 2 m and flown at every height puts the landing
   35–40% short (single days 1–60%), an airport's 10 m report about 25% short, and about half short at 9–10 h (§4).
2. **The wind page's power law can cite a daytime exponent for mean winds:** α ≈ 0.09–0.11 from the reading height to
   about 300 m, level above to the mixed layer's top (§2, §3), with EPA's rural row by class. The 1/7 law carried to
   apogee overstates a day's drift by 40–65%; at night 0.18 to 0.4 and more fits.
3. **A daytime profile grown from one reading** (an idea): a reading at a stated height, grown by §3's medians to 300 m
   and held above, would remove the median 35–40% miss and leave §4's spread as the landing's band.
4. **M2.13 with a flier's own reading:** expect tracked landings beyond a constant-wind prediction by about 1.3 times
   for a 10 m reading and 1.5–1.7 times for a 2 m one, with §4's spread.
5. **A forecast's 10 m wind on the rail** ([weather](../weather.md)) is about 20–40% above the 2 m wind (§1). §4 moves
   the apogee's offset by at most a quarter, so it is small, but the page could say so.
6. **For fliers:** read the wind in the open over several minutes at launch time; one 1-minute reading spreads −35% to
   +40% (§1), as much as the profile's whole effect.

## Open questions

- Paywalled or refused, so not read: Touma (1977) and Irwin (1979) on exponents by class, Högström (1988), Kaimal et al.
  (1976), Baas et al. (2009), Gryning et al. (2007), Holzworth (1972). EPA's rural row's tie to Irwin is unchecked.
- One tower sets the 2 m step, smoother than theory. A second grassland tower with a 2 m level (ARM's Southern Great
  Plains 60 m tower, CASES-99) and a handheld read beside a logged mast would settle it.
- The soundings carry no cloud flag, so weak mixing stands in for overcast, and Lamont's surface wind's source and
  height are unconfirmed. NOAA PSL's 915 MHz profilers (https://psl.noaa.gov/data/obs/datadisplay/) or ARM's lidars
  (login) would give 9–16 h by the hour.
- The 3.3 km flight held the 1,500 m ratio above; past the mixed layer's top the wind grows again, so it reads low.

## Sources (all read 2026-12-10)

1. NREL (now NLR) MIDC, NWTC M2 site and instrument pages, https://midcdmz.nlr.gov/apps/sitehome.pl?site=NWTC; Jager and
   Andreas (1996), doi:10.5439/1052222; free use with credit (https://www.nlr.gov/disclaimer.html), cached only.
2. The project's composite of [1]: https://midcdmz.nlr.gov/apps/data_api.pl?site=NWTC, April–September 2022–2024, 9–17 h
   MDT, ten-minute blocks of ten valid minutes; α is two-point; classes by EPA's radiation method [4, Table 6-7].
3. A. A. M. Holtslag (1987), *Surface fluxes and boundary layer scaling*, PhD thesis, Wageningen, ch. V (Holtslag 1984,
   Boundary-Layer Meteorol. 29:225–250, extended), https://edepot.wur.nl/203009; printed pages.
4. US EPA (2000), *Meteorological Monitoring Guidance for Regulatory Modeling Applications*, EPA-454/R-99-005,
   https://www.epa.gov/sites/production/files/2020-10/documents/mmgrma_0.pdf.
5. WMO (2023), *Guide to Instruments and Methods of Observation*, WMO-No. 8, Vol. I, ch. 5 and its annex, pinned as
   `wmo-no8-vol1-2023` in `validation/refs.lock.toml`; printed pages.
6. NOAA, DoD, FAA and US Navy (1998), *ASOS User's Guide*, https://www.weather.gov/media/asos/aum-toc.pdf.
7. M. Schwartz and D. Elliott (2006), *Wind Shear Characteristics at Central Plains Tall Towers*, NREL/CP-500-40019,
   https://docs.nlr.gov/docs/fy06osti/40019.pdf.
8. D. J. Seidel et al. (2012), Climatology of the planetary boundary layer over the continental United States and
   Europe, J. Geophys. Res. 117, D17106, https://gml.noaa.gov/aftp/user/andy/Transcom_BLH/seidel12a.pdf.
9. NWS Manual 10-1401, *Rawinsonde Observations* (2010),
   https://www.weather.gov/media/directives/010_pdfs/pd01014001curr.pdf.
10. C. D. Whiteman, X. Bian and S. Zhong (1997), Low-level jet climatology from enhanced rawinsonde observations at a
    site in the southern Great Plains, J. Appl. Meteor. 36:1363–1376,
    https://home.chpc.utah.edu/~whiteman/homepage/articles/Whiteman1997J%20Appl%20Meteorol.pdf.
11. NOAA NCEI, IGRA 2.2 station files (no license stated; cached, aggregates only), stations USM00072265, 72274, 72363,
    72364, 72365, 72388, 72451, 72469, 72489, 72562, 72572, 72582 and 74646 (Lamont),
    https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/access/data-por/.
12. US EPA (1995), *User's Guide for the ISC3 Dispersion Models*, Vol. II, EPA-454/B-95-003b,
    https://gaftp.epa.gov/Air/aqmg/SCRAM/models/other/isc3/isc3v2.pdf, p. 1-5.
13. `validation/fixtures/ork/loft-demo/demo-single-deploy.ork` and `demo-dual-deploy.ork` in this repository, flown by
    HPR Sim 0.1.0 (built 2026-12-10) with `hpr sim --no-spread --accept-design-errors`, `--weather` for profiles.
