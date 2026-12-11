# What daytime gusts add to a hobby rocket's apogee and drift

**In short: on a summer afternoon each horizontal gust component is about 1.2 m/s (one σ), but most of it is slow,
and ERA5's miss against soundings already holds the slow part; the rest adds at most about a tenth to a forecast
wind's landing spread.** Over flat land σ_u and σ_v are about 0.6 w\*, w\* the convective velocity (1.35–2.43 m/s
on 11 Minnesota afternoons) [1]. On NREL's M2 tower 20–35% of the daytime within-hour variance is under a minute,
σ ≈ 0.6 m/s [7]. A 10–30 s climb meets the slower part frozen, as a radiosonde does, so ERA5's 1.4–2.4 m/s miss
already contains it; the sub-minute rest adds at most 9% in quadrature (**Inference**, §3). A toy model of
a hobby rocket at thrust-to-weight (T/W) 5–10 puts 57–72% of the wind's effect on the apogee point in the lowest
30 m; a 1 m/s gust spreads the landing like a 0.23–0.85 m/s uniform error (§5). The project's Dryden model reads
1.6–2.6 times low at 100–300 m on such a day (§2). This feeds issue #39 (turbulence modelled, never flown) and the
known risk that flight omits it. **How far to trust it:** the Minnesota, M2 and 1960s range numbers are measurements;
the overlap with ERA5 and every hobby-rocket number are **Inference**, the latter from one toy model. Read 2026-12-10.

## 1. How big daytime gusts are

- **Scales.** w\* = (g/T · surface heat flux · z_i)^(1/3), z_i the mixed layer's depth, u\* the friction velocity
  [1, M73FILE4]. The Minnesota 1973 runs (wheat stubble, 12–18 h CDT, September) had w\* 1.35–2.43 m/s (median 2.0),
  z_i 1,020–2,360 m, u\* 0.18–0.45 m/s and a 10 m wind of 4.0–10.1 m/s [1, M73FILE2, M73FILE4]; Western and Plains
  afternoon layers run 1.6–3.7 km deep ([launch-field-wind-shear](launch-field-wind-shear.md) §3).
- **Minnesota, recomputed.** The archive's Table 3 gives 77 σ triples from 4 m and 32 m tower sonics and a balloon at
  61–1,219 m, each over a 75-minute run [1, M73FILE5]. Medians (range) by height, counted 2026-12-10 (**Inference**:
  the grouping; the σ's are published):

  | z/z_i | n | σ_u/w\* | σ_v/w\* | σ_w/w\* |
  |---|---|---|---|---|
  | under 0.01 (4 m) | 11 | 0.59 (0.55–0.70) | 0.62 (0.56–0.73) | 0.24 (0.19–0.29) |
  | 0.01–0.1 | 24 | 0.64 (0.51–0.90) | 0.63 (0.56–1.08) | 0.41 (0.33–0.51) |
  | 0.1–0.3 | 22 | 0.59 (0.49–0.69) | 0.66 (0.44–0.95) | 0.58 (0.46–0.79) |
  | 0.3–0.6 | 17 | 0.56 (0.47–0.67) | 0.61 (0.37–0.96) | 0.65 (0.50–0.83) |
  | 0.6–1.0 | 3 | 0.61 (0.60–0.64) | 0.83 (0.69–0.84) | 0.61 (0.49–0.62) |

- **Fits that agree.** Lenschow et al. (1980) fit σ_w²/w\*² = 1.8 (z/z_i)^(2/3) (1 − 0.8 z/z_i)², as reprinted in
  [2, eq. 6, p. 639]; it peaks at σ_w = 0.68 w\* at 0.31 z_i (**Inference**). A Doppler lidar on six English days
  found the peak σ_w²/w\*² near 0.4 at 0.4 z_i [2, p. 639, Fig. 5a]. EPA's dispersion model, AERMOD, takes
  σ_v² = 0.35 w\*² (σ_v = 0.59 w\*) through the layer, citing the Minnesota and Ashchurch data [4, eq. 41, p. 51].
- **Near the ground, against u\*.** At 4 and 32 m Minnesota's σ_u is 4.0 u\* (2.7–6.0) and σ_v 4.1–4.2 u\* [1,
  recomputed]. NASA's launch-vehicle model uses 2.5 and 1.91 u\* for σ_u and σ_v at 18.3 m as design values [5, eqs.
  2.116–2.117, p. 2-110], so convective afternoons carry 1.6 and 2.2 times NASA's ratios (**Inference**).
- **Per unit mean wind.** Minnesota's σ_u/U is 0.19 at 4 m and 0.17 at 32 m (medians) [1]. On the M2 tower (Colorado,
  April–September 2022–2024, 8–16 h MST, hours with a mean of 2 m/s or more), the within-hour σ of speed is 1.07–1.22
  m/s at 2–80 m (10th–90th percentile 0.73–2.5), σ/U 0.31–0.36 in mean winds of 3.5–4.8 m/s, and 0.23–0.25 above 8 m/s
  [7, recomputed]. **σ falls more slowly than U,** so σ/U rises in light wind; heating (w\*) is the likely reason.

## 2. Length and time scales, and where the Dryden model sits

- **Measured.** Over Illinois farmland on eleven August middays (11–15 h CST; z_i 960–1,770 m), a lidar found w's
  alongwind integral scale at mid-layer 154–497 m, 0.13–0.33 z_i, nearly constant with height [3, Table 1, §6], and
  its spectral peak at 0.6–2.5 z_i by day and height (1.5 z_i in Kaimal's model) [3, §5]. A 1.5 z_i eddy passes a
  point in 4–8 minutes at 5–10 m/s, and z_i/w\* is 12.5 minutes at 1.5 km and 2 m/s (**Inference**).
- **The code's model** (MIL-F-8785C §3.7.3.4 [6]; [turbulence](../physics/turbulence.md)) sets σ_w = 0.1 u20 from the
  20 ft wind, σ_u = σ_w/k^0.4, L_w = h and L_u = h/k^1.2, k = 0.177 + 0.000823 h (h in ft, 10–1,000 ft). It has no
  z_i, w\* or heat flux. A worked day, u20 = 5 m/s, w\* = 2 m/s, z_i = 1.5 km (**Inference**, measured columns from §1):

  | Height | Dryden σ_u / σ_w (m/s) | Dryden L_u / L_w (m) | Measured σ_u / σ_w (m/s) | Dryden reads |
  |---|---|---|---|---|
  | 6 m (20 ft) | 0.96 / 0.50 | 44 / 6 | 1.2–1.5 / 0.5–0.6 | u 1.2–1.6× low; w about right |
  | 100 m | 0.69 / 0.50 | 263 / 100 | 1.3 / 0.8–1.0 | u 1.9× low; w 1.6–2.1× low |
  | 300 m | 0.50 / 0.50 | 305 / 300 | 1.2 / 1.2–1.3 | u 2.4× low; w 2.3–2.6× low |

  Dryden's alongwind w integral scale is L_w/2, 150 m at 300 m (**Inference**, from its spectrum); Lenschow's aircraft
  fit gives 190 m and the lidar's 0.13–0.33 z_i 195–495 m [3, §6]: the same size. The intensities sit low because
  0.1 u20 is a mechanical rule for wind-driven turbulence; on a light-wind hot day heating drives it. Even at the
  specification's "light" mark, u20 = 15 kt [6, Fig. 9], σ_w is 0.77 m/s, 0.6 of the measured 300 m value.

## 3. How much of the gust is fast, and what ERA5 already holds

- **Variance by period, measured** [7]. The M2 logger samples every 2 s and stores one-minute means and σ's, so the
  within-minute σ covers about 4–60 s. Share of daytime within-hour speed variance (recomputed; not detrended):

  | Height | under 1 min | 1–10 min | 10–60 min | sub-minute σ (median) |
  |---|---|---|---|---|
  | 80 m | 0.20 | 0.35 | 0.45 | 0.57 m/s |
  | 20 m | 0.25 | 0.39 | 0.37 | 0.60 m/s |
  | 2 m | 0.35 | 0.37 | 0.29 | 0.62 m/s |

  Changes between a day's hourly means add half to as much variance again (0.49 of the day's total at 80 m, 0.33 at
  2 m): the day's weather, which an hourly reanalysis resolves at least in part.
- **What a flight meets (Inference).** A 10–30 s climb samples the column nearly frozen: the whole within-hour
  deviation, σ ≈ 1.1–1.2 m/s, not just the sub-minute part. A 1–3 minute descent averages part of the rest (§5).
- **What a sonde meets.** One sample smoothed over about 40 s ([wind-from-descent](wind-from-descent.md) §3), which
  by the split above keeps 65–80% of the within-hour variance near the ground (**Inference**). ECMWF diagnoses a
  sonde's per-component wind error of about 1.75 m/s at 925 hPa and 1.65 m/s at 850 hPa (global Vaisala sondes,
  Nov.–Feb. 2016–17, read off a figure) [8, Fig. 2b, p. 7] against a measurement uncertainty of 0.4–1 m/s [8, p. 23]:
  1.3–1.7 m/s is representation error, what one sample holds and a grid box can't (**Inference**).
- **The overlap (Inference).** ERA5 misses soundings by 1.4–1.9 m/s RMS in layer-mean speed
  ([wind-from-descent](wind-from-descent.md) §5), 1.8–2.4 m/s per component by day
  ([era5-wind-direction-us](era5-wind-direction-us.md) §6); that miss holds the gust slower than about 40 s, which a
  climb meets frozen. The sub-minute band left, σ ≈ 0.6 m/s near the ground [7], raises 1.4 m/s to 1.52 m/s (9%; 1.8
  by 5%) as a uniform error, 0.5–4% with its short memory (§5's L = 30–100 m rows at 0.6 m/s). Caveat: those soundings
  are mostly 00 and 12 UTC, at most a decaying late-afternoon layer; a full afternoon's miss may be larger, unbounded.

## 4. What the sounding-rocket ranges measured

- **How they split the wind term.** Ammons and Hoult's wind errors are measurement, the change between measurement
  and flight, and the sensor's distance from the path (insignificant for balloons); the first two's variances add
  [9, pp. 365, 371]. SENS-5D ignores vertical gusts as random [12, §4.1]; a profile's "turbulent" part is not
  predictable even a few seconds ahead [13, pp. 449, 455].
- **The change with time is gust-like.** Pairing the last low-level wind before each flight with the first after,
  about 10 minutes apart, weighted for an Aerobee, on 31 range days at White Sands, Fort Churchill and Green River:
  62 component samples, mean −0.05 ft/s, σ 1.813 ft/s (0.55 m/s) [9, Table 2, p. 377; pp. 380–382]. At White Sands
  by day 1,000 ft layer means to 8,000 ft changed a mean absolute 0.55–0.85 m/s in 11 and 20 minutes alike [11, pp.
  iii, 9]. At the launcher, 4-second winds 19 m up at sensors 274 m apart differed in speed by an RMS 0.9–1.8 m/s
  with the pair in line with the wind and 1.6–2.2 m/s across it; most direction scatter with lag builds in the first
  120 s [10, pp. 262, 265]. A change that stops growing within minutes acts like gusts (**Inference**).
- **Flight residuals after wind compensation**, all causes, one standard error per component at White Sands: Arcas,
  73 flights to about 76 km, 8.9 and 7.6 km; Aerobee 150, 94 flights, 15.3 and 11.3 km [14, pp. 198–200]. At one
  Aerobee's 16.8 km per m/s [15, Table A-I], 0.55 m/s is 9.3 km, about 37–68% of the Aerobee 150's residual variance
  per component (**Inference**; rough, as versions differ and [9] pools vehicles).
- **Correcting for a gust makes it worse.** Setting the launcher from a profile that includes turbulence corrects
  for turbulence that will be gone at launch while new turbulence arrives: the spread is √2 times that from ignoring
  it [13, p. 456]. 74% of 1966 Honest John firings used a 5-minute mean ending 2 minutes or more before [16, p. 336].

## 5. A hobby rocket at thrust-to-weight 5–10 (Inference)

- **Where the sensitivity sits.** For the Nike-Cajun half the wind effect lies below 91 m [12, p. C-8]; for an
  Aerobee off a 44 m tower, 0.59 lies between the tower's top and 305 m [15, Table A-II]. Hobby weighting sits lower.
- **The toy model.** A planar model with pitch dynamics: a 3 m vertical rail, wind acting after the rail, CNα 10 /rad,
  static margin 1.5 calibers, pitch inertia m L²/12, a 5 m/s mean wind, a canopy at 6 m/s drifting with the air. All
  vehicle values are assumed and generic. Per-layer sensitivities give the weighting; a gust field correlated as
  exp(−|Δz|/L) in height gives the spread, and a 400-run Monte Carlo (L = 100 m, σ = 2 m/s) matches it within 4%.

  | Vehicle | Rail exit | Apogee | Apogee point: effect below 10 / 30 / 100 m | Landing, 1.4 / 2.4 m/s uniform error |
  |---|---|---|---|---|
  | T/W 5, 1.5 kg, 54 mm | 15.4 m/s | 543 m | 0.35 / 0.72 / 1.05 | 95 / 163 m |
  | T/W 10, 1.5 kg, 54 mm | 23.2 m/s | 1,152 m | 0.33 / 0.70 / 1.04 | 231 / 396 m |
  | T/W 8, 4 kg, 75 mm | 20.5 m/s | 1,724 m | 0.25 / 0.57 / 0.91 | 341 / 585 m |

  Above 1, coasting drift pushes back the other way. A uniform error of 1.4–2.4 m/s spreads the apogee by 0.5–2.0%.
- **Gusts against the uniform error.** Over L = 30–300 m, a gust of σ = 1 m/s spreads the landing like a uniform
  error of 0.23–0.85 m/s, and σ = 2 m/s like 0.45–1.70 m/s; apogee weighs the low layers more (0.54–0.92 and
  1.07–1.83 m/s). Against 1.4 m/s that widens the landing spread by at most 17% (σ = 1) and 57% (σ = 2); against 2.4
  m/s by at most 6% and 23%. Gust-driven apogee spread stays at or under 1.5% of apogee.
- **Under the canopy.** The drift averages the wind over the descent time T; a gust with exponential memory τ keeps
  2(τ/T)²(T/τ − 1 + e^(−T/τ)) of its variance. For τ = 30–120 s the surviving σ is 0.75–0.92 at T = 60 s and
  0.53–0.80 at 180 s. τ comes from the lag studies (most direction scatter within 120 s [10, p. 265]) and Dryden's
  L_u passing at 5 m/s (31–61 s); a canopy drifts with the air, so its τ is probably longer, and unbounded here.
- **Put together.** The CBL's 1.2 m/s, coherent over hundreds of metres (§2), is near the L = 300 m rows: 0.7–1.0 m/s
  of uniform error, 30–73% of a 1.4–2.4 m/s miss. But it is the slow, frozen part, which §3 shows ERA5's miss already
  holds. Only the sub-minute band is new, and it moves the landing spread by under a tenth.

## What this suggests

1. **#39 and the known risk can carry a size.** Leaving gusts out of a flight on a reanalysis wind costs at most
   about 9% of the landing spread (0.5–4% with their short memory; §3, §5): a sized reason to keep turbulence out of
   `hpr mc`, if the mean wind's own spread is ERA5-sized.
2. **`hpr mc`'s wind spread as m/s per component** (an idea). Today it scales the forecast's speed by a fraction
   ([Monte Carlo](../monte-carlo.md)), so a calm forecast stays calm; but ERA5's miss and the convective gust (σ ≈ 0.6
   w\*, σ/U 0.31–0.36 in 3.5–4.8 m/s winds) don't shrink with the wind. The page's 25% example at 4 m/s, 1 m/s along
   the wind, sits under both the 1.4–2.4 m/s miss and the within-hour gust.
3. **If Dryden is ever flown,** key its intensities on w\* and z_i (AERMOD's σ_v² = 0.35 w\*², Lenschow's σ_w fit)
   rather than 0.1 u20 by day; it reads 1.6–2.6 times low at 100–300 m (§2). Its lengths can stay.
4. **A flier with a pad anemometer** should set the rail from a several-minute mean, not the gust of the moment: aiming
   at a gust widens the spread by √2 (§4). The launch-day pages could say so.
5. **hpr's own weighting function:** the real flight engine with a per-layer wind nudge would replace the toy model's
   57–72% below 30 m and give each design its gust sensitivity.

## Open questions

- Not read (AMS bot check, paywalls): Kaimal et al. (1976), Lenschow et al. (1980) in the original, Caughey and
  Palmer (1979), Lenschow and Stankov (1986), Panofsky et al. (1977); so no measured horizontal integral scales here.
- ERA5's miss in a full afternoon mixed layer is unbounded: the scored soundings are mostly 00 and 12 UTC, and
  ECMWF's representation figure a global winter one. ARM's Southern Great Plains afternoon soundings would size it.
- The M2 tower sits at the foot of the Front Range, not on open plains; a Plains tower would test the period split.
- Every hobby number rests on one planar toy model with assumed vehicles; a turn-into-wind-at-once variant loses 5–15%
  of apogee in 5 m/s, far beyond the tools in [openrocket-wind-apogee](openrocket-wind-apogee.md): only a bound.
- Sandia's Sandhawk wind-effects report (SC-DR-69-291, 1969) has an OSTI record but no full text; James and Harris
  (NASA TN D-645) was not opened. No source gave a dispersion per minute of delay or the gust band a rocket follows.

## Sources (all read 2026-12-10)

1. Y. Izumi and J. S. Caughey (1976), *Minnesota 1973 Atmospheric Boundary Layer Experiment Data Report*,
   AFCRL-TR-76-0038, Tables 1–3, in J. S. Irwin's archive set 001 rev. 002 (M73FILE2, 4, 5),
   https://www.harmo.org/jsirwin/Minnesota1973Discussion.html. No license stated: cached, aggregates only.
2. R. J. Hogan et al. (2009), Doppler lidar w variance and skewness, *QJRMS* 135:635–643, doi:10.1002/qj.413.
3. D. H. Lenschow, M. Lothon and S. D. Mayor (2006), Doppler lidar measurements of vertical velocity spectra, length
   scales and coherence in the convective planetary boundary layer, AMS 17th Symp. on Boundary Layers and Turbulence,
   paper 1.5, https://ams.confex.com/ams/pdfpapers/110669.pdf (unpaginated).
4. US EPA (2026), *AERMOD Model Formulation*, EPA-454/B-26-003 (July 2026),
   https://gaftp.epa.gov/aqmg/SCRAM/models/preferred/aermod/aermod_mfd.pdf.
5. D. L. Johnson (ed.) (2008), *Terrestrial Environment (Climatic) Criteria Guidelines for Use in Aerospace Vehicle
   Development*, NASA/TM-2008-215633, §2.3.13, https://ntrs.nasa.gov/citations/20090022159.
6. MIL-F-8785C (1980), *Flying Qualities of Piloted Airplanes*, §3.7.3.4, p. 53, Figs. 9–11; pinned as `mil-f-8785c`.
7. NREL MIDC, NWTC M2 tower one-minute data, April–September 2022–2024 (Jager and Andreas 1996, doi:10.5439/1052222),
   https://midcdmz.nlr.gov/apps/sitehome.pl?site=NWTC. Recomputed here; the data are cached, not committed.
8. B. Ingleby (2025), *Diagnostics of radiosonde uncertainties*, ECMWF Tech. Memo. 926,
   https://www.ecmwf.int/sites/default/files/elibrary/052025/81661-diagnostics-of-radiosonde-uncertainties.pdf.
9. Ammons and Hoult (1967), "A method to compute the effects of wind on the dispersion of a vertically launched
   rocket," pp. 361–390 in the volume of [10].
10. M. Armendariz and V. D. Lang (1967), "Wind variability in time and space," pp. 259–284 in *Preprints, Unguided
    Rocket Ballistics Meteorology Conference*, NMSU/US Army ECOM, DTIC AD0661631,
    https://web.archive.org/web/20250202092921id_/https://apps.dtic.mil/sti/tr/pdf/AD0661631.pdf.
11. L. J. Rider (1967), *On time variability of wind at White Sands Missile Range*, ECOM-5130, DTIC AD0656605,
    https://web.archive.org/web/20250202024347/https://apps.dtic.mil/sti/tr/pdf/AD0656605.pdf.
12. R. P. Singh, L. C. P. Huang and R. A. Cook (1975), *SENS-5D trajectory and wind-sensitivity calculations for
    unguided rockets*, NASA CR-141402, https://ntrs.nasa.gov/citations/19760010978.
13. P. A. Sollow (1967), "Computer applications to wind weighting and their limitations," pp. 449–490 in [10].
14. G. L. Dunaway (1967), "Results of unguided rocket impact predictions at WSMR," pp. 195–214 in the volume of [10].
15. M. M. Hoidale (1963), *Meteorological data report, Aerobee NE 3.127*, https://ntrs.nasa.gov/citations/19640000704.
16. M. D. Freeman (1967), "Low level wind study," pp. 333–356 in the volume of [10].
