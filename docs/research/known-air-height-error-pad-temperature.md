# The flyer's pad temperature: how much error it adds to a corrected barometric height

**In short: a pad air temperature off by δT moves every corrected height by δT / T_pad, about 0.33% per kelvin.** An
ASOS or AWOS sensor at the field holds that to about 0.2% (1σ) and 0.4% at most. A station 16–100 km away adds
about 1.0–2.0 K, so 0.3–0.7% (1σ), more where the field and station differ in height. An unshielded thermometer in
sun reads warm, by 1.4 K on average and about 6 K at the day's peak in one field study, so heights read high by about
0.5–2%: the conservative side for a waiver ceiling, but a bias, not a scatter. This is the companion to
[known-air-height-error](known-air-height-error.md), whose correction scales a logger's standard-atmosphere height
by T_pad / T_std(H_p). **How far to trust it:** the sensor figures are published specifications and two field
studies; their translation into height, and every statement about a phone or handheld at a launch field, is
**Inference**.

## 1. How a temperature error becomes a height error

- **The correction is linear in T_pad.** The height is the logger's standard height times T_pad / T_std(H_p), so a
  relative error in T_pad is the same relative error in every height: δh / h = δT / T_pad (**Inference**, by
  differentiation).
- **Size.** 1 K is 0.37% of height at −5 °C (268 K) and 0.32% at 40 °C (313 K). A warm reading reads high.
- **Not in the sounding tables.** The companion note anchors on each sounding's own surface record, a screen-level
  reading with its own sensor and siting error, so part of a sited station's error is already in its spread. An
  unshielded or distant reading's is not (**Inference**).

## 2. A sited station at the field

| sensor | accuracy given | in height (Inference) |
|---|---|---|
| ASOS [1] | RMSE 0.9 °F (0.5 K), max ±1.8 °F (1.0 K) | 0.17% 1σ, ±0.35% max |
| AWOS [2] | RMSE 1 °F (0.56 K), max 2 °F (1.1 K) | 0.19% 1σ, ±0.39% max |

- **ASOS** [1] (Table 1, p. 12): the RMSE and maximum hold from −58 to +122 °F, double outside it. The station
  reports a 5-minute mean rounded to the nearest °F, about ±0.3 K more (§3.1.2, p. 12).
- **AWOS** [2] (§3.7, p. 28): the FAA's specification for non-federal systems, tested in a chamber with and without
  1,120 W/m² of radiant heating on the aspirated enclosure; resolution no coarser than 1 °F.
- **Siting.** The WMO guide [3] (Annex 1.D, §2.4–2.6) adds up to 1, 2 and 5 °C of uncertainty for temperature sites
  of classes 3, 4 and 5, sited ever closer to buildings, pavement and other heat sources: up to about 0.35, 0.7
  and 1.8% in height.

## 3. A station some distance away

**Between 16 and 100 km, the readings of two stations differ by about 1.0–2.0 K root mean square.** Monroe et al.
[4] compared 30-minute readings at Oklahoma Mesonet and ARM stations over 2004–2006, all hours, after moving each to
sea level at 6.5 K/km:

- **One pair** 16.34 km apart differed by 1.05 °C RMS, one 423.61 km apart by 4.67 °C (p. 4).
- **Linear fits** over 50 pairs in each dense domain give 1.10–1.12 °C plus 0.0083–0.0090 °C per km (Table 4,
  p. 13): about 1.2 °C at 10 km, 1.5 °C at 50 km and 2.0 °C at 100 km. In height, 0.3–0.7% (1σ) (**Inference**).
- **Its limits.** Flat terrain, all hours of day and night, and a pair's RMS difference holds both stations'
  errors. On a hot western afternoon the lowest kilometer cools at about 11 K/km
  ([hot-day-lapse-rate](hot-day-lapse-rate.md) §2), so a field 300 m above its station, moved at 6.5 K/km, is
  still about 1.4 K off (**Inference**). The WMO guide calls 3–100 km the mesoscale and asks that a station stand
  for as large an area as possible [3] (ch. 1, §1.1.2, p. 2), [5] (§2.1.4.2.1, p. 6).

## 4. An unshielded handheld or phone in sun

- **The WMO guide** [5] (ch. 2, §2.1.4, p. 5): a usual operational thermometer exposed freely may read up to 25 K
  from the air temperature under extremely unfavorable conditions; a fine 0.025 mm platinum wire, under 1 °C in
  full sun. Hence the screen or shield.
- **A field study** [6]: freely hung sensors before a sunlit south wall in Vienna, summer 2023, against a shaded
  reference. Over 8 July to 28 August they read +1.4 K on average, day and night (p. 5). On 27 July their peaks
  were 32.5–32.8 °C against the reference's 26.2 °C; on 21 August, 42.2–42.3 °C against 36.5 °C (pp. 5–6): 5.7 to
  6.6 K above. Shielded sensors, ventilated or not, averaged within 0.1 K of the reference.
- **What it means at a pad (Inference).** A wall reflects heat onto the sensor and an open field may differ, and
  wind lowers the error. A sunlit handheld is plausibly 1–7 K warm: heights +0.3% to +2.4% high.
- **Phones.** Android lists an ambient air temperature sensor but says environment sensors are not always present
  and an app must check at run time [7]. A phone's weather app most often shows a nearby station's or a model's
  value, so §3 applies, with the forecast's own error on top when it is a model (**Inference**).

## What the project can use

- **A pad-temperature draw** for [#1055](https://github.com/nrdptel/fusionspace-eridanus/issues/1055) and
  [#1061](https://github.com/nrdptel/fusionspace-eridanus/issues/1061): 0.5 K (1σ) for an airport sensor at the
  field; 1.1 K plus 0.009 K per km of distance for one away; a one-sided warm bias, not a symmetric draw, for an
  unshielded reading. Expected effect: 0.2–0.7% of height of added scatter, small beside the conversion's own 0.5–1.9%
  (1σ) in the companion note, except for an unshielded reading in sun.
- **Terms.** The ASOS guide [1], the FAA circular [2] and the DOE report [4] are US government works, cached under
  `refs/`. WMO-No. 8 [3], [5] is WMO's copyright: cited only, a local copy kept for checking. Teichmann et al. [6]
  is CC BY 4.0. The Android page [7] is cited only.

## Open questions

- A published figure for the spatial term in western terrain, by distance and height difference.
- An open-field measurement of a handheld, phone-case or altimeter-board thermometer in sun and wind.

## Sources

Read 2026-12-07. Downloads are in the gitignored `refs/research/known-air-height-error/dl/`.

1. NOAA, DoD, FAA, US Navy, *Automated Surface Observing System (ASOS) User's Guide* (March 1998), Table 1 and
   §3.1.2, p. 12. <https://www.weather.gov/media/asos/aum-toc.pdf>
2. FAA, AC 150/5220-16E with Change 1, *Automated Weather Observing Systems (AWOS) for Non-Federal Applications*
   (2019), §3.7, p. 28. <https://www.faa.gov/documentLibrary/media/Advisory_Circular/AC_150_5220-16E_w-chg1.pdf>
3. WMO, *Guide to Instruments and Methods of Observation* (WMO-No. 8), Vol. I, ch. 1, §1.1.2 and Annex 1.D,
   §2.4–2.6, preliminary 2018 edition.
   <https://old.wmo.int/extranet/pages/prog/www/IMOP/publications/CIMO-Guide/Prelim_2018_ed/8_I_1_en_MR_clean.pdf>
4. J. W. Monroe, M. T. Ritsche, M. Franklin, K. E. Kehoe, *Comparison of Meteorological Measurements from Sparse
   and Dense Surface Observation Networks in the U.S. Southern Great Plains*, DOE/SC-ARM/TR-084 (2008), p. 4 and
   Table 4, p. 13. <https://www.osti.gov/servlets/purl/948525>
5. WMO-No. 8 as [3], Vol. I, ch. 2, §2.1.4, p. 5, and §2.1.4.2.1, p. 6.
   <https://old.wmo.int/extranet/pages/prog/www/IMOP/publications/CIMO-Guide/Prelim_2018_ed/8_I_2_en_MR_clean.pdf>
6. F. Teichmann, A. Pichlhöfer, A. Sulejmanovski, A. Korjenic, "Measurement Errors When Measuring Temperature in
   the Sun", *Sensors* 24, 1564 (2024), pp. 5–6; CC BY 4.0. <https://doi.org/10.3390/s24051564>
7. Android Developers, "Environment sensors", introduction and Table 1.
   <https://developer.android.com/develop/sensors-and-location/sensors/sensors_environment>
