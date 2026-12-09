# Do high-power production lots deliver their certified impulse?

Re-checked 2026-12-09: 23 claims corrected.

This note asks whether anyone has published a measurement of a high-power motor (H and up) against its certified
or catalog impulse: a certifier's repeat test, a maker's lot data, or an independent static fire. It follows [motor
data](motor-data.md) §5 (NAR's 2023–26 retests of 17 motors, F and smaller, a median 9.4% below their certification)
and feeds [apogee bias](apogee-bias.md) §1. Read 2026-10-15; **Inference** marks this note's arithmetic. Trust: the
certifier pairs are old; the few independent firings had no stand calibrated across its range.

**In short.** Apart from one stand-fault correction (KBA, 2008), no certifier has published a repeat test, with
numbers, of an unchanged high-power motor since 2004.
- **Certifiers: two old rounds** (§2). TMT's 2001–04 round gives 22 AeroTech H–M motors a new impulse (H125W's shows
  no test): median **−2.7%** (−8.5% to +9.5%, SD 4.4 points; 3.56 without the renamed L1120W), 17 lower; SD 3.6–4.0
  without changed motors. Its 1996–99 round rose (+3.3%, SD 8.1) mostly with propellant; 5 unchanged motors give SD
  3.7. ThrustCurve carries the later figure on 19 of the 22: one test against another, not a catalog bias.
- **Since 2004** only that KBA fault and three changed products were retested with numbers (§3); NAR's 18 published
  retests are all F and smaller, and its 2026 AMW retests gave no numbers.
- **Independent static fires: 11 firings of 6 H–M types, from 3 sources** (§4): median **−6.8%** (−21.9% to +1.4%;
  10 of 11 low), **−3.5%** over the 8 from stands their authors didn't doubt. Hobby stands read low by construction
  (friction, misalignment), and none was calibrated across its range: a sign, not a size.
- **Bound (Inference, §5).** A high-power lot gap of 0 to −4% fits everything found; NAR's small-motor −9.4% is
  neither shown nor ruled out. At 0.6–1.3% of apogee per 1% of impulse, 0 to −4% reads 0–5.2% high.

## 1. What the rules require of repeat tests

- **NFPA 1125's 2021 revision** of §8 has no recertification interval or lot sampling. It asks for two or more samples
  at first test, an impulse SD within 6.7% of the mean, results at or corrected to sea level and 20 °C, and the
  measured mean as the printed impulse [N1, FR-8, p. 7]. Lists "do not identify manufacturing lots" [N2, PI-6].
- **NAR:** 5-year term; recertification fires 2 motors per delay up to 5,120 N·s, 1 above [M1, §3.3.3, §3.3.5, §6.2,
  pp. 7, 11]. One firing more than 13.1% from the original mean forces a full retest [M1, p. 11], so a passed recert
  bounds each firing to ±13.1%, no tighter (**Inference**). **CAR:** 3-year term up to L, 5 years for M–O; 2 motors
  per delay up to L, 1 above [C1, §4.3, §7.2, pp. 9, 13].
- **TMT:** 5-year term, extendable 5 years untested [T1, §10.2.1, §10.5.2]. A retest asks for as many motors as a
  first test: at least 3 submitted for H–L, 2 above L [T1, §6.4.1, §6.4.1.6, §6.4.2.1], requisitioned from a vendor,
  bought, supplied by the maker or donated by a member [T1, §11.2]: a retest need not sample production.
- **What's published.** NAR's list (2026-08-12, unchanged 2026-12-09) marks 18 retest sheets, the largest an F of
  61.38 N·s [W2]. Of 49 TRA letters on ThrustCurve, the 11 dated 1998–2010 print an expiry, none of 38 later ones [S1].

## 2. TMT's repeat tests: 22 AeroTech pairs from 2001–04, 17 from 1996–99

Archived TMT letters (178 PDF versions), class lists (172 captures, 1999–2021; 135 with a table, 2002–2012) and
per-motor pages (1997–2004) were read [A1–A3]. A pair is a designation with two impulses and a new test shown (two
letters, or a list entry whose expiry moves forward with a new impulse): H70W, whose expiry moved with unchanged
numbers, is out of the 2001–04 round. Change is (later − earlier)/earlier.

| Motor | Earlier, N·s | Later, N·s (TMT test) | Change | Motor | Earlier, N·s | Later, N·s | Change |
|---|---:|---:|---:|---|---:|---:|---:|
| H123W | 235.6 (1999) | 223.2 (2003) | −5.26% | J415W | 1,295.2 | 1,231.7 (2003) | −4.90% |
| H242T | 253.3 (1999) | 231.7 (2003) | −8.53% | J460T | 855.0 | 805.5 (list) | −5.79% |
| H238T | 167.8 (2000) | 165.5 (2004) | −1.37% | J570W | 1,042.5 | 973.1 (2003) | −6.66% |
| I195J | 426.5 (1999) | 426.1 (2004) | −0.09% | J800T | 1,278.0 | 1,294.7 (list) | +1.31% |
| L1120W → M1297W | 4,946.5 (1998) | 5,416.6 (2004) | +9.50% | K250W | 2,555.0 | 2,484.0 (2001) | −2.78% |
| H128W | 166.2 | 172.9 (2003) | +4.03% | K560W | 2,519.5 | 2,417.0 (list) | −4.07% |
| H180W | 217.8 | 217.7 (2003) | −0.05% | K700W | 2,319.5 | 2,261.0 (2001) | −2.52% |
| I161W | 335.8 | 328.7 (2003) | −2.11% | K1100T | 1,599.0 | 1,472.0 (2003) | −7.94% |
| I211W | 434.5 | 441.6 (2003) | +1.63% | L850W | 3,736.4 | 3,646.2 (2003) | −2.41% |
| I357T | 360.4 | 342.0 (2003) | −5.11% | J275W | 840.3 | 774.0 (2001) | −7.89% |
| I435T | 565.0 | 568.9 (2004) | +0.69% | H125W | 322.0 | 299.4 (list) | −7.02% |

Brackets: test years from letters; "list": only a class list shows the new figure. Data pages date 15 of the other
17 earlier values, 1997–99 [A3]; H128W's and H180W's show a 1997 test at 177.9 and 236.8 N·s, not the list's. Pairs
dated at both ends sit 3.0–6.1 years apart. Data pages, which may show one firing, differ from the list by under 1%
on J275W, J570W, K700W and K560W; with their figures the 21's SD is 3.65.

- **Size (Inference):** n = 22, median −2.65%, mean −2.61%, SD 4.41 points (sample), quartiles −5.66% and −0.06%;
  17 fell (sign test, two-sided p = 0.017), 8 by over 5%, 6 within ±2%. Without the renamed L1120W: n = 21, median
  −2.78%, SD 3.56, 17 fell; without H125W too, SD 3.54. If both tests err alike and independently, one test's scatter
  is SD/√2: 2.5–3.1% (1σ). Motors per test aren't printed, but K250W's 1998 page says "a 3 motor firing average" [A3].
- **Not a clean lot comparison.** Declared propellant moved more than 2% on nine: I195J −9.6%, I161W −7.6%, H123W
  −7.5%, J460T −7.2%, I211W −5.3%, J570W −3.5%, I357T −2.5%, L1120W → M1297W −2.0% (with 9.5% more impulse), K560W
  +11.1% (perhaps a list error) [A1–A3]. H125W's second figure has no letter or data page, keeps the 1997 test's
  specific impulse and came with a blanket expiry update: likely an edit, not a test [A2, A3]. Without them the spread
  doesn't narrow (**Inference**): SD 3.65 without I195J, H123W and L1120W; 4.00 without all nine (median −2.52%).
- **The 1996–99 round.** Pages captured in 1997–98 give a figure certified to 1997–99; the next dated test pairs it
  for 16 of the 22 and H70W [A3]. They mostly rose: median **+3.3%** (+2.3% on J275W's list figure), SD 8.1 points,
  −10.5% to +16.9%, 11 of 17 up. But propellant moved over 2% on 11 of the 16 readable pairs, each the way its impulse
  moved; the other 5 give median −0.33%, SD 3.7. Most earlier dates are unknown, some pages are per delay or carry
  slips (I161W's is titled "I161j"). **Inference:** that round's spread is mostly product change, its unchanged
  motors scatter like the 2001–04 pairs, and the 2001–04 fall needn't be the product drifting.
- **Scope: AeroTech only.** H220T meets the rule on TMT's lists (220 in 2003, 199.7 from 2004, −9.2%) but sits in §3:
  its 220 is NAR's rounded label, not a dated TMT test (added to the 21, SD 3.71). Ellis Mountain's six pairs (−14% to
  +16%) were re-designated with new burn times: likely redesigns, left out [A1, A2].
- **Site and stand.** Letterheads moved from Sparks, NV (tests to March 2001) to Glendale, AZ (May 2001 on) [A1];
  where TMT fired is unknown. A stand about 1,000 m lower, uncorrected, reads 0.5–2.2% low (**Inference**, [TMT test
  sites](tmt-test-sites.md) §6). The 2004 calibration (about 75 lb against peaks over 400 lb) was questioned; TMT
  said the day's other motors matched [F1].
- **The catalog** gives the later value for 19 of the 22, to within 0.2% (H123W 223.6); J800T and K250W show a third
  (1,229.11 and 2,353 N·s); L1120W is out of production at 4,947 [S2]. It keeps the earlier propellant mass on 16.

## 3. Other certifier repeats, and what isn't public

| Case | Earlier, N·s | Later, N·s | Change | Kind |
|---|---|---|---:|---|
| AeroTech H220T | NAR 1996, 215.41 [S3] | TMT 2004, 199.7 [A1] | −7.29% | two certifiers |
| AeroTech I65W | TMT 1997, 665.2 [A1] | NAR 2001, 630.50 [S4] | −5.22% | single-use first, 10% less propellant |
| AeroTech I65W | NAR 2001, 630.50 [S4] | TMT 2014, 634.97 [S12] | +0.71% | single-use, 7% shorter, 2% more propellant |
| AeroTech K1050W | TMT 1998, 2,530.3 [S5] | TMT 2008, 2,426.35 [S6] | −4.11% | now a reload [S2], 7% less propellant |
| AeroTech O5280X → O5500X-PS | TMT 2019, 22,463 [F2, T2] | TMT 2023, 21,384 [S7] | −4.80% | redesigned case |
| KBA M2900R → M3500R | NAR 2007, 5,290 [S8] | NAR 2008, 7,310 [S9] | +38.2% | same propellant, stand fault [R1] |

- **H220T reads high in the catalog.** ThrustCurve lists 220 N·s, NAR's printed figure [S2]; TMT measured 199.7 in
  2004, with 102 g of propellant against 106.4 [A1]. If TMT's is current, the catalog is 10.2% high (**Inference**).
- **AMW, 2026.** NAR S&T listed six AMW reloads as re-fired (forums name two more), "within the allowable performance
  variances", with no numbers [F3; [AMW retests](amw-retests.md) §1]. If it applied its manual, each firing is within
  ±13.1% of its 2002–06 mean; waivable class floors cap three means' drop at 5.2–11.5% (**Inference**, its §4).
- **Others.** CAR's index (256 rows) and Cesaroni's 284 reload pages give one test each, 2001–2014 [S10, S11]. TMT's
  lists to 2012 show no new impulse but typos; its notice index (2018–25) repeats no H+ motor but the O5280X [T2];
  2013–18 is unread. No maker publishes lot testing; TMT may ask for "internal quality control data" [T1, §10.5.1].

## 4. Independent static fires

- **ThrustCurve's 476 H–O user curves are not tests** but transcriptions "from a printed thrust curve" [B1, B2].
- **Université libre de Bruxelles, EUCASS 2025** [B3, pp. 5–8, Table 3]: Cesaroni 540I470-15A, 4 firings, mean
  523.59 N·s against 540.10, **−3.06%** (−3.92% to −2.59%); 2412K1085-P, 3 firings, 2,071.50 / 2,182.30 / 2,247.93
  against 2,412, **−10.15%**. A 10 kN load cell on a sliding plate, no calibration given, one test on dry rails; it
  blames the K on age, notes a grain defect in its top firing, and calls the I its stand's validation: selection bias.
- **Western Michigan University thesis, 2023** [B5, Tables V–VIII]: AeroTech J425R, J1799N, L2200G, one firing each,
  **−21.9%, −20.7%, −20.8%** against ThrustCurve; span set with 1 and 10 kg weights against peaks to 2,727 N, blamed
  on calibration or clamp friction (**a stand fault**). AeroTech's J1799N page: 1,066 N·s [B6], 12.25% under TRA's [S2].
- **A builder's AeroTech M1850W at FAR, 2024** [B7]: 7,767.6 N·s against 7,658.6, **+1.42%**, in 49 °C air (motor
  65–77 °C), experimental head-end igniter; "likely calibrated well" is inferred from that match, so it checks nothing.
- **Below H, for scale: University of Alabama in Huntsville, 2022** [B10, printed pp. 3–16]: four AeroTech G138T
  reloads from two retailers on a stand recalibrated daily with several weights, the only one found calibrated across
  its range: 32.1–32.9 lbf·s against 35.32 (157.1 N·s), **−9.12% to −6.85%, mean −7.77%**, like NAR's small motors.

## 5. The gap, sized

| Set | Firings or pairs | Median | Range | Low |
|---|---|---:|---|---:|
| TMT repeat tests, AeroTech H–M, 2001–04 (§2) | 22 pairs | −2.7% | −8.5% to +9.5% | 17 of 22 |
| TMT repeat tests, AeroTech H–K, 1996–99 (§2) | 17 pairs | +3.3% | −10.5% to +16.9% | 6 of 17 |
| Cross-certifier and changed-product pairs (§3, without KBA) | 5 pairs | −4.8% | −7.3% to +0.7% | 4 of 5 |
| Independent H–M firings, all (§4) | 11 (6 types) | −6.8% | −21.9% to +1.4% | 10 of 11 |
| Independent, without the doubted WMU stand | 8 (3 types) | −3.5% | −14.1% to +1.4% | 7 of 8 |
| G138T, calibrated stand (below H) | 4 | −7.6% | −9.1% to −6.9% | 4 of 4 |

**Inference** from the rows:
- **The median is negative in every set but TMT's 1996–99 round,** whose propellant mostly grew; each set has causes
  besides the propellant (site, product changes, stand friction and calibration) that no source separates.
- **No calibrated measurement compares today's production with today's catalog.** The TMT pairs are 20+ years old,
  and the catalog carries their later figure; the recent firings are uncalibrated. 0 to −4% fits, −9% isn't excluded.
  One test's scatter is about 2.5–3% (1σ) from the 2001–04 pairs; the 1996–99 round's unchanged five agree.
- **What it moves.** Toy H–L flights give 0.6–1.3% of apogee per 1% of impulse ([apogee bias](apogee-bias.md); its
  table, 0.9–2.3% for bigger flights). There −2.65% is 1.6–3.4% of apogee, high, and 0 to −4% is 0–5.2%: up to 60%
  of the +8.73% mean bias on 53 flights, and up to all of the +3.95% on the 34 without early deployment.

## What this suggests

- **The 3.56% impulse spread** the apogee ranges draw holds on re-check (3.54–4.00 under every exclusion tried, 3.65
  on the data pages' figures); the 1996–99 round's 8.1 points come mostly from changed products.
- **A catalog check** could flag catalog impulses above a later certifier figure: H220T (+10.2%), the N2700W-PS
  transposed digit ([motor data](motor-data.md) §5), NAR's 17 small motors; the J1799N's (−12.25%) is undecided.
- **A measurement that would settle it:** fire 2–3 current-production reloads of one common H–K motor on a stand
  calibrated across its range with dead weights, at a known pressure, and compare with the catalog.

## Open questions

- The AMW 2026 figures; any CAR or TMT retest since 2014; where TMT fired in 1996–2004 and whether it corrected.
- Why the 2001–04 round fell; whether 1997's per-delay pages are separate tests; the EUCASS stand's calibration.

## Sources

`ia:` is `https://web.archive.org/web/<timestamp>id_/`; `trf:` is `https://www.rocketryforum.com/threads/`; `tc:` is
`https://www.thrustcurve.org/motors/cert/`. Read 2026-10-15, re-checked 2026-12-09; cached under `refs/`, never
committed; none grants a license.

- **N1, N2** NFPA 1125 A2021 First Revisions and Public Input responses, `https://docinfofiles.nfpa.org/files/` +
  `AboutTheCodes/1125/1125_A2021_PYR_AAA_FD_FRStatements.pdf`, `..._PIResponses.pdf`. **M1** NAR Motor Testing Manual
  v1.5 (2011), `https://www.nar.org/wp-content/uploads/2014/08/ST-MotorTestingManual.pdf`. **C1** CAR Motor Test
  Manual r20181121, `https://car-acf.org/resources/Documents/car_motor_testing_manual%20r20181121.pdf`. **T1** TMT
  Policies and Procedures, rev. 2020-01-06, `ia:20201128164829` + `http://www.tripoli.org/Portals/1/Documents/TMT/` +
  `Resources/TMT%20Policies%20and%20Procedures%20-%2001-06-2020.pdf`. **T2** TMT notice index, `ia:20260215065940` +
  `https://www.tripoli.org/TMT`, 2019-12-07 entry (document 886772).
- **A1–A3** TMT letters, `ia:` + `http://www.tripoli.org/tmt/new_motors/` and `/motors/new_motors/` (e.g.
  `AT%20H242T%20dec%2008.pdf`), found through the Wayback CDX API; class lists, `ia:` + `http://www.tripoli.org/` +
  `tmt/HMotors.shtml` (and I–M), `/motors/Hmotors.htm`, `/CertifiedHMotors/tabid/171/`; per-motor pages, `ia:` +
  `http://tripoli.org/motors/k250wat.htm` and siblings (1997–99), `/tmt/new_motors/K250wAT.shtml` and siblings.
- **R1** NAR S&T release R124 (2008-08-29), `ia:20091103214154` + `http://www.nar.org/SandT/releases/R124.html`.
  **W2** NAR S&T Certified Motor Listing, `https://www.nar.org/content.aspx?page_id=22&club_id=114127&module_id=` +
  `670148`. **S1** The 49 TRA letters on ThrustCurve ([motor data](motor-data.md) S2). **S2** ThrustCurve search API,
  `https://www.thrustcurve.org/api/v1/search.json`, snapshot 2026-10-11, re-read 2026-12-09.
- **S3–S9, S12** Certification documents: H220T (NAR, 1996) `tc:62d81491ac50e90004732e3b/H220.pdf`; I65W (NAR, 2001)
  `tc:60c63bfdb5bc370004713eb3/I65.pdf`; K1050W (TRA, 1998, 2008) `tc:6796873d6ae3120002d42344/` +
  `k1050w-p_tra_cert_1642696255324.pdf`, `tc:679687c86ae3120002d42401/k1050w-p_tra_cert_1642707891769.pdf`;
  O5500X-PS (TRA, 2023) `tc:63bed7ba5efa3f0004cc2e79/O5500X%20cert%20letter%202023.doc`; KBA M2900R, M3500R (NAR)
  `https://www.nar.org/docs.ashx?id=1481464`, `id=1481465`; I65W (TRA, 2014) `tc:630f6d620d443a0004a6a107/` +
  `at_i65w_su_jun_19_1656553172236.pdf`. **S10** CAR Certified Motor Index, linked from `https://car-acf.org/en/` +
  `certifications/motor-certifications`; **S11** Cesaroni reload pages, `https://pro38.com/product-category/pro-54/`
  and siblings (both read 2026-10-11).
- **F1–F3** `trf:rol-news-aerotech-l1120w-p-motor-recertified-as-m1297w-p.78176/`, posts 1, 5, 9 (2004);
  `trf:recertification-of-a-re-designed-motor.176952/`, post 1 (2023); `trf:nar-s-t-notification-amw-2026-08-20.` +
  `198601/`, post 1, and `trf:amw-motor-testing.197044/`, posts 16, 27.
- **B1, B2** ThrustCurve, `https://www.thrustcurve.org/info/contribute.html`; API capture of 2026-09-17. **B3**
  Lecomte, Gelain, Di Matteo, Hendrick, "Experimental Investigation of Solid Rocket Motors for a Student Sounding
  Rocket", EUCASS 2025, DOI 10.13009/EUCASS2025-024. **B5** J. Wine, "High Power Rocket Motor Test Bench", WMU Honors
  Thesis 3685 (2023), `https://scholarworks.wmich.edu/honors_theses/3685` (scans, OCR). **B6** AeroTech J1799N-P page,
  `https://aerotech-rocketry.com/products/product_6c181381-9d6a-db54-918f-06be861f93bc`. **B7** `trf:aerotech-open-` +
  `thread.125657/page-277`, post 8,284 (2024-07-06). **B10** M. Amara, "Performance Variability in Solid Rocket
  Motors", UAH Capstone 683 (2022), `https://louis.uah.edu/cgi/viewcontent.cgi?article=1682&context=honors-capstones`.
