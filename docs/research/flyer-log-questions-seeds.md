# Fourteen cited seeds for an emulated flyer's persona

Each seed is one kind of flyer with a flight log, taken from public sources: a rule set, a maker's page, a
newsletter article or a public write-up. Seeds 2, 5, 7 and 11 each draw on two publishers. A seed states what
the flyer owns, knows and asks, as [ADR-377][adr-377] §2 requires of a persona, and what the source counts as a
good answer. [The main note](flyer-log-questions.md) says how often each question recurs: "forum" and "Reddit"
below are its counts of 67 and 24 questions, "makers" and "articles" its counts of 15 and 12. No seed comes from
a forum thread (the main note's Terms). Everything was read 2026-12-12. Page numbers are the printed ones.
**Inference** marks this page's reasoning. A quoted question is this page's paraphrase.

## Model rockets and school contests

**1. A first altimeter on a model rocket.** Source: the AltimeterTwo guide's entry on senseless results [23].
- *Owns:* a Jolly Logic AltimeterTwo, read on its own screen; the guide gives its USB port for charging only.
  *Knows:* how to press the button, and no more (**Inference** from the guide).
- *Asks:* why the height is far too low and the other figures are nonsense.
- *Recurs:* 4 makers answer "nonsense numbers or no log"; 0 articles. *A good answer, per the guide:* a bump on
  the pad was taken as launch; look for "Ready" just before flight; the motor must thrust for at least 0.16 s.

**2. A school team tuning to its altitude target (the American Rocketry Challenge, ARC, once TARC).** Sources:
the 2027 rules §4.2, §4.5, §4.6 [3]; the team handbook pp. 13, 15, 19, 25, 42, 43 [4]; *Peak of Flight* 303 p. 2 [25].
- *Owns:* one approved scoring altimeter: a PerfectFlite Pnut or Firefly, or a Jolly Logic Altimeter One or Two.
  *Knows:* RockSim or OpenRocket and the rocket's weight; the handbook asks for at least ten test flights, each
  logged with weight, motor, altitude, duration, wind, temperature and angle.
- *Asks:* "What would today's reading be on a warmer day, what drag coefficient makes the simulation match, and
  how much mass moves the flight to 800 ft?" For duration: "What descent rate did we get against the one we need?"
- *The rule:* the score is feet of miss from 800 ft plus four times the seconds outside 37 s to 40 s. The
  altimeter assumes 15 °C at the ground and the score takes no correction; a downloaded apogee serves analysis,
  never the score. Teams are told to study each trace and adjust the simulation's weight and drag coefficient.
- *Recurs:* the scored altitude is 1 forum and 1 Reddit question; drag is 2 makers and 5 articles. 1,107 teams
  entered in 2026 [5]. *A good answer, per the article:* adjust the drag coefficient from 0.75 until the
  simulated altitude matches, in five or six tries, and average several flights.

**3. A middle-school contest team with a recording altimeter.** Source: a team's letter in *Peak of Flight* 208,
p. 2, answered on pp. 4-5 [24].
- *Owns:* a PerfectFlite altimeter and printed altitude plots of practice and scored flights. *Knows:* its
  motor (an F39-6) and its duration target.
- *Asks:* whether a wrong ejection delay explains scored flights worse than practice (566 ft, 34 s; 602 ft, 40 s).
- *Recurs:* charge timing is 9 forum and 3 Reddit questions, 7 makers, 2 articles. *A good answer, per the
  article:* ejection shows as the slope's abrupt change, a little after 8 s on both flights, so the delay is
  cleared; the descent slopes look close; weathercocking is likelier.

**4. A contest flyer in an altitude event (NAR, motors 1/8A to G).** Source: the US Model Rocket Sporting Code,
2026-07-03, rules 14.5 p. 15, 20.2 to 20.2.5 pp. 17-18, 27 p. 22, Appendix E p. 52 [20].
- *Owns:* one of 12 approved models (counted; Adrel and North Coast Rocketry, Altus Metrum, FlightSketch, Jolly
  Logic, PerfectFlite), eight of them good for records. *Knows:* the motor class; in Precision Altitude, a target.
- *Asks:* "What is my corrected altitude, and is this peak real or the ejection?"
- *The rule:* the reading is multiplied by (273.15 + T)/288.15, T in °C (20.2.3), which ARC leaves out. For a
  record the data file is reviewed: a peak from ejection is excluded, and a maximum more than 5 s after ejection
  gives way to the peak before it (20.2.5).
- *Recurs:* odd traces are 9 forum and 8 Reddit questions. Entries a year are not published.

## Certification and sport flyers

**5. A first high-power flight: a Level 1 or Level 2 candidate.** Sources: NAR's procedures [9], [10];
Tripoli's pages [13], [14].
- *Owns:* nothing required. Tripoli calls electronics "neither required nor prohibited" at Level 1 and not
  required at Level 2; NAR's two procedures never mention an altimeter. *Knows:* where the center of pressure
  and center of gravity are and how to read a motor's designation; Level 2 passes an exam.
- *Asks:* the record (a signed form, a witnessed flight, an inspection) raises no log question. The failure
  lists do: "Did it land too fast, or pass the waiver?" Tripoli fails a flight over the waiver and a descent
  "faster than designed" at both levels, and a landing over 35 ft/s at Level 1.
- *Recurs:* 0 questions in either frame ask what a certifier needs. Certifications a year are not published.

**6. A university club member on a Level 2 attempt.** Source: a club's public post-flight page [28].
- *Owns:* a Featherweight Raven 3; simulates in OpenRocket. *Knows:* dual deployment, four charges programmed.
- *Asks:* why neither parachute came out.
- *Recurs:* as seed 3. *A good answer, per the write-up:* the log agreed with the hardware that every charge
  fired; its most reasonable hypothesis is that the charges (1.5 g each) were too small.

**7. A Level 3 candidate.** Sources: NAR's Level 3 requirements §1 to §3, flight log and application [11],
[12]; Tripoli's Level 3 page, data form and notice of 2025-06-04 [15], [16].
- *Owns:* redundant recovery electronics, no maker named. Tripoli wants completely separate systems (batteries,
  switches, avionics, charges); NAR wants redundant power, arming, logic and outputs, and lets charges be shared.
- *Knows:* NAR asks for launch weight, an estimated drag coefficient, rail-exit and maximum velocity, maximum
  altitude and the main's descent rate (20 ft/s recommended). Tripoli asks for simulations and a form with
  landing descent rate, and maximum velocity and altitude each with how it was calculated.
- *Asks:* "Did the main come out at its programmed altitude and not at apogee, did I stay under the waiver, and
  did it land under the limit?" Both bodies fail a dual-deploy flight whose main opens before its programmed
  altitude (Tripoli from 2025-06-01). NAR wants the predicted altitude at most 90% of the waiver.
- *Recurs:* as seed 3. Neither body asks for a data file: the log is the candidate's own evidence (**Inference**).

**8. A sport flyer whose altimeter and simulation disagree.** Source: *Peak of Flight* 380, pp. 2-9 [26].
- *Owns:* a dual-deploy kit, an altimeter and RockSim. *Knows:* the simulator, not its inputs' spread (**Inference**).
- *Asks,* in the article's words: "How come my altimeter measurement doesn't match my simulation?"
- *Recurs:* 7 forum and 3 Reddit questions, 0 makers, 5 articles. *A good answer, per the article:* check the
  motor file (two files for one motor moved the result 21%), motor variation, weather and launch angle, the drag
  coefficient, the weighed mass and the altimeter itself, and expect no better than about 10%.

**9. A flyer whose parachutes stayed in.** Source: the AIM USB manual's FAQ 6.2.2, p. 10 [27].
- *Owns:* an Entacore AIM USB and its Windows program. *Knows:* what a flight graph is (**Inference**).
- *Asks:* after a crash, whether the altimeter tried to fire.
- *Recurs:* as seed 3. *A good answer, per the manual:* the graph's colored bars mark when current was sent,
  and a pressure spike shows that a charge fired; then look at the packing and the charges.

**10. An experienced flyer with three altimeters and a GPS.** Source: a page on correcting for site temperature [29].
- *Owns:* a Featherweight Raven, two more altimeters and a Big Red Bee GPS. *Knows:* the barometric formula.
- *Asks:* why barometric and GPS apogees differed by as much as 14% on several flights (the page later uses 40+).
- *Recurs:* two devices disagreeing is 2 forum questions, 3 makers, 1 article. *A good answer, per the page:*
  correct the barometric height for the launch site's temperature.

## University teams

**11. A Student Launch flight lead after the demonstration flight.** Sources: NASA's 2027 handbook, 2.3 p. 11,
3.3 to 3.5 and 3.12 p. 14, CDR p. 26, FRR p. 32, LRR p. 38 [1]; one team's 2025 report, PDF pp. 8, 13-15 [30].
- *Owns:* redundant commercial barometric altimeters, each with its own battery and switch, and a GPS tracker;
  no maker named. *Knows:* a simulation (no tool named), the as-built mass, a target declared at CDR, and a
  full-scale drag coefficient estimated from a subscale flight.
- *Asks:* "With launch-day conditions in, how far was the prediction from the altimeter, what drag coefficient
  does the flight give, and what does a re-run with it predict?" The FRR lists target, predicted and measured
  altitude, a drag coefficient estimated "utilizing launch data" and a discussion of the error.
- *Recurs:* as seed 8; 39 college teams in 2026-27 (counted) [2]. *An instance:* the 2025 report sets 4,226 ft
  against a predicted 4,609 ft, blames a slow ignition, and re-runs with the thrust adjusted to within 29 ft.

**12. The same team's recovery lead.** Source: [1] requirements 3.1 to 3.11 pp. 13-14, rule 2.6.10 p. 8, FRR
pp. 31-32, PLAR p. 39.
- *Owns:* as seed 11. *Knows:* predicted landing energy, descent time, parachute sizes and descent rates.
- *Asks:* "What were the descent rates under drogue and main, the time from apogee to touchdown, the altitude of
  each separation, and each section's landing energy?"
- *The rule:* at most 75 ft-lbf a section and 100 s of descent, the main no lower than 500 ft, the apogee event
  delayed at most 2 s. Energy and descent time earn 5 points each.
- *Recurs:* descent rate is 2 forum questions, 2 makers, 3 articles. *An instance:* the 2025 report reads
  descent speeds of 96.4 ft/s and 14.8 ft/s from the steady stretches [30].

**13. A school-division Student Launch team and its report.** Source: [1] rules 2.5.4.1 p. 52, 2.6.8.1 and
2.6.8.3 p. 53 (the college text is on pp. 7-8), p. 2 and rule 2.1 p. 56.
- *Owns:* as seed 11. *Knows:* the college milestones, unscored; a target between 3,500 ft and 5,500 ft.
- *Asks:* "Our report needs altitude and velocity against time, complete from liftoff to landing, and the raw
  altimeter data as .csv or .xlsx. How do we get both from this altimeter's file?" An incomplete graph is refused.
- *Recurs:* getting the data out is 31 forum and 3 Reddit questions and 13 makers. 17 school teams [2].

**14. A university team at IREC on a commercial motor.** Sources: the 2027 Rules & Requirements 3.6.1 to 3.6.10
pp. 12-13, 6.6.1 p. 28, awards p. 29 [6]; the design guide 4.2.1 pp. 12-13, 4.4.4 p. 15, 6.10.1 p. 28, 8.6.2 p. 39 [7].
- *Owns:* a commercial barometric altimeter with onboard storage as the official logger, which may be the
  recovery computer (the guide's examples: StratoLogger, AIM, Kate, EasyMini, TeleMetrum, RRC3, Raven), and a
  commercial GPS tracker in each recovered section. *Knows:* an OpenRocket simulation and a predicted apogee.
- *Asks:* "Which altimeter's apogee is official, can we read it at inspection within 45 minutes with no site
  power or internet, and what does it score?"
- *The rule:* targets are 10,000 ft or 30,000 ft above ground. Altitude points are 350 × [1 − |target − actual|
  ÷ (0.3 × target)], so 11.7 of 1,000 points per 1% of miss (**Inference**). GPS never sets the official altitude,
  and an award goes to the smallest percent error from the predicted apogee.
- *Recurs:* as seed 2. 183 teams on the 2027 list of 2026-11-22, 107 in the two commercial-motor categories [8].

## Four more rule sets, in brief

- **Tripoli altitude records** [19] (the public page; the rules file needs a member login): a commercial,
  unmodified barometric altimeter, plus a commercial GPS unit at or above 30,000 ft above sea level. Two
  witnesses watch the download, the claim is due in 30 days, and the peak before an ejection is official.
- **EuRoC** [17] §7.5, §8.5, §8.7.1, [18]: a mandatory CATS Vega flight computer ([its note](cats-vega-height.md)),
  targets of 3,000 m or 9,000 m above ground, and an upload by 23:59 of the log, track and simulation (RocketPy).
- **FAR Unlimited** [21] asks for two altimeters, one an approved commercial unit, a main opening between 500 ft
  and 2,000 ft above ground and no part falling faster than 100 ft/s. Its Dollar Per Foot challenge takes the
  lower of two commercial units [22] ([the spread note](dual-altimeter-spread.md)).
- **FAI space models** give no seed: the organizer provides or impounds the altimeters (Volume S 4.10 g) and
  officials read them out after flights (B.2.5) [31]. **No rule set read asks what the motor delivered.**

## Sources

All read 2026-12-12; none carries an open license, so all are cited, not copied.

1. NASA, 2027 Student Launch Handbook and Request for Proposal, 94 pp.
   https://www.nasa.gov/wp-content/uploads/2026/08/g-739882-2027-sli-handbook-508-aug5.pdf
2. NASA, current Student Launch teams. https://www.nasa.gov/learning-resources/nasa-student-launch/current-teams/
3. AIA, 2027 Rules, American Rocketry Challenge, ARC-1 rev. 27.
   https://www.rocketrychallenge.org/wp-content/uploads/2027-American-Rocketry-Challenge-Rules-.pdf
4. ARC, 2027 Team Handbook v27.3. https://www.rocketrychallenge.org/wp-content/uploads/2027-Handbook-for-ARC-2.pdf
5. ARC, home page (2026 team count). https://rocketrychallenge.org/
6. ESRA, IREC 2027 Rules & Requirements REV P1. https://www.esrarocket.org/s/2027-IREC-RR-REV-P1-tcda.pdf
7. ESRA, IREC 2027 Design, Test, Evaluation Guide REV P1. https://www.esrarocket.org/s/2027-IREC-DTEG-REV-P1.pdf
8. ESRA, published team list. https://www.esrarocket.org/s/Published_Team_List_11-22-26.pdf
9. NAR, Level 1 procedures. https://www.nar.org/Level1HPRCertificationProcedures
10. NAR, Level 2. https://narocket.clubexpress.com/content.aspx?page_id=22&club_id=114127&module_id=673088
11. NAR, Level 3. https://narocket.clubexpress.com/content.aspx?page_id=22&club_id=114127&module_id=673325
12. NAR, Level 2 flight log, https://www.nar.org/docs.ashx?id=1577540 ; Level 3 application,
    https://narocket.clubexpress.com/docs.ashx?id=1343254
13. Tripoli, Level 1. https://www.tripoli.org/content.aspx?page_id=22&club_id=795696&module_id=468544
14. Tripoli, Level 2. https://www.tripoli.org/content.aspx?page_id=22&club_id=795696&module_id=468687
15. Tripoli, Level 3, https://www.tripoli.org/Level3 ; data form, https://www.tripoli.org/docs.ashx?id=891494
16. Tripoli, notice of 2025-06-04. https://tripoli.org/content.aspx?page_id=5&club_id=795696&item_id=118367
17. Portuguese Space Agency, EuRoC Competition Rules, issue 1.1, 2026-04-30.
    https://euroc.pt/wp-content/uploads/2026/05/PTS_EDU_EuRoC_ST_001905_CR_v1.1.pdf
18. EuRoC System Requirements Document, issue 1.1: `PTS_EDU_EuRoC_ST_001928_SRD_v1.1.pdf` beside [17].
19. Tripoli, records. https://www.tripoli.org/content.aspx?page_id=22&club_id=795696&module_id=499469
20. NAR, United States Model Rocket Sporting Code, 2026-07-03. https://www.nar.org/docs.ashx?id=1363009
21. FAR, FAR-Unlimited 2027. https://friendsofamateurrocketry.org/wp-content/uploads/2026/12/2027-FAR-Unlimited.pdf
22. FAR, Dollar Per Foot challenge. https://friendsofamateurrocketry.org/dpf-challenge/
23. Jolly Logic, AltimeterTwo user guide. https://jollylogic.com/support/altimetertwo-user-guide/
24. *Peak of Flight* 208, 2008-05-06. https://www.apogeerockets.com/education/downloads/Newsletter208.pdf
25. *Peak of Flight* 303, 2012-01-03. 26. *Peak of Flight* 380, 2014-12-16. Each is `Newsletter<n>.pdf` beside [24].
27. Entacore, AIM USB manual. https://downloads.entacore.com/aimusb/Manual.pdf
28. Stanford SSI wiki, "L2 Post-Flight Analyses". https://ssi-wiki.stanford.edu/L2_Post-Flight_Analyses
29. "Altimeter Correction to Account for Launch Site Temperature". https://www.nakka-rocketry.net/apogee.html
30. NC State, 2025 Post-Launch Assessment Review.
    https://ncsurocketry.org/wp-content/uploads/2025/06/north-carolina-state-university-2025-plar-report.pdf
31. FAI, Sporting Code Section 4, Volume S, Space Models, 2025 edition, archived copy.
    https://web.archive.org/web/20261011212737/https://www.fai.org/sites/default/files/sc4_vol_s_space_2025_v2.pdf

[adr-377]: ../decisions/0377-no-release-waits-on-users-and-release-0-2-comes-next.md
