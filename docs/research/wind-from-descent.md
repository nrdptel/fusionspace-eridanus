# Wind reconstructed from a GPS-tracked descent, and how it compares with ERA5

Re-checked 2026-12-16: 30 claims corrected.

**In short: a rocket under a parachute is a slow dropsonde, and the dropsonde's method carries over: wind is the GPS
ground velocity plus (w/g) times its rate of change, w the descent rate [1, appendix; 2, eq. 4].** The dropsonde's
authors expect 0.5–2.0 m/s from it at 10 m and above, from an error budget, not a test against a known wind [1, p. 416].
In smooth shear the lag term is under 0.2 m/s for a hobby main at 6–8 m/s above about 50 m; under a 20–30 m/s drogue it
is 0.2–1.8 m/s and must be corrected (**Inference**, §2). ERA5, the reanalysis the real-flight comparisons fly, misses
soundings' wind speed by 1.8–1.9 m/s RMS at one level and 1.4–1.9 m/s in a layer's mean through 3 km, with a mean error
within ±0.35 m/s [17, Table 3]. Judged on lowland afternoons by soundings it shows no sign of having used, it leaves the
drift of a descent from 1–3 km uncertain by about 120–270 m (1σ) on each axis; by Plains profilers, up to about 420 m
(**Inference**, §6). The descent's own large unknown is the canopy: flat circular ones swing ±10° to ±40° [6, p. 5-3],
and model canopies falling at 3 m/s glided at up to 45° [6, p. 5-16]; at hobby main rates a glide is likelier 1–3 m/s
sideways (**Inference**, §4). **How far to trust it:** the response model, the sonde figures and the ERA5 table are read
from primary sources; every hobby-rocket number is **Inference**. No published check of a hobby or CanSat descent wind
against a tower or sounding was found; radiosonde descents have been compared with their own ascents [12] and a forecast
[5], and six public flights with ERA5 ([report](../../validation/reports/descent-wind.md)).

## 1. How a falling body follows the wind

- **The model.** Lally and Leviton (1958), given in Hock and Franklin's appendix [1, pp. 419–420]. Quadratic drag acts
  on the velocity relative to the air; the vertical balance gives w² = 2mg/(ρ C_D A). When w is much larger than the
  horizontal slip, u = ẋ − ẍ ż/g, with ż the (negative) vertical velocity [1, eq. A10]. Kepert writes u = s + τ ṡ with τ
  = w/g, about 1.2 s for a dropsonde [2, eq. 4, p. 2]; Li derives the same [3, eqs. 3.5–3.14, pp. 35–36]. In words: the
  body takes up a change in wind with time constant w/g, and in that time it falls w²/g, the lag height.
- **Its assumptions.** A steady fall, small vertical wind and a constant C_D [3, pp. 36–37]. The simplified form departs
  from the full one by at most 0.5 m/s in hurricane eyewall winds [1, p. 420]. Wind comes from the receiver's Doppler
  velocity, not from differenced positions [1, p. 410]; the acceleration from 1 s differences [1, p. 420].
- **What it leaves out.** The canopy's added mass: no source read gives it for steady horizontal response (Knacke's is
  for opening [6, p. 5-40]). As the air in one sphere of the inflated canopy's width (0.67 of nominal, C_D 0.8), it adds
  0.08 s to τ at 6 m/s for a 1 m canopy and 0.29 s for 3.5 m: at most 0.02 m/s at a shear of 0.01 s⁻¹ (**Inference**).

## 2. The lag at hobby descent rates (Inference, from τ = w/g)

The uncorrected error is the lag height times the shear, (w²/g)(dU/dz): the reading leans toward the wind above.

| Descent | w (m/s) | τ (s) | Lag height (m) | Error at shear 0.005 / 0.01 / 0.02 s⁻¹ (m/s) |
|---|---|---|---|---|
| Main | 6 | 0.61 | 3.7 | 0.02 / 0.04 / 0.07 |
| Main | 8 | 0.82 | 6.5 | 0.03 / 0.07 / 0.13 |
| Dropsonde | 11 | 1.12 | 12.3 | 0.06 / 0.12 / 0.25 |
| Drogue | 20 | 2.04 | 40.8 | 0.20 / 0.41 / 0.82 |
| Drogue | 30 | 3.06 | 91.8 | 0.46 / 0.92 / 1.84 |

- **Sharp layers exceed the table.** 0.04 s⁻¹, seen at an inversion [1, p. 417], gives 0.26 m/s at 8 m/s, 3.7 at 30.
- **Near the ground.** On a logarithmic profile, 8 m/s at 10 m over 0.03 m roughness, shear is 0.138 s⁻¹ at 10 m and
  0.028 at 50 m, and a 6 m/s main errs by about 0.4 m/s at 10 m (the formula's 0.51 ignores the shear's change within a
  lag height) and 0.10 m/s at 50 m. Dropsonde winds stop 4–10 m up and, even corrected, err by several m/s under 10 m in
  one 60 m/s example [1, pp. 412, 416].
- **Total drift barely lags.** The body's drift differs from the wind's by τ times the change in the body's velocity
  over the leg: about 25 m farther under a drogue when the wind drops by 10 m/s on the way down (τ = 2.5 s).
- **Noise.** Correcting with a 1 s velocity difference adds τ√2 σ_v/Δt on each axis: 0.06–0.09 m/s under a main, 0.27
  m/s under a 25 m/s drogue. That takes σ_v ≈ 0.075 m/s from a u-blox MAX-M10S's 0.05 m/s, a 50% figure [13, Table 1 and
  note 2, p. 4], as one axis's; as a horizontal vector's, each is 0.57 times that. HPR Sim fits positions instead.

## 3. What sondes achieve, and what that needs

- **Dropsondes.** Maker's wind accuracy 0.5 m/s, resolution 0.1 m/s [1, Table 2, p. 410], in a calibration chamber, not
  in flight [1, p. 413]. Zero-wind test: mean error 0.17 m/s, 90% under 0.30 m/s, about 2 m/s with very poor satellite
  geometry; against a tracking radar, mean deviation 0.5 m/s (Saarnimo 1998, as cited) [1, p. 415]. Error budget,
  corrected: about 0.5 m/s from velocity, under 0.5 each from fall speed and acceleration noise, and 0.9 m/s at 10 m, in
  one example, from 0.5 s sampling; most winds are expected within 0.5–2.0 m/s at 10 m and above [1, p. 416].
- **Rates.** 2 Hz on the 1999 sonde [1, p. 408]. The RD41 sends wind at 4 Hz, falls at about 11 m/s at sea level and 21
  m/s at 12 km, and has a canopy built with a small glide factor so the wind readings hold [4].
- **Radiosondes.** The RS41's and RS92's 0.15 m/s and 2° are the spread of twin soundings [7, Table 1, p. 2487]; such
  tests agree to 0.1–0.2 m/s [10, p. 5; 11, p. 173] but share one balloon and one swing, so they show repeatability, not
  accuracy (**Inference**). GRUAN filters out the swing to 40 s resolution and states 0.4–1 m/s [8, Sect. 9, p. 4484].
  An RS41's 55 m line swings with a 15 s period going up; coming down, no one period dominates [5, p. 170]. Coming down
  at about 3 m/s under a part-filled balloon, a 9 m line (6 s swing) and vanes resolved 50 m, not 300 m [9, pp.
  4187–4190].
- **Descending radiosondes are the closest published case.** RS41 descents, some under a parachute, Europe, autumn 2019:
  descent winds minus the ECMWF short forecast scatter by about 2 m/s per component, as ascents do, with a mean near
  zero [5, p. 173]. They fit better than ascents (less swing), and at 30–50 hPa slightly worse when slower, put down to
  more swing when the parachute works well [5, p. 173]. Parachutes do not always open as intended [5, p. 168]. At a
  tropical station, descents without a parachute differ from their own ascents, 2.5–3 h earlier, by under 1 m/s in the
  mean but scatter by about 5 m/s [12, p. 1024].
- **Hobby trackers log slowly in descent.** The Featherweight tracker logs 10 samples/s in ascent and 1/s after apogee,
  horizontal velocity and heading included [14, pp. 16–17]: every 6 m under a 6 m/s main, 25 m under a 25 m/s drogue.

## 4. The canopy's own motion: the bias term

- **Glide and oscillation.** Average oscillation is ±10° to ±40° for flat circular canopies, ±10° to ±30° conical, ±10°
  to ±15° hemispherical [6, Table 5-1, p. 5-3]. Unstable canopies tend to oscillate above 25 ft/s (7.6 m/s), glide below
  15 ft/s (4.6 m/s) and mix the two between [6, p. 5-2], roughly where hobby mains at 5–8 m/s sit (**Inference**); model
  canopies at 10 ft/s glided at up to 45° without oscillating [6, p. 5-16].
- **Size (Inference).** A steady glide at angle γ adds w·tan γ along the canopy's heading. At 45°, seen at 3 m/s down,
  that equals the descent rate; at hobby main rates it is likelier 1–3 m/s ([canopy glide
  note](hobby-canopy-glide-and-swing.md) §1). Turning may average part of it out; no source read measures that.
- **Swing on the shock cord (Inference).** On line length L the period is 2π√(L/g): 2.8 s at 2 m, 4.9 s at 6 m. A body
  swinging by θ moves at up to θ√(gL): 0.95 m/s at 10° on 3 m, 2.7 m/s at 20° on 6 m. The swing is zero-mean, but a 1 Hz
  log aliases a 3–5 s swing. GRUAN's 40 s filter spans about 3.6 periods of a 30 m line's 11 s swing, the length its
  paper takes [8, pp. 4470, 4484], and 2.7 of an RS41's 15 s [5, p. 170]. So a 4 s swing needs about 11–15 s of
  smoothing: 65–90 m of height under a 6 m/s main, 270–360 m under a 25 m/s drogue.
- **Drogues and streamers.** τ = w/g assumes equal drag in every direction; no study of a tumbling body was found.

## 5. ERA5's wind miss in the lowest 3 km

Taszarek et al. paired 3.7 million soundings from 232 North American and European stations (1980–2018, mostly 00 and 12
UTC) with ERA5 at the same hour and nearest point [17, pp. 3213–3214]. Speed, ERA5 less sounding [17, Table 3]:

| Layer or level | Pearson r | Mean error (m/s) | MAE (m/s) | RMSE (m/s) |
|---|---|---|---|---|
| 10 m | 0.71 | −0.19 | 1.40 | 1.90 |
| 0–1 km mean wind | 0.90 | +0.35 | 1.38 | 1.93 |
| 1–3 km mean wind | 0.97 | −0.15 | 1.00 | 1.42 |
| 850 hPa (about 1.5 km above sea level) | 0.94 | −0.28 | 1.37 | 1.91 |
| 700 hPa (about 3 km above sea level) | 0.96 | −0.31 | 1.31 | 1.83 |

- **Speed only, at soundings ERA5 takes in** [15, §5.3]. Drift also needs direction. Elsewhere the afternoon miss is
  measured: at 223 lowland soundings with no sign of having reached ERA5 it is no larger, 1.7–2.1 m/s per component by
  height and 1.84 over 0–3 km, against 1.96 at a station whose soundings it took; three Plains profilers read 2.46,
  their own error included ([afternoon note](era5-afternoon-wind-miss.md) §2). US sondes' own lowest 250 m is
  contaminated [18, pp. 2255, 2259–2260].
- **Terrain sets the near-surface miss.** Flat and offshore towers, hourly: r 0.93–0.96, RMSE 1.06–1.35 m/s; two
  mountain towers: r 0.38–0.47, ERA5 1.7–2.3 m/s slow, RMSE 3.4–3.7 m/s [19, Table 4]. On 291 European masts, 40–150 m
  up, the yearly-mean bias is −0.72 m/s on simple terrain, −1.39 on medium, −2.64 on complex [20, Fig. 9, p. 5091];
  French masts run from −0.5 m/s flat to −1.7 in mountains [21, §4.2]. At 245 European 10 m stations hourly r is mostly
  0.6–0.85 [22, p. 4870]. At over 18,000 US stations ERA5's 10 m wind runs fast in the northeast, often by over 2 m/s,
  and slow in most of the west [25, p. 15].
- **Its ensemble spread is no error bar.** The 10-member zonal-wind spread is about 0.4 m/s at 1000 hPa and 0.6 m/s at
  850 hPa in the 2010s, global mean, read by eye [15, Fig. 12b]: three to five times under the measured speed RMSE,
  though one is a component and the other a speed. The 1.80–1.90 m/s its model cycle assigns radiosonde u and v at
  1000–700 hPa [16, Table 2.6, p. 42] is the observation's error, not ERA5's.
- **One grid box and one hour.** ERA5 is hourly on a 0.25° grid [15, §3, §10.1]. Thirteen sonic towers on a flat 3 × 3
  km patch in New Mexico, June 2025: at 10 m, 1-minute speeds differ 1.1 m/s RMS under 800 m apart and 1.4 m/s beyond
  1,100 m, 0.4 and 0.65 m/s as 30-minute means; direction 38–47° at 1 minute [23, §3.2]. Aloft by day one sonde alone
  carries 1.37 m/s per component over 0–3 km ([afternoon note](era5-afternoon-wind-miss.md) §4); a score against one
  sonde already holds that, so don't add it again. No source read separates out the error between ERA5's hours.

## 6. The comparison, and what it means for drift

- **Point against point.** A dropsonde's expected 0.5–2.0 m/s and ERA5's 1.8–1.9 m/s at one level are of the same size.
  The descent is measured at the flight's place and minutes, but it carries the canopy's glide (§4), which can exceed
  ERA5's whole miss. RS41 descents scatter about the ECMWF forecast by about 2 m/s per component, both errors combined
  [5, p. 173] (**Inference** on the reading); six public rocket descents differ from ERA5 by 4.85 m/s RMS as a vector.
- **Drift error from ERA5 (Inference).** On each axis, the layer-mean wind error times the time in the layer. On lowland
  afternoons, at the soundings ERA5 shows no sign of having used, that error is 1.25 m/s over 0–1 km and 0.79 over 0–3
  km ([afternoon note](era5-afternoon-wind-miss.md) §2). One main from 1,000 m at 5 m/s (200 s): 250 m (230–270). Dual
  deploy from 3,000 m, drogue at 25 m/s to 450 m and main at 6 m/s: 120 s at 0.79 m/s (95 m) plus 57 s more below 450 m
  at 1.25 (the 0–1 km mean) to 1.7 m/s (one height), 71–97 m: 120–135 m if independent, 165–190 m if they add. So
  120–270 m, 1σ, on each axis; the RMS distance is √2 times that.
- **What makes it larger.** Three Plains profilers' layer means, 2.08 and 1.61 m/s with their own error included, give
  416 m for the one main and 230–330 m for the dual deploy. One 2.4 m/s error, the day's upper figure ([direction
  note](era5-wind-direction-us.md)), held down the whole column gives 480 and 425 m; Plains nights reach 3.3 m/s. The
  100–400 m given here before came from speed alone, and its own cases give 205–290 m and 390 m.
- **Measured drift misses.** A JAXA re-entry payload (RATS) landed about 1 km from the point its last GFS forecast gave,
  inside a Monte Carlo's 1σ ellipse [24, abstract]: a weak test, as it is 59 by 76 km at 99.7% [24, p. 248]. See also
  [dispersion-sigmas](dispersion-sigmas.md) §6.

## What this suggests

- **M7.3's wind fit.** The lag fit ships (`hpr_flightdata::descent_wind`); the prior doesn't. Give ERA5 1.8–2.4 m/s per
  component by day ([direction note](era5-wind-direction-us.md)), not its ensemble spread, nor one error at all heights.
- **M1.14b's body-lift drift test.** With ERA5 wind, drift is uncertain by about 120–270 m (1σ) on each axis on a
  lowland afternoon, more on the Plains (§6); a smaller effect needs the descent-fitted wind, and rests on canopy glide.
- **A launch-field figure.** Scoring the collection's GPS-logged flights as the six public ones are, by height band,
  would widen the sample; flights with an anemometer or a sounding nearby also bound the glide near the ground.

## Open questions

- Does a hobby canopy's turning average its glide out, and by how much? Its size is inferred, not measured.
- How far does a rocket swing on its shock cord under a main, and what added mass slows its response?
- ERA5's direction against independent US soundings, its error between its hours, and how [17] averages a layer's wind.
- Dropped: that radiosonde parachutes open "partly" (not in [5]). Not read: Saarnimo, and Lally and Leviton, both cited
  through [1]; IOM 107's profiler figures; starute and parafoil wind papers.

## Sources

All read 2026-10-18 and again 2026-12-16, [1] from the Internet Archive's 2022-02-19 copy. Cached under `refs/`, except
[15]. CC BY: [5, 7–9, 12, 15, 17, 19–21, 23, 24]. Cite only: [1–4, 10, 11, 13, 14, 16, 18, 25], and [22] (CC BY-NC-ND);
[6] is cleared for public release.

1. Hock, Franklin, "The NCAR GPS dropwindsonde," *BAMS* 80, 1999, doi:10.1175/1520-0477(1999)080<0407:TNGD>2.0.CO;2.
2. J. D. Kepert, AMS 28th Hurricanes conf., P1D.7, 2008, <https://ams.confex.com/ams/pdfpapers/138590.pdf>.
3. S. Li, turbulence in the hurricane boundary layer, thesis, U. Western Ontario, 2012, hdl:20.500.14721/28045.
4. Vaisala, "Dropsonde RD41" datasheet B211706EN.
5. Ingleby et al., "On the quality of RS41 radiosonde descent data," *AMT* 15, 2022, doi:10.5194/amt-15-165-2022.
6. Knacke, *Parachute Recovery Systems Design Manual*, NWC TP 6575, <https://apps.dtic.mil/sti/pdfs/ADA247666.pdf>.
7. Y. Kawai et al., RS41 and RS92 characteristics, *AMT* 10:2485–2498, 2017, doi:10.5194/amt-10-2485-2017.
8. R. J. Dirksen et al., GRUAN data processing for the RS92, *AMT* 7:4463–4490, 2014, doi:10.5194/amt-7-4463-2014.
9. Faber, Gerding, Köpnick, high-resolution radiosonde winds, *AMT* 16:4183–4193, 2023, doi:10.5194/amt-16-4183-2023.
10. D. Edwards et al., "Overview of Met Office intercomparison of Vaisala RS92 and RS41," Met Office, 2014.
11. Nash et al., WMO IOM 107, <https://old.wmo.int/extranet/pages/prog/www/IMOP/publications/IOM-107_Yangjiang.pdf>.
12. Venkat Ratnam et al., GPS radiosonde descent data, *AMT* 7:1011–1025, 2014, doi:10.5194/amt-7-1011-2014.
13. u-blox, data sheet R08, <https://content.u-blox.com/sites/default/files/MAX-M10S_DataSheet_UBX-20035208.pdf>.
14. Featherweight,
    <https://www.featherweightaltimeters.com/uploads/1/0/9/5/109510427/gps_tracker_manual_2025feb20b.pdf>.
15. H. Hersbach et al., "The ERA5 global reanalysis," *QJRMS* 146:1999–2049, 2020, doi:10.1002/qj.3803.
16. ECMWF, IFS Documentation Cy41r2, Part I: Observations, 2016, Table 2.6, p. 42.
17. Taszarek et al., ERA5 and MERRA-2 against rawinsondes, *J. Climate* 34, 2021, doi:10.1175/JCLI-D-20-0484.1.
18. Fovell, Gallagher, HRRR v3 boundary layer verification, *Wea. Forecast.* 35, 2020, doi:10.1175/WAF-D-20-0101.1.
19. G. Gualtieri, ERA5 against tall towers, *Energies* 14:4169, 2021, doi:10.3390/en14144169.
20. M. Dörenkämper et al., New European Wind Atlas, Part 2, *GMD* 13:5079–5102, 2020, doi:10.5194/gmd-13-5079-2020.
21. B. Jourdier, reanalyses for wind power over France, *Adv. Sci. Res.* 17:63–77, 2020, doi:10.5194/asr-17-63-2020.
22. Molina et al., ERA5 surface wind against HadISD, *Int. J. Climatol.* 41:4864–4878, 2021, doi:10.1002/joc.7103.
23. De Wekker et al., near-surface wind representativeness, *Atmosphere* 17(7):630, 2026, doi:10.3390/atmos17070630.
24. Nagata, Yamada, Nakao, RATS landing and forecast wind, *Trans. JSASS* 65:244–252, 2022, doi:10.2322/tjsass.65.244.
25. W. Jin et al., "WeatherReal," arXiv:2409.09371, 2024, p. 15.
