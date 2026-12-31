# Where a certified ejection delay's clock starts

Where do NFPA 1125 (the US code for making hobby motors) and the three certifiers (NAR's Standards and Testing, Tripoli
Motor Testing or TMT, and Canada's CAR) start and stop a motor's ejection delay? What does a thrust curve file's last
point mean in each body's files, and which instant should a simulator start the delay from? This note serves issue
[#1813](https://github.com/nrdptel/fusionspace-eridanus/issues/1813) (HPR Sim fired a delay from the curve's last point
when it was read) and builds on [motor delay spread](motor-delay-spread.md) §1, which it corrects, [TMT's 2018 delay
study](tmt-delay-study-2018.md) and [ThrustCurve data](thrustcurve-data.md) §2. Read 2026-12-10: NFPA 1125's revision
reports from 2001 to 2025, the certifiers' manuals, the Thrust Curve Tool's manual, 1,701 catalog curve files and four
simulators' documents or source; OpenRocket was run as an oracle, its source not read. **Inference** marks this note's
arithmetic and conclusions. Trust the start: NFPA 1125's 2001 draft and CAR's manual state it outright; that the 2022
and 2026 editions keep it rests on every later report leaving the clause alone (no issued edition read).

**In short.**
- **NFPA 1125 starts the clock where thrust falls below 5% of peak.** §7.8.4, drafted for the 2001 edition, starts "at
  the point where thrust falls below 5 percent of peak thrust" and runs "to the point of ejection activation" [1,
  p. 528]; no later report read touches it [2–6]. Motor delay spread §1 found no NFPA text on the clock; this is it.
- **All three certifiers start there** (NAR and TMT by deferring to NFPA, **Inference**). NAR reduces firings by "the
  protocols specified in NFPA 1125" with DeMar's Thrust Curve Tool, whose cutoff is 5% of peak by default [8, 9]; TMT
  defers to NFPA 1125 and its 2018 study timed from the 5% fall [11, 14]; CAR says so itself [13]. They differ on the
  end (the charge's activation, the tool's largest spike, or its peak) and on rounding (CAR 0.25 s, NAR 0.01 s).
- **A curve file's last point is no certifier's instant.** It is where the file's maker put the closing zero, which
  RASP calls the burn time [15]. Files traced from NAR data sheets end a median 0.055 s past the 5% fall; 66 TRA files
  converted from TMT stand data keep the tail to about 1.6% of peak, 0.247 s past and up to 0.98 s; a CAR file, 2.64 s.
- **#1813's sizes reproduce exactly.** On the 924 default curves the last point runs past the 5% fall by a median
  0.067 s, 0.300 s at the 90th percentile, over 1 s on 8 motors and 3.65 s at most, on the AeroTech L400 (§3).
- **The cost (Inference).** A delay chosen from a last-point simulation fires that much before apogee, still rising at
  0.66 m/s at the median gap, 2.9 m/s at the 90th percentile and 36 to 46 m/s at the L400's (§5). OpenRocket 24.12
  also times from the last point (§4), so matching the certifiers moves HPR Sim off it by the same gaps.

## 1. NFPA 1125: §7.8.4 since the 2001 edition

- **Where it came from.** Proposal 1125-102 (Log #CP104), accepted in the 2001 cycle, added a chapter of motor
  requirements holding three timing clauses as §5.8.2–5.8.4 [1, pp. 512–513]. The report's draft of the code numbers
  them §7.8.3–7.8.5, under §7.8, "Manufacturer Production Lot Testing" [1, p. 528]. Burn time runs from where thrust
  "first rises above 5 percent of its eventual peak value" to "the point when thrust falls below 5 percent of peak";
  the delay from "the point where thrust falls below 5 percent of peak thrust" to "the point of ejection activation";
  total impulse from the 5% rise to "last measurable thrust prior to ejection or blow through" [1, p. 528].
- **No later cycle touches §7.8.3 or §7.8.4.** In 2006 only proposal 1125-13 lands in §7.8, on §7.8.6.4, the lot
  delay band [2, p. 1125-5]. The 2011 reports never name 7.8, and the 2012 contents keep §7.8's title [3, 7]. The
  2016 and 2021 cycles (the 2017 and 2022 editions [7b]) revise chapters 2 to 8 and annex D, none in §7.8 [4, 5].
- **The 2025 cycle (the 2026 edition) changes only §7.8.5 in §7.8.** First Revision 3 ends total impulse "when the
  thrust drops to 2 percent of the peak thrust", calling the old end points "not numerically defined" [6, p. 3/4]. It
  passed 22 of 36 eligible votes, 14 not returned, none against [6b, p. 5/8]; the second draft changed only 2.4 and
  D.3 [6c, pp. 1–2]. Its struck-through §7.8.5 matches the 2001 draft but for one comma [6, p. 3/4; 1, p. 528].
  **Inference:** §7.8.5 kept its 2001 words and §7.8.3 its number through 2023, so §7.8.4 likely reads the same today.
- **Scope.** §7.8 is the makers' production-lot section. Chapter 8's certification tests use "delay time" without
  defining it [1, pp. 529–530] but take average thrust from §7.8.3 and §7.8.5 [6, p. 3/4]. **Inference:** NAR's
  "protocols specified in NFPA 1125" most likely mean §7.8.4. No report read defines delay time or burnout otherwise;
  chapter 3 defines only a delay composition [1, p. 519]. In 2006 the delay band widened from ±1 s by 0.5 s, the
  reasons including "exact determination of motor burnout" [2, pp. 1125-5–1125-6].

## 2. The certifiers all start at the 5% fall

- **NAR.** The Motor Testing Manual v1.5, effective 2011-07-01, is still the one NAR's testing page links (archived
  2024-12-10) [8, p. 1; 8b]. Each firing's burn and delay times are "determined using the protocols specified in NFPA
  1125" [8, §9.1, p. 19], with "John DeMar's Thrust Curve Tool Program, or comparable software tool" [8, §8.5.3, p. 18].
  A 2007 G80 sheet gives delays to 0.01 s, its .eng listing "@CO: 5%" and "Exported using ThrustCurveTool" [10, p. 2].
- **Thrust Curve Tool v1.06** (2006, still the version offered) [9; 9b]. The delay is "calculated from the 'Min cutoff
  %' time and the end of the curve to the 'spike', per NFPA 1125" [9, p. 6]; the cutoff is user-set, "The standard is
  5% of peak thrust" [9, pp. 8–9]. The spike is the tail's largest, at least 0.5 s after thrust reaches zero [9, p. 6].
- **TMT.** Policies rev. 2020-01-06 supplement NFPA 1125, which governs on conflict [11, §2.4, p. 2]; a firing measures
  "delay time (if applicable)" [11, §4.13, p. 4], by no timing rule of TMT's own; no newer revision was found [12]. Its
  2018 study timed from thrust ("impulse", its word) falling to 5% of peak to the charge's peak, to 1 ms [14, p. 16].
  §9.1.2.1 cites the delay band as "8.2.1(1)(b)"; it is §8.2.7(1)(b) [11, p. 10; 5, FR-8, p. 7/9].
- **CAR.** Rev. 3.2 (November 2018), still the one CAR links [13; 13b]: burn time ends where thrust "first drops below
  five percent of the motor's peak thrust for that firing" [13, §12.1.1, p. 19]; the delay runs "between burn time end
  and activation of the motor's ejection charge" [13, §12.1.2, p. 19], "rounded to the nearest 0.25 second" [13,
  p. 20]. Impulse also runs 5% to 5% [13, §12.1.3, p. 20]. Rev. 3.1 (2002) has the same words [13c].

| Body | Clause | Clock starts | Clock stops | Rounding |
| --- | --- | --- | --- | --- |
| NFPA 1125 | §7.8.4, 2001 draft [1] | thrust below 5% of peak | "ejection activation" | none stated |
| NAR | Manual v1.5 §9.1, §8.5.3 [8] | per NFPA, by the tool (5%) | the tool's spike | sheets 0.01 s [10] |
| TMT | Policies §2.4 [11]; 2018 study [14] | per NFPA; study: 5% fall | study: the charge's peak | study 1 ms |
| CAR | Rev. 3.2 §12.1.2 [13] | burn end, 5% fall | the charge's "activation" | 0.25 s |

- **The start agrees.** Every body and tool read starts where thrust on the tail falls below 5% of that firing's
  peak. None starts at ignition, at a file's last point, or at "last measurable thrust".
- **The stop differs** by the charge's rise, activation against peak, which no source read sizes, and by CAR's
  rounding, up to ±0.125 s. **Inference:** CAR's is small against NFPA's band of at least 1.5 s [5, FR-8].

## 3. What a curve file's last point means

- **Method.** A script read all 1,701 catalog files (1,004 motors, 924 with a file) [16]. The peak is the largest
  sample; the end is the last fall to 5% (or 2%) of peak, interpolated on its segment as ThrustCurve's site code does
  [20]. The gap is the last sample's time less that end. Default curves are ranked as the catalog ranks them.
- **#1813 reproduced.** Default curves: median gap 0.067 s, 90th percentile 0.300 s, 36 over 0.5 s, 8 over 1 s, at most
  3.65 s (AeroTech L400: last point 15.94 s, 5% end 12.29 s) [16]. The first fall below 5% after the peak gives the
  same figures. 918 of 924 end on a zero; none ends before its 5% fall. To the 2% end the gaps are a median 0.029 s,
  0.159 s at the 90th percentile and 1.96 s at most.

All 1,701 files by certifying body (the record's `certOrg`: NAR 202 motors, TRA 466, CAR 293, other 43); each cell
gives certification / maker / user files; the one file with no 5% fall counts as 0 s [16]:

| Body | Files | Median gap, s | 90th percentile, s | Over 0.5 s | Last non-zero point, % of peak (median) |
| --- | --- | --- | --- | --- | --- |
| NAR | 104 / 35 / 263 | 0.070 / 0.079 / 0.058 | 0.197 / 0.211 / 0.210 | 4 / 0 / 6 | 4.66 / 3.23 / 5.21 |
| TRA | 291 / 124 / 327 | 0.112 / 0.050 / 0.092 | 0.356 / 0.283 / 0.378 | 18 / 4 / 17 | 3.14 / 10.50 / 3.94 |
| CAR | 362 / 65 / 105 | 0.065 / 0.032 / 0.029 | 0.201 / 0.123 / 0.246 | 8 / 3 / 4 | 4.59 / 6.08 / 5.81 |
| other | 0 / 19 / 6 | none / 0.051 / 0.049 | none / 0.148 / 0.059 | 0 / 0 / 0 | none / 4.28 / 1.88 |

- **Who made a certification file decides its tail,** so a last point means different things in one body [16]:
  - NAR: 35 files from "NAR published data", traced from data sheets, end at a median 4.75% of peak (0.29% to 43%)
    plus a zero: median gap 0.055 s, at most 0.23 s; 14 "Exported using ThrustCurveTool" run 0.170 s, up to 2.55 s.
  - TRA: 66 files "converted from TMT test stand data" keep the measured tail to a median 1.58% of peak: median gap
    0.247 s, up to 0.98 s (an Ellis L330). 12 whose comments cite TMT certification run 0.047 s.
  - CAR: 164 name a Cesaroni product line and 130 carry no comment; both run a median 0.06 s. ThrustCurve's guide says
    its CAR J140 graph is "chopped off where the thrust drops below 5% of the maximum" [17]. Yet the Cesaroni
    I100's certification file runs down to 0.29% of peak, from a 5% end at 6.36 s to a zero at 8.99 s.
- **The tool's cutoff sets the burn time, not the file's end.** Of 21 files marked "@CO: 5%", the 20 that print a
  burn time match their own 5%-to-5% burn within 0.01 s, yet run past the 5% end by 0.09 to 1.07 s [16].
- **Long tails.** The 36 default curves over 0.5 s: AeroTech 20 (19 of them White Lightning), Cesaroni 7, Ellis 3,
  Loki 2, Gorilla 2, Estes 1, Quest 1; certification files 24, maker 6, user 6; all RASP [16].

## 4. What the formats and other simulators do

- **RASP (.eng):** "The final point must have a thrust of zero and it indicates the motor's burn time"; ThrustCurve
  rejects a file without it [15]. Its guide says to use the data sheet's burn time "to locate the final point" and,
  on a graph cut at 5%, to put the zero "a tiny bit after" it [17]. **Inference:** RASP's burn time is the last point,
  not the 5% burn time ThrustCurve's own statistics use [20]. RockSim's .rse needs a `burn-time` [18].
- **OpenRocket** puts the delay "between the motor burnout and the ignition of the ejection charge", not saying which
  instant burnout is [19, p. 8]. In the project's committed OpenRocket 24.12 runs, every burnout (37 distinct rows, 20
  motors) falls on a catalog file's last point within 0.1 ms, up to 0.51 s after the 5% end (G64W: 2.44 s against
  1.93 s); all 31 charges fire at burnout plus the delay within 1 ms [21]. **Inference:** it times from the last point.
- **RockSim:** no Apogee document found says. One user's saved report prints an AeroTech M1315W-21's burnout at
  5.949 s [22]: both catalog M1315W files end there, 0.18 s after the 5% end (**Inference**: the last point).
- **RASAero II** has only apogee and altitude events, no motor delay [23, p. 81]. **RocketPy 1.13.0** (MIT) has no
  motor delay; its `burn_out_time` is the thrust data's last time unless given [24, `motor.py` lines 338–378].

## 5. What the datum costs in flight (Inference throughout)

- A last-point clock fires the simulated charge late by the gap; a delay picked from its optimum fires the gap early.
- Rising speed that long before apogee, drag left out: median 0.067 s, 0.66 m/s, 0.02 m below apogee; 90th percentile
  0.30 s, 2.9 m/s, 0.44 m; L400 3.65 s, 35.8 m/s, 65 m below apogee.
- That speed is a floor: drag adds to the slowing on the way up. At ρ = 1.0 kg/m³ and m/(C_D·A) of 100 to 300 kg/m²,
  the L400's gap reads 38.7 to 46.4 m/s (8% to 30% more); at 0.30 s drag adds 0.15% or less. Horizontal speed at apogee
  adds to all three and is left out.
- The error flips for a file whose last point sits above 5% of peak. One does, a Klima D9 maker file ending at 10.5%
  of peak; it is no motor's default curve [16].

## What this suggests

- **For #1813:** start `MotorDelay` and the optimum delay at the curve's 5%-of-peak fall, citing NFPA 1125 §7.8.4,
  CAR rev. 3.2 §12.1.2 and NAR's manual §9.1 with the tool's p. 6. Expected effect: charges fire earlier and optimum
  delays read longer by the gap, a median 0.067 s, 0.30 s at the 90th percentile and 3.65 s on the L400.
- Keep the last point as thrust's end: the tail still pushes. *Burnout* in the glossary then needs a second term for
  the delay's datum ("burn end", CAR's words), as [L39](../decisions-and-roadmap.md#l39) (last point as burnout) warns.
- Ejection times compared with OpenRocket will differ by each motor's gap once the datum moves (0.51 s on the G64W in
  the committed runs); a comparison should name its datum.
- Motor delay spread §7's Monte Carlo spread was measured from the 5% fall, so it belongs on that datum too. That
  note's §1 and [HPR burn-time scatter](hpr-burn-time-scatter.md) §1 can now cite §7.8.3–7.8.4.

## Open questions

- The issued 2022 and 2026 editions' §7.8.3–7.8.5 (NFPA's free reading needs a sign-in, not tried); the 2001 and 2006
  comment reports; the 2025 public-input responses (`1125_A2025_PYR_AAA_FD_PIResponses.pdf`, 404).
- FR-3's 2% end removes the mismatch its statement names only if §7.8.3 no longer ends at 5% [6]. Did the 2026
  edition move the burn end, and §7.8.4's start with it? No report read says so.
- A charge's activation-to-peak time; TMT policies after 2020 (tripoli.org, 403); an OpenRocket run on the L400.

## Sources

Read 2026-12-10; cited, with copies under `refs/` only; pages are printed numbers. IA is the Internet Archive; `N/`
is `nfpa.org/assets/files/AboutTheCodes/1125/`, `D/` is `https://docinfofiles.nfpa.org/files/AboutTheCodes/1125/`.

1. NFPA 1125 Report on Proposals, May 2001 meeting, IA 20210429050256 of `N/1125-A2001-ROP.PDF`.
2. Report on Proposals, 2006 cycle, IA 20100617092649 of `http://www.nfpa.org/assets/Files/PDF/ROP/1125-A2006-ROP.pdf`.
3. Reports on Proposals and Comments, 2011 cycle, IA 2013-08-13 captures of `N/1125-A2011-ROP.pdf` and `-ROC.pdf`.
4. 2016 cycle reports, IA 2015-12-22 captures of `N/1125_A2016_PYR-AAA_*.pdf`.
5. 2021 cycle: `D/1125_A2021_PYR_AAA_FD_FRStatements.pdf`; `D/1125_A2021_PYR_AAA_{FD,SD}_BallotFinal.pdf`.
6. 2025 cycle: `D/1125_A2025_PYR_AAA_FD_FRStatements.pdf`; 6b `D/1125_A2025_PYR_AAA_FD_BallotFinal.pdf`; 6c
   `D/1125_A2025_PYR_AAA_SRStatements.pdf`.
7. NFPA 1125 2012 contents, IA 20150327044148 of `N/1125-12-toc.html`; 7b NFPA's 1125 page, editions 2001 to 2026,
   <https://www.nfpa.org/codes-and-standards/nfpa-1125-standard-development/1125>, copy of 2026-12-06.
8. NAR, Motor Testing Manual v1.5, <https://www.nar.org/wp-content/uploads/2014/08/ST-MotorTestingManual.pdf>; 8b
   IA 20241210164154 of <https://www.nar.org/nar-motor-testing/>.
9. J. DeMar, Thrust Curve Tool manual, rev. 11/01/2006, v1.06, <https://www.thrustgear.com/ThrustCurveTool.pdf>; 9b
   <https://www.thrustgear.com/software.html>.
10. NAR, AeroTech G80 data sheet, IA 20101008002437 of `http://nar.org/SandT/pdf/Aerotech/G80-20071207.pdf`.
11. TMT, Policies and Procedures, rev. 2020-01-06, IA 20201128164829 of `http://www.tripoli.org/Portals/1/Documents/`
    `TMT/Resources/TMT%20Policies%20and%20Procedures%20-%2001-06-2020.pdf`.
12. Tripoli's TMT page, IA 20260215065940 of <https://www.tripoli.org/tmt>.
13. CAR manual rev. 3.2, <https://car-acf.org/resources/Documents/car_motor_testing_manual%20r20181121.pdf>;
    13b <https://car-acf.org/en/certifications/motor-certifications>; 13c rev. 3.1, IA 20160911220744 of
    `http://car-acf.org/files/CAR_Motor_Testing_Manual.pdf`, PDF p. 24.
14. A. Whitmore, *Tripoli Report* 29(3), 2018, pp. 15–16, via [TMT's 2018 delay study](tmt-delay-study-2018.md).
15. ThrustCurve, "RASP File Format", <https://www.thrustcurve.org/info/raspformat.html>, IA 20251210090318.
16. ThrustCurve.org catalog captured 2026-10-28, `crates/hpr-motor/data/thrustcurve/` (`catalog.json`,
    `records.json`, `curves/`), ranked as `crates/hpr-motor/src/catalog.rs` ranks curves.
17. ThrustCurve, "Contribute", <https://www.thrustcurve.org/info/contribute.html>, IA 20260807111942 (J140 example).
18. RockSim engine file format, <https://www.thrustcurve.org/thirdparty/RockSim%20Engine%20File%20Format.pdf>, p. 1.
19. S. Niskanen, OpenRocket technical documentation v13.05 (GitHub release `OpenRocket_technical_documentation-v13.05`).
20. [ThrustCurve data](thrustcurve-data.md) §2, ThrustCurve's burn-time rule and site code.
21. `validation/fixtures/ork/openrocket-flights.json`, OpenRocket 24.12 run as an oracle, generated 2026-09-27.
22. A user's saved RockSim report, <https://www.qsl.net/ka0ars/rocksim.html>.
23. C. E. Rogers, RASAero II Users Manual, <https://www.rasaero.com/dloads/RASAero%20II%20Users%20Manual.pdf>.
24. RocketPy 1.13.0 (MIT), commit 9bd6ad3a, <https://github.com/RocketPy-Team/RocketPy>.
